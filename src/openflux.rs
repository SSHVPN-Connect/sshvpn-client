use crate::{
    tunnel_job::TunnelJob,
    vpn_service::{Channel, ServiceRequest},
};
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use serde::{Deserialize, Serialize};
use std::{
    io::{self, BufRead, BufReader, Read},
    os::windows::process::CommandExt,
    process::{Command, Stdio},
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc, Arc,
    },
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

const BAD: &str = "OpenFlux: неверная конфигурация узла.";
const HIDDEN: u32 = 0x08000000;
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Config {
    secret: String,
    dial: String,
    document: Option<String>,
}
#[derive(Deserialize)]
struct Link {
    secret: String,
    negotiate: bool,
    transports: Vec<Transport>,
    #[serde(default)]
    context: String,
}
#[derive(Deserialize)]
struct Transport {
    r#type: String,
    dial: Option<String>,
    url: Option<String>,
}
impl Config {
    pub(crate) fn parse(link: &str) -> Result<Self, String> {
        let body = link.trim().strip_prefix("openflux://v1/").ok_or(BAD)?;
        if body.len() > 16384 {
            return Err(BAD.into());
        }
        let bytes = URL_SAFE_NO_PAD
            .decode(body.trim_end_matches('='))
            .map_err(|_| BAD)?;
        let mut raw = Vec::new();
        flate2::read::DeflateDecoder::new(&bytes[..])
            .take(32769)
            .read_to_end(&mut raw)
            .map_err(|_| BAD)?;
        if raw.len() > 32768 {
            return Err(BAD.into());
        }
        let data: Link = serde_json::from_slice(&raw).map_err(|_| BAD)?;
        if !data.negotiate {
            return Err(BAD.into());
        }
        let mut dial = None;
        let mut document = None;
        for t in data.transports {
            match t.r#type.as_str() {
                "direct" if dial.is_none() => dial = Some(t.dial.ok_or(BAD)?),
                "yandex" if document.is_none() => document = Some(t.url.ok_or(BAD)?),
                _ => return Err(BAD.into()),
            }
        }
        if data.context != document.as_deref().unwrap_or("") {
            return Err(BAD.into());
        }
        let cfg = Self {
            secret: data.secret,
            dial: dial.ok_or(BAD)?,
            document,
        };
        cfg.validate()?;
        Ok(cfg)
    }

    // Repeat validation at the privileged IPC boundary. Never accept arbitrary
    // core flags, scripts, paths or configuration lines from the GUI.
    fn validate(&self) -> Result<(), String> {
        let (host, port) = self.dial.rsplit_once(':').ok_or(BAD)?;
        if self.secret.len() != 64
            || !self.secret.bytes().all(|c| c.is_ascii_hexdigit())
            || host.is_empty()
            || host.len() > 255
            || !host
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || b".-:[]".contains(&c))
            || !port.parse::<u16>().is_ok_and(|v| v > 0)
            || !port.bytes().all(|c| c.is_ascii_digit())
        {
            return Err(BAD.into());
        }
        if let Some(url) = &self.document {
            let id = url
                .strip_prefix("https://docs.yandex.ru/edit/d/")
                .ok_or(BAD)?
                .trim_end_matches('/');
            if id.is_empty()
                || url.len() > 2048
                || !id
                    .bytes()
                    .all(|c| c.is_ascii_alphanumeric() || b"_-".contains(&c))
            {
                return Err(BAD.into());
            }
        }
        Ok(())
    }

    fn file(&self) -> Result<String, String> {
        self.validate()?;
        let mut s = String::from("Role = client\nEncryptionKeyFile = secret\n");
        if let Some(url) = &self.document {
            s.push_str(&format!(
                "URL = {url}\n[Transport yandex]\nType = yandex\nPriority = 95\nURL = {url}\n"
            ));
        }
        s.push_str(&format!(
            "[Transport direct]\nType = direct\nPriority = 110\nDial = {}\n",
            self.dial
        ));
        Ok(s)
    }
}

