use super::*;
use std::os::windows::ffi::OsStrExt;
use std::path::Path;
use windows_sys::{core::GUID, Win32::NetworkManagement::WindowsFilteringPlatform::*};

const NAME: &str = r"\\.\pipe\SshTunnelNetwork-KillSwitch-v1";

// Resolve paths in the unprivileged process. The service never opens a user-provided path.
pub(crate) fn app_id(path: &Path) -> Result<Vec<u8>, String> {
    let name: Vec<_> = path.as_os_str().encode_wide().chain([0]).collect();
    let mut blob = null_mut();
    unsafe {
        check(FwpmGetAppIdFromFileName0(name.as_ptr(), &mut blob))?;
        let bytes = std::slice::from_raw_parts((*blob).data, (*blob).size as usize).to_vec();
        FwpmFreeMemory0((&mut blob as *mut *mut FWP_BYTE_BLOB).cast());
        Ok(bytes)
    }
}

#[derive(Serialize, Deserialize)]
pub(crate) struct Policy {
    pub interface: u64,
    pub peer: Option<Ipv4Addr>,
    pub apps: Vec<Vec<u8>>,
    pub engines: Vec<Vec<u8>>,
}

impl Policy {
    fn valid(&self) -> bool {
        self.interface != 0
            && self.apps.len() <= crate::profiles::MAX_APPS
            && self.engines.len() <= 3
            && self.apps.is_empty() != self.engines.is_empty()
            && self
                .apps
                .iter()
                .chain(&self.engines)
                .all(|b| (4..=8192).contains(&b.len()) && b.len() % 2 == 0 && b.ends_with(&[0, 0]))
    }
}

#[derive(Default)]
pub(crate) struct Guard {
    pipe: Option<Channel>,
    local: Option<Session>,
}
// The synchronous WFP session is exclusively owned and never shared between threads.
unsafe impl Send for Engine {}
impl Guard {
    pub fn apply(&mut self, policy: Policy) -> Result<(), String> {
        if !policy.valid() {
            return Err("Invalid Kill Switch policy".into());
        }
        if crate::elevation::is_admin() {
            Session::replace(&mut self.local, policy)?;
            return Ok(());
        }
        if self.pipe.is_none() {
            self.pipe = Some(
                Channel::open(NAME, &STOP, Duration::from_secs(1)).map_err(|e| {
                    format!("Обновите службу SSH Tunnel Network через установщик. {e}")
                })?,
            );
        }
        let channel = self.pipe.as_mut().unwrap();
        let data = serde_json::to_vec(&policy).map_err(|e| e.to_string())?;
        if data.len() > MAX_REQUEST {
            return Err("Kill Switch: слишком много приложений".into());
        }
        channel.send(&data).map_err(|e| e.to_string())?;
        let response = channel
            .wait(4096, Duration::from_secs(10), &STOP)
            .map_err(|e| e.to_string())?;
        if response != b"ok" {
            return Err(String::from_utf8_lossy(&response).into_owned());
        }
        Ok(())
    }
    pub fn lost(&mut self) {
        if let Some(session) = self.local.as_mut() {
            session.lost = true;
        }
        if let Some(channel) = self.pipe.as_mut() {
            let _ = channel.send(b"lost");
        }
    }
    pub fn alive(&self) -> bool {
        self.local.is_some()
            || self.pipe.as_ref().is_some_and(|p| unsafe {
                PeekNamedPipe(
                    p.handle(),
                    null_mut(),
                    0,
                    null_mut(),
                    null_mut(),
                    null_mut(),
                ) != 0
            })
    }
}

use std::sync::atomic::AtomicU32;
static OWNER: AtomicU32 = AtomicU32::new(0);

pub(super) fn owner() -> u32 {
    OWNER.load(Ordering::Acquire)
}

