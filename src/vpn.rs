use crate::profiles::Ipv4Prefix;
use crate::tunnel::{ssh_command, ssh_error, system_program};
use crate::tunnel_job::TunnelJob;
use crate::vpn_log::Log;
use std::collections::HashMap;
use std::env;
use std::io::{self, BufReader, Read, Write};
use std::net::{Ipv4Addr, ToSocketAddrs};
use std::os::windows::process::CommandExt;

use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};
use windows_sys::Win32::NetworkManagement::IpHelper::{
    ConvertInterfaceAliasToLuid, ConvertInterfaceIndexToLuid, ConvertInterfaceLuidToGuid,
    CreateIpForwardEntry2, CreateUnicastIpAddressEntry, DeleteIpForwardEntry2,
    DeleteUnicastIpAddressEntry, GetBestRoute2, GetIpForwardEntry2, GetIpInterfaceEntry,
    InitializeIpForwardEntry, InitializeUnicastIpAddressEntry, SetIpInterfaceEntry,
    DNS_INTERFACE_SETTINGS, DNS_INTERFACE_SETTINGS_VERSION1, DNS_SETTING_NAMESERVER,
    MIB_IPFORWARD_ROW2, MIB_IPINTERFACE_ROW, MIB_UNICASTIPADDRESS_ROW,
};
use windows_sys::Win32::Networking::WinSock::{
    IpDadStatePreferred, AF_INET, AF_INET6, IN6_ADDR, IN6_ADDR_0, IN_ADDR, IN_ADDR_0,
    MIB_IPPROTO_NETMGMT, SOCKADDR_IN, SOCKADDR_IN6, SOCKADDR_INET,
};

pub(crate) const MTU: usize = 1420;
pub(crate) use crate::vpn_common::bounded_output;
use crate::vpn_common::read_greeting;
#[cfg(test)]
use crate::vpn_common::{HELLO, MULTI_HELLO};
const INVITED_VPN_COMMAND: &str = "ssh-tunnel-vpn-v2";
const OWNER_VPN_COMMAND: &str = r#"set -eu
if [ "$(id -u)" -ne 0 ]; then
    echo 'Для SSH (VPN) нужен вход по SSH от имени root.' >&2
    exit 1
fi
exec /usr/local/libexec/ssh-tunnel-vpn --multi"#;

enum Status {
    ConfiguringAdapter,
    Ready(Ipv4Addr),
}

#[derive(Clone, Default)]
pub(crate) struct AdapterCache(Arc<Mutex<HashMap<u128, Arc<wintun::Adapter>>>>);

impl AdapterCache {
    pub(crate) fn clear(&self) {
        self.0.lock().unwrap_or_else(|e| e.into_inner()).clear();
    }

    pub(crate) fn remove(&self, id: u128) -> Option<Arc<wintun::Adapter>> {
        self.0
            .lock()
            .unwrap_or_else(|error| error.into_inner())
            .remove(&id)
    }

    fn insert(&self, id: u128, adapter: Arc<wintun::Adapter>) {
        self.0
            .lock()
            .unwrap_or_else(|error| error.into_inner())
            .insert(id, adapter);
    }
}

pub(crate) fn new_adapter_id() -> Result<u128, String> {
    let mut bytes = [0; 16];
    getrandom::fill(&mut bytes).map_err(|error| error.to_string())?;
    bytes[6] = (bytes[6] & 0x0f) | 0x40;
    bytes[8] = (bytes[8] & 0x3f) | 0x80;
    Ok(u128::from_be_bytes(bytes))
}

pub(crate) fn adapter_label(profile: &str, ip: Ipv4Addr) -> String {
    let mut label = String::new();
    let mut units = 0;
    for ch in profile.trim().chars() {
        if units + ch.len_utf16() > 48 {
            break;
        }
        units += ch.len_utf16();
        label.push(if ch.is_control() || "\\/:*?\"<>|".contains(ch) {
            ' '
        } else {
            ch
        });
    }
    let label = label.trim();
    let label = if label.is_empty() {
        "SSH Tunnel VPN"
    } else {
        label
    };
    format!("{label} — {ip}")
}

fn available_name(profile: &str, ip: Ipv4Addr, id: u128) -> Result<String, String> {
    let name = adapter_label(profile, ip);
    for candidate in [
        name.clone(),
        format!("{name} ({:08x})", id as u32),
        format!("SSH Tunnel VPN {id:032x}"),
    ] {
        let wide: Vec<u16> = candidate.encode_utf16().chain(Some(0)).collect();
        let mut luid = Default::default();
        if unsafe { ConvertInterfaceAliasToLuid(wide.as_ptr(), &mut luid) } != 0 {
            return Ok(candidate);
        }
    }
    Err("Имя сетевого адаптера уже используется.".into())
}

#[derive(Default)]
struct Traffic {
    received: AtomicU64,
    sent: AtomicU64,
}

pub struct Vpn {
    traffic: Arc<Traffic>,
    log: Log,
    child: Arc<Mutex<Option<Child>>>,
    cancelled: Arc<AtomicBool>,
    status: mpsc::Receiver<Result<Status, String>>,
    worker: Option<JoinHandle<io::Result<()>>>,
    pub(crate) peer: Option<Ipv4Addr>,
    ready: bool,
    configuring_adapter: bool,
}

