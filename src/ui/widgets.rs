use super::*;

pub(super) const ENTER_SECONDS: f64 = 0.28;
const EXIT_SECONDS: f64 = 0.22;

pub(crate) fn motion_enabled(ctx: &egui::Context) -> bool {
    ctx.data(|d| {
        d.get_temp::<bool>(egui::Id::new("motion-enabled"))
            .unwrap_or(true)
    })
}

#[derive(Clone)]
struct ModalFrame {
    layer: egui::LayerId,
    shapes: Vec<egui::epaint::ClippedShape>,
    closing_at: Option<f64>,
}

// Keep only the rendered layer. The real dialog and its actions end immediately.
pub(super) fn finish_modals(ctx: &egui::Context) {
    let key = egui::Id::new("modal-frame");
    let active = ctx.data_mut(|d| {
        d.remove_temp::<Option<egui::LayerId>>(key.with("live"))
            .flatten()
    });
    if let Some(layer) = active {
        let frame = ctx.graphics(|g| {
            g.get(layer).map(|list| ModalFrame {
                layer,
                shapes: list.all_entries().cloned().collect(),
                closing_at: None,
            })
        });
        ctx.data_mut(|d| d.insert_temp(key, frame));
        return;
    }
    let Some(mut frame) = ctx.data_mut(|d| d.remove_temp::<Option<ModalFrame>>(key).flatten())
    else {
        return;
    };
    let now = ctx.input(|i| i.time);
    let elapsed = now - *frame.closing_at.get_or_insert(now);
    if elapsed >= EXIT_SECONDS || !motion_enabled(ctx) {
        if let Some(source) = ctx.data_mut(|d| {
            d.remove_temp::<Option<egui::Id>>(frame.layer.id.with("return-focus"))
                .flatten()
        }) {
            if ctx.read_response(source).is_some_and(|r| r.enabled()) {
                ctx.memory_mut(|m| m.request_focus(source));
            }
        }
        return;
    }
    let t = (elapsed / EXIT_SECONDS) as f32;
    let ease = t * t * (3. - 2. * t);
    let shift = vec2(0., 8. * ease);
    let mut painter = ctx.layer_painter(frame.layer);
    painter.multiply_opacity(1. - ease);
    ctx.memory_mut(|m| m.set_modal_layer(frame.layer));
    let screen = ctx.screen_rect();
    for item in &frame.shapes {
        let mut shape = item.shape.clone();
        let mut clip = item.clip_rect;
        // The dimmed backdrop fades in place while the dialog slides down.
        if !matches!(&shape, egui::Shape::Rect(rect) if rect.rect == screen) {
            shape.translate(shift);
            if clip != screen {
                clip = clip.translate(shift);
            }
        }
        painter.with_clip_rect(clip).add(shape);
    }
    ctx.data_mut(|d| d.insert_temp(key, Some(frame)));
    ctx.request_repaint();
}

pub(super) fn enter_progress(ctx: &egui::Context, elapsed: f64) -> f32 {
    if !motion_enabled(ctx) {
        return 1.;
    }
    let fraction = (elapsed / ENTER_SECONDS).clamp(0., 1.) as f32;
    if fraction < 1. {
        ctx.request_repaint();
    }
    1. - (1. - fraction).powi(3)
}

pub(crate) fn animated_modal(ctx: &egui::Context, id: egui::Id) -> egui::Modal {
    let now = ctx.input(|i| i.time);
    let pass = ctx.cumulative_pass_nr();
    let key = id.with("modal-enter");
    let start = ctx.data_mut(|d| {
        let start = d
            .get_temp::<(u64, f64)>(key)
            .filter(|(last, _)| pass.saturating_sub(*last) <= 1)
            .map_or(now, |(_, start)| start);
        d.insert_temp(key, (pass, start));
        start
    });
    if start == now {
        ctx.data_mut(|d| {
            if let Some((when, source)) =
                d.get_temp::<(u64, egui::Id)>(egui::Id::new("last-control"))
            {
                if pass.saturating_sub(when) <= 1 {
                    d.insert_temp(id.with("return-focus"), Some(source));
                }
            }
        });
    }
    let progress = enter_progress(ctx, now - start);
    let motion = motion_enabled(ctx);
    {
        ctx.data_mut(|d| {
            d.insert_temp(
                egui::Id::new("modal-frame").with("live"),
                Some(egui::LayerId::new(egui::Order::Foreground, id)),
            )
        });
    }
    let area = egui::Modal::default_area(id)
        .fade_in(motion)
        .anchor(egui::Align2::CENTER_CENTER, vec2(0., 10. * (1. - progress)));
    egui::Modal::new(id)
        .area(area)
        .backdrop_color(Color32::from_rgba_unmultiplied(
            5,
            14,
            23,
            if LIGHT.get() { 96 } else { 162 },
        ))
}

// Nested screens share one copy of the main layer. Popups and notifications
// live on other layers and never become part of the outgoing screen.
#[derive(Clone)]
struct ScreenFrame {
    first: usize,
    shapes: std::sync::Arc<[egui::epaint::ClippedShape]>,
}

#[derive(Clone)]
struct ScreenSlide {
    height: f32,
    source_height: f32,
    target: usize,
    pass: u64,
    range: std::ops::Range<usize>,
    outgoing: Option<(ScreenFrame, std::ops::Range<usize>)>,
    started: f64,
    source: usize,
}

// The sidebar is drawn before the dashboard. Use the dashboard clock from
// the previous pass so the two strips finish together, even on a slow frame.
pub(super) fn slide_start(
    ctx: &egui::Context,
    region: &str,
    source: usize,
    target: usize,
) -> Option<f64> {
    let pass = ctx.cumulative_pass_nr();
    ctx.data(|d| d.get_temp::<ScreenSlide>(egui::Id::new(("screen-slide", region))))
        .filter(|s| {
            s.pass + 1 == pass && s.source == source && s.target == target && s.outgoing.is_some()
        })
        .map(|s| s.started)
}

fn paint_outgoing(
    ui: &Ui,
    frame: &ScreenFrame,
    range: std::ops::Range<usize>,
    viewport: Rect,
    shift: egui::Vec2,
) {
    let start = range.start.saturating_sub(frame.first);
    let Some(items) = frame.shapes.get(start..start + range.len()) else {
        return;
    };
    let painter = ui.painter();
    for item in items {
        let clip = item
            .clip_rect
            .intersect(viewport)
            .translate(shift)
            .intersect(viewport);
        if clip.is_positive()
            && item
                .shape
                .visual_bounding_rect()
                .translate(shift)
                .intersects(clip)
        {
            let mut shape = item.shape.clone();
            shape.translate(shift);
            painter.with_clip_rect(clip).add(shape);
        }
    }
}

