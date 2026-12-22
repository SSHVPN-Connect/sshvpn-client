use super::*;
use crate::{profiles::same_server, SavedProfile};
use base64::{engine::general_purpose::STANDARD, Engine};
use std::collections::HashMap;

fn l(ru: &'static str, en: &'static str) -> &'static str {
    if ENGLISH.get() {
        en
    } else {
        ru
    }
}

pub(super) fn eligible(p: &SavedProfile) -> bool {
    manages_server(p) && (p.encrypted_secret.is_some() || p.authentication == Authentication::Key)
}
fn linked(p: &SavedProfile) -> bool {
    manages_server(p) && p.openflux_host.as_deref() == Some(&p.connection.server)
}

// A VPN secret authenticates a peer, never an administrative SSH session.
// Resolve the selected profile to its existing SSH owner without copying credentials.
fn resolve_owner<'a>(
    entries: impl Iterator<Item = &'a SavedProfile>,
    p: &SavedProfile,
    index: usize,
) -> Option<usize> {
    if eligible(p) {
        return Some(index);
    }
    if p.subscription.is_some() || !matches!(p.mode, Mode::Awg | Mode::Vless) {
        return None;
    }
    let host = p.endpoint()?;
    entries
        .enumerate()
        .filter(|(_, q)| eligible(q) && same_server(&q.connection.server, host))
        .map(|(i, _)| i)
        .last()
}

#[cfg(test)]
fn owner_index(entries: &[SavedProfile], index: usize) -> Option<usize> {
    resolve_owner(entries.iter(), entries.get(index)?, index)
}

pub(super) fn profile_owner(profiles: &crate::Profiles, index: usize) -> Option<usize> {
    resolve_owner(profiles.all(), profiles.entries.get(index)?, index)
}

#[cfg(test)]
fn candidate(entries: &[SavedProfile], index: usize) -> Option<usize> {
    let owner = owner_index(entries, index)?;
    let server = &entries[owner].connection.server;
    (!entries
        .iter()
        .any(|q| linked(q) && same_server(&q.connection.server, server)))
    .then_some(owner)
}

fn node_label(p: &SavedProfile) -> &str {
    p.openflux_label.as_deref().unwrap_or(&p.name)
}

#[derive(Default, serde::Deserialize)]
#[serde(default)]
struct Status {
    state: String,
    port: u16,
    transports: Vec<String>,
    link: Option<String>,
    error: Option<String>,
}
fn request(
    profile: SavedProfile,
    action: &str,
    document: String,
    progress: Option<crate::invites::SetupProgress>,
) -> Result<Status, String> {
    if !eligible(&profile) {
        return Err("OpenFlux: SSH root required".into());
    }
    let data = serde_json::json!({"host":profile.connection.server.trim_matches(['[',']']),"action":action,"document":document});
    let script = include_str!("../../server/openflux.py")
        .replace("REQUEST_B64", &STANDARD.encode(data.to_string()));
    let mut result: Status = crate::invites::exchange_tracked(
        &profile.connection,
        profile.authentication == Authentication::Password,
        Client::connection_secret(&profile)?,
        ("python3 -I -B -", &script),
        if action == "install" { 420 } else { 75 },
        false,
        progress,
    )?;
    if let Some(err) = result.error.take() {
        return Err(err);
    }
    if result.state.is_empty() {
        return Err("OpenFlux: invalid response".into());
    }
    Ok(result)
}
struct Job {
    progress: Option<crate::invites::SetupProgress>,
    host: String,
    action: &'static str,
    worker: JoinHandle<Result<Status, String>>,
}
#[derive(Default)]
pub(super) struct Panel {
    nodes: HashMap<String, Status>,
    job: Option<Job>,
    #[cfg(windows)]
    pub(super) socks: bool,
    confirm: Option<String>,

