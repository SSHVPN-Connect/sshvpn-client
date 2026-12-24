use super::server_access::{lang, section_title, server_icon};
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
    Restart,
    Update,
    Remove,
}
impl Action {
    fn command(self) -> &'static str {
        match self {
            Self::List => "list",
            Self::Start => "start",
            Self::Stop => "stop",
            Self::Restart => "restart",
            Self::Update => "update",
            Self::Remove => "remove",
        }
    }
    fn label(self) -> &'static str {
        match self {
            Self::List => lang("Проверить", "Check"),
            Self::Start => lang("Запустить", "Start"),
            Self::Restart => lang("Перезапустить", "Restart"),
            Self::Stop => lang("Остановить", "Stop"),
            Self::Update => lang("Обновить", "Update"),
            Self::Remove => lang("Удалить", "Remove"),
        }
    }
}

pub(super) fn script(action: &str, target: &str) -> String {
    // Bundle only compile-time modules. Request data stays JSON, never shell arguments.
    let mut source = String::from("import sys, types, base64\n");
    for (name, code) in [
        ("awg", include_str!("../../server/awg.py")),
        ("vless", include_str!("../../server/vless.py")),
        ("openflux", include_str!("../../server/openflux.py")),
    ] {
        source.push_str(&format!("m=sys.modules['{name}']=types.ModuleType('{name}')\nexec(base64.b64decode('{}'),m.__dict__)\n", STANDARD.encode(code)));
    }
    let data = serde_json::json!({"action":action,"target":target});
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

fn service_details(ui: &mut Ui, row: &Service, narrow: bool, state: (Signal, &str), stale: bool) {
    ui.spacing_mut().item_spacing.x = 10.;
    let icon = row.label.split(" · ").next().unwrap_or("Сервер");
    server_icon(ui, icon);
    let name_width = if narrow {
        (ui.available_width() - 144.).max(60.)
    } else {
        (ui.available_width() - 350.).clamp(122., 240.)
    };
    let name = |ui: &mut Ui| {
        ui.add(egui::Label::new(RichText::new(&row.label).strong()).truncate())
            .on_hover_text(if row.managed {
                row.label.as_str()
            } else {
                lang(
                    "Внешняя установка. Обновляйте через исходное приложение.",
                    "External installation. Update in the original app.",
                )
            });
    };
    let status = |ui: &mut Ui| {
        let response = status_light(ui, state.0, state.1);
        if stale {
            response.on_hover_text(lang(
                "Обновите список для проверки состояния",
                "Refresh to check the current status",
            ));
        }
    };
    ui.allocate_ui_with_layout(
        vec2(name_width, if narrow { 46. } else { 36. }),
        if narrow {
            Layout::top_down(Align::Min)
        } else {
            Layout::left_to_right(Align::Center)
        },
        |ui| {
            ui.set_width(name_width);
            ui.spacing_mut().item_spacing.y = 4.;
            name(ui);
            if narrow {
                status(ui);
            }
        },
    );
    if !narrow {
        status(ui);
    }
}

fn service_actions(
    ui: &mut Ui,
    row: &Service,
    narrow: bool,
    pending: Option<Action>,
    stale: bool,
    busy: bool,
    connected: bool,
) -> Option<Action> {
    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
        ui.spacing_mut().item_spacing.x = 8.;
        let toggle = if row.running {
            Action::Stop
        } else {
            Action::Start
        };
        let toggle_icon = if narrow {
            if row.running {
                "Остановить узел"
            } else {
                "Запустить узел"
            }
        } else {
            ""
        };
        for (action, icon) in [
            (Action::Remove, "Удалить"),
            if row.managed {
                (Action::Update, "Загрузить обновление")
            } else {
                (Action::Restart, "Повторить")
            },
            (toggle, toggle_icon),
        ] {
            if action == Action::Restart && !row.running {
                continue;
            }
            if pending == Some(action) {
                let (rect, _) = ui.allocate_exact_size(
                    vec2(if icon.is_empty() { 112. } else { 36. }, 36.),
                    Sense::hover(),
                );
                activity_icon(ui, rect.center());
                continue;
            }
            let available = !stale && !busy && (!connected || action == Action::Start);
            let r = ui
                .add_enabled_ui(available, |ui| {
                    if icon.is_empty() {
                        return compact_pill(ui, action.label(), 112., false);
                    }
                    let (r, response) = icon_button(ui, action.label(), action == Action::Remove);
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
                .on_disabled_hover_text(if stale {
                    lang("Обновите список", "Refresh the list")
                } else if busy {
                    lang("Дождитесь завершения операции", "Wait for completion")
                } else {
                    lang("Сначала отключите туннель", "Disconnect first")
                });
            if r.clicked() {
                return Some(action);
            }
        }
        None
    })
    .inner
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
        if self.busy() || !p.has_server_access() {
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
                    &script(action.command(), &target),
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
                    Action::Restart => Some(lang("Служба перезапущена", "Service restarted")),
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
            section_title(ui, lang("Установленные службы", "Installed services"));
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
                    let age = if mins == 0 {
                        lang("менее минуты назад", "less than a minute ago").to_owned()
                    } else if ENGLISH.get() {
                        format!("{mins} min ago")
                    } else {
                        format!("{mins} мин назад")
                    };
                    ui.label(
                        RichText::new(lang("Данные устарели", "Outdated"))
                            .size(12.)
                            .color(Signal::Pending.color()),
                    )
                    .on_hover_text(format!(
                        "{} {age}",
                        lang("Последняя проверка:", "Last checked:")
                    ));
                }
            });
        });
        if refresh {
            self.start(owner, Action::List, String::new());
        }
        let current = self.job.as_ref().filter(|j| &j.host == host);
        if current.is_some() && !self.snapshot.as_ref().is_some_and(|(h, _)| h == host) {
            status_light(
                ui,
                Signal::Pending,
                lang("Проверяем службы…", "Checking services…"),
            );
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
        let narrow = ui.available_width() < 550.;
        let height = if narrow { 72. } else { 60. };
        surface(rail(), 12, 0).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 0.;
            for (i, row) in rows.iter().enumerate() {
                changes.gap(ui, i, height + 1.);
                if i > 0 {
                    divider(ui);
                }
                let pending = current.filter(|j| j.target == row.id).map(|j| j.action);
                let state = match pending {
                    Some(Action::Start) => (Signal::Pending, lang("Запуск…", "Starting…")),
                    Some(Action::Restart) => (Signal::Pending, lang("Перезапуск…", "Restarting…")),
                    Some(Action::Stop) => (Signal::Pending, lang("Остановка…", "Stopping…")),
                    Some(Action::Update) => (Signal::Pending, lang("Обновление…", "Updating…")),
                    Some(_) => (Signal::Pending, lang("Удаление…", "Removing…")),
                    None if self.stale => (Signal::Unknown, lang("Нет данных", "Unknown")),
                    None if row.running => (Signal::Online, lang("Работает", "Running")),
                    None => (Signal::Offline, lang("Остановлена", "Stopped")),
                };
                ui.push_id(&row.id, |ui| {
                    egui::Frame::NONE
                        .inner_margin(egui::Margin::symmetric(12, 0))
                        .show(ui, |ui| {
                            ui.allocate_ui_with_layout(
                                vec2(ui.available_width(), height),
                                Layout::left_to_right(Align::Center),
                                |ui| {
                                    service_details(ui, row, narrow, state, self.stale);
                                    if let Some(action) = service_actions(
                                        ui, row, narrow, pending, self.stale, busy, connected,
                                    ) {
                                        if action == Action::Start && row.managed {
                                            start = Some(row.id.clone());
                                        } else {
                                            self.confirm =
                                                Some((host.clone(), row.clone(), action));
                                        }
                                    }
                                },
                            );
                        });
                });
            }
            changes.gap(ui, rows.len(), height + 1.);
        });
        if let Some(target) = start {
            self.start(owner, Action::Start, target);
            return;
        }
        let Some((h, row, action)) = self.confirm.clone() else {
            return;
        };
        if h != *host
            || self.stale
            || !rows
                .iter()
                .any(|r| r.id == row.id && r.running == row.running && r.managed == row.managed)
        {
            self.confirm = None;
            return;
        }
        let modal=animated_modal(ui.ctx(),egui::Id::new("service-confirm")).frame(dialog_frame()).show(ui.ctx(),|ui|{
            ui.set_width(408.);
            ui.spacing_mut().item_spacing.y=12.;
            let icon = match action {
                Action::Remove => "Удалить",
                Action::Stop => "Остановить узел",
                Action::Start => "Запустить узел",
                Action::Restart => "Повторить",
                _ => "Обновить",
            };
            dialog_title(ui,&format!("{} {}?",action.label(),row.label),icon);
            ui.label(RichText::new(host).color(muted()));
            ui.label(match action {
                Action::Start => lang("Запустится существующий контейнер AWG с его текущими настройками.", "Start the existing AWG container with its current settings."),
                Action::Restart => lang("На время перезапуска соединения пользователей прервутся. Настройки контейнера сохранятся.", "Connections will drop briefly. The container settings will be preserved."),
                Action::Remove if !row.managed => lang("Контейнер AWG создан вне SSH Tunnel. Все пользователи потеряют доступ. Данные и ключи внутри контейнера будут удалены. Подключённые тома останутся на сервере.", "This external AWG container and its internal data and keys will be deleted. All users will lose access. Mounted volumes will remain on the server."),
                Action::Remove if row.id=="flux"=>lang("Канал ssh-tunnel и его ключи будут удалены. Если это последний канал, установщик удалит OpenFlux с сервера.","Removes the ssh-tunnel channel and keys. Removing the last channel uninstalls OpenFlux."),
                Action::Remove=>lang("Контейнер и его конфигурация будут удалены. Все пользователи потеряют доступ. Локальный профиль останется.","The container and configuration will be deleted. All users will lose access. The local profile will remain."),
                Action::Update if row.id=="flux"=>lang("Обновление общего ядра может перезапустить все каналы OpenFlux на сервере.","Updating the shared core may restart all OpenFlux channels on the server."),
                Action::Update=>lang("Установим версию из этой сборки клиента, сохранив конфигурацию. Возможен краткий перерыв связи.","Use the version bundled with this client, keeping the configuration. Connections may be interrupted."),
                _=>lang("Все пользователи этой службы будут отключены до её запуска.","All users of this service will be disconnected until it starts again."),
            });
            right_actions(ui,|ui|{
                let enabled = !busy && (!connected || action == Action::Start);
                let yes = ui.add_enabled_ui(enabled, |ui| match action {
                    Action::Remove | Action::Stop => danger_action(ui,action.label(),130.),
                    _ => pill(ui,action.label(),166.,true),
                }).inner.clicked();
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
    fn external_awg_commands_wait_for_confirmation() {
        for action in [Action::Start, Action::Stop, Action::Restart, Action::Remove] {
            let ctx = egui::Context::default();
            let owner = super::super::tests::layout_fixture(&ctx).client.draft;
            let running = action != Action::Start;
            let mut services = Services {
                snapshot: Some((
                    owner.connection.server.clone(),
                    vec![Service {
                        id: "external".into(),
                        label: "AWG · Legacy".into(),
                        running,
                        managed: false,
                    }],
                )),
                ..Default::default()
            };
            let mut draw = |events| {
                ctx.run(
                    egui::RawInput {
                        events,
                        screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(740., 520.))),
                        ..Default::default()
                    },
                    |ctx| {
                        egui::CentralPanel::default()
                            .show(ctx, |ui| services.show(ui, &owner, false));
                    },
                )
            };
            draw(vec![]);
            let frame = draw(vec![]);
            let y = frame
                .shapes
                .iter()
                .find_map(|s| match &s.shape {
                    egui::Shape::Text(t) if t.galley.job.text == "AWG · Legacy" => {
                        Some(t.pos.y + t.galley.size().y * 0.5)
                    }
                    _ => None,
                })
                .unwrap();
            let x = match action {
                Action::Remove => 700.,
                Action::Restart => 656.,
                _ => 580.,
            };
            let pos = pos2(x, y);
            for pressed in [true, false] {
                draw(vec![
                    egui::Event::PointerMoved(pos),
                    egui::Event::PointerButton {
                        pos,
                        button: egui::PointerButton::Primary,
                        pressed,
                        modifiers: Default::default(),
                    },
                ]);
            }
            assert!(
                services
                    .confirm
                    .as_ref()
                    .is_some_and(|(_, row, a)| row.id == "external" && *a == action),
                "{}",
                action.command()
            );
            assert!(services.job.is_none());
        }
    }

    #[test]
    fn service_rows_fit_the_panel_and_align_statuses() {
        let ctx = egui::Context::default();
        let owner = super::super::tests::layout_fixture(&ctx).client.draft;
        let mut services = Services {
            snapshot: Some((
                owner.connection.server.clone(),
                vec![
                    Service {
                        id: "awg".into(),
                        label: "AWG".into(),
                        running: true,
                        managed: false,
                    },
                    Service {
                        id: "vless".into(),
                        label: "VLESS · TCP 65535".into(),
                        running: false,
                        managed: true,
                    },
                ],
            )),
            ..Default::default()
        };
        for width in [396., 436., 549., 550., 736.] {
            let frame = ctx.run(Default::default(), |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    let panel = ui.allocate_ui_with_layout(
                        vec2(width, 260.),
                        Layout::top_down(Align::Min),
                        |ui| services.show(ui, &owner, false),
                    );
                    assert!(
                        panel.response.rect.width() <= width + 1.,
                        "overflow at {width}"
                    );
                });
            });
            let text_rect = |label: &str| {
                frame
                    .shapes
                    .iter()
                    .find_map(|s| match &s.shape {
                        egui::Shape::Text(t) if t.galley.job.text == label => {
                            Some(Rect::from_min_size(t.pos, t.galley.size()))
                        }
                        _ => None,
                    })
                    .expect(label)
            };
            let name = text_rect("AWG");
            let status = text_rect("Работает");
            assert!((status.left() - text_rect("Остановлена").left()).abs() < 1.);
            assert!(!frame.shapes.iter().any(|s| matches!(&s.shape, egui::Shape::Text(t) if t.galley.job.text == "Только просмотр")));
            if width < 550. {
                assert!(name.bottom() < status.top());
            } else {
                assert!(name.right() < status.left());
                assert!(status.right() < text_rect("Остановить").left());
            }
        }
    }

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
        assert!(rows.iter().any(|r| r == "Данные устарели"));
        assert!(rows.iter().any(|r| r == "Нет данных"));
        assert!(!rows.iter().any(|r| r == "Работает"));
    }
}
