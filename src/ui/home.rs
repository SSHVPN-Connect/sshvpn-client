use super::*;
use crate::profiles::PreferredMethod;
use dashboard::Technology;
mod artwork;
mod picker;
mod subscription;
mod traffic;
pub(super) use artwork::scenery;
use artwork::{power, PowerState};
use picker::Picker;

#[derive(Clone, Copy)]
enum Switch {
    Node(usize, usize),
    Protocol(usize, Method),
    Profile(usize),
}

fn switch_dialog(ctx: &egui::Context, title: &str, from: &str, to: &str) -> Option<bool> {
    let mut decision = None;
    let dialog = animated_modal(ctx, egui::Id::new("home-switch"))
        .frame(dialog_frame())
        .show(ctx, |ui| {
            ui.set_width(398.);
            ui.spacing_mut().item_spacing.y = 0.;
            dialog_title(ui, title, "Подключение");
            ui.add_space(8.);
            ui.colored_label(
                muted(),
                local(
                    "Соединение прервётся на время переключения.",
                    "Your connection will briefly drop during the switch.",
                ),
            );
            ui.add_space(18.);
            surface(rail(), 11, 0).show(ui, |ui| {
                let (r, _) =
                    ui.allocate_exact_size(vec2(ui.available_width(), 70.), Sense::hover());
                let painter = ui.painter();
                let width = r.width() / 2. - 38.;
                for (x, label, value, color) in [
                    (
                        r.left() + 14.,
                        local("Сейчас", "Current"),
                        from,
                        text_color(),
                    ),
                    (
                        r.center().x + 24.,
                        local("После переключения", "New"),
                        to,
                        mint(),
                    ),
                ] {
                    painter.text(
                        pos2(x, r.center().y - 12.),
                        Align2::LEFT_CENTER,
                        label,
                        FontId::proportional(12.),
                        muted(),
                    );
                    let short = compact_name(painter, value, width, 15.);
                    if short != value {
                        ui.interact(
                            Rect::from_min_size(pos2(x, r.top()), vec2(width, r.height())),
                            ui.id().with(label),
                            Sense::hover(),
                        )
                        .on_hover_text(value);
                    }
                    painter.text(
                        pos2(x, r.center().y + 11.),
                        Align2::LEFT_CENTER,
                        short,
                        FontId::proportional(15.),
                        color,
                    );
                }
                let c = r.center();
                let stroke = Stroke::new(1.6_f32, muted());
                painter.line_segment([c - vec2(8., 0.), c + vec2(8., 0.)], stroke);
                for y in [-5., 5.] {
                    painter.line_segment([c + vec2(3., y), c + vec2(8., 0.)], stroke);
                }
            });
            ui.add_space(18.);
            right_actions(ui, |ui| {
                if pill(ui, local("Переключить", "Switch"), 140., true).clicked() {
                    decision = Some(true);
                }
                if pill(ui, "Отмена", 106., false).clicked() {
                    decision = Some(false);
                }
            });
        });
    decision.or_else(|| dialog.should_close().then_some(false))
}

#[derive(Default)]
pub(super) struct Home {
    ping_sort: i8,
    details_open: bool,
    traffic: traffic::Meter,
    pub(super) enabled: bool,
    pub(super) visible: bool,
    resume: bool,
    idle_since: Option<f64>,
    time: f32,
    demo: Option<Demo>,
    search: String,
    confirm: Option<Switch>,
    pub(super) pending_method: Option<Method>,
}

#[derive(Clone, Copy)]
enum Demo {
    Connecting(f64),
    Online,
    Disconnecting(f64),
    Offline,
}

impl Demo {
    fn advance(self, ctx: &egui::Context, now: f64) -> Self {
        let (until, next) = match self {
            Self::Connecting(start) => (start + 2., Self::Online),
            Self::Disconnecting(start) => (start + 1., Self::Offline),
            _ => return self,
        };
        if now >= until {
            return next;
        }
        ctx.request_repaint_after(Duration::from_secs_f64(until - now));
        self
    }
}

enum Route {
    Native(usize),
    Ssh(usize, usize, Mode),
    #[cfg(windows)]
    Flux(String, bool),
    Empty,
}

pub(super) use crate::profiles::ConnectionMethod as Method;

