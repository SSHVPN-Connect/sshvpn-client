#[path = "awg_server.rs"]
mod awg_server;
mod cascade;
#[path = "icons.rs"]
mod icons;
#[cfg(target_os = "macos")]
#[path = "mac/menu.rs"]
mod quick_menu;
#[path = "route_sites.rs"]
mod route_sites;
#[path = "tools.rs"]
mod tools;
#[path = "vless_server.rs"]
mod vless_server;
use crate::{Authentication, Client, Connection, Mode};
use eframe::egui::{
    self, pos2, vec2, Align, Align2, Color32, FontId, Frame, Layout, Rect, Response, RichText,
    Sense, Stroke, StrokeKind, Ui,
};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

thread_local! {
    static LIGHT: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static ENGLISH: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

fn palette(dark: u32, light: u32) -> Color32 {
    let value = if LIGHT.get() { light } else { dark };
    Color32::from_rgb((value >> 16) as u8, (value >> 8) as u8, value as u8)
}

pub(crate) fn rail() -> Color32 {
    palette(0x101a23, 0xf8fafb)
}
fn card() -> Color32 {
    palette(0x131e29, 0xffffff)
}
fn row() -> Color32 {
    palette(0x192836, 0xedf3f7)
}
pub(crate) fn border() -> Color32 {
    palette(0x2b3b49, 0xd4dfe6)
}
fn text_color() -> Color32 {
    palette(0xecf4fa, 0x172a37)
}
pub(crate) fn muted() -> Color32 {
    palette(0xa2b4c3, 0x506678)
}
fn accent() -> Color32 {
    palette(0xc8f277, 0x426711)
}
fn accent_fill() -> Color32 {
    palette(0xc8f277, 0xc8ed82)
}
pub(crate) fn mint() -> Color32 {
    palette(0xa7e7bc, 0x22623e)
}
fn hover_color() -> Color32 {
    palette(0x223445, 0xe3edf4)
}
fn soft() -> Color32 {
    palette(0x192836, 0xedf3f7)
}
pub(crate) fn error_color() -> Color32 {
    palette(0xffadb3, 0xa83141)
}

mod dashboard;
mod dropdown;
mod editor;
mod files;
mod home;
mod i18n;
mod motion;
mod names;
pub(crate) use motion::*;
mod discovery;
mod openflux;
mod routing;
mod selection;
#[cfg(windows)]
mod protection;
mod server_access;
mod services;
mod settings;
mod updates;
mod vless_panel;
mod widgets;
use files::*;
use i18n::localized_notice;
pub(crate) use i18n::tr;
use names::*;
#[cfg(test)]
use routing::ru_exclusion_control;
use selection::*;
pub(crate) use widgets::*;
const HOVER_DURATION: f32 = 0.16;

struct Artwork {
    texture: egui::TextureHandle,
    size: egui::Vec2,
}

impl Artwork {
    fn load(ctx: &egui::Context, name: &str, source: &[u8]) -> std::io::Result<Self> {
        let tree = resvg::usvg::Tree::from_data(source, &resvg::usvg::Options::default())
            .map_err(std::io::Error::other)?;
        let size = tree.size();
        let width = (size.width() * 2.0).ceil() as u32;
        let height = (size.height() * 2.0).ceil() as u32;
        let mut pixmap = resvg::tiny_skia::Pixmap::new(width, height)
            .ok_or_else(|| std::io::Error::other("Invalid artwork dimensions"))?;
        resvg::render(
            &tree,
            resvg::tiny_skia::Transform::from_scale(2.0, 2.0),
            &mut pixmap.as_mut(),
        );
        let image = egui::ColorImage::from_rgba_premultiplied(
            [width as usize, height as usize],
            pixmap.data(),
        );
        Ok(Self {
            texture: ctx.load_texture(name, image, egui::TextureOptions::LINEAR),
            size: vec2(size.width(), size.height()),
        })
    }

    fn draw(&self, ui: &Ui, origin: egui::Pos2) {
        self.draw_tinted(ui, origin, Color32::WHITE);
    }

    fn draw_tinted(&self, ui: &Ui, origin: egui::Pos2, tint: Color32) {
        ui.painter().image(
            self.texture.id(),
            Rect::from_min_size(origin, self.size),
            Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
            tint,
        );
    }
}

struct Assets {
    mark: Artwork,
    server: Artwork,
    close: Artwork,
}

impl Assets {
    fn load(ctx: &egui::Context) -> std::io::Result<Self> {
        macro_rules! asset {
            ($name:literal) => {
                Artwork::load(
                    ctx,
                    $name,
                    include_bytes!(concat!("../assets/", $name, ".svg")),
                )?
            };
        }
        Ok(Self {
            mark: asset!("flow-22"),
            server: asset!("lucide/server"),
            close: asset!("lucide/x"),
        })
    }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum ProfileTab {
    #[default]
    Connection,
    Users,
    Routing,
    Cascade,
}

const TOAST_MOTION: Duration = Duration::from_millis(260);
const TOAST_LIFETIME: Duration = Duration::from_millis(1500);

struct Toast {
    id: u64,
    message: String,
    error: bool,
    entered: Instant,
    expires: Instant,
    exit_from: f32,
}

impl Toast {
    fn offset(&self, now: Instant, motion: Duration) -> f32 {
        if motion.is_zero() {
            return 0.0;
        }
        let ease = |elapsed: Duration| {
            let t = (elapsed.as_secs_f32() / motion.as_secs_f32()).clamp(0.0, 1.0);
            t * t * (3.0 - 2.0 * t)
        };
        if now >= self.expires {
            egui::lerp(self.exit_from..=1.0, ease(now - self.expires))
        } else {
            1.0 - ease(now.saturating_duration_since(self.entered))
        }
    }
}

// Notices occupy the free header slot. The whole surface captures pointer input.
fn paint_notice(ctx: &egui::Context, toast: &Toast, bounds: Rect, offset: f32) -> bool {
    let id = egui::Id::new(("action_notification", toast.id));
    let color = if toast.error { error_color() } else { mint() };
    let padding = if toast.error { 90. } else { 60. };
    let max_width = (bounds.width() - 8.).clamp(110., 340.);
    let mut job = egui::text::LayoutJob::simple(
        toast.message.clone(),
        FontId::proportional(13.),
        text_color(),
        max_width - padding,
    );
    job.wrap.max_rows = 2;
    let galley = ctx.fonts(|fonts| fonts.layout_job(job));
    let width = (galley.size().x + padding).min(max_width);
    let height = (galley.size().y + 16.).max(36.);
    let y = bounds.center().y;
    let rect = Rect::from_min_size(
        pos2(bounds.right() - width - 4. + offset * 36., y - height / 2.),
        vec2(width, height),
    );
    let close = Rect::from_center_size(rect.right_center() - vec2(15., 0.), vec2(24., 24.));
    let opacity = 1. - offset;
    let clicked = egui::Area::new(id.with("close"))
        .order(egui::Order::Foreground)
        .fixed_pos(rect.min)
        .constrain(false)
        .movable(false)
        .fade_in(false)
        .interactable(true)
        .show(ctx, |ui| {
            ui.set_clip_rect(bounds);
            ui.set_opacity(opacity);
            ui.set_min_size(rect.size());
            let body = Rect::from_min_max(rect.min, rect.right_bottom() - vec2(padding - 34., 0.));
            let hit = ui.interact(body, id.with("body"), Sense::click());
            if galley.elided {
                hit.on_hover_ui(|ui| {
                    ui.set_max_width(360.);
                    ui.add(egui::Label::new(&toast.message).wrap());
                });
            }
            let painter = ui.painter();
            painter.rect_filled(
                rect.translate(vec2(0., 2.)),
                11,
                Color32::from_black_alpha(20),
            );
            painter.rect(
                rect,
                11,
                mix(card(), color, 0.045),
                Stroke::new(1_f32, mix(border(), color, 0.22)),
                StrokeKind::Inside,
            );
            paint_action_icon(
                ui,
                rect.left_center() + vec2(16., 0.),
                if toast.error {
                    "Ошибка"
                } else {
                    "Готово"
                },
                color,
            );
            painter.galley(
                rect.left_center() + vec2(30., -galley.size().y / 2.),
                galley.clone(),
                text_color(),
            );
            if toast.error {
                let mut copy =
                    ui.new_child(egui::UiBuilder::new().max_rect(close.translate(vec2(-30., 0.))));
                let (r, response, hover) =
                    control(&mut copy, close.size(), tr("Скопировать ошибку"));
                paint_action_icon(
                    ui,
                    r.center(),
                    if showing_done(ui, id.with("copy")) {
                        "Готово"
                    } else {
                        "Копировать"
                    },
                    mix(muted(), text_color(), hover),
                );
                if response.on_hover_text(tr("Скопировать ошибку")).clicked() {
                    ctx.copy_text(toast.message.clone());
                    mark_done(ctx, id.with("copy"));
                }
            }
            let mut end = ui.new_child(egui::UiBuilder::new().max_rect(close));
            ui.expand_to_include_rect(close);
            let (r, response, hover) = control(&mut end, close.size(), tr("Закрыть уведомление"));
            ui.painter()
                .rect_filled(r, 7, hover_color().gamma_multiply(hover));
            paint_action_icon(ui, r.center(), "×", muted());
            response
                .on_hover_ui(|ui| {
                    ui.label(tr("Закрыть уведомление"));
                    if galley.elided {
                        ui.label(&toast.message);
                    }
                })
                .clicked()
        })
        .inner;
    clicked
}

enum UpdateJob {
    Check {
        automatic: bool,
        worker: JoinHandle<Result<Option<(String, String)>, String>>,
    },
    Download(
        JoinHandle<Result<std::path::PathBuf, String>>,
        crate::updater::Status,
    ),
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
struct Appearance {
    #[cfg(windows)]
    protection: protection::Settings,
    idle_return: settings::IdleReturn,
    scene: usize,
    light: bool,
    english: bool,
    last: Option<(String, String)>,
    last_id: Option<String>,
    last_ssh_mode: Option<Mode>,
    #[cfg(windows)]
    last_openflux: Option<(String, bool)>,
    #[cfg(target_os = "macos")]
    recent_nodes: Vec<u64>,
}

fn draw_crown(ui: &Ui, center: egui::Pos2) {
    paint_action_icon(ui, center, "Владелец", palette(0xffd77a, 0x905900));
}

pub struct Desktop {
    appearance: Appearance,
    client: Client,
    profile_search: String,
    setup_minimized: bool,
    new_profile_editor: Option<Client>,
    profile_setup: Option<JoinHandle<Result<crate::SavedProfile, String>>>,
    assets: Assets,
    #[cfg(windows)]
    running_apps: crate::running_apps::Picker,
    invitations: crate::invite_ui::InviteUi,
    access: crate::invite_ui::InviteUi,
    access_owner: Option<String>,
    profile_tab: ProfileTab,
    server_ssh_socks: bool,
    server_view: Option<(usize, String, dashboard::Technology)>,
    access_panel: server_access::Access,
    openflux: openflux::Panel,
    tools: tools::Tools,
    home: home::Home,
    welcome: Option<editor::Welcome>,
    awg_server: awg_server::Manager,
    cascade: cascade::Panel,
    #[cfg(debug_assertions)]
    pool_demo: Option<Box<cascade::Panel>>,
    self_hosted: bool,
    vless_host: Option<vless_server::Form>,
    hosted_access: usize,
    method_setup: bool,
    discovery: discovery::Check,
    pending_vless_owner: Option<crate::SavedProfile>,
    setup_progress: crate::invites::SetupProgress,
    awg_setup: Option<JoinHandle<Result<awg_server::Setup, String>>>,
    latency: crate::vless::Latency,
    pending_switch: Option<(usize, Option<usize>, bool)>,
    switched_profile: bool,
    #[cfg(windows)]
    protection: protection::State,
    failed_connection: bool,

    routing: Option<crate::profiles::Ipv4Routing>,
    site_picker: route_sites::Picker,
    ru_ranges: Option<Result<crate::ru_ranges::RuRanges, String>>,
    ru_worker: Option<JoinHandle<Result<crate::ru_ranges::RuRanges, String>>>,
    animate_connection: bool,
    toasts: Vec<Toast>,
    connected_since: Option<Instant>,
    next_toast_id: u64,
    #[cfg(target_os = "macos")]
    menu_state: Vec<u8>,
    closing: bool,
    #[cfg(windows)]
    tray: Option<crate::tray::Tray>,
    #[cfg(windows)]
    pub(crate) instance_listener: Option<crate::instance::Listener>,
    #[cfg(windows)]
    tray_initialized: bool,
    update_feedback: Option<(f64, bool)>,
    update: Option<UpdateJob>,
    check_updates_on_start: bool,
    available_update: Option<String>,
    release_notes: String,
    pending_installer: Option<std::path::PathBuf>,
}

impl Desktop {
    pub fn new(ctx: &egui::Context, client: Client) -> std::io::Result<Self> {
        let appearance = client
            .directory
            .as_ref()
            .ok()
            .and_then(|directory| std::fs::read(directory.join("appearance.json")).ok())
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default();
        Self::apply_appearance(ctx, &appearance);
        let mut fonts = egui::FontDefinitions::default();
        for (name, family, data) in [
            (
                "Inter",
                egui::FontFamily::Proportional,
                &include_bytes!("../assets/fonts/Inter.ttf")[..],
            ),
            (
                "IBM Plex Mono",
                egui::FontFamily::Monospace,
                &include_bytes!("../assets/fonts/IBMPlexMono-Regular.ttf")[..],
            ),
        ] {
            fonts
                .font_data
                .insert(name.into(), egui::FontData::from_static(data).into());
            fonts
                .families
                .entry(family)
                .or_default()
                .insert(0, name.into());
        }
        ctx.set_fonts(fonts);
        ctx.style_mut(|style| {
            style.animation_time = ENTER_SECONDS as f32;
            style.interaction.tooltip_delay = 0.35;
            for (role, size) in [
                (egui::TextStyle::Body, 14.0),
                (egui::TextStyle::Small, 12.0),
                (egui::TextStyle::Heading, 21.0),
                (egui::TextStyle::Button, 14.0),
            ] {
                style.text_styles.insert(role, FontId::proportional(size));
            }
        });
        Ok(Self {
            appearance,
            client,
            profile_search: String::new(),
            setup_minimized: false,
            new_profile_editor: None,
            profile_setup: None,
            assets: Assets::load(ctx)?,
            #[cfg(windows)]
            running_apps: crate::running_apps::Picker::default(),
            invitations: crate::invite_ui::InviteUi::default(),
            access: crate::invite_ui::InviteUi::default(),
            access_owner: None,
            profile_tab: ProfileTab::default(),
            server_view: None,
            server_ssh_socks: false,
            access_panel: Default::default(),
            openflux: Default::default(),
            tools: Default::default(),
            home: Default::default(),
            welcome: None,
            awg_server: Default::default(),
            cascade: Default::default(),
            #[cfg(debug_assertions)]
            pool_demo: std::env::args_os()
                .any(|a| a == "--preview-pools")
                .then(|| Box::new(cascade::Panel::demo_access())),
            self_hosted: false,
            vless_host: None,
            hosted_access: 0,
            method_setup: false,
            discovery: Default::default(),
            pending_vless_owner: None,
            setup_progress: Default::default(),
            awg_setup: None,
            latency: Default::default(),
            pending_switch: None,
            switched_profile: false,
            #[cfg(windows)]
            protection: Default::default(),
            failed_connection: false,
            routing: None,
            site_picker: Default::default(),
            ru_ranges: None,
            ru_worker: None,
            animate_connection: windows_allows_motion(),
            toasts: Vec::new(),
            connected_since: None,
            next_toast_id: 0,
            #[cfg(target_os = "macos")]
            menu_state: Vec::new(),
            closing: false,
            #[cfg(windows)]
            tray: None,
            #[cfg(windows)]
            instance_listener: None,
            #[cfg(windows)]
            tray_initialized: false,
            update_feedback: None,
            update: None,
            check_updates_on_start: true,
            available_update: None,
            release_notes: String::new(),
            pending_installer: None,
        })
    }

    fn apply_appearance(ctx: &egui::Context, appearance: &Appearance) {
        LIGHT.set(appearance.light);
        ENGLISH.set(appearance.english);
        let mut visuals = if appearance.light {
            egui::Visuals::light()
        } else {
            egui::Visuals::dark()
        };
        visuals.panel_fill = card();
        visuals.window_fill = card();
        visuals.window_stroke = Stroke::new(1.0_f32, border());
        visuals.override_text_color = Some(text_color());
        visuals.extreme_bg_color = rail();
        visuals.selection.bg_fill = hover_color();
        visuals.widgets.inactive.bg_fill = row();
        visuals.widgets.inactive.weak_bg_fill = row();
        visuals.widgets.hovered.bg_fill = hover_color();
        visuals.widgets.hovered.weak_bg_fill = hover_color();
        visuals.widgets.active.bg_fill = hover_color();
        // The first native frame can deliver a different system theme after startup.
        let theme = if appearance.light {
            egui::Theme::Light
        } else {
            egui::Theme::Dark
        };
        ctx.set_theme(theme);
        ctx.set_visuals_of(theme, visuals);
        ctx.style_mut(|style| {
            style.spacing.scroll.bar_inner_margin = 9.;
            style.spacing.scroll.bar_outer_margin = 3.;
        });
    }

    fn save_appearance(&self) {
        let Ok(directory) = &self.client.directory else {
            return;
        };
        if std::fs::create_dir_all(directory).is_err() {
            return;
        }
        let Ok(mut file) = tempfile::NamedTempFile::new_in(directory) else {
            return;
        };
        if serde_json::to_writer(&mut file, &self.appearance).is_ok() {
            let _ = file.persist(directory.join("appearance.json"));
        }
    }

    fn last_profile_index(&self) -> Option<usize> {
        let entries = &self.client.profiles.entries;
        if let Some(key) = &self.appearance.last_id {
            let id = u128::from_str_radix(key, 16).ok()?;
            return entries.iter().position(|p| p.adapter_id == Some(id));
        }
        let (name, server) = self.appearance.last.as_ref()?;
        let mut matches = entries
            .iter()
            .enumerate()
            .filter(|(_, p)| &p.name == name && &p.connection.server == server);
        let (index, _) = matches.next()?;
        matches.next().is_none().then_some(index)
    }

    fn discard_routing(&mut self) {
        self.routing = None;
        self.site_picker = Default::default();
        self.ru_ranges = None;
        self.ru_worker = None;
        #[cfg(windows)]
        self.running_apps.close();
    }

    fn routing_dirty(&self) -> bool {
        self.routing
            .as_ref()
            .is_some_and(|r| r != &self.client.draft.ipv4_routing)
    }

    fn guard_routing(&mut self) -> bool {
        if !self.routing_dirty() {
            return true;
        }
        self.client.report(
            Err(tr("Сохраните или отмените изменения маршрутизации.").into()),
            None,
        );
        false
    }

    fn profile_switch_on(&self, index: Option<usize>) -> bool {
        self.client.tunnel.is_some()
            && self
                .client
                .active_profile
                .as_ref()
                .is_some_and(|active| active.index == index)
    }

    fn request_switch(&mut self, index: usize, node: Option<usize>) {
        if self.closing || self.client.disconnecting.is_some() || !self.guard_routing() {
            return;
        }
        if let (Some(old), Some(new)) = (
            &self.client.active_profile,
            self.client.profiles.entries.get(index),
        ) {
            if old.index != Some(index) {
                self.client
                    .notices
                    .push((format!("{} → {}", old.name, new.name), false));
            }
        }
        self.pending_switch = Some((index, node, !self.profile_switch_on(Some(index))));
        self.switched_profile = false;
        self.client.disconnect();
    }

    fn toggle_selected(&mut self, index: Option<usize>) {
        if self.client.tunnel.is_some() && !self.profile_switch_on(index) {
            if let Some(target) = index {
                self.request_switch(target, None);
            }
        } else {
            self.change_connection(index);
        }
    }

    fn toggle_header(&mut self, last: Option<usize>) {
        #[cfg(windows)]
        if self.client.tunnel.is_none() && !self.closing && self.client.disconnecting.is_none() {
            if let Some((host, socks)) = self.appearance.last_openflux.clone() {
                let target = self.client.profiles.all().position(|p| {
                    p.openflux_host.as_ref() == Some(&host)
                        && p.connection.server == host
                        && p.openflux_secret.is_some()
                });
                if let Some(i) = target {
                    if self.guard_routing() {
                        let result = openflux::connect(&mut self.client, i, socks);
                        self.client.report(result, None);
                    }
                    return;
                }
            }
        }
        if self.client.tunnel.is_none() && !self.closing && self.client.disconnecting.is_none() {
            if let Some(mode) = self
                .appearance
                .last_ssh_mode
                .filter(|m| matches!(m, Mode::SystemVpn | Mode::Socks5))
            {
                if let Some((index, owner)) = last
                    .and_then(|i| self.client.profiles.server_owner(i).map(|o| (i, o)))
                    .filter(|(i, o)| i != o)
                {
                    if self.guard_routing() {
                        let result = self.client.connect_as_ssh(index, owner, mode);
                        self.client.report(result, None);
                    }
                } else {
                    self.client
                        .report(Err("SSH: доступ к серверу недоступен.".into()), None);
                }
                return;
            }
        }
        self.change_connection(last.or(self.client.profiles.selected));
    }

    fn change_connection(&mut self, index: Option<usize>) {
        if self.closing || self.client.disconnecting.is_some() {
            return;
        }
        self.switched_profile = false;
        if self.client.tunnel.is_none() && !self.guard_routing() {
            return;
        }
        let result = if self.client.tunnel.is_some() {
            self.client.toggle_connection()
        } else if let Some(index) = index {
            self.client.connect_profile(index)
        } else {
            self.new_profile();
            Ok(())
        };
        self.client.report(result, None);
    }

    fn new_profile(&mut self) {
        self.welcome = None;
        if self.setup_pending() {
            self.setup_minimized = false;
            return;
        }
        self.method_setup = false;
        self.discovery = Default::default();
        self.hosted_access = 0;
        self.self_hosted = false;
        self.vless_host = None;
        // Preserve the draft on cancel. A successful profile change resets routing.
        let mut editor = self.client.new_profile_editor();
        if self.client.tunnel.is_none() {
            editor.keep_selection_on_insert = None;
        }
        self.new_profile_editor = Some(editor);
    }
}
impl Desktop {
    fn show_toasts(&mut self, ctx: &egui::Context, bounds: Rect) {
        let now = Instant::now();
        let motion = if motion_enabled(ctx) {
            TOAST_MOTION
        } else {
            Duration::ZERO
        };
        let limit: usize = 1;
        self.toasts.retain(|toast| toast.expires + motion > now);
        // Start each timer only when there is room to display the notice.
        self.client.notices.sort_by_key(|(_, error)| !error);
        self.client.notices.dedup();
        if self.client.notices.first().is_some_and(|n| n.1)
            && self.toasts.first().is_some_and(|n| !n.error)
        {
            self.toasts.clear();
        }
        let count = limit
            .saturating_sub(self.toasts.len())
            .min(self.client.notices.len());
        for (message, error) in self.client.notices.drain(..count) {
            let message = localized_notice(message);
            if self
                .toasts
                .iter()
                .any(|t| t.error == error && t.message == message && t.expires > now)
            {
                continue;
            }
            self.next_toast_id += 1;
            self.toasts.push(Toast {
                id: self.next_toast_id,
                message,
                error,
                entered: now,
                // Start sliding out early enough to finish within the lifetime.
                expires: now
                    + if error {
                        Duration::from_secs(6)
                    } else {
                        TOAST_LIFETIME
                    }
                    - motion,
                exit_from: 0.0,
            });
        }
        for toast in &mut self.toasts {
            let offset = toast.offset(now, motion);
            let clicked = paint_notice(ctx, toast, bounds, offset);
            if clicked && now < toast.expires {
                toast.expires = now;
                toast.exit_from = offset;
            }
            if now < toast.entered + motion || now >= toast.expires {
                ctx.request_repaint_after(Duration::from_millis(16));
            } else {
                ctx.request_repaint_after(toast.expires - now);
            }
        }
    }

    fn paint(&mut self, ctx: &egui::Context) {
        let motion =
            self.animate_connection && !ctx.input(|i| i.viewport().minimized == Some(true));
        ctx.data_mut(|d| d.insert_temp(egui::Id::new("motion-enabled"), motion));
        let duration = if motion { ENTER_SECONDS as f32 } else { 0. };
        if ctx.style().animation_time != duration {
            ctx.style_mut(|s| s.animation_time = duration);
        }

        self.openflux.poll(ctx, &mut self.client);
        self.access_panel
            .services
            .poll(ctx, &mut self.client, &mut self.openflux);
        self.tools.poll(ctx, &mut self.client);
        if self.new_profile_editor.is_none() {
            self.awg_server.poll(ctx, &mut self.client);
            self.cascade.poll(ctx, &mut self.client);
        }
        self.latency.poll();
        if self.latency.running() {
            ctx.request_repaint_after(Duration::from_millis(100));
        }
        self.idle_home(ctx);
        let mut notice_bounds = ctx.screen_rect();
        egui::CentralPanel::default()
            .frame(rounded(card(), 0, 0))
            .show(ctx, |ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                if self
                    .client
                    .tunnel
                    .as_ref()
                    .is_some_and(Connection::is_ready)
                {
                    self.connected_since.get_or_insert_with(Instant::now);
                    ctx.request_repaint_after(Duration::from_secs(1));
                } else {
                    self.connected_since = None;
                }
                #[cfg(windows)]
                self.protection_banner(ui);
                let on_home = self.home.visible;
                screen_body(ui, "root-view", usize::from(!on_home), |ui| {
                    ui.set_min_size(ui.available_size());
                    if on_home {
                        notice_bounds = self.paint_home(ui);
                        return;
                    }
                    notice_bounds = self.appbar(ui);
                    notice_bounds.min.y = 0.;
                    notice_bounds.max.y = ui.cursor().top();
                    divider(ui);
                    let mut content = ui.available_rect_before_wrap();
                    let width = (content.width() * 0.20).clamp(184.0, 208.0);
                    let sidebar = Rect::from_min_size(content.min, vec2(width, content.height()));
                    ui.painter().rect_filled(sidebar, 0, rail());
                    ui.painter().line_segment(
                        [sidebar.right_top(), sidebar.right_bottom()],
                        Stroke::new(1.0_f32, border()),
                    );
                    let mut left = ui.new_child(
                        egui::UiBuilder::new()
                            .id_salt("sidebar")
                            .max_rect(sidebar.shrink2(vec2(12.0, 16.0))),
                    );
                    self.profile_sidebar(&mut left);
                    content.min.x = sidebar.right();

                    let mut main = ui.new_child(
                        egui::UiBuilder::new()
                            .id_salt(("main", self.tools.page))
                            .max_rect(content),
                    );
                    main.set_clip_rect(content);
                    screen_body(&mut main, "page", self.tools.page.into(), |ui| {
                        egui::ScrollArea::vertical()
                            .auto_shrink([false, false])
                            .show(ui, |ui| {
                                egui::Frame::NONE
                                    .inner_margin(egui::Margin::symmetric(16, 16))
                                    .show(ui, |ui| {
                                        ui.set_min_width(ui.available_width());
                                        ui.spacing_mut().item_spacing = vec2(8., 8.);
                                        if self.tools.page == 0 {
                                            self.dashboard(ui);
                                        } else if self.tools.page == settings::PAGE {
                                            self.settings(ui);
                                        } else {
                                            self.tools.paint(ui, &self.client);
                                        }
                                    });
                            });
                    });
                });
            });
        if let Some(mut editor) = self.new_profile_editor.take() {
            let background = self.setup_minimized;
            std::mem::swap(&mut self.client, &mut editor);
            self.editor(ctx, Some(&editor));
            std::mem::swap(&mut self.client, &mut editor);
            self.client.notices.append(&mut editor.notices);
            if !editor.editing {
                self.welcome = None;
                self.setup_minimized = false;
                self.method_setup = false;
                self.discovery = Default::default();
                if editor.profiles.selected.is_some() {
                    self.client.profiles = editor.profiles;
                    if !background {
                        self.profile_search.clear();
                        self.server_view = None;
                    }
                    self.client.load_selection();
                    if !background && self.client.tunnel.is_none() {
                        self.discard_routing();
                        self.tools.page = 0;
                        self.profile_tab = ProfileTab::Connection;
                    }
                }
            } else {
                self.new_profile_editor = Some(editor);
            }
        } else if self.client.editing {
            self.editor(ctx, None);
        }

        if !self.invitations.is_import_open() {
            self.invitations.show(ctx, &mut self.client, None, None);
        }
        if self.invitations.take_shared() {
            self.access.refresh();
        }
        self.confirm_profile_deletion(ctx);
        self.update_dialog(ctx);
        finish_modals(ctx);
        self.show_toasts(ctx, notice_bounds);
    }
}

impl eframe::App for Desktop {
    fn update(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        #[cfg(target_os = "macos")]
        let _ = frame;
        #[cfg(windows)]
        {
            if !self.tray_initialized {
                self.tray_initialized = true;
                match crate::tray::Tray::new(ctx, frame) {
                    Ok(tray) => self.tray = Some(tray),
                    Err(error) if self.client.notices.is_empty() => self.client.report(
                        Err(format!("Не удалось создать значок в трее: {error}")),
                        None,
                    ),
                    Err(_) => {}
                }
            }
            while let Some(crate::tray::Action::Quit) =
                self.tray.as_ref().and_then(crate::tray::Tray::next)
            {
                self.closing = true;
                self.client.disconnect();
            }
            if self
                .instance_listener
                .as_ref()
                .is_some_and(crate::instance::Listener::take_shutdown_request)
            {
                self.closing = true;
                self.client.disconnect();
            }
        }
        self.animate_connection =
            windows_allows_motion() && !ctx.input(|i| i.viewport().minimized == Some(true));
        if !self.closing {
            if std::mem::take(&mut self.check_updates_on_start) {
                self.check_for_update(true);
            }
            self.poll_update(ctx);
        }
        if ctx.input(|input| input.viewport().close_requested()) {
            #[cfg(windows)]
            if !self.closing && self.tray.is_some() {
                ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
                crate::tray::hide(frame);
            }
            #[cfg(windows)]
            let close = self.closing || self.tray.is_none();
            #[cfg(target_os = "macos")]
            let close = {
                if !self.closing {
                    ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
                    quick_menu::hide();
                }
                self.closing
            };
            if close && (self.client.tunnel.is_some() || self.client.disconnecting.is_some()) {
                ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
                self.closing = true;
                self.client.disconnect();
            }
        }
        let stopped = self
            .client
            .poll_disconnect(self.pending_switch.is_some() || self.failed_connection);
        if self.client.disconnecting.is_none() {
            self.failed_connection = false;
        }
        if self.client.disconnecting.is_none() {
            if let Some(installer) = self.pending_installer.take() {
                if stopped && !self.closing && self.client.tunnel.is_none() {
                    match crate::updater::launch(installer) {
                        Ok(()) => self.closing = true,
                        Err(e) => self.client.report(Err(e.to_string()), None),
                    }
                }
            }
            let method = self.home.pending_method.take();
            if let Some((index, node, changed)) = self.pending_switch.take() {
                if stopped && !self.closing && self.client.profiles.entries.get(index).is_some() {
                    if let Some(method) = method {
                        self.reconnect_home_method(index, method);
                    } else if let Some(n) = node {
                        self.select_vless_node(index, n, true);
                    } else {
                        self.change_connection(Some(index));
                    }
                    self.switched_profile = changed && self.client.tunnel.is_some();
                }
            }
        }
        // Publish the final state in the same frame that joins the disconnect worker.
        // A hidden window may not receive another frame until the next user action.
        #[cfg(target_os = "macos")]
        self.sync_quick_menu(ctx);
        if self.closing && self.client.disconnecting.is_none() {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            return;
        }
        if let Some(tunnel) = &mut self.client.tunnel {
            let was_ready = tunnel.is_ready();
            if let Err(error) = tunnel.poll() {
                #[cfg(target_os = "macos")]
                unsafe {
                    quick_menu::ssh_menu_reveal_error();
                }
                self.switched_profile = false;
                #[cfg(windows)]
                self.protection.lost();
                self.failed_connection = true;
                self.client.report(Err(error), None);
                self.client.disconnect();
            } else {
                if (!was_ready || self.switched_profile) && tunnel.is_ready() {
                    if let Some(profile) = &self.client.active_profile {
                        #[cfg(windows)]
                        {
                            self.appearance.last_openflux = match tunnel {
                                Connection::OpenFlux(t) => Some((t.host.clone(), t.port.is_some())),
                                _ => None,
                            };
                        }
                        self.appearance.last_ssh_mode = profile
                            .index
                            .and_then(|i| self.client.profiles.entries.get(i))
                            .filter(|p| {
                                matches!(p.mode, Mode::Awg | Mode::Vless)
                                    && matches!(profile.mode, Mode::SystemVpn | Mode::Socks5)
                            })
                            .map(|_| profile.mode);
                        self.appearance.last_id = profile
                            .index
                            .and_then(|i| self.client.profiles.entries.get(i))
                            .and_then(|p| p.adapter_id)
                            .map(|id| format!("{id:032x}"));
                        self.appearance.last = Some((profile.name.clone(), profile.server.clone()));
                        self.save_appearance();
                    }
                    let message = if std::mem::take(&mut self.switched_profile) {
                        "Выполнено переподключение к другому профилю."
                    } else {
                        "Туннель подключён."
                    };
                    self.client.report(Ok(()), Some(message));
                }
                ctx.request_repaint_after(Duration::from_millis(400));
            }
        }
        if self.client.disconnecting.is_some() {
            ctx.request_repaint_after(Duration::from_millis(80));
        }
        #[cfg(windows)]
        {
            if let Some(tray) = self.tray.as_mut() {
                let ready = self
                    .client
                    .tunnel
                    .as_ref()
                    .is_some_and(Connection::is_ready);
                let busy = self.client.disconnecting.is_some()
                    || self.pending_switch.is_some()
                    || (self.client.tunnel.is_some() && !ready);
                tray.status(ready, busy, self.appearance.english);
            }
            self.animate_connection &= crate::tray::visible(frame);
        }
        #[cfg(debug_assertions)]
        if let Some(demo) = self.pool_demo.as_mut() {
            if demo.preview_access(ctx) {
                self.pool_demo = None;
                ctx.request_repaint();
            }
            return;
        }
        #[cfg(windows)]
        self.sync_protection(ctx);
        self.paint(ctx);
    }
}
#[cfg(test)]
mod tests;