impl Vpn {
    pub(crate) fn traffic_bytes(&self) -> (u64, u64) {
        (
            self.traffic.received.load(Ordering::Relaxed),
            self.traffic.sent.load(Ordering::Relaxed),
        )
    }

    pub fn start(
        config: crate::vpn_common::VpnConfig,
        adapters: AdapterCache,
    ) -> Result<Self, String> {
        let crate::vpn_common::VpnConfig {
            profile,
            profile_name,
            password_auth,
            password,
            split,
            ru_cache,
            adapter_id,
        } = config;
        let dll = env::current_exe()
            .map_err(|e| e.to_string())?
            .with_file_name("wintun.dll");
        if !dll.is_file() {
            return Err("Place the official x64 wintun.dll next to ssh-tunnel.exe.".into());
        }
        let child = Arc::new(Mutex::new(None));
        let child_for_worker = child.clone();
        let cancelled = Arc::new(AtomicBool::new(false));
        let worker_cancelled = cancelled.clone();
        let traffic = Arc::new(Traffic::default());
        let worker_traffic = traffic.clone();
        let (tx, status) = mpsc::channel();
        let log = Log::new();
        let worker = thread::Builder::new()
            .spawn(move || {
                let mut connecting = Some(log.begin("connect"));
                let job = TunnelJob::new();
                let mut worker_ready = false;
                let result = (|| {
                    let job = job.as_ref().map_err(|error| format!("Could not configure VPN SSH process cleanup: {error}"))?;
                    let prefixes = if let Some(directory) = &ru_cache {
                        let regions = log.step("load_ru_ranges", || crate::ru_ranges::load_cancellable(directory, &worker_cancelled))?;
                        if let Some(routes) = &split {
                            regions.validate_included(routes)?;
                            None
                        } else {
                            Some(regions.non_ru_prefixes())
                        }
                    } else {
                        None
                    };
                    if worker_cancelled.load(Ordering::Acquire) { return Ok(()); }
                    let ip = log.step("resolve_endpoint", || (profile.server.as_str(), 22).to_socket_addrs())
                        .map_err(|e| e.to_string())?
                        .find_map(|address| match address.ip() {
                            std::net::IpAddr::V4(ip) => Some(ip),
                            _ => None,
                        })
                        .ok_or("Для SSH (VPN) нужен IPv4-адрес SSH-сервера.")?;
                    if split.as_ref().is_some_and(|routes| routes.iter().any(|route| route.is_host() && route.contains(ip))) {
                        return Err("Удалите адрес SSH-сервера /32 из CIDR-списка: соединение с сервером должно идти напрямую.".into());
                    }
                    let (mut command, mut diagnostics) =
                        ssh_command(&profile, password_auth, password)?;
                    let _known_host = log.step("prepare_host_key", || crate::tunnel::pin_host(&mut command, &profile))?;
                    let mut process = child_for_worker.lock().map_err(|e| e.to_string())?;
                    if worker_cancelled.load(Ordering::Acquire) {
                        return Ok(());
                    }
                    let invited = profile.is_invited();
                    let server_command = if invited {
                        INVITED_VPN_COMMAND
                    } else {
                        OWNER_VPN_COMMAND
                    };
                    command.stdin(Stdio::piped()).stdout(Stdio::piped()).args([
                        "-4",
                        "-o",
                        &format!("HostKeyAlias={}", profile.server),
                        "-o",
                        "LogLevel=ERROR",
                        "--",
                        &ip.to_string(),
                        server_command,
                    ]);
                    let mut ssh = log.step("spawn_ssh", || job.spawn(&mut command)).map_err(|e| e.to_string())?;
                    let stdin = ssh.stdin.take().expect("piped SSH stdin");
                    let stdout = ssh.stdout.take().expect("piped SSH stdout");
                    *process = Some(ssh);
                    drop(process);

                    let (hello_tx, hello_rx) = mpsc::channel();
                    let (frames_tx, frames_rx) = mpsc::sync_channel(128);
                    thread::spawn(move || read_packets(stdout, hello_tx, frames_tx));
                    let client_address = log.step("ssh_auth_and_server_greeting", || wait_for_greeting(&hello_rx, Duration::from_secs(22)))
                        .map_err(|error| {
                            let error = ssh_error(&mut diagnostics, error);
                            if invited {
                                format!("Подключение по приглашению не запустилось. Попросите владельца проверить обновление сервера во вкладке «Пользователи».\n{error}")
                            } else {
                                format!("Подключение VPN не запустилось. Если серверу требуется настройка, откройте «Пользователи» → «Обновить сервер».\n{error}")
                            }
                        })?;
                    if worker_cancelled.load(Ordering::Acquire) {
                        return Ok(());
                    }
                    tx.send(Ok(Status::ConfiguringAdapter)).map_err(|e| e.to_string())?;
                    let mut network = if crate::elevation::is_admin() {
                        let driver = unsafe { wintun::load_from_path(dll) }.map_err(|e| e.to_string())?;
                        Network::Local(WindowsTunnel::start(
&driver,&adapters,AdapterConfig{adapter_id,profile_name:&profile_name,ip,client_address,split:split.as_deref(),prefixes:prefixes.as_deref()},&worker_cancelled,log,
                        )?)
                    } else {
                        let request = crate::vpn_service::Request {
                            id: adapter_id,
                            name: profile_name,
                            server: ip,
                            address: client_address,
                            split: split.map(|routes| routes.iter().map(ToString::to_string).collect()),
                            filtered: prefixes,
                        };
                        Network::Service(log.step("configure_vpn_service", || {
                            crate::vpn_service::Channel::connect(
                                &crate::vpn_service::ServiceRequest::System(request),
                                &worker_cancelled,
                            )
                        })?)
                    };
                    worker_ready = true;
                    if worker_cancelled.load(Ordering::Acquire) {
                        return match network {
                            Network::Local(network) => network.stop(&adapters, log),
                            Network::Service(network) => network.stop(),
                        };
                    }
                    if let Some(trace) = connecting.take() {
                        trace.finish("ready");
                    }
                    let result = tx.send(Ok(Status::Ready(ip))).map_err(|e| e.to_string())
                        .and_then(|()| forward(&mut network, stdin, &frames_rx, &worker_cancelled, &worker_traffic));
                    let graceful = if result.is_ok() && worker_cancelled.load(Ordering::Acquire) {
                        log.step("wait_for_server_exit", || wait_for_ssh_exit(&child_for_worker, &frames_rx)).map_err(|error| error.to_string())
                    } else {
                        Ok(())
                    };
                    let cleanup = match network {
                        Network::Local(network) => network.stop(&adapters, log),
                        Network::Service(network) => log.step("stop_vpn_service", || network.stop()),
                    };
                    cleanup.and(result).and(graceful)
                })();
                if let Some(trace) = connecting {
                    trace.finish(if worker_cancelled.load(Ordering::Acquire) { "cancelled" } else { "failed" });
                }
                if let Ok(mut child) = child_for_worker.lock() {
                    if let Some(mut ssh) = child.take() {
                        let _ = ssh.kill();
                        let _ = ssh.wait();
                    }
                }
                if worker_cancelled.load(Ordering::Acquire) {
                    return if result.is_err() && !worker_ready { Ok(()) } else { result.map_err(io::Error::other) };
                }
                let _ = tx.send(result.and(Err("VPN session ended.".into())));
                Ok(())
            })
            .map_err(|e| e.to_string())?;
        Ok(Self {
            traffic,
            log,
            child,
            cancelled,
            status,
            worker: Some(worker),
            peer: None,
            ready: false,
            configuring_adapter: false,
        })
    }