impl Method {
    fn label(self) -> &'static str {
        match self {
            Self::Profile(mode) => mode_name(mode),
            #[cfg(windows)]
            Self::Flux(socks) => {
                if socks {
                    "OpenFlux · SOCKS5"
                } else {
                    "OpenFlux · VPN"
                }
            }
        }
    }
}

fn mode_name(mode: Mode) -> &'static str {
    match mode {
        Mode::Awg => "AmneziaWG",
        Mode::Vless => "VLESS",
        Mode::SystemVpn => "SSH · VPN",
        Mode::Socks5 => "SSH · SOCKS5",
    }
}

pub(super) fn local(ru: &'static str, en: &'static str) -> &'static str {
    if ENGLISH.get() {
        en
    } else {
        ru
    }
}

impl Desktop {
    #[cfg(target_os = "macos")]
    pub(super) fn menu_rates(&mut self, ctx: &egui::Context) -> [String; 2] {
        self.home
            .traffic
            .sample(&self.client, self.connected_since, ctx)
            .map(|r| r.map(|speed| traffic::format_rate(speed, ENGLISH.get())))
            .unwrap_or_else(|| ["—".into(), "—".into()])
    }

    #[cfg(windows)]
    fn flux_available(&self, index: usize) -> bool {
        let profiles = &self.client.profiles;
        profiles.server_owner(index).is_some_and(|o| {
            self.openflux
                .target(&self.client, &profiles.at(o).connection.server)
                .is_some()
        })
    }

    #[cfg(not(windows))]
    fn flux_available(&self, _: usize) -> bool {
        false
    }

    fn available_methods(&self, index: usize) -> Vec<Method> {
        self.client
            .profiles
            .available_methods(index, self.flux_available(index))
    }

    pub(super) fn preferred_method(&self, index: usize) -> Method {
        let profiles = &self.client.profiles;
        let check_flux = matches!(
            profiles.entries[index].preferred,
            Some(PreferredMethod::OpenFlux { .. })
        );
        profiles.preferred_method(index, check_flux && self.flux_available(index))
    }

    pub(super) fn restore_method(&mut self, index: usize) {
        let profiles = &self.client.profiles;
        let method = self.preferred_method(index);
        self.server_ssh_socks = method == Method::Profile(Mode::Socks5);
        #[cfg(windows)]
        {
            self.openflux.socks = matches!(method, Method::Flux(true));
        }
        self.server_view = profiles.server_owner(index).and_then(|owner| {
            let technology = match method {
                #[cfg(windows)]
                Method::Flux(_) => Technology::OpenFlux,
                Method::Profile(mode) if mode != profiles.entries[index].mode => Technology::Ssh,
                _ => return None,
            };
            Some((
                index,
                profiles.at(owner).connection.server.clone(),
                technology,
            ))
        });
    }

    pub(super) fn remember_method(&mut self, index: usize, preferred: PreferredMethod) {
        if let Err(error) = self.client.remember_method(index, preferred) {
            self.restore_method(index);
            self.client.report(Err(error), None);
        }
    }

    fn apply_home_method(&mut self, index: usize, method: Method) -> Result<(), String> {
        let unavailable = local(
            "Протокол недоступен для этого профиля",
            "Protocol unavailable for this profile",
        );
        self.client
            .select_method(index, method, self.flux_available(index), unavailable)?;
        self.discard_routing();
        self.profile_tab = ProfileTab::Connection;
        self.restore_method(index);
        self.home.resume = false;
        Ok(())
    }

    pub(super) fn reconnect_home_method(&mut self, index: usize, method: Method) {
        match self.apply_home_method(index, method) {
            Ok(()) => self.home_action(self.home_route()),
            Err(error) => self.client.report(Err(error), None),
        }
    }

    pub fn start_home(&mut self) {
        let selected = self.client.profiles.selected;
        if let Some(index) = selected {
            self.restore_method(index);
        }
        self.home = Home {
            enabled: true,
            visible: true,
            resume: selected.is_none_or(|i| self.client.profiles.entries[i].preferred.is_none()),

            ..Default::default()
        };
    }

