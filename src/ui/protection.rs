use super::settings::label;
use super::*;
use crate::vpn_service::guard::{app_id, Guard, Policy};
use std::path::PathBuf;

#[derive(Default, Copy, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub(super) struct Settings {
    enabled: bool,
    apps_only: bool,
}

#[derive(Default)]
pub(super) struct State {
    guard: Option<Guard>,
    worker: Option<JoinHandle<(Guard, Result<(), String>)>>,
    blocked: bool,
    attempted: bool,
    error: Option<String>,
    skipped: bool,
}

impl State {
    pub(super) fn lost(&mut self) {
        if let Some(g) = self.guard.as_mut() {
            g.lost();
        }
        self.blocked |= self.guard.is_some() || self.worker.is_some();
        self.attempted = false;
    }
}

enum Target {
    Ssh(String, std::net::Ipv4Addr),
    Apps(Vec<PathBuf>, std::net::Ipv4Addr),
    Awg,
    Vless,
    OpenFlux,
}

impl Target {
    fn active(client: &Client, apps_only: bool) -> Option<Self> {
        let profile = client.active_profile.as_ref()?;
        let routing = &profile.ipv4_routing;
        match client.tunnel.as_ref()? {
            Connection::Apps(t) if apps_only => {
                Some(Self::Apps(routing.applications.clone(), t.peer?))
            }
            Connection::Socks(_) | Connection::Apps(_) => None,
            _ if apps_only => None,
            Connection::OpenFlux(t) => t.port.is_none().then_some(Self::OpenFlux),
            _ if routing.split || routing.exclude_ru => None,
            Connection::Vpn(t) => Some(Self::Ssh(
                crate::vpn::adapter_label(&profile.name, t.peer?),
                t.peer?,
            )),
            Connection::Awg(_) if profile.mode == Mode::Vless => Some(Self::Vless),
            Connection::Awg(_) => Some(Self::Awg),
        }
    }

    fn policy(self) -> Result<Policy, String> {
        use windows_sys::Win32::NetworkManagement::IpHelper::ConvertInterfaceAliasToLuid;
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        let mut apps = Vec::new();
        let mut engines = Vec::new();
        let alias = match &self {
            Self::Ssh(name, _) => {
                engines.push(crate::tunnel::system_program(r"OpenSSH\ssh.exe")?);
                name.as_str()
            }
            Self::Awg => {
                engines.push(crate::resources::Component::Awg.path()?);
                "SSH Tunnel AWG"
            }
            Self::Vless => {
                engines.push(exe.with_file_name("sing-box.exe"));
                let xray = exe.with_file_name("xray.exe");
                if xray.is_file() {
                    engines.push(xray)
                }
                "SSH Tunnel VLESS"
            }
            Self::OpenFlux => {
                engines.push(exe.with_file_name("openflux.exe"));
                "OpenFlux"
            }
            Self::Apps(paths, _) => {
                for path in paths {
                    apps.push(app_id(path)?)
                }
                "SSH Tunnel Apps"
            }
        };
        #[cfg(debug_assertions)]
        if !matches!(self, Self::Ssh(..)) {
            if let Some(dir) = crate::resources::installed_dir() {
                for engine in &mut engines {
                    let installed = dir.join(engine.file_name().unwrap());
                    if installed.is_file()
                        && installed.file_name() != Some(std::ffi::OsStr::new("xray.exe"))
                    {
                        *engine = installed;
                    }
                }
            }
        }
        let engines = engines
            .iter()
            .map(|p| app_id(p))
            .collect::<Result<Vec<_>, _>>()?;
        let name: Vec<_> = alias.encode_utf16().chain([0]).collect();
        let mut luid = Default::default();
        for _ in 0..30 {
            if unsafe { ConvertInterfaceAliasToLuid(name.as_ptr(), &mut luid) } == 0 {
                return Ok(Policy {
                    interface: unsafe { luid.Value },
                    peer: match self {
                        Self::Ssh(_, ip) | Self::Apps(_, ip) => Some(ip),
                        _ => None,
                    },
                    apps,
                    engines,
                });
            }
            thread::sleep(Duration::from_millis(50));
        }
        Err(format!("VPN adapter: {alias}"))
    }
}