    pub fn poll(&mut self) -> Result<(), String> {
        loop {
            match self.status.try_recv() {
                Ok(event) => match event? {
                    Status::ConfiguringAdapter => {
                        self.configuring_adapter = true;
                    }
                    Status::Ready(ip) => {
                        self.peer = Some(ip);
                        self.configuring_adapter = false;
                        self.ready = true;
                    }
                },
                Err(mpsc::TryRecvError::Empty) => return Ok(()),
                Err(mpsc::TryRecvError::Disconnected) => return Err("VPN worker stopped.".into()),
            }
        }
    }

    pub fn is_ready(&self) -> bool {
        self.ready
    }

    pub fn is_configuring_adapter(&self) -> bool {
        self.configuring_adapter
    }

    pub fn stop(&mut self) -> io::Result<()> {
        self.cancelled.store(true, Ordering::Release);
        if let Some(worker) = self.worker.take() {
            let trace = self.log.begin("disconnect");
            if self.ready {
                let deadline = Instant::now() + Duration::from_secs(1);
                while !worker.is_finished() && Instant::now() < deadline {
                    thread::sleep(Duration::from_millis(20));
                }
            }
            if !worker.is_finished() {
                if let Ok(mut child) = self.child.lock() {
                    if let Some(ssh) = child.as_mut() {
                        let _ = ssh.kill();
                    }
                }
            }
            let result = worker
                .join()
                .unwrap_or_else(|_| Err(io::Error::other("VPN worker failed.")));
            trace.finish(if result.is_ok() { "stopped" } else { "failed" });
            return result;
        }
        Ok(())
    }
}

impl Drop for Vpn {
    fn drop(&mut self) {
        let _ = self.stop();
    }
}

fn wait_for_greeting(
    hello: &mpsc::Receiver<io::Result<Ipv4Addr>>,
    timeout: Duration,
) -> Result<Ipv4Addr, String> {
    hello
        .recv_timeout(timeout)
        .map_err(|error| format!("VPN handshake: {error}"))?
        .map_err(|error| error.to_string())
}

fn read_packets(
    pipe: impl Read,
    hello: mpsc::Sender<io::Result<Ipv4Addr>>,
    frames: mpsc::SyncSender<io::Result<Vec<u8>>>,
) {
    let mut reader = BufReader::new(pipe);
    let first = read_greeting(&mut reader);
    let valid = first.is_ok();
    if hello.send(first).is_err() || !valid {
        return;
    }
    loop {
        let result = (|| {
            let mut header = [0; 2];
            reader.read_exact(&mut header)?;
            let size = usize::from(u16::from_be_bytes(header));
            if !(20..=MTU).contains(&size) {
                return Err(io::Error::other("Invalid VPN packet length."));
            }
            let mut packet = vec![0; size];
            reader.read_exact(&mut packet)?;
            if packet[0] >> 4 != 4 {
                return Err(io::Error::other("Expected an IPv4 packet."));
            }
            Ok(packet)
        })();
        let failed = result.is_err();
        if matches!(
            frames.try_send(result),
            Err(mpsc::TrySendError::Disconnected(_))
        ) || failed
        {
            return;
        }
    }
}