    document: String,
}
impl Panel {
    fn start(&mut self, p: &SavedProfile, action: &'static str) {
        if self.job.is_some() {
            return;
        }
        let profile = p.clone();
        let host = p.connection.server.clone();
        let document = if action == "install" {
            std::mem::take(&mut self.document).trim().to_owned()
        } else {
            String::new()
        };
        let progress = (action == "install").then(crate::invites::SetupProgress::default);
        self.job = Some(Job {
            progress: progress.clone(),
            host,
            action,
            worker: thread::spawn(move || request(profile, action, document, progress)),
        });
    }
    pub(super) fn poll(&mut self, ctx: &egui::Context, client: &mut Client) {
        let Some(job) = &self.job else { return };
        if !job.worker.is_finished() {
            ctx.request_repaint_after(Duration::from_millis(150));
            return;
        }
        let Some(job) = self.job.take() else { return };
        match job
            .worker
            .join()
            .unwrap_or_else(|_| Err("OpenFlux: SSH worker failed".into()))
        {
            Ok(mut node) => {
                if let Some(link) = node.link.take() {
                    if job.action == "copy" {
                        ctx.copy_text(link.clone());
                        mark_done(ctx, egui::Id::new("flux-copied"));
                        client.report(
                            Ok(()),
                            Some(l("Ссылка OpenFlux скопирована", "OpenFlux link copied")),
                        );
                    }
                    #[cfg(windows)]
                    if let Err(e) = cache(client, &job.host, Some(&link)) {
                        client.report(Err(e), None)
                    }
                } else if matches!(node.state.as_str(), "missing" | "inactive") {
                    #[cfg(windows)]
                    if let Err(e) = cache(client, &job.host, None) {
                        client.report(Err(e), None)
                    }
                }
                if matches!(job.action, "enable" | "install") && node.state != "active" {
                    client.report(
                        Err(l(
                            "Узел не запущен. Обновите статус.",
                            "Node not active. Refresh its status.",
                        )
                        .into()),
                        None,
                    );
                }
                if matches!(job.action, "install" | "enable") && node.state == "active" {
                    client.report(
                        Ok(()),
                        Some(l("Узел OpenFlux запущен.", "OpenFlux node started.")),
                    );
                } else if job.action == "disable" && node.state == "inactive" {
                    client.report(
                        Ok(()),
                        Some(l("Узел OpenFlux остановлен.", "OpenFlux node stopped.")),
                    );
                }
                self.nodes.insert(job.host, node);
            }
            Err(err) => {
                self.nodes.remove(&job.host);
                client.report(Err(err), None)
            }
        }
    }
    #[cfg(windows)]
    pub(super) fn target(&self, client: &Client, host: &str) -> Option<usize> {
        client.profiles.all().position(|p| {
            linked(p)
                && same_server(&p.connection.server, host)
                && p.openflux_secret.is_some()
                && self
                    .nodes
                    .get(&p.connection.server)
                    .is_none_or(|n| n.state == "active")
        })
    }

    #[cfg(windows)]
    pub(super) fn profile_switch(&mut self, ui: &mut Ui, client: &mut Client, host: &str) {
        let own =
            matches!(&client.tunnel,Some(Connection::OpenFlux(t)) if same_server(&t.host,host));
        let target = self.target(client, host);
        let enabled = own
            || (target.is_some()
                && client.tunnel.is_none()
                && client.disconnecting.is_none()
                && self.job.is_none());
        if ui
            .add_enabled_ui(enabled, |ui| {
                tunnel_switch(
                    ui,
                    own,
                    own && !client.tunnel.as_ref().is_some_and(Connection::is_ready),
                )
            })
            .inner
            .on_disabled_hover_text(if client.tunnel.is_some() {
                l(
                    "Сначала отключите текущий туннель",
                    "Disconnect the current tunnel first",
                )
            } else {
                l(
                    "Добавьте узел или обновите его статус",
                    "Add the node or refresh its status",
                )
            })
            .clicked()
        {
            if own {
                client.disconnect();
            } else if let Some(i) = target {
                let result = connect(client, i, self.socks);
                client.report(result, None);
            }
        }
    }

    pub(super) fn service_changed(&mut self, client: &mut Client, host: &str, removed: bool) {
        self.nodes.retain(|h, _| !same_server(h, host));
        let owner = client
            .profiles
            .all()
            .find(|p| linked(p) && same_server(&p.connection.server, host))
            .cloned();
        if let Some(p) = owner {
            if removed {
                self.nodes.insert(
                    p.connection.server.clone(),
                    Status {
                        state: "missing".into(),
                        ..Default::default()
                    },
                );
                #[cfg(windows)]
                if let Err(e) = cache(client, &p.connection.server, None) {
                    client.report(Err(e), None);
                }
            } else {
                self.start(&p, "status");
            }
        }
    }

    pub(super) fn busy(&self) -> bool {
        self.job.is_some()
    }

    pub(super) fn for_profile(&mut self, ui: &mut Ui, client: &mut Client, index: usize) {
        if client.profiles.all().nth(index).is_some_and(eligible) {
            self.render(ui, client, index);
        }
    }

