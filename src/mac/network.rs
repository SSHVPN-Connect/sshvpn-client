use crate::{
    profiles::Ipv4Prefix,
    tunnel::{pin_host, ssh_command, ssh_error},
    Ipv4Routing,
};
use serde_json::json;
use std::{
    io::{self, BufRead, Read, Write},
    net::{Shutdown, ToSocketAddrs},
    os::{
        fd::AsRawFd,
        unix::{
            fs::{FileTypeExt, MetadataExt},
            net::UnixStream,
        },
    },
    path::PathBuf,
    process::{Child, Command, Stdio},
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, OnceLock,
    },
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

pub mod vpn {
    use super::*;
    #[derive(Clone, Default)]
    pub struct AdapterCache;
    impl AdapterCache {
        pub fn remove(&self, _: u128) {}
    }
    pub struct Vpn(pub Session);
    impl Vpn {
        pub fn start(
            config: crate::vpn_common::VpnConfig,
            _: AdapterCache,
        ) -> Result<Self, String> {
            let crate::vpn_common::VpnConfig {
                profile: p,
                password_auth: password,
                password: secret,
                split,
                ru_cache: ru,
                ..
            } = config;
            p.validate()?;
            Ok(Self(Session::open(move |stop, ready| {
                let routes = prefixes(split, ru, &stop)?;
                let ip = (p.server.as_str(), 22)
                    .to_socket_addrs()
                    .map_err(err)?
                    .find(|a| a.is_ipv4())
                    .ok_or("IPv4 address required")?
                    .ip();
                let (mut cmd, mut diag) = ssh_command(&p, password, secret)?;
                let _pin = pin_host(&mut cmd, &p)?;
                let remote = if p.is_invited() {
                    "ssh-tunnel-vpn-v2"
                } else {
                    "exec /usr/local/libexec/ssh-tunnel-vpn --multi"
                };
                let mut ssh = Managed(
                    cmd.args([
                        "-4",
                        "-o",
                        &format!("HostKeyAlias={}", p.server),
                        "--",
                        &ip.to_string(),
                        remote,
                    ])
                    .stdin(Stdio::piped())
                    .stdout(Stdio::piped())
                    .spawn()
                    .map_err(err)?,
                );
                let mut stdout = ssh.0.stdout.take().unwrap();
                let greeting =
                    thread::spawn(move || read_greeting(&mut stdout).map(|a| (a, stdout)));
                let start = Instant::now();
                while !greeting.is_finished() {
                    if stop.load(Ordering::Acquire) {
                        return Ok(());
                    }
                    if start.elapsed() > Duration::from_secs(25) {
                        return Err("SSH handshake timed out".into());
                    }
                    thread::sleep(Duration::from_millis(40));
                }
                let (address, mut stdout) = greeting
                    .join()
                    .map_err(|_| "SSH")?
                    .map_err(|e| ssh_error(&mut diag, e.to_string()))?;
                let (link, interface) = authorize(
                    json!({"mode":"ssh","endpoint":ip,"address":address,"routes":routes}),
                    &stop,
                )?;
                let mut to_ssh = ssh.0.stdin.take().unwrap();
                let mut upstream = link.try_clone().map_err(err)?;
                let mut downstream = link.try_clone().map_err(err)?;
                let tx = thread::spawn(move || io::copy(&mut stdout, &mut upstream));
                let rx = thread::spawn(move || io::copy(&mut downstream, &mut to_ssh));
                let _ = ready.set(interface);
                while !stop.load(Ordering::Acquire) && !tx.is_finished() && !rx.is_finished() {
                    thread::sleep(Duration::from_millis(50))
                }
                let _ = link.shutdown(Shutdown::Both);
                let _ = ssh.0.kill();
                let _ = tx.join();
                let _ = rx.join();
                if stop.load(Ordering::Acquire) {
                    Ok(())
                } else {
                    Err(ssh_error(&mut diag, "SSH VPN connection closed".into()))
                }
            })))
        }
        pub fn poll(&mut self) -> Result<(), String> {
            self.0.poll()
        }
        pub fn stop(&mut self) -> io::Result<()> {
            self.0.stop()
        }
        pub fn is_ready(&self) -> bool {
            self.0.is_ready()
        }
        pub fn is_configuring_adapter(&self) -> bool {
            !self.is_ready()
        }
    }
    pub(crate) use crate::vpn_common::bounded_output;
    use crate::vpn_common::read_greeting;
}
pub mod awg {
    use super::*;
    pub type Tunnel = Session;
    pub fn validate(config: &str) -> Result<String, String> {
        if config.len() > 65536 {
            return Err("AWG configuration too large".into());
        }
        let mut child = Managed(
            Command::new(engine()?)
                .arg("--check")
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .spawn()
                .map_err(err)?,
        );
        child
            .0
            .stdin
            .take()
            .unwrap()
            .write_all(config.as_bytes())
            .map_err(err)?;
        let mut host = String::new();
        child
            .0
            .stdout
            .take()
            .unwrap()
            .read_to_string(&mut host)
            .map_err(err)?;
        if !child.0.wait().map_err(err)?.success() || host.trim().is_empty() {
            return Err("AWG: invalid or unsupported single-peer IPv4 configuration".into());
        }
        Ok(host.trim().into())
    }
}
fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}
fn prefixes(
    routes: Option<Vec<Ipv4Prefix>>,
    ru: Option<PathBuf>,
    stop: &AtomicBool,
) -> Result<Vec<String>, String> {
    let ranges = ru
        .map(|d| crate::ru_ranges::load_cancellable(&d, stop))
        .transpose()?;
    if let Some(r) = routes {
        if let Some(x) = ranges {
            x.validate_included(&r)?
        }
        return Ok(r.iter().map(ToString::to_string).collect());
    }
    Ok(match ranges {
        Some(x) => x
            .non_ru_prefixes()
            .into_iter()
            .map(|(a, b)| format!("{a}/{b}"))
            .collect(),
        None => vec![],
    })
}
fn engine() -> Result<PathBuf, String> {
    Ok(std::env::current_exe()
        .map_err(err)?
        .with_file_name("ssh-tunnel-net"))
}
struct Managed(Child);
impl Drop for Managed {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}
fn authorize(
    request: serde_json::Value,
    stop: &AtomicBool,
) -> Result<(UnixStream, Option<u32>), String> {
    const SOCKET: &str = "/private/var/run/com.sshvpn-connect.network.sock";
    const SERVICE:&str="Сетевая служба SSH Tunnel недоступна. Установите приложение из PKG и разрешите фоновую службу в настройках macOS.";
    if stop.load(Ordering::Acquire) {
        return Err("Cancelled".into());
    }
    // The socket lives in a root-only directory. Wait for the service to verify
    // this process before sending profile data, including on a version mismatch.
    let meta = std::fs::symlink_metadata(SOCKET).map_err(|_| SERVICE)?;
    if !meta.file_type().is_socket() || meta.uid() != 0 {
        return Err(SERVICE.into());
    }
    let mut stream = UnixStream::connect(SOCKET).map_err(|_| SERVICE)?;
    let start = Instant::now();
    stream
        .set_read_timeout(Some(Duration::from_millis(200)))
        .map_err(err)?;
    let mut ack = [0];
    loop {
        if stop.load(Ordering::Acquire) {
            return Err("Cancelled".into());
        }
        match stream.read(&mut ack) {
            Ok(1) if ack[0] == 1 => break,
            Err(e)
                if matches!(
                    e.kind(),
                    io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut
                ) && start.elapsed() < Duration::from_secs(15) =>
            {
                continue
            }
            _ => return Err(SERVICE.into()),
        }
    }
    stream
        .set_write_timeout(Some(Duration::from_secs(10)))
        .map_err(err)?;
    writeln!(stream, "{request}").map_err(err)?;
    stream
        .set_read_timeout(Some(Duration::from_millis(200)))
        .map_err(err)?;
    let mut response = Vec::new();
    while response.len() < 160 {
        if stop.load(Ordering::Acquire) || start.elapsed() > Duration::from_secs(180) {
            return Err("Network setup cancelled or timed out".into());
        }
        let mut b = [0];
        match stream.read(&mut b) {
            Ok(0) => return Err("Network helper closed unexpectedly".into()),
            Ok(_) if b[0] == 10 => break,
            Ok(_) => response.push(b[0]),
            Err(e)
                if matches!(
                    e.kind(),
                    io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut
                ) =>
            {
                continue
            }
            Err(e) => return Err(err(e)),
        }
    }
    let interface = ready_interface(&response)?;
    stream.set_read_timeout(None).map_err(err)?;
    Ok((stream, interface))
}

