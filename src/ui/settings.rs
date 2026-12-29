use super::*;

pub(super) const PAGE: u8 = 3;
const INTERVALS: [u8; 7] = [1, 3, 5, 10, 15, 30, 60];

#[derive(Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub(super) struct IdleReturn {
    pub enabled: bool,
    pub minutes: u8,
}

impl Default for IdleReturn {
    fn default() -> Self {
        Self {
            enabled: true,
            minutes: 5,
        }
    }
}

impl IdleReturn {
    fn index(self) -> usize {
        INTERVALS
            .iter()
            .position(|&m| m == self.minutes)
            .unwrap_or(2)
    }

    pub(super) fn timeout(self) -> Duration {
        Duration::from_secs(u64::from(INTERVALS[self.index()]) * 60)
    }

    fn show(&mut self, ui: &mut Ui) {
        let title = label("Возврат на главный экран", "Return to home");
        ui.allocate_ui_with_layout(
            vec2(ui.available_width(), 40.),
            Layout::left_to_right(Align::Center),
            |ui| {
                let available = ui.available_width();
                ui.allocate_ui_with_layout(
                    vec2(available - 184., 40.),
                    Layout::top_down(Align::Min),
                    |ui| {
                        ui.spacing_mut().item_spacing.y = 2.;
                        ui.strong(title);
                        ui.label(
                            RichText::new(label("После бездействия", "After inactivity"))
                                .size(12.)
                                .color(muted()),
                        );
                    },
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    setting_switch(ui, title, &mut self.enabled);
                    ui.add_space(4.);
                    ui.allocate_ui_with_layout(
                        vec2(122., 40.),
                        Layout::top_down(Align::Min),
                        |ui| {
                            ui.add_enabled_ui(self.enabled, |ui| {
                                let unit = label("мин", "min");
                                let names = INTERVALS.map(|m| format!("{m} {unit}"));
                                let mut index = self.index();
                                dropdown::list_picker(ui, "idle-minutes", &names, &mut index);
                                self.minutes = INTERVALS[index];
                            });
                        },
                    );
                });
            },
        );
    }
}

const SCENES: [(&str, &str); 9] = [
    ("Маршруты", "Routes"),
    ("Пульс", "Pulse"),
    ("Сетка", "Grid"),
    ("Тоннель", "Tunnel"),
    ("Сигнал", "Signal"),
    ("Рельеф", "Contours"),
    ("Волны", "Waves"),
    ("Орбиты", "Orbits"),
    ("Горы", "Peaks"),
];

pub(super) fn label(ru: &'static str, en: &'static str) -> &'static str {
    if ENGLISH.get() {
        en
    } else {
        ru
    }
}

impl Desktop {
    pub(super) fn settings_entry(&mut self, ui: &mut Ui) {
        let title = label("Настройки", "Settings");
        let (r, response, hover) = control(ui, vec2(ui.available_width(), 40.), title);
        let selected = self.tools.page == PAGE;
        ui.painter().rect_filled(
            r,
            9,
            mix(if selected { row() } else { rail() }, hover_color(), hover),
        );
        let tint = if selected { accent() } else { muted() };
        icons::rotated(
            ui,
            r.left_center() + vec2(16., 0.),
            "Настройки",
            tint,
            0.,
            hover * 0.55,
        );
        ui.painter().text(
            r.left_center() + vec2(32., 0.),
            Align2::LEFT_CENTER,
            title,
            FontId::proportional(14.),
            if selected { accent() } else { text_color() },
        );
        if response.clicked() {
            self.tools.page = PAGE;
        }
    }

