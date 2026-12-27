use super::*;

const GAP: f32 = 2.;
const HEIGHT: f32 = 32.;
const PROFILE_HEIGHT: f32 = 42.;

pub(super) fn trigger(
    ui: &Ui,
    response: &Response,
    id: egui::Id,
    caption: Option<&str>,
    value: &str,
    enabled: bool,
) {
    let rect = response.rect;
    let open = ui.memory(|m| m.is_popup_open(id));
    let hover = animated_flag(
        ui,
        id.with("hover"),
        enabled && (response.hovered() || response.has_focus() || open),
        HOVER_DURATION,
    );
    let p = ui.painter();
    p.rect(
        rect,
        9,
        if response.is_pointer_button_down_on() {
            mix(hover_color(), text_color(), 0.09)
        } else {
            mix(rail(), hover_color(), hover)
        },
        Stroke::new(1_f32, border()),
        StrokeKind::Inside,
    );
    let mut origin = rect.left_center() + vec2(13., 0.);
    if let Some(title) = caption {
        p.text(
            origin - vec2(0., 10.),
            Align2::LEFT_CENTER,
            title,
            FontId::proportional(12.),
            muted(),
        );
        origin.y += 10.;
    }
    let width = rect.width() - if enabled { 44. } else { 24. };
    let text = short_name(p, value, width);
    name_text(p, origin, &text, 14., text_color());
    if enabled {
        let k = animated_flag(ui, id.with("arrow"), open, 0.14);
        paint_menu_arrow(
            ui,
            rect.shrink(5.),
            if caption.is_some() { 1. - k } else { k },
        );
    }
}

pub(super) fn popup(
    ui: &Ui,
    id: egui::Id,
    button: &Response,
    side: egui::AboveOrBelow,
    draw: impl FnOnce(&mut Ui),
) {
    let mut anchor = button.clone();
    anchor.rect = anchor.rect.expand2(vec2(0., 4.));
    let inner_width = anchor.rect.width() - Frame::popup(ui.style()).total_margin().sum().x;
    egui::popup::popup_above_or_below_widget(
        ui,
        id,
        &anchor,
        side,
        egui::popup::PopupCloseBehavior::CloseOnClickOutside,
        |ui| {
            ui.set_width(inner_width);
            let k = animated_flag(ui, id.with("arrow"), true, 0.14);
            ui.multiply_opacity(0.35 + 0.65 * k);
            ui.spacing_mut().item_spacing.y = GAP;
            draw(ui);
        },
    );
}

pub(super) enum Rows {
    Standard,
    Profiles { search: bool },
}

pub(super) fn list(ui: &mut Ui, rows: Rows, initial: Option<usize>, draw: impl FnOnce(&mut Ui)) {
    let (height, count, stable) = match rows {
        Rows::Standard => (HEIGHT, 7., false),
        Rows::Profiles { search: false } => (PROFILE_HEIGHT, 5., false),
        Rows::Profiles { search: true } => (PROFILE_HEIGHT, 4., true),
    };
    let scroll = &mut ui.spacing_mut().scroll;
    scroll.floating = false;
    scroll.bar_width = 4.;
    scroll.bar_inner_margin = 6.;
    scroll.bar_outer_margin = 0.;
    ui.visuals_mut().widgets.inactive.fg_stroke.color = muted();
    let mut area = egui::ScrollArea::vertical()
        .max_height((height + GAP) * count - GAP)
        .auto_shrink([false, !stable]);
    if let Some(selected) = initial {
        let first = selected.saturating_sub(count as usize / 2);
        area = area.vertical_scroll_offset(first as f32 * (height + GAP));
    }
    area.show(ui, draw);
}

pub(super) fn item(ui: &mut Ui, name: &str, subtitle: Option<&str>, chosen: bool) -> Response {
    let h = if subtitle.is_some() {
        PROFILE_HEIGHT
    } else {
        HEIGHT
    };
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), h), Sense::click());
    let response = response.on_hover_cursor(egui::CursorIcon::PointingHand);
    response.widget_info(|| {
        egui::WidgetInfo::selected(
            egui::WidgetType::SelectableLabel,
            ui.is_enabled(),
            chosen,
            name,
        )
    });
    if response.is_pointer_button_down_on() {
        ui.painter()
            .rect_filled(rect, 7, mix(hover_color(), text_color(), 0.10));
    } else if chosen || response.hovered() || response.has_focus() {
        ui.painter()
            .rect_filled(rect, 7, if chosen { hover_color() } else { row() });
    }
    if chosen {
        paint_action_icon(ui, rect.right_center() - vec2(15., 0.), "Готово", accent());
    }
    let mut origin = rect.left_center() + vec2(8., 0.);
    let detail = subtitle
        .map(|value| names::compact_name(ui.painter(), value, (rect.width() - 36.).max(0.), 12.));
    if let Some(subtitle) = detail.as_deref() {
        ui.painter().text(
            origin + vec2(0., 9.),
            Align2::LEFT_CENTER,
            subtitle,
            FontId::proportional(12.),
            muted(),
        );
        origin.y -= 8.;
    }
    let title = short_name(ui.painter(), name, rect.width() - 36.);
    name_text(
        ui.painter(),
        origin,
        &title,
        14.,
        if chosen { accent() } else { text_color() },
    );
    if title != name || detail.as_deref() != subtitle {
        response.on_hover_text(subtitle.map_or_else(|| name.to_owned(), |v| format!("{name}\n{v}")))
    } else {
        response
    }
}

pub(super) fn list_picker(ui: &mut Ui, key: &str, names: &[String], index: &mut usize) {
    if names.is_empty() {
        *index = 0;
        ui.add_enabled_ui(false, |ui| {
            ui.label("—");
        });
        return;
    }
    *index = (*index).min(names.len() - 1);
    let id = ui.make_persistent_id(key);
    let (_, response) = ui.allocate_exact_size(vec2(ui.available_width(), 40.), Sense::click());
    let response = response.on_hover_cursor(egui::CursorIcon::PointingHand);
    response.widget_info(|| {
        egui::WidgetInfo::labeled(
            egui::WidgetType::ComboBox,
            ui.is_enabled(),
            names[*index].as_str(),
        )
    });
    if response.clicked() {
        ui.memory_mut(|m| m.toggle_popup(id));
    }
    trigger(ui, &response, id, None, &names[*index], true);
    popup(ui, id, &response, egui::AboveOrBelow::Below, |ui| {
        list(
            ui,
            Rows::Standard,
            response.clicked().then_some(*index),
            |ui| {
                for (i, name) in names.iter().enumerate() {
                    if item(ui, name, None, i == *index).clicked() {
                        *index = i;
                        ui.memory_mut(|m| m.close_popup());
                    }
                }
            },
        );
    });
}