pub(crate) fn screen_body(ui: &mut Ui, region: &str, target: usize, mut draw: impl FnMut(&mut Ui)) {
    screen_strip(ui, region, target, false, |ui, _| draw(ui));
}

// Only the destination is live. Intermediate slots paint from local data and
// never execute navigation, downloads or server setup.
pub(crate) fn screen_strip(
    ui: &mut Ui,
    region: &str,
    target: usize,
    through: bool,
    mut draw: impl FnMut(&mut Ui, Option<usize>),
) {
    let key = egui::Id::new(("screen-slide", region));
    let frame_key = egui::Id::new(("screen-frame", ui.layer_id()));
    let nesting = frame_key.with("nested");
    let moving = frame_key.with("moving");
    let pass = ui.ctx().cumulative_pass_nr();
    let now = ui.input(|i| i.time);
    let enabled = motion_enabled(ui.ctx());
    let layer = ui.layer_id();
    let ctx = ui.ctx().clone();
    let index = || ctx.graphics(|g| g.get(layer).map_or(0, |l| l.next_idx().0));
    let first = index();
    let (outer, mut slide, steps) = ui.ctx().data_mut(|d| {
        let outer = d.get_temp::<u64>(nesting) != Some(pass);
        if outer {
            d.insert_temp(nesting, pass);
        }
        let mut slide = d
            .get_temp::<ScreenSlide>(key)
            .filter(|s| enabled && s.pass + 1 == pass && d.get_temp::<u64>(moving) != Some(pass))
            .unwrap_or(ScreenSlide {
                height: 0.,
                source_height: 0.,
                target,
                pass,
                range: 0..0,
                outgoing: None,
                started: now,
                source: target,
            });
        if slide.target != target {
            slide.source_height = slide.height;
            slide.outgoing = d
                .get_temp::<ScreenFrame>(frame_key)
                .map(|frame| (frame, slide.range.clone()));
            slide.source = slide.target;
            slide.target = target;
            slide.started = now;
        }
        slide.pass = pass;
        let steps = if through {
            target.abs_diff(slide.source)
        } else {
            1
        };
        if now - slide.started >= SELECTION_SECONDS {
            slide.outgoing = None;
        }
        if slide.outgoing.is_some() {
            d.insert_temp(moving, pass);
        }
        (outer, slide, steps)
    });
    let bounds = ui.available_rect_before_wrap();
    let mut offset = egui::Vec2::ZERO;
    let viewport = ui.clip_rect().intersect(bounds);
    let mut preview_height = 0_f32;
    let progress = selection_progress(now - slide.started, steps);
    if let Some((frame, range)) = &slide.outgoing {
        let axis = if region == "profile" {
            vec2(0., viewport.height() + 8.)
        } else {
            vec2(viewport.width() + 8., 0.)
        };
        let forward = target > slide.source;
        let stride = if forward { axis } else { -axis };
        let position = progress * steps as f32;
        paint_outgoing(ui, frame, range.clone(), viewport, -stride * position);
        for step in 1..steps {
            let shift = stride * (step as f32 - position);
            let clip = viewport.intersect(viewport.translate(shift));
            if !clip.is_positive() {
                continue;
            }
            let slot = if forward {
                slide.source + step
            } else {
                slide.source - step
            };
            let mut preview = ui.new_child(
                egui::UiBuilder::new()
                    .id_salt((region, "preview", slot))
                    .max_rect(bounds.translate(shift)),
            );
            preview.set_clip_rect(clip);
            // Preview callbacks only paint snapshots. Disabling the UI would tint the entire slide.
            draw(&mut preview, Some(slot));
            // Absorb input over intermediate frames, including controls in a preview.
            ui.interact(clip, preview.id().with("shield"), Sense::click_and_drag());
            preview_height = preview_height.max(preview.min_rect().height());
        }
        offset = stride * (steps as f32 - position);
        ui.ctx().request_repaint_after(Duration::from_millis(16));
    }
    let mut body = ui.new_child(
        egui::UiBuilder::new()
            .id_salt(region)
            .max_rect(bounds.translate(offset)),
    );
    if slide.outgoing.is_some() {
        body.set_clip_rect(viewport.intersect(viewport.translate(offset)));
    }
    let animate_height = matches!(
        region,
        "profile-tab" | "routing-options" | "cascade-view" | "cascade-pages"
    );
    if preview_height > 0. && !animate_height {
        body.set_min_height(preview_height.min(viewport.height().max(0.)));
    }
    draw(&mut body, None);
    let end = index();
    let mut layout = body.min_rect().translate(-offset);
    // Keep the card and its clip on the same timeline as the tab contents.
    // A reversal starts at the last displayed height, even mid-transition.
    if animate_height && slide.outgoing.is_some() {
        layout.set_height(egui::lerp(slide.source_height..=layout.height(), progress));
    }
    slide.height = layout.height();
    if slide.outgoing.is_some() {
        // A ScrollArea can extend beyond its card. Limit all primitives, including
        // text using a custom painter, to the actual inner bounds of this panel.
        let mut clip = viewport;
        clip.max.y = clip
            .bottom()
            .min(layout.bottom().max(ui.min_rect().bottom()));
        ctx.graphics_mut(|g| {
            if let Some(list) = g.get_mut(layer) {
                for i in first..end {
                    list.mutate_shape(egui::layers::ShapeIdx(i), |item| {
                        item.clip_rect = item.clip_rect.intersect(clip);
                        if !item.clip_rect.is_positive() {
                            item.shape = egui::Shape::Noop;
                        }
                    });
                }
            }
        });
    }
    ui.advance_cursor_after_rect(layout);
    // Capture the composite as displayed, so a rapid reversal starts from the
    // last visible frame. Only the original outgoing range persists mid-slide.
    let frame = if outer && enabled {
        ui.ctx().graphics(|g| {
            g.get(layer).map(|list| ScreenFrame {
                first,
                shapes: list
                    .all_entries()
                    .skip(first)
                    .take(end - first)
                    .cloned()
                    .collect(),
            })
        })
    } else {
        None
    };
    slide.range = first..end;
    ui.ctx().data_mut(|d| {
        d.insert_temp(key, slide);
        if outer {
            d.remove::<u64>(nesting);
            d.remove::<u64>(moving);
            if let Some(frame) = frame {
                d.insert_temp(frame_key, frame);
            } else {
                d.remove::<ScreenFrame>(frame_key);
            }
        }
    });
}