fn wait_for_ssh_exit(
    child: &Mutex<Option<Child>>,
    frames: &mpsc::Receiver<io::Result<Vec<u8>>>,
) -> io::Result<()> {
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        for _ in 0..128 {
            if frames.try_recv().is_err() {
                break;
            }
        }
        let status = child
            .lock()
            .map_err(|_| io::Error::other("VPN SSH process lock failed."))?
            .as_mut()
            .ok_or_else(|| io::Error::other("VPN SSH process is missing."))?
            .try_wait()?;
        if status.is_some_and(|status| status.success()) {
            return Ok(());
        }
        if status.is_some() || Instant::now() >= deadline {
            return Err(io::Error::other(
                "Сервер не подтвердил отключение VPN. Подождите несколько секунд перед повторным подключением.",
            ));
        }
        thread::sleep(Duration::from_millis(20));
    }
}

enum Network {
    Local(WindowsTunnel),
    Service(crate::vpn_service::Channel),
}

fn forward(
    network: &mut Network,
    mut stdin: ChildStdin,
    frames: &mpsc::Receiver<io::Result<Vec<u8>>>,
    cancelled: &AtomicBool,
    traffic: &Traffic,
) -> Result<(), String> {
    while !cancelled.load(Ordering::Acquire) {
        let mut busy = false;
        for _ in 0..32 {
            match frames.try_recv() {
                Ok(frame) => {
                    let data = frame.map_err(|e| format!("SSH VPN stream ended: {e}"))?;
                    match network {
                        Network::Local(network) => network.inject(&data),
                        Network::Service(network) => network.inject(&data)?,
                    }
                    traffic
                        .received
                        .fetch_add(data.len() as u64, Ordering::Relaxed);
                    busy = true;
                }
                Err(mpsc::TryRecvError::Empty) => break,
                Err(mpsc::TryRecvError::Disconnected) => return Err("SSH VPN stream ended.".into()),
            }
        }
        for _ in 0..32 {
            let packet = match network {
                Network::Local(network) => network.packet()?,
                Network::Service(network) => network.packet()?,
            };
            let Some(data) = packet else { break };
            if (20..=MTU).contains(&data.len()) && data[0] >> 4 == 4 {
                stdin
                    .write_all(&(data.len() as u16).to_be_bytes())
                    .and_then(|()| stdin.write_all(&data))
                    .map_err(|e| e.to_string())?;
                traffic.sent.fetch_add(data.len() as u64, Ordering::Relaxed);
            }
            busy = true;
        }
        if !busy {
            thread::sleep(Duration::from_millis(2));
        }
    }
    Ok(())
}

pub(crate) struct WindowsTunnel {
    adapter_id: Option<u128>,
    routes: Routes,
    session: Arc<wintun::Session>,
    adapter: Arc<wintun::Adapter>,
    client_address: Ipv4Addr,
    full_tunnel: bool,
}

pub(crate) struct AdapterConfig<'a> {
    pub adapter_id: Option<u128>,
    pub profile_name: &'a str,
    pub ip: Ipv4Addr,
    pub client_address: Ipv4Addr,
    pub split: Option<&'a [Ipv4Prefix]>,
    pub prefixes: Option<&'a [(Ipv4Addr, u8)]>,
}
impl WindowsTunnel {
    pub(crate) fn inject(&self, data: &[u8]) {
        if let Ok(mut packet) = self.session.allocate_send_packet(data.len() as u16) {
            packet.bytes_mut().copy_from_slice(data);
            self.session.send_packet(packet);
        }
    }

    pub(crate) fn packet(&self) -> Result<Option<Vec<u8>>, String> {
        self.session
            .try_receive()
            .map(|packet| packet.map(|packet| packet.bytes().to_vec()))
            .map_err(|error| error.to_string())
    }

    pub(crate) fn start(
        driver: &wintun::Wintun,
        adapters: &AdapterCache,
        config: AdapterConfig<'_>,
        worker_cancelled: &AtomicBool,
        log: Log,
    ) -> Result<Self, String> {
        let AdapterConfig {
            adapter_id,
            profile_name,
            ip,
            client_address,
            split,
            prefixes,
        } = config;
        let cached = adapter_id
            .and_then(|id| adapters.remove(id))
            .filter(|adapter| {
                adapter
                    .get_name()
                    .is_ok_and(|name| name == adapter_label(profile_name, ip))
            });
        let adapter = if let Some(adapter) = cached {
            log.step("reuse_wintun_adapter", || Ok::<_, String>(adapter))?
        } else {
            log.step("create_wintun_adapter", || {
            let id = adapter_id.map_or_else(new_adapter_id, Ok)?;
            let name = available_name(profile_name, ip, id)?;
            // The crate gives adapter-creation failures a generic message.
            unsafe { windows_sys::Win32::Foundation::SetLastError(0) };
            let adapter_result =
                wintun::Adapter::create(driver, &name, "SSH Tunnel", Some(id));
            let windows_error = io::Error::last_os_error();
            adapter_result.map_err(|error| {
            if matches!(&error, wintun::Error::String(message) if message == "Failed to create adapter")
                && windows_error.raw_os_error().is_some_and(|code| code != 0)
            {
                format!("Не удалось создать адаптер Wintun: {windows_error}")
            } else {
                format!("Не удалось создать адаптер Wintun: {error}")
            }
            })
          })?
        };
        let index = adapter.get_adapter_index().map_err(|e| e.to_string())?;
        let session = log
            .step("start_wintun_session", || {
                adapter.start_session(wintun::MIN_RING_CAPACITY * 16)
            })
            .map_err(|e| e.to_string())?;
        let mut routes = Routes::new(index, ip);
        log.step("apply_routes", || {
            routes.apply(client_address, split, prefixes, worker_cancelled, log)
        })?;
        Ok(Self {
            adapter_id,
            routes,
            session: Arc::new(session),
            adapter,
            client_address,
            full_tunnel: split.is_none(),
        })
    }

