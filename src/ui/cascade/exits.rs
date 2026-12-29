use super::*;

#[derive(PartialEq)]
enum Source {
    Current,
    Server,
    Config,
}

pub(super) struct Editor {
    id: String,
    name: String,
    fallback: String,
    source: Source,
    closing_config: bool,
    progress: f32,
    server: usize,
    config: String,
}

impl Editor {
    pub(super) fn new(exit: &Value) -> Self {
        Self {
            id: s(&exit["id"]).into(),
            name: s(&exit["name"]).into(),
            fallback: s(&exit["fallback"]).into(),
            source: Source::Current,
            closing_config: false,
            progress: 0.,
            server: 0,
            config: String::new(),
        }
    }
}

fn section_break(ui: &mut Ui) {
    ui.add_space(5.);
    divider(ui);
    ui.add_space(5.);
}

impl Editor {
    fn replacement(&mut self, ui: &mut Ui, sources: &[String]) {
        let open = self.source != Source::Current;
        let target = if open { 1. } else { 0. };
        let dt = ui.input(|i| i.stable_dt.min(0.05));
        self.progress = if motion_enabled(ui.ctx()) {
            self.progress + (target - self.progress).clamp(-dt / 0.26, dt / 0.26)
        } else {
            target
        };
        if self.progress != target {
            ui.ctx().request_repaint();
        }
        let t = self.progress;
        if t <= 0. {
            return;
        }
        let ease = t * t * (3. - 2. * t);
        let tabs = sources.len() > 1;
        let height = if tabs { 154. } else { 108. };
        let rect = Rect::from_min_size(ui.cursor().left_top(), vec2(ui.available_width(), height));
        let clip = Rect::from_min_size(rect.min, vec2(rect.width(), height * ease));
        let mut body = ui.new_child(
            egui::UiBuilder::new()
                .id_salt("exit-replace")
                .max_rect(rect.translate(vec2(0., -8. * (1. - ease)))),
        );
        body.set_clip_rect(ui.clip_rect().intersect(clip));
        body.set_opacity(ease);
        if !open {
            body.disable();
        }
        ui.add_space(height * ease);
        if tabs {
            body.horizontal(|ui| {
                if compact_pill(
                    ui,
                    l("Выбрать сервер", "Select server"),
                    176.,
                    !self.show_config(),
                )
                .clicked()
                {
                    self.source = Source::Server;
                }
                if compact_pill(
                    ui,
                    l("Вставить конфигурацию", "Paste configuration"),
                    218.,
                    self.show_config(),
                )
                .clicked()
                {
                    self.source = Source::Config;
                }
            });
        }
        let config = self.show_config();
        screen_body(&mut body, "exit-replacement", usize::from(config), |ui| {
            if config {
                field_label(ui, l("Конфигурация AWG", "AWG configuration"));
                egui::ScrollArea::vertical()
                    .id_salt("exit-config-scroll")
                    .max_height(72.)
                    .show(ui, |ui| {
                        text_input(
                            ui,
                            egui::TextEdit::multiline(&mut self.config)
                                .hint_text(l(
                                    "Вставьте содержимое файла .conf",
                                    "Paste the contents of a .conf file",
                                ))
                                .password(true)
                                .desired_rows(3)
                                .char_limit(65536),
                        );
                    });
            } else {
                dropdown::list_picker(ui, "exit-source", sources, &mut self.server);
                field_label(
                    ui,
                    l(
                        "При сохранении на сервере появится новый пользователь AWG.",
                        "Saving creates a new AWG peer on the server.",
                    ),
                );
            }
        });
    }

    fn show_config(&self) -> bool {
        self.source == Source::Config || (self.source == Source::Current && self.closing_config)
    }

    fn address_row(&mut self, ui: &mut Ui, endpoint: &str, has_servers: bool) {
        let replacing = self.source != Source::Current;
        let label = if replacing {
            l("Отменить замену", "Keep current")
        } else {
            l("Заменить", "Replace")
        };
        let width = if replacing { 158. } else { 110. };
        ui.horizontal(|ui| {
            let left = ui.available_width() - width - ui.spacing().item_spacing.x;
            ui.allocate_ui_with_layout(vec2(left, 42.), Layout::top_down(Align::Min), |ui| {
                ui.set_width(left);
                ui.spacing_mut().item_spacing.y = 4.;
                field_label(ui, l("Текущий адрес", "Current endpoint"));
                ui.add(
                    egui::Label::new(RichText::new(endpoint).size(15.).color(text_color()))
                        .truncate(),
                )
                .on_hover_text(endpoint);
            });
            if compact_pill(ui, label, width, false).clicked() {
                self.closing_config = self.source == Source::Config;
                self.server = 0;
                self.config.clear();
                self.source = if replacing {
                    Source::Current
                } else if has_servers {
                    Source::Server
                } else {
                    Source::Config
                };
            }
        });
    }
}