    fn render(&mut self, ui: &mut Ui, client: &mut Client, owner: usize) {
        #[cfg(windows)]
        if let Some(Connection::OpenFlux(t)) = &client.tunnel {
            self.socks = t.port.is_some();
        }
        let busy = self.job.is_some();
        let list = client.profiles.all().cloned().collect::<Vec<_>>();
        let entries = &list;
        let mut change = None;
        let visible = |p: &SavedProfile| {
            linked(p) && same_server(&entries[owner].connection.server, &p.connection.server)
        };
        let has_node = entries.iter().any(visible);
        if !has_node {
            let i = owner;
            surface(rail(), 12, 16).show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                ui.heading(format!("OpenFlux · {}", entries[i].connection.server));
                if self
                    .job
                    .as_ref()
                    .is_some_and(|job| same_server(&job.host, &entries[i].connection.server))
                {
                    status_light(
                        ui,
                        Signal::Pending,
                        l("Проверяем сервер…", "Checking server…"),
                    );
                }
                ui.colored_label(
                    muted(),
                    l(
                        "Если OpenFlux не установлен, вы сможете подтвердить установку.",
                        "If OpenFlux is missing, you can review and confirm installation.",
                    ),
                );
                right_actions(ui, |ui| {
                    if ui
                        .add_enabled_ui(!busy, |ui| {
                            pill(ui, l("Проверить сервер", "Check server"), 172., true)
                        })
                        .inner
                        .clicked()
                    {
                        change = Some((i, true, None));
                    }
                });
            });
        }
        #[cfg(windows)]
        if has_node {
            ui.add_enabled_ui(
                client.tunnel.is_none() && client.disconnecting.is_none(),
                |ui| {
                    if let Some(value) = selection_group(
                        ui,
                        "flux-mode",
                        self.socks,
                        &[(false, "System VPN", 138.), (true, "SOCKS5", 104.)],
                    ) {
                        self.socks = value;
                    }
                },
            );
        }
        for (i, p) in entries.iter().enumerate().filter(|(_, p)| visible(p)) {
            let host = &p.connection.server;
            let mut action = None;
            #[cfg(windows)]
            let own = matches!(&client.tunnel,Some(Connection::OpenFlux(t)) if t.host==*host);
            #[cfg(not(windows))]
            let own = false;
            let node = self.nodes.get(host);
            let state = node.map_or("", |s| s.state.as_str());
            let running = state == "active";
            let pending = self.job.as_ref().is_some_and(|j| j.host == *host);
            ui.push_id(i, |ui| {
                surface(rail(), 12, 14).show(ui, |ui| {
                    ui.set_min_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.allocate_ui_with_layout(
                            vec2(ui.available_width() - 48., 38.),
                            Layout::left_to_right(Align::Center),
                            |ui| {
                                ui.add(
                                    egui::Label::new(
                                        RichText::new(node_label(p)).size(16.).strong(),
                                    )
                                    .truncate(),
                                )
                                .on_hover_text(node_label(p));
                            },
                        );
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            let checking = self
                                .job
                                .as_ref()
                                .is_some_and(|job| job.host == *host && job.action == "status");
                            if ui
                                .add_enabled_ui(!busy || checking, |ui| {
                                    refresh_button(ui, checking)
                                })
                                .inner
                                .clicked()
                            {
                                action = Some("status")
                            }
                        });
                    });
                    if let Some(progress) = self
                        .job
                        .as_ref()
                        .filter(|j| j.host == *host)
                        .and_then(|j| j.progress.as_ref())
                    {
                        install_progress(ui, progress, Install::OpenFlux);
                    } else {
                        let (signal, label) = if pending {
                            (Signal::Pending, l("Обновляем статус…", "Updating status…"))
                        } else {
                            match state {
                                "active" => (
                                    Signal::Online,
                                    l("OpenFlux на сервере доступен", "OpenFlux service available"),
                                ),
                                "missing" => (Signal::Offline, l("Не установлен", "Not installed")),
                                "inactive" => {
                                    (Signal::Offline, l("Сервер остановлен", "Server stopped"))
                                }
                                "activating" => (Signal::Pending, l("Запускается", "Starting")),
                                "deactivating" => {
                                    (Signal::Pending, l("Останавливается", "Stopping"))
                                }
                                "failed" => (Signal::Failed, l("Ошибка запуска", "Startup failed")),
                                _ => (Signal::Unknown, l("Статус неизвестен", "Status unknown")),
                            }
                        };
                        ui.horizontal_wrapped(|ui| {
                            status_light(ui, signal, label).on_hover_text(l(
                                "Последний ответ службы OpenFlux. Нажмите обновить для проверки.",
                                "Last OpenFlux service status. Refresh to check again.",
                            ));
                            if own {
                                if client.tunnel.as_ref().is_some_and(Connection::is_ready) {
                                    status_light(
                                        ui,
                                        Signal::Online,
                                        l("Вы подключены", "Connected"),
                                    );
                                } else {
                                    status_light(
                                        ui,
                                        Signal::Pending,
                                        l("Подключение…", "Connecting…"),
                                    );
                                }
                            }
                        });
                    }
                    detail_row(ui, l("Сервер", "Server"), host);
                    if let Some(n) = node.filter(|n| n.port > 0) {
                        let value = format!("{} · TCP {}", n.transports.join(", "), n.port);
                        let pulse = changed(ui, ui.id().with(("transport", host)), &value, 0.14);
                        ui.scope(|ui| {
                            ui.multiply_opacity(1. - 0.45 * pulse);
                            detail_row(ui, l("Транспорт", "Transport"), &value);
                        });
                    }
                    divider(ui);
                    crate::ui::right_actions(ui, |ui| {
                        if state == "missing"
                            && ui
                                .add_enabled_ui(!busy, |ui| {
                                    compact_pill(ui, l("Установить", "Install"), 145., true)
                                })
                                .inner
                                .clicked()
                        {
                            self.confirm = Some(host.clone());
                            self.document.clear();
                        }
                        if running
                            && ui
                                .add_enabled_ui(!busy, |ui| {
                                    compact_pill(
                                        ui,
                                        l("Копировать ссылку", "Copy link"),
                                        186.,
                                        false,
                                    )
                                })
                                .inner
                                .on_hover_text(l(
                                    "Ссылка содержит ключ доступа",
                                    "The link contains an access key",
                                ))
                                .clicked()
                        {
                            action = Some("copy")
                        }
                        if ui
                            .add_enabled_ui(!busy && !own, |ui| {
                                compact_pill(
                                    ui,
                                    l("Забыть подключение", "Forget connection"),
                                    172.,
                                    false,
                                )
                            })
                            .inner
                            .on_hover_text(l(
                                "Служба на сервере останется без изменений",
                                "Leaves the server service unchanged",
                            ))
                            .clicked()
                        {
                            change = Some((i, false, None))
                        }
                    });
                })
            });
            if self.confirm.as_ref() == Some(host) {
                let modal=crate::ui::animated_modal(ui.ctx(), egui::Id::new("flux-install")).frame(dialog_frame()).show(ui.ctx(),|ui|{
                ui.set_width(390.);ui.spacing_mut().item_spacing.y=12.;
                dialog_title(ui,l("Установить OpenFlux?","Install OpenFlux?"),"OpenFlux");
                ui.strong(host);
                ui.label(l("На сервере будет создан канал ssh-tunnel (L4), запущена служба systemd и открыт TCP-порт. Нужны Linux и Python 3.","Creates the ssh-tunnel L4 channel, starts a systemd service and opens a TCP port. Requires Linux and Python 3."));
                field(ui,l("Яндекс Документы · необязательно","Yandex Docs · optional"),&mut self.document,"https://docs.yandex.ru/edit/d/…",true);
                ui.label(l("Без ссылки подключение будет прямым.","Leave blank to connect directly."));
                crate::ui::right_actions(ui, |ui| {
                    if pill(ui,l("Установить","Install"),148.,true).clicked(){action=Some("install");self.confirm=None;}
                    if pill(ui,"Отмена",108.,false).clicked(){self.confirm=None;self.document.clear();}
                });
            });
                if modal.should_close() {
                    self.confirm = None;
                    self.document.clear();
                }
            }
            if let Some(a) = action {
                self.start(p, a)
            }
        }
        if let Some((i, add, alias)) = change {
            let mut updated = client.profiles.clone();
            let host = updated.at_mut(i).connection.server.clone();
            updated.at_mut(i).openflux_label = alias;
            updated.at_mut(i).openflux_secret = None;
            updated.at_mut(i).openflux_host = add.then(|| host.clone());
            match client.store(updated) {
                Ok(()) => {
                    if client.profiles.selected == Some(i) {
                        client.draft.openflux_label =
                            client.profiles.entries[i].openflux_label.clone();
                        client.draft.openflux_secret = None;
                        client.draft.openflux_host =
                            client.profiles.entries[i].openflux_host.clone();
                    }
                    self.nodes.remove(&host);
                    if add {
                        self.start(&entries[i], "status")
                    }
                }
                Err(err) => client.report(Err(err), None),
            }
        }
    }
}