fn err(e: io::Error) -> String {
    format!("OpenFlux: {e}")
}
pub(crate) fn run(
    config: Config,
    port: Option<u16>,
    mut keep: impl FnMut(bool) -> Result<bool, String>,
) -> Result<(), String> {
    let conf = config.file()?;
    #[cfg(test)]
    let exe = test_exe();
    #[cfg(not(test))]
    let exe = std::env::current_exe()
        .map_err(err)?
        .with_file_name("openflux.exe");
    if !exe.is_file() {
        return Err("OpenFlux: установите новую версию SSH Tunnel с ядром OpenFlux.".into());
    }
    let work = tempfile::Builder::new()
        .prefix("ssh-flux-")
        .tempdir()
        .map_err(err)?;
    if port.is_none() {
        let status = Command::new(crate::tunnel::system_program("icacls.exe")?)
            .arg(work.path())
            .args(["/inheritance:r", "/grant:r", "*S-1-5-18:(OI)(CI)F"])
            .creation_flags(HIDDEN)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .map_err(err)?;
        if !status.success() {
            return Err("OpenFlux: ACL".into());
        }
    }
    let key = work.path().join("secret");
    let file = work.path().join("node.conf");
    std::fs::write(&key, &config.secret).map_err(err)?;
    std::fs::write(&file, conf).map_err(err)?;
    let mut cmd = Command::new(exe);
    cmd.current_dir(work.path())
        .args(["--config=node.conf", "--negotiate"])
        .creation_flags(HIDDEN)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped());
    if let Some(port) = port {
        cmd.arg("--inbound=socks5")
            .arg(format!("--socks5=127.0.0.1:{port}"));
    } else {
        cmd.arg("--inbound=tun");
    }
    let job = TunnelJob::new().map_err(err)?;
    let mut child = job.spawn(&mut cmd).map_err(err)?;
    let stderr = child.stderr.take().unwrap();
    let (sender, events) = mpsc::channel();
    let reader = thread::spawn(move || {
        let mut authenticated = false;
        for line in BufReader::new(stderr).lines().map_while(Result::ok) {
            if line.contains("Authenticated peer: IPv4 TCP") {
                authenticated = true
            }
            if authenticated
                && (if port.is_some() {
                    line.contains("Running as CLIENT (SOCKS5 on")
                } else {
                    line.ends_with("Tunnel active")
                })
            {
                let _ = sender.send(());
                authenticated = false;
            }
        }
    });
    let started = Instant::now();
    let result = (|| {
        let mut ready = false;
        while keep(false)? {
            if child.try_wait().map_err(err)?.is_some() {
                return Err(
                    "OpenFlux: ядро завершило работу. Проверьте узел и параметры подключения."
                        .into(),
                );
            }
            if !ready && events.try_recv().is_ok() {
                if let Some(port) = port {
                    let addr = std::net::SocketAddrV4::new(std::net::Ipv4Addr::LOCALHOST, port);
                    let netstat = crate::tunnel::system_program("netstat.exe")?;
                    let mut listening = false;
                    for _ in 0..10 {
                        if crate::tunnel::owns_socks_listener(&netstat, addr, child.id())? {
                            listening = true;
                            break;
                        }
                        thread::sleep(Duration::from_millis(100));
                    }
                    if !listening {
                        return Err("OpenFlux: локальный порт SOCKS5 недоступен.".into());
                    }
                }
                std::fs::remove_file(&key).map_err(err)?;
                std::fs::remove_file(&file).map_err(err)?;
                ready = true;
                if !keep(true)? {
                    break;
                }
            }
            if !ready && started.elapsed() > Duration::from_secs(45) {
                return Err("OpenFlux: узел не подтвердил подключение за 45 секунд.".into());
            }
            thread::sleep(Duration::from_millis(50));
        }
        Ok(())
    })();
    let _ = child.kill();
    drop(job);
    let _ = child.wait();
    let _ = reader.join();
    result
}

pub(crate) struct Tunnel {
    pub(crate) counts: Option<crate::socks_meter::Counts>,
    worker: Option<JoinHandle<Result<(), String>>>,
    cancel: Arc<AtomicBool>,
    ready: Arc<AtomicBool>,
    pub host: String,
    pub port: Option<u16>,
}
impl Tunnel {
    pub fn start(host: String, link: &str, port: Option<u16>) -> Result<Self, String> {
        let config = Config::parse(link)?;
        let cancel = Arc::new(AtomicBool::new(false));
        let ready = Arc::new(AtomicBool::new(false));
        let stop = cancel.clone();
        let up = ready.clone();
        let relay = port.map(crate::socks_meter::Relay::bind).transpose()?;
        let counts = relay.as_ref().map(|r| r.counts.clone());
        let worker = thread::spawn(move || {
            if let Some(mut relay) = relay {
                return run(config, Some(relay.backend.port()), |active| {
                    if active {
                        relay.start()?;
                        up.store(true, Ordering::Release)
                    }
                    Ok(!stop.load(Ordering::Acquire))
                });
            }
            let mut channel=Channel::connect(&ServiceRequest::OpenFlux(config),&stop)
                .map_err(|e|format!("OpenFlux: {e} Обновите службу SSH Tunnel Network через установщик или выберите SOCKS5."))?;
            up.store(true, Ordering::Release);
            while !stop.load(Ordering::Acquire) {
                channel.poll_apps()?;
                thread::sleep(Duration::from_millis(60));
            }
            channel.stop()
        });
        Ok(Self {
            counts,
            worker: Some(worker),
            ready,
            cancel,
            host,
            port,
        })
    }
    pub fn is_ready(&self) -> bool {
        self.ready.load(Ordering::Acquire)
    }
    pub fn poll(&mut self) -> Result<(), String> {
        if self.worker.as_ref().is_some_and(|w| w.is_finished()) {
            self.worker.take().unwrap().join().map_err(|_| BAD)??;
            return Err("OpenFlux: соединение закрыто.".into());
        }
        Ok(())
    }
    pub fn stop(&mut self) -> io::Result<()> {
        self.cancel.store(true, Ordering::Release);
        if let Some(w) = self.worker.take() {
            let _ = w.join();
        }
        Ok(())
    }
}
impl Drop for Tunnel {
    fn drop(&mut self) {
        self.cancel.store(true, Ordering::Release);
    }
}

