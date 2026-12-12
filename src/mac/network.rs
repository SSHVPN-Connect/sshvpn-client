use crate::{
    profiles::Ipv4Prefix,
    tunnel::{pin_host, ssh_command, ssh_error, Profile},
    Ipv4Routing,
};
use serde_json::json;
use std::{
    fs,
    io::{self, Read, Write},
    net::{Shutdown, ToSocketAddrs},
    os::{
        fd::AsRawFd,
        unix::{
            fs::PermissionsExt,
            net::{UnixListener, UnixStream},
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
            p: Profile,
            _name: String,
            password: bool,
            secret: String,
            split: Option<Vec<Ipv4Prefix>>,
            ru: Option<PathBuf>,
            _: Option<u128>,
            _: AdapterCache,
        ) -> Result<Self, String> {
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
                let (link, mut helper) = authorize(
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
                finish(&mut helper);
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
fn finish(helper: &mut Managed) {
    let begin = Instant::now();
    while helper.0.try_wait().ok() == Some(None) && begin.elapsed() < Duration::from_secs(8) {
        thread::sleep(Duration::from_millis(40))
    }
}
fn authorize(
    request: serde_json::Value,
    stop: &AtomicBool,
) -> Result<(UnixStream, Managed), String> {
    if stop.load(Ordering::Acquire) {
        return Err("Cancelled".into());
    }
    let dir = tempfile::Builder::new()
        .prefix("st-")
        .tempdir_in("/private/tmp")
        .map_err(err)?;
    fs::set_permissions(dir.path(), fs::Permissions::from_mode(0o700)).map_err(err)?;
    let socket = dir.path().join("control");
    let listener = UnixListener::bind(&socket).map_err(err)?;
    listener.set_nonblocking(true).map_err(err)?;
    let mut helper=Managed(Command::new("/usr/bin/osascript").args(["-e","on run argv","-e",
    "do shell script (quoted form of (item 1 of argv) & \" \" & quoted form of (item 2 of argv)) with administrator privileges",
    "-e","end run","--"]).arg(engine()?).arg(&socket).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn().map_err(err)?);
    let start = Instant::now();
    let mut stream = loop {
        if stop.load(Ordering::Acquire) {
            return Err("Cancelled".into());
        }
        if start.elapsed() > Duration::from_secs(90) || helper.0.try_wait().map_err(err)?.is_some()
        {
            return Err("macOS: network authorization failed or cancelled".into());
        }
        match listener.accept() {
            Ok((s, _)) => {
                let (mut uid, mut gid) = (1, 1);
                if unsafe { libc::getpeereid(s.as_raw_fd(), &mut uid, &mut gid) } == 0 && uid == 0 {
                    break s;
                }
            }
            Err(e) if e.kind() == io::ErrorKind::WouldBlock => {
                thread::sleep(Duration::from_millis(50))
            }
            Err(e) => return Err(err(e)),
        }
    };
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
    Ok((stream, helper))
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
            let request = if vless {
                let cfg = crate::vless::configuration(&config, &routes, routing.split)?;
                json!({"mode":"vless","outbound":cfg["outbounds"][0],"routes":routes})
            } else {
                json!({"mode":"awg","config":config,"routes":routes,"split":routing.split})
            };
            let (stream, mut helper) = authorize(request, &stop)?;
            ready.store(true, Ordering::Release);
            while !stop.load(Ordering::Acquire) {
                if helper.0.try_wait().map_err(err)?.is_some() {
                    return Err("Network helper stopped".into());
                }
                thread::sleep(Duration::from_millis(100))
            }
            drop(stream);
            finish(&mut helper);
            Ok(())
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
            let _ = worker.join();
        }
        Ok(())
    }
}
impl Drop for Session {
    fn drop(&mut self) {
        let _ = self.stop();
    }
}
