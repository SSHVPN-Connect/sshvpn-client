use super::*;
#[derive(Clone)]
struct SelectionMotion {
    from: Rect,
    to: Rect,
    from_weights: Vec<f32>,
    selected: usize,
    started: f64,
    steps: usize,
    last_pass: u64,
}

pub(super) const SELECTION_SECONDS: f64 = 0.26;

pub(super) fn selection_progress(elapsed: f64, steps: usize) -> f32 {
    let x = (elapsed / SELECTION_SECONDS).clamp(0.0, 1.0) as f32;
    if steps > 1 {
        // Equal time for intermediate screens, with gentle acceleration at each end.
        const RAMP: f32 = 0.2;
        let edge = x.min(1. - x);
        let distance = if edge < RAMP {
            edge * edge / (2. * RAMP)
        } else {
            edge - RAMP * 0.5
        };
        let fraction = distance / (1. - RAMP);
        return if x < 0.5 { fraction } else { 1. - fraction };
    }
    // Match the HTML's cubic-bezier(.4, 0, .2, 1).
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
        let progress = selection_progress(time - self.started, self.steps);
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
    let plain = (id == "server-technology" && ui.available_width() < 340.)
        || matches!(
            id,
            "auth" | "awg-source" | "vless-source" | "awg-containers" | "profile-source"
        );
    let through = matches!(id, "server-technology" | "profile-tabs" | "tools-mode");
    let single_row = id == "auth";
    let inline = id == "setup-method" && ui.layout().main_dir == egui::Direction::LeftToRight;
    let size = if id == "profile-tabs" { 13.0 } else { 12.0 };
    // Distinct sets of choices can occupy the same slot (e.g. import vs server).
    let id = options
        .iter()
        .fold(ui.id().with(id), |key, (_, label, _)| key.with(label));
    let mut value = None;
    let draw = |ui: &mut Ui| {
        let mut controls = Vec::with_capacity(options.len());
        let focus = ui.data_mut(|d| d.remove_temp::<usize>(id.with("focus")));
        for &(option, label, width) in options {
            let (rect, response, hover) =
                control(ui, vec2(width, if plain { 32. } else { 36. }), label);
            if focus == Some(controls.len()) {
                response.request_focus();
            }
            response.widget_info(|| {
                egui::WidgetInfo::selected(
                    egui::WidgetType::SelectableLabel,
                    ui.is_enabled(),
                    current == option,
                    tr(label),
                )
            });
            if response.has_focus() && ui.is_enabled() {
                let delta = ui.input_mut(|input| {
                    if input.consume_key(egui::Modifiers::NONE, egui::Key::ArrowRight) {
                        1
                    } else if input.consume_key(egui::Modifiers::NONE, egui::Key::ArrowLeft) {
                        options.len() - 1
                    } else {
                        0
                    }
                });
                if delta != 0 {
                    let index = (controls.len() + delta) % options.len();
                    value = Some(options[index].0);
                    ui.data_mut(|d| d.insert_temp(id.with("focus"), index));
                    ui.ctx().request_repaint();
                }
            }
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
        // A parent can replace the selected tab without any input in this group.
        // Only a click or an arrow key here starts a transition.
        let pass = ui.ctx().cumulative_pass_nr();
        let time = ui.input(|input| input.time);
        let previous = ui.data(|data| data.get_temp::<SelectionMotion>(id));
        let current_index = options.iter().position(|(option, _, _)| *option == current);
        let mut highlight = selected.map(|index| controls[index].0);
        let mut emphasis = weights(selected);
        if let (Some(source), Some(target)) = (current_index, selected) {
            let previous = previous.filter(|old| {
                old.last_pass + 1 == pass
                    && old.selected == source
                    && old.to == controls[source].0
                    && time - old.started < SELECTION_SECONDS
            });
            let motion = if source != target {
                let (from, from_weights) = previous
                    .map(|old| old.at(time))
                    .unwrap_or_else(|| (controls[source].0, weights(Some(source))));
                Some(SelectionMotion {
                    from,
                    to: controls[target].0,
                    from_weights,
                    selected: target,
                    started: time,
                    steps: if through { target.abs_diff(source) } else { 1 },
                    last_pass: pass,
                })
            } else {
                previous
            };
            if let Some(mut motion) = motion.filter(|_| motion_enabled(ui.ctx())) {
                motion.last_pass = pass;
                let (rect, frame_weights) = motion.at(time);
                highlight = Some(rect);
                emphasis = frame_weights;
                ui.data_mut(|data| data.insert_temp(id, motion));
                ui.ctx().request_repaint_after(Duration::from_millis(16));
            }
        }
        if let Some(rect) = highlight {
            ui.painter().rect(
                rect,
                8,
                hover_color(),
                Stroke::new(1.0_f32, mix(border(), accent(), 0.48)),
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
    if inline {
        let mut draw = draw;
        draw(ui);
    } else if single_row {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_direct_selection_moves_highlight() {
        for group in [
            "profile-tabs",
            "server-technology",
            "tunnel-mode",
            "auth",
            "setup-method",
            "profile-source",
            "tools-mode",
            "server-source",
            "remote",
            "flux-mode",
            "awg-containers",
            "routing",
        ] {
            let ctx = egui::Context::default();
            let draw = |time, current, events| {
                let frame = ctx.run(
                    egui::RawInput {
                        time: Some(time),
                        events,
                        ..Default::default()
                    },
                    |ctx| {
                        egui::CentralPanel::default().show(ctx, |ui| {
                            selection_group(
                                ui,
                                group,
                                current,
                                &[
                                    (0, "Подключение", 126.),
                                    (1, "Пользователи", 132.),
                                    (2, "Маршрутизация", 143.),
                                ],
                            );
                        });
                    },
                );
                frame
                    .shapes
                    .iter()
                    .find_map(|s| match &s.shape {
                        egui::Shape::Rect(r)
                            if r.fill == hover_color() && r.rect.height() <= 36. =>
                        {
                            Some(r.rect)
                        }
                        _ => None,
                    })
                    .expect("selection")
            };
            let first = draw(0., 0, vec![]);
            let users = draw(0.01, 1, vec![]);
            assert!(users.left() > first.right(), "{group}");
            assert_eq!(draw(0.02, 0, vec![]), first, "parent reset in {group}");
            let pos = users.center();
            for pressed in [true, false] {
                draw(
                    if pressed { 0.03 } else { 0.04 },
                    0,
                    vec![
                        egui::Event::PointerMoved(pos),
                        egui::Event::PointerButton {
                            pos,
                            button: egui::PointerButton::Primary,
                            pressed,
                            modifiers: Default::default(),
                        },
                    ],
                );
            }
            let middle = draw(0.24, 1, vec![]);
            assert!(
                middle.left() > first.left() && middle.left() < users.left(),
                "direct click in {group}"
            );
            assert_eq!(draw(0.25, 0, vec![]), first, "interrupt in {group}");
        }
    }
}
