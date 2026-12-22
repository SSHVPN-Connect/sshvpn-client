use super::server_access::lang;
use super::*;
use crate::SavedProfile;
use base64::{engine::general_purpose::STANDARD, Engine};

#[derive(Clone, serde::Deserialize)]
struct Service {
    id: String,
    label: String,
    running: bool,
    managed: bool,
}
#[derive(Default, serde::Deserialize)]
#[serde(default)]
struct Reply {
    rows: Vec<Service>,
    changed: bool,
    error: Option<String>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Action {
    List,
    Start,
    Stop,
    Update,
    Remove,
}
impl Action {
    fn command(self) -> &'static str {
        match self {
            Self::List => "list",
            Self::Start => "start",
            Self::Stop => "stop",
            Self::Update => "update",
            Self::Remove => "remove",
        }
    }
    fn label(self) -> &'static str {
        match self {
            Self::List => lang("Проверить", "Check"),
            Self::Start => lang("Запустить", "Start"),
            Self::Stop => lang("Остановить", "Stop"),
            Self::Update => lang("Обновить", "Update"),
            Self::Remove => lang("Удалить", "Remove"),
        }
    }
}

fn script(action: Action, target: &str) -> String {
    // Bundle only compile-time modules. Request data stays JSON, never shell arguments.
    let mut source = String::from("import sys, types, base64\n");
    for (name, code) in [
        ("awg", include_str!("../../server/awg.py")),
        ("vless", include_str!("../../server/vless.py")),
        ("openflux", include_str!("../../server/openflux.py")),
    ] {
        source.push_str(&format!("m=sys.modules['{name}']=types.ModuleType('{name}')\nexec(base64.b64decode('{}'),m.__dict__)\n", STANDARD.encode(code)));
    }
    let data = serde_json::json!({"action":action.command(),"target":target});
    source.push_str(
        &include_str!("../../server/services.py")
            .replace("REQUEST_B64", &STANDARD.encode(data.to_string())),
    );
    source
}

struct Job {
    host: String,
    action: Action,
    target: String,
    worker: JoinHandle<Result<Reply, String>>,
}
#[derive(Default)]
pub(super) struct Services {
    job: Option<Job>,
    snapshot: Option<(String, Vec<Service>)>,
    confirm: Option<(String, Service, Action)>,
    flux_busy: bool,
    updated: Option<Instant>,
    stale: bool,
}

impl Services {
    pub(super) fn changing(&self) -> bool {
        self.job
            .as_ref()
            .is_some_and(|job| job.action != Action::List)
    }
    pub(super) fn busy(&self) -> bool {
        self.job.is_some() || self.flux_busy
    }

    fn start(&mut self, p: &SavedProfile, action: Action, target: String) {
        if self.busy() || !openflux::eligible(p) {
            return;
        }
        let profile = p.clone();
        let english = ENGLISH.get();
        let host = profile.connection.server.clone();
        self.job = Some(Job {
            host,
            action,
            target: target.clone(),
            worker: thread::spawn(move || {
                ENGLISH.set(english);
                let secret = Client::connection_secret(&profile)?;
                let reply: Reply = crate::invites::exchange(
                    &profile.connection,
                    profile.authentication == Authentication::Password,
                    secret,
                    "python3 -I -B -",
                    &script(action, &target),
                    if action == Action::List { 45 } else { 480 },
                    false,
                )?;
                if let Some(reason) = reply.error {
                    return Err(format!(
                        "{} ({reason})",
                        lang(
                            "Проверьте состояние служб на сервере",
                            "Check the services on the server"
                        )
                    ));
                }
                Ok(reply)
            }),
        });
    }

    pub(super) fn poll(
        &mut self,
        ctx: &egui::Context,
        client: &mut Client,
        panel: &mut openflux::Panel,
    ) {
        self.flux_busy = panel.busy();
        let Some(job) = self.job.as_ref() else { return };
        if !job.worker.is_finished() {
            ctx.request_repaint_after(Duration::from_millis(150));
            return;
        }
        let job = self.job.take().unwrap();
        match job
            .worker
            .join()
            .unwrap_or_else(|_| Err("SSH worker interrupted".into()))
        {
            Ok(reply) => {
                if job.target == "flux" {
                    panel.service_changed(client, &job.host, job.action == Action::Remove);
                }
                let text = match job.action {
                    Action::List => None,
                    Action::Start => Some(lang("Служба запущена", "Service started")),
                    Action::Stop => Some(lang("Служба остановлена", "Service stopped")),
                    Action::Remove => Some(lang(
                        "Служба удалена с сервера",
                        "Service removed from server",
                    )),
                    Action::Update if reply.changed => {
                        Some(lang("Служба обновлена", "Service updated"))
                    }
                    Action::Update => Some(lang("Обновлений нет", "Already up to date")),
                };
                self.flux_busy = panel.busy();
                self.updated = Some(Instant::now());
                self.stale = false;
                self.snapshot = Some((job.host, reply.rows));
                client.report(Ok(()), text);
            }
            Err(e) => {
                if self
                    .snapshot
                    .as_ref()
                    .is_some_and(|(host, _)| *host == job.host)
                {
                    self.stale = true;
                }
                client.report(Err(e), None);
            }
        }
    }

