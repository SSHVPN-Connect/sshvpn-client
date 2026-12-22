use super::*;
use crate::SavedProfile;

pub(super) fn lang(ru: &'static str, en: &'static str) -> &'static str {
    if ENGLISH.get() {
        en
    } else {
        ru
    }
}

pub(super) fn section_title(ui: &mut Ui, title: &str) {
    ui.label(RichText::new(title).size(15.).strong().color(text_color()));
}

pub(super) fn server_icon(ui: &mut Ui, name: &str) {
    let (rect, _) = ui.allocate_exact_size(vec2(32., 32.), Sense::hover());
    ui.painter().rect_filled(rect, 9, row());
    paint_action_icon(ui, rect.center(), name, muted());
}

#[derive(Default)]
pub(super) struct Access {
    editor: Option<(Option<usize>, Client)>,
    pub(super) services: services::Services,
}

const HEADER: f32 = 32.;
const GAP: f32 = 6.;
const PADDING: i8 = 15;

impl Access {
    fn host(client: &Client) -> Option<&str> {
        let p = client.profiles.entries.get(client.profiles.selected?)?;
        if p.connection.is_invited() || p.subscription.is_some() {
            return None;
        }
        p.endpoint()
    }

    pub(super) fn reserved_height(client: &Client) -> f32 {
        if Self::host(client).is_some() {
            HEADER + 2. * (f32::from(PADDING) + 1.) + GAP + 8.
        } else {
            0.
        }
    }