    pub(crate) fn stop(self, adapters: &AdapterCache, log: Log) -> Result<(), String> {
        let Self {
            adapter_id,
            mut routes,
            session,
            adapter,
            client_address,
            full_tunnel,
        } = self;
        let cleanup = log.step("remove_routes", || {
            routes.remove_session_config(client_address, full_tunnel, log)
        });
        drop(routes);
        drop(session);
        if let Some(id) = adapter_id.filter(|_| cleanup.is_ok()) {
            adapters.insert(id, adapter);
        } else {
            let _ = log.step("close_wintun_adapter", || {
                drop(adapter);
                Ok::<_, io::Error>(())
            });
        }
        cleanup
    }
}

struct Routes {
    index: u32,
    server: Ipv4Addr,
    bypass: Option<MIB_IPFORWARD_ROW2>,
    filtered: Vec<MIB_IPFORWARD_ROW2>,
}

fn ipv4_socket(address: Ipv4Addr) -> SOCKADDR_INET {
    SOCKADDR_INET {
        Ipv4: SOCKADDR_IN {
            sin_family: AF_INET,
            sin_addr: IN_ADDR {
                S_un: IN_ADDR_0 {
                    S_addr: u32::from_ne_bytes(address.octets()),
                },
            },
            ..Default::default()
        },
    }
}

fn ipv6_socket(ip: std::net::Ipv6Addr) -> SOCKADDR_INET {
    SOCKADDR_INET {
        Ipv6: SOCKADDR_IN6 {
            sin6_family: AF_INET6,
            sin6_addr: IN6_ADDR {
                u: IN6_ADDR_0 { Byte: ip.octets() },
            },
            ..Default::default()
        },
    }
}

const VPN_V6: std::net::Ipv6Addr = std::net::Ipv6Addr::new(0xfd53, 0x5353, 0x4856, 0, 0, 0, 0, 2);

fn ipv6_route(index: u32) -> MIB_IPFORWARD_ROW2 {
    let mut row = MIB_IPFORWARD_ROW2::default();
    unsafe { InitializeIpForwardEntry(&mut row) };
    row.InterfaceIndex = index;
    row.DestinationPrefix.Prefix =
        ipv6_socket(std::net::Ipv6Addr::new(0x2000, 0, 0, 0, 0, 0, 0, 0));
    row.DestinationPrefix.PrefixLength = 3;
    row.NextHop = ipv6_socket(std::net::Ipv6Addr::UNSPECIFIED);
    row.Protocol = MIB_IPPROTO_NETMGMT;
    row.Metric = 1;
    row
}

fn check_network(status: u32, action: &str) -> Result<(), String> {
    if status == 0 {
        Ok(())
    } else {
        Err(format!(
            "{action}: {}",
            io::Error::from_raw_os_error(status as i32)
        ))
    }
}

fn add_address(index: u32, address: SOCKADDR_INET, prefix: u8) -> Result<(), String> {
    let mut row = MIB_UNICASTIPADDRESS_ROW::default();
    unsafe { InitializeUnicastIpAddressEntry(&mut row) };
    row.InterfaceIndex = index;
    row.Address = address;
    row.OnLinkPrefixLength = prefix;
    row.DadState = IpDadStatePreferred;
    check_network(
        unsafe { CreateUnicastIpAddressEntry(&row) },
        "Не удалось назначить адрес VPN",
    )
}

fn configure_interface(index: u32, address: Ipv4Addr) -> Result<(), String> {
    let mut interface = MIB_IPINTERFACE_ROW {
        Family: AF_INET,
        InterfaceIndex: index,
        ..Default::default()
    };
    check_network(
        unsafe { GetIpInterfaceEntry(&mut interface) },
        "Не удалось прочитать параметры VPN",
    )?;
    interface.NlMtu = MTU as u32;
    interface.UseAutomaticMetric = false;
    interface.Metric = 4;
    interface.SitePrefixLength = 0;
    check_network(
        unsafe { SetIpInterfaceEntry(&mut interface) },
        "Не удалось настроить адаптер VPN",
    )?;
    add_address(index, ipv4_socket(address), 30)
}