    pub(super) fn settings(&mut self, ui: &mut Ui) {
        let compact = ui.available_width() < 540.;
        let width = ui.available_width();
        let mut light = self.appearance.light;
        let mut scene = self.appearance.scene;
        action_row(ui, |ui| {
            ui.heading(
                RichText::new(label("Настройки", "Settings"))
                    .size(20.)
                    .strong(),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let button_width = if compact { 194. } else { 210. };
                if self.update.is_some() {
                    busy_action(ui, button_width, label("Проверяем…", "Checking…"));
                } else if compact_pill(ui, "Проверить обновления", button_width, false).clicked()
                {
                    self.check_for_update(false);
                }
                if let Some((at, ok)) = self.update_feedback {
                    let left = 0.85 - (ui.input(|i| i.time) - at);
                    if left > 0. {
                        let (rect, _) = ui.allocate_exact_size(vec2(16., 20.), Sense::hover());
                        paint_action_icon(
                            ui,
                            rect.center(),
                            if ok { "Готово" } else { "×" },
                            if ok { mint() } else { error_color() },
                        );
                        ui.ctx()
                            .request_repaint_after(Duration::from_secs_f64(left));
                    }
                }
                ui.label(
                    RichText::new(format!("v{}", env!("CARGO_PKG_VERSION")))
                        .monospace()
                        .size(13.)
                        .color(muted()),
                );
            });
        });
        divider(ui);
        let previous = self.appearance.idle_return;
        self.appearance.idle_return.show(ui);
        ui.add_space(4.);
        ui.strong(label("Тема", "Theme"));
        ui.horizontal(|ui| {
            for value in [false, true] {
                let title = if value {
                    label("Светлая", "Light")
                } else {
                    label("Тёмная", "Dark")
                };
                let (r, response) = option(
                    ui,
                    vec2((width - 8.) / 2., if compact { 52. } else { 64. }),
                    title,
                    value == light,
                );
                let sample =
                    Rect::from_center_size(r.left_center() + vec2(43., 0.), vec2(62., 36.));
                let (bg, side, field) = if value {
                    (0xffffff, 0xdee7ed, 0xeef3f7)
                } else {
                    (0x131e29, 0x0b141c, 0x2b3b49)
                };
                let p = ui.painter();
                p.rect(
                    sample,
                    6,
                    palette(bg, bg),
                    Stroke::new(1.0_f32, border()),
                    StrokeKind::Inside,
                );
                p.rect_filled(
                    Rect::from_min_size(sample.min + vec2(2., 2.), vec2(15., 32.)),
                    4,
                    palette(side, side),
                );
                for y in [6., 14., 22.] {
                    p.rect_filled(
                        Rect::from_min_size(sample.min + vec2(21., y), vec2(34., 5.)),
                        2,
                        palette(field, field),
                    );
                }
                p.rect_filled(
                    Rect::from_min_size(sample.min + vec2(5., 7.), vec2(9., 4.)),
                    2,
                    accent_fill(),
                );
                p.text(
                    r.left_center() + vec2(86., 0.),
                    Align2::LEFT_CENTER,
                    title,
                    FontId::proportional(14.),
                    text_color(),
                );
                if response.clicked() {
                    light = value;
                }
            }
        });
        ui.add_space(4.);
        ui.strong(label("Фон главного экрана", "Home background"));
        let size = vec2(
            (width - 16.) / 3.,
            ((ui.ctx().screen_rect().height() - 330.) / 3.).clamp(64., 136.),
        );
        for (row, scenes) in SCENES.chunks(3).enumerate() {
            ui.horizontal(|ui| {
                for (column, &(ru, en)) in scenes.iter().enumerate() {
                    let i = row * 3 + column;
                    let title = label(ru, en);
                    let (r, response) = option(ui, size, title, i == scene);
                    if response.clicked() {
                        scene = i;
                    }
                    if ui.is_rect_visible(r) {
                        let mut preview = r.shrink(5.);
                        preview.max.y -= 24.;
                        let animate = motion_enabled(ui.ctx())
                            && (response.hovered() || response.has_focus());
                        let time = if animate {
                            ui.ctx().request_repaint_after(Duration::from_millis(33));
                            ui.input(|input| input.time) as f32
                        } else {
                            1.
                        };
                        thumbnail(ui, preview, i, time);
                        ui.painter().text(
                            r.left_bottom() + vec2(12., -15.),
                            Align2::LEFT_CENTER,
                            title,
                            FontId::proportional(13.),
                            if i == scene { accent() } else { text_color() },
                        );
                    }
                }
            });
        }
        #[cfg(windows)]
        self.protection_settings(ui);
        if previous != self.appearance.idle_return
            || light != self.appearance.light
            || scene != self.appearance.scene
        {
            self.appearance.scene = scene;
            if self.appearance.light != light {
                self.appearance.light = light;
                Self::apply_appearance(ui.ctx(), &self.appearance);
            }
            self.save_appearance();
            ui.ctx().request_repaint();
        }
    }
}

fn option(ui: &mut Ui, size: egui::Vec2, title: &str, selected: bool) -> (Rect, Response) {
    let (r, response, hover) = control(ui, size, title);
    let edge = if selected || response.has_focus() {
        accent()
    } else {
        mix(border(), muted(), hover)
    };
    ui.painter().rect(
        r,
        12,
        mix(if selected { row() } else { rail() }, hover_color(), hover),
        Stroke::new(1.0_f32, edge),
        StrokeKind::Inside,
    );
    let dot = r.right_bottom() - vec2(17., 15.);
    ui.painter()
        .circle_stroke(dot, 6., Stroke::new(1.1_f32, edge));
    if selected {
        ui.painter().circle_filled(dot, 3.3, accent());
    }
    (r, response)
}