impl Desktop {
    pub(super) fn sync_protection(&mut self, ctx: &egui::Context) {
        let s = &mut self.protection;
        let config = self.appearance.protection;
        if !config.enabled || self.closing || (self.client.tunnel.is_none() && !s.blocked) {
            *s = State::default();
            return;
        }
        if let Some(job) = s.worker.take() {
            if !job.is_finished() {
                s.worker = Some(job);
                ctx.request_repaint_after(Duration::from_millis(50));
                return;
            }
            let (guard, result) = job
                .join()
                .unwrap_or_else(|_| (Guard::default(), Err("WFP worker stopped".into())));
            if result.is_ok() || (s.blocked && guard.alive()) {
                s.guard = Some(guard);
            }
            if let Err(e) = result {
                s.error = Some(e.clone());
                self.client.report(Err(format!("Kill Switch · {e}")), None);
                if s.guard.is_none() {
                    s.blocked = false
                }
            } else if s.attempted {
                s.error = None;
                s.skipped = false;
                s.blocked = false;
            }
        }
        if s.guard.as_ref().is_some_and(|g| !g.alive()) {
            s.guard = None;
            s.blocked = false;
            s.error = Some("SSH Tunnel Network".into());
        }
        if s.blocked {
            ctx.request_repaint_after(Duration::from_millis(500))
        }
        if s.attempted
            || !self
                .client
                .tunnel
                .as_ref()
                .is_some_and(Connection::is_ready)
        {
            return;
        }
        s.attempted = true;
        let Some(target) = Target::active(&self.client, config.apps_only) else {
            s.skipped = true;
            return;
        };
        let mut guard = s.guard.take().unwrap_or_default();
        s.worker = Some(thread::spawn(move || {
            let result = target.policy().and_then(|p| guard.apply(p));
            (guard, result)
        }));
        ctx.request_repaint();
    }

    pub(super) fn protection_banner(&mut self, ui: &mut Ui) {
        let state = &self.protection;
        let message = if state.error.is_some() {
            label(
                "Kill Switch · Ошибка защиты",
                "Kill Switch · Protection error",
            )
        } else if state.blocked {
            if self.appearance.protection.apps_only {
                label(
                    "Kill Switch · Доступ приложений заблокирован",
                    "Kill Switch · Apps blocked",
                )
            } else {
                label(
                    "Kill Switch · Интернет заблокирован",
                    "Kill Switch · Internet blocked",
                )
            }
        } else if state.skipped {
            label(
                "Kill Switch не действует для этого режима",
                "Kill Switch is inactive in this mode",
            )
        } else if state.worker.is_some() {
            label(
                "Kill Switch · Включаем защиту…",
                "Kill Switch · Enabling protection…",
            )
        } else {
            return;
        };
        ui.horizontal(|ui| {
            ui.set_min_height(40.);
            ui.add_space(12.);
            let response = ui.colored_label(error_color(), message);
            if let Some(error) = &self.protection.error {
                response.on_hover_text(error);
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.add_space(12.);
                if compact_pill(
                    ui,
                    label("Выключить Kill Switch", "Disable Kill Switch"),
                    184.,
                    false,
                )
                .clicked()
                {
                    self.appearance.protection.enabled = false;
                    self.save_appearance();
                }
            });
        });
    }

    pub(super) fn protection_settings(&mut self, ui: &mut Ui) {
        divider(ui);
        let mut config = self.appearance.protection;
        ui.horizontal(|ui| {
            ui.strong("Kill Switch");
            if self.protection.guard.is_some() && !self.protection.blocked {
                ui.colored_label(mint(), label("Защита активна", "Protection active"));
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                setting_switch(ui, "Kill Switch", &mut config.enabled);
            });
        });
        ui.add_space(6.);
        if config.enabled {
            ui.add_enabled_ui(!self.protection.blocked, |ui| {
                if let Some(mode) = selection::selection_group(
                    ui,
                    "kill-switch",
                    config.apps_only,
                    &[
                        (false, label("Весь интернет", "All traffic"), 135.),
                        (true, label("Только приложения", "Selected apps"), 172.),
                    ],
                ) {
                    config.apps_only = mode
                }
            });
            ui.add_space(6.);
        }
        ui.label(RichText::new(if config.enabled && config.apps_only{
            label("SSH по приложениям. При обрыве блокируются выбранные программы. Общий DNS идёт через Cloudflare по HTTPS вне VPN.","SSH per-app only. Selected apps are blocked on disconnect. Shared DNS uses Cloudflare over HTTPS outside the VPN.")
        }else{
            label("Блокировать интернет при обрыве полного VPN. Не действует для SOCKS5 и раздельной маршрутизации.","Block internet if a full VPN drops. Excludes SOCKS5 and split routing.")
        }).color(muted()).size(13.));
        if config != self.appearance.protection {
            self.appearance.protection = config;
            self.protection = State::default();
            self.save_appearance();
            ui.ctx().request_repaint();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn default_off_and_saved_mode() {
        let mut settings: Appearance = serde_json::from_str("{}").unwrap();
        assert!(!settings.protection.enabled);
        settings.protection = Settings {
            enabled: true,
            apps_only: true,
        };
        let saved: Appearance =
            serde_json::from_slice(&serde_json::to_vec(&settings).unwrap()).unwrap();
        assert!(saved.protection.enabled && saved.protection.apps_only);
    }
    #[test]
    fn unprotected_failure_does_not_claim_a_block() {
        let mut s = State::default();
        s.lost();
        assert!(!s.blocked);
        s.guard = Some(Guard::default());
        s.attempted = true;
        s.lost();
        assert!(s.blocked && !s.attempted);
        s.lost();
        assert!(s.blocked);
    }
}
