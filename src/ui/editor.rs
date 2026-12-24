use super::server_access::lang;
use super::*;
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Welcome {
    Import,
    Server,
}

fn detect_import(value: &str) -> Option<ProfileSource> {
    let value = value.trim().trim_start_matches('\u{feff}').trim_start();
    if value.starts_with("ssh-tunnel-invite-1:") {
        Some(ProfileSource::Invite)
    } else if value.starts_with("https://") || value.starts_with("vless://") {
        Some(ProfileSource::ImportVless)
    } else if value.starts_with("vpn://") || value.lines().any(|s| s.trim() == "[Interface]") {
        Some(ProfileSource::ImportAwg)
    } else {
        None
    }
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum ProfileSource {
    Ssh,
    HostAwg,
    HostVless,
    ImportAwg,
    ImportVless,
    Subscription,
    Invite,
}
impl Desktop {
    fn choose_awg_file(&mut self) {
        let result =
            select_file(tr("Открыть .conf"), "AmneziaWG (*.conf)\0*.conf\0\0").and_then(|path| {
                if let Some(path) = path {
                    if path.metadata().map_err(|e| e.to_string())?.len() > 65536 {
                        return Err("AWG: .conf > 64 KiB".into());
                    }
                    let text = std::fs::read_to_string(&path).map_err(|e| e.to_string())?;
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

    fn first_import(&mut self, ui: &mut Ui) {
        ui.label(lang(
            "Вставьте приглашение SSH Tunnel, подписку, ссылку VLESS или конфигурацию AWG.",
            "Paste an SSH Tunnel invitation, subscription, VLESS link or AWG configuration.",
        ));
        ui.add_space(10.);
        text_input(
            ui,
            egui::TextEdit::multiline(&mut self.client.password)
                .id_salt("first-import")
                .password(true)
                .desired_rows(4)
                .char_limit(65536)
                .hint_text("ssh-tunnel-invite-1:…  /  https://…  /  vless://…  /  vpn://…"),
        );
        let source = detect_import(&self.client.password);
        let label = match source {
            Some(ProfileSource::Invite) => lang("Приглашение SSH Tunnel", "SSH Tunnel invitation"),
            Some(ProfileSource::ImportVless)
                if self.client.password.trim().starts_with("https://") =>
            {
                lang("Подписка VLESS", "VLESS subscription")
            }
            Some(ProfileSource::ImportVless) => "VLESS",
            Some(ProfileSource::ImportAwg) => "AmneziaWG",
            _ if self.client.password.trim().is_empty() => lang(
                "Формат определится автоматически",
                "Format is detected automatically",
            ),
            _ => lang("Не удалось определить формат", "Unrecognized format"),
        };
        ui.colored_label(if source.is_some() { accent() } else { muted() }, label);
        ui.add_space(12.);
        action_row(ui, |ui| {
            if form_action(ui, "Открыть .conf", 154., false).clicked() {
                self.choose_awg_file();
                return;
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui
                    .add_enabled_ui(source.is_some(), |ui| {
                        form_action(ui, lang("Продолжить", "Continue"), 150., true)
                    })
                    .inner
                    .clicked()
                {
                    if let Some(kind) = source {
                        let input = std::mem::take(&mut self.client.password);
                        self.set_source(kind);
                        if kind == ProfileSource::Invite {
                            self.invitations.open_code(input.trim().into());
                        } else {
                            self.client.password = input;
                        }
                    }
                }
            });
        });
    }
    pub(super) fn manual_profile_fields(&mut self, ui: &mut Ui) {
        Self::login_fields(ui, &mut self.client, false);
    }
    pub(super) fn login_fields(ui: &mut Ui, client: &mut Client, credentials_only: bool) {
        let profile = &mut client.draft;
        let gap = if ui.ctx().screen_rect().height() < 580. {
            4.
        } else {
            8.
        };
        let old_server = profile.connection.server.clone();
        let old_user = profile.connection.user.clone();
        if credentials_only {
            detail_row(ui, "Сервер SSH", &profile.connection.server);
        } else {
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
            ui.add_space(gap);
        }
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
                    (Authentication::Key, "SSH-ключ", width),
                ];
                if let Some(value) = selection_group(ui, "auth", profile.authentication, &options) {
                    profile.authentication = value;
                }
            });
        });
        if previous != profile.authentication
            || old_server != profile.connection.server
            || old_user != profile.connection.user
        {
            client.password.clear();
        }
        ui.add_space(gap);
        if profile.authentication == Authentication::Key {
            field_label(ui, "Файл приватного ключа");
            input_frame().inner_margin(3.).show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                ui.allocate_ui_with_layout(
                    vec2(ui.available_width(), 32.0),
                    Layout::right_to_left(Align::Center),
                    |ui| {
                        let browse = draw_pill(ui, "Выбрать файл", vec2(136., 32.), false);
                        field_feedback(ui, "Файл приватного ключа", &browse);
                        if browse.clicked() {
                            match select_file(
                                "Выбрать приватный ключ SSH",
                                "Все файлы (*.*)\0*.*\0\0",
                            ) {
                                Ok(Some(path)) => match path.into_os_string().into_string() {
                                    Ok(path) => profile.connection.key = path,
                                    Err(_) => client.notices.push((
                                        "Путь к ключу содержит недопустимые символы.".into(),
                                        true,
                                    )),
                                },
                                Ok(None) => {}
                                Err(error) => client.notices.push((error, true)),
                            }
                        }
                        let name = std::path::Path::new(&profile.connection.key)
                            .file_name()
                            .and_then(|name| name.to_str())
                            .unwrap_or(tr("Файл не выбран"));
                        ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                            ui.add_space(6.);
                            let pulse = changed(ui, ui.id().with("file"), name, 0.32);
                            ui.add(
                                egui::Label::new(RichText::new(name).color(mix(
                                    muted(),
                                    mint(),
                                    pulse,
                                )))
                                .truncate(),
                            )
                            .on_hover_text(&profile.connection.key);
                        });
                    },
                );
            });
            ui.add_space(gap);
        }
        let label = if profile.authentication == Authentication::Key {
            "Пароль приватного ключа"
        } else {
            "Пароль SSH"
        };
        field(ui, label, &mut client.password, "", true);
        if profile.encrypted_secret.is_some() {
            ui.add_space(6.0);
            right_actions(ui, |ui| {
                if danger_action(ui, "Забыть пароль", 142.).clicked() {
                    profile.encrypted_secret = None;
                    client.password.clear();
                }
                action_note(
                    ui,
                    RichText::new(tr("Пароль сохранён. Для замены введите новый."))
                        .size(12.)
                        .color(muted()),
                );
            });
        }
        if !credentials_only && profile.mode == Mode::Socks5 {
            field(
                ui,
                "Локальный порт SOCKS5",
                &mut client.local_port,
                "1080",
                false,
            );
        }
    }

    fn setup_logins(&self) -> impl Iterator<Item = &crate::SavedProfile> {
        self.client.profiles.all().filter(|p| p.has_server_access())
    }

    pub(super) fn setup_from_ssh(&mut self, index: usize, mode: Mode) {
        if self.setup_pending() {
            self.setup_minimized = false;
            return;
        }
        let Some(p) = self
            .client
            .profiles
            .all()
            .nth(index)
            .filter(|p| p.has_server_access())
        else {
            return;
        };
        let Some(login) = self.setup_logins().position(|q| std::ptr::eq(p, q)) else {
            return;
        };
        let name = self.client.draft.name.clone();
        let mut owner = p.clone();
        owner.name = name.clone();
        self.new_profile();
        if let Some(editor) = &mut self.new_profile_editor {
            self.method_setup = true;
            editor.draft.name = name;
            self.hosted_access = login + 1;
            self.self_hosted = mode == Mode::Awg;
            self.discovery.start(owner, self.self_hosted);
            self.vless_host = (mode == Mode::Vless).then(Default::default);
        }
    }

    fn hosted_credentials(&mut self, ui: &mut Ui) {
        if self.method_setup {
            if let Some(p) = self.setup_logins().nth(self.hosted_access - 1) {
                detail_row(ui, "Сервер SSH", &p.connection.server);
            }
            return;
        }
        let mut labels = vec![if ENGLISH.get() {
            "Enter manually"
        } else {
            "Ввести вручную"
        }
        .to_owned()];
        labels.extend(
            self.setup_logins()
                .map(|p| format!("{} · {}", p.name, p.connection.server)),
        );
        if self.hosted_access >= labels.len() {
            self.hosted_access = 0;
        }
        if labels.len() > 1 {
            let previous = self.hosted_access;
            dropdown::list_picker(ui, "hosted-credentials", &labels, &mut self.hosted_access);
            if previous != self.hosted_access {
                self.client.password.clear();
            }
            ui.add_space(8.);
        }
        if self.hosted_access == 0 {
            self.manual_profile_fields(ui);
        } else {
            field(ui, "Имя профиля", &mut self.client.draft.name, "", false);
        }
    }

    fn setup_owner(&self) -> Result<crate::SavedProfile, String> {
        if self.hosted_access == 0 {
            return self.client.prepared_profile();
        }
        let mut p = self
            .setup_logins()
            .nth(self.hosted_access - 1)
            .ok_or("SSH access unavailable")?
            .clone();
        p.name = self.client.draft.name.trim().to_owned();
        if p.name.is_empty() {
            return Err("Enter a profile name.".into());
        }
        Ok(p)
    }

    fn subscription_fields(&mut self, ui: &mut Ui) {
        let label = ui.label(RichText::new(tr("Ссылка на подписку")).size(13.).color(muted()));
        ui.horizontal(|ui| {
            let width = ui.available_width() - 112. - ui.spacing().item_spacing.x;
            let response = ui.allocate_ui(vec2(width, 40.), |ui| {
                text_input(ui, egui::TextEdit::singleline(&mut self.client.password)
                    .password(true)
                    .hint_text("https://…")
                    .min_size(vec2(0., 20.))
                    .font(FontId::proportional(14.)))
                    .labelled_by(label.id)
            }).inner;
            if form_action(ui, "Вставить", 112., false).clicked() {
                response.request_focus();
                ui.ctx().send_viewport_cmd(egui::ViewportCommand::RequestPaste);
            }
        });
        ui.add_space(10.);
        field(ui, "Имя профиля", &mut self.client.draft.name, "Из подписки", false);
        ui.add_space(8.);
        ui.label(RichText::new(tr("Загрузим узлы VLESS. Выберите сервер после добавления.")).size(12.).color(muted()));
    }

    pub(super) fn profile_fields(&mut self, ui: &mut Ui) {
        if self.subscription_import {
            self.subscription_fields(ui);
            return;
        }
        if self.self_hosted || self.vless_host.is_some() {
            if self.discovery.checked() {
                self.discovery.show(ui, self.self_hosted, self.method_setup);
                if self.discovery.missing() {
                    if let Some(form) = &mut self.vless_host {
                        form.fields(ui);
                    }
                }
            } else {
                ui.label(lang("Сначала проверим установленные службы через SSH от root. Доступ сохранится вместе с профилем.", "Check installed services over SSH as root first. Credentials are saved with the profile."));
                self.hosted_credentials(ui);
            }
            return;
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
            if self.client.draft.encrypted_secret.is_some() {
                ui.label(
                    RichText::new(tr("Оставьте поле пустым, чтобы сохранить текущую ссылку."))
                        .color(muted())
                        .size(12.0),
                );
            }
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
                        self.choose_awg_file();
                    }
                });
            });
            if self.client.draft.encrypted_secret.is_some() {
                ui.label(
                    RichText::new(tr("Оставьте поле пустым, чтобы сохранить текущие ключи."))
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
                    .desired_rows(if ui.ctx().screen_rect().height() < 580. {
                        6
                    } else if self.client.profiles.selected.is_none() {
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

    fn installing_ssh(&self) -> bool {
        self.client.profiles.selected.is_none()
            && matches!(self.client.draft.mode, Mode::SystemVpn | Mode::Socks5)
            && !self.self_hosted
            && self.vless_host.is_none()
            && self.client.draft.connection.user.trim() == "root"
    }

    pub(super) fn profile_footer(&mut self, ui: &mut Ui) -> bool {
        if self.installing_ssh() && self.welcome == Some(Welcome::Server) {
            ui.label(RichText::new(lang(
                "Настроим SSH и проверим AWG и VLESS. В работающий AWG добавим устройство Admin 22SSH.",
                "Set up SSH and check AWG and VLESS. A running AWG service will register this device as Admin 22SSH."
            )).size(12.).color(muted()));
            ui.add_space(6.);
        } else if self.welcome == Some(Welcome::Server) {
            ui.label(
                RichText::new(lang(
                    "Проверка служб доступна для root. С другим логином сохраним только SSH.",
                    "Checking services requires root. Other accounts save SSH only.",
                ))
                .size(12.)
                .color(muted()),
            );
            ui.add_space(6.);
        } else if self.installing_ssh() {
            ui.label(
                RichText::new(tr(
                    "При сохранении установим компоненты VPN и приглашений на сервер.",
                ))
                .size(12.)
                .color(muted()),
            );
            ui.add_space(6.);
        }
        right_actions(ui, |ui| {
            let hosted = self.self_hosted || self.vless_host.is_some();
            let (label, width) = if self.subscription_import {
                ("Добавить подписку", 182.)
            } else if hosted && self.discovery.existing() {
                if self.self_hosted {
                    (lang("Использовать AWG", "Use AWG"), 195.)
                } else {
                    (lang("Получить профиль", "Import profile"), 195.)
                }
            } else if hosted && !self.discovery.missing() {
                (lang("Проверить сервер", "Check server"), 190.)
            } else if self.vless_host.is_some() {
                ("Настроить VLESS", 170.)
            } else if self.self_hosted {
                ("Настроить AWG", 160.)
            } else if self.welcome == Some(Welcome::Server) {
                (lang("Добавить сервер", "Add server"), 184.)
            } else if self.installing_ssh() {
                ("Сохранить и настроить", 210.)
            } else {
                ("Сохранить", 108.)
            };
            if ui
                .add_enabled_ui(!hosted || !self.discovery.pending(), |ui| {
                    form_action(ui, label, width, true)
                })
                .inner
                .clicked()
            {
                if let Err(error) = self.save_profile() {
                    flag_invalid(ui, &error);
                    self.client.report(Err(error), None);
                }
            }
            let cancel = form_action(ui, "Отмена", 94.0, false).clicked();
            if self.client.profiles.selected.is_some() {
                ui.add_space(8.);
                if danger_pill(ui, "Удалить профиль").clicked() {
                    self.client.confirming_delete = true;
                }
            }
            cancel
        })
        .inner
    }

    pub(super) fn save_profile(&mut self) -> Result<(), String> {
        self.setup_progress = Default::default();
        let progress = self.setup_progress.clone();
        if (self.self_hosted || self.vless_host.is_some())
            && !self.discovery.missing()
            && !self.discovery.existing()
        {
            let owner = self.setup_owner()?;
            self.discovery.start(owner, self.self_hosted);
            return Ok(());
        }
        if let Some(form) = &self.vless_host {
            let (owner, existing) = self.discovery.selection()?;
            self.profile_setup = Some(form.start(
                owner.clone(),
                Client::connection_secret(&owner)?,
                progress,
                existing,
            )?);
            self.pending_vless_owner = Some(owner);
            return Ok(());
        }
        if self.client.draft.mode == Mode::Vless {
            let profile = self.client.draft.clone();
            let input = self.client.password.clone();
            if self.subscription_import && !input.trim().starts_with("https://") {
                return Err(tr("Вставьте HTTPS-ссылку на подписку.").into());
            }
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
        if self.self_hosted {
            let (profile, existing) = self.discovery.selection()?;
            if self.awg_server.busy() {
                return Err(tr("Дождитесь завершения операции AWG.").into());
            }
            if !profile.manages_server() {
                return Err("AWG: требуется SSH-профиль root.".into());
            }
            if self
                .client
                .profiles
                .all()
                .flat_map(|p| std::iter::once(p).chain(&p.methods))
                .filter_map(|p| p.awg_peer.as_ref())
                .any(|peer| {
                    peer.host.eq_ignore_ascii_case(&profile.connection.server)
                        && Some(peer.container.as_str()) == existing.as_deref()
                })
            {
                return Err(lang(
                    "Для этого контейнера уже есть профиль AWG.",
                    "An AWG profile already exists for this container.",
                )
                .into());
            }
            self.awg_setup = Some(thread::spawn(move || {
                awg_server::setup(profile, progress, existing)
            }));
            return Ok(());
        }
        let mut profile = self.client.prepared_profile()?;
        if self.client.profiles.selected.is_none() && profile.connection.user == "root" {
            let first_server = self.welcome == Some(Welcome::Server);
            if first_server
                && self
                    .client
                    .profiles
                    .server_slot(&profile.connection.server)
                    .is_some()
            {
                return Err(lang("Сервер уже добавлен.", "Server already added.").into());
            }
            self.discovery.summary = Default::default();
            let report = self.discovery.summary.clone();
            let english = ENGLISH.get();
            let secret = Client::connection_secret(&profile)?;
            self.profile_setup = Some(thread::spawn(move || {
                ENGLISH.set(english);
                crate::invites::setup_server(&profile, secret, progress)?;
                if first_server {
                    let summary = discovery::attach_running(&mut profile).unwrap_or_else(|_| {
                        lang(
                            "SSH добавлен. Не удалось проверить AWG и VLESS.",
                            "SSH added. Could not check AWG and VLESS.",
                        )
                        .into()
                    });
                    let _ = report.set(summary);
                }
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
        let modal = crate::ui::animated_modal(ctx, egui::Id::new("confirm_profile_deletion"))
            .frame(dialog_frame())
            .show(ctx, |ui| {
                ui.set_width(386.0);
                dialog_title(ui,tr("Удалить профиль"),"Удалить");
                ui.add_space(6.0);
                ui.label(tr("Вы уверены, что хотите удалить профиль?"));
                if let Some(index) = self.client.profiles.selected {
                    if !self.client.profiles.entries[index].methods.is_empty(){
                        ui.label(if ENGLISH.get(){"All saved methods for this server will be removed from this device."}else{"С устройства будут удалены все сохранённые методы этого профиля."});
                    }
                    if self.client.profiles.entries[index].manages_server(){
                        ui.label(if ENGLISH.get(){"The SSH credentials will be removed from this device. Server services will keep running."}else{"Учётные данные SSH будут удалены с устройства. Службы на сервере продолжат работу."});
                    }
                    ui.label(
                        RichText::new(&self.client.profiles.entries[index].name).color(muted()),
                    );
                }
                ui.add_space(12.0);
                crate::ui::right_actions(ui, |ui| {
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
                if self.client.profiles.selected.is_some() {
                    ctx.data_mut(|d| d.insert_temp(egui::Id::new("focus-next-profile"), true));
                }
                self.client.editing = false;
                self.discard_routing();
            }
            self.client.report(result, Some("Профиль удалён."));
        } else if cancel || modal.should_close() {
            self.client.confirming_delete = false;
        }
    }

    pub(super) fn setup_pending(&self) -> bool {
        self.awg_setup.is_some() || self.profile_setup.is_some()
    }

    fn set_source(&mut self, source: ProfileSource) {
        self.discovery = Default::default();
        let keep_login = matches!(
            source,
            ProfileSource::Ssh | ProfileSource::HostAwg | ProfileSource::HostVless
        ) && matches!(self.client.draft.mode, Mode::SystemVpn | Mode::Socks5)
            && !self.invitations.is_import_open();
        let login = keep_login.then(|| {
            (
                std::mem::take(&mut self.client.draft.connection),
                self.client.draft.authentication,
            )
        });
        self.subscription_import = source == ProfileSource::Subscription;
        self.self_hosted = source == ProfileSource::HostAwg;
        self.vless_host = (source == ProfileSource::HostVless).then(Default::default);
        if !keep_login || source == ProfileSource::Ssh {
            self.hosted_access = 0;
        }
        if !keep_login {
            self.client.password.clear();
        }
        let name = std::mem::take(&mut self.client.draft.name);
        self.client.draft = crate::SavedProfile {
            name,
            mode: match source {
                ProfileSource::ImportAwg => Mode::Awg,
                ProfileSource::ImportVless | ProfileSource::Subscription => Mode::Vless,
                _ => Mode::SystemVpn,
            },
            ..Default::default()
        };
        if let Some((connection, authentication)) = login {
            self.client.draft.connection = connection;
            self.client.draft.authentication = authentication;
        }
        if (self.self_hosted || self.vless_host.is_some())
            && self.client.draft.connection.user.is_empty()
        {
            self.client.password.clear();
            self.client.draft.connection.user = "root".into();
        }
        if source == ProfileSource::Invite {
            self.invitations.open(crate::invite_ui::Operation::Import);
        } else {
            self.invitations.close_import();
        }
    }

    fn profile_sources(&mut self, ui: &mut Ui) {
        use ProfileSource::*;
        let mut current = if self.subscription_import {
            Subscription
        } else if self.invitations.is_import_open() {
            Invite
        } else if self.self_hosted {
            HostAwg
        } else if self.vless_host.is_some() {
            HostVless
        } else {
            match self.client.draft.mode {
                Mode::Awg => ImportAwg,
                Mode::Vless => ImportVless,
                _ => Ssh,
            }
        };
        let group = match current {
            ImportAwg | ImportVless => ImportAwg,
            Invite | Subscription => current,
            _ => Ssh,
        };
        let choice = surface(rail(), 10, 4)
            .show(ui, |ui| {
                ui.add_enabled_ui(self.invitations.can_leave_import(), |ui| {
                    ui.spacing_mut().item_spacing.x = 2.;
                    selection_group(
                        ui,
                        "profile-source",
                        group,
                        &[
                            (Ssh, "Свой сервер", 104.),
                            (Subscription, "Подписка", 90.),
                            (ImportAwg, "Импорт конфигурации", 150.),
                            (Invite, "По приглашению", 116.),
                        ],
                    )
                })
                .inner
            })
            .inner;
        if let Some(next) = choice {
            current = match (current, next) {
                (HostVless, ImportAwg) => ImportVless,
                (ImportVless, Ssh) => HostVless,
                (ImportAwg, Ssh) => HostAwg,
                _ => next,
            };
            self.set_source(current);
        }
        let options: &[_] = match choice.unwrap_or(group) {
            Invite | Subscription => return,
            ImportAwg => &[(ImportAwg, "AWG", 86.), (ImportVless, "VLESS", 94.)],
            _ => &[
                (Ssh, "SSH", 80.),
                (HostAwg, "AWG", 86.),
                (HostVless, "VLESS", 94.),
            ],
        };
        ui.add_space(8.);
        let method = ui
            .allocate_ui_with_layout(
                vec2(ui.available_width(), 36.),
                Layout::left_to_right(Align::Center),
                |ui| {
                    ui.label(
                        RichText::new(if ENGLISH.get() {
                            "Protocol"
                        } else {
                            "Протокол"
                        })
                        .size(13.)
                        .color(muted()),
                    );
                    selection_group(ui, "setup-method", current, options)
                },
            )
            .inner;
        if let Some(next) = method {
            self.set_source(next);
        }
    }

    pub(super) fn editor(&mut self, ctx: &egui::Context, live: Option<&Client>) {
        let checking_awg = self.self_hosted && self.discovery.pending();
        self.discovery.poll(ctx);
        // Only trigger on completion. Never retry a failed registration every frame.
        if checking_awg && self.discovery.single_running() && !self.setup_pending() {
            if let Err(error) = self.save_profile() {
                self.client.report(Err(error), None);
            }
        }
        // Use the current selection and profile store, including changes made while minimized.
        let awg_done = self.awg_setup.as_ref().is_some_and(|job| job.is_finished());
        let profile_done = self
            .profile_setup
            .as_ref()
            .is_some_and(|job| job.is_finished());
        if let Some(live) = live.filter(|_| awg_done || profile_done) {
            self.client.profiles = live.profiles.clone();
            self.client.profiles.selected = None;
            if self.setup_minimized || live.tunnel.is_some() {
                self.client.keep_selection_on_insert = live.profiles.selected;
            }
        }
        if awg_done {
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

                return;
            }
        }
        if profile_done {
            let vless = self.client.draft.mode == Mode::Vless;
            let adding_subscription = self.subscription_import;
            let mut lost_node = false;
            let result = self
                .profile_setup
                .take()
                .expect("finished server setup job")
                .join()
                .unwrap_or_else(|_| Err("Настройка сервера прервана.".into()))
                .and_then(|profile| {
                    if let Some(owner) = self.pending_vless_owner.take() {
                        let mut updated = self.client.profiles.clone();
                        updated.attach_method(owner, profile, self.client.keep_selection_on_insert);
                        self.client.store(updated)?;
                        self.client.load_selection();
                        Ok(())
                    } else {
                        if let (Some(old), Some(new)) =
                            (&self.client.draft.subscription, &profile.subscription)
                        {
                            if let Some(previous) = old.nodes.get(old.selected) {
                                lost_node =
                                    !new.nodes.iter().any(|n| n.endpoint == previous.endpoint);
                            }
                        }
                        self.client.save_prepared_profile(profile)
                    }
                });
            self.pending_vless_owner = None;
            let saved = result.is_ok();
            self.client.report(
                result,
                Some(
                    if let Some(report) = self
                        .discovery
                        .summary
                        .get()
                        .filter(|_| self.welcome == Some(Welcome::Server))
                    {
                        report.as_str()
                    } else if lost_node {
                        if ENGLISH.get() {
                            "Previous node is gone. Check the selected server."
                        } else {
                            "Прежний узел недоступен. Проверьте выбранный сервер."
                        }
                    } else if adding_subscription {
                        "Подписка добавлена."
                    } else if vless {
                        "Подписка обновлена."
                    } else {
                        "Сервер настроен. Профиль сохранён."
                    },
                ),
            );
            if saved {
                self.subscription_import = false;
                if self.vless_host.take().is_none() && !vless {
                    self.access.refresh();
                }
                return;
            }
        }
        if self.setup_minimized && self.setup_pending() {
            ctx.request_repaint_after(Duration::from_millis(300));
            return;
        }
        self.setup_minimized = false;
        let id = egui::Id::new("profile_editor");
        let width = (ctx.screen_rect().width() - 70.0).clamp(300.0, 520.0);
        let compact = ctx.screen_rect().height() < 580.;
        let padding = if compact { 15 } else { 22 };
        let modal = crate::ui::animated_modal(ctx, id)
            .frame(dialog_frame().inner_margin(egui::Margin::symmetric(22, padding)));
        let result = modal.show(ctx, |ui| {
            ui.set_width(width - 44.0);
            if self.awg_setup.is_some() || self.profile_setup.is_some() {
                if self.welcome == Some(Welcome::Server) {
                    status_light(
                        ui,
                        Signal::Pending,
                        lang(
                            "Настраиваем SSH и проверяем службы…",
                            "Setting up SSH and checking services…",
                        ),
                    );
                } else if self.discovery.existing() {
                    status_light(
                        ui,
                        Signal::Pending,
                        if self.self_hosted {
                            lang("Регистрируем устройство…", "Registering device…")
                        } else {
                            lang("Получаем профиль…", "Importing profile…")
                        },
                    );
                } else if self.awg_setup.is_some() {
                    install_progress(ui, &self.setup_progress, Install::Awg);
                } else if self.vless_host.is_some() {
                    install_progress(ui, &self.setup_progress, Install::Vless);
                } else if self.client.draft.mode == Mode::Vless {
                    status_light(ui, Signal::Pending, tr("Загрузка подписки…"));
                } else {
                    install_progress(ui, &self.setup_progress, Install::Ssh);
                }
                if live.is_some() {
                    ui.add_space(10.);
                    right_actions(ui, |ui| {
                        if compact_pill(ui, "Свернуть", 126., false).clicked() {
                            self.setup_minimized = true;
                        }
                    });
                }
                return false;
            }
            let mut close = false;
            action_row(ui, |ui| {
                if let Some(page) = self.welcome {
                    if ui
                        .add_enabled_ui(self.invitations.can_leave_import(), |ui| {
                            form_action(ui, lang("Назад · Esc", "Back · Esc"), 128., false)
                        })
                        .inner
                        .clicked()
                    {
                        close = true;
                    }
                    ui.strong(if page == Welcome::Server {
                        tr("Свой сервер")
                    } else {
                        lang("Импорт профиля", "Import profile")
                    });
                    return;
                }
                let title = if self.method_setup {
                    if self.self_hosted {
                        "AmneziaWG"
                    } else {
                        "VLESS"
                    }
                } else if self.client.profiles.selected.is_some() {
                    "Редактирование профиля"
                } else {
                    "Новый профиль"
                };
                dialog_title(
                    ui,
                    tr(title),
                    if self.method_setup {
                        if self.self_hosted {
                            "AWG"
                        } else {
                            "VLESS"
                        }
                    } else if self.client.profiles.selected.is_some() {
                        "Редактировать"
                    } else {
                        "Новый профиль"
                    },
                );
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
            let creating = self.client.profiles.selected.is_none();
            if self.welcome == Some(Welcome::Import)
                && !self.invitations.is_import_open()
                && !matches!(self.client.draft.mode, Mode::Awg | Mode::Vless)
            {
                ui.add_space(16.);
                self.first_import(ui);
                return close;
            }
            let tabs = creating && !self.method_setup && self.welcome.is_none();
            if tabs {
                ui.add_space(if compact { 5. } else { 10. });
                self.profile_sources(ui);
            }
            let importing = self.invitations.is_import_open();
            let limit = (ctx.screen_rect().height()
                - if tabs && !importing && !self.subscription_import {
                    if compact {
                        256.
                    } else {
                        280.
                    }
                } else if tabs {
                    232.
                } else {
                    190.
                })
            .max(110.)
                - if self.installing_ssh() { 30. } else { 0. };
            let desired = if self.subscription_import {
                196.
            } else if importing {
                216.
            } else if self.vless_host.is_some() {
                480.
            } else if self.self_hosted {
                326.
            } else if self.client.draft.mode == Mode::Vless {
                158.
            } else if self.client.draft.mode == Mode::Awg {
                294.
            } else if self.client.draft.authentication == Authentication::Key {
                298.
            } else {
                216.
            };
            let body_height = if creating && !self.method_setup && self.animate_connection {
                ctx.animate_value_with_time(id.with("body-height"), desired, 0.22)
                    .min(limit)
            } else {
                limit.min(if tabs { desired } else { 460. })
            };
            ui.add_space(if compact { 5. } else { 10. });
            ui.visuals_mut().widgets.inactive.fg_stroke.color = muted();
            let scroll = &mut ui.spacing_mut().scroll;
            scroll.floating = false;
            scroll.bar_width = 5.0;
            scroll.bar_inner_margin = 12.0;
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
                    .auto_shrink([false, true])
                    .max_height(body_height)
                    .show(ui, |ui| {
                        let transition = changed(
                            ui,
                            id.with("fields"),
                            (
                                self.self_hosted,
                                self.vless_host.is_some(),
                                self.client.draft.mode as usize,
                                self.client.draft.authentication == Authentication::Key,
                            ),
                            0.16,
                        );
                        ui.multiply_opacity(1. - 0.42 * transition);
                        self.profile_fields(ui)
                    });
                ui.add_space(6.);
                divider(ui);
                ui.add_space(6.);
                close | self.profile_footer(ui)
            }
        });
        if self.setup_pending() && live.is_some() && result.should_close() {
            self.setup_minimized = true;
        }
        if self.profile_setup.is_none()
            && self.awg_setup.is_none()
            && (result.inner || result.should_close())
            && self.invitations.can_leave_import()
        {
            self.subscription_import = false;
            self.invitations.close_import();
            self.self_hosted = false;
            self.vless_host = None;
            self.client.load_selection();
            self.client.editing = false;
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn first_import_source() {
        use super::{detect_import, ProfileSource::*};
        for (text, expected) in [
            ("ssh-tunnel-invite-1:demo", Invite),
            ("https://example.org", ImportVless),
            ("vless://test", ImportVless),
            ("vpn://demo", ImportAwg),
            ("# sample\n[Interface]\n", ImportAwg),
        ] {
            assert!(detect_import(text) == Some(expected));
        }
        assert!(detect_import("invalid").is_none());
    }
    use super::*;
    #[test]
    fn host_tabs_keep_ssh_login_but_import_never_receives_password() {
        let ctx = egui::Context::default();
        let mut d = super::super::tests::layout_fixture(&ctx);
        d.client.profiles.selected = None;
        d.client.draft.connection.user = "root".into();
        d.client.password = "fixture".into();
        assert!(d.installing_ssh());
        for source in [
            ProfileSource::HostAwg,
            ProfileSource::HostVless,
            ProfileSource::Ssh,
        ] {
            d.set_source(source);
            assert_eq!(d.client.draft.connection.server, "home.example.com");
            assert_eq!(d.client.draft.connection.user, "root");
            assert_eq!(d.client.password, "fixture");
            assert_eq!(d.installing_ssh(), source == ProfileSource::Ssh);
        }
        d.set_source(ProfileSource::ImportAwg);
        assert!(d.client.password.is_empty());
        assert!(d.client.draft.connection.server.is_empty());
        assert!(!d.installing_ssh());
    }
}

#[cfg(test)]
#[test]
fn subscription_tab_pastes_only_into_the_hidden_url_field() {
    for english in [false, true] {
        let ctx = egui::Context::default();
        let mut d = super::tests::layout_fixture(&ctx);
        d.client = d.client.new_profile_editor();
        d.client.password = "ssh-password".into();
        d.animate_connection = false;
        Desktop::apply_appearance(&ctx, &Appearance {
            english, light: english, ..Default::default()
        });
        let draw = |d: &mut Desktop, events| {
            ctx.run(egui::RawInput {
                screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(700., 520.))),
                events, ..Default::default()
            }, |ctx| d.editor(ctx, None))
        };
        let click = |d: &mut Desktop, label: &str| {
            for _ in 0..4 { draw(d, vec![]); }
            let frame = draw(d, vec![]);
            let pos = frame.shapes.iter().find_map(|s| match &s.shape {
                egui::Shape::Text(t) if t.galley.job.text == tr(label) => {
                    let center = t.pos + t.galley.size() * 0.5;
                    assert!(s.clip_rect.contains(center));
                    Some(center)
                }
                _ => None,
            }).unwrap_or_else(|| panic!("missing {label}"));
            draw(d, vec![egui::Event::PointerMoved(pos)]);
            let press = |pressed| egui::Event::PointerButton {
                pos, pressed, button: egui::PointerButton::Primary, modifiers: Default::default(),
            };
            draw(d, vec![press(true)]);
            draw(d, vec![press(false)])
        };
        click(&mut d, "Подписка");
        assert!(d.subscription_import && d.client.password.is_empty());
        assert!(d.save_profile().is_err() && d.profile_setup.is_none());
        let frame = click(&mut d, "Вставить");
        assert!(frame.viewport_output.values().any(|v| v.commands.iter().any(|c| matches!(c, egui::ViewportCommand::RequestPaste))));
        let url = "https://example.org/sub/test-token";
        let frame = draw(&mut d, vec![egui::Event::Paste(url.into())]);
        assert_eq!(d.client.password, url);
        assert!(d.client.draft.name.is_empty());
        assert!(!frame.shapes.iter().any(|s| matches!(&s.shape, egui::Shape::Text(t) if t.galley.job.text.contains("test-token"))));
        click(&mut d, "Свой сервер");
        assert!(!d.subscription_import && d.client.password.is_empty());
    }
    ENGLISH.set(false);
    LIGHT.set(false);
}