    pub(super) fn section(&mut self, ui: &mut Ui, client: &mut Client) {
        let Some(index) = client.profiles.selected else {
            // Saved SSH logins are still available in the setup wizard.
            if let Some(login) = client.profiles.servers.first() {
                ui.label(lang(
                    "Сохранённые данные SSH доступны при создании профиля.",
                    "Saved SSH credentials are available when creating a profile.",
                ))
                .on_hover_text(&login.connection.server);
            }
            return;
        };
        let Some(host) = Self::host(client).map(str::to_owned) else {
            return;
        };
        ui.add_space(GAP);
        surface(card(), 16, PADDING).show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            self.panel(ui, client, index, &host);
        });
    }

    fn panel(&mut self, ui: &mut Ui, client: &mut Client, index: usize, host: &str) {
        let login = client.profiles.login_index(index);
        let id = ui.make_persistent_id(("server-management", index, host));
        let mut state =
            egui::collapsing_header::CollapsingState::load_with_default_open(ui.ctx(), id, false);
        let title = lang("Управление сервером", "Server management");
        let (rect, response, hover) = control(ui, vec2(ui.available_width(), HEADER), title);
        if response.clicked() {
            state.toggle(ui);
            ui.data_mut(|d| d.insert_temp(id.with("reveal"), state.is_open()));
        }
        let icon = Rect::from_min_size(rect.min, vec2(HEADER, HEADER));
        ui.painter()
            .rect_filled(icon, 9, mix(card(), accent(), 0.11 + 0.08 * hover));
        paint_action_icon(ui, icon.center(), "Управление сервером", accent());
        let heading = ui.painter().text(
            rect.left_center() + vec2(44., 0.),
            Align2::LEFT_CENTER,
            title,
            FontId::proportional(16.),
            mix(text_color(), accent(), hover),
        );
        let center = rect.right_center() - vec2(8., 0.);
        let width = center.x - heading.right() - 40.;
        if width > 64. {
            let address = compact_name(ui.painter(), host, width, 13.);
            ui.painter().text(
                center - vec2(22., 0.),
                Align2::RIGHT_CENTER,
                &address,
                FontId::proportional(13.),
                muted(),
            );
            if address != host {
                response.clone().on_hover_text(host);
            }
        }
        let rot =
            egui::emath::Rot2::from_angle(state.openness(ui.ctx()) * std::f32::consts::FRAC_PI_2);
        ui.painter().add(egui::Shape::line(
            [vec2(-2., -4.), vec2(2., 0.), vec2(-2., 4.)]
                .into_iter()
                .map(|p| center + rot * p)
                .collect(),
            Stroke::new(1.6_f32, muted()),
        ));
        if response.clicked() && state.is_open() {
            if let Some(i) = login {
                self.services.refresh(client.profiles.at(i));
            }
        }
        let body = state.show_body_unindented(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.add_space(4.);
            divider(ui);
            self.show(ui, client, login, host);
        });
        if !self.services.busy()
            && state.openness(ui.ctx()) >= 1.
            && ui
                .data_mut(|d| d.remove_temp::<bool>(id.with("reveal")))
                .unwrap_or(false)
        {
            if let Some(body) = body {
                let mut target = rect.union(body.response.rect);
                target.max.y = target
                    .bottom()
                    .min(rect.top() + ui.clip_rect().height() - 24.);
                ui.scroll_to_rect(target, None);
            }
        }
    }

    fn show(&mut self, ui: &mut Ui, client: &mut Client, index: Option<usize>, host: &str) {
        let owner = index.map(|i| client.profiles.at(i));
        let connected = client.tunnel.is_some() || client.disconnecting.is_some();
        let editable = !connected && !self.services.busy();
        ui.add_space(8.);
        section_title(ui, lang("Учётные данные SSH", "SSH credentials"));
        surface(rail(), 12, 12).show(ui, |ui| {
            action_row(ui, |ui| {
                ui.spacing_mut().item_spacing.x = 10.;
                let compact = ui.available_width() < 480. && owner.is_some();
                server_icon(ui, "SSH");
                let address = owner.map_or_else(
                    || host.to_owned(),
                    |p| format!("{}@{}", p.connection.user, p.connection.server),
                );
                ui.allocate_ui_with_layout(
                    vec2(
                        (ui.available_width() - if compact { 46. } else { 158. }).max(60.),
                        36.,
                    ),
                    Layout::top_down(Align::Min),
                    |ui| {
                        ui.spacing_mut().item_spacing.y = 2.;
                        ui.add(egui::Label::new(RichText::new(&address).strong()).truncate())
                            .on_hover_text(&address);
                        let method = match owner {
                            Some(p) if p.authentication == Authentication::Key => {
                                tr("Приватный ключ")
                            }
                            Some(_) => tr("Пароль SSH"),
                            None => lang("Не настроены", "Not configured"),
                        };
                        ui.label(RichText::new(method).color(muted()).size(12.));
                    },
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let label = if owner.is_some() {
                        "Редактировать"
                    } else {
                        lang("Настроить SSH", "Set up SSH")
                    };
                    if ui
                        .add_enabled_ui(editable, |ui| {
                            if compact {
                                let (r, response) = toolbar_button(ui, label);
                                paint_action_icon(ui, r.center(), label, text_color());
                                response
                            } else {
                                compact_pill(ui, label, 148., false)
                            }
                        })
                        .inner
                        .on_disabled_hover_text(if connected {
                            lang("Сначала отключите туннель", "Disconnect first")
                        } else {
                            lang("Дождитесь завершения операции", "Wait for completion")
                        })
                        .clicked()
                    {
                        let mut edit = client.new_profile_editor();
                        if let Some(p) = owner {
                            edit.profiles.entries = vec![p.clone()];
                            edit.profiles.selected = Some(0);
                            edit.load_selection();
                        } else {
                            edit.draft.connection.server = host.to_owned();
                            edit.draft.connection.user = "root".into();
                            edit.draft.name = client.draft.name.clone();
                        }
                        self.editor = Some((index, edit));
                    }
                });
            });
        });
        ui.add_space(8.);
        if let Some(p) = owner.filter(|p| p.has_server_access()) {
            self.services.show(ui, p, connected);
        } else {
            section_title(ui, lang("Установленные службы", "Installed services"));
            ui.colored_label(
                muted(),
                lang(
                    "Для проверки нужен SSH-доступ root.",
                    "Use a root SSH login to check services.",
                ),
            );
        }
        let Some((original, editor)) = &mut self.editor else {
            return;
        };
        if *original != index
            || !crate::profiles::same_server(host, &editor.draft.connection.server)
        {
            self.editor = None;
            return;
        }
        let mut close = false;
        let modal = animated_modal(ui.ctx(), egui::Id::new("edit-access"))
            .frame(dialog_frame())
            .show(ui.ctx(), |ui| {
                ui.set_width(484.);
                dialog_title(
                    ui,
                    lang("Учётные данные SSH", "SSH credentials"),
                    "Управление сервером",
                );
                ui.add_space(8.);
                egui::ScrollArea::vertical()
                    .max_height((ui.ctx().screen_rect().height() - 190.).max(120.))
                    .show(ui, |ui| Desktop::login_fields(ui, editor, true));
                ui.add_space(10.);
                right_actions(ui, |ui| {
                    if ui
                        .add_enabled_ui(editable, |ui| pill(ui, "Сохранить", 140., true))
                        .inner
                        .clicked()
                    {
                        let result = save_credentials(client, index, editor);
                        if let Err(error) = &result {
                            flag_invalid(ui, error);
                        }
                        close = result.is_ok();
                        if close {
                            if let Some(i) = client
                                .profiles
                                .selected
                                .and_then(|selected| client.profiles.login_index(selected))
                            {
                                self.services.refresh(client.profiles.at(i));
                            }
                        }
                        client.report(
                            result,
                            Some(lang("Данные SSH сохранены", "SSH credentials saved")),
                        );
                    }
                    if compact_pill(ui, "Отмена", 110., false).clicked() {
                        close = true;
                    }
                });
            });
        client.notices.append(&mut editor.notices);
        if close || modal.should_close() {
            self.editor = None;
        }
    }
}