#[cfg(windows)]
fn cache(client: &mut Client, host: &str, link: Option<&str>) -> Result<(), String> {
    let Some(i) = client
        .profiles
        .all()
        .position(|p| linked(p) && p.connection.server == host)
    else {
        return Ok(());
    };
    let mut updated = client.profiles.clone();
    if let Some(link) = link {
        crate::openflux::Config::parse(link)?;
    }
    updated.at_mut(i).openflux_secret = link
        .map(crate::credentials::encrypt)
        .transpose()
        .map_err(|e| e.to_string())?;
    client.store(updated)?;
    if client.profiles.selected == Some(i) {
        client.draft.openflux_secret = client.profiles.entries[i].openflux_secret.clone();
    }
    Ok(())
}

#[cfg(windows)]
pub(super) fn connect(client: &mut Client, i: usize, socks: bool) -> Result<(), String> {
    if client.tunnel.is_some() || client.disconnecting.is_some() {
        return Err("VPN busy".into());
    }
    let p = client
        .profiles
        .all()
        .nth(i)
        .filter(|p| linked(p))
        .ok_or("OpenFlux: profile unavailable")?;
    let link = crate::credentials::decrypt(
        p.openflux_secret
            .as_deref()
            .ok_or("OpenFlux: обновите статус узла.")?,
    )
    .map_err(|e| e.to_string())?;
    let port = socks.then_some(1080);
    let tunnel = crate::openflux::Tunnel::start(p.connection.server.clone(), &link, port)?;
    let mut active = crate::client::ActiveProfile::new(p, None);
    active.name = format!("OpenFlux · {}", node_label(p));
    active.mode = if socks { Mode::Socks5 } else { Mode::SystemVpn };
    active.socks_port = port.unwrap_or_default();
    active.ipv4_routing = Default::default();
    client.active_profile = Some(active);
    client.tunnel = Some(Connection::OpenFlux(tunnel));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_admin_with_credentials_can_be_added() {
        let mut p = SavedProfile::default();
        p.connection.user = "root".into();
        assert!(!eligible(&p));
        p.authentication = Authentication::Key;
        assert!(eligible(&p));
        p.mode = Mode::Awg;
        assert!(!eligible(&p));
        p.mode = Mode::Vless;
        assert!(!eligible(&p));
        p.mode = Mode::Socks5;
        p.connection.user = "guest".into();
        assert!(!eligible(&p));
    }
    #[test]
    fn membership_survives_reload_but_does_not_follow_changed_server() {
        let mut p = SavedProfile::default();
        p.connection.user = "root".into();
        p.connection.server = "example.org".into();
        assert!(!linked(&p));
        p.openflux_host = Some(p.connection.server.clone());
        let mut loaded: SavedProfile =
            serde_json::from_slice(&serde_json::to_vec(&p).unwrap()).unwrap();
        assert!(linked(&loaded));
        loaded.connection.server = "different.example.org".into();
        assert!(!linked(&loaded));
    }
}