pub(super) fn rounded(fill: Color32, radius: u8, padding: i8) -> Frame {
    Frame::new()
        .fill(fill)
        .corner_radius(radius)
        .inner_margin(egui::Margin::same(padding))
}

pub(crate) fn surface(fill: Color32, radius: u8, padding: i8) -> Frame {
    rounded(fill, radius, padding).stroke(Stroke::new(1.0_f32, border()))
}

pub(crate) fn dialog_title(ui: &mut Ui, title: &str, icon: &str) {
    let tint = if matches!(icon, "Удалить" | "Отозвать" | "Остановить узел")
    {
        error_color()
    } else {
        accent()
    };
    let content = |ui: &mut Ui| {
        let (r, _) = ui.allocate_exact_size(vec2(32., 32.), Sense::hover());
        ui.painter().rect_filled(r, 10, tint.gamma_multiply(0.10));
        paint_action_icon(ui, r.center(), icon, tint);
        ui.label(RichText::new(title).size(18.).strong().color(text_color()));
    };
    if ui.layout().main_dir().is_horizontal() {
        content(ui);
    } else {
        ui.horizontal(content);
    }
}

pub(crate) fn dialog_frame() -> Frame {
    surface(card(), 18, 20).shadow(egui::Shadow {
        offset: [0, 10],
        blur: 30,
        spread: 0,
        color: Color32::from_black_alpha(if LIGHT.get() { 32 } else { 65 }),
    })
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Signal {
    Online,
    Pending,
    Offline,
    Failed,
    Unknown,
}

impl Signal {
    pub fn color(self) -> Color32 {
        match self {
            Self::Online => mint(),
            Self::Pending => palette(0xf6c776, 0x854d08),
            Self::Offline => muted(),
            Self::Failed => error_color(),
            Self::Unknown => palette(0x9ac4ee, 0x275782),
        }
    }

    pub fn lamp(self, ui: &Ui, center: egui::Pos2) {
        self.draw_lamp(ui, center, true);
    }
    fn draw_lamp(self, ui: &Ui, center: egui::Pos2, live: bool) {
        let color = self.color();
        let pulse =
            if live && matches!(self, Self::Pending | Self::Online) && motion_enabled(ui.ctx()) {
                ui.ctx().request_repaint_after(Duration::from_millis(40));
                let rate = if self == Self::Pending { 6. } else { 2.7 };
                0.5 + 0.5 * (ui.input(|i| i.time) as f32 * rate).cos()
            } else {
                0.
            };
        ui.painter().circle_filled(
            center,
            6. + 2. * pulse,
            color.gamma_multiply(0.12 + 0.1 * pulse),
        );
        if self == Self::Unknown || self == Self::Offline {
            ui.painter()
                .circle_stroke(center, 3.3, Stroke::new(1.5_f32, color));
        } else {
            ui.painter().circle_filled(center, 3.6, color);
        }
    }
}

pub(crate) fn status_light(ui: &mut Ui, signal: Signal, label: &str) -> Response {
    let font = FontId::proportional(12.);
    let width = ui
        .painter()
        .layout_no_wrap(label.to_owned(), font.clone(), signal.color())
        .size()
        .x;
    let (r, response) = ui.allocate_exact_size(
        vec2((width + 34.).min(ui.available_width()), 24.),
        Sense::hover(),
    );
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Label, true, label));
    let highlight = changed(ui, response.id.with("state"), label, 0.42);
    ui.painter().rect_filled(
        r,
        12,
        signal
            .color()
            .gamma_multiply((if LIGHT.get() { 0.08 } else { 0.10 }) + highlight * 0.17),
    );
    signal.draw_lamp(ui, r.left_center() + vec2(12., 0.), false);
    ui.painter()
        .with_clip_rect(r.intersect(ui.clip_rect()))
        .text(
            r.left_center() + vec2(24., 0.),
            Align2::LEFT_CENTER,
            label,
            font,
            signal.color(),
        );
    response
}

pub(crate) enum Install {
    Ssh,
    Awg,
    Vless,
    OpenFlux,
}
pub(crate) fn install_progress(ui: &mut Ui, job: &crate::invites::SetupProgress, kind: Install) {
    let en = ENGLISH.get();
    let (title, steps) = match kind {
        Install::Ssh => (
            "SSH VPN",
            [
                ("Проверяем сервер", "Checking server"),
                ("Настраиваем VPN", "Setting up VPN"),
                ("Настраиваем приглашения", "Setting up invitations"),
                ("Проверяем результат", "Verifying setup"),
            ],
        ),
        Install::Awg => (
            "AmneziaWG",
            [
                ("Проверяем Docker", "Checking Docker"),
                ("Загружаем образ", "Downloading image"),
                ("Запускаем контейнер", "Starting container"),
                ("Регистрируем устройство", "Registering device"),
            ],
        ),
        Install::Vless => (
            "VLESS",
            [
                ("Проверяем параметры", "Validating settings"),
                ("Подготавливаем Docker", "Preparing Docker"),
                ("Настраиваем Xray", "Configuring Xray"),
                ("Проверяем запуск", "Verifying startup"),
            ],
        ),
        Install::OpenFlux => (
            "OpenFlux",
            [
                ("Загружаем установщик", "Downloading installer"),
                ("Проверяем настройки", "Checking settings"),
                ("Устанавливаем узел", "Installing node"),
                ("Проверяем запуск", "Verifying startup"),
            ],
        ),
    };
    let step = job.stage().clamp(1, 5);
    let (ru, eng) = if step == 1 {
        ("Подключаемся по SSH", "Connecting via SSH")
    } else {
        steps[usize::from(step - 2)]
    };
    let secs = job.started.elapsed().as_secs();
    let waiting = secs >= 45;
    ui.ctx().request_repaint_after(Duration::from_millis(500));
    let stage = if en { eng } else { ru };
    let label = match (waiting, en) {
        (true, true) => "Waiting for server…",
        (true, false) => "Ждём ответ сервера…",
        _ => stage,
    };
    let counter = if en {
        format!("Step {step} of 5")
    } else {
        format!("Этап {step} из 5")
    };
    segmented_progress(
        ui,
        title,
        &format!("{:02}:{:02}", secs / 60, secs % 60),
        ProgressFill::Stage(step),
        label,
        &counter,
    )
    .on_hover_text(stage);
}

