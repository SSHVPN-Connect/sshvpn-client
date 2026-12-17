#[path = "awg_server.rs"]
mod awg_server;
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
mod editor;
mod files;
mod i18n;
mod names;
mod routing;
mod selection;
mod updates;
mod vless_panel;
mod widgets;
use files::*;
use i18n::localized_notice;
pub(crate) use i18n::tr;
use names::*;
#[cfg(all(test, windows))]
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
            server: asset!("phosphor/hard-drives-fill"),
            close: asset!("phosphor/x-circle-fill"),
        })
    }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum ProfileTab {
    #[default]
    Connection,
    Users,
    Routing,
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

// Paint the message without an interactive window over the application.
// Only the dismiss control owns a hit target.
fn paint_notice(
    ctx: &egui::Context,
    toast: &Toast,
    bounds: Rect,
    top: f32,
    offset: f32,
    motion: Duration,
) -> (f32, bool) {
    let id = egui::Id::new(("action_notification", toast.id));
    let color = if toast.error { error_color() } else { mint() };
    let max_width = (bounds.width() - 24.).clamp(200., 340.);
    let mut job = egui::text::LayoutJob::simple(
        toast.message.clone(),
        FontId::proportional(13.),
        text_color(),
        max_width - 60.,
    );
    job.wrap.max_rows = 4;
    let galley = ctx.fonts(|fonts| fonts.layout_job(job));
    let width = (galley.size().x + 60.).min(max_width);
    let height = (galley.size().y + 16.).max(36.);
    let y = ctx.animate_value_with_time(id.with("y"), top, motion.as_secs_f32() * 0.72);
    let rect = Rect::from_min_size(
        pos2(bounds.right() - width - 16. + offset * 36., y),
        vec2(width, height),
    );
    let close = Rect::from_center_size(rect.right_center() - vec2(15., 0.), vec2(24., 24.));
    let opacity = 1. - offset;
    let clicked = egui::Area::new(id.with("close"))
        .order(egui::Order::Foreground)
        .fixed_pos(close.min)
        .constrain(false)
        .movable(false)
        .fade_in(false)
        .interactable(offset < 0.15)
        .show(ctx, |ui| {
            ui.set_clip_rect(bounds);
            ui.set_opacity(opacity);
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
                if toast.error { "×" } else { "Готово" },
                color,
            );
            painter.galley(
                rect.left_center() + vec2(30., -galley.size().y / 2.),
                galley.clone(),
                text_color(),
            );
            let (r, response, hover) = control(ui, close.size(), tr("Закрыть уведомление"));
            ui.painter()
                .rect_filled(r, 7, hover_color().gamma_multiply(hover));
            for dy in [-4., 4.] {
                ui.painter().line_segment(
                    [r.center() + vec2(-4., dy), r.center() + vec2(4., -dy)],
                    Stroke::new(1.4_f32, muted()),
                );
            }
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
    (height, clicked)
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
    light: bool,
    english: bool,
    last: Option<(String, String)>,
    last_id: Option<String>,
    #[cfg(target_os = "macos")]
    recent_nodes: Vec<u64>,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum ProfileGroup {
    Ssh,
    Awg,
    Vless,
}

impl ProfileGroup {
    fn of(mode: Mode) -> Self {
        match mode {
            Mode::SystemVpn | Mode::Socks5 => Self::Ssh,
            Mode::Awg => Self::Awg,
            Mode::Vless => Self::Vless,
        }
    }
}

fn manages_server(profile: &crate::SavedProfile) -> bool {
    ProfileGroup::of(profile.mode) == ProfileGroup::Ssh
        && profile.connection.user == "root"
        && !profile.connection.is_invited()
}

fn draw_crown(ui: &Ui, center: egui::Pos2) {
    paint_action_icon(ui, center, "Владелец", palette(0xffd77a, 0x905900));
}

pub struct Desktop {
    appearance: Appearance,
    client: Client,
    new_profile_editor: Option<Client>,
    profile_setup: Option<JoinHandle<Result<crate::SavedProfile, String>>>,
    assets: Assets,
    #[cfg(windows)]
    running_apps: crate::running_apps::Picker,
    invitations: crate::invite_ui::InviteUi,
    access: crate::invite_ui::InviteUi,
    access_owner: Option<String>,
    profile_tab: ProfileTab,
    tools: tools::Tools,
    awg_server: awg_server::Manager,
    self_hosted: bool,
    vless_host: Option<vless_server::Form>,
    awg_setup: Option<JoinHandle<Result<awg_server::Setup, String>>>,
    latency: crate::vless::Latency,
    pending_switch: Option<(usize, Option<usize>, bool)>,
    switched_profile: bool,
    expanded_groups: std::collections::HashSet<ProfileGroup>,
    sidebar_selection: Option<(usize, ProfileGroup)>,
    routing: Option<crate::profiles::Ipv4Routing>,
    site_picker: route_sites::Picker,
    ru_ranges: Option<Result<crate::ru_ranges::RuRanges, String>>,
    ru_worker: Option<JoinHandle<Result<crate::ru_ranges::RuRanges, String>>>,
    animate_connection: bool,
    toasts: Vec<Toast>,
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
            new_profile_editor: None,
            profile_setup: None,
            assets: Assets::load(ctx)?,
            #[cfg(windows)]
            running_apps: crate::running_apps::Picker::default(),
            invitations: crate::invite_ui::InviteUi::default(),
            access: crate::invite_ui::InviteUi::default(),
            access_owner: None,
            profile_tab: ProfileTab::default(),
            tools: Default::default(),
            awg_server: Default::default(),
            self_hosted: false,
            vless_host: None,
            awg_setup: None,
            latency: Default::default(),
            pending_switch: None,
            switched_profile: false,
            expanded_groups: Default::default(),
            sidebar_selection: None,
            routing: None,
            site_picker: Default::default(),
            ru_ranges: None,
            ru_worker: None,
            animate_connection: windows_allows_motion(),
            toasts: Vec::new(),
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
            self.client.editing = true;
            Ok(())
        };
        self.client.report(result, None);
    }

    fn new_profile(&mut self) {
        self.self_hosted = false;
        self.vless_host = None;
        if !self.guard_routing() {
            return;
        }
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
        let motion = if self.animate_connection {
            TOAST_MOTION
        } else {
            Duration::ZERO
        };
        let screen = ctx.screen_rect();
        let compact = screen.width() < 840. || screen.height() < 600.;
        let limit: usize = if compact { 2 } else { 3 };
        self.toasts.retain(|toast| toast.expires + motion > now);
        // Start each timer only when there is room to display the notice.
        let count = limit
            .saturating_sub(self.toasts.len())
            .min(self.client.notices.len());
        for (message, error) in self.client.notices.drain(..count) {
            self.next_toast_id += 1;
            self.toasts.push(Toast {
                id: self.next_toast_id,
                message: localized_notice(message),
                error,
                entered: now,
                // Start sliding out early enough to finish within the lifetime.
                expires: now + TOAST_LIFETIME - motion,
                exit_from: 0.0,
            });
        }
        // Align with the free end of the tab row, below the profile toolbar.
        let mut top = bounds.top() + if bounds.width() < 632. { 126. } else { 76. };
        for toast in &mut self.toasts {
            let offset = toast.offset(now, motion);
            let (height, clicked) = paint_notice(ctx, toast, bounds, top, offset, motion);
            top += height + 6.;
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
        self.tools.poll(ctx, &mut self.client);
        if self.new_profile_editor.is_none() && self.awg_server.poll(ctx, &mut self.client) {
            self.expanded_groups.insert(ProfileGroup::Awg);
        }
        self.latency.poll();
        if self.latency.running() {
            ctx.request_repaint_after(Duration::from_millis(100));
        }
        let mut notice_bounds = ctx.screen_rect();
        egui::CentralPanel::default()
            .frame(rounded(card(), 0, 0))
            .show(ctx, |ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                self.appbar(ui);
                divider(ui);
                let mut content = ui.available_rect_before_wrap();
                let width = (content.width() * 0.22).clamp(184.0, 226.0);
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
                notice_bounds = content;
                let mut main = ui.new_child(
                    egui::UiBuilder::new()
                        .id_salt(("main", self.tools.page))
                        .max_rect(content),
                );
                main.set_clip_rect(content);
                let ui = &mut main;
                let viewport_bottom = content.bottom();
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        egui::Frame::NONE
                            .inner_margin(egui::Margin::symmetric(16, 16))
                            .show(ui, |ui| {
                                ui.set_min_width(ui.available_width());
                                ui.spacing_mut().item_spacing = vec2(8., 8.);
                                if self.tools.page == 0 {
                                    self.dashboard(ui, viewport_bottom);
                                } else {
                                    self.tools.paint(ui, &self.client);
                                }
                            });
                    });
            });
        if let Some(mut editor) = self.new_profile_editor.take() {
            std::mem::swap(&mut self.client, &mut editor);
            self.editor(ctx);
            std::mem::swap(&mut self.client, &mut editor);
            self.client.notices.append(&mut editor.notices);
            if !editor.editing {
                if editor.profiles.entries.len() > self.client.profiles.entries.len() {
                    self.client.profiles = editor.profiles;
                    if self.client.tunnel.is_none() {
                        self.client.load_selection();
                        self.discard_routing();
                        self.tools.page = 0;
                        self.profile_tab = ProfileTab::Connection;
                    }
                }
            } else {
                self.new_profile_editor = Some(editor);
            }
        } else if self.client.editing {
            self.editor(ctx);
        }

        if !self.invitations.is_import_open() {
            self.invitations.show(ctx, &mut self.client, None, None);
        }
        if self.invitations.take_shared() {
            self.access.refresh();
        }
        self.confirm_profile_deletion(ctx);
        self.update_dialog(ctx);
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
        let stopped = self.client.poll_disconnect(self.pending_switch.is_some());
        if self.client.disconnecting.is_none() {
            if let Some(installer) = self.pending_installer.take() {
                if stopped && !self.closing && self.client.tunnel.is_none() {
                    match crate::updater::launch(installer) {
                        Ok(()) => self.closing = true,
                        Err(e) => self.client.report(Err(e.to_string()), None),
                    }
                }
            }
            if let Some((index, node, changed)) = self.pending_switch.take() {
                if stopped && !self.closing && self.client.profiles.entries.get(index).is_some() {
                    if let Some(n) = node {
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
                self.client.report(Err(error), None);
                self.client.disconnect();
            } else {
                if (!was_ready || self.switched_profile) && tunnel.is_ready() {
                    if let Some(profile) = &self.client.active_profile {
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
        self.paint(ctx);
    }
}
#[cfg(all(test, windows))]
mod tests;
