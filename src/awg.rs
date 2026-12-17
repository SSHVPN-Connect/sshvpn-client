use crate::{
    tunnel_job::TunnelJob,
    vpn_service::{Channel, ServiceRequest},
    Ipv4Routing,
};
use serde::{Deserialize, Serialize};
use std::{
    io::{self, BufRead, BufReader, Write},
    os::windows::process::CommandExt,
    path::PathBuf,
    process::{Command, Stdio},
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc, Arc,
    },
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Request {
    pub(crate) config: String,
    pub(crate) routes: Vec<String>,
    pub(crate) split: bool,
}

fn command() -> Result<Command, String> {
    let path = crate::resources::Component::Awg.path()?;
    let mut cmd = Command::new(&path);
    cmd.current_dir(path.parent().unwrap())
        .creation_flags(0x08000000)
        .stdin(Stdio::piped())
        .stderr(Stdio::null())
        .stdout(Stdio::piped());
    Ok(cmd)
}

impl Request {
    fn payload(&self) -> Result<Vec<u8>, String> {
        if self.config.len() > 65536
            || self.config.contains('\0')
            || self.routes.len() > 32768
            || self.config.lines().any(|line| {
                line.split_once('=').is_some_and(|(key, _)| {
                    matches!(
                        key.trim().to_ascii_lowercase().as_str(),
                        "preup" | "postup" | "predown" | "postdown" | "table"
                    )
                })
            })
        {
            return Err("AWG: недопустимый размер или запрещённая директива конфигурации.".into());
        }
        let mut bytes = serde_json::to_vec(self).map_err(|e| e.to_string())?;
        bytes.push(b'\n');
        Ok(bytes)
    }
}

pub fn validate(config: &str) -> Result<String, String> {
    let req = Request {
        config: config.to_owned(),
        routes: vec![],
        split: false,
    };
    let bytes = req.payload()?;
    let mut child = command()?
        .arg("--check")
        .spawn()
        .map_err(|e| e.to_string())?;
    let write = child.stdin.take().unwrap().write_all(&bytes);
    let status = child.wait().map_err(|e| e.to_string())?;
    if write.is_err() || !status.success() {
        return Err(error(2));
    }
    config
        .lines()
        .filter_map(|line| line.split('#').next()?.split_once('='))
        .find(|(k, _)| k.trim().eq_ignore_ascii_case("endpoint"))
        .map(|(_, v)| v.trim().to_owned())
        .ok_or_else(|| error(2))
}

fn error(code: i32) -> String {
    match code {
        2 => "AWG: проверьте файл .conf, один раздел [Peer], ключи и AllowedIPs.",
        3 => "AWG: не удалось определить маршрут к серверу.",
        4 => "AWG: не удалось создать адаптер Wintun.",
        5 => "AWG: ошибка запуска UDP-туннеля.",
        6 => "AWG: сервер не подтвердил соединение за 22 секунды.",
        7 => "AWG: не удалось настроить адреса, маршруты или DNS.",
        _ => "AWG: процесс туннеля остановлен.",
    }
    .into()
}