pub(super) enum ProgressFill {
    Stage(u8),
    Download(f32),
}

pub(super) fn segmented_progress(
    ui: &mut Ui,
    title: &str,
    value: &str,
    progress: ProgressFill,
    label: &str,
    counter: &str,
) -> Response {
    ui.horizontal(|ui| {
        ui.label(RichText::new(title).size(16.).strong());
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.label(RichText::new(value).monospace().color(muted()));
        });
    });
    ui.add_space(9.);
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 6.), Sense::hover());
    let w = (r.width() - 16.) / 5.;
    let units = match progress {
        ProgressFill::Stage(step) => f32::from(step.saturating_sub(1)),
        ProgressFill::Download(fraction) => fraction.clamp(0., 1.) * 5.,
    };
    let pulse = if units < 5. && motion_enabled(ui.ctx()) {
        ui.ctx().request_repaint_after(Duration::from_millis(33));
        (ui.input(|i| i.time) * std::f64::consts::TAU / 1.4).cos() as f32
    } else {
        0.
    };
    for i in 0..5_u8 {
        let start = r.min + vec2(f32::from(i) * (w + 4.), 0.);
        let part = (units - f32::from(i)).clamp(0., 1.);
        let completed = animated_flag(ui, ui.id().with(("progress-step", i)), part >= 1., 0.16);
        let fill = if part >= 1. {
            mix(accent_fill(), row(), 0.42 * (1. - completed))
        } else if units >= f32::from(i) {
            mix(accent_fill(), row(), 0.42 + 0.16 * pulse)
        } else {
            border()
        };
        ui.painter()
            .rect_filled(Rect::from_min_size(start, vec2(w, 6.)), 3, fill);
        if part > 0. && part < 1. {
            ui.painter().rect_filled(
                Rect::from_min_size(start, vec2(w * part, 6.)),
                3,
                accent_fill(),
            );
        }
    }
    ui.add_space(8.);
    ui.horizontal(|ui| {
        let response = status_light(ui, Signal::Pending, label);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.colored_label(muted(), counter);
        });
        response
    })
    .inner
}

pub(crate) fn badge(ui: &mut Ui, label: &str, active: bool) -> Response {
    let label = tr(label);
    let color = if active {
        palette(0xbde2ff, 0x1b5277)
    } else {
        text_color()
    };
    let font = FontId::proportional(13.);
    let width = ui
        .painter()
        .layout_no_wrap(label.to_string(), font.clone(), color)
        .size()
        .x
        .ceil()
        + 20.;
    let (r, response) = ui.allocate_exact_size(
        vec2(width.max(28.).min(ui.available_width()), 26.),
        Sense::hover(),
    );
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Label, true, label));
    let painter = ui.painter();
    painter.rect(
        r,
        9,
        if active {
            palette(0x20384c, 0xe3f2ff)
        } else {
            soft()
        },
        Stroke::new(1_f32, border()),
        StrokeKind::Inside,
    );
    painter.with_clip_rect(r.intersect(ui.clip_rect())).text(
        r.center(),
        Align2::CENTER_CENTER,
        label,
        font,
        color,
    );
    if width > r.width() {
        response.on_hover_text(label.to_string())
    } else {
        response
    }
}

pub(crate) fn count_heading(ui: &mut Ui, title: &str, count: usize) {
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 8.;
        ui.add_sized(
            [
                ui.painter()
                    .layout_no_wrap(title.to_owned(), FontId::proportional(14.), text_color())
                    .size()
                    .x
                    .ceil()
                    + 3.,
                26.,
            ],
            egui::Label::new(RichText::new(title).size(14.).strong()).extend(),
        );
        badge(ui, &count.to_string(), false);
    });
}

pub(crate) fn mix(from: Color32, to: Color32, factor: f32) -> Color32 {
    egui::lerp(egui::Rgba::from(from)..=egui::Rgba::from(to), factor).into()
}

#[cfg(target_os = "macos")]
pub(super) fn windows_allows_motion() -> bool {
    true
}
#[cfg(windows)]
pub(super) fn windows_allows_motion() -> bool {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        SystemParametersInfoW, SPI_GETCLIENTAREAANIMATION,
    };
    let mut enabled = 0_i32;
    // SPI_GETCLIENTAREAANIMATION writes one Win32 BOOL to the supplied pointer.
    unsafe {
        SystemParametersInfoW(
            SPI_GETCLIENTAREAANIMATION,
            0,
            (&mut enabled as *mut i32).cast(),
            0,
        ) != 0
            && enabled != 0
    }
}

pub(super) fn toolbar_button(ui: &mut Ui, label: &str) -> (Rect, Response) {
    icon_button(ui, label, false)
}

pub(crate) fn icon_button(ui: &mut Ui, label: &str, danger: bool) -> (Rect, Response) {
    let (rect, response, hover) = control(ui, vec2(36.0, 36.0), label);
    let tip = match label {
        "Отозвать" => "Закрыть пользователю доступ к серверу",
        "Пересоздать конфигурацию" => {
            "Заменить ключи. Старая конфигурация перестанет работать."
        }
        "Восстановить доступ" => "Снова разрешить подключение к серверу",
        _ => label,
    };
    if danger {
        paint_danger(ui, rect, hover);
        if response.is_pointer_button_down_on() {
            ui.painter()
                .rect_filled(rect, 9, error_color().gamma_multiply(0.18));
        }
        return (rect, response.on_hover_text(tr(tip)));
    }
    ui.painter().rect(
        rect,
        9,
        if response.is_pointer_button_down_on() {
            mix(hover_color(), text_color(), 0.12)
        } else {
            mix(rail(), hover_color(), hover)
        },
        Stroke::new(1.0_f32, mix(border(), muted(), hover * 0.55)),
        StrokeKind::Inside,
    );
    (rect, response.on_hover_text(tr(tip)))
}

pub(super) fn widest_label(ui: &Ui, font: &FontId, labels: &[&str]) -> f32 {
    labels
        .iter()
        .map(|label| {
            ui.painter()
                .layout_no_wrap(tr(label).to_owned(), font.clone(), text_color())
                .size()
                .x
        })
        .fold(0., f32::max)
        .ceil()
}

