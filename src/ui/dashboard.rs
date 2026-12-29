use super::*;
use crate::profiles::PreferredMethod;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Technology {
    Ssh,
    Awg,
    Vless,
    OpenFlux,
}

#[derive(Clone)]
struct Subtitle {
    method: Technology,
    mode: Mode,
    text: String,
}

#[derive(Clone)]
struct SubtitleSlide {
    current: Subtitle,
    previous: Option<Subtitle>,
    started: f64,
    pass: u64,
}

fn profile_subtitle(
    ui: &Ui,
    id: egui::Id,
    clip: Rect,
    label: Subtitle,
    color: Color32,
    animate: bool,
) {
    let pass = ui.ctx().cumulative_pass_nr();
    let now = ui.input(|i| i.time);
    let mut state = ui
        .data(|d| d.get_temp::<SubtitleSlide>(id))
        .filter(|s| animate && s.pass + 1 == pass)
        .unwrap_or_else(|| SubtitleSlide {
            current: label.clone(),
            previous: None,
            started: now,
            pass,
        });
    if state.current.method != label.method
        || (label.method == Technology::Ssh && state.current.mode != label.mode)
    {
        let start = if state.current.method != label.method {
            slide_start(
                ui.ctx(),
                "technology",
                state.current.method as usize,
                label.method as usize,
            )
        } else {
            slide_start(
                ui.ctx(),
                "connection-mode",
                state.current.mode as usize,
                label.mode as usize,
            )
        };
        state.started = start.unwrap_or(now);
        state.previous = Some(state.current);
    }
    state.current = label;
    state.pass = pass;
    let painter = ui.painter().with_clip_rect(clip);
    let paint = |text: &str, shift: f32| {
        let stride = clip.width() + 4.;
        if shift.abs() < 1. {
            painter.text(
                clip.left_center() + vec2(shift * stride, 0.),
                Align2::LEFT_CENTER,
                text,
                FontId::proportional(12.),
                color,
            );
        }
    };
    let mut offset = 0.;
    if let Some(old) = &state.previous {
        let (from, to) = if old.method == state.current.method {
            (old.mode as usize, state.current.mode as usize)
        } else {
            (old.method as usize, state.current.method as usize)
        };
        let steps = from.abs_diff(to);
        let progress = selection_progress(now - state.started, steps);
        if progress < 1. {
            let sign = if to > from { 1. } else { -1. };
            let position = progress * steps as f32;
            paint(&old.text, -position * sign);
            for step in 1..steps {
                let slot = if to > from { from + step } else { from - step };
                paint(
                    if slot == Technology::Awg as usize {
                        "AWG"
                    } else {
                        "VLESS"
                    },
                    (step as f32 - position) * sign,
                );
            }
            offset = (steps as f32 - position) * sign;
            ui.ctx().request_repaint_after(Duration::from_millis(16));
        } else {
            state.previous = None;
        }
    }
    paint(&state.current.text, offset);
    ui.data_mut(|d| d.insert_temp(id, state));
}

impl Desktop {
    pub(super) fn return_to_profile(&mut self) {
        let profiles = &self.client.profiles;
        let active = self.client.active_profile.as_ref().and_then(|p| p.index);
        #[cfg(windows)]
        let flux = match &self.client.tunnel {
            Some(Connection::OpenFlux(t)) => profiles
                .entries
                .iter()
                .position(|p| p.matches_server(&t.host))
                .map(|i| (i, t.host.clone(), Technology::OpenFlux)),
            _ => None,
        };
        #[cfg(not(windows))]
        let flux: Option<(usize, String, Technology)> = None;
        let active = flux.as_ref().map(|f| f.0).or(active);
        let target = active
            .filter(|&i| i < profiles.entries.len())
            .or_else(|| self.last_profile_index())
            .or(profiles.selected)
            .or_else(|| (!profiles.entries.is_empty()).then_some(0));
        if let Err(error) = self.client.select(target) {
            self.client.report(Err(error), None);
            return;
        }
        self.tools.page = 0;
        self.profile_search.clear();
        self.discard_routing();
        self.profile_tab = ProfileTab::Connection;
        if let Some(index) = target {
            self.restore_method(index);
        }
        if flux.is_some() {
            self.server_view = flux;
        }
    }

    pub(super) fn home_button(&mut self, ui: &mut Ui) {
        let hint = if ENGLISH.get() {
            "Back to profile"
        } else {
            "Вернуться к профилю"
        };
        let (rect, response, hover) = control(ui, vec2(36., 36.), hint);
        ui.painter()
            .rect_filled(rect, 10, hover_color().gamma_multiply(hover));
        self.assets.mark.draw(ui, rect.center() - vec2(16., 16.));
        if response.on_hover_text(hint).clicked() {
            self.return_to_profile();
            self.home.visible = false;
            ui.ctx().request_repaint();
        }
    }

