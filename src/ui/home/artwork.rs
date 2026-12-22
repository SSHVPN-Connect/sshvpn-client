use super::*;
use std::f32::consts::TAU;

pub(super) enum PowerState {
    Empty,
    Offline,
    Busy(f32),
    Online,
}

pub(super) fn power(
    p: &egui::Painter,
    c: egui::Pos2,
    r: f32,
    hue: Color32,
    hover: f32,
    state: PowerState,
    label: &str,
) {
    let online = matches!(state, PowerState::Online);
    let empty = matches!(state, PowerState::Empty);
    let rim = if online {
        hue
    } else {
        mix(border(), muted(), hover * 0.55)
    };
    let ink = if !online {
        text_color()
    } else {
        Color32::from_rgb(28, 46, 16)
    };
    let fill = if !online {
        mix(row(), hover_color(), hover)
    } else {
        mix(accent_fill(), Color32::WHITE, hover * 0.15)
    };
    p.circle_filled(c, r + 10., rail());
    p.circle_stroke(c, r + 10., Stroke::new(1.0_f32, rim));
    p.circle_filled(c, r, fill);
    if let PowerState::Busy(t) = state {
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
pub(in crate::ui) fn scenery(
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