fn pending_label() -> &'static str {
    if ENGLISH.get() {
        "Connecting"
    } else {
        "Подключение"
    }
}

pub(super) fn tunnel_switch_width(ui: &Ui) -> f32 {
    // Both margins, the gap before the track, and the track itself.
    12. + widest_label(
        ui,
        &FontId::proportional(14.),
        &["Подключить", "Отключить", pending_label()],
    ) + 12.
        + 39.
        + 12.
}

pub(super) fn setting_switch(ui: &mut Ui, label: &str, value: &mut bool) -> bool {
    let (rect, response) = ui.allocate_exact_size(vec2(38.0, 30.0), Sense::click());
    let response = response.on_hover_cursor(egui::CursorIcon::PointingHand);
    if response.clicked() {
        *value = !*value;
    }
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::WidgetType::Checkbox, ui.is_enabled(), *value, label)
    });
    let active = *value;
    let t = animated_flag(ui, response.id.with("setting"), active, 0.2);
    let rect = rect.shrink2(vec2(0., 4.));
    let track = mix(
        mix(row(), accent_fill(), t),
        text_color(),
        if response.is_pointer_button_down_on() {
            0.16
        } else {
            0.
        },
    );
    let knob = mix(muted(), palette(0x0c1218, 0x243609), t);
    let x = egui::lerp(rect.left() + 11.0..=rect.right() - 11., t);
    let outline = if response.has_focus() || response.hovered() {
        accent()
    } else {
        border()
    };
    ui.painter().rect_filled(rect, 11.0, track);
    ui.painter().rect_stroke(
        rect,
        11.0,
        Stroke::new(1.0_f32, outline),
        StrokeKind::Inside,
    );
    ui.painter()
        .circle_filled(pos2(x, rect.center().y), 7.0, knob);
    response.clicked()
}

pub(super) fn tunnel_switch(ui: &mut Ui, enabled: bool, pending: bool) -> Response {
    let label = if pending {
        pending_label()
    } else if enabled {
        "Отключить"
    } else {
        "Подключить"
    };
    let full_width = tunnel_switch_width(ui);
    let wide = ui.available_width() >= full_width;
    let width = if wide { full_width } else { 58. };
    let (rect, response, hover) = control(ui, vec2(width, 40.), label);
    response.widget_info(|| {
        egui::WidgetInfo::selected(
            egui::WidgetType::Checkbox,
            ui.is_enabled(),
            enabled,
            tr(label),
        )
    });
    ui.painter().rect(
        rect,
        9,
        if response.is_pointer_button_down_on() {
            mix(hover_color(), text_color(), 0.12)
        } else {
            mix(rail(), hover_color(), hover)
        },
        Stroke::new(1.0_f32, mix(border(), muted(), hover * 0.55)),
        StrokeKind::Inside,
    );
    if wide {
        ui.painter().text(
            rect.left_center() + vec2(12., 0.),
            Align2::LEFT_CENTER,
            tr(label),
            FontId::proportional(14.),
            text_color(),
        );
    }
    let center = if wide {
        rect.right_center() - vec2(31.5, 0.)
    } else {
        rect.center()
    };
    let track = Rect::from_center_size(center, vec2(39., 22.));
    let goal = if pending {
        0.5
    } else {
        u8::from(enabled) as f32
    };
    let position = if motion_enabled(ui.ctx()) {
        ui.ctx()
            .animate_value_with_time(response.id.with("switch"), goal, 0.2)
    } else {
        goal
    };
    let fill = mix(hover_color(), accent_fill(), position);
    ui.painter().rect_filled(
        track,
        10,
        if pending {
            Signal::Pending.color()
        } else {
            fill
        },
    );
    let x = egui::lerp(track.left() + 11.0..=track.right() - 11.0, position);
    ui.painter().circle_filled(
        pos2(x, track.center().y),
        8.,
        mix(muted(), palette(0x1e320b, 0x243609), position),
    );
    response.on_hover_text(tr(label))
}

// Reserve the action height before laying out the first (usually shorter) label.
pub(crate) fn action_row(ui: &mut Ui, content: impl FnOnce(&mut Ui)) {
    ui.allocate_ui_with_layout(
        vec2(ui.available_width(), 36.),
        Layout::left_to_right(Align::Center),
        content,
    );
}

/// Place the primary action first, at the trailing edge. Reserve only one
/// row of height unless the buttons need to wrap in a narrow pane.
pub(crate) fn right_actions<R>(
    ui: &mut Ui,
    content: impl FnOnce(&mut Ui) -> R,
) -> egui::InnerResponse<R> {
    ui.allocate_ui_with_layout(
        vec2(ui.available_width(), 40.),
        Layout::right_to_left(Align::Center).with_main_wrap(true),
        |ui| {
            ui.spacing_mut().item_spacing = vec2(8., 8.);
            content(ui)
        },
    )
}

/// Fill the space left of a trailing action with a left-aligned, wrapping note.
pub(super) fn action_note(ui: &mut Ui, text: RichText) {
    ui.allocate_ui_with_layout(
        vec2(ui.available_size_before_wrap().x, 40.),
        Layout::left_to_right(Align::Center),
        |ui| {
            ui.add(egui::Label::new(text).wrap());
        },
    );
}

pub(crate) fn divider(ui: &mut Ui) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 1.0), Sense::hover());
    ui.painter().rect_filled(rect, 0, border());
}

pub(super) fn detail_row(ui: &mut Ui, label: &str, value: &str) {
    let padding = if ui.ctx().screen_rect().height() < 570. {
        5
    } else {
        10
    };
    Frame::NONE
        .inner_margin(egui::Margin::symmetric(12, padding + 1))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(RichText::new(tr(label)).size(13.).color(muted()));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.add(
                        egui::Label::new(RichText::new(value).size(14.).color(text_color()))
                            .truncate(),
                    )
                    .on_hover_text(value);
                });
            });
        });
}