    pub(super) fn appbar(&mut self, ui: &mut Ui) -> Rect {
        let mut slot = ui.clip_rect();
        let notifying = !self.toasts.is_empty() || !self.client.notices.is_empty();
        rounded(rail(), 0, 12)
            .inner_margin(egui::Margin::symmetric(24, 13))
            .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.horizontal(|ui| {
                if self.home.enabled {
                    self.back_to_home(ui);
                }
                self.home_button(ui);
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

                    let last = self.last_profile_index();
                    let show = self.client.active_profile.as_ref().map(|profile| (
                        profile.name.clone(), profile.server.clone(), profile.mode, profile.socks_port, profile.ipv4_routing.clone(),
                    )).or_else(|| last.map(|index| {
                        let profile = &self.client.profiles.entries[index];
                        (profile.name.clone(), profile.connection.server.clone(), profile.mode, profile.connection.socks_port, profile.ipv4_routing.clone())
                    }));
                    let dot = ui.add_enabled_ui(!busy, |ui| {
                        let font=FontId::proportional(13.);
                        let label=if status=="Настройка адаптера" {
                            if ENGLISH.get() {"Setting up…"} else {"Настройка…"}
                        } else {tr(status)};
                        let width=if ui.available_width()<350. {42.}else{
                            29. + widest_label(ui, &font, &["Не подключено", "Подключение…", "Подключено", "Отключение…", label]) + 14.
                        };
                        let action=if ready {tr("Отключить")} else {tr("Подключить")};
                        let target=show.as_ref().map(|s|s.0.as_str()).unwrap_or_default();
                        let (rect, response, hover) = control(ui, vec2(width, 36.0), &format!("{}. {action} {target}",tr(status)));
                        let signal = if busy { Signal::Pending } else if ready {Signal::Online} else { Signal::Offline };
                        let tint = signal.color();
                        ui.painter().rect_filled(rect, 12, tint.gamma_multiply(0.10+0.08*hover));
                        if width>42. {ui.painter().text(rect.left_center()+vec2(29.,0.),Align2::LEFT_CENTER,label,font,tint);}
                        signal.lamp(ui,if width>42.{rect.left_center()+vec2(15.,0.)}else{rect.center()});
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
                                #[cfg(windows)]
                                if let Some(Connection::OpenFlux(t))=&self.client.tunnel{
                                    if let Some(port)=t.port{ui.ctx().copy_text(format!("127.0.0.1:{port}"));self.client.notices.push(("Адрес прокси скопирован.".into(),false));}
                                }
                                if let Some(Connection::Socks(tunnel)) = &self.client.tunnel {
                                    ui.ctx().copy_text(tunnel.endpoint().to_string());
                                    self.client.notices.push(("Адрес прокси скопирован.".into(),false));
                                }
                                ui.close_menu();
                            }
                        });
                    }
                    if dot.clicked() {
                        self.toggle_header(last);
                    }
                    let background=self.setup_minimized && self.setup_pending();
                    let reserve=if notifying {160.}else{0.}+if background{119.}else{0.};
                    if let Some((name,_,_,_,_))=show.as_ref().filter(|_|ui.available_width()>reserve+62.) {
                        let space=(ui.available_width()-reserve-12.).clamp(48.,214.);
                        let caption=if !ready && !busy && space>140. {
                            if ENGLISH.get(){format!("Last · {name}")}else{format!("Последнее · {name}")}
                        }else{name.clone()};
                        let label=compact_name(ui.painter(),&caption,space.max(20.),13.);
                        ui.label(RichText::new(label).size(13.).color(if ready {mint()} else {text_color()}))
                          .on_hover_text(if ready {name.clone()}else if ENGLISH.get(){format!("Last connection · {name}")}else{format!("Последнее подключение · {name}")});
                    }
                if self.setup_minimized && self.setup_pending() {
                    let step = self.setup_progress.stage();
                    let kind = if self.awg_setup.is_some() {
                        "AWG"
                    } else if self.vless_host.is_some() {
                        "VLESS"
                    } else {
                        "SSH"
                    };
                    let subscription = self
                        .new_profile_editor
                        .as_ref()
                        .is_some_and(|e| e.draft.mode == Mode::Vless)
                        && self.vless_host.is_none();
                    let label = if subscription {
                        tr("Загрузка подписки…").to_owned()
                    } else if ENGLISH.get() {
                        format!("Setup · {kind}  {step}/5")
                    } else {
                        format!("Установка · {kind}  {step}/5")
                    };

                    let width=if ui.available_width() < 370. {90.} else {190.};
                    if ui.available_width()>=width {
                        let compact=if width<170. {if subscription {"VLESS…".into()}else{format!("{kind} {step}/5")}}else{label.clone()};
                        if compact_pill(ui,&compact,width,false).on_hover_text(label).clicked(){self.setup_minimized=false;}
                    }
                }
                    slot = ui.available_rect_before_wrap();
                });
            });
        });
        slot
    }

    pub(super) fn profile_sidebar(&mut self, ui: &mut Ui) {
        ui.spacing_mut().item_spacing.y = 8.;
        let width = ui.available_width();
        ui.allocate_ui_with_layout(
            vec2(width, 40.),
            Layout::left_to_right(Align::Center),
            |ui| {
                let (rect, r, hover) = control(ui, vec2(width - 44., 40.), tr("Профили"));
                let color = if self.tools.page == 0 {
                    text_color()
                } else {
                    mix(muted(), text_color(), hover)
                };
                ui.painter().text(
                    rect.left_center() + vec2(8., 0.),
                    Align2::LEFT_CENTER,
                    tr("Профили"),
                    FontId::proportional(16.),
                    color,
                );
                let count = self.client.profiles.entries.len();
                if count > 1 {
                    let width = if count < 100 { 28. } else { 40. };
                    let center = rect.right_center() - vec2(width / 2., 0.);
                    let chip = Rect::from_center_size(center, vec2(width, 26.));
                    ui.painter().rect(
                        chip,
                        9,
                        row(),
                        Stroke::new(1_f32, border()),
                        egui::StrokeKind::Inside,
                    );
                    ui.painter().text(
                        center,
                        Align2::CENTER_CENTER,
                        count.to_string(),
                        FontId::proportional(13.),
                        text_color(),
                    );
                }
                if r.clicked() {
                    self.tools.page = 0;
                }
                ui.add_enabled_ui(
                    self.client.directory.is_ok() && self.client.disconnecting.is_none(),
                    |ui| {
                        let (rect, add) = toolbar_button(ui, "Новый профиль");
                        paint_action_icon(ui, rect.center(), "Новый профиль", accent());
                        if add.clicked() {
                            self.new_profile();
                        }
                    },
                );
            },
        );
        if self.client.profiles.entries.len() > 5 {
            let response = text_input(
                ui,
                egui::TextEdit::singleline(&mut self.profile_search)
                    .hint_text(tr("Поиск профилей"))
                    .font(FontId::proportional(13.)),
            );
            if response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                self.profile_search.clear();
            }
        } else {
            self.profile_search.clear();
        }
        self.sidebar_profiles(ui);
        divider(ui);
        let start = ui.cursor().top();
        self.tools.sidebar(ui, self.animate_connection);
        self.settings_entry(ui);
        let tools_height = ui.cursor().top() - start;
        let key = ui.id().with("tools-height");
        ui.data_mut(|d| d.insert_temp(key, tools_height));
        if self.tools.page != 0 && self.routing.is_some() {
            self.discard_routing();
        }
        ui.add_space((ui.available_height() - 54.).max(0.));
        divider(ui);
        action_row(ui, |ui| {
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
            let light = animated_flag(ui, response.id.with("theme"), self.appearance.light, 0.16);
            for (name, k) in [("Светлая тема", 1. - light), ("Тёмная тема", light)]
            {
                if k > 0. {
                    icons::rotated(
                        ui,
                        rect.center(),
                        name,
                        text_color().gamma_multiply(k),
                        0.,
                        (1. - k) * 1.57,
                    );
                }
            }
            if response.clicked() {
                self.appearance.light = !self.appearance.light;
                self.save_appearance();
                Self::apply_appearance(ui.ctx(), &self.appearance);
            }
        });
    }

    fn draw_profile_list(&self, ui: &mut Ui, width: f32, reveal: bool) -> Option<usize> {
        let entries = &self.client.profiles.entries;
        let selection = self.client.profiles.selected;
        let mut select = None;
        let query = self.profile_search.trim().to_lowercase();
        let mut found = false;
        let changes = RowChange::track(
            ui,
            ("profiles", &query),
            entries
                .iter()
                .map(|p| egui::Id::new((p.adapter_id, &p.name))),
        );
        for (index, profile) in entries.iter().enumerate() {
            if !query.is_empty()
                && !profile.name.to_lowercase().contains(&query)
                && !profile.connection.server.to_lowercase().contains(&query)
            {
                continue;
            }
            found = true;
            let selected = selection == Some(index);
            #[cfg(windows)]
            let flux_active = matches!(&self.client.tunnel,Some(Connection::OpenFlux(t)) if profile.matches_server(&t.host));
            #[cfg(not(windows))]
            let flux_active = false;
            let connected = flux_active
                || self.client.active_profile.as_ref().and_then(|a| a.index) == Some(index);
            let entering = if query.is_empty() {
                changes.gap(ui, index, 56.);
                changes.entering(index)
            } else {
                0.
            };
            let (rect, response, hover) = control(ui, vec2(width, 50.), &profile.name);
            if entering > 0. && selected && reveal {
                response.request_focus();
            }
            if selected && reveal {
                if ui
                    .data_mut(|d| d.remove_temp::<bool>(egui::Id::new("focus-next-profile")))
                    .unwrap_or_default()
                {
                    response.request_focus();
                }
                response.scroll_to_me(None);
            }
            if response.clicked() {
                select = Some(index);
            }
            let admin = self.client.profiles.server_owner(index).is_some();
            response.on_hover_ui(|ui| {
                ui.set_max_width(360.);
                ui.add(egui::Label::new(RichText::new(&profile.name).strong()).wrap());
                ui.add(egui::Label::new(&profile.connection.server).wrap());
                if admin {
                    ui.label(tr("Владелец сервера"));
                }
            });
            if !ui.is_rect_visible(rect) {
                continue;
            }
            let t = if self.animate_connection {
                ui.ctx().animate_bool_with_time(
                    ui.id().with(("profile", index)),
                    selected,
                    SELECTION_SECONDS as f32,
                )
            } else {
                u8::from(selected) as f32
            };
            let mut painter = ui.painter().with_clip_rect(rect);
            painter.multiply_opacity(1. - 0.65 * entering);
            painter.rect(
                rect,
                10,
                mix(
                    mix(mix(rail(), row(), hover), hover_color(), t),
                    accent(),
                    entering * 0.12,
                ),
                Stroke::new(1_f32, mix(border(), accent(), 0.65 * t)),
                StrokeKind::Inside,
            );
            let x = rect.left() + 12.;
            let end = rect.right() - if admin || connected { 32. } else { 10. };
            let name = compact_name(&painter, &profile.name, end - x, 14.);
            name_text(
                &painter,
                pos2(x + entering * 6., rect.top() + 16.),
                &name,
                14.,
                mix(muted(), text_color(), t),
            );
            if connected {
                let state = if self
                    .client
                    .tunnel
                    .as_ref()
                    .is_some_and(Connection::is_ready)
                {
                    Signal::Online
                } else {
                    Signal::Pending
                };
                state.lamp(ui, rect.right_top() + vec2(-16., 16.));
            }
            if admin {
                draw_crown(ui, rect.right_bottom() + vec2(-16., -15.));
            }
            let preferred = self.preferred_method(index);
            let flux_selected = flux_active
                || (!selected && !connected && !matches!(preferred, home::Method::Profile(_)))
                || (selected
                    && matches!(&self.server_view,Some((i,host,Technology::OpenFlux)) if *i==index && profile.matches_server(host)));
            let ssh_view =
                selected && matches!(&self.server_view,Some((i,_,Technology::Ssh)) if *i==index);
            let mode = if connected {
                self.client
                    .active_profile
                    .as_ref()
                    .map_or(profile.mode, |p| p.mode)
            } else if ssh_view && matches!(profile.mode, Mode::Awg | Mode::Vless) {
                if self.server_ssh_socks {
                    Mode::Socks5
                } else {
                    Mode::SystemVpn
                }
            } else {
                match preferred {
                    home::Method::Profile(mode) if !selected => mode,
                    _ => profile.mode,
                }
            };
            let method = if flux_selected {
                Technology::OpenFlux
            } else {
                match mode {
                    Mode::SystemVpn | Mode::Socks5 => Technology::Ssh,
                    Mode::Awg => Technology::Awg,
                    Mode::Vless => Technology::Vless,
                }
            };
            let mut protocol = match method {
                Technology::OpenFlux => "OpenFlux",
                Technology::Ssh if mode == Mode::Socks5 => "SSH · SOCKS5",
                Technology::Ssh => "SSH",
                Technology::Awg => "AWG",
                Technology::Vless => "VLESS",
            }
            .to_owned();
            if method == Technology::Vless {
                let key = (
                    crate::vless::probe_id(profile),
                    profile.subscription.as_ref().map_or(0, |s| s.selected),
                );
                if self.latency.active.contains(&key) {
                    protocol.push_str(" · …");
                } else if let Some(value) = self.latency.values.get(&key) {
                    protocol.push_str(" · ");
                    protocol.push_str(&latency_label(*value));
                }
            }
            let clip = Rect::from_min_max(pos2(x, rect.top() + 25.), pos2(end, rect.top() + 44.));
            let id = ui
                .id()
                .with(("profile-subtitle", index, profile.adapter_id, &profile.name));
            profile_subtitle(
                ui,
                id,
                clip,
                Subtitle {
                    method,
                    mode,
                    text: protocol,
                },
                mix(muted(), accent(), t),
                selected && self.animate_connection,
            );
        }

        if query.is_empty() {
            changes.gap(ui, entries.len(), 56.);
        }
        if !found {
            ui.colored_label(muted(), tr("Профили не найдены"));
        }
        select
    }

    fn sidebar_profiles(&mut self, ui: &mut Ui) {
        let selection = self.client.profiles.selected;
        let count = self.client.profiles.entries.len();
        if count == 0 {
            return;
        }
        // Fit whole cards, leaving space for the actual expanded tools and footer.
        let tools_height = ui.data(|d| {
            d.get_temp::<f32>(ui.id().with("tools-height"))
                .unwrap_or(48.)
        });
        let slots = ((ui.available_height() - tools_height - 78.) / 56.)
            .floor()
            .max(1.);
        let height = slots * 56. - 6.;
        let width = ui.available_width()
            - if count as f32 * 56. - 6. > height {
                10.
            } else {
                0.
            };
        let marker = ui.id().with("last-profile");
        let current = (
            selection,
            count,
            height.round() as i32,
            self.profile_search.clone(),
        );
        let reveal = ui.data_mut(|d| {
            let changed = d.get_temp(marker) != Some(current.clone());
            d.insert_temp(marker, current);
            changed
        });
        let select = egui::ScrollArea::vertical()
            .id_salt("sidebar-profiles")
            .max_height(height)
            .auto_shrink([false, true])
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 6.;
                self.draw_profile_list(ui, width, reveal)
            })
            .inner;
        if let Some(index) = select {
            self.tools.page = 0;
            if selection == Some(index) {
                return;
            }
            let result = self.client.select(Some(index));
            if result.is_ok() {
                self.discard_routing();
                self.profile_tab = ProfileTab::Connection;
                self.restore_method(index);
            }
            self.client.report(result, None);
        }
    }

    fn technology_panel(&mut self, ui: &mut Ui, index: usize, owner: usize) {
        use Technology::*;
        let host = self.client.profiles.at(owner).connection.server.clone();
        let native = match self.client.profiles.entries[index].mode {
            Mode::Awg => Awg,
            Mode::Vless => Vless,
            _ => Ssh,
        };
        let active = self.profile_switch_on(Some(index));
        let current = if active {
            match self.client.active_profile.as_ref().map(|p| p.mode) {
                Some(Mode::SystemVpn | Mode::Socks5) => Ssh,
                _ => native,
            }
        } else {
            self.server_view
                .as_ref()
                .filter(|(i, h, _)| *i == index && h == &host)
                .map_or(native, |(_, _, t)| *t)
        };
        let stopping = self.client.disconnecting.is_some() || self.access_panel.services.changing();
        let mut choice = None;
        ui.allocate_ui_with_layout(
            vec2(ui.available_width(), 40.),
            Layout::left_to_right(Align::Center),
            |ui| {
                let compact = ui.available_width() < 534.;
                let options = if compact {
                    [
                        (Ssh, "SSH", 54.),
                        (Awg, "AWG", 58.),
                        (Vless, "VLESS", 68.),
                        (OpenFlux, "OpenFlux", 88.),
                    ]
                } else {
                    [
                        (Ssh, "SSH", 72.),
                        (Awg, "AWG", 76.),
                        (Vless, "VLESS", 88.),
                        (OpenFlux, "OpenFlux", 110.),
                    ]
                };
                choice = ui
                    .allocate_ui_with_layout(
                        vec2(if compact { 292. } else { 370. }, 36.),
                        Layout::top_down(Align::Min),
                        |ui| {
                            ui.add_enabled_ui(!active && !stopping, |ui| {
                                selection_group(ui, "server-technology", current, &options)
                            })
                            .inner
                        },
                    )
                    .inner;
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if current == OpenFlux {
                        #[cfg(windows)]
                        ui.add_enabled_ui(!self.access_panel.services.changing(), |ui| {
                            self.openflux.profile_switch(ui, &mut self.client, &host);
                        });
                    } else if current == native {
                        if ui
                            .add_enabled_ui(!stopping, |ui| {
                                tunnel_switch(
                                    ui,
                                    active,
                                    active
                                        && !self
                                            .client
                                            .tunnel
                                            .as_ref()
                                            .is_some_and(Connection::is_ready),
                                )
                            })
                            .inner
                            .clicked()
                        {
                            self.toggle_selected(Some(index));
                        }
                    } else if current == Ssh
                        && ui
                            .add_enabled_ui(
                                !stopping && (active || self.client.tunnel.is_none()),
                                |ui| {
                                    tunnel_switch(
                                        ui,
                                        active,
                                        active
                                            && !self
                                                .client
                                                .tunnel
                                                .as_ref()
                                                .is_some_and(Connection::is_ready),
                                    )
                                },
                            )
                            .inner
                            .clicked()
                    {
                        if active {
                            self.client.disconnect();
                        } else if !self.closing && self.guard_routing() {
                            let mode = if self.server_ssh_socks {
                                Mode::Socks5
                            } else {
                                Mode::SystemVpn
                            };
                            let result = self.client.connect_as_ssh(index, owner, mode);
                            self.client.report(result, None);
                        }
                    }
                });
            },
        );
        // A missing method is only a setup request. Keep the current view until save.
        let requested = match choice {
            Some(Awg) if native != Awg => Some(Mode::Awg),
            Some(Vless) if native != Vless => Some(Mode::Vless),
            _ => None,
        };
        if let Some(mode) = requested.filter(|mode| {
            !self.client.profiles.entries[index]
                .methods
                .iter()
                .any(|method| method.mode == *mode)
        }) {
            self.setup_from_ssh(owner, mode);
            choice = None;
        }
        if let Some(next) = choice {
            self.discard_routing();
            self.profile_tab = ProfileTab::Connection;
            self.server_view = Some((index, host.clone(), next));
            self.server_ssh_socks = false;
        }
        let activate_login =
            choice == Some(Ssh) && native != Ssh && owner >= self.client.profiles.entries.len();
        if activate_login {
            let mut updated = self.client.profiles.clone();
            updated.activate_login(index, owner - updated.entries.len());
            let result = self.client.store_selection(updated);
            self.server_view = None;
            self.client.report(result, None);
        }
        if choice == Some(native) {
            self.remember_method(index, PreferredMethod::Native);
        }
        let technology = choice.unwrap_or(current);
        screen_strip(
            ui,
            "technology",
            technology as usize,
            true,
            |ui, preview| {
                if let Some(slot) = preview {
                    let mode = if slot == Awg as usize {
                        Mode::Awg
                    } else {
                        Mode::Vless
                    };
                    let profile = &self.client.profiles.entries[index];
                    let method = std::iter::once(profile)
                        .chain(&profile.methods)
                        .find(|p| p.mode == mode);
                    method_preview(ui, mode, method, &host);
                    return;
                }
                if technology == native || activate_login {
                    self.profile_body(ui, true);
                    return;
                }
                let mode = match technology {
                    Ssh => {
                        let mut mode = if self.server_ssh_socks {
                            Mode::Socks5
                        } else {
                            Mode::SystemVpn
                        };
                        if let Some(p) = self.client.active_profile.as_ref().filter(|_| active) {
                            mode = p.mode;
                        }
                        segments(ui, &mut mode, self.client.tunnel.is_none() && !stopping);
                        let socks = mode == Mode::Socks5;
                        if !active && (choice == Some(Ssh) || self.server_ssh_socks != socks) {
                            self.server_ssh_socks = socks;
                            self.remember_method(index, PreferredMethod::LinkedSsh { socks });
                        }
                        detail_row(ui, "Сервер SSH", &host);
                        detail_row(
                            ui,
                            "Имя пользователя",
                            &self.client.profiles.at(owner).connection.user,
                        );
                        if mode == Mode::Socks5 {
                            detail_row(
                                ui,
                                "SOCKS5",
                                &format!(
                                    "127.0.0.1:{}",
                                    self.client.profiles.at(owner).connection.socks_port
                                ),
                            );
                        } else if route_summary(
                            ui,
                            &self.client.draft.ipv4_routing,
                            Mode::SystemVpn,
                        ) {
                            self.server_view = None;
                            self.profile_tab = ProfileTab::Routing;
                        }
                        return;
                    }
                    OpenFlux => {
                        #[cfg(windows)]
                        let previous = self.openflux.socks;
                        ui.add_enabled_ui(!self.access_panel.services.changing(), |ui| {
                            self.openflux.for_profile(ui, &mut self.client, owner);
                        });
                        #[cfg(windows)]
                        if (choice == Some(OpenFlux) || self.openflux.socks != previous)
                            && self.client.tunnel.is_none()
                            && self.openflux.target(&self.client, &host).is_some()
                        {
                            self.remember_method(
                                index,
                                PreferredMethod::OpenFlux {
                                    socks: self.openflux.socks,
                                },
                            );
                        }
                        return;
                    }
                    Awg => Mode::Awg,
                    Vless => Mode::Vless,
                };
                let slot = self.client.profiles.entries[index]
                    .methods
                    .iter()
                    .position(|p| p.mode == mode);
                if let Some(slot) = slot {
                    self.select_method(index, slot);
                } else {
                    self.server_view = None;
                }
                self.profile_body(ui, true);
            },
        );
    }
    fn select_method(&mut self, index: usize, slot: usize) {
        if !self.client.can_edit_profile(index) {
            return;
        }
        let mut updated = self.client.profiles.clone();
        updated.activate_method(index, slot);
        let result = self.client.store_selection(updated);
        if result.is_ok() {
            self.discard_routing();
            self.profile_tab = ProfileTab::Connection;
        }
        self.server_view = None;
        self.client.report(result, None);
    }

    fn method_variants(&mut self, ui: &mut Ui, index: usize, managed: bool) {
        let profile = &self.client.profiles.entries[index];
        let mut items = vec![format!(
            "{} · {}",
            profile.mode.label(),
            profile.connection.server
        )];
        let mut slots = Vec::new();
        for (i, p) in profile.methods.iter().enumerate() {
            if !managed || p.mode == profile.mode {
                items.push(format!(
                    "{} · {} · {}",
                    p.mode.label(),
                    p.name,
                    p.connection.server
                ));
                slots.push(i);
            }
        }
        if !slots.is_empty() {
            let mut selected = 0;
            ui.add_enabled_ui(self.client.can_edit_profile(index), |ui| {
                dropdown::list_picker(ui, "saved-methods", &items, &mut selected)
            });
            if selected > 0 {
                self.select_method(index, slots[selected - 1]);
            }
        }
    }

    pub(super) fn dashboard(&mut self, ui: &mut Ui) {
        if self.client.profiles.entries.is_empty() {
            ui.heading(tr("Профили"));
            ui.colored_label(
                muted(),
                if ENGLISH.get() {
                    "Click + next to Profiles to add a server or accept an invitation."
                } else {
                    "Нажмите «+» слева, чтобы добавить сервер или принять приглашение."
                },
            );
            if !self.client.profiles.servers.is_empty() {
                self.access_panel.section(ui, &mut self.client);
            }
            return;
        }
        let managed = self
            .client
            .profiles
            .selected
            .and_then(|i| self.client.profiles.server_owner(i).map(|owner| (i, owner)));
        screen_body(
            ui,
            "profile",
            self.client.profiles.selected.unwrap_or_default(),
            |ui| {
                if let Some((i, owner)) = managed {
                    self.technology_panel(ui, i, owner);
                } else {
                    self.server_view = None;
                    self.profile_body(ui, false);
                }
                self.access_panel.section(ui, &mut self.client);
            },
        );
        if let (Some(since), Some(active)) = (self.connected_since, &self.client.active_profile) {
            let secs = since.elapsed().as_secs();
            let elapsed = format!("{:02}:{:02}:{:02}", secs / 3600, secs / 60 % 60, secs % 60);
            surface(rail(), 10, 12).show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                status_light(
                    ui,
                    Signal::Online,
                    &format!("{} · {elapsed}", tr("Подключено")),
                );
                detail_row(ui, "Профиль", &active.name);
                detail_row(ui, "Сервер", &active.server);
                if active.mode == Mode::Vless {
                    if let Some(profile) = active
                        .index
                        .and_then(|i| self.client.profiles.entries.get(i))
                    {
                        let key = (
                            crate::vless::probe_id(profile),
                            profile.subscription.as_ref().map_or(0, |s| s.selected),
                        );
                        if let Some(delay) = self.latency.values.get(&key) {
                            detail_row(
                                ui,
                                if ENGLISH.get() {
                                    "Last latency check"
                                } else {
                                    "Последний замер задержки"
                                },
                                &match delay {
                                    Some(crate::vless::Measurement::Tcp(_)) => latency_label(*delay),
                                    Some(crate::vless::Measurement::Https(ms)) => format!(
                                        "{} · HTTPS {} {}",
                                        latency_label(*delay),
                                        ms,
                                        tr("мс")
                                    ),
                                    None => latency_label(None),
                                },
                            );
                        }
                    }
                }
            });
        }
    }

    fn profile_body(&mut self, ui: &mut Ui, managed: bool) {
        use crate::invite_ui::Operation;
        if let Some(i) = self.client.profiles.selected {
            self.method_variants(ui, i, managed);
        }
        let active = self.client.tunnel.is_some();
        let stopping = self.client.disconnecting.is_some();
        let can_change_mode = !active && !stopping;
        let selected = self.client.profiles.selected;
        let selected_on = self.profile_switch_on(selected);
        let can_edit_selected = !self.setup_pending()
            && selected.is_some_and(|index| self.client.can_edit_profile(index));
        let invited = selected
            .is_some_and(|index| self.client.profiles.entries[index].connection.is_invited());
        let vless = self.client.draft.mode == Mode::Vless;
        let standalone = self.client.draft.mode == Mode::Awg || vless;
        let awg_owner = self.client.draft.awg_peer.as_ref().and_then(|peer| {
            self.client
                .profiles
                .all()
                .filter(|p| {
                    p.manages_server() && p.connection.server.eq_ignore_ascii_case(&peer.host)
                })
                .last()
                .cloned()
        });
        let can_manage = awg_owner.is_some()
            || selected.is_some_and(|i| self.client.profiles.entries[i].manages_server());
        let cascade = self.client.draft.mode == Mode::Awg
            && (awg_owner.is_some() || self.client.draft.connection.user == "AWG-Pool");
        if (!can_manage && self.profile_tab == ProfileTab::Users)
            || (!cascade && self.profile_tab == ProfileTab::Cascade)
        {
            self.profile_tab = ProfileTab::Connection;
        }
        let owner = selected.and_then(|index| {
            let profile = &self.client.profiles.entries[index];
            profile
                .manages_server()
                .then(|| profile.connection.server.trim().to_ascii_lowercase())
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
        if !managed || !standalone {
            ui.allocate_ui_with_layout(
                vec2(ui.available_width(), 46.0),
                Layout::left_to_right(Align::Center),
                |ui| {
                    let mut mode = self.client.draft.mode;
                    if standalone {
                        let controls = tunnel_switch_width(ui) + 60.;
                        let (rect, resp) = ui.allocate_exact_size(
                            vec2((ui.available_width() - controls).max(0.), 46.),
                            Sense::hover(),
                        );
                        let title = &self.client.draft.name;
                        self.assets.server.draw_tinted(
                            ui,
                            rect.left_center() + vec2(0., -10.),
                            muted(),
                        );
                        name_text(
                            ui.painter(),
                            rect.left_center() + vec2(28., 0.),
                            &compact_name(ui.painter(), title, rect.width() - 34., 16.),
                            16.,
                            text_color(),
                        );
                        resp.on_hover_text(&self.client.draft.connection.server);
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
                        if self.access_owner.is_some()
                            && ui.add_enabled_ui(!stopping, share_icon).inner.clicked()
                        {
                            self.invitations.open(Operation::Share);
                        }
                        if !managed
                            && ui
                                .add_enabled_ui(!stopping, |ui| {
                                    tunnel_switch(
                                        ui,
                                        selected_on,
                                        selected_on
                                            && !self
                                                .client
                                                .tunnel
                                                .as_ref()
                                                .is_some_and(Connection::is_ready),
                                    )
                                })
                                .inner
                                .clicked()
                        {
                            self.toggle_selected(selected);
                        }
                    });
                },
            );
        }
        screen_body(
            ui,
            "connection-mode",
            self.client.draft.mode as usize,
            |ui| {
                if self.pending_switch.is_some() {
                    ui.horizontal(|ui| {
                        status_light(ui, Signal::Pending, tr("Переключение профиля…"));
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
                                RichText::new(format!(
                                    "●  {}  ·  {}",
                                    tr(label),
                                    current.mode.label()
                                ))
                                .color(tint)
                                .size(12.),
                            );
                            let (rect, response) = ui.allocate_exact_size(
                                vec2(ui.available_width(), 22.),
                                Sense::hover(),
                            );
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
                surface(card(), 16, 15).show(ui, |ui| {
                    ui.set_min_width(ui.available_width());
                    let mut tabs = vec![(ProfileTab::Connection, "Подключение", 126.0)];
                    if can_manage {
                        tabs.push((ProfileTab::Users, "Пользователи", 132.0));
                    }
                    tabs.push((ProfileTab::Routing, "Маршрутизация", 143.0));
                    if cascade {
                        tabs.push((ProfileTab::Cascade, "Каскад", 102.));
                        if ui.available_width() < 528. {
                            for (tab, width) in tabs.iter_mut().zip([106., 110., 123., 86.]) {
                                tab.2 = width;
                            }
                        }
                    }
                    if let Some(tab) = selection_group(ui, "profile-tabs", self.profile_tab, &tabs)
                    {
                        if self.profile_tab == ProfileTab::Routing {
                            self.discard_routing();
                        }
                        self.profile_tab = tab;
                        self.cascade.check_on_open = tab == ProfileTab::Cascade;
                        if tab == ProfileTab::Users {
                            self.access.refresh_if_stale();
                        }
                    }
                    ui.add_space(4.0);
                    divider(ui);
                    ui.add_space(8.0);
                    let selected_tab = tabs
                        .iter()
                        .position(|(tab, _, _)| *tab == self.profile_tab)
                        .unwrap_or_default();
                    screen_strip(ui, "profile-tab", selected_tab, true, |ui, preview| {
                        if preview.is_some() {
                            if let Some(owner) = &awg_owner {
                                self.awg_server.preview_users(ui, &owner.connection.server);
                            } else {
                                self.access.preview_users(ui);
                            }
                            return;
                        }
                        match self.profile_tab {
                            ProfileTab::Connection if selected.is_some() => {
                                action_row(ui, |ui| {
                                    ui.label(
                                        RichText::new(tr("Параметры профиля")).size(16.).strong(),
                                    );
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
                                        if standalone && !vless {
                                            self.awg_server.share_profile(ui, &self.client.draft);
                                        }
                                    });
                                });
                                ui.add_space(4.0);
                                if vless {
                                    self.vless_panel(ui, can_edit_selected);
                                } else if standalone {
                                    detail_row(
                                        ui,
                                        "Сервер AWG",
                                        &self.client.draft.connection.server,
                                    );
                                } else {
                                    if !invited {
                                        detail_row(
                                            ui,
                                            "Сервер SSH",
                                            &format!("{}:22", self.client.draft.connection.server),
                                        );
                                    }
                                    if !invited {
                                        detail_row(
                                            ui,
                                            "Имя пользователя",
                                            &self.client.draft.connection.user,
                                        );
                                    }
                                    detail_row(
                                        ui,
                                        "Способ входа",
                                        if invited {
                                            tr("По приглашению")
                                        } else {
                                            tr(
                                                if self.client.draft.authentication
                                                    == Authentication::Key
                                                {
                                                    "SSH-ключ"
                                                } else {
                                                    "Пароль SSH"
                                                },
                                            )
                                        },
                                    );
                                    if self.client.draft.manages_server() {
                                        ui.add_space(8.);
                                        divider(ui);
                                        ui.add_space(4.);
                                        self.awg_server.show(
                                            ui,
                                            &self.client,
                                            &self.client.draft,
                                            false,
                                        );
                                    }
                                }
                                if self.client.draft.mode == Mode::Socks5 {
                                    detail_row(
                                        ui,
                                        "Адрес прокси",
                                        &format!(
                                            "127.0.0.1:{}",
                                            self.client.draft.connection.socks_port
                                        ),
                                    );
                                } else {
                                    detail_row(
                                        ui,
                                        "Маршрутизация",
                                        &route_description(
                                            &self.client.draft.ipv4_routing,
                                            self.client.draft.mode,
                                        ),
                                    );
                                }
                            }
                            ProfileTab::Cascade => {
                                if let Some(owner) = &awg_owner {
                                    self.cascade.show(ui, &self.client, owner);
                                } else {
                                    self.cascade.guest_view(ui, &self.client.draft);
                                }
                            }
                            ProfileTab::Users if awg_owner.is_some() => {
                                let owner = awg_owner.as_ref().unwrap();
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
                });
            },
        );
    }
}

fn method_preview(ui: &mut Ui, mode: Mode, profile: Option<&crate::SavedProfile>, host: &str) {
    let awg = mode == Mode::Awg;
    let Some(profile) = profile else {
        surface(card(), 16, 15).show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.label(
                RichText::new(if awg { "AmneziaWG" } else { "VLESS" })
                    .size(16.)
                    .strong(),
            );
            detail_row(ui, "Сервер SSH", host);
            right_actions(ui, |ui| {
                compact_pill(
                    ui,
                    server_access::lang("Проверить сервер", "Check server"),
                    176.,
                    true,
                );
            });
        });
        return;
    };
    ui.add_space(8.);
    surface(card(), 16, 15).show(ui, |ui| {
        ui.set_min_width(ui.available_width());
        let mut tabs = vec![(0, "Подключение", 126.)];
        if awg && profile.awg_peer.is_some() {
            tabs.push((1, "Пользователи", 132.));
        }
        tabs.push((2, "Маршрутизация", 143.));
        selection_group(ui, "profile-tabs", 0, &tabs);
        ui.add_space(4.);
        divider(ui);
        ui.add_space(8.);
        action_row(ui, |ui| {
            ui.label(RichText::new(tr("Параметры профиля")).size(16.).strong());
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                compact_pill(ui, "Редактировать", 150., false);
                if awg {
                    awg_server::profile_share_button(ui);
                }
            });
        });
        detail_row(
            ui,
            if awg {
                "Сервер AWG"
            } else {
                "Сервер VLESS"
            },
            &profile.connection.server,
        );
        if !awg {
            right_actions(ui, |ui| {
                compact_pill(ui, "Проверить VLESS", 172., false);
            });
        }
        detail_row(
            ui,
            "Маршрутизация",
            &route_description(&profile.ipv4_routing, mode),
        );
    });
}