// The helper knows the exact utun even for split routing and concurrent VPNs.
fn ready_interface(response: &[u8]) -> Result<Option<u32>, String> {
    if response == b"ready" {
        return Ok(None); // Older helper, no counters.
    }
    let Some(name) = response.strip_prefix(b"ready ") else {
        return Err(String::from_utf8_lossy(response).into_owned());
    };
    if name.len() >= libc::IFNAMSIZ
        || !name.strip_prefix(b"utun").is_some_and(|n| !n.is_empty() && n.iter().all(u8::is_ascii_digit))
    {
        return Err("Invalid tunnel interface".into());
    }
    let name = std::ffi::CString::new(name).map_err(err)?;
    // SAFETY: name is a live NUL-terminated interface name.
    let index = unsafe { libc::if_nametoindex(name.as_ptr()) };
    Ok((index != 0).then_some(index))
}

fn interface_bytes(index: u32) -> Option<[u64; 2]> {
    let mut mib = [
        libc::CTL_NET, libc::PF_LINK, libc::NETLINK_GENERIC,
        libc::IFMIB_IFDATA, index.try_into().ok()?, libc::IFDATA_GENERAL,
    ];
    let mut data = std::mem::MaybeUninit::<libc::ifmibdata>::zeroed();
    let mut len = std::mem::size_of::<libc::ifmibdata>();
    // SAFETY: sysctl receives a writable buffer of the advertised size and
    // no new value. Only read the structure after a complete response.
    let status = unsafe {
        libc::sysctl(
            mib.as_mut_ptr(), mib.len() as _, data.as_mut_ptr().cast(),
            &mut len, std::ptr::null_mut(), 0,
        )
    };
    if status != 0 || len != std::mem::size_of::<libc::ifmibdata>() {
        return None;
    }
    // SAFETY: IFDATA_GENERAL returned a complete ifmibdata.
    let data = unsafe { data.assume_init() };
    if !data.ifmd_name.map(|c| c as u8).starts_with(b"utun") {
        return None;
    }
    Some([data.ifmd_data.ifi_ibytes, data.ifmd_data.ifi_obytes])
}
// Keep both halves open until the helper has restored routes and ZapretMac.
// The acknowledgement is a line. EOF is reserved for an unexpected exit.
fn disconnect(stream: &mut UnixStream) -> Result<(), String> {
    let missing = || "Не удалось подтвердить восстановление сети.".to_owned();
    stream
        .set_read_timeout(Some(Duration::from_secs(22)))
        .map_err(|_| missing())?;
    stream.write_all(b"S").map_err(|_| missing())?;
    let mut status = String::new();
    io::BufReader::new(stream.take(512))
        .read_line(&mut status)
        .map_err(|_| missing())?;
    if !status.ends_with('\n') || status.trim().is_empty() {
        return Err(missing());
    }
    match status.trim() {
        "stopped" => Ok(()),
        error => Err(error.to_owned()),
    }
}