fn set_dns(index: u32, enable: bool) -> Result<(), String> {
    use windows_sys::core::GUID;
    use windows_sys::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress};
    // iphlpapi is already imported. Resolve this newer API at runtime for older Windows 10.
    let module = unsafe { GetModuleHandleW(windows_sys::w!("iphlpapi.dll")) };
    if !module.is_null() {
        if let Some(proc) =
            unsafe { GetProcAddress(module, c"SetInterfaceDnsSettings".as_ptr().cast()) }
        {
            type SetDns = unsafe extern "system" fn(GUID, *const DNS_INTERFACE_SETTINGS) -> u32;
            let set: SetDns = unsafe { std::mem::transmute(proc) };
            let mut luid = Default::default();
            let mut guid = GUID::from_u128(0);
            check_network(
                unsafe { ConvertInterfaceIndexToLuid(index, &mut luid) },
                "VPN LUID",
            )?;
            check_network(
                unsafe { ConvertInterfaceLuidToGuid(&luid, &mut guid) },
                "VPN GUID",
            )?;
            let value = if enable { "1.1.1.1,1.0.0.1" } else { "" };
            let mut servers: Vec<u16> = value.encode_utf16().chain(Some(0)).collect();
            let settings = DNS_INTERFACE_SETTINGS {
                Version: DNS_INTERFACE_SETTINGS_VERSION1,
                Flags: DNS_SETTING_NAMESERVER as u64,
                NameServer: servers.as_mut_ptr(),
                ..Default::default()
            };
            if unsafe { set(guid, &settings) } == 0 {
                return Ok(());
            }
        }
    }
    let option = if enable {
        "-ServerAddresses @('1.1.1.1','1.0.0.1')"
    } else {
        "-ResetServerAddresses"
    };
    powershell(&format!(
        "Set-DnsClientServerAddress -InterfaceIndex {index} {option}"
    ))
    .map(|_| ())
}

/// Bind the encrypted resolver to the same uplink as the SSH transport.
/// The per-app virtual adapter explicitly excludes this endpoint.
pub(crate) fn uplink_name(server: Ipv4Addr) -> Result<String, String> {
    use windows_sys::Win32::NetworkManagement::IpHelper::ConvertInterfaceLuidToAlias;
    let route = Routes::best_path(server)?;
    let mut name = [0u16; 257];
    let status = unsafe {
        ConvertInterfaceLuidToAlias(&route.InterfaceLuid, name.as_mut_ptr(), name.len())
    };
    if status != 0 {
        return Err(io::Error::from_raw_os_error(status as i32).to_string());
    }
    let end = name.iter().position(|&x| x == 0).unwrap_or(name.len());
    String::from_utf16(&name[..end]).map_err(|e| e.to_string())
}

impl Routes {
    fn new(index: u32, server: Ipv4Addr) -> Self {
        Self {
            index,
            server,
            bypass: None,
            filtered: Vec::new(),
        }
    }

    fn best_path(server: Ipv4Addr) -> Result<MIB_IPFORWARD_ROW2, String> {
        let mut best = MIB_IPFORWARD_ROW2::default();
        let mut source = SOCKADDR_INET::default();
        let destination = ipv4_socket(server);
        let status = unsafe {
            GetBestRoute2(
                std::ptr::null(),
                0,
                std::ptr::null(),
                &destination,
                0,
                &mut best,
                &mut source,
            )
        };
        if status != 0 {
            return Err(format!(
                "Нет маршрута до SSH-сервера: {}",
                io::Error::from_raw_os_error(status as i32)
            ));
        }
        Ok(best)
    }

    fn bypass_row(server: Ipv4Addr, best: &MIB_IPFORWARD_ROW2) -> Option<MIB_IPFORWARD_ROW2> {
        // Never take ownership of an existing host route.
        if best.DestinationPrefix.PrefixLength == 32 {
            return None;
        }
        let mut row = MIB_IPFORWARD_ROW2::default();
        unsafe { InitializeIpForwardEntry(&mut row) };
        row.InterfaceLuid = best.InterfaceLuid;
        row.InterfaceIndex = best.InterfaceIndex;
        row.NextHop = best.NextHop;
        row.DestinationPrefix.Prefix = ipv4_socket(server);
        row.DestinationPrefix.PrefixLength = 32;
        row.Metric = 427;
        row.Protocol = MIB_IPPROTO_NETMGMT;
        Some(row)
    }

    fn ensure_bypass(&mut self) -> Result<(), String> {
        let best = Self::best_path(self.server)?;
        if best.InterfaceIndex == self.index {
            return Err("Маршрут до SSH-сервера проходит через сам VPN.".into());
        }
        let Some(row) = Self::bypass_row(self.server, &best) else {
            return Ok(());
        };
        let status = unsafe { CreateIpForwardEntry2(&row) };
        if status != 0 {
            return Err(format!(
                "Не удалось создать маршрут SSH: {}",
                io::Error::from_raw_os_error(status as i32)
            ));
        }
        self.bypass = Some(row);
        Ok(())
    }