fn trusted_session(pipe: HANDLE) -> Option<(u32, u32)> {
    let session = authorized_session(pipe)?;
    let mut pid = 0;
    if unsafe { GetNamedPipeClientProcessId(pipe, &mut pid) } == 0 {
        return None;
    }
    let process = console_process(session, pid)?;
    let mut image = vec![0u16; 32768];
    let mut length = image.len() as u32;
    if unsafe {
        QueryFullProcessImageNameW(process.as_raw_handle(), 0, image.as_mut_ptr(), &mut length)
    } == 0
    {
        return None;
    }
    let expected = std::env::current_exe().ok()?;
    String::from_utf16_lossy(&image[..length as usize])
        .eq_ignore_ascii_case(&expected.to_string_lossy())
        .then_some((session, pid))
}

pub(super) fn start_listener() -> io::Result<()> {
    let mut pipe = create_listener(NAME, &listener_acl())?;
    std::thread::Builder::new()
        .name("network-protection".into())
        .spawn(move || {
            while !STOP.load(Ordering::Acquire) {
                if pipe.accept() {
                    if let Some((session, pid)) = trusted_session(pipe.handle()) {
                        let mut current: Option<Session> = None;
                        while !STOP.load(Ordering::Acquire)
                            && session == unsafe { WTSGetActiveConsoleSessionId() }
                        {
                            match pipe.receive(MAX_REQUEST) {
                                Ok(Some(bytes)) if bytes == b"lost" => {
                                    if let Some(s) = current.as_mut() {
                                        s.lost = true
                                    }
                                }
                                Ok(Some(bytes)) => {
                                    let result = serde_json::from_slice::<Policy>(&bytes)
                                        .ok()
                                        .filter(Policy::valid)
                                        .ok_or("Invalid policy".to_string())
                                        .and_then(|policy| Session::replace(&mut current, policy));
                                    match result {
                                        Ok(()) => {
                                            OWNER.store(pid, Ordering::Release);
                                            if pipe.send(b"ok").is_err() {
                                                break;
                                            }
                                        }
                                        Err(e) => {
                                            if pipe.send(e.as_bytes()).is_err() {
                                                break;
                                            }
                                        }
                                    }
                                }
                                Ok(None) => std::thread::sleep(Duration::from_millis(30)),
                                Err(_) => break,
                            }
                        }
                        OWNER.store(0, Ordering::Release);
                        drop(current);
                    }
                    unsafe { DisconnectNamedPipe(pipe.handle()) };
                } else {
                    std::thread::sleep(Duration::from_millis(30))
                }
            }
        })?;
    Ok(())
}

fn check(code: u32) -> Result<(), String> {
    if code == 0 {
        Ok(())
    } else {
        Err(format!(
            "WFP 0x{code:08X}: {}",
            io::Error::from_raw_os_error(code as i32)
        ))
    }
}

// Windows can retry a DNS query even after the caller has timed out. On a
// fast manual disconnect following a failure, keep only the resolver fence
// until the outstanding retries expire. A new session supersedes that fence.
const DNS_RETRY_WINDOW: Duration = Duration::from_secs(12);
static GENERATION: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

const DNS_ALIAS: &str = "SSH Tunnel DNS";

fn resolver_config(uplink: &str) -> serde_json::Value {
    serde_json::json!({
        "log": {"level":"info"},
        "dns": {
            "servers": [{
                "type":"https", "tag":"doh", "bind_interface":uplink,
                "server":"1.1.1.1", "server_port":443, "path":"/dns-query",
                "tls":{"enabled":true, "server_name":"cloudflare-dns.com"}
            }],
            "final":"doh"
        },
        "inbounds":[{
            "type":"tun", "tag":"dns-tun", "interface_name":DNS_ALIAS,
            "address":["172.30.254.1/30","fd53:5353:4151::1/126"], "dns_mode":"native",
            "dns_address":["172.30.254.2","fd53:5353:4151::2"], "auto_route":false, "stack":"system"
        }],
        "outbounds":[{"type":"direct", "tag":"internet"}],
        "route":{"rules":[{"port":53, "action":"hijack-dns"},{"action":"reject"}]}
    })
}