type Ready = Arc<OnceLock<Option<u32>>>;

pub struct Session {
    worker: Option<JoinHandle<Result<(), String>>>,
    stop: Arc<AtomicBool>,
    ready: Ready,
}
impl Session {
    fn open(
        job: impl FnOnce(Arc<AtomicBool>, Ready) -> Result<(), String> + Send + 'static,
    ) -> Self {
        let stop = Arc::new(AtomicBool::new(false));
        let ready = Arc::new(OnceLock::new());
        let (s, r) = (stop.clone(), ready.clone());
        Self {
            worker: Some(thread::spawn(move || job(s, r))),
            stop,
            ready,
        }
    }
    pub fn start(
        config: String,
        routing: Ipv4Routing,
        dir: PathBuf,
        vless: bool,
    ) -> Result<Self, String> {
        let split = routing.routes()?;
        Ok(Self::open(move |stop, ready| {
            let routes = prefixes(split, routing.exclude_ru.then_some(dir), &stop)?;
            let mut prepared = None;
            let request = if vless && config.starts_with('{') {
                let b = crate::vless::xray::Prepared::new(&config)?;
                let req = json!({"mode":"vless","bridge":b.request,"routes":routes,"split":routing.split});
                prepared = Some(b);
                req
            } else if vless {
                let cfg = crate::vless::configuration(&config, &routes, routing.split)?;
                json!({"mode":"vless","outbound":cfg["outbounds"][0],"routes":routes,"split":routing.split})
            } else {
                json!({"mode":"awg","config":config,"routes":routes,"split":routing.split})
            };
            let (mut stream, interface) = authorize(request, &stop)?;
            let mut bridge = match prepared.map(|b| b.connect(&stop)).transpose() {
                Ok(b) => b,
                Err(error) => {
                    disconnect(&mut stream)?;
                    return if stop.load(Ordering::Acquire) {
                        Ok(())
                    } else {
                        Err(error)
                    };
                }
            };
            let _ = ready.set(interface);
            while !stop.load(Ordering::Acquire) {
                if bridge.as_mut().is_some_and(|b| b.stopped()) {
                    disconnect(&mut stream)?;
                    return Err("Xray завершил работу.".into());
                }
                let mut p = libc::pollfd {
                    fd: stream.as_raw_fd(),
                    events: libc::POLLIN,
                    revents: 0,
                };
                let n = unsafe { libc::poll(&mut p, 1, 100) };
                if n > 0 {
                    return Err("Network helper stopped".into());
                }
                if n < 0 && io::Error::last_os_error().kind() != io::ErrorKind::Interrupted {
                    return Err(err(io::Error::last_os_error()));
                }
            }
            disconnect(&mut stream)
        }))
    }
    pub fn poll(&mut self) -> Result<(), String> {
        if self.worker.as_ref().is_some_and(|t| t.is_finished()) {
            return self
                .worker
                .take()
                .unwrap()
                .join()
                .map_err(|_| "Network worker stopped")?;
        }
        Ok(())
    }
    pub fn is_ready(&self) -> bool {
        self.ready.get().is_some()
    }
    pub(crate) fn traffic_bytes(&self) -> Option<[u64; 2]> {
        interface_bytes((*self.ready.get()?)?)
    }
    pub fn stop(&mut self) -> io::Result<()> {
        self.stop.store(true, Ordering::Release);
        if let Some(worker) = self.worker.take() {
            match worker.join() {
                Ok(Err(message))
                    if message.contains("ZapretMac") || message.contains("восстановление сети") =>
                {
                    return Err(io::Error::other(message))
                }
                Err(_) => return Err(io::Error::other("Network worker stopped")),
                _ => {}
            }
        }
        Ok(())
    }
}
impl Drop for Session {
    fn drop(&mut self) {
        let _ = self.stop();
    }
}

