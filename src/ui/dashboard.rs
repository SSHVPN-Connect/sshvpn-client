use super::*;
impl Desktop {
    pub(super) fn appbar(&mut self, ui: &mut Ui) {
        rounded(rail(), 0, 12)
            .inner_margin(egui::Margin::symmetric(24, 13))
            .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.horizontal(|ui| {
                let (logo, _) = ui.allocate_exact_size(vec2(32.0, 32.0), Sense::hover());
                self.assets.mark.draw(ui, logo.min);
                ui.label(RichText::new("SSH Tunnel").size(17.0).strong());
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let stopping = self.client.disconnecting.is_some();
                    let ready = self.client.tunnel.as_ref().is_some_and(Connection::is_ready);
                    let busy = stopping || (self.client.tunnel.is_some() && !ready);
                    let status = if stopping { "Отключение…" }
                        else if cfg!(target_os="macos") && ready && matches!(&self.client.tunnel,Some(Connection::Awg(_))) { "Туннель активен" }
                        else if ready { "Подключено" }
                        else if matches!(&self.client.tunnel, Some(Connection::Vpn(vpn)) if vpn.is_configuring_adapter()) {
                            "Настройка адаптера"
                        } else if busy { "Подключение…" } else { "Не подключено" };

                    if ui.add_enabled_ui(self.update.is_none(), |ui| compact_pill(ui, "Проверить обновления", 185.0, false)).inner.clicked() {
                        self.check_for_update(false);
                    }

                    let last = self.last_profile_index();
                    let show = self.client.active_profile.as_ref().map(|profile| (
                        profile.name.clone(), profile.server.clone(), profile.mode, profile.socks_port, profile.ipv4_routing.clone(),
                    )).or_else(|| last.map(|index| {
                        let profile = &self.client.profiles.entries[index];
                        (profile.name.clone(), profile.connection.server.clone(), profile.mode, profile.connection.socks_port, profile.ipv4_routing.clone())
                    }));
                    let dot = ui.add_enabled_ui(!busy, |ui| {
                        let font=FontId::proportional(13.);
                        let label=tr(status);
                        let width=ui.painter().layout_no_wrap(label.to_owned(),font.clone(),text_color()).size().x+42.;
                        let (rect, response, hover) = control(ui, vec2(width, 36.0), label);
                        let tint = if ready { mint() } else if busy { palette(0x80bfff,0x245d9a) } else { error_color() };
                        ui.painter().rect(rect, 10, mix(card(),tint,0.07+0.07*hover), Stroke::new(1_f32,mix(border(),tint,0.48)), StrokeKind::Inside);
                        ui.painter().text(rect.left_center()+vec2(29.,0.),Align2::LEFT_CENTER,label,font,tint);
                        let wave = if self.animate_connection && (ready || busy) {
                            ui.ctx().request_repaint_after(Duration::from_millis(30));
                            let time = ui.input(|input| input.time) as f32;
                            0.72 + 0.28 * (time * if busy { 7.0 } else { 2.7 }).cos()
                        } else { 1.0 };
                        let center=rect.left_center()+vec2(15.,0.);
                        ui.painter().circle_filled(center,6.+2.*wave,tint.gamma_multiply(0.16*wave));
                        ui.painter().circle_filled(center,4.,tint);
                        response
                    }).inner.on_hover_ui(|ui| {
                        ui.label(RichText::new(tr(status)).strong());
                        if let Some((name, server, mode, port, routing)) = &show {
                            ui.label(RichText::new(name).strong());
                            let endpoint = if *mode == Mode::Socks5 { format!("127.0.0.1:{port}") } else { server.clone() };
                            ui.label(RichText::new(format!("{endpoint} · {}", mode.label())).monospace().color(muted()));
                            if *mode == Mode::SystemVpn {
                                let route = if routing.by_application { "По приложениям" } else if routing.split { "Список CIDR" }
                                    else if routing.exclude_ru { "IPv4 без IP из РФ" } else { "Весь IPv4-трафик" };
                                ui.label(RichText::new(tr(route)).color(muted()));
                            }
                        }
                    });
                    if ready && show.as_ref().is_some_and(|(_,_,mode,_,_)| *mode == Mode::Socks5) {
                        dot.context_menu(|ui| {
                            if ui.button(tr("Копировать адрес прокси")).clicked() {
                                if let Some(Connection::Socks(tunnel)) = &self.client.tunnel {
                                    ui.ctx().copy_text(tunnel.endpoint().to_string());
                                    self.client.notices.push(("Адрес прокси скопирован.".into(),false));
                                }
                                ui.close_menu();
                            }
                        });
                    }
                    if dot.clicked() {
                        self.change_connection(last.or(self.client.profiles.selected));
                    }
                    if let Some(active) = self.client.active_profile.as_ref().filter(|_| {
                        self.client.tunnel.is_some() && !self.profile_switch_on(self.client.profiles.selected)
                    }) {
                        let space = ui.available_width().min(220.);
                        let label = compact_name(ui.painter(), &active.name, space, 14.);
                        ui.label(RichText::new(label).size(14.).color(if ready {mint()} else {muted()}))
                            .on_hover_text(&active.name);
                    } else if ui.available_width()>56. {
                        ui.label(RichText::new(env!("CARGO_PKG_VERSION")).monospace().color(muted()));
                    }
                });
            });
        });
    }

    pub(super) fn profile_sidebar(&mut self, ui: &mut Ui) {
        let selection = self.client.profiles.selected;
        let mut select = None;
        let width = ui.available_width();
        ui.spacing_mut().item_spacing.y = 8.0;
        ui.label(RichText::new(tr("Профили")).strong().size(16.0));
        let add = ui
            .add_enabled_ui(
                self.client.directory.is_ok() && self.client.disconnecting.is_none(),
                |ui| compact_pill(ui, "Новый профиль", width, false),
            )
            .inner
            .clicked();
        ui.add_space(4.0);
        egui::ScrollArea::vertical()
            .id_salt("profile-list")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                let entries = &self.client.profiles.entries;
                let current = selection.map(|i| (i, ProfileGroup::of(entries[i].mode)));
                if current != self.sidebar_selection {
                    self.sidebar_selection = current;
                    if let Some((_, group)) = current {
                        self.expanded_groups.insert(group);
                    }
                }
                let active = self.client.active_profile.as_ref();
                let dot = if self
                    .client
                    .tunnel
                    .as_ref()
                    .is_some_and(Connection::is_ready)
                {
                    mint()
                } else {
                    Color32::from_rgb(92, 170, 255)
                };
                for (group, label) in [
                    (ProfileGroup::Ssh, "SSH"),
                    (ProfileGroup::Awg, "AWG"),
                    (ProfileGroup::Vless, "VLESS"),
                ] {
                    let members = entries
                        .iter()
                        .enumerate()
                        .filter(|(_, p)| ProfileGroup::of(p.mode) == group);
                    let count = members.clone().count();
                    let (rect, response, hover) = ui
                        .push_id(label, |ui| {
                            control(ui, vec2(ui.available_width(), 40.0), label)
                        })
                        .inner;
                    if response.clicked() && !self.expanded_groups.remove(&group) {
                        self.expanded_groups.insert(group);
                    }
                    let open = self.expanded_groups.contains(&group);
                    let selected = self.tools.page == 0 && current.is_some_and(|(_, g)| g == group);
                    ui.painter().rect_filled(
                        rect,
                        9,
                        mix(if selected { row() } else { rail() }, hover_color(), hover),
                    );
                    ui.painter().text(
                        rect.left_center() + vec2(32., 0.),
                        Align2::LEFT_CENTER,
                        label,
                        FontId::proportional(14.),
                        text_color(),
                    );
                    ui.painter().text(
                        rect.right_center() - vec2(12., 0.),
                        Align2::RIGHT_CENTER,
                        count.to_string(),
                        FontId::proportional(12.),
                        muted(),
                    );
                    if !open && active.is_some_and(|p| ProfileGroup::of(p.mode) == group) {
                        ui.painter()
                            .circle_filled(rect.right_center() - vec2(42., 0.), 3.5, dot);
                    }
                    let height = if count == 0 {
                        24.0
                    } else {
                        count as f32 * (38.0 + ui.spacing().item_spacing.y)
                    };
                    let Some(mut body) = sidebar_body(
                        ui,
                        &response,
                        open,
                        self.animate_connection,
                        height + 4.0,
                        if selected { accent() } else { muted() },
                    ) else {
                        continue;
                    };
                    let ui = &mut body;
                    if count == 0 {
                        ui.painter().text(
                            ui.cursor().left_top() + vec2(16., 10.),
                            Align2::LEFT_CENTER,
                            tr("Нет сохранённых профилей"),
                            FontId::proportional(12.),
                            muted(),
                        );
                    }
                    for (index, profile) in members {
                        ui.push_id(index, |ui| {
                            let (mut rect, response, hover) =
                                control(ui, vec2(ui.available_width(), 38.0), &profile.name);
                            rect.min.x += 15.0;
                            let admin = manages_server(profile);
                            let selected = self.tools.page == 0 && selection == Some(index);
                            let fill = if selected { hover_color() } else { rail() };
                            ui.painter().rect_filled(rect, 8, mix(fill, row(), hover));
                            let tint = if selected { accent() } else { muted() };
                            self.assets
                                .server
                                .draw_tinted(ui, rect.min + vec2(8.0, 9.0), tint);
                            let key = (group == ProfileGroup::Vless).then(|| {
                                (
                                    crate::vless::probe_id(profile),
                                    profile.subscription.as_ref().map_or(0, |s| s.selected),
                                )
                            });
                            let delay = key.and_then(|k| self.latency.values.get(&k));
                            let testing = key.is_some_and(|k| self.latency.active.contains(&k));
                            if testing {
                                egui::Spinner::new().color(accent()).paint_at(
                                    ui,
                                    Rect::from_center_size(
                                        rect.right_center() - vec2(28., 0.),
                                        vec2(15., 15.),
                                    ),
                                );
                            } else if let Some(value) = delay {
                                ui.painter().text(
                                    rect.right_center() - vec2(19., 0.),
                                    Align2::RIGHT_CENTER,
                                    latency_label(*value),
                                    FontId::proportional(11.),
                                    if matches!(value, Some(crate::vless::Measurement::Https(_))) {
                                        mint()
                                    } else {
                                        muted()
                                    },
                                );
                            }
                            let connected = active.and_then(|p| p.index) == Some(index);
                            let trailing = if admin || testing {
                                44.
                            } else if delay.is_some() {
                                104.
                            } else if connected {
                                20.
                            } else {
                                10.
                            };
                            let clip = Rect::from_min_max(
                                rect.min + vec2(33.0, 0.0),
                                rect.max - vec2(trailing, 0.0),
                            );
                            let title = short_name(ui.painter(), &profile.name, clip.width());
                            name_text(
                                &ui.painter().with_clip_rect(clip),
                                clip.left_center(),
                                &title,
                                14.,
                                if selected { text_color() } else { muted() },
                            );
                            if connected {
                                ui.painter().circle_filled(
                                    rect.right_center() - vec2(11.0, 0.0),
                                    3.5,
                                    dot,
                                );
                            }
                            let response = if admin {
                                draw_crown(ui, rect.right_center() - vec2(30., 0.));
                                response.on_hover_text(format!(
                                    "{} · {}",
                                    profile.name,
                                    tr("Управление сервером")
                                ))
                            } else {
                                response.on_hover_ui(|ui| name_tip(ui, &profile.name))
                            };
                            if response.clicked() && !selected {
                                select = Some(index);
                            }
                        });
                    }
                }
                divider(ui);
                ui.add_space(5.0);
                self.tools.sidebar(ui, self.animate_connection);
            });
        if self.tools.page != 0 && self.routing.is_some() {
            self.discard_routing();
        }
        if let Some(index) = select {
            let result = self.client.select(Some(index));
            if result.is_ok() {
                self.tools.page = 0;
                if selection != Some(index) {
                    self.discard_routing();
                }
            }
            self.client.report(result, None);
        }
        if add {
            self.new_profile();
        }
    }

    pub(super) fn dashboard(&mut self, ui: &mut Ui, viewport_bottom: f32) {
        use crate::invite_ui::Operation;
        let active = self.client.tunnel.is_some();
        let stopping = self.client.disconnecting.is_some();
        let can_change_mode = !active && !stopping;
        let selected = self.client.profiles.selected;
        let selected_on = self.profile_switch_on(selected);
        let can_edit_selected = selected.is_some_and(|index| self.client.can_edit_profile(index));
        let invited = selected
            .is_some_and(|index| self.client.profiles.entries[index].connection.is_invited());
        let vless = self.client.draft.mode == Mode::Vless;
        let standalone = self.client.draft.mode == Mode::Awg || vless;
        let awg_owner = self.client.draft.awg_peer.as_ref().and_then(|peer| {
            self.client.profiles.entries.iter().rposition(|p| {
                manages_server(p) && p.connection.server.eq_ignore_ascii_case(&peer.host)
            })
        });
        let can_manage = awg_owner.is_some()
            || selected.is_some_and(|i| manages_server(&self.client.profiles.entries[i]));
        if !can_manage && self.profile_tab == ProfileTab::Users {
            self.profile_tab = ProfileTab::Connection;
        }
        let owner = selected.and_then(|index| {
            let profile = &self.client.profiles.entries[index];
            manages_server(profile).then(|| profile.connection.server.trim().to_ascii_lowercase())
        });
        if self.access_owner != owner {
            self.access_owner = owner;
            self.access = self.access_owner.as_deref().map_or_else(
                crate::invite_ui::InviteUi::default,
                |server| {
                    crate::invite_ui::InviteUi::manage(
                        self.client.directory.as_deref().ok(),
                        server,
                    )
                },
            );
            self.access.refresh();
        }
        ui.allocate_ui_with_layout(
            vec2(ui.available_width(), 46.0),
            Layout::left_to_right(Align::Min).with_main_wrap(true),
            |ui| {
                let mut mode = self.client.draft.mode;
                let width = ui.available_width();
                let narrow = width < 600.0;
                let title_width = if narrow {
                    width
                } else {
                    (width - 428.0).clamp(160.0, 310.0)
                };
                let (rect, response) =
                    ui.allocate_exact_size(vec2(title_width, 46.0), Sense::hover());
                let mark = Rect::from_min_size(rect.min + vec2(0.0, 6.0), vec2(34.0, 34.0));
                ui.painter().rect_filled(mark, 9, accent_fill());
                self.assets.server.draw_tinted(
                    ui,
                    mark.min + vec2(7.0, 7.0),
                    palette(0x1e320b, 0x243609),
                );
                let title = selected.map_or(tr("Профили"), |i| {
                    self.client.profiles.entries[i].name.as_str()
                });
                let painter = ui.painter().with_clip_rect(rect);
                name_text(
                    &painter,
                    rect.min + vec2(43., 14.),
                    &compact_name(&painter, title, rect.width() - 48., 17.),
                    17.,
                    text_color(),
                );
                painter.text(
                    rect.min + vec2(43.0, 32.0),
                    Align2::LEFT_CENTER,
                    if vless {
                        "VLESS"
                    } else if standalone {
                        "AmneziaWG"
                    } else {
                        "SSH"
                    },
                    FontId::proportional(11.0),
                    muted(),
                );
                response.on_hover_ui(|ui| name_tip(ui, title));
                if narrow {
                    ui.end_row();
                }
                if !standalone && selected.is_some() {
                    segments(ui, &mut mode, can_change_mode);
                }
                if can_change_mode && selected.is_some() && mode != self.client.draft.mode {
                    let result = self.client.set_mode(mode);
                    if result.is_ok() {
                        self.discard_routing();
                    }
                    self.client.report(result, None);
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let target_language = if self.appearance.english {
                        "Переключить на русский"
                    } else {
                        "Switch to English"
                    };
                    let (rect, response) = toolbar_button(ui, target_language);
                    ui.painter().text(
                        rect.center(),
                        Align2::CENTER_CENTER,
                        if self.appearance.english { "EN" } else { "RU" },
                        FontId::monospace(12.0),
                        text_color(),
                    );
                    if response.clicked() {
                        self.appearance.english = !self.appearance.english;
                        self.save_appearance();
                        Self::apply_appearance(ui.ctx(), &self.appearance);
                    }
                    let theme_label = if self.appearance.light {
                        "Тёмная тема"
                    } else {
                        "Светлая тема"
                    };
                    let (rect, response) = toolbar_button(ui, theme_label);
                    paint_action_icon(ui, rect.center(), theme_label, text_color());
                    if response.clicked() {
                        self.appearance.light = !self.appearance.light;
                        self.save_appearance();
                        Self::apply_appearance(ui.ctx(), &self.appearance);
                    }
                    if self.access_owner.is_some()
                        && ui.add_enabled_ui(!stopping, share_icon).inner.clicked()
                    {
                        self.invitations.open(Operation::Share);
                    }
                    if ui
                        .add_enabled_ui(!stopping, |ui| tunnel_switch(ui, selected_on))
                        .inner
                        .clicked()
                    {
                        self.toggle_selected(selected);
                    }
                });
            },
        );
        if self.pending_switch.is_some() {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label(tr("Переключение профиля…"));
            });
        } else if active && !selected_on {
            if let Some(current) = &self.client.active_profile {
                let ready = self
                    .client
                    .tunnel
                    .as_ref()
                    .is_some_and(Connection::is_ready);
                let label = if ready {
                    "Активный профиль"
                } else {
                    "Подключается профиль"
                };
                ui.horizontal(|ui| {
                    let tint = if ready {
                        mint()
                    } else {
                        Color32::from_rgb(92, 170, 255)
                    };
                    ui.label(
                        RichText::new(format!("●  {}  ·  {}", tr(label), current.mode.label()))
                            .color(tint)
                            .size(12.),
                    );
                    let (rect, response) =
                        ui.allocate_exact_size(vec2(ui.available_width(), 22.), Sense::hover());
                    name_text(
                        &ui.painter().with_clip_rect(rect),
                        rect.left_center(),
                        &compact_name(ui.painter(), &current.name, rect.width(), 13.),
                        13.,
                        text_color(),
                    );
                    response.on_hover_ui(|ui| name_tip(ui, &current.name));
                });
            }
        }
        ui.add_space(8.0);
        let panel_height = (viewport_bottom - ui.cursor().top() - 52.0).max(0.0);
        surface(card(), 16, 15).show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            if self.profile_tab != ProfileTab::Connection {
                ui.set_min_height(panel_height);
            }
            let mut tabs = vec![(ProfileTab::Connection, "Подключение", 126.0)];
            if can_manage {
                tabs.push((ProfileTab::Users, "Пользователи", 132.0));
            }
            tabs.push((ProfileTab::Routing, "Маршрутизация", 143.0));
            if let Some(tab) = selection_group(ui, "profile-tabs", self.profile_tab, &tabs) {
                if self.profile_tab == ProfileTab::Routing {
                    self.discard_routing();
                }
                self.profile_tab = tab;
                if tab == ProfileTab::Users {
                    self.access.refresh_if_stale();
                }
            }
            ui.add_space(4.0);
            divider(ui);
            ui.add_space(8.0);
            match self.profile_tab {
                ProfileTab::Connection if selected.is_some() => {
                    action_row(ui, |ui| {
                        ui.label(RichText::new(tr("Параметры профиля")).size(16.).strong());
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            let action = if invited {
                                "Переименовать"
                            } else {
                                "Редактировать"
                            };
                            if ui
                                .add_enabled_ui(can_edit_selected, |ui| {
                                    compact_pill(ui, action, 150.0, false)
                                })
                                .inner
                                .clicked()
                            {
                                self.client.editing = true;
                            }
                        });
                    });
                    ui.add_space(4.0);
                    if vless {
                        self.vless_panel(ui, can_edit_selected);
                    } else if standalone {
                        detail_row(ui, "Сервер AWG", &self.client.draft.connection.server);
                        ui.add_space(4.);
                        self.awg_server.share_profile(ui, &self.client.draft);
                    } else {
                        if !invited {
                            detail_row(
                                ui,
                                "Сервер SSH",
                                &format!("{}:22", self.client.draft.connection.server),
                            );
                        }
                        if !invited {
                            detail_row(ui, "Имя пользователя", &self.client.draft.connection.user);
                        }
                        detail_row(
                            ui,
                            "Способ входа",
                            if invited {
                                tr("По приглашению")
                            } else {
                                tr(if self.client.draft.authentication == Authentication::Key {
                                    "SSH-ключ"
                                } else {
                                    "Пароль SSH"
                                })
                            },
                        );
                        if manages_server(&self.client.draft) {
                            ui.add_space(8.);
                            divider(ui);
                            ui.add_space(4.);
                            self.awg_server
                                .show(ui, &self.client, &self.client.draft, false);
                        }
                    }
                    if self.client.draft.mode == Mode::Socks5 {
                        detail_row(
                            ui,
                            "Адрес прокси",
                            &format!("127.0.0.1:{}", self.client.draft.connection.socks_port),
                        );
                    } else if route_summary(ui, &self.client.draft) {
                        self.profile_tab = ProfileTab::Routing;
                    }
                }
                ProfileTab::Users if awg_owner.is_some() => {
                    let owner = &self.client.profiles.entries[awg_owner.unwrap()];
                    self.awg_server.show(ui, &self.client, owner, true);
                }
                ProfileTab::Users if self.access_owner.is_some() => {
                    let ctx = ui.ctx().clone();
                    ui.add_enabled_ui(!stopping, |ui| {
                        self.access.show(&ctx, &mut self.client, Some(ui), None)
                    });
                    if self.access.take_share_request() {
                        self.invitations.open(Operation::Share);
                    }
                }
                ProfileTab::Routing
                    if selected.is_some() && self.client.draft.mode != Mode::Socks5 =>
                {
                    ui.add_enabled_ui(can_edit_selected, |ui| self.routing_panel(ui));
                }
                ProfileTab::Connection => {
                    ui.label(tr("Выберите профиль или создайте новый."));
                }
                ProfileTab::Users => {
                    ui.label(tr(
                        "Управление приглашениями доступно в профиле владельца сервера.",
                    ));
                }
                ProfileTab::Routing => {
                    ui.label(tr("Маршрутизация доступна в режиме SSH (VPN)."));
                }
            }
        });
    }
}