// Animate only the visible area. Rows keep their size and the following headers
// move by exactly the revealed height, even when reversing mid-transition.
pub(super) fn sidebar_body(
    ui: &mut Ui,
    header: &Response,
    open: bool,
    motion: bool,
    height: f32,
    tint: Color32,
) -> Option<Ui> {
    let t = if motion {
        ui.ctx()
            .animate_bool_with_time(header.id.with("expand"), open, 0.28)
    } else {
        u8::from(open) as f32
    };
    let progress = t * t * (3.0 - 2.0 * t);
    let origin = header.rect.left_center() + vec2(16., 0.);
    let rotation = egui::emath::Rot2::from_angle(progress * std::f32::consts::FRAC_PI_2);
    let points = [vec2(-2., -4.), vec2(2., 0.), vec2(-2., 4.)];
    ui.painter().add(egui::Shape::line(
        points.into_iter().map(|v| origin + rotation * v).collect(),
        Stroke::new(1.6_f32, tint),
    ));
    if progress <= 0.0 {
        return None;
    }
    let start = ui.cursor().left_top();
    let width = ui.available_width();
    let visible = height * progress;
    let clip = Rect::from_min_size(start, vec2(width, visible));
    let bounds = Rect::from_min_size(start - vec2(0., 10. * (1. - progress)), vec2(width, height));
    let mut body = ui.new_child(egui::UiBuilder::new().id_salt(header.id).max_rect(bounds));
    body.set_clip_rect(ui.clip_rect().intersect(clip));
    body.set_opacity(progress);
    ui.add_space(visible);
    Some(body)
}

pub(crate) fn control(ui: &mut Ui, size: egui::Vec2, label: &str) -> (Rect, Response, f32) {
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    response.widget_info(|| {
        egui::WidgetInfo::labeled(egui::WidgetType::Button, ui.is_enabled(), tr(label))
    });
    if response.clicked() {
        let pass = ui.ctx().cumulative_pass_nr();
        // Only keyboard activation needs focus restored after a dialog closes.
        let pointer = response.clicked_by(egui::PointerButton::Primary);
        ui.data_mut(|d| {
            let key = egui::Id::new("last-control");
            if pointer {
                d.remove::<(u64, egui::Id)>(key);
            } else {
                d.insert_temp(key, (pass, response.id));
            }
        });
    }
    let danger = matches!(
        label,
        "Удалить" | "Удалить профиль" | "Отозвать" | "Delete" | "Revoke" | "Delete profile"
    );
    if response.has_focus() && ui.is_enabled() {
        ui.painter().rect_stroke(
            rect.expand(2.),
            10,
            Stroke::new(1.5_f32, if danger { error_color() } else { accent() }),
            StrokeKind::Outside,
        );
    }
    let response = response.on_hover_cursor(egui::CursorIcon::PointingHand);
    let hover = if motion_enabled(ui.ctx()) {
        ui.ctx().animate_bool_with_time(
            response.id,
            response.hovered() && ui.is_enabled(),
            HOVER_DURATION,
        )
    } else {
        u8::from(response.hovered()) as f32
    };
    let hover = if response.is_pointer_button_down_on() {
        1.0
    } else if !ui.is_enabled() {
        0.
    } else {
        hover
    };
    (rect, response, hover)
}

pub(crate) fn pill(ui: &mut Ui, label: &str, width: f32, filled: bool) -> Response {
    draw_pill(ui, label, vec2(width, 40.0), filled)
}

pub(crate) fn compact_pill(ui: &mut Ui, label: &str, width: f32, filled: bool) -> Response {
    draw_pill(ui, label, vec2(width, 36.0), filled)
}

pub(crate) fn danger_pill(ui: &mut Ui, label: &str) -> Response {
    danger_action(
        ui,
        label,
        if label == "Удалить профиль" {
            164.
        } else {
            102.
        },
    )
}

pub(crate) fn paint_action_icon(ui: &Ui, center: egui::Pos2, label: &str, color: Color32) {
    icons::paint(ui, center, label, color, 0.);
}

pub(super) fn share_icon(ui: &mut Ui) -> Response {
    let (rect, response) = toolbar_button(ui, "Поделиться");
    paint_action_icon(ui, rect.center(), "Поделиться", text_color());
    response
}

pub(super) fn paint_danger(ui: &Ui, rect: Rect, hover: f32) {
    let fill = mix(
        palette(0x291e28, 0xfff5f5),
        palette(0x472532, 0xffe4e6),
        hover,
    );
    let line = mix(
        palette(0x633440, 0xe9bcc3),
        palette(0xcf647b, 0xc64a60),
        hover,
    );
    ui.painter()
        .rect(rect, 9, fill, Stroke::new(1_f32, line), StrokeKind::Inside);
}

pub(super) fn danger_action(ui: &mut Ui, label: &str, width: f32) -> Response {
    let (rect, response, hover) = control(ui, vec2(width, 36.), label);
    paint_danger(ui, rect, hover);
    if response.is_pointer_button_down_on() {
        ui.painter()
            .rect_filled(rect, 9, error_color().gamma_multiply(0.18));
    }
    paint_action_content(ui, rect, label, error_color());
    response
}

pub(super) fn draw_pill(ui: &mut Ui, label: &str, size: egui::Vec2, filled: bool) -> Response {
    let (rect, response, hover) = control(ui, size, label);
    let fill = if filled {
        mix(accent_fill(), Color32::from_rgb(220, 246, 169), hover)
    } else {
        mix(Color32::TRANSPARENT, hover_color(), hover)
    };
    let press = animated_flag(
        ui,
        response.id.with("down"),
        response.is_pointer_button_down_on(),
        0.07,
    );
    let fill = mix(
        fill,
        if filled { Color32::BLACK } else { text_color() },
        0.12 * press,
    );
    let border = if filled {
        Stroke::NONE
    } else {
        Stroke::new(1.0_f32, mix(border(), muted(), hover * 0.65))
    };
    ui.painter().rect(rect, 9, fill, border, StrokeKind::Inside);
    let color = if filled {
        palette(0x1e320b, 0x243609)
    } else {
        text_color()
    };
    let copied = matches!(
        label,
        "Копировать" | "Copy" | "Копировать ссылку" | "Copy link"
    );
    let done = if matches!(label, "Копировать ссылку" | "Copy link") {
        egui::Id::new("flux-copied")
    } else {
        response.id.with("copied")
    };
    if copied && response.clicked() && matches!(label, "Копировать" | "Copy") {
        mark_done(ui.ctx(), done);
    }
    if copied && showing_done(ui, done) {
        paint_selection_label(ui, rect, "Готово", mint(), 0., 13.);
    } else {
        paint_action_content(ui, rect, label, color);
    }
    response
}

pub(super) fn paint_action_content(ui: &Ui, rect: Rect, label: &str, color: Color32) {
    paint_selection_label(ui, rect, label, color, 0.0, 13.0);
}

