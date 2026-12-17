use super::*;
pub(super) fn rounded(fill: Color32, radius: u8, padding: i8) -> Frame {
    Frame::new()
        .fill(fill)
        .corner_radius(radius)
        .inner_margin(egui::Margin::same(padding))
}

pub(crate) fn surface(fill: Color32, radius: u8, padding: i8) -> Frame {
    rounded(fill, radius, padding).stroke(Stroke::new(1.0_f32, border()))
}

pub(crate) fn dialog_frame() -> Frame {
    surface(card(), 17, 20)
}

pub(crate) fn badge(ui: &mut Ui, label: &str, active: bool) -> Response {
    ui.add(
        egui::Button::new(RichText::new(tr(label)).small().color(if active {
            mint()
        } else {
            accent()
        }))
        .corner_radius(18)
        .stroke(Stroke::NONE)
        .fill(if active {
            palette(0x203b35, 0xdaf3e7)
        } else {
            soft()
        }),
    )
}

pub(super) fn mix(from: Color32, to: Color32, factor: f32) -> Color32 {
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
    if danger {
        paint_danger(ui, rect, hover);
        return (rect, response.on_hover_text(tr(label)));
    }
    ui.painter().rect(
        rect,
        9,
        mix(rail(), hover_color(), hover),
        Stroke::new(1.0_f32, border()),
        StrokeKind::Inside,
    );
    (rect, response.on_hover_text(tr(label)))
}

pub(super) fn tunnel_switch(ui: &mut Ui, enabled: bool) -> Response {
    let label = if enabled {
        "Отключить"
    } else {
        "Подключить"
    };
    let (rect, response, hover) = control(ui, vec2(52.0, 38.0), label);
    ui.painter().rect(
        rect,
        9,
        mix(rail(), hover_color(), hover),
        Stroke::new(1.0_f32, border()),
        StrokeKind::Inside,
    );
    let track = Rect::from_center_size(rect.center(), vec2(33.0, 19.0));
    ui.painter().rect_filled(
        track,
        10,
        if enabled {
            accent_fill()
        } else {
            hover_color()
        },
    );
    let position = if windows_allows_motion() {
        ui.ctx()
            .animate_bool_with_time(response.id.with("switch"), enabled, 0.22)
    } else if enabled {
        1.0
    } else {
        0.0
    };
    let x = egui::lerp(track.left() + 9.0..=track.right() - 9.0, position);
    ui.painter().circle_filled(
        pos2(x, track.center().y),
        6.5,
        if enabled {
            palette(0x1e320b, 0x243609)
        } else {
            muted()
        },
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
    surface(row(), 9, 10)
        .inner_margin(egui::Margin::symmetric(12, padding))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(RichText::new(tr(label)).strong());
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.add(
                        egui::Label::new(RichText::new(value).monospace().color(muted()))
                            .truncate(),
                    );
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
        egui::WidgetInfo::labeled(egui::WidgetType::Button, ui.is_enabled(), label)
    });
    let response = response.on_hover_cursor(egui::CursorIcon::PointingHand);
    let hover = ui.ctx().animate_bool_with_time(
        response.id,
        response.hovered() && ui.is_enabled(),
        HOVER_DURATION,
    );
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
    paint_action_content(ui, rect, label, color);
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
        let label_width = rect.width() - 32.0;
        if galley.size().x > label_width {
            let font_size = (size * label_width / galley.size().x).max(11.0);
            galley = ui.painter().layout_no_wrap(
                tr(label).to_owned(),
                FontId::proportional(font_size),
                color,
            );
        }
        let left = (rect.center().x - (galley.size().x + 22.0) * 0.5).max(rect.left() + 6.0);
        icons::paint(
            ui,
            pos2(left + 8.0, rect.center().y),
            label,
            color,
            emphasis,
        );
        let painter = ui.painter().with_clip_rect(rect.shrink(4.0));
        let origin = pos2(left + 22.0, rect.center().y - galley.size().y * 0.5);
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

pub(crate) fn refresh_icon(ui: &mut Ui) -> Response {
    let (rect, response) = toolbar_button(ui, "Обновить список");
    paint_action_icon(ui, rect.center(), "Обновить список", text_color());
    response
}

#[cfg(windows)]
pub(super) fn paint_menu_arrow(ui: &Ui, rect: Rect) {
    let arrow = rect.right_center() - vec2(12.0, 0.0);
    ui.painter().add(egui::Shape::line(
        vec![
            arrow + vec2(-4.0, -2.0),
            arrow + vec2(0.0, 2.0),
            arrow + vec2(4.0, -2.0),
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
            .font(FontId::proportional(12.0)),
    );
}

pub(super) fn field_label(ui: &mut Ui, label: &str) {
    ui.label(RichText::new(tr(label)).size(12.0).strong());
}

pub(crate) fn form_action(ui: &mut Ui, label: &str, width: f32, primary: bool) -> Response {
    let (rect, response, hover) = control(ui, vec2(width, 38.0), label);
    let fill = if primary {
        mix(accent_fill(), Color32::from_rgb(220, 246, 169), hover)
    } else {
        mix(card(), hover_color(), hover)
    };
    ui.painter().rect(
        rect,
        9,
        fill,
        Stroke::new(
            1.0_f32,
            if primary {
                Color32::TRANSPARENT
            } else {
                border()
            },
        ),
        StrokeKind::Inside,
    );
    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        tr(label),
        FontId::proportional(14.0),
        if primary {
            palette(0x1e320b, 0x243609)
        } else {
            text_color()
        },
    );
    response
}

pub(crate) fn form_field(ui: &mut Ui, label: &str, edit: egui::TextEdit<'_>) {
    field_label(ui, label);
    text_input(ui, edit);
}

pub(super) fn input_frame() -> Frame {
    surface(rail(), 9, 9).stroke(Stroke::new(1_f32, palette(0x637e90, 0x75899a)))
}

pub(crate) fn text_input(ui: &mut Ui, edit: egui::TextEdit<'_>) -> Response {
    let mut frame = input_frame().begin(ui);
    let response = frame
        .content_ui
        .add(edit.frame(false).desired_width(f32::INFINITY));
    if response.has_focus() {
        frame.frame.fill = hover_color();
        frame.frame.stroke.color = palette(0x96c8dd, 0x326886);
    } else if response.hovered() {
        frame.frame.fill = mix(rail(), hover_color(), 0.45);
    }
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