// Use an on-link /30 only. The DNS adapter must not install a default route
// or forward arbitrary packets. TLS bootstrap never depends on Windows DNS.
struct Resolver {
    engine: crate::app_tunnel::Engine,
    interface: u64,
}

impl Resolver {
    fn start(peer: Ipv4Addr) -> Result<Self, String> {
        use windows_sys::Win32::NetworkManagement::IpHelper::ConvertInterfaceAliasToLuid;
        let alias = wide(DNS_ALIAS);
        let mut luid = Default::default();
        let mut engine =
            crate::app_tunnel::Engine::launch(resolver_config(&crate::vpn::uplink_name(peer)?))?;
        let deadline = Instant::now() + Duration::from_secs(6);
        let mut ready = false;
        while Instant::now() < deadline && !STOP.load(Ordering::Acquire) {
            ready |= engine.poll()?;
            if ready && unsafe { ConvertInterfaceAliasToLuid(alias.as_ptr(), &mut luid) } == 0 {
                return Ok(Self {
                    engine,
                    interface: unsafe { luid.Value },
                });
            }
            std::thread::sleep(Duration::from_millis(40));
        }
        Err("Не удалось запустить защищённый DNS".into())
    }
}
impl Drop for Resolver {
    fn drop(&mut self) {
        let _ = self.engine.stop();
    }
}

struct Session {
    _traffic: Engine,
    dns: Option<Engine>,
    resolver: Option<Resolver>,
    generation: u64,
    recovery: Option<Instant>,
    lost: bool,
}

impl Session {
    fn replace(slot: &mut Option<Self>, mut policy: Policy) -> Result<(), String> {
        let mut system = app_id(&crate::tunnel::system_program("svchost.exe")?)?;
        let apps = !policy.apps.is_empty();
        let mut resolver = None;
        let old = slot.as_ref().and_then(|s| s.resolver.as_ref());
        let vpn = policy.interface;
        if apps {
            policy.interface = if let Some(r) = old {
                r.interface
            } else {
                let r = Resolver::start(policy.peer.ok_or("Missing SSH endpoint")?)?;
                let luid = r.interface;
                resolver = Some(r);
                luid
            };
        }
        let dns = Engine::filters(&mut policy, Some(&mut system))?;
        policy.interface = vpn;
        let traffic = Engine::filters(&mut policy, None)?;
        if apps && resolver.is_none() {
            resolver = slot.as_mut().and_then(|s| s.resolver.take())
        }
        let generation = GENERATION.fetch_add(1, Ordering::AcqRel) + 1;
        *slot = Some(Self {
            _traffic: traffic,
            dns: Some(dns),
            resolver,
            generation,
            recovery: (slot.is_some() && !apps).then(Instant::now),
            lost: false,
        });
        Ok(())
    }
}
impl Drop for Session {
    fn drop(&mut self) {
        if self.resolver.is_some() {
            return;
        }
        let Some(at) = (if self.lost {
            Some(Instant::now())
        } else {
            self.recovery
        }) else {
            return;
        };
        let generation = self.generation;
        if at.elapsed() >= DNS_RETRY_WINDOW || GENERATION.load(Ordering::Acquire) != generation {
            return;
        }
        let dns = self.dns.take();
        let _ = std::thread::Builder::new()
            .name("dns-retry-window".into())
            .spawn(move || {
                while at.elapsed() < DNS_RETRY_WINDOW
                    && GENERATION.load(Ordering::Acquire) == generation
                    && !STOP.load(Ordering::Acquire)
                {
                    std::thread::sleep(Duration::from_millis(100));
                }
                drop(dns);
            });
    }
}

struct Engine(HANDLE);
impl Drop for Engine {
    fn drop(&mut self) {
        unsafe {
            FwpmEngineClose0(self.0);
        }
    }
}