pub(super) fn paint_selection_label(
    ui: &Ui,
    rect: Rect,
    label: &str,
    color: Color32,
    emphasis: f32,
    size: f32,
) {
    if label == "×" {
        paint_action_icon(ui, rect.center(), label, color);
    } else {
        let mut galley =
            ui.painter()
                .layout_no_wrap(tr(label).to_owned(), FontId::proportional(size), color);
        let icon_space = if icons::action_icon(label).is_some() {
            22.0
        } else {
            0.0
        };
        let label_width = rect.width() - icon_space - 10.0;
        if galley.size().x > label_width {
            let font_size = (size * label_width / galley.size().x).max(11.0);
            galley = ui.painter().layout_no_wrap(
                tr(label).to_owned(),
                FontId::proportional(font_size),
                color,
            );
        }
        let left = (rect.center().x - (galley.size().x + icon_space) * 0.5).max(rect.left() + 6.0);
        icons::paint(
            ui,
            pos2(left + 8.0, rect.center().y),
            label,
            color,
            emphasis,
        );
        let painter = ui.painter().with_clip_rect(rect.shrink(4.0));
        let origin = pos2(left + icon_space, rect.center().y - galley.size().y * 0.5);
        // Fade in a sub-pixel second pass to increase weight without moving the glyphs.
        if emphasis > 0.0 {
            let tint = color.gamma_multiply(0.38 * emphasis);
            let thick = painter.layout_no_wrap(
                tr(label).into(),
                galley.job.sections[0].format.font_id.clone(),
                tint,
            );
            painter.galley(origin + vec2(0.4, 0.0), thick, tint);
        }
        painter.galley(origin, galley, color);
    }
}

pub(crate) fn animated_flag(ui: &Ui, id: egui::Id, on: bool, duration: f32) -> f32 {
    if motion_enabled(ui.ctx()) {
        ui.ctx().animate_bool_with_time(id, on, duration)
    } else {
        u8::from(on) as f32
    }
}

pub(crate) fn activity_icon(ui: &Ui, center: egui::Pos2) {
    let angle = if motion_enabled(ui.ctx())
        && ui.is_rect_visible(Rect::from_center_size(center, vec2(20., 20.)))
    {
        ui.ctx().request_repaint_after(Duration::from_millis(16));
        (ui.input(|i| i.time).rem_euclid(0.9) / 0.9 * std::f64::consts::TAU) as f32
    } else {
        0.
    };
    icons::rotated(
        ui,
        center,
        "Обновить список",
        Signal::Pending.color(),
        0.,
        angle,
    );
}

pub(crate) fn activity(ui: &mut Ui) {
    let (r, _) = ui.allocate_exact_size(vec2(18., 18.), Sense::hover());
    activity_icon(ui, r.center());
}

pub(crate) fn busy_action(ui: &mut Ui, width: f32, label: &str) -> Response {
    let (r, response) = ui.allocate_exact_size(vec2(width, 36.), Sense::hover());
    ui.painter().rect_filled(r, 9, row());
    activity_icon(ui, r.left_center() + vec2(17., 0.));
    ui.painter().text(
        r.left_center() + vec2(31., 0.),
        Align2::LEFT_CENTER,
        tr(label),
        FontId::proportional(12.),
        text_color(),
    );
    response
}

pub(crate) fn refresh_button(ui: &mut Ui, busy: bool) -> Response {
    if !busy {
        return refresh_icon(ui);
    }
    let (r, response) = ui.allocate_exact_size(vec2(36., 36.), Sense::hover());
    activity_icon(ui, r.center());
    response.on_hover_text(if ENGLISH.get() {
        "Refreshing…"
    } else {
        "Обновляем…"
    })
}

pub(crate) fn refresh_icon(ui: &mut Ui) -> Response {
    let (rect, response) = toolbar_button(ui, "Обновить список");
    paint_action_icon(ui, rect.center(), "Обновить список", text_color());
    response
}

pub(super) fn paint_menu_arrow(ui: &Ui, rect: Rect, openness: f32) {
    let rotate = egui::emath::Rot2::from_angle(openness * std::f32::consts::PI);
    let arrow = rect.right_center() - vec2(12.0, 0.0);
    ui.painter().add(egui::Shape::line(
        vec![
            arrow + rotate * vec2(-4.0, -2.0),
            arrow + rotate * vec2(0.0, 2.0),
            arrow + rotate * vec2(4.0, -2.0),
        ],
        Stroke::new(1.35_f32, muted()),
    ));
}

pub(super) fn info_tip(ui: &mut Ui, message: &str) {
    let (rect, response) = ui.allocate_exact_size(vec2(24., 22.), Sense::click());
    let response = response.on_hover_cursor(egui::CursorIcon::PointingHand);
    response.widget_info(|| {
        egui::WidgetInfo::labeled(egui::WidgetType::Button, ui.is_enabled(), message)
    });
    let id = response.id.with("info-popup");
    if response.clicked() {
        ui.memory_mut(|m| m.toggle_popup(id));
    }
    let open = ui.memory(|m| m.is_popup_open(id));
    let tint = if open || response.hovered() || response.has_focus() {
        accent()
    } else {
        muted()
    };
    paint_action_icon(ui, rect.center(), "Информация", tint);
    if open {
        let above = ui.ctx().screen_rect().bottom() - rect.bottom() < 130.;
        let side = if above {
            egui::AboveOrBelow::Above
        } else {
            egui::AboveOrBelow::Below
        };
        egui::popup::popup_above_or_below_widget(
            ui,
            id,
            &response,
            side,
            egui::popup::PopupCloseBehavior::CloseOnClickOutside,
            |ui| {
                ui.set_width(290.);
                ui.label(RichText::new(message).size(13.).color(text_color()));
            },
        );
    } else if !response.has_focus() {
        response.on_hover_text(message);
    }
}

pub(crate) fn field(ui: &mut Ui, label: &str, value: &mut String, hint: &str, secret: bool) {
    form_field(
        ui,
        label,
        egui::TextEdit::singleline(value)
            .password(secret)
            .hint_text(tr(hint))
            .min_size(vec2(0.0, 20.0))
            .font(FontId::proportional(14.0)),
    );
}

pub(super) fn field_label(ui: &mut Ui, label: &str) {
    ui.label(RichText::new(tr(label)).size(13.).color(muted()));
}

pub(crate) fn form_action(ui: &mut Ui, label: &str, width: f32, primary: bool) -> Response {
    draw_pill(ui, label, vec2(width, 38.), primary)
}

