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
        Arc,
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
                let link = authorize(
                    json!({"mode":"ssh","endpoint":ip,"address":address,"routes":routes}),
                    &stop,
                )?;
                let mut to_ssh = ssh.0.stdin.take().unwrap();
                let mut upstream = link.try_clone().map_err(err)?;
                let mut downstream = link.try_clone().map_err(err)?;
                let tx = thread::spawn(move || io::copy(&mut stdout, &mut upstream));
                let rx = thread::spawn(move || io::copy(&mut downstream, &mut to_ssh));
                ready.store(true, Ordering::Release);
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
fn authorize(request: serde_json::Value, stop: &AtomicBool) -> Result<UnixStream, String> {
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
    if response != b"ready" {
        return Err(String::from_utf8_lossy(&response).into_owned());
    }
    stream.set_read_timeout(None).map_err(err)?;
    Ok(stream)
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

pub struct Session {
    worker: Option<JoinHandle<Result<(), String>>>,
    stop: Arc<AtomicBool>,
    ready: Arc<AtomicBool>,
}
impl Session {
    fn open(
        job: impl FnOnce(Arc<AtomicBool>, Arc<AtomicBool>) -> Result<(), String> + Send + 'static,
    ) -> Self {
        let (stop, ready) = (
            Arc::new(AtomicBool::new(false)),
            Arc::new(AtomicBool::new(false)),
        );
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
            let mut stream = authorize(request, &stop)?;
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
            ready.store(true, Ordering::Release);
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
        self.ready.load(Ordering::Acquire)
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