impl Engine {
    fn filters(policy: &mut Policy, mut resolver: Option<&mut Vec<u8>>) -> Result<Self, String> {
        let mut handle = null_mut();
        let session = FWPM_SESSION0 {
            flags: FWPM_SESSION_FLAG_DYNAMIC,
            txnWaitTimeoutInMSec: 3000,
            ..Default::default()
        };
        let mut name = wide("SSH Tunnel Kill Switch");
        let key = GUID::from_u128(crate::vpn::new_adapter_id()?);
        let sub = FWPM_SUBLAYER0 {
            subLayerKey: key,
            displayData: FWPM_DISPLAY_DATA0 {
                name: name.as_mut_ptr(),
                description: null_mut(),
            },
            weight: 0x7000,
            ..Default::default()
        };
        // All pointers below stay valid until the synchronous WFP call returns.
        // Closing this dynamic session rolls back an unfinished transaction and removes filters.
        unsafe {
            check(FwpmEngineOpen0(null(), 10, null(), &session, &mut handle))?;
            let engine = Self(handle);
            check(FwpmTransactionBegin0(handle, 0))?;
            check(FwpmSubLayerAdd0(handle, &sub, null_mut()))?;
            for (i, layer) in [
                FWPM_LAYER_ALE_AUTH_CONNECT_V4,
                FWPM_LAYER_ALE_AUTH_CONNECT_V6,
                FWPM_LAYER_ALE_AUTH_RECV_ACCEPT_V4,
                FWPM_LAYER_ALE_AUTH_RECV_ACCEPT_V6,
            ]
            .into_iter()
            .enumerate()
            {
                let add = |permit: bool,
                           app: Option<&mut Vec<u8>>,
                           dns_port: u16|
                 -> Result<(), String> {
                    let mut rules = Vec::new();
                    let mut blob = FWP_BYTE_BLOB::default();
                    if let Some(bytes) = app {
                        blob.size = bytes.len() as u32;
                        blob.data = bytes.as_mut_ptr();
                        rules.push(FWPM_FILTER_CONDITION0 {
                            fieldKey: FWPM_CONDITION_ALE_APP_ID,
                            matchType: FWP_MATCH_EQUAL,
                            conditionValue: FWP_CONDITION_VALUE0 {
                                r#type: FWP_BYTE_BLOB_TYPE,
                                Anonymous: FWP_CONDITION_VALUE0_0 {
                                    byteBlob: &mut blob,
                                },
                            },
                        });
                    }
                    if let Some(ip) = policy.peer.filter(|_| permit) {
                        rules.push(FWPM_FILTER_CONDITION0 {
                            fieldKey: FWPM_CONDITION_IP_REMOTE_ADDRESS,
                            matchType: FWP_MATCH_EQUAL,
                            conditionValue: FWP_CONDITION_VALUE0 {
                                r#type: FWP_UINT32,
                                Anonymous: FWP_CONDITION_VALUE0_0 {
                                    uint32: u32::from(ip),
                                },
                            },
                        });
                    }
                    if dns_port != 0 {
                        rules.push(FWPM_FILTER_CONDITION0 {
                            fieldKey: FWPM_CONDITION_IP_REMOTE_PORT,
                            matchType: FWP_MATCH_EQUAL,
                            conditionValue: FWP_CONDITION_VALUE0 {
                                r#type: FWP_UINT16,
                                Anonymous: FWP_CONDITION_VALUE0_0 { uint16: dns_port },
                            },
                        });
                    }
                    if !permit {
                        rules.push(FWPM_FILTER_CONDITION0 {
                            fieldKey: FWPM_CONDITION_FLAGS,
                            matchType: FWP_MATCH_FLAGS_NONE_SET,
                            conditionValue: FWP_CONDITION_VALUE0 {
                                r#type: FWP_UINT32,
                                Anonymous: FWP_CONDITION_VALUE0_0 {
                                    uint32: FWP_CONDITION_FLAG_IS_LOOPBACK,
                                },
                            },
                        });
                        rules.push(FWPM_FILTER_CONDITION0 {
                            fieldKey: FWPM_CONDITION_IP_LOCAL_INTERFACE,
                            matchType: FWP_MATCH_NOT_EQUAL,
                            conditionValue: FWP_CONDITION_VALUE0 {
                                r#type: FWP_UINT64,
                                Anonymous: FWP_CONDITION_VALUE0_0 {
                                    uint64: &mut policy.interface,
                                },
                            },
                        });
                    }
                    let f = FWPM_FILTER0 {
                        layerKey: layer,
                        subLayerKey: key,
                        displayData: sub.displayData,
                        action: FWPM_ACTION0 {
                            r#type: if permit {
                                FWP_ACTION_PERMIT
                            } else {
                                FWP_ACTION_BLOCK
                            },
                            ..Default::default()
                        },
                        weight: FWP_VALUE0 {
                            r#type: FWP_UINT8,
                            Anonymous: FWP_VALUE0_0 {
                                uint8: if permit { 14 } else { 1 },
                            },
                        },
                        numFilterConditions: rules.len() as u32,
                        filterCondition: rules.as_mut_ptr(),
                        ..Default::default()
                    };
                    check(FwpmFilterAdd0(handle, &f, null_mut(), null_mut()))
                };
                let mut add = add;
                if let Some(app) = resolver.as_deref_mut() {
                    if i < 2 {
                        for port in [53, 853] {
                            add(false, Some(app), port)?;
                        }
                    }
                    continue;
                }
                for exe in &mut policy.engines {
                    if policy.peer.is_none() || i == 0 {
                        add(true, Some(exe), 0)?
                    }
                }
                if policy.apps.is_empty() {
                    add(false, None, 0)?
                }
                for exe in &mut policy.apps {
                    add(false, Some(exe), 0)?
                }
            }
            #[cfg(not(test))]
            check(FwpmTransactionCommit0(handle))?;
            #[cfg(test)]
            check(FwpmTransactionAbort0(handle))?;
            Ok(engine)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dns_adapter_has_no_default_route_or_plaintext_fallback() {
        let cfg = resolver_config("Ethernet");
        assert_eq!(cfg["dns"]["servers"][0]["bind_interface"], "Ethernet");
        assert_eq!(cfg["dns"]["servers"].as_array().unwrap().len(), 1);
        assert_eq!(cfg["dns"]["servers"][0]["type"], "https");
        assert_eq!(cfg["dns"]["servers"][0]["tls"]["enabled"], true);
        assert_eq!(cfg["inbounds"][0]["auto_route"], false);
        assert_eq!(cfg["route"]["rules"][1]["action"], "reject");
    }
    #[test]
    fn windows_app_ids_and_modes() {
        let id = app_id(&std::env::current_exe().unwrap()).unwrap();
        let mut p = Policy {
            interface: 1,
            peer: None,
            apps: vec![],
            engines: vec![],
        };
        assert!(!p.valid());
        p.apps.push(id.clone());
        assert!(p.valid());
        p.engines.push(id);
        assert!(!p.valid());
        p.apps.clear();
        assert!(p.valid());
        p.interface = 0;
        assert!(!p.valid());
    }
    #[test]
    #[ignore = "requires elevated Windows, aborts the transaction before activation"]
    fn validate_filters_without_commit() {
        assert!(crate::elevation::is_admin());
        let id = app_id(&std::env::current_exe().unwrap()).unwrap();
        for (apps, engines) in [(vec![id.clone()], vec![]), (vec![], vec![id])] {
            Engine::filters(
                &mut Policy {
                    interface: 1,
                    peer: None,
                    apps,
                    engines,
                },
                None,
            )
            .unwrap();
        }
    }
}