fn route_description(routing: &crate::Ipv4Routing, method: Mode) -> String {
    let mode = if routing.by_application {
        "По приложениям"
    } else if routing.empty_split() {
        "Маршруты не выбраны"
    } else if routing.split {
        "Список CIDR"
    } else if method == Mode::Awg {
        "Из профиля"
    } else {
        "Весь IPv4-трафик"
    };
    let mut value = tr(mode).to_owned();
    if routing.exclude_ru && !routing.by_application && !routing.empty_split() {
        value.push_str(" · ");
        value.push_str(tr("IP из РФ напрямую"));
    }
    value
}

// The standalone SSH method has no tab bar, so retain its route shortcut.
fn route_summary(ui: &mut Ui, routing: &crate::Ipv4Routing, method: Mode) -> bool {
    let value = route_description(routing, method);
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

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn subtitle_follows_the_main_strip_with_a_one_pass_late_update() {
        let ctx = egui::Context::default();
        let clip = Rect::from_min_size(pos2(20., 40.), vec2(128., 19.));
        let render = |time, show_flux, target| {
            let out = ctx.run(
                egui::RawInput {
                    time: Some(time),
                    ..Default::default()
                },
                |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| {
                        let label = Subtitle {
                            method: if show_flux {
                                Technology::OpenFlux
                            } else {
                                Technology::Ssh
                            },
                            mode: Mode::Socks5,
                            text: if show_flux {
                                "OpenFlux"
                            } else {
                                "SSH · SOCKS5"
                            }
                            .into(),
                        };
                        profile_subtitle(
                            ui,
                            egui::Id::new("subtitle"),
                            clip,
                            label,
                            Color32::WHITE,
                            true,
                        );
                        screen_strip(ui, "technology", target, true, |ui, _| {
                            ui.allocate_space(vec2(300., 200.));
                        });
                    });
                },
            );
            out.shapes
                .into_iter()
                .filter_map(|s| match s.shape {
                    egui::Shape::Text(t)
                        if clip.contains_rect(s.clip_rect)
                            && (t.pos.x - clip.left()).abs() < 1. =>
                    {
                        Some(t.galley.job.text.clone())
                    }
                    _ => None,
                })
                .collect::<Vec<_>>()
        };
        assert_eq!(render(0., false, 0), ["SSH · SOCKS5"]);
        render(1., false, 3);
        for (t, label) in [
            (0.1 + 0.8 / 3., "AWG"),
            (0.1 + 1.6 / 3., "VLESS"),
            (1., "OpenFlux"),
        ] {
            assert_eq!(render(1. + SELECTION_SECONDS * t, true, 3), [label]);
        }
        render(3., true, 0);
        assert_eq!(
            render(3. + SELECTION_SECONDS * (0.1 + 0.8 / 3.), false, 0),
            ["VLESS"]
        );
        assert_eq!(
            render(3. + SELECTION_SECONDS + 0.01, false, 0),
            ["SSH · SOCKS5"]
        );
    }
}
