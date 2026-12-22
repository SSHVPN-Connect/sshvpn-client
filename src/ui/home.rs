use super::*;
use crate::profiles::PreferredMethod;
use dashboard::Technology;
use std::f32::consts::TAU;

fn power(
    p: &egui::Painter,
    c: egui::Pos2,
    r: f32,
    hue: Color32,
    t: f32,
    hover: f32,
    online: bool,
    busy: bool,
    empty: bool,
    label: &str,
) {
    let rim = if online && !busy {
        hue
    } else {
        mix(border(), muted(), hover * 0.55)
    };
    let ink = if !online || busy {
        text_color()
    } else {
        Color32::from_rgb(28, 46, 16)
    };
    let fill = if !online || busy {
        mix(row(), hover_color(), hover)
    } else {
        mix(accent_fill(), Color32::WHITE, hover * 0.15)
    };
    p.circle_filled(c, r + 10., rail());
    p.circle_stroke(c, r + 10., Stroke::new(1.0_f32, rim));
    p.circle_filled(c, r, fill);
    if busy {
        p.add(egui::Shape::line(
            (0..40)
                .map(|i| c + egui::Vec2::angled(t * 4. + i as f32 * 0.05) * (r + 6.))
                .collect(),
            Stroke::new(3.0_f32, hue),
        ));
    }
    let icon = c - vec2(0., 13.);
    let pen = Stroke::new(3.2_f32, ink);
    if empty {
        for axis in [vec2(16., 0.), vec2(0., 16.)] {
            p.line_segment([icon - axis, icon + axis], pen);
        }
    } else {
        p.add(egui::Shape::line(
            (0..=50)
                .map(|i| icon + egui::Vec2::angled(-1. + i as f32 * (TAU - 1.14) / 50.) * 18.)
                .collect(),
            pen,
        ));
        p.line_segment([icon - vec2(0., 22.), icon - vec2(0., 2.)], pen);
    }
    p.text(
        c + vec2(0., 26.),
        Align2::CENTER_CENTER,
        label,
        FontId::proportional(if empty { 14. } else { 16. }),
        ink,
    );
}