    pub(super) fn idle_home(&mut self, ctx: &egui::Context) {
        let idle = self.appearance.idle_return;
        if !idle.enabled
            || !self.home.enabled
            || self.home.visible
            || self.closing
            || self.new_profile_editor.is_some()
            || self.client.editing
            || self.client.confirming_delete
            || self.available_update.is_some()
            || self.routing_dirty()
            || self.client.dirty()
            || self.site_picker.is_open()
            || ctx.memory(|m| m.top_modal_layer().is_some() || m.any_popup_open())
        {
            self.home.idle_since = None;
            return;
        }

        // Raw mouse motion can originate outside the window. Only count local input.
        let (now, active) = ctx.input(|i| {
            use egui::Event::*;
            (
                i.time,
                i.pointer.any_down()
                    || !i.raw.dropped_files.is_empty()
                    || i.events.iter().any(|e| {
                        matches!(
                            e,
                            PointerMoved(_)
                                | PointerButton { .. }
                                | MouseWheel { .. }
                                | Touch { .. }
                                | Zoom(_)
                                | Key { .. }
                                | Text(_)
                                | Ime(_)
                                | Paste(_)
                                | Cut
                                | Copy
                        )
                    }),
            )
        });
        let since = self.home.idle_since.get_or_insert(now);
        if active {
            *since = now;
        }
        let remaining = idle.timeout().as_secs_f64() - (now - *since);
        if remaining > 0. {
            ctx.request_repaint_after(Duration::from_secs_f64(remaining));
        } else {
            self.show_home();
        }
    }

    fn show_home(&mut self) {
        self.home.idle_since = None;
        self.home.resume = false;
        self.home.visible = true;
    }

    pub(super) fn back_to_home(&mut self, ui: &mut Ui) {
        let (r, b) = toolbar_button(ui, "Назад");
        paint_action_icon(ui, r.center(), "Назад", text_color());
        if b.on_hover_text(local("На главный экран", "Home")).clicked() {
            self.discard_routing();
            self.show_home();
        }
    }

    fn home_route(&self) -> Route {
        let profiles = &self.client.profiles;
        #[cfg(windows)]
        if self.home.resume {
            if let Some((host, socks)) = &self.appearance.last_openflux {
                if profiles
                    .all()
                    .any(|p| p.openflux_host.as_ref() == Some(host) && p.openflux_secret.is_some())
                {
                    return Route::Flux(host.clone(), *socks);
                }
            }
        }
        let last = self.last_profile_index();
        let Some(i) = (if self.home.resume { last } else { None })
            .or(profiles.selected)
            .filter(|&i| i < profiles.entries.len())
            .or_else(|| (!profiles.entries.is_empty()).then_some(0))
        else {
            return Route::Empty;
        };
        let owner = profiles.server_owner(i);
        if !self.home.resume {
            if let (Some((index, host, method)), Some(o)) = (&self.server_view, owner) {
                if *index == i && &profiles.at(o).connection.server == host {
                    match method {
                        #[cfg(windows)]
                        Technology::OpenFlux => {
                            return Route::Flux(host.clone(), self.openflux.socks)
                        }
                        Technology::Ssh if o != i => {
                            return Route::Ssh(
                                i,
                                o,
                                if self.server_ssh_socks {
                                    Mode::Socks5
                                } else {
                                    Mode::SystemVpn
                                },
                            )
                        }
                        _ => {}
                    }
                }
            }
        } else if last == Some(i) {
            if let (Some(o), Some(mode @ (Mode::SystemVpn | Mode::Socks5))) =
                (owner, self.appearance.last_ssh_mode)
            {
                if o != i {
                    return Route::Ssh(i, o, mode);
                }
            }
        }
        Route::Native(i)
    }

    fn home_action(&mut self, route: Route) {
        if self.closing || self.client.disconnecting.is_some() {
            return;
        }
        if self.client.tunnel.is_some() {
            self.client.disconnect();
            return;
        }
        match route {
            Route::Empty => self.new_profile(),
            Route::Native(i) => self.change_connection(Some(i)),
            Route::Ssh(i, owner, mode) => {
                let result = self.client.connect_as_ssh(i, owner, mode);
                self.client.report(result, None);
            }
            #[cfg(windows)]
            Route::Flux(host, socks) => {
                let result = self
                    .openflux
                    .target(&self.client, &host)
                    .filter(|_| !self.openflux.busy() && !self.access_panel.services.changing())
                    .ok_or_else(|| {
                        local(
                            "Проверьте узел OpenFlux в настройках профиля",
                            "Check OpenFlux in profile settings",
                        )
                        .to_owned()
                    })
                    .and_then(|i| openflux::connect(&mut self.client, i, socks));
                self.client.report(result, None);
            }
        }
    }