fn save_credentials(
    client: &mut Client,
    index: Option<usize>,
    editor: &Client,
) -> Result<(), String> {
    let p: SavedProfile = editor.prepared_profile()?;
    if p.authentication == Authentication::Password && p.encrypted_secret.is_none() {
        return Err(tr("Введите пароль SSH").into());
    }
    let mut updated = client.profiles.clone();
    if let Some(i) = index {
        let old = updated.at_mut(i);
        if old.connection.server != p.connection.server
            || old.connection.is_invited()
            || !matches!(old.mode, Mode::SystemVpn | Mode::Socks5)
        {
            return Err(lang(
                "Сервер изменился. Откройте настройки заново.",
                "Server changed. Reopen settings.",
            )
            .into());
        }
        old.connection.user = p.connection.user;
        old.connection.key = p.connection.key;
        old.authentication = p.authentication;
        old.encrypted_secret = p.encrypted_secret;
    } else {
        if !p.manages_server() {
            return Err(lang("Для управления нужен root.", "Root access required.").into());
        }
        updated.remember_owner(p);
    }
    client.store(updated)?;
    if index.is_some() && index == client.profiles.selected {
        client.load_selection();
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn one_server_keeps_owner_separate_from_device_and_other_logins() {
        let ctx = egui::Context::default();
        let mut d = super::super::tests::layout_fixture(&ctx);
        let c = &mut d.client;
        let mut owner = c.draft.clone();
        owner.connection.user = "root".into();
        owner.authentication = Authentication::Key;
        owner.openflux_host = Some(owner.connection.server.clone());
        owner.openflux_secret = Some(vec![12]);
        let mut other = owner.clone();
        other.connection.server = "other.example.com".into();
        c.profiles.servers = vec![other, owner.clone()];
        c.profiles.entries[0].mode = Mode::Awg;
        c.profiles.entries[0].connection.server = "home.example.com:5566".into();
        let i = c.profiles.login_index(0).unwrap();
        assert_eq!(i, 2);
        let root = tempfile::tempdir().unwrap();
        c.directory = Ok(root.path().to_owned());
        let mut edit = c.new_profile_editor();
        edit.profiles.entries = vec![owner];
        edit.profiles.selected = Some(0);
        edit.load_selection();
        let key = root.path().join("new-private-key");
        std::fs::write(&key, "fixture").unwrap();
        edit.draft.connection.key = key.to_string_lossy().into_owned();
        save_credentials(c, Some(i), &edit).unwrap();
        assert_eq!(c.profiles.at(i).connection.key, key.to_string_lossy());
        assert_eq!(c.profiles.at(i).openflux_secret, Some(vec![12]));
        assert_eq!(c.profiles.entries.len(), 1);
        assert!(c.profiles.entries[0].mode == Mode::Awg);
        assert_eq!(c.profiles.servers[0].connection.server, "other.example.com");
    }
}