// Keep decorative geometry out of the header and the profile text column.
pub(super) fn scenery(
    p: &egui::Painter,
    r: Rect,
    scene: usize,
    t: f32,
    radius: f32,
    hue: Color32,
    active: f32,
) {
    let c = r.center();
    let w = r.width() * 0.5;
    let h = r.height() * 0.5;
    p.rect_filled(r, 0, card());
    let line = mix(border(), muted(), 0.12);
    match scene {
        0 => {
            // Rounded paths share one horizontal tangent at each end.
            for side in [-1., 1.] {
                for i in -3i32..=3 {
                    let lane = i as f32;
                    let level = lane.abs();
                    let start = c + vec2(side * (radius + 20. - level * 2.), lane * 13.);
                    let end = c + vec2(side * w * (0.91 - 0.045 * (level % 2.)), lane * h * 0.19);
                    let point = |u: f32| {
                        let bend = ((u - 0.12 - level * 0.05) / 0.42).clamp(0., 1.);
                        pos2(
                            egui::lerp(start.x..=end.x, u),
                            egui::lerp(start.y..=end.y, bend * bend * (3. - 2. * bend)),
                        )
                    };
                    let stroke = Stroke::new(1.0_f32, line.gamma_multiply(0.76 - level * 0.12));
                    p.add(egui::Shape::line(
                        (0..=48).map(|j| point(j as f32 / 48.)).collect(),
                        stroke,
                    ));
                    p.circle_stroke(end, 3.8, stroke);
                    let progress =
                        (t * (0.14 + level * 0.019) + lane * 0.37 + side * 0.24).rem_euclid(1.65);
                    if progress < 1. {
                        let head = if side < 0. { 1. - progress } else { progress };
                        let opacity = (progress.min(1. - progress) * 7.).min(1.);
                        for j in 0..10 {
                            let a = head - side * j as f32 * 0.016;
                            let b = a - side * 0.016;
                            if (0.0..=1.).contains(&b) {
                                p.line_segment(
                                    [point(a), point(b)],
                                    Stroke::new(
                                        1.4_f32,
                                        hue.gamma_multiply(opacity * (10 - j) as f32 * 0.065),
                                    ),
                                );
                            }
                        }
                        p.circle_filled(point(head), 2.65, hue.gamma_multiply(opacity));
                    }
                }
            }
        }
        1 => {
            // Two banks of level marks expand outwards from the power key.
            for i in 0..120 {
                let angle = TAU * i as f32 / 120.;
                let axis = egui::Vec2::angled(angle);
                let peak = (0.5 + 0.5 * (angle * 6. - t * 1.35).cos()).powi(3);
                let start = radius + 17.;
                let length = 4. + peak * 9. + if i % 5 == 0 { 5. } else { 0. };
                p.line_segment(
                    [c + axis * start, c + axis * (start + length)],
                    Stroke::new(1.6_f32, mix(line, hue, 0.12 + peak * 0.7)),
                );
            }
            for side in [-1., 1.] {
                for i in 0..5 {
                    let u = i as f32;
                    let phase = (u / 5. - t * 0.13).rem_euclid(1.);
                    let strength = (1. - (phase - 0.5).abs() * 2.).powi(3);
                    let extent = radius + 55. + u * (w - radius - 70.) / 5.;
                    let arc = (-32..=32)
                        .map(|j| {
                            let a = j as f32 * 0.027;
                            c + vec2(side * a.cos(), a.sin()) * extent
                        })
                        .collect();
                    p.add(egui::Shape::line(
                        arc,
                        Stroke::new(1.0_f32, line.gamma_multiply(0.2 + strength * 0.7)),
                    ));
                }
            }
        }
        3 => {
            // Perspective gates. Fade both ends of the loop to hide the wrap.
            for i in 0..10 {
                let depth = (i as f32 / 10. + t * 0.042).fract();
                let ease = depth * depth;
                let x = radius + 32. + ease * (w - radius - 26.);
                let y = radius * 0.61 + ease * (h - 58. - radius * 0.61);
                let alpha = (depth * 9.).min(1.) * ((1. - depth) * 4.).min(1.);
                let light = (0.5 + 0.5 * (TAU * (depth - t * 0.14)).cos()).powi(8);
                let tint = mix(line, hue, light * (0.5 + active * 0.5)).gamma_multiply(alpha);
                for side in [-1., 1.] {
                    let bend = y * 0.42;
                    let corner = |a: f32| {
                        c + vec2(
                            side * (x - bend + bend * a.cos()),
                            a.signum() * (y - bend) + bend * a.sin(),
                        )
                    };
                    let mut points = vec![c + vec2(side * (x - bend - 12.), -y)];
                    for j in -12..=12 {
                        let a = j as f32 * TAU / 48.;
                        if j == 0 {
                            points.push(c + vec2(x * side, -y + bend));
                        }
                        points.push(corner(a));
                    }
                    points.push(c + vec2(side * (x - bend - 12.), y));
                    p.add(egui::Shape::line(
                        points,
                        Stroke::new(1.0_f32 + light * 0.8, tint),
                    ));
                }
            }
        }
        4 => {
            // A decorative signal, independent of actual traffic and latency.
            for side in [-1., 1.] {
                let count = (((w - radius - 56.) / 10.).floor() as usize).clamp(12, 56);
                for i in 0..count {
                    let u = i as f32 / count as f32;
                    let phase = u * 12. - t * 1.35 + side * 0.65;
                    let beat = (0.5 + 0.5 * phase.sin()).powi(2);
                    let fine = (u * 53. + side * t * 1.75).cos() * 0.22 + 0.78;
                    let envelope = (u * TAU * 0.5).sin();
                    let level = envelope * (0.22 + beat * 0.78) * fine;
                    let height = 4. + level * (h * 0.42 + active * h * 0.25);
                    let pos = c + vec2(side * (radius + 30. + u * (w - radius - 56.)), 0.);
                    let tint = mix(line, hue, level * (0.89 + 0.11 * active));
                    p.rect_filled(Rect::from_center_size(pos, vec2(4., height * 2.)), 2, tint);
                }
            }
        }
        5 => {
            // Contour lines follow two slowly moving, offset centres beyond the edges.
            for side in [-1., 1.] {
                for i in 0..23 {
                    let depth = i as f32 / 22.;
                    let phase = t * 0.31 + side + depth * 3.2;
                    let strength = (0.5 + 0.5 * (depth * 10. - t * 0.52).cos()).powi(4);
                    let tint = mix(line, hue, strength * (0.38 + active * 0.48));
                    let curve = (-45..=45)
                        .map(|j| {
                            let u = j as f32 / 45.;
                            let lobe =
                                0.07 * (u * 5. + phase).sin() + 0.035 * (u * 9. - phase).sin();
                            let x =
                                radius + 54. + (w - radius) * (0.82 * depth + u * u * 0.96 + lobe);
                            c + vec2(side * x, u * (h - 58.))
                        })
                        .collect();
                    p.add(egui::Shape::line(
                        curve,
                        Stroke::new(1.15_f32, tint.gamma_multiply(0.82)),
                    ));
                }
            }
        }
        6..=8 => landscape(p, r, scene, t, active),
        _ => {
            // A limited grid keeps the cost independent of the window resolution.
            let step = (w / 26.).max(h / 18.).max(17.);
            for col in -26..=26 {
                for row_index in -18..=18 {
                    let v = vec2(col as f32, row_index as f32) * step;
                    let envelope = ((v.x.abs() - radius - 17.) / 82.).clamp(0., 1.)
                        * ((w - v.x.abs()) / 85.).clamp(0., 1.)
                        * ((h - 60. - v.y.abs()) / 90.).clamp(0., 1.);
                    if envelope <= 0. {
                        continue;
                    }
                    let f = v.x * 0.014 + t * 0.65 + 0.9 * (v.y * 0.018 - t * 0.54).sin();
                    let pulse = (0.5 + 0.5 * f.cos()).powi(5);
                    let tint = mix(line, hue, pulse * 0.62);
                    p.circle_filled(
                        c + v,
                        1.05 + 1.15 * pulse,
                        tint.gamma_multiply(envelope * 0.8),
                    );
                }
            }
        }
    }
    let bottom = r.top() + 62.;
    p.rect_filled(
        Rect::from_min_max(r.min, pos2(r.right(), bottom)),
        0,
        rail(),
    );
    p.line_segment(
        [pos2(r.left(), bottom), pos2(r.right(), bottom)],
        Stroke::new(1.0_f32, border()),
    );
}
// Original illustrated backgrounds. All dimensions are relative to the viewport
// so the settings thumbnails and home view use the same drawing code.
fn landscape(p: &egui::Painter, r: Rect, scene: usize, t: f32, active: f32) {
    let c = r.center();
    let w = r.width();
    let h = r.height();
    let base = palette(0x09131f, 0xf4f9fb);
    let hue = mix(
        match scene {
            7 => palette(0xb7a4ff, 0x6844af),
            8 => palette(0xffc590, 0xa84f22),
            _ => palette(0x74deff, 0x027898),
        },
        accent(),
        active,
    );
    p.rect_filled(r, 0, base);
    let glow = |center: egui::Pos2, extent: egui::Vec2, color: Color32| {
        let mut mesh = egui::Mesh::default();
        mesh.colored_vertex(center, color);
        for i in 0..=64 {
            let d = egui::Vec2::angled(TAU * i as f32 / 64.) * extent;
            mesh.colored_vertex(center + d * 0.48, color.gamma_multiply(0.26));
            mesh.colored_vertex(center + d, Color32::TRANSPARENT);
            if i > 0 {
                let j = i * 2;
                mesh.add_triangle(0, j - 1, j + 1);
                mesh.add_triangle(j - 1, j, j + 1);
                mesh.add_triangle(j, j + 2, j + 1);
            }
        }
        p.add(egui::Shape::mesh(mesh));
    };
    let sun = c + vec2(w * 0.29, -h * 0.01 - 8. * (t * 0.26).sin());
    glow(
        if scene == 8 { sun } else { c },
        vec2(w * 0.72, h * 0.92),
        hue.gamma_multiply(0.24),
    );
    if scene == 6 {
        for side in [-1., 1.] {
            for j in 0..32 {
                let k = j as f32 / 31.;
                let color = mix(
                    hue,
                    if side < 0. {
                        palette(0x71ffd0, 0x00875c)
                    } else {
                        palette(0x9384ff, 0x6254ac)
                    },
                    k,
                );
                let pts = (0..=86)
                    .map(|i| {
                        let u = i as f32 / 86.;
                        let a = 7. * u + t * 0.44 + side * 0.62;
                        let y = 0.01
                            + 0.19 * (a + k * 1.65).sin()
                            + 0.065 * (a * 1.63 - t * 0.7).cos()
                            + 0.13 * k;
                        c + vec2(side * w * 0.5 * u, h * y * u.sqrt())
                    })
                    .collect();
                p.add(egui::Shape::line(
                    pts,
                    Stroke::new(
                        1.0_f32,
                        color.gamma_multiply(0.16 + 0.38 * (k * TAU * 0.5).sin()),
                    ),
                ));
            }
        }
        return;
    }
    for i in 1..150 {
        let f = i as f32;
        let point = r.min + vec2((f * 0.618034).fract() * w, (f * f * 0.01449).fract() * h);
        p.circle_filled(
            point,
            if i % 9 == 0 { 1.35 } else { 0.8 },
            muted().gamma_multiply(0.42 + 0.27 * (t + f).sin()),
        );
    }
    if scene == 7 {
        for i in 0..5 {
            let f = i as f32;
            let color = mix(hue, palette(0x68def6, 0x208da9), f / 4.);
            let rot = egui::emath::Rot2::from_angle(-0.49 + f * 0.20 + 0.07 * (t * 0.25 + f).sin());
            let point = |a: f32| {
                c + rot
                    * vec2(
                        (0.26 + 0.075 * f) * w * a.cos(),
                        (0.25 + 0.048 * f) * h * a.sin(),
                    )
            };
            p.add(egui::Shape::line(
                (0..=142).map(|j| point(j as f32 * TAU / 142.)).collect(),
                Stroke::new(1.0_f32, color.gamma_multiply(0.30)),
            ));
            let a = t * (0.22 - f * 0.026) + f * 2.35;
            for j in 0..24 {
                let b = a - j as f32 * 0.016;
                p.line_segment(
                    [point(b), point(b - 0.016)],
                    Stroke::new(1.6_f32, color.gamma_multiply((24 - j) as f32 / 26.)),
                );
            }
            p.circle_filled(point(a), 9., color.gamma_multiply(0.14));
            p.circle_filled(point(a), 4., color);
        }
        for y in [-0.21, 0.23] {
            glow(
                c + vec2(0., h * y),
                vec2(w * 0.24, h * 0.12),
                base.gamma_multiply(0.9),
            );
        }
        return;
    }
    glow(sun, vec2(h, h) * 0.20, hue.gamma_multiply(0.72));
    p.circle_filled(sun, h * 0.065, hue);
    for (layer, shade) in [
        palette(0x485474, 0xb6bed5),
        palette(0x2d415d, 0xc3d2e0),
        palette(0x192f44, 0xd3e1ec),
        palette(0x0e2131, 0xe5eff5),
    ]
    .into_iter()
    .enumerate()
    {
        let mut mesh = egui::Mesh::default();
        let f = layer as f32;
        for j in 0..=180u32 {
            let x = j as f32 / 180.;
            let a = x * 12. + f * 2.17 + t * (0.022 + 0.018 * f);
            let ridge = (a.sin() * 0.06
                + (a * 2.7).sin() * 0.027
                + (a * 8.).cos() * 0.009
                + (a * 23.).sin() * 0.005)
                * (0.4 + (x - 0.5).abs());
            let y = 0.83 + f * 0.058 - 0.70 * (x - 0.5).abs() + ridge;
            mesh.colored_vertex(r.min + vec2(x * w, y.min(1.) * h), shade);
            mesh.colored_vertex(r.min + vec2(x * w, h), base);
            let n = j * 2;
            if n >= 2 {
                mesh.add_triangle(n - 2, n - 1, n);
                mesh.add_triangle(n, n - 1, n + 1);
            }
        }
        p.add(egui::Shape::mesh(mesh));
    }
}