    pub(super) fn paint_home(&mut self, ui: &mut Ui) -> Rect {
        let rect = ui.available_rect_before_wrap();
        let route = self.home_route();
        let displayed = match self.client.active_profile.as_ref() {
            Some(active) if active.mode == Mode::Vless => active.index,
            Some(_) => None,
            None => match &route {
                Route::Native(i) => Some(*i),
                _ => None,
            },
        };
        let has_nodes = displayed
            .and_then(|i| self.client.profiles.entries.get(i))
            .is_some_and(|p| p.mode == Mode::Vless && p.subscription.is_some());
        let p = ui.painter().clone();
        let moving = motion_enabled(ui.ctx());
        if moving && self.new_profile_editor.is_none() {
            self.home.time += ui.input(|i| i.stable_dt.min(0.08));
            ui.ctx().request_repaint_after(Duration::from_millis(33));
        }
        let time = self.home.time;
        let now = ui.input(|i| i.time);
        let can_demo = cfg!(debug_assertions)
            && self.client.tunnel.is_none()
            && self.client.disconnecting.is_none()
            && self.pending_switch.is_none()
            && !self.closing;
        self.home.demo = self
            .home
            .demo
            .filter(|_| can_demo)
            .map(|d| d.advance(ui.ctx(), now));
        let demo = self.home.demo;
        let ready = matches!(demo, Some(Demo::Online))
            || self
                .client
                .tunnel
                .as_ref()
                .is_some_and(Connection::is_ready);
        let busy =
            self.client.disconnecting.is_some() || matches!(demo, Some(Demo::Disconnecting(_)));
        let pending =
            (self.client.tunnel.is_some() && !ready) || matches!(demo, Some(Demo::Connecting(_)));
        let active = animated_flag(ui, ui.id().with("home-online"), ready, 0.28);
        let hue = mix(accent(), mint(), active);
        let progress = animated_flag(
            ui,
            ui.id().with("subscription-expansion"),
            has_nodes && self.home.details_open,
            0.36,
        );
        let details = progress * progress * (3. - 2. * progress);
        let small_radius = (rect.height() * 0.09).clamp(48., 66.);
        let radius = egui::lerp(
            (rect.height() * 0.13).clamp(73., 88.)..=small_radius,
            details,
        );
        let welcome =
            matches!(route, Route::Empty) && demo.is_none() && !busy && !ready && !pending;
        let mut center = rect.center();
        if welcome {
            center.y -= 48.;
            p.rect_filled(rect, 0, card());
        }
        if has_nodes {
            let expanded_y = rect.top() + (rect.height() * 0.26).clamp(small_radius + 104., 190.);
            center.y = egui::lerp((center.y - 24.)..=expanded_y, details);
        }
        let scene =
            Rect::from_center_size(center, vec2(rect.width(), 2. * (center.y - rect.top())));
        if welcome {
            scenery(&p, scene, 0, time, 55., hue, active);
        } else {
            // Landscape bounds belong to the window. Radial effects follow the power button.
            let bounds = if (6..=8).contains(&self.appearance.scene) {
                rect
            } else {
                scene
            };
            scenery(&p, bounds, self.appearance.scene, time, radius, hue, active);
        }
        let top = rect.left_top() + vec2(24., 31.);
        let logo = Rect::from_min_size(top - vec2(0., 18.), vec2(36., 36.));
        let mut brand = ui.new_child(egui::UiBuilder::new().id_salt("home-brand").max_rect(logo));
        self.home_button(&mut brand);
        if !self.home.visible {
            self.home.demo = None;
        }
        let gear = rect.right_top() + vec2(-42., 32.);
        let settings = hit(ui, gear, 40., "settings", local("Профили", "Profiles"));
        let hover = animated_flag(ui, settings.id.with("hover"), settings.hovered(), 0.18);
        p.rect(
            Rect::from_center_size(gear, vec2(40., 40.)),
            12,
            mix(rail(), hover_color(), hover),
            Stroke::new(1.0_f32, border()),
            StrokeKind::Inside,
        );
        icons::rotated(ui, gear, "Настройки", text_color(), 0., hover * 0.65);
        if settings
            .on_hover_text(local("Профили и настройки", "Profiles and settings"))
            .clicked()
        {
            self.home.demo = None;
            self.home.visible = false;
            self.tools.page = if welcome { settings::PAGE } else { 0 };
            self.profile_tab = ProfileTab::Connection;
            ui.ctx().request_repaint();
        }
        if welcome {
            self.welcome_screen(ui, center);
            return Rect::from_min_max(
                logo.right_center() + vec2(155., -27.),
                gear + vec2(-28., 27.),
            );
        }
        let profiles = &self.client.profiles;
        let (name, mode) = if let Some(a) = self.client.active_profile.as_ref() {
            (a.name.as_str(), a.mode)
        } else {
            match &route {
                Route::Native(i) => {
                    let item = &profiles.entries[*i];
                    (item.name.as_str(), item.mode)
                }
                Route::Ssh(i, _, m) => (profiles.entries[*i].name.as_str(), *m),
                #[cfg(windows)]
                Route::Flux(host, socks) => (
                    profiles
                        .entries
                        .iter()
                        .find(|p| p.matches_server(host))
                        .map_or(host.as_str(), |p| p.name.as_str()),
                    if *socks {
                        Mode::Socks5
                    } else {
                        Mode::SystemVpn
                    },
                ),
                Route::Empty => ("", Mode::SystemVpn),
            }
        };
        let mut method = mode_name(mode);
        #[cfg(windows)]
        if matches!(self.client.tunnel, Some(Connection::OpenFlux(_)))
            || (self.client.tunnel.is_none() && matches!(route, Route::Flux(..)))
        {
            method = if mode == Mode::Socks5 {
                "OpenFlux · SOCKS5"
            } else {
                "OpenFlux · VPN"
            };
        }
        let name = if demo.is_some() && name.is_empty() {
            local("Тестовый профиль", "Sample profile")
        } else {
            name
        };
        let empty = name.is_empty() && matches!(route, Route::Empty);
        let button = if busy {
            tr("Отключение…")
        } else if pending {
            local("Отменить", "Cancel")
        } else if ready {
            tr("Отключить")
        } else if empty {
            local("Создать профиль", "Create profile")
        } else {
            tr("Подключить")
        };

        let status = if busy {
            tr("Отключение…")
        } else if pending {
            tr("Подключение…")
        } else if ready {
            tr("Подключено")
        } else if empty {
            local("Нет профилей", "No profiles")
        } else {
            tr("Не подключено")
        };
        let status_pos = center - vec2(0., radius + if has_nodes { 30. } else { 50. });
        if ready && !busy {
            let rates = if demo.is_some() {
                Some([12_500_000., 320_000.])
            } else {
                self.home
                    .traffic
                    .sample(&self.client, self.connected_since, ui.ctx())
            };
            let meter = if has_nodes {
                pos2(rect.center().x, logo.center().y)
            } else {
                status_pos - vec2(0., 26.)
            };
            traffic::paint(ui, meter, rates);
        } else {
            self.home.traffic = Default::default();
        }
        let status = if demo.is_some() {
            format!("{} · {status}", local("Демо", "Demo"))
        } else {
            status.to_owned()
        };
        let label = p.layout_no_wrap(status, FontId::proportional(15.), text_color());
        p.circle_filled(
            status_pos - vec2(label.size().x / 2. + 7., 0.),
            4.,
            if busy || pending {
                hue
            } else if ready {
                accent()
            } else {
                muted()
            },
        );
        p.galley(
            status_pos + vec2(7., 0.) - label.size() / 2.,
            label,
            text_color(),
        );
        let r = hit(ui, center, 2. * radius, "power", button);
        let over = animated_flag(ui, r.id.with("hover"), r.hovered() && !busy, 0.16);
        power(
            &p,
            center,
            radius,
            hue,
            over,
            if pending || busy {
                PowerState::Busy(time)
            } else if empty {
                PowerState::Empty
            } else if ready {
                PowerState::Online
            } else {
                PowerState::Offline
            },
            button,
        );
        let picker = ui.id().with("quick-profiles");
        let protocols = ui.id().with("quick-methods");
        let nodes = ui.id().with("quick-nodes");
        let was_open = ui.memory(|m| {
            [picker, protocols, nodes]
                .iter()
                .any(|id| m.is_popup_open(*id))
        });
        if !empty {
            let current = self
                .client
                .active_profile
                .as_ref()
                .and_then(|a| a.index)
                .or_else(|| {
                    #[cfg(windows)]
                    if let Some(Connection::OpenFlux(t)) = &self.client.tunnel {
                        return profiles
                            .entries
                            .iter()
                            .position(|p| p.matches_server(&t.host));
                    }
                    None
                })
                .or_else(|| match &route {
                    Route::Native(i) | Route::Ssh(i, ..) => Some(*i),
                    #[cfg(windows)]
                    Route::Flux(host, _) => {
                        profiles.entries.iter().position(|p| p.matches_server(host))
                    }
                    Route::Empty => None,
                });
            let subscription = current.filter(|&i| {
                mode == Mode::Vless
                    && profiles
                        .entries
                        .get(i)
                        .is_some_and(|p| p.mode == Mode::Vless && p.subscription.is_some())
            });
            let point = center
                + vec2(
                    if subscription.is_some() { -128. } else { 0. },
                    radius + if subscription.is_some() { 47. } else { 59. },
                );
            let name = name.to_owned();
            let enabled = !pending
                && !busy
                && !self.closing
                && self.pending_switch.is_none()
                && !self.setup_pending()
                && !self.access_panel.services.changing()
                && !self.openflux.busy();
            let options = current
                .map(|i| self.available_methods(i))
                .unwrap_or_default();
            if let Some(i) = subscription {
                self.quick_nodes(
                    ui,
                    Picker {
                        id: nodes,
                        point: point + vec2(328., 0.),
                        enabled: enabled && demo.is_none(),
                    },
                    i,
                    details,
                );
            }
            self.quick_profiles(
                ui,
                Picker {
                    id: picker,
                    point: point - vec2(92., 0.),
                    enabled,
                },
                &name,
                method,
                current,
            );
            self.quick_methods(
                ui,
                Picker {
                    id: protocols,
                    point: point + vec2(108., 0.),
                    enabled,
                },
                method,
                current,
                &options,
            );
            if let Some(target) = self.home.confirm {
                let info = match target {
                    Switch::Node(i, n) if subscription == Some(i) => self.client.profiles.entries
                        [i]
                        .subscription
                        .as_ref()
                        .and_then(|sub| {
                            Some((
                                local("Сменить узел?", "Switch node?"),
                                sub.nodes.get(sub.selected)?.name.as_str(),
                                sub.nodes.get(n)?.name.as_str(),
                            ))
                        }),
                    Switch::Protocol(i, next) if current == Some(i) && options.contains(&next) => {
                        Some((
                            local("Сменить протокол?", "Switch protocol?"),
                            method,
                            next.label(),
                        ))
                    }
                    Switch::Profile(i) => self.client.profiles.entries.get(i).map(|p| {
                        (
                            local("Сменить профиль?", "Switch profile?"),
                            name.as_str(),
                            p.name.as_str(),
                        )
                    }),
                    _ => None,
                };
                if let Some((title, from, to)) =
                    info.filter(|_| enabled && self.client.tunnel.is_some())
                {
                    if let Some(accept) = switch_dialog(ui.ctx(), title, from, to) {
                        self.home.confirm = None;
                        self.home.search.clear();
                        if accept {
                            match target {
                                Switch::Node(i, n) => self.pick_home_node(i, n),
                                Switch::Protocol(i, next) => self.switch_home_connection(i, next),
                                Switch::Profile(i) => self.choose_home_profile(i),
                            }
                        }
                    }
                } else {
                    self.home.confirm = None;
                }
            }
        }
        if !was_open
            && r.clicked()
            && r.interact_pointer_pos()
                .is_none_or(|pos| pos.distance(center) <= radius)
        {
            if let Some(state) = demo {
                self.home.demo = Some(match state {
                    Demo::Offline => Demo::Connecting(now),
                    Demo::Online => Demo::Disconnecting(now),
                    Demo::Connecting(_) => Demo::Offline,
                    Demo::Disconnecting(_) => state,
                });
                ui.ctx().request_repaint();
            } else {
                self.home_action(route);
            }
        }
        if can_demo && !has_nodes {
            let demo_pos = rect.center_bottom() - vec2(0., 36.);
            let area = Rect::from_center_size(demo_pos, vec2(136., 40.));
            let caption = if demo.is_some() {
                local("Выйти из демо", "Exit demo")
            } else {
                local("Демо", "Demo")
            };
            let preview = ui
                .interact(area, ui.id().with("preview"), Sense::click())
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .on_hover_text(local(
                    "Предпросмотр без подключения к серверу",
                    "Preview without connecting to a server",
                ));
            preview
                .widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, caption));
            let color = if demo.is_some() || preview.has_focus() {
                accent()
            } else {
                border()
            };
            p.rect(
                area,
                12,
                if preview.hovered() {
                    hover_color()
                } else {
                    rail()
                },
                Stroke::new(1.0_f32, color),
                StrokeKind::Inside,
            );
            p.text(
                area.center(),
                Align2::CENTER_CENTER,
                caption,
                FontId::proportional(13.),
                text_color(),
            );
            if !was_open && preview.clicked() {
                self.home.demo = if demo.is_some() {
                    None
                } else {
                    Some(Demo::Connecting(now))
                };
                ui.ctx().request_repaint();
            }
        }
        Rect::from_min_max(logo.right_center() + vec2(8., -27.), gear + vec2(-28., 27.))
    }

    fn welcome_screen(&mut self, ui: &mut Ui, center: egui::Pos2) {
        let p = ui.painter();
        p.text(
            ui.max_rect().left_top() + vec2(68., 31.),
            Align2::LEFT_CENTER,
            if cfg!(feature = "isolated-preview") {
                "SSH Tunnel · Preview"
            } else {
                "SSH Tunnel"
            },
            FontId::proportional(16.),
            text_color(),
        );
        // Decorative mark only. The two labelled actions below own the hit targets.
        p.circle_filled(center, 64., rail());
        p.circle_stroke(center, 64., Stroke::new(1_f32, border()));
        p.circle_filled(center, 55., mix(card(), accent(), 0.09));
        p.circle_stroke(center, 55., Stroke::new(1_f32, accent()));
        for axis in [vec2(17., 0.), vec2(0., 17.)] {
            p.line_segment([center - axis, center + axis], Stroke::new(3_f32, accent()));
        }
        p.text(
            center + vec2(0., 101.),
            Align2::CENTER_CENTER,
            local("Добавьте первый профиль", "Add your first profile"),
            FontId::proportional(28.),
            text_color(),
        );
        p.text(
            center + vec2(0., 136.),
            Align2::CENTER_CENTER,
            local(
                "Используйте код приглашения, ссылку или файл конфигурации.",
                "Use an invitation code, a link or a configuration file.",
            ),
            FontId::proportional(15.),
            muted(),
        );
        let area = Rect::from_center_size(center + vec2(0., 192.), vec2(400., 46.));
        let mut actions = ui.new_child(
            egui::UiBuilder::new()
                .id_salt("first-actions")
                .max_rect(area)
                .layout(Layout::left_to_right(Align::Center)),
        );
        actions.spacing_mut().item_spacing.x = 12.;
        for (page, label, width, primary) in [
            (
                editor::Welcome::Import,
                local("Импортировать профиль", "Import profile"),
                234.,
                true,
            ),
            (
                editor::Welcome::Server,
                local("Свой сервер", "My server"),
                154.,
                false,
            ),
        ] {
            if draw_pill(&mut actions, label, vec2(width, 44.), primary).clicked() {
                self.new_profile();
                if let Some(editor) = &mut self.new_profile_editor {
                    if page == editor::Welcome::Server {
                        editor.draft.connection.user = "root".into();
                    }
                    self.welcome = Some(page);
                }
            }
        }
    }
}

fn hit(ui: &Ui, c: egui::Pos2, size: f32, id: &str, label: &str) -> Response {
    let r = ui
        .interact(
            Rect::from_center_size(c, vec2(size, size)),
            ui.id().with(id),
            Sense::click(),
        )
        .on_hover_cursor(egui::CursorIcon::PointingHand);
    r.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, label));
    if r.has_focus() && ui.ctx().input(|i| i.pointer.hover_pos().is_none()) {
        ui.painter()
            .circle_stroke(c, size / 2. + 4., Stroke::new(1.0_f32, accent()));
    }
    r
}

#[cfg(test)]
mod tests;
