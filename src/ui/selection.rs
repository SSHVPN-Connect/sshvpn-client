use super::*;
#[derive(Clone)]
struct SelectionMotion {
    from: Rect,
    to: Rect,
    from_weights: Vec<f32>,
    selected: usize,
    started: f64,
}

pub(super) const SELECTION_SECONDS: f64 = 0.52;

pub(super) fn selection_progress(elapsed: f64) -> f32 {
    // Match the HTML's cubic-bezier(.4, 0, .2, 1).
    let x = (elapsed / SELECTION_SECONDS).clamp(0.0, 1.0) as f32;
    if x == 0.0 || x == 1.0 {
        return x;
    }
    let (mut low, mut high) = (0.0, 1.0);
    for _ in 0..12 {
        let t = (low + high) * 0.5;
        let u = 1.0 - t;
        let curve = 1.2 * u * u * t + 0.6 * u * t * t + t * t * t;
        if curve < x {
            low = t;
        } else {
            high = t;
        }
    }
    let t = (low + high) * 0.5;
    t * t * (3.0 - 2.0 * t)
}

impl SelectionMotion {
    fn at(&self, time: f64) -> (Rect, Vec<f32>) {
        let progress = selection_progress(time - self.started);
        let point = |a: egui::Pos2, b: egui::Pos2| a + (b - a) * progress;
        let rect = Rect::from_min_max(
            point(self.from.min, self.to.min),
            point(self.from.max, self.to.max),
        );
        let weights = self
            .from_weights
            .iter()
            .enumerate()
            .map(|(index, &from)| egui::lerp(from..=f32::from(index == self.selected), progress))
            .collect();
        (rect, weights)
    }
}

pub(super) fn selection_group<T: Copy + PartialEq>(
    ui: &mut Ui,
    id: &str,
    current: T,
    options: &[(T, &str, f32)],
) -> Option<T> {
    let plain = matches!(
        id,
        "auth" | "awg-source" | "vless-source" | "awg-containers"
    );
    let single_row = id == "auth";
    let size = if id == "profile-tabs" { 13.0 } else { 12.0 };
    let id = ui.id().with(id);
    let mut value = None;
    let draw = |ui: &mut Ui| {
        let mut controls = Vec::with_capacity(options.len());
        for &(option, label, width) in options {
            let (rect, response, hover) =
                control(ui, vec2(width, if plain { 32. } else { 36. }), label);
            if response.clicked() && current != option {
                value = Some(option);
            }
            controls.push((rect, label, hover));
        }
        let selected = options
            .iter()
            .position(|(option, _, _)| *option == value.unwrap_or(current));
        let weights = |selected| {
            controls
                .iter()
                .enumerate()
                .map(|(i, _)| f32::from(Some(i) == selected))
                .collect::<Vec<_>>()
        };
        let (highlight, emphasis) = if let Some(selected) = selected {
            let target = controls[selected].0;
            if windows_allows_motion() {
                let time = ui.input(|input| input.time);
                let previous = ui.ctx().data(|data| data.get_temp::<SelectionMotion>(id));
                let mut motion = previous
                    .filter(|old| old.from_weights.len() == controls.len())
                    .unwrap_or_else(|| SelectionMotion {
                        from: target,
                        to: target,
                        from_weights: weights(Some(selected)),
                        selected,
                        started: time - SELECTION_SECONDS,
                    });
                if motion.selected != selected {
                    let (from, from_weights) = motion.at(time);
                    motion = SelectionMotion {
                        from,
                        to: target,
                        from_weights,
                        selected,
                        started: time,
                    };
                } else if motion.to != target {
                    // Layout alone (resize or language change) must not trigger a selection animation.
                    motion = SelectionMotion {
                        from: target,
                        to: target,
                        from_weights: weights(Some(selected)),
                        selected,
                        started: time - SELECTION_SECONDS,
                    };
                }
                let frame = if time - motion.started < SELECTION_SECONDS {
                    ui.ctx().request_repaint_after(Duration::from_millis(16));
                    motion.at(time)
                } else {
                    (target, weights(Some(selected)))
                };
                ui.ctx().data_mut(|data| data.insert_temp(id, motion));
                (Some(frame.0), frame.1)
            } else {
                (Some(target), weights(Some(selected)))
            }
        } else {
            (None, weights(None))
        };
        if let Some(rect) = highlight {
            ui.painter().rect(
                rect,
                8,
                hover_color(),
                Stroke::new(1.0_f32, border()),
                StrokeKind::Inside,
            );
        }
        for ((rect, label, hover), emphasis) in controls.into_iter().zip(emphasis) {
            let color = mix(muted(), text_color(), emphasis.max(hover * 0.5));
            if plain {
                let font = FontId::proportional(size);
                if emphasis > 0.0 {
                    ui.painter().text(
                        rect.center() + vec2(0.35, 0.0),
                        Align2::CENTER_CENTER,
                        tr(label),
                        font.clone(),
                        color.gamma_multiply(emphasis * 0.40),
                    );
                }
                ui.painter()
                    .text(rect.center(), Align2::CENTER_CENTER, tr(label), font, color);
            } else {
                paint_selection_label(ui, rect, label, color, emphasis, size);
            }
        }
    };
    if single_row {
        ui.horizontal(draw);
    } else {
        ui.horizontal_wrapped(draw);
    }

    value
}

pub(super) fn segments(ui: &mut Ui, mode: &mut Mode, enabled: bool) {
    let padding = egui::Margin {
        left: 3,
        right: 3,
        top: 4,
        bottom: 4,
    };
    surface(rail(), 9, 3).inner_margin(padding).show(ui, |ui| {
        let selection = ui.add_enabled_ui(enabled, |ui| {
            ui.spacing_mut().item_spacing.x = 5.0;
            selection_group(
                ui,
                "tunnel-mode",
                *mode,
                &[
                    (Mode::SystemVpn, Mode::SystemVpn.label(), 101.0),
                    (Mode::Socks5, Mode::Socks5.label(), 84.0),
                ],
            )
        });
        if let Some(value) = selection.inner {
            *mode = value;
        }
    });
}
