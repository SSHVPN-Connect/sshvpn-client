//! Platform-independent reporting for the network diagnostics panel.
use crate::{Client, CommandExt, SavedProfile};
use std::{
    net::{TcpStream, ToSocketAddrs},
    process::{Command, Stdio},
    thread,
    time::{Duration, Instant},
};
pub(crate) fn launch(program: std::path::PathBuf) -> Command {
    let mut cmd = Command::new(program);
    cmd.creation_flags(0x08000000)
        .stdin(Stdio::null())
        .stderr(Stdio::null());
    cmd
}

pub(crate) struct SiteReport {
    pub source: String,
    pub rows: Vec<serde_json::Value>,
}
pub(crate) enum Report {
    Sites(SiteReport),
    Port {
        source: String,
        latency_ms: Option<u128>,
    },
}
pub(crate) fn urls(input: &str) -> Result<Vec<String>, String> {
    let mut list = Vec::new();
    for token in input
        .split(|c: char| c.is_whitespace() || c == ',' || c == ';')
        .filter(|v| !v.is_empty())
    {
        let text = if token.contains("://") {
            token.to_owned()
        } else {
            format!("https://{token}")
        };
        let u = url::Url::parse(&text).map_err(|_| "Invalid URL")?;
        if !matches!(u.scheme(), "http" | "https")
            || !u.username().is_empty()
            || u.password().is_some()
            || u.host_str().is_none()
            || u.port().is_some()
            || u.query().is_some()
            || u.fragment().is_some()
            || u.as_str().len() > 1024
        {
            return Err("Invalid URL".into());
        }
        if u.host_str().is_some_and(|h| h.starts_with('-')) {
            return Err("Invalid URL".into());
        }
        if !list.contains(&u.to_string()) {
            list.push(u.to_string())
        }
    }
    if list.is_empty() || list.len() > 24 {
        return Err("Enter 1–24 sites.".into());
    }
    Ok(list)
}
pub(crate) fn check(
    source: String,
    sites: Vec<String>,
    remote: Option<SavedProfile>,
    counts: std::sync::Arc<std::sync::Mutex<(usize, usize)>>,
) -> Result<Report, String> {
    let data: serde_json::Value = if let Some(profile) = remote {
        let secret = Client::connection_secret(&profile)?;
        crate::invites::check_network(
            &profile,
            secret,
            &crate::resources::Component::RemoteArchive.path()?,
        )?
    } else {
        let mut command = launch(crate::resources::Component::NetworkChecker.path()?);
        command.arg("--progress");
        for url in sites {
            command.arg(url);
        }
        let job = crate::tunnel_job::TunnelJob::new().map_err(|e| e.to_string())?;
        let mut proc = job
            .spawn(command.stdout(Stdio::piped()))
            .map_err(|e| e.to_string())?;
        let pipe = proc.stdout.take().unwrap();
        let reader = thread::spawn(move || {
            use std::io::{BufRead, BufReader};
            let mut buf = Vec::new();
            for line in BufReader::new(pipe).lines() {
                let line = line?;
                if line.starts_with('{') {
                    buf = line.into_bytes();
                    continue;
                }
                if let Some((a, b)) = line.split_once(' ') {
                    if let (Ok(n), Ok(total)) = (a.parse::<usize>(), b.parse::<usize>()) {
                        if n <= total && total <= 10000 {
                            *counts.lock().unwrap() = (n, total);
                        }
                    }
                }
            }
            Ok::<_, std::io::Error>(buf)
        });
        let start = Instant::now();
        loop {
            if let Some(status) = proc.try_wait().map_err(|e| e.to_string())? {
                if !status.success() {
                    return Err("RKN Block Checker failed.".into());
                }
                break;
            }
            if start.elapsed() > Duration::from_secs(150) {
                let _ = proc.kill();
                let _ = proc.wait();
                return Err("RKN Block Checker timeout.".into());
            }
            thread::sleep(Duration::from_millis(100));
        }
        let bytes = reader
            .join()
            .map_err(|_| "RKN Block Checker")?
            .map_err(|e| e.to_string())?;
        serde_json::from_slice(&bytes).map_err(|_| "Invalid report.")?
    };
    let mut rows = Vec::new();
    for key in ["ad_hoc", "whitelist", "blacklist"] {
        if let Some(list) = data[key].as_array() {
            rows.extend(list.iter().take(100).cloned())
        }
    }
    if rows.is_empty() {
        return Err("Empty report.".into());
    }
    Ok(Report::Sites(SiteReport { source, rows }))
}
pub(crate) fn reach(host: String, port: u16) -> Result<Report, String> {
    let addrs = (host.as_str(), port)
        .to_socket_addrs()
        .map_err(|e| e.to_string())?;
    let time = addrs.take(4).find_map(|addr| {
        let now = Instant::now();
        TcpStream::connect_timeout(&addr, Duration::from_secs(4))
            .ok()
            .map(|_| now.elapsed().as_millis().max(1))
    });
    Ok(Report::Port {
        source: format!("{host} · TCP {port}"),
        latency_ms: time,
    })
}