type Connected = (Channel, Option<crate::vless::xray::Bridge>);
pub struct Tunnel {
    pending: Option<JoinHandle<Result<Connected, String>>>,
    bridge: Option<crate::vless::xray::Bridge>,
    service: Option<Channel>,
    cancel: Arc<AtomicBool>,
}
impl Tunnel {
    pub fn start(
        config: String,
        routing: Ipv4Routing,
        dir: PathBuf,
        vless: bool,
    ) -> Result<Self, String> {
        let split = routing.routes()?;
        let cancel = Arc::new(AtomicBool::new(false));
        let flag = cancel.clone();
        let pending = thread::spawn(move || {
            let ranges = if routing.exclude_ru {
                Some(crate::ru_ranges::load_cancellable(&dir, &flag)?)
            } else {
                None
            };
            let routes = if let Some(routes) = split {
                if let Some(ranges) = ranges {
                    ranges.validate_included(&routes)?;
                }
                routes.iter().map(ToString::to_string).collect()
            } else if let Some(ranges) = ranges {
                ranges
                    .non_ru_prefixes()
                    .into_iter()
                    .map(|(a, b)| format!("{a}/{b}"))
                    .collect()
            } else {
                vec![]
            };
            let bridge = if vless && config.starts_with('{') {
                Some(crate::vless::xray::Bridge::start(&config)?)
            } else {
                None
            };
            let config = bridge
                .as_ref()
                .map(|b| b.request.to_string())
                .unwrap_or(config);
            let req = Request {
                config,
                routes,
                split: routing.split,
            };
            let request = if vless {
                ServiceRequest::Vless(req)
            } else {
                ServiceRequest::Awg(req)
            };
            Channel::connect(&request, &flag).map(|channel| (channel, bridge))
        });
        Ok(Self {
            pending: Some(pending),
            service: None,
            bridge: None,
            cancel,
        })
    }
    pub fn poll(&mut self) -> Result<(), String> {
        if self.pending.as_ref().is_some_and(|t| t.is_finished()) {
            let (channel, bridge) = self
                .pending
                .take()
                .unwrap()
                .join()
                .map_err(|_| error(0))??;
            self.service = Some(channel);
            self.bridge = bridge;
        }
        if self.bridge.as_mut().is_some_and(|b| b.stopped()) {
            return Err("Xray завершил работу.".into());
        }
        if let Some(ch) = &mut self.service {
            ch.poll_apps()?;
        }
        Ok(())
    }
    pub fn is_ready(&self) -> bool {
        self.service.is_some()
    }
    pub fn stop(&mut self) -> io::Result<()> {
        self.cancel.store(true, Ordering::Release);
        if let Some(t) = self.pending.take() {
            if let Ok(Ok((channel, bridge))) = t.join() {
                self.service = Some(channel);
                self.bridge = bridge;
            }
        }
        let _bridge = self.bridge.take();
        if let Some(ch) = self.service.take() {
            ch.stop().map_err(io::Error::other)?;
        }
        Ok(())
    }
}
impl Drop for Tunnel {
    fn drop(&mut self) {
        let _ = self.stop();
    }
}

pub(crate) fn serve(
    request: Request,
    mut control: impl FnMut(bool) -> Result<bool, String>,
) -> Result<(), String> {
    let bytes = request.payload()?;
    let job = TunnelJob::new().map_err(|e| e.to_string())?;
    let mut child = job.spawn(&mut command()?).map_err(|e| e.to_string())?;
    let mut input = child.stdin.take().unwrap();
    input.write_all(&bytes).map_err(|_| error(2))?;
    let out = child.stdout.take().unwrap();
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let mut line = String::new();
        if BufReader::new(out).read_line(&mut line).is_ok() && line.trim() == "ready" {
            let _ = tx.send(());
        }
    });
    let started = Instant::now();
    let mut ready = false;
    let result = loop {
        if let Some(status) = child.try_wait().map_err(|e| e.to_string())? {
            break Err(error(status.code().unwrap_or(0)));
        }
        let announce = !ready && rx.try_recv().is_ok();
        ready |= announce;
        match control(announce) {
            Ok(false) => break Ok(()),
            Err(e) => break Err(e),
            _ => {}
        }
        if !ready && started.elapsed() > Duration::from_secs(50) {
            break Err(error(6));
        }
        thread::sleep(Duration::from_millis(25));
    };
    drop(input);
    let deadline = Instant::now() + Duration::from_secs(12);
    while child.try_wait().map_err(|e| e.to_string())?.is_none() {
        if Instant::now() >= deadline {
            let _ = child.kill();
            let _ = child.wait();
            return Err("AWG: превышено время отключения.".into());
        }
        thread::sleep(Duration::from_millis(20));
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_script_directives_before_spawn() {
        for key in ["PostUp", "preUP", "PreDown", "PostDown", "Table"] {
            let req = Request {
                config: format!("[Interface]\n {key} = value"),
                routes: vec![],
                split: false,
            };
            assert!(req.payload().is_err());
        }
    }
}