    pub(super) fn refresh(&mut self, owner: &SavedProfile) {
        self.start(owner, Action::List, String::new());
    }

    pub(super) fn show(&mut self, ui: &mut Ui, owner: &SavedProfile, connected: bool) {
        let host = &owner.connection.server;
        let mut refresh = false;
        action_row(ui, |ui| {
            ui.strong(lang("Установленные службы", "Installed services"));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let listing = self
                    .job
                    .as_ref()
                    .is_some_and(|j| j.host == *host && j.action == Action::List);
                refresh = ui
                    .add_enabled_ui(listing || !self.busy(), |ui| refresh_button(ui, listing))
                    .inner
                    .clicked();
                if self.stale && self.snapshot.as_ref().is_some_and(|(h, _)| h == host) {
                    let mins = self.updated.map_or(0, |t| t.elapsed().as_secs() / 60);
                    ui.label(
                        RichText::new(if ENGLISH.get() {
                            format!("Cached · {mins} min ago")
                        } else {
                            format!("Кэш · {mins} мин назад")
                        })
                        .size(12.)
                        .color(muted()),
                    );
                }
            });
        });
        if refresh {
            self.start(owner, Action::List, String::new());
        }
        let current = self.job.as_ref().filter(|j| &j.host == host);
        if current.is_some() && !self.snapshot.as_ref().is_some_and(|(h, _)| h == host) {
            ui.label(lang("Проверяем службы…", "Checking services…"));
            return;
        }
        let Some((_, rows)) = self.snapshot.as_ref().filter(|(h, _)| h == host) else {
            ui.colored_label(
                muted(),
                lang(
                    "Обновите список для проверки сервера.",
                    "Refresh to check this server.",
                ),
            );
            return;
        };
        let changes = RowChange::track(
            ui,
            ("services", host),
            rows.iter().map(|r| egui::Id::new(&r.id)),
        );
        if rows.is_empty() {
            changes.gap(ui, 0, 56.);
            ui.colored_label(muted(), lang("Службы не найдены", "No services found"));
            return;
        }
        let mut start = None;
        let busy = self.busy();
        for (i, row) in rows.iter().enumerate() {
            changes.gap(ui, i, 56.);
            ui.push_id(&row.id, |ui| {
                user_table_row(ui, false, |ui| {
                    action_row(ui, |ui| {
                        let name_width = (ui.available_width() - 320.).clamp(74., 156.);
                        ui.allocate_ui_with_layout(
                            vec2(name_width, 36.),
                            Layout::left_to_right(Align::Center),
                            |ui| {
                                ui.set_min_width(name_width);
                                ui.add(
                                    egui::Label::new(RichText::new(&row.label).strong()).truncate(),
                                )
                                .on_hover_text(&row.label);
                            },
                        );
                        let pending = current.filter(|j| j.target == row.id).map(|j| j.action);
                        if let Some(action) = pending {
                            let text = match action {
                                Action::Start => lang("Запуск…", "Starting…"),
                                Action::Stop => lang("Остановка…", "Stopping…"),
                                Action::Update => lang("Обновление…", "Updating…"),
                                _ => lang("Удаление…", "Removing…"),
                            };
                            status_light(ui, Signal::Pending, text);
                        } else if row.running {
                            status_light(ui, Signal::Online, lang("Работает", "Running"));
                        } else {
                            status_light(ui, Signal::Offline, lang("Остановлена", "Stopped"));
                        }
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if !row.managed {
                                ui.colored_label(muted(), lang("Внешняя", "External"))
                                    .on_hover_text(lang(
                                        "Управляется другим приложением",
                                        "Managed by another app",
                                    ));
                                return;
                            }
                            let toggle = if row.running {
                                Action::Stop
                            } else {
                                Action::Start
                            };
                            for (action, icon) in [
                                (Action::Remove, "Удалить"),
                                (Action::Update, "Загрузить обновление"),
                                (toggle, ""),
                            ] {
                                if pending == Some(action) {
                                    let (rect, _) = ui.allocate_exact_size(
                                        vec2(if icon.is_empty() { 106. } else { 36. }, 36.),
                                        Sense::hover(),
                                    );
                                    activity_icon(ui, rect.center());
                                    continue;
                                }
                                let available =
                                    !self.stale && !busy && (!connected || action == Action::Start);
                                let r = ui
                                    .add_enabled_ui(available, |ui| {
                                        if icon.is_empty() {
                                            return compact_pill(ui, action.label(), 106., false);
                                        }
                                        let (r, response) = icon_button(
                                            ui,
                                            action.label(),
                                            action == Action::Remove,
                                        );
                                        paint_action_icon(
                                            ui,
                                            r.center(),
                                            icon,
                                            if action == Action::Remove {
                                                error_color()
                                            } else {
                                                text_color()
                                            },
                                        );
                                        response
                                    })
                                    .inner
                                    .on_disabled_hover_text(if self.stale {
                                        lang("Обновите список", "Refresh the list")
                                    } else if connected {
                                        lang("Сначала отключите туннель", "Disconnect first")
                                    } else {
                                        lang("Дождитесь завершения операции", "Wait for completion")
                                    });
                                if r.clicked() {
                                    if action == Action::Start {
                                        start = Some(row.id.clone());
                                    } else {
                                        self.confirm = Some((host.clone(), row.clone(), action));
                                    }
                                }
                            }
                        });
                    });
                })
            });
        }
        changes.gap(ui, rows.len(), 56.);
        if let Some(target) = start {
            self.start(owner, Action::Start, target);
        }
        let Some((h, row, action)) = self.confirm.clone() else {
            return;
        };
        if h != *host {
            self.confirm = None;
            return;
        }
        let modal=animated_modal(ui.ctx(),egui::Id::new("service-confirm")).frame(dialog_frame()).show(ui.ctx(),|ui|{
            ui.set_width(408.);
            ui.spacing_mut().item_spacing.y=12.;
            ui.heading(format!("{} {}?",action.label(),row.label));
            ui.label(RichText::new(host).color(muted()));
            ui.label(match action {
                Action::Remove if row.id=="flux"=>lang("Канал ssh-tunnel и его ключи будут удалены. Если это последний канал, установщик удалит OpenFlux с сервера.","Removes the ssh-tunnel channel and keys. Removing the last channel uninstalls OpenFlux."),
                Action::Remove=>lang("Контейнер и его конфигурация будут удалены. Все пользователи потеряют доступ. Локальный профиль останется.","The container and configuration will be deleted. All users will lose access. The local profile will remain."),
                Action::Update if row.id=="flux"=>lang("Обновление общего ядра может перезапустить все каналы OpenFlux на сервере.","Updating the shared core may restart all OpenFlux channels on the server."),
                Action::Update=>lang("Установим версию из этой сборки клиента, сохранив конфигурацию. Возможен краткий перерыв связи.","Use the version bundled with this client, keeping the configuration. Connections may be interrupted."),
                _=>lang("Все пользователи этой службы будут отключены до её запуска.","All users of this service will be disconnected until it starts again."),
            });
            right_actions(ui,|ui|{
                let yes=ui.add_enabled_ui(!connected && !busy,|ui|if action==Action::Update {pill(ui,action.label(),130.,true)}else{danger_action(ui,action.label(),130.)}).inner.clicked();
                (yes,compact_pill(ui,"Отмена",105.,false).clicked())
            }).inner
        });
        if modal.inner.0 {
            self.start(owner, action, row.id);
        }
        if modal.inner.0 || modal.inner.1 || modal.should_close() {
            self.confirm = None;
        }
    }
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;
    #[test]
    fn refresh_retains_only_current_hosts_rows_and_marks_failed_snapshot() {
        let ctx = egui::Context::default();
        let mut desktop = super::super::tests::layout_fixture(&ctx);
        let mut owner = desktop.client.draft.clone();
        let host = owner.connection.server.clone();
        let mut services = Services {
            snapshot: Some((
                host.clone(),
                vec![Service {
                    id: "demo".into(),
                    label: "Example service".into(),
                    managed: true,
                    running: true,
                }],
            )),
            updated: Some(Instant::now()),
            job: Some(Job {
                host,
                target: "demo".into(),
                action: Action::Update,
                worker: thread::spawn(|| Err("offline".into())),
            }),
            ..Default::default()
        };
        let draw = |services: &mut Services, p: &SavedProfile| {
            ctx.run(Default::default(), |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| services.show(ui, p, false));
            })
            .shapes
            .into_iter()
            .filter_map(|s| match s.shape {
                egui::Shape::Text(t) => Some(t.galley.job.text.clone()),
                _ => None,
            })
            .collect::<Vec<_>>()
        };
        let rows = draw(&mut services, &owner);
        assert!(rows.iter().any(|r| r == "Example service"));
        assert!(rows.iter().any(|r| r == "Обновление…"));
        owner.connection.server = "other.example.org".into();
        assert!(!draw(&mut services, &owner)
            .iter()
            .any(|r| r == "Example service"));
        while services.busy() {
            services.poll(&ctx, &mut desktop.client, &mut desktop.openflux);
            thread::yield_now();
        }
        let rows = draw(&mut services, &desktop.client.draft);
        assert!(rows.iter().any(|r| r == "Example service"));
        assert!(rows.iter().any(|r| r.contains("Кэш")));
    }
}