#[cfg(test)]
fn test_exe() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("target/debug/openflux.exe")
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use std::net::{TcpListener, TcpStream};
    fn example(dial: &str) -> Config {
        Config {
            secret: "b".repeat(64),
            dial: dial.into(),
            document: None,
        }
    }
    #[test]
    fn service_rejects_configuration_injection() {
        for host in [
            "demo:0",
            "demo:65536",
            "demo\nType=script:443",
            "--file=/secret:443",
        ] {
            assert!(example(host).file().is_err());
        }
        let mut c = example("example.org:443");
        c.document = Some("https://docs.yandex.ru/edit/d/demo\n[Transport script]".into());
        assert!(c.file().is_err());
        c.document = Some("https://docs.yandex.ru/edit/d/demo".into());
        let file = c.file().unwrap();
        assert!(file.contains("[Transport yandex]") && !file.contains(&c.secret));
    }
    #[test]
    fn reads_server_link() {
        let data = serde_json::json!({"secret":"a".repeat(64),"negotiate":true,"transports":[{"type":"direct","dial":"[::1]:23456"}]});
        let mut zip = flate2::write::DeflateEncoder::new(Vec::new(), flate2::Compression::fast());
        zip.write_all(data.to_string().as_bytes()).unwrap();
        let link = format!(
            "openflux://v1/{}",
            URL_SAFE_NO_PAD.encode(zip.finish().unwrap())
        );
        assert_eq!(Config::parse(&link).unwrap().dial, "[::1]:23456");
        assert!(Config::parse("openflux://v1/not-a-link").is_err());
    }
    #[test]
    #[ignore = "requires the pinned target/debug/openflux.exe"]
    fn real_loopback() {
        let exe = test_exe();
        let dir = tempfile::tempdir().unwrap();
        let reserve = || TcpListener::bind("127.0.0.1:0").unwrap();
        let listen = reserve();
        let socks = reserve();
        let addr = listen.local_addr().unwrap();
        let proxy = socks.local_addr().unwrap();
        let mut config = example(&addr.to_string());
        let mut bytes = [0u8; 32];
        getrandom::fill(&mut bytes).unwrap();
        config.secret = bytes.iter().map(|b| format!("{b:02x}")).collect();
        std::fs::write(dir.path().join("secret"), &config.secret).unwrap();
        std::fs::write(
            dir.path().join("exit.conf"),
            config
                .file()
                .unwrap()
                .replace("Role = client", "Role = exit\nMode = l4")
                .replace("Dial =", "Listen ="),
        )
        .unwrap();
        let job = TunnelJob::new().unwrap();
        drop(listen);
        let mut exit = job
            .spawn(
                Command::new(exe)
                    .current_dir(dir.path())
                    .args(["--config=exit.conf", "--negotiate"])
                    .creation_flags(HIDDEN)
                    .stderr(Stdio::null()),
            )
            .unwrap();
        thread::sleep(Duration::from_millis(650));
        drop(socks);
        let mut connected = false;
        let start = Instant::now();
        let result = run(config, Some(proxy.port()), |ready| {
            if !ready {
                return Ok(start.elapsed() < Duration::from_secs(12));
            }
            let mut tcp =
                TcpStream::connect_timeout(&proxy, Duration::from_secs(2)).map_err(err)?;
            tcp.set_read_timeout(Some(Duration::from_secs(2)))
                .map_err(err)?;
            tcp.write_all(&[5, 1, 0]).map_err(err)?;
            let mut reply = [0u8; 2];
            tcp.read_exact(&mut reply).map_err(err)?;
            connected = reply == [5, 0];
            Ok(false)
        });
        let _ = exit.kill();
        let _ = exit.wait();
        result.unwrap();
        assert!(connected);
        assert!(TcpStream::connect(proxy).is_err());
    }
}