#[derive(Default)]
pub(super) struct Home {
    pub(super) enabled: bool,
    pub(super) visible: bool,
    resume: bool,
    time: f32,
    paused: bool,
    demo: Option<Demo>,
    search: String,
    confirm: Option<usize>,
    confirm_method: Option<Method>,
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

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Method {
    Profile(Mode),
    #[cfg(windows)]
    Flux(bool),
}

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

fn local(ru: &'static str, en: &'static str) -> &'static str {
    if ENGLISH.get() {
        en
    } else {
        ru
    }
}

impl Desktop {
    fn available_methods(&self, index: usize) -> Vec<Method> {
        let profiles = &self.client.profiles;
        let Some(profile) = profiles.entries.get(index) else {
            return Vec::new();
        };
        let mut choices = Vec::new();
        let owner = openflux::profile_owner(profiles, index);
        if matches!(profile.mode, Mode::SystemVpn | Mode::Socks5) || owner.is_some() {
            choices.extend([
                Method::Profile(Mode::SystemVpn),
                Method::Profile(Mode::Socks5),
            ]);
        }
        for mode in [Mode::Awg, Mode::Vless] {
            if profile.mode == mode || profile.methods.iter().any(|m| m.mode == mode) {
                choices.push(Method::Profile(mode));
            }
        }
        #[cfg(windows)]
        if owner.is_some_and(|o| {
            self.openflux
                .target(&self.client, &profiles.at(o).connection.server)
                .is_some()
        }) {
            choices.extend([Method::Flux(false), Method::Flux(true)]);
        }
        choices
    }