pub(crate) fn form_field(ui: &mut Ui, label: &str, edit: egui::TextEdit<'_>) {
    let caption = ui.label(RichText::new(tr(label)).size(13.).color(muted()));
    let response = text_input(ui, edit).labelled_by(caption.id);
    field_feedback(ui, label, &response);
}

pub(super) fn input_frame() -> Frame {
    surface(palette(0x0d1720, 0xfafcfd), 10, 9)
        .stroke(Stroke::new(1_f32, palette(0x607583, 0x798c9b)))
}

pub(crate) fn text_input(ui: &mut Ui, edit: egui::TextEdit<'_>) -> Response {
    let mut frame = input_frame().begin(ui);
    let response = frame
        .content_ui
        .add(edit.frame(false).desired_width(f32::INFINITY));
    let fade = |key, active| {
        if motion_enabled(ui.ctx()) {
            ui.ctx()
                .animate_bool_with_time(response.id.with(key), active, 0.16)
        } else {
            u8::from(active) as f32
        }
    };
    let focus = fade("input-focus", response.has_focus());
    let hover = fade("input-hover", response.hovered());
    frame.frame.fill = mix(frame.frame.fill, hover_color(), 0.26 * hover + 0.56 * focus);
    frame.frame.stroke.color = mix(frame.frame.stroke.color, accent(), focus);
    frame.end(ui);
    response
}

// Column widths include the cell padding. Keep the header and body on the same grid.
pub(super) fn data_table<const N: usize>(
    ui: &mut Ui,
    id: &str,
    headers: [&str; N],
    minima: [f32; N],
    body: impl FnOnce(&mut Ui, [f32; N]),
) {
    let minimum = minima.iter().sum::<f32>();
    let width = (ui.available_width() - 2.).max(minimum);
    let widths = minima.map(|w| width * w / minimum);
    egui::ScrollArea::horizontal().id_salt(id).show(ui, |ui| {
        surface(rail(), 10, 0).show(ui, |ui| {
            ui.spacing_mut().item_spacing = vec2(0., 0.);
            let (rect, _) = ui.allocate_exact_size(vec2(width, 34.), Sense::hover());
            ui.painter().rect_filled(
                rect,
                egui::CornerRadius {
                    nw: 9,
                    ne: 9,
                    ..Default::default()
                },
                row(),
            );
            let mut cells = Cells {
                rect,
                widths,
                header: true,
                index: 0,
            };
            for title in headers {
                cells.cell(ui, title, muted(), false, "");
            }
            body(ui, widths);
        });
    });
}

pub(super) struct Cells<const N: usize> {
    rect: Rect,
    widths: [f32; N],
    header: bool,
    index: usize,
}
impl<const N: usize> Cells<N> {
    pub(super) fn start(
        ui: &mut Ui,
        widths: [f32; N],
        active: bool,
        clickable: bool,
    ) -> (Self, Response) {
        let (rect, r) = ui.allocate_exact_size(
            vec2(widths.iter().sum(), 38.),
            if clickable {
                Sense::click()
            } else {
                Sense::hover()
            },
        );
        let p = ui.painter();
        if active || r.hovered() {
            let bg = if active {
                mix(rail(), accent(), if r.hovered() { 0.07 } else { 0.035 })
            } else {
                row()
            };
            p.rect_filled(rect.shrink(1.), 6, bg);
            if active {
                p.rect_filled(
                    Rect::from_min_size(rect.min + vec2(1., 8.), vec2(3., 22.)),
                    2,
                    accent(),
                );
            }
        }
        p.hline(
            rect.x_range(),
            rect.top() + 0.5,
            Stroke::new(1_f32, mix(rail(), border(), 0.72)),
        );
        (
            Self {
                rect,
                widths,
                header: false,
                index: 0,
            },
            r,
        )
    }
    pub(super) fn cell(
        &mut self,
        ui: &mut Ui,
        value: &str,
        color: Color32,
        badge: bool,
        hint: &str,
    ) {
        let i = self.index;
        self.index += 1;
        let left = self.rect.left() + self.widths[..i].iter().sum::<f32>();
        let rect = Rect::from_min_size(
            pos2(left, self.rect.top()),
            vec2(self.widths[i], self.rect.height()),
        );
        if !ui.is_rect_visible(rect) {
            return;
        }
        let header = self.header;
        let inset: f32 = if self.rect.width() < 520. { 6. } else { 10. };
        let pad = if badge { inset.min(8.0_f32) } else { 0. };
        let size = if header || badge { 12. } else { 13. };
        let space = rect.width() - 2. * (inset + pad);
        let text = compact_name(ui.painter(), value, space, size);
        let galley = ui
            .painter()
            .layout_no_wrap(text.clone(), FontId::proportional(size), color);
        let x = if i == 0 {
            left + inset + pad
        } else {
            rect.right() - inset - pad - galley.size().x
        };
        let pos = pos2(x, rect.center().y - galley.size().y * 0.5);
        let painter = ui.painter().with_clip_rect(rect.shrink(1.));
        if badge {
            painter.rect_filled(
                Rect::from_center_size(
                    pos2(x + galley.size().x * 0.5, rect.center().y),
                    vec2(galley.size().x + 2. * pad, 22.),
                ),
                7,
                mix(rail(), color, if LIGHT.get() { 0.12 } else { 0.045 }),
            );
        }
        painter.galley(pos, galley, color);
        if (!hint.is_empty() || text != value) && ui.rect_contains_pointer(rect) {
            let tip = if hint.is_empty() {
                value.to_owned()
            } else if text != value {
                format!("{value}\n{hint}")
            } else {
                hint.to_owned()
            };
            ui.interact(rect, ui.next_auto_id().with(i), Sense::hover())
                .on_hover_text(tip);
        }
    }
}

pub(crate) fn user_table_row(ui: &mut Ui, active: bool, content: impl FnOnce(&mut Ui)) {
    let background = ui.painter().add(egui::Shape::Noop);
    let response = Frame::NONE
        .inner_margin(egui::Margin::symmetric(10, 6))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            content(ui);
        })
        .response;
    let hovered = response.contains_pointer();
    let fill = match (active, hovered) {
        (true, _) => mix(rail(), mint(), if hovered { 0.07 } else { 0.035 }),
        (_, true) => row(),
        _ => rail(),
    };
    ui.painter()
        .set(background, egui::Shape::rect_filled(response.rect, 8, fill));
}