// Draw with the home renderer in its own coordinates, then scale only those shapes.
fn thumbnail(ui: &Ui, area: Rect, i: usize, time: f32) {
    let scale = area.width() / 760.;
    let transform = egui::emath::TSTransform::new(area.center().to_vec2(), scale);
    let mut p = ui.painter().clone();
    p.set_clip_rect(transform.inverse().mul_rect(area.intersect(ui.clip_rect())));
    let layer = ui.layer_id();
    let start = ui.ctx().graphics_mut(|g| g.entry(layer).next_idx());
    let bounds = Rect::from_center_size(egui::Pos2::ZERO, vec2(760., 520.));
    home::scenery(&p, bounds, i, time, 70., accent(), 0.);
    p.circle_filled(bounds.center(), 72., row());
    p.circle_stroke(bounds.center(), 72., Stroke::new(4.0_f32, muted()));
    ui.ctx().graphics_mut(|g| {
        let list = g.entry(layer);
        let end = list.next_idx();
        list.transform_range(start, end, transform);
        // Thin strokes would otherwise shrink to a fraction of a pixel.
        for index in start.0..end.0 {
            list.mutate_shape(egui::layers::ShapeIdx(index), |item| {
                match &mut item.shape {
                    egui::Shape::Circle(circle) if i == 2 => {
                        circle.radius = circle.radius.max(0.78)
                    }
                    egui::Shape::Path(path) if i != 6 => {
                        path.stroke.width = path.stroke.width.max(0.78)
                    }
                    egui::Shape::LineSegment { stroke, .. } => {
                        stroke.width = stroke.width.max(0.75)
                    }
                    _ => {}
                }
            });
        }
    });
    paint_action_icon(ui, area.center(), "Подключить", text_color());
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn legacy_settings_keep_the_five_minute_timeout() {
        let old: Appearance = serde_json::from_str(r#"{"scene":4}"#).unwrap();
        assert!(old.idle_return.enabled);
        assert_eq!(old.idle_return.timeout(), Duration::from_secs(300));
    }

    #[test]
    fn settings_gallery_applies_and_restores_appearance() {
        let ctx = egui::Context::default();
        let mut d = super::super::tests::layout_fixture(&ctx);
        let dir = tempfile::tempdir().unwrap();
        d.client.directory = Ok(dir.path().into());
        d.appearance = Default::default();
        d.animate_connection = false;
        d.start_home();
        d.home.visible = false;
        let draw = |d: &mut Desktop, events| {
            ctx.run(
                egui::RawInput {
                    events,
                    screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(700., 520.))),
                    ..Default::default()
                },
                |ctx| d.paint(ctx),
            )
        };
        let center = |frame: &egui::FullOutput, label: &str| {
            frame.shapes.iter().find_map(|s| match &s.shape {
                egui::Shape::Text(t) if t.galley.job.text == label => {
                    Some(t.pos + t.galley.size() * 0.5)
                }
                _ => None,
            })
        };
        let click = |d: &mut Desktop, label: &str| {
            let frame = draw(d, vec![]);
            let pos = center(&frame, label).expect(label);
            assert!(pos.y < 520.);
            draw(d, vec![egui::Event::PointerMoved(pos)]);
            for pressed in [true, false] {
                draw(
                    d,
                    vec![egui::Event::PointerButton {
                        pos,
                        pressed,
                        button: egui::PointerButton::Primary,
                        modifiers: Default::default(),
                    }],
                );
            }
        };
        let before = draw(&mut d, vec![]);
        let version = concat!("v", env!("CARGO_PKG_VERSION"));
        assert!(center(&before, version).is_none());
        click(&mut d, "Настройки");
        assert_eq!(d.tools.page, PAGE);
        let settings = draw(&mut d, vec![]);
        assert!(center(&settings, version).is_some());
        click(&mut d, "5 мин");
        let menu = draw(&mut d, vec![]);
        for minutes in INTERVALS {
            let item = format!("{minutes} мин");
            assert!(menu.shapes.iter().any(|s| matches!(&s.shape, egui::Shape::Text(t)
                if t.galley.job.text == item && s.clip_rect.contains_rect(Rect::from_min_size(t.pos, t.galley.size())))),
                "clipped timeout: {item}");
        }
        click(&mut d, "15 мин");
        assert_eq!(d.appearance.idle_return.minutes, 15);
        click(&mut d, "Светлая");
        assert!(d.appearance.light);
        for (i, (title, _)) in SCENES.iter().enumerate() {
            click(&mut d, title);
            assert_eq!(d.appearance.scene, i);
        }
        let switch = pos2(665., center(&draw(&mut d, vec![]), "15 мин").unwrap().y);
        draw(&mut d, vec![egui::Event::PointerMoved(switch)]);
        for pressed in [true, false] {
            draw(
                &mut d,
                vec![egui::Event::PointerButton {
                    pos: switch,
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: Default::default(),
                }],
            );
        }
        assert!(!d.appearance.idle_return.enabled);
        let mut reopened = Desktop::new(&egui::Context::default(), d.client).unwrap();
        reopened.start_home();
        assert!(!reopened.appearance.idle_return.enabled);
        assert_eq!(reopened.appearance.idle_return.minutes, 15);
        assert!(reopened.appearance.light && reopened.appearance.scene == 8);
        LIGHT.set(false);
    }
}