    fn apply(
        &mut self,
        client_address: Ipv4Addr,
        split: Option<&[Ipv4Prefix]>,
        filtered: Option<&[(Ipv4Addr, u8)]>,
        cancelled: &AtomicBool,
        log: Log,
    ) -> Result<(), String> {
        let index = self.index;
        if split.is_none_or(|routes| routes.iter().any(|route| route.contains(self.server))) {
            log.step("configure_ssh_bypass", || self.ensure_bypass())?;
        }
        log.step("configure_windows_network", || {
            configure_interface(index, client_address)
        })?;
        if split.is_none() {
            log.step("configure_ipv6", || {
                add_address(index, ipv6_socket(VPN_V6), 64)?;
                check_network(
                    unsafe { CreateIpForwardEntry2(&ipv6_route(index)) },
                    "Не удалось настроить маршрут IPv6",
                )
            })?;
            log.step("configure_dns", || set_dns(index, true))?;
        }
        let split_rows = split.map(|routes| {
            routes
                .iter()
                .map(|prefix| prefix.parts())
                .collect::<Vec<_>>()
        });
        let defaults = [(Ipv4Addr::UNSPECIFIED, 1), (Ipv4Addr::new(128, 0, 0, 0), 1)];
        let prefixes = split_rows.as_deref().or(filtered).unwrap_or(&defaults);
        self.filtered.reserve(prefixes.len());
        log.step("apply_ipv4_routes", || {
            for &(address, length) in prefixes {
                if cancelled.load(Ordering::Acquire) {
                    return Err("Подключение отменено.".into());
                }
                if length == 32 && address == self.server {
                    continue;
                }
                let mut row = MIB_IPFORWARD_ROW2::default();
                // Windows supplies the route lifetimes and other default fields.
                unsafe { InitializeIpForwardEntry(&mut row) };
                row.InterfaceIndex = index;
                row.DestinationPrefix.Prefix = ipv4_socket(address);
                row.DestinationPrefix.PrefixLength = length;
                row.NextHop = ipv4_socket(Ipv4Addr::UNSPECIFIED);
                row.Metric = 1;
                row.Protocol = MIB_IPPROTO_NETMGMT;
                let result = unsafe { CreateIpForwardEntry2(&row) };
                if result != 0 {
                    return Err(format!(
                        "Не удалось добавить маршрут {address}/{length}: {}",
                        io::Error::from_raw_os_error(result as i32)
                    ));
                }
                self.filtered.push(row);
            }
            Ok(())
        })
    }

    fn remove_session_config(
        &mut self,
        address: Ipv4Addr,
        full_tunnel: bool,
        log: Log,
    ) -> Result<(), String> {
        let index = self.index;
        // Restore IPv4 connectivity before waiting for DNS and the IPv6 guard.
        let routes = log.step("remove_ipv4_routes", || self.remove());
        let remove_address = |address| {
            let entry = MIB_UNICASTIPADDRESS_ROW {
                InterfaceIndex: index,
                Address: address,
                ..Default::default()
            };
            Self::deleted(unsafe { DeleteUnicastIpAddressEntry(&entry) }, "адрес VPN")
        };
        let ipv4 = remove_address(ipv4_socket(address));
        if !full_tunnel {
            return routes.and(ipv4);
        }
        let dns = log.step("reset_dns", || set_dns(index, false));
        let ipv6 = log.step("remove_ipv6", || {
            let route = Self::deleted(
                unsafe { DeleteIpForwardEntry2(&ipv6_route(index)) },
                "маршрут IPv6",
            );
            route.and(remove_address(ipv6_socket(VPN_V6)))
        });
        routes.and(ipv4).and(dns).and(ipv6)
    }

    fn deleted(status: u32, kind: &str) -> Result<(), String> {
        use windows_sys::Win32::Foundation::{ERROR_FILE_NOT_FOUND, ERROR_NOT_FOUND};
        match status {
            0 | ERROR_NOT_FOUND | ERROR_FILE_NOT_FOUND => Ok(()),
            code => Err(format!(
                "Не удалось удалить {kind}: {}",
                io::Error::from_raw_os_error(code as i32)
            )),
        }
    }

    fn remove(&mut self) -> Result<(), String> {
        let mut result = Ok(());
        for row in self.filtered.drain(..).rev() {
            let status = unsafe { DeleteIpForwardEntry2(&row) };
            if result.is_ok() {
                result = Self::deleted(status, "маршрут IPv4");
            }
        }
        if let Some(mut row) = self.bypass {
            let metric = row.Metric;
            let mut status = unsafe { GetIpForwardEntry2(&mut row) };
            // Only delete the same route if it still has our metric and protocol.
            if status == 0 && row.Metric == metric && row.Protocol == MIB_IPPROTO_NETMGMT {
                status = unsafe { DeleteIpForwardEntry2(&row) };
            }
            Self::deleted(status, "маршрут SSH")?;
            self.bypass = None;
        }
        result
    }
}

impl Drop for Routes {
    fn drop(&mut self) {
        let _ = self.remove();
    }
}

pub(crate) fn powershell(script: &str) -> Result<String, String> {
    powershell_timeout(script, Duration::from_secs(20))
}