#[cfg(test)]
mod disconnect_tests {
    use super::*;

    #[test]
    fn only_meter_the_reported_tunnel() {
        assert_eq!(ready_interface(b"ready").unwrap(), None);
        for bad in ["ready en0", "ready utun", "ready utun0 extra", "failed"] {
            assert!(ready_interface(bad.as_bytes()).is_err());
        }
        if let Ok(name) = std::env::var("SSH_TUNNEL_TEST_UTUN") {
            let index = ready_interface(format!("ready {name}").as_bytes()).unwrap().unwrap();
            let first = interface_bytes(index).unwrap();
            thread::sleep(Duration::from_secs(1));
            let second = interface_bytes(index).unwrap();
            eprintln!("{name}: {first:?} -> {second:?}");
            assert!(second[0] >= first[0] && second[1] >= first[1]);
        }
    }

    fn exchange(reply: &'static [u8]) -> Result<(), String> {
        let (mut client, mut helper) = UnixStream::pair().unwrap();
        let worker = thread::spawn(move || {
            let mut signal = [0];
            helper.read_exact(&mut signal).unwrap();
            assert_eq!(signal, *b"S");
            helper.write_all(reply).unwrap();
            if reply.ends_with(b"\n") {
                helper
                    .set_read_timeout(Some(Duration::from_secs(2)))
                    .unwrap();
                assert_eq!(helper.read(&mut signal).unwrap(), 0);
            }
        });
        let result = disconnect(&mut client);
        drop(client);
        worker.join().unwrap();
        result
    }

    #[test]
    fn normal_disconnect_without_waiting_for_eof() {
        assert_eq!(exchange(b"stopped\n"), Ok(()));
    }

    #[test]
    fn restore_error_is_preserved() {
        assert_eq!(
            exchange(b"ZapretMac error\n"),
            Err("ZapretMac error".into())
        );
    }

    #[test]
    fn incomplete_ack_is_not_success() {
        assert!(exchange(b"").is_err());
        assert!(exchange(b"stopped").is_err());
    }
}