#[cfg(test)]
mod picker_tests {
    use super::*;
    fn profile(mode: Mode, addr: &str) -> SavedProfile {
        let mut p = SavedProfile {
            mode,
            encrypted_secret: Some(vec![42]),
            ..Default::default()
        };
        p.connection.server = addr.into();
        p.connection.user = "root".into();
        p
    }
    #[test]
    fn resolves_admin_by_endpoint_and_excludes_duplicate_nodes() {
        let mut entries = vec![
            profile(Mode::SystemVpn, "host.test"),
            profile(Mode::Awg, "HOST.test:51820"),
            profile(Mode::Vless, "host.test.:443"),
            profile(Mode::Vless, "other.test:443"),
        ];
        for i in 0..3 {
            assert_eq!(candidate(&entries, i), Some(0));
        }
        assert_eq!(candidate(&entries, 3), None);
        entries[0].openflux_host = Some("host.test".into());
        for i in 0..3 {
            assert_eq!(candidate(&entries, i), None);
        }
    }
    #[test]
    fn managed_peer_uses_owner_instead_of_public_endpoint() {
        let mut entries = vec![
            profile(Mode::Socks5, "management.test"),
            profile(Mode::Awg, "other.test:51820"),
        ];
        entries[1].awg_peer = Some(crate::profiles::AwgPeer {
            host: "management.test".into(),
            container: "awg".into(),
            public_key: "key".into(),
        });
        assert_eq!(candidate(&entries, 1), Some(0));
        entries[0].encrypted_secret = None;
        assert_eq!(candidate(&entries, 1), None);
    }
    #[test]
    fn ipv6_and_unrelated_ssh_accounts() {
        let mut entries = vec![
            profile(Mode::SystemVpn, "2001:db8::1"),
            profile(Mode::Vless, "[2001:db8::1]:443"),
        ];
        assert_eq!(candidate(&entries, 1), Some(0));
        entries[0].connection.user = "guest".into();
        assert_eq!(candidate(&entries, 1), None);
    }
}