pub(crate) fn powershell_timeout(script: &str, timeout: Duration) -> Result<String, String> {
    let bootstrap = r"
        [Console]::InputEncoding = [Text.UTF8Encoding]::new($false)
        [Console]::OutputEncoding = [Text.UTF8Encoding]::new($false)
        $ErrorActionPreference = 'Stop'
        try {
            & ([scriptblock]::Create([Console]::In.ReadToEnd()))
        } catch {
            [Console]::Error.WriteLine($_.Exception.Message)
            exit 1
        }
    ";
    let mut process = Command::new(system_program(r"WindowsPowerShell\v1.0\powershell.exe")?)
        .creation_flags(0x0800_0000)
        .args(["-NoProfile", "-NonInteractive", "-Command"])
        .arg(bootstrap)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| e.to_string())?;
    let mut input = process.stdin.take().expect("piped PowerShell stdin");
    let bytes = script.as_bytes().to_owned();
    let writer = thread::spawn(move || input.write_all(&bytes));
    let output = bounded_output(process, timeout, &AtomicBool::new(false))?;
    let write = writer
        .join()
        .map_err(|_| "Ошибка передачи команды PowerShell.")?;
    if !output.status.success() {
        return Err(format!(
            "Ошибка PowerShell: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    write.map_err(|e| e.to_string())?;
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vpn_stream_starts_with_a_packet_greeting() {
        for multi_session in [false, true] {
            let mut stream = Vec::new();
            let address = if multi_session {
                stream.extend_from_slice(MULTI_HELLO);
                stream.extend_from_slice(&[172, 31, 252, 6]);
                Ipv4Addr::new(172, 31, 252, 6)
            } else {
                stream.extend_from_slice(HELLO);
                Ipv4Addr::new(172, 31, 255, 2)
            };
            stream.extend_from_slice(&20_u16.to_be_bytes());
            let mut packet = [0; 20];
            packet[0] = 0x45;
            stream.extend_from_slice(&packet);
            let (greetings, received) = mpsc::channel();
            let (frames, packets) = mpsc::sync_channel(2);

            read_packets(stream.as_slice(), greetings, frames);

            assert_eq!(received.recv().unwrap().unwrap(), address);
            assert_eq!(packets.recv().unwrap().unwrap(), packet);
        }
    }

    #[test]
    fn vpn_rejects_the_retired_server_install_request() {
        assert!(read_greeting(&mut b"SSHVPN0\n".as_slice()).is_err());
    }

    #[test]
    fn multi_vpn_rejects_addresses_outside_session_slots() {
        for address in [[172, 31, 252, 5], [172, 31, 255, 2]] {
            let stream = [MULTI_HELLO.as_slice(), &address].concat();
            assert!(read_greeting(&mut stream.as_slice()).is_err());
        }
    }

    #[test]
    fn ipv6_guard_uses_the_same_keys_for_setup_and_cleanup() {
        let row = ipv6_route(77);
        assert_eq!(row.InterfaceIndex, 77);
        assert_eq!(row.DestinationPrefix.PrefixLength, 3);
        assert_eq!(
            unsafe { row.DestinationPrefix.Prefix.Ipv6.sin6_addr.u.Byte },
            "2000::".parse::<std::net::Ipv6Addr>().unwrap().octets()
        );
        assert_eq!(unsafe { row.NextHop.Ipv6.sin6_addr.u.Byte }, [0; 16]);
        assert_eq!(VPN_V6.to_string(), "fd53:5353:4856::2");
        assert!(Routes::deleted(0, "test").is_ok());
        assert!(Routes::deleted(5, "test").is_err());
    }

    #[test]
    fn bypass_preserves_existing_routes_and_uses_physical_gateway() {
        let mut path = Routes::best_path(Ipv4Addr::LOCALHOST).unwrap();
        let server = Ipv4Addr::new(192, 0, 2, 1);
        path.DestinationPrefix.PrefixLength = 32;
        assert!(Routes::bypass_row(server, &path).is_none());
        path.DestinationPrefix.PrefixLength = 0;
        path.NextHop = ipv4_socket(Ipv4Addr::new(192, 0, 2, 254));
        let row = Routes::bypass_row(server, &path).unwrap();
        assert_eq!(row.InterfaceIndex, path.InterfaceIndex);
        assert_eq!(row.DestinationPrefix.PrefixLength, 32);
        assert_eq!(
            unsafe { row.NextHop.Ipv4.sin_addr.S_un.S_addr }.to_ne_bytes(),
            [192, 0, 2, 254]
        );
        assert_eq!(
            unsafe { row.DestinationPrefix.Prefix.Ipv4.sin_addr.S_un.S_addr }.to_ne_bytes(),
            server.octets()
        );
    }

    #[test]
    fn adapter_name_is_sanitized_before_creation() {
        assert_eq!(
            adapter_label(" Дом/ПК ", Ipv4Addr::LOCALHOST),
            "Дом ПК — 127.0.0.1"
        );
        assert!(available_name("Дом", Ipv4Addr::LOCALHOST, 42)
            .unwrap()
            .starts_with("Дом"));
    }

    #[test]
    fn cancelled_download_worker_stops_its_child() {
        let child = Command::new(system_program("cmd.exe").unwrap())
            .creation_flags(0x0800_0000)
            .args(["/d", "/c", "set /p input="])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        assert!(
            bounded_output(child, Duration::from_secs(30), &AtomicBool::new(true))
                .unwrap_err()
                .contains("отменено")
        );
    }

    #[test]
    fn powershell_stops_at_deadline() {
        let start = Instant::now();
        assert!(
            powershell_timeout("Start-Sleep -Seconds 30", Duration::from_millis(180))
                .unwrap_err()
                .contains("Превышено")
        );
        assert!(start.elapsed() < Duration::from_secs(5));
    }

    #[test]
    fn powershell_runs_multiline_scripts_and_reports_utf8_errors() {
        let output =
            powershell("$value = 'проверка'\nif ($value) { [Console]::WriteLine($value) }")
                .unwrap();
        assert_eq!(output.trim(), "проверка");

        let error = powershell("throw 'Ошибка маршрута'").unwrap_err();
        assert!(error.contains("Ошибка маршрута"), "{error}");
    }
}