fn route_summary(ui: &mut Ui, profile: &crate::SavedProfile) -> bool {
    let routing = &profile.ipv4_routing;
    let mode = if routing.by_application {
        "По приложениям"
    } else if routing.empty_split() {
        "Маршруты не выбраны"
    } else if routing.split {
        "Список CIDR"
    } else if profile.mode == Mode::Awg {
        "AllowedIPs"
    } else {
        "Весь IPv4-трафик"
    };
    let mut value = tr(mode).to_owned();
    if routing.exclude_ru && !routing.by_application && !routing.empty_split() {
        value.push_str(" · ");
        value.push_str(tr("IP из РФ напрямую"));
    }
    let small = ui.ctx().screen_rect().height() < 570.;
    if !small {
        ui.add_space(4.);
    }
    let (rect, response, hover) = control(
        ui,
        vec2(ui.available_width(), if small { 50. } else { 58. }),
        tr("Маршрутизация"),
    );
    let p = ui.painter();
    p.rect(
        rect,
        10,
        mix(rail(), hover_color(), hover),
        Stroke::new(1_f32, mix(border(), muted(), hover * 0.6)),
        StrokeKind::Inside,
    );
    paint_action_icon(
        ui,
        rect.left_center() + vec2(22., 0.),
        "Маршрутизация",
        accent(),
    );
    let origin = rect.left_center() + vec2(43., 0.);
    p.text(
        origin - vec2(0., 10.),
        Align2::LEFT_CENTER,
        tr("Маршрутизация"),
        FontId::proportional(14.),
        text_color(),
    );
    p.text(
        origin + vec2(0., 10.),
        Align2::LEFT_CENTER,
        compact_name(p, &value, rect.width() - 84., 13.),
        FontId::proportional(13.),
        muted(),
    );
    let tip = rect.right_center() - vec2(18., 0.);
    p.line_segment([tip - vec2(4., 4.), tip], Stroke::new(1.6_f32, muted()));
    p.line_segment([tip - vec2(4., -4.), tip], Stroke::new(1.6_f32, muted()));
    response.on_hover_text(value).clicked()
}