impl Panel {
    pub(super) fn exit_dialog(
        &mut self,
        ctx: &egui::Context,
        servers: &[(String, Exit)],
    ) -> Option<(Value, Option<Exit>)> {
        let draft = self.exit_editor.as_mut()?;
        let current = rows(&self.state["exits"])
            .iter()
            .find(|e| e["id"] == draft.id)?;
        let own = format!("up:{}", draft.id);
        let options: Vec<_> = choices(&self.state)
            .into_iter()
            .filter(|(k, _)| k != &own)
            .collect();
        let labels: Vec<_> = options.iter().map(|(_, label)| label.clone()).collect();
        let mut sources = vec![l("Выберите сервер", "Select server").to_owned()];
        sources.extend(servers.iter().map(|s| s.0.clone()));
        let mut save = false;
        let mut cancel = false;
        let modal = animated_modal(ctx, egui::Id::new("cascade-exit-settings"))
            .frame(dialog_frame())
            .show(ctx, |ui| {
                ui.set_width(460.);
                dialog_title(ui, l("Настройки выхода", "Exit settings"), "Настройки");
                ui.add_space(12.);
                ui.spacing_mut().scroll.floating = false;
                egui::ScrollArea::vertical()
                    .max_height((ctx.screen_rect().height() - 190.).max(130.))
                    .show(ui, |ui| {
                        ui.set_min_width(ui.available_width());
                        ui.spacing_mut().item_spacing.y = 8.;
                        form_field(
                            ui,
                            l("Название выхода", "Exit name"),
                            egui::TextEdit::singleline(&mut draft.name).char_limit(64),
                        );
                        section_break(ui);
                        draft.address_row(ui, s(&current["endpoint"]), !servers.is_empty());
                        draft.replacement(ui, &sources);
                        section_break(ui);
                        field_label(
                            ui,
                            l("Если сервер недоступен", "If the server is unavailable"),
                        );
                        let mut index = options
                            .iter()
                            .position(|(key, _)| key == &draft.fallback)
                            .unwrap_or(1);
                        dropdown::list_picker(ui, "exit-fallback", &labels, &mut index);
                        draft.fallback.clone_from(&options[index].0);
                        if draft.fallback == "direct" {
                            field_label(
                                ui,
                                l(
                                    "При сбое сайты увидят IP первого сервера.",
                                    "Sites will see the entry server IP on failure.",
                                ),
                            );
                        }
                    });
                ui.add_space(12.);
                let valid = !draft.name.trim().is_empty()
                    && match draft.source {
                        Source::Current => {
                            draft.name.trim() != s(&current["name"])
                                || draft.fallback != current["fallback"]
                        }
                        Source::Config => !draft.config.trim().is_empty(),
                        Source::Server => draft.server > 0 && draft.server <= servers.len(),
                    };
                right_actions(ui, |ui| {
                    save = ui
                        .add_enabled_ui(valid, |ui| {
                            compact_pill(ui, l("Сохранить", "Save"), 132., true)
                        })
                        .inner
                        .clicked();
                    cancel = compact_pill(ui, l("Отмена", "Cancel"), 105., false).clicked();
                });
                Some(())
            });
        if !save && !cancel && !modal.should_close() {
            return None;
        }
        let draft = self.exit_editor.take()?;
        if !save {
            return None;
        }
        let mut req =
            json!({"op":"edit_exit","id":draft.id,"name":draft.name.trim(),"path":draft.fallback});
        let replacement = match draft.source {
            Source::Current => None,
            Source::Config => {
                req["config"] = Value::String(draft.config);
                None
            }
            Source::Server => Some(servers.get(draft.server.checked_sub(1)?)?.1.clone()),
        };
        Some((req, replacement))
    }
}
