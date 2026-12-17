use super::*;
impl Desktop {
    pub(super) fn manual_profile_fields(&mut self, ui: &mut Ui) {
        let profile = &mut self.client.draft;
        ui.columns(2, |cols| {
            field(&mut cols[0], "Имя профиля", &mut profile.name, "", false);
            field(
                &mut cols[1],
                "Адрес SSH",
                &mut profile.connection.server,
                "",
                false,
            );
        });
        ui.add_space(8.0);
        let previous = profile.authentication;
        ui.columns(2, |cols| {
            field(
                &mut cols[0],
                "Имя пользователя",
                &mut profile.connection.user,
                "",
                false,
            );
            let ui = &mut cols[1];
            field_label(ui, "Способ входа");
            input_frame().inner_margin(3.).show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                let width = ((ui.available_width() - ui.spacing().item_spacing.x - 2.) * 0.5)
                    .floor()
                    .max(50.0);
                let options = [
                    (Authentication::Password, "Пароль SSH", width),
                    (Authentication::Key, "Приватный ключ", width),
                ];
                if let Some(value) = selection_group(ui, "auth", profile.authentication, &options) {
                    profile.authentication = value;
                }
            });
        });
        if previous != profile.authentication {
            self.client.password.clear();
        }
        ui.add_space(8.0);
        if profile.authentication == Authentication::Key {
            field_label(ui, "Файл приватного ключа");
            input_frame().inner_margin(3.).show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                ui.allocate_ui_with_layout(
                    vec2(ui.available_width(), 32.0),
                    Layout::right_to_left(Align::Center),
                    |ui| {
                        if draw_pill(ui, "Выбрать файл", vec2(136., 32.), false).clicked()
                        {
                            match select_file(
                                "Выбрать приватный ключ SSH",
                                "Все файлы (*.*)\0*.*\0\0",
                            ) {
                                Ok(Some(path)) => match path.into_os_string().into_string() {
                                    Ok(path) => profile.connection.key = path,
                                    Err(_) => self.client.notices.push((
                                        "Путь к ключу содержит недопустимые символы.".into(),
                                        true,
                                    )),
                                },
                                Ok(None) => {}
                                Err(error) => self.client.notices.push((error, true)),
                            }
                        }
                        let name = std::path::Path::new(&profile.connection.key)
                            .file_name()
                            .and_then(|name| name.to_str())
                            .unwrap_or(tr("Файл не выбран"));
                        ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                            ui.add_space(6.);
                            ui.add(egui::Label::new(RichText::new(name).color(muted())).truncate())
                                .on_hover_text(&profile.connection.key);
                        });
                    },
                );
            });
            ui.add_space(8.0);
        }
        let label = if profile.authentication == Authentication::Key {
            "Пароль приватного ключа"
        } else {
            "Пароль SSH"
        };
        field(ui, label, &mut self.client.password, "", true);
        if profile.encrypted_secret.is_some() {
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    RichText::new(tr("Пароль сохранён. Введите новый, чтобы заменить его."))
                        .size(12.0)
                        .color(muted()),
                );
                if danger_action(ui, "Забыть пароль", 142.).clicked() {
                    profile.encrypted_secret = None;
                    self.client.password.clear();
                }
            });
        }
        if profile.mode == Mode::Socks5 {
            field(
                ui,
                "Локальный порт SOCKS5",
                &mut self.client.local_port,
                "1080",
                false,
            );
        }
    }

    pub(super) fn profile_fields(&mut self, ui: &mut Ui) {
        if self.vless_host.is_some() {
            ui.colored_label(muted(), tr("SSH · root · установка Docker и Xray"));
            ui.add_space(6.);
            self.manual_profile_fields(ui);
            ui.add_space(12.);
            divider(ui);
            ui.add_space(12.);
            if let Some(form) = &mut self.vless_host {
                form.fields(ui);
            }
            return;
        }
        if self.self_hosted {
            ui.horizontal(|ui|{
                ui.colored_label(muted(),if ENGLISH.get() {"SSH · root · Docker installation if needed"}else{"SSH · root · установка Docker при необходимости"});
                info_tip(ui,tr("SSH root · Docker и AmneziaWG установятся, если их ещё нет. Будет создан отдельный профиль устройства."));
            });
            ui.add_space(6.);
        }
        if self.client.draft.mode == Mode::Vless {
            field(
                ui,
                "Имя профиля",
                &mut self.client.draft.name,
                "Необязательно",
                false,
            );
            ui.add_space(10.0);
            field(
                ui,
                "Ссылка VLESS или подписка",
                &mut self.client.password,
                "vless://…  /  https://…",
                true,
            );
            let note = if self.client.draft.encrypted_secret.is_some() {
                "Оставьте поле пустым, чтобы сохранить текущую ссылку."
            } else {
                "Вставьте vless:// (включая XHTTP) или HTTPS-ссылку на подписку. Поддерживаются JSON-группы Xray."
            };
            ui.label(RichText::new(tr(note)).color(muted()).size(12.0));
            return;
        }
        if self.client.draft.mode == Mode::Awg {
            field(
                ui,
                "Имя профиля",
                &mut self.client.draft.name,
                "AmneziaWG",
                false,
            );
            ui.add_space(8.0);
            action_row(ui, |ui| {
                field_label(ui, "Конфигурация AWG");
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if compact_pill(ui, "Открыть .conf", 136.0, false).clicked() {
                        let result =
                            select_file(tr("Открыть .conf"), "AmneziaWG (*.conf)\0*.conf\0\0")
                                .and_then(|path| {
                                    if let Some(path) = path {
                                        if path.metadata().map_err(|e| e.to_string())?.len() > 65536
                                        {
                                            return Err("AWG: .conf > 64 KiB".into());
                                        }
                                        let text = std::fs::read_to_string(&path)
                                            .map_err(|e| e.to_string())?;
                                        if self.client.draft.name.is_empty() {
                                            self.client.draft.name = path
                                                .file_stem()
                                                .unwrap_or_default()
                                                .to_string_lossy()
                                                .into_owned();
                                        }
                                        self.client.password = text;
                                    }
                                    Ok(())
                                });
                        self.client.report(result, None);
                    }
                });
            });
            if self.client.draft.encrypted_secret.is_some() {
                ui.label(
                    RichText::new(tr(
                        "Конфигурация сохранена. Оставьте поле пустым, чтобы сохранить ключи.",
                    ))
                    .size(12.0)
                    .color(muted()),
                );
            }
            ui.add_space(6.0);
            text_input(
                ui,
                egui::TextEdit::multiline(&mut self.client.password)
                    .id_salt("awg-config")
                    .password(true)
                    .char_limit(65536)
                    .desired_rows(if self.client.profiles.selected.is_none() {
                        8
                    } else {
                        4
                    })
                    .hint_text("vpn://…   /   [Interface] … [Peer]"),
            );
            return;
        }
        if self.client.draft.connection.is_invited() {
            field(
                ui,
                "Имя профиля",
                &mut self.client.draft.name,
                "Домашний сервер",
                false,
            );
            ui.add_space(12.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new(tr("Способ входа")).color(muted()));
                badge(ui, "По приглашению", false);
            });
        } else {
            self.manual_profile_fields(ui);
        }
    }

    pub(super) fn profile_footer(&mut self, ui: &mut Ui) -> bool {
        ui.horizontal(|ui| {
            if self.client.profiles.selected.is_some()
                && danger_pill(ui, "Удалить профиль").clicked()
            {
                self.client.confirming_delete = true;
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let (label, width) = if self.vless_host.is_some() {
                    ("Настроить VLESS", 170.)
                } else if self.self_hosted {
                    ("Настроить AWG", 160.)
                } else {
                    ("Сохранить", 108.)
                };
                if form_action(ui, label, width, true).clicked() {
                    if let Err(error) = self.save_profile() {
                        self.client.report(Err(error), None);
                    }
                }
                form_action(ui, "Отмена", 84.0, false).clicked()
            })
            .inner
        })
        .inner
    }

    pub(super) fn save_profile(&mut self) -> Result<(), String> {
        if let Some(form) = &self.vless_host {
            self.profile_setup =
                Some(form.start(self.client.settings()?, self.client.password.clone())?);
            return Ok(());
        }
        if self.client.draft.mode == Mode::Vless {
            let profile = self.client.draft.clone();
            let input = self.client.password.clone();
            if input.trim().starts_with("https://") {
                self.profile_setup = Some(thread::spawn(move || {
                    crate::vless::prepare(profile, &input)
                }));
            } else {
                self.client
                    .save_prepared_profile(crate::vless::prepare(profile, &input)?)?;
                self.client.report(Ok(()), Some("Профиль сохранён."));
            }
            return Ok(());
        }
        let profile = self.client.prepared_profile()?;
        if self.self_hosted {
            if self.awg_server.busy() {
                return Err(tr("Дождитесь завершения операции AWG.").into());
            }
            if !manages_server(&profile) {
                return Err("AWG: требуется SSH-профиль root.".into());
            }
            self.awg_setup = Some(thread::spawn(move || awg_server::setup(profile)));
            return Ok(());
        }
        if self.client.profiles.selected.is_none() && profile.connection.user == "root" {
            let secret = Client::connection_secret(&profile)?;
            self.profile_setup = Some(thread::spawn(move || {
                crate::invites::setup_server(&profile, secret)?;
                Ok(profile)
            }));
        } else {
            self.client.save_prepared_profile(profile)?;
            self.client.report(Ok(()), Some("Профиль сохранён."));
        }
        Ok(())
    }

    pub(super) fn confirm_profile_deletion(&mut self, ctx: &egui::Context) {
        if !self.client.confirming_delete {
            return;
        }
        let modal = egui::Modal::new(egui::Id::new("confirm_profile_deletion"))
            .frame(dialog_frame())
            .show(ctx, |ui| {
                ui.set_width(386.0);
                ui.heading(tr("Удалить профиль"));
                ui.add_space(6.0);
                ui.label(tr("Вы уверены, что хотите удалить профиль?"));
                if let Some(index) = self.client.profiles.selected {
                    ui.label(
                        RichText::new(&self.client.profiles.entries[index].name).color(muted()),
                    );
                }
                ui.add_space(12.0);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let confirm = danger_pill(ui, "Удалить").clicked();
                    let cancel = compact_pill(ui, "Отмена", 104.0, false).clicked();
                    (cancel, confirm)
                })
                .inner
            });
        let (cancel, confirm) = modal.inner;
        if confirm {
            self.client.confirming_delete = false;
            let result = self.client.delete_profile();
            if result.is_ok() {
                self.client.editing = false;
                self.discard_routing();
            }
            self.client.report(result, Some("Профиль удалён."));
        } else if cancel || modal.should_close() {
            self.client.confirming_delete = false;
        }
    }

    pub(super) fn editor(&mut self, ctx: &egui::Context) {
        if self.awg_setup.as_ref().is_some_and(|job| job.is_finished()) {
            let result = self
                .awg_setup
                .take()
                .unwrap()
                .join()
                .unwrap_or_else(|_| Err("AWG: SSH interrupted".into()))
                .and_then(|setup| awg_server::save_pair(&mut self.client, setup))
                .map(|manager| self.awg_server = manager);
            let saved = result.is_ok();
            self.client.report(result, Some("Профиль сохранён."));
            if saved {
                self.self_hosted = false;
                self.profile_tab = ProfileTab::Connection;
                self.expanded_groups.insert(ProfileGroup::Awg);
                self.expanded_groups.insert(ProfileGroup::Ssh);
                return;
            }
        }
        if self
            .profile_setup
            .as_ref()
            .is_some_and(|worker| worker.is_finished())
        {
            let vless = self.client.draft.mode == Mode::Vless;
            let result = self
                .profile_setup
                .take()
                .expect("finished server setup job")
                .join()
                .unwrap_or_else(|_| Err("Настройка сервера прервана.".into()))
                .and_then(|profile| self.client.save_prepared_profile(profile));
            let saved = result.is_ok();
            self.client.report(
                result,
                Some(if vless {
                    "Подписка обновлена."
                } else {
                    "Сервер настроен. Профиль сохранён."
                }),
            );
            if saved {
                if self.vless_host.take().is_some() {
                    self.expanded_groups.insert(ProfileGroup::Vless);
                } else if !vless {
                    self.access.refresh();
                }
                return;
            }
        }
        let id = egui::Id::new("profile_editor");
        let width = (ctx.screen_rect().width() - 70.0).clamp(300.0, 520.0);
        let modal = egui::Modal::new(id)
            .frame(surface(card(), 18, 22))
            .backdrop_color(Color32::from_rgba_unmultiplied(13, 13, 23, 185));
        let result = modal.show(ctx, |ui| {
            ui.set_width(width - 44.0);
            if self.awg_setup.is_some() {
                ctx.request_repaint_after(Duration::from_millis(120));
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label(tr("Проверяем Docker и настраиваем AmneziaWG…"));
                });
                return false;
            }
            if self.profile_setup.is_some() {
                ctx.request_repaint_after(Duration::from_millis(120));
                if self.vless_host.is_some() {
                    ui.horizontal(|ui| {
                        ui.spinner();
                        ui.label(tr("Настраиваем Xray по SSH…"));
                    });
                    return false;
                }
                if self.client.draft.mode == Mode::Vless {
                    ui.horizontal(|ui| {
                        ui.spinner();
                        ui.label(tr("Загрузка подписки…"));
                    });
                    return false;
                }
                ui.heading(tr("Настройка сервера"));
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label(tr("Подготавливаем VPN и приглашения по SSH…"));
                });
                return false;
            }
            let mut close = false;
            action_row(ui, |ui| {
                let title = if self.client.profiles.selected.is_some() {
                    "Редактирование профиля"
                } else {
                    "Новый профиль"
                };
                ui.heading(RichText::new(tr(title)).strong());
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    close = ui
                        .add_enabled_ui(self.invitations.can_leave_import(), |ui| {
                            let (rect, response) = toolbar_button(ui, "Закрыть");
                            self.assets.close.draw_tinted(
                                ui,
                                rect.center() - vec2(10.0, 10.0),
                                text_color(),
                            );
                            response.clicked()
                        })
                        .inner;
                });
            });
            if self.client.profiles.selected.is_none() {
                ui.add_space(10.0);
                let importing = self.invitations.is_import_open();
                surface(rail(), 9, 4).show(ui, |ui| {
                    let options = [
                        (0, "SSH", 72.0),
                        (1, "По приглашению", 136.0),
                        (2, "AWG", 74.0),
                        (3, "VLESS", 82.0),
                    ];
                    let source = if importing {
                        1
                    } else if self.self_hosted || self.client.draft.mode == Mode::Awg {
                        2
                    } else if self.vless_host.is_some() || self.client.draft.mode == Mode::Vless {
                        3
                    } else {
                        0
                    };
                    if let Some(selected) = ui
                        .add_enabled_ui(self.invitations.can_leave_import(), |ui| {
                            selection_group(ui, "profile-source", source, &options)
                        })
                        .inner
                    {
                        let next = match selected {
                            2 => Mode::Awg,
                            3 => Mode::Vless,
                            _ => Mode::SystemVpn,
                        };
                        if self.vless_host.take().is_some()
                            || self.self_hosted
                            || ProfileGroup::of(next) != ProfileGroup::of(self.client.draft.mode)
                        {
                            self.client.password.clear();
                            self.client.draft = crate::SavedProfile {
                                mode: next,
                                name: self.client.draft.name.clone(),
                                ..Default::default()
                            };
                        }
                        self.self_hosted = false;
                        if selected == 1 {
                            self.invitations.open(crate::invite_ui::Operation::Import);
                        } else {
                            self.invitations.close_import();
                        }
                    }
                });
            }
            let importing = self.invitations.is_import_open();
            let creating = self.client.profiles.selected.is_none();
            let awg_source =
                creating && !importing && (self.self_hosted || self.client.draft.mode == Mode::Awg);
            let vless_source = creating
                && !importing
                && (self.vless_host.is_some() || self.client.draft.mode == Mode::Vless);
            let mut body_height = (ctx.screen_rect().height() - 232.0)
                .clamp(120.0, if creating { 304. } else { 294. });
            let body_top = ui.next_widget_position().y;
            if awg_source || vless_source {
                ui.add_space(8.);
                surface(rail(), 9, 4).show(ui, |ui| {
                    let options = [
                        (false, "Импорт конфигурации", 174.),
                        (true, "Свой сервер", 126.),
                    ];
                    let source_id = if vless_source {
                        "vless-source"
                    } else {
                        "awg-source"
                    };
                    if let Some(hosted) = selection_group(
                        ui,
                        source_id,
                        self.self_hosted || self.vless_host.is_some(),
                        &options,
                    ) {
                        self.self_hosted = hosted && awg_source;
                        self.vless_host = (hosted && vless_source).then(Default::default);
                        self.client.password.clear();
                        self.client.draft = crate::SavedProfile {
                            name: self.client.draft.name.clone(),
                            mode: if hosted {
                                Mode::SystemVpn
                            } else if vless_source {
                                Mode::Vless
                            } else {
                                Mode::Awg
                            },
                            ..Default::default()
                        };
                        if hosted {
                            self.client.draft.connection.user = "root".into();
                        }
                    }
                });
                body_height = (body_height - (ui.next_widget_position().y - body_top)).max(64.);
            }
            ui.add_space(10.0);
            let scroll = &mut ui.spacing_mut().scroll;
            scroll.floating = false;
            scroll.bar_width = 5.0;
            scroll.bar_inner_margin = 9.0;
            scroll.bar_outer_margin = 3.0;
            if importing {
                self.invitations
                    .show(ctx, &mut self.client, Some(ui), Some(body_height));
                close
            } else {
                egui::ScrollArea::vertical()
                    .id_salt((
                        "profile-fields",
                        self.self_hosted,
                        self.vless_host.is_some(),
                        self.client.draft.mode == Mode::Awg,
                    ))
                    .auto_shrink([false, !creating])
                    .max_height(body_height)
                    .show(ui, |ui| self.profile_fields(ui));
                ui.add_space(6.);
                divider(ui);
                ui.add_space(6.);
                close | self.profile_footer(ui)
            }
        });
        if self.profile_setup.is_none()
            && self.awg_setup.is_none()
            && (result.inner || result.should_close())
            && self.invitations.can_leave_import()
        {
            self.invitations.close_import();
            self.self_hosted = false;
            self.vless_host = None;
            self.client.load_selection();
            self.client.editing = false;
        }
    }
}