    pub(super) fn preferred_method(&self, index: usize) -> Method {
        let p = &self.client.profiles.entries[index];
        let native = Method::Profile(p.mode);
        let method = match p.preferred {
            Some(PreferredMethod::LinkedSsh { socks }) => {
                Method::Profile(if socks { Mode::Socks5 } else { Mode::SystemVpn })
            }
            #[cfg(windows)]
            Some(PreferredMethod::OpenFlux { socks }) => Method::Flux(socks),
            _ => return native,
        };
        if self.available_methods(index).contains(&method) {
            method
        } else {
            native
        }
    }

    pub(super) fn restore_method(&mut self, index: usize) {
        let profiles = &self.client.profiles;
        let method = self.preferred_method(index);
        self.server_ssh_socks = method == Method::Profile(Mode::Socks5);
        #[cfg(windows)]
        {
            self.openflux.socks = matches!(method, Method::Flux(true));
        }
        self.server_view = openflux::profile_owner(profiles, index).and_then(|owner| {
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
        if self.client.profiles.entries[index].preferred == Some(preferred) {
            return;
        }
        let mut updated = self.client.profiles.clone();
        updated.entries[index].preferred = Some(preferred);
        match self.client.store(updated) {
            Ok(()) => self.client.draft.preferred = Some(preferred),
            Err(error) => {
                self.restore_method(index);
                self.client.report(Err(error), None);
            }
        }
    }

    fn apply_home_method(&mut self, index: usize, method: Method) -> Result<(), String> {
        let unavailable = local(
            "Протокол недоступен для этого профиля",
            "Protocol unavailable for this profile",
        );
        if !self.available_methods(index).contains(&method)
            || !self.client.can_edit_profile(index)
            || self.client.tunnel.is_some()
        {
            return Err(unavailable.into());
        }
        if self.client.dirty() {
            return Err("Save or discard your changes before switching profiles.".into());
        }
        let mut profiles = self.client.profiles.clone();
        profiles.selected = Some(index);
        let mut preferred = PreferredMethod::Native;
        match method {
            Method::Profile(mode @ (Mode::SystemVpn | Mode::Socks5)) => {
                if matches!(profiles.entries[index].mode, Mode::SystemVpn | Mode::Socks5) {
                    profiles.entries[index].mode = mode;
                } else {
                    let owner = openflux::profile_owner(&profiles, index).ok_or(unavailable)?;
                    if owner >= profiles.entries.len() {
                        profiles.activate_login(index, owner - profiles.entries.len());
                        profiles.entries[index].mode = mode;
                    } else {
                        preferred = PreferredMethod::LinkedSsh {
                            socks: mode == Mode::Socks5,
                        };
                    }
                }
            }
            Method::Profile(mode) => {
                if profiles.entries[index].mode != mode {
                    let slot = profiles.entries[index]
                        .methods
                        .iter()
                        .position(|m| m.mode == mode)
                        .ok_or(unavailable)?;
                    profiles.activate_method(index, slot);
                }
            }
            #[cfg(windows)]
            Method::Flux(socks) => {
                preferred = PreferredMethod::OpenFlux { socks };
            }
        }
        profiles.entries[index].preferred = Some(preferred);
        self.client.store(profiles)?;
        self.client.load_selection();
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

    pub(super) fn back_to_home(&mut self, ui: &mut Ui) {
        let (r, b) = toolbar_button(ui, "Назад");
        paint_action_icon(ui, r.center(), "Назад", text_color());
        if b.on_hover_text(local("На главный экран", "Home")).clicked() {
            self.discard_routing();
            self.home.resume = false;
            self.home.visible = true;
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
        let owner = openflux::profile_owner(profiles, i);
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
        let center = rect.center();
        let p = ui.painter().clone();
        let moving = motion_enabled(ui.ctx());
        if moving && !self.home.paused && self.new_profile_editor.is_none() {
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
        let radius = (rect.height() * 0.13).clamp(73., 88.);
        scenery(&p, rect, self.appearance.scene, time, radius, hue, active);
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
            self.tools.page = 0;
            self.profile_tab = ProfileTab::Connection;
            ui.ctx().request_repaint();
        }
        let route = self.home_route();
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
        let status_pos = center - vec2(0., radius + 50.);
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
            time,
            over,
            ready,
            pending || busy,
            empty,
            button,
        );
        let picker = ui.id().with("quick-profiles");
        let protocols = ui.id().with("quick-methods");
        let was_open = ui.memory(|m| m.is_popup_open(picker) || m.is_popup_open(protocols));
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
            let point = center + vec2(0., radius + 59.);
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
            self.quick_profiles(
                ui,
                picker,
                point - vec2(92., 0.),
                &name,
                method,
                current,
                enabled,
            );
            self.quick_methods(
                ui,
                protocols,
                point + vec2(108., 0.),
                method,
                current,
                &options,
                enabled,
            );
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
        if can_demo {
            let area =
                Rect::from_center_size(rect.center_bottom() - vec2(0., 36.), vec2(112., 40.));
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
        if moving {
            let pause = rect.right_bottom() - vec2(42., 36.);
            let title = if self.home.paused {
                tr("Продолжить")
            } else {
                tr("Пауза")
            };
            let response = hit(ui, pause, 36., "pause", title);
            paint_action_icon(
                ui,
                pause,
                title,
                if response.hovered() {
                    text_color()
                } else {
                    muted()
                },
            );
            if response.on_hover_text(title).clicked() {
                self.home.paused = !self.home.paused;
            }
        }
        Rect::from_min_max(logo.right_center() + vec2(8., -27.), gear + vec2(-28., 27.))
    }

    fn quick_button(
        &mut self,
        ui: &mut Ui,
        id: egui::Id,
        point: egui::Pos2,
        width: f32,
        caption: &str,
        value: &str,
        enabled: bool,
    ) -> Option<Response> {
        let rect = Rect::from_center_size(point, vec2(width, 54.));
        let mut button = ui.interact(
            rect,
            id.with("button"),
            if enabled {
                Sense::click()
            } else {
                Sense::hover()
            },
        );
        button.widget_info(|| {
            egui::WidgetInfo::labeled(
                egui::WidgetType::ComboBox,
                enabled,
                format!("{caption} · {value}"),
            )
        });
        if enabled {
            button = button.on_hover_cursor(egui::CursorIcon::PointingHand);
        }
        if button.clicked() {
            self.home.search.clear();
            self.home.confirm = None;
            self.home.confirm_method = None;
            ui.memory_mut(|m| m.toggle_popup(id));
        }
        let open = ui.memory(|m| m.is_popup_open(id));
        if open && (!enabled || !self.home.visible || self.new_profile_editor.is_some()) {
            ui.memory_mut(|m| m.close_popup());
            return None;
        }
        let k = animated_flag(ui, id.with("arrow"), open, 0.16);
        let hover = animated_flag(
            ui,
            id.with("hover"),
            enabled && (open || button.hovered() || button.has_focus()),
            0.14,
        );
        let p = ui.painter();
        p.rect(
            rect,
            14,
            mix(rail(), row(), hover),
            Stroke::new(1.0_f32, mix(border(), muted(), hover)),
            StrokeKind::Inside,
        );
        let title = compact_name(
            p,
            value,
            rect.width() - if enabled { 44. } else { 24. },
            14.,
        );
        let origin = rect.left_center() + vec2(13., 0.);
        p.text(
            origin - vec2(0., 10.),
            Align2::LEFT_CENTER,
            caption,
            FontId::proportional(12.),
            muted(),
        );
        p.text(
            origin + vec2(0., 10.),
            Align2::LEFT_CENTER,
            title,
            FontId::proportional(14.),
            text_color(),
        );
        if enabled {
            paint_menu_arrow(ui, rect.shrink(8.), 1. - k);
        }
        if !open {
            return None;
        }
        button.rect = Rect::from_center_size(
            pos2(ui.available_rect_before_wrap().center().x, point.y - 7.),
            vec2(332., 54.),
        );
        Some(button)
    }
    fn quick_methods(
        &mut self,
        ui: &mut Ui,
        id: egui::Id,
        point: egui::Pos2,
        method: &str,
        current: Option<usize>,
        options: &[Method],
        enabled: bool,
    ) {
        let Some(button) = self.quick_button(
            ui,
            id,
            point,
            176.,
            local("Протокол", "Protocol"),
            method,
            enabled && options.iter().any(|m| m.label() != method),
        ) else {
            return;
        };
        let Some(index) = current else { return };
        let connected = self.client.tunnel.is_some();
        let mut chosen = None;
        egui::popup::popup_above_or_below_widget(
            ui,
            id,
            &button,
            egui::AboveOrBelow::Above,
            egui::popup::PopupCloseBehavior::CloseOnClickOutside,
            |ui| {
                ui.spacing_mut().item_spacing.y = 5.;
                if let Some(next) = self
                    .home
                    .confirm_method
                    .filter(|m| connected && options.contains(m))
                {
                    ui.strong(local("Сменить протокол?", "Switch protocol?"));
                    ui.label(format!("{method} → {}", next.label()));
                    ui.colored_label(
                        muted(),
                        local(
                            "Текущий туннель отключится.",
                            "The current tunnel will disconnect.",
                        ),
                    );
                    action_row(ui, |ui| {
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if compact_pill(ui, local("Переключить", "Switch"), 140., true)
                                .clicked()
                            {
                                chosen = Some(next);
                            }
                            if compact_pill(ui, "Отмена", 106., false).clicked() {
                                self.home.confirm_method = None;
                            }
                        });
                    });
                    return;
                }
                for &option in options {
                    let selected = option.label() == method;
                    let (r, response, hover) =
                        control(ui, vec2(ui.available_width(), 40.), option.label());
                    let p = ui.painter();
                    p.rect_filled(
                        r,
                        9,
                        mix(if selected { hover_color() } else { rail() }, row(), hover),
                    );
                    p.text(
                        r.left_center() + vec2(12., 0.),
                        Align2::LEFT_CENTER,
                        option.label(),
                        FontId::proportional(14.),
                        text_color(),
                    );
                    if selected {
                        paint_action_icon(ui, r.right_center() - vec2(20., 0.), "Готово", accent());
                    }
                    if response.clicked() {
                        if selected {
                            ui.memory_mut(|m| m.close_popup());
                        } else if connected {
                            self.home.confirm_method = Some(option);
                        } else {
                            chosen = Some(option);
                        }
                    }
                }
            },
        );
        if let Some(next) = chosen {
            ui.memory_mut(|m| m.close_popup());
            self.home.confirm_method = None;
            if connected {
                if self.client.dirty() || self.client.directory.is_err() {
                    self.client.report(
                        Err(local(
                            "Проверьте настройки профиля перед переключением.",
                            "Check profile settings before switching.",
                        )
                        .into()),
                        None,
                    );
                    return;
                }
                self.request_switch(index, None);
                if self.pending_switch.is_some() {
                    self.home.pending_method = Some(next);
                }
            } else if let Err(error) = self.apply_home_method(index, next) {
                self.client.report(Err(error), None);
            }
        }
    }

    fn quick_profiles(
        &mut self,
        ui: &mut Ui,
        id: egui::Id,
        point: egui::Pos2,
        name: &str,
        method: &str,
        current: Option<usize>,
        enabled: bool,
    ) {
        let Some(button) = self.quick_button(ui, id, point, 208., tr("Профиль"), name, enabled)
        else {
            return;
        };
        let mut chosen = None;
        let mut add = false;
        let entries = &self.client.profiles.entries;
        let labels: Vec<_> = (0..entries.len())
            .map(|i| self.preferred_method(i).label())
            .collect();
        let connected = self.client.tunnel.is_some();
        egui::popup::popup_above_or_below_widget(
            ui,
            id,
            &button,
            egui::AboveOrBelow::Above,
            egui::popup::PopupCloseBehavior::CloseOnClickOutside,
            |ui| {
                ui.spacing_mut().item_spacing.y = 5.;
                if let Some(i) = self
                    .home
                    .confirm
                    .filter(|&i| connected && i < entries.len())
                {
                    ui.strong(local("Сменить подключение?", "Switch connection?"));
                    ui.label(format!(
                        "{} → {}",
                        short_name(ui.painter(), name, 130.),
                        short_name(ui.painter(), &entries[i].name, 130.)
                    ));
                    ui.colored_label(
                        muted(),
                        local(
                            "Текущий туннель отключится.",
                            "The current tunnel will disconnect.",
                        ),
                    );
                    action_row(ui, |ui| {
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if compact_pill(ui, local("Переключить", "Switch"), 140., true)
                                .clicked()
                            {
                                chosen = Some(i);
                            }
                            if compact_pill(ui, "Отмена", 106., false).clicked() {
                                self.home.confirm = None;
                            }
                        });
                    });
                    return;
                }
                if entries.len() > 5 {
                    text_input(
                        ui,
                        egui::TextEdit::singleline(&mut self.home.search)
                            .hint_text(tr("Поиск профилей"))
                            .font(FontId::proportional(13.)),
                    );
                }
                let query = self.home.search.trim().to_lowercase();
                egui::ScrollArea::vertical()
                    .id_salt("quick-list")
                    .max_height(if entries.len() > 5 { 180. } else { 218. })
                    .auto_shrink([false, entries.len() <= 5])
                    .show(ui, |ui| {
                        let mut found = false;
                        for (i, item) in entries.iter().enumerate() {
                            if !query.is_empty()
                                && !item.name.to_lowercase().contains(&query)
                                && !item.connection.server.to_lowercase().contains(&query)
                            {
                                continue;
                            }
                            found = true;
                            let selected = current == Some(i);
                            let (row_rect, response, hover) =
                                control(ui, vec2(ui.available_width(), 48.), &item.name);
                            let p = ui.painter();
                            p.rect_filled(
                                row_rect,
                                9,
                                mix(if selected { hover_color() } else { rail() }, row(), hover),
                            );
                            let origin = row_rect.left_center() + vec2(12., 0.);
                            let title = short_name(p, &item.name, row_rect.width() - 54.);
                            p.text(
                                origin - vec2(0., 9.),
                                Align2::LEFT_CENTER,
                                title,
                                FontId::proportional(14.),
                                text_color(),
                            );
                            p.text(
                                origin + vec2(0., 10.),
                                Align2::LEFT_CENTER,
                                if selected { method } else { labels[i] },
                                FontId::proportional(12.),
                                muted(),
                            );
                            if selected {
                                paint_action_icon(
                                    ui,
                                    row_rect.right_center() - vec2(20., 0.),
                                    "Готово",
                                    accent(),
                                );
                            }
                            if response
                                .on_hover_text(format!(
                                    "{} · {}",
                                    item.name, item.connection.server
                                ))
                                .clicked()
                            {
                                if selected {
                                    ui.memory_mut(|m| m.close_popup());
                                } else if connected {
                                    self.home.confirm = Some(i);
                                } else {
                                    chosen = Some(i);
                                }
                            }
                        }
                        if !found {
                            ui.colored_label(muted(), tr("Профили не найдены"));
                        }
                    });
                if self.client.directory.is_ok() && self.home.demo.is_none() {
                    divider(ui);
                    add = compact_pill(ui, "Новый профиль", ui.available_width(), false).clicked();
                }
            },
        );
        if chosen.is_some() || add {
            ui.memory_mut(|m| m.close_popup());
            self.home.confirm = None;
            self.home.search.clear();
            if let Some(i) = chosen {
                if let Err(e) = self.client.select(Some(i)) {
                    self.client.report(Err(e), None);
                    return;
                }
                self.home.resume = false;
                self.discard_routing();
                if self.client.profiles.entries[i].preferred.is_none() {
                    self.remember_method(i, PreferredMethod::Native);
                }
                self.restore_method(i);
                self.profile_search.clear();
                self.profile_tab = ProfileTab::Connection;
                if connected {
                    self.request_switch(i, None);
                    if self.pending_switch.is_some() {
                        self.home.pending_method = Some(self.preferred_method(i));
                    }
                }
            } else {
                self.new_profile();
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
mod tests {
    use super::*;
    fn click(ctx: &egui::Context, d: &mut Desktop, pos: egui::Pos2) {
        for pressed in [None, Some(true), Some(false)] {
            let mut input = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(700., 520.))),
                ..Default::default()
            };
            input.events.push(egui::Event::PointerMoved(pos));
            if let Some(pressed) = pressed {
                input.events.push(egui::Event::PointerButton {
                    pos,
                    pressed,
                    button: egui::PointerButton::Primary,
                    modifiers: Default::default(),
                });
            }
            let _ = ctx.run(input, |ctx| d.paint(ctx));
        }
    }

    #[test]
    fn protocol_menu_applies_ssh_mode_without_connecting() {
        let ctx = egui::Context::default();
        let mut d = super::super::tests::layout_fixture(&ctx);
        let dir = tempfile::tempdir().unwrap();
        d.client.directory = Ok(dir.path().into());
        d.animate_connection = false;
        d.start_home();
        assert_eq!(d.available_methods(0).len(), 2);
        assert!(d.apply_home_method(0, Method::Profile(Mode::Awg)).is_err());
        click(&ctx, &mut d, pos2(458., 392.));
        let draw = |d: &mut Desktop| {
            ctx.run(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(700., 520.))),
                    ..Default::default()
                },
                |ctx| d.paint(ctx),
            )
        };
        draw(&mut d);
        let frame = draw(&mut d);
        let socks = frame
            .shapes
            .iter()
            .find_map(|s| match &s.shape {
                egui::Shape::Text(t) if t.galley.job.text == "SSH · SOCKS5" => {
                    Some(t.pos + t.galley.size() * 0.5)
                }
                _ => None,
            })
            .expect("SOCKS5 option");
        click(&ctx, &mut d, socks);
        assert!(d.client.draft.mode == Mode::Socks5);
        assert!(d.client.tunnel.is_none() && d.pending_switch.is_none());
        assert!(!ctx.memory(|m| m.any_popup_open()));
    }

    #[test]
    fn home_methods_keep_one_profile_and_owner() {
        let ctx = egui::Context::default();
        let mut d = super::super::tests::layout_fixture(&ctx);
        let dir = tempfile::tempdir().unwrap();
        d.client.directory = Ok(dir.path().into());
        let mut owner = d.client.draft.clone();
        owner.connection.user = "root".into();
        owner.authentication = Authentication::Key;
        owner.openflux_host = Some(owner.connection.server.clone());
        owner.openflux_secret = Some(vec![0]);
        for mode in [Mode::Awg, Mode::Vless] {
            let mut item = d.client.draft.clone();
            item.mode = mode;
            item.managed_host = Some(owner.connection.server.clone());
            owner.methods.push(item);
        }
        d.client.profiles.entries[0] = owner;
        d.client.load_selection();
        d.start_home();
        for mode in [Mode::Awg, Mode::Vless, Mode::Socks5, Mode::SystemVpn] {
            d.apply_home_method(0, Method::Profile(mode)).unwrap();
            assert!(d.client.draft.mode == mode);
            assert_eq!(d.client.profiles.entries.len(), 1);
            assert!(d.client.tunnel.is_none());
            #[cfg(windows)]
            {
                d.apply_home_method(0, Method::Flux(true)).unwrap();
                assert!(matches!(d.home_route(), Route::Flux(_, true)));
            }
        }
    }

    #[cfg(windows)]
    #[test]
    fn protocol_choice_survives_reload_per_server() {
        let ctx = egui::Context::default();
        let dir = tempfile::tempdir().unwrap();
        let mut d = super::super::tests::layout_fixture(&ctx);
        d.client.directory = Ok(dir.path().into());
        let mut owner = d.client.draft.clone();
        owner.connection.user = "root".into();
        owner.authentication = Authentication::Key;
        owner.openflux_host = Some(owner.connection.server.clone());
        owner.openflux_secret = Some(vec![0]);
        let mut awg = d.client.draft.clone();
        awg.mode = Mode::Awg;
        awg.managed_host = Some(owner.connection.server.clone());
        owner.methods.push(awg);
        let mut other = d.client.draft.clone();
        other.connection.server = "second.example.org".into();
        d.client.profiles.entries = vec![owner, other];
        d.client.load_selection();
        d.apply_home_method(0, Method::Profile(Mode::Awg)).unwrap();
        d.apply_home_method(0, Method::Flux(true)).unwrap();
        d.apply_home_method(1, Method::Profile(Mode::Socks5))
            .unwrap();
        let mut reopened = super::super::tests::layout_fixture(&ctx);
        reopened.client.directory = Ok(dir.path().into());
        reopened.client.profiles = crate::Profiles::load(dir.path()).unwrap();
        reopened.client.load_selection();
        reopened.appearance.last_openflux = Some((
            d.client.profiles.entries[0].managed_host.clone().unwrap(),
            false,
        ));
        reopened.start_home();
        assert!(matches!(reopened.home_route(), Route::Native(1)));
        assert!(reopened.client.draft.mode == Mode::Socks5);
        reopened.client.select(Some(0)).unwrap();
        reopened.restore_method(0);
        assert!(matches!(reopened.home_route(), Route::Flux(_, true)));
        reopened.start_home();
        assert!(matches!(reopened.home_route(), Route::Flux(_, true)));
        reopened
            .apply_home_method(0, Method::Profile(Mode::Awg))
            .unwrap();
        reopened.client.profiles = crate::Profiles::load(dir.path()).unwrap();
        reopened.start_home();
        assert!(matches!(reopened.home_route(), Route::Native(0)));
        assert!(reopened.client.tunnel.is_none());
    }

    #[test]
    fn quick_choice_selects_without_connecting() {
        let ctx = egui::Context::default();
        let mut d = super::super::tests::layout_fixture(&ctx);
        let dir = tempfile::tempdir().unwrap();
        d.client.directory = Ok(dir.path().into());
        d.animate_connection = false;
        let mut other = d.client.draft.clone();
        other.name = "Other".into();
        other.connection.server = "other.example.org".into();
        d.client.profiles.entries.push(other);
        for i in 0..6 {
            let mut item = d.client.draft.clone();
            item.name = format!("Profile {i}");
            d.client.profiles.entries.push(item);
        }
        d.start_home();
        let draw = |d: &mut Desktop| {
            ctx.run(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(700., 520.))),
                    ..Default::default()
                },
                |ctx| d.paint(ctx),
            )
        };
        let picker = pos2(350., 392.);
        click(&ctx, &mut d, picker);
        draw(&mut d);
        let search_pos = |frame: &egui::FullOutput| {
            frame
                .shapes
                .iter()
                .find_map(|s| match &s.shape {
                    egui::Shape::Text(t) if t.galley.job.text == "Поиск профилей" => {
                        Some(t.pos.y)
                    }
                    _ => None,
                })
                .expect("search visible")
        };
        let before = search_pos(&draw(&mut d));
        d.home.search = "OTHER.example".into();
        draw(&mut d);
        let frame = draw(&mut d);
        let other = frame
            .shapes
            .iter()
            .find_map(|s| match &s.shape {
                egui::Shape::Text(t) if t.galley.job.text == "Other" => {
                    Some(t.pos + t.galley.size() * 0.5)
                }
                _ => None,
            })
            .expect("second profile");
        d.home.search.clear();
        draw(&mut d);
        assert_eq!(before, search_pos(&draw(&mut d)));
        d.home.search = "OTHER.example".into();
        draw(&mut d);
        click(&ctx, &mut d, other);
        assert_eq!(d.client.profiles.selected, Some(1));
        assert!(matches!(d.home_route(), Route::Native(1)));
        assert!(d.client.tunnel.is_none() && d.client.notices.is_empty() && d.toasts.is_empty());
        click(&ctx, &mut d, picker);
        draw(&mut d);
        click(&ctx, &mut d, pos2(80., 160.));
        assert!(!ctx.memory(|m| m.any_popup_open()));
        assert_eq!(d.client.profiles.selected, Some(1));
    }

    #[test]
    fn demo_never_runs_profile_actions() {
        let ctx = egui::Context::default();
        let mut d = super::super::tests::layout_fixture(&ctx);
        d.start_home();
        let demo = pos2(350., 484.);
        let power = pos2(350., 260.);
        click(&ctx, &mut d, demo);
        assert!(matches!(d.home.demo, Some(Demo::Connecting(_))));
        d.home.demo = Some(Demo::Connecting(-5.));
        click(&ctx, &mut d, power);
        assert!(matches!(d.home.demo, Some(Demo::Disconnecting(_))));
        d.home.demo = Some(Demo::Disconnecting(-5.));
        click(&ctx, &mut d, power);
        assert!(matches!(d.home.demo, Some(Demo::Connecting(_))));
        click(&ctx, &mut d, demo);
        assert!(d.home.demo.is_none());
        assert!(d.client.tunnel.is_none() && d.client.notices.is_empty() && d.toasts.is_empty());
    }

    #[test]
    fn home_first_run_opens_profile_creator() {
        let ctx = egui::Context::default();
        let mut d = super::super::tests::layout_fixture(&ctx);
        d.client.profiles = Default::default();
        d.client.load_selection();
        d.client.editing = false;
        d.start_home();
        click(&ctx, &mut d, pos2(350., 260.));
        assert!(d.new_profile_editor.is_some());
        assert!(d.client.tunnel.is_none());
    }

    #[test]
    fn home_uses_last_then_explicit_selection_without_autoconnect() {
        let ctx = egui::Context::default();
        let mut d = super::super::tests::layout_fixture(&ctx);
        d.animate_connection = false;
        let mut other = d.client.draft.clone();
        other.name = "Other".into();
        d.appearance = Default::default();
        d.appearance.last = Some((other.name.clone(), other.connection.server.clone()));
        d.client.profiles.entries.push(other);
        d.start_home();
        assert!(matches!(d.home_route(), Route::Native(1)));
        click(&ctx, &mut d, pos2(658., 32.));
        assert!(!d.home.visible);
        click(&ctx, &mut d, pos2(42., 31.));
        assert!(d.home.visible);
        assert!(matches!(d.home_route(), Route::Native(0)));
        click(&ctx, &mut d, pos2(100., 31.));
        assert!(d.home.visible);
        let dir = tempfile::tempdir().unwrap();
        d.client.directory = Ok(dir.path().into());
        click(&ctx, &mut d, pos2(42., 31.));
        assert!(!d.home.visible);
        assert_eq!(d.client.profiles.selected, Some(1));
        assert!(d.client.tunnel.is_none());
    }
}
