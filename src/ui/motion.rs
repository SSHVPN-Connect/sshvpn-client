use super::*;

// Store identifiers only, never the field contents, clipboard or VPN material.
pub(crate) fn changed(ui: &Ui, id: egui::Id, value: impl std::hash::Hash, seconds: f64) -> f32 {
    let now = ui.input(|i| i.time);
    let pass = ui.ctx().cumulative_pass_nr();
    let value = egui::Id::new(value);
    let since = ui.data_mut(|d| {
        let since = match d.get_temp::<(egui::Id, u64, f64)>(id) {
            Some((old, last, t)) if last + 1 >= pass => {
                if value != old {
                    now
                } else {
                    t
                }
            }
            _ => now - seconds,
        };
        d.insert_temp(id, (value, pass, since));
        since
    });
    if !motion_enabled(ui.ctx()) || now - since >= seconds {
        return 0.;
    }
    ui.ctx().request_repaint();
    (1. - ((now - since) / seconds).clamp(0., 1.) as f32).powi(2)
}

pub(crate) fn mark_done(ctx: &egui::Context, id: egui::Id) {
    let until = ctx.input(|i| i.time) + 0.85;
    ctx.data_mut(|d| d.insert_temp(id, until));
    ctx.request_repaint();
}
pub(crate) fn showing_done(ui: &Ui, id: egui::Id) -> bool {
    let remaining = ui.data(|d| d.get_temp::<f64>(id)).unwrap_or_default() - ui.input(|i| i.time);
    if remaining <= 0. {
        return false;
    }
    ui.ctx()
        .request_repaint_after(Duration::from_secs_f64(remaining));
    true
}

// Collapse only the missing row's space. Deleted actions are never painted or clickable.
#[derive(Clone, Default)]
pub(crate) struct RowChange {
    ids: Vec<egui::Id>,
    pass: u64,
    since: f64,
    removed: Option<usize>,
    added: Option<usize>,
    progress: f32,
}
impl RowChange {
    pub(crate) fn track(
        ui: &Ui,
        key: impl std::hash::Hash,
        ids: impl Iterator<Item = egui::Id>,
    ) -> Self {
        let key = ui.id().with(("rows", key));
        let pass = ui.ctx().cumulative_pass_nr();
        let now = ui.input(|i| i.time);
        let ids = ids.collect::<Vec<_>>();
        let mut state = ui
            .data_mut(|d| d.remove_temp::<Self>(key))
            .unwrap_or_default();
        if state.ids != ids || state.pass + 1 < pass {
            state.removed = None;
            state.added = None;
            if state.pass + 1 >= pass && state.pass != 0 && motion_enabled(ui.ctx()) {
                let index = state
                    .ids
                    .iter()
                    .zip(&ids)
                    .take_while(|(a, b)| a == b)
                    .count();
                if state.ids.len() == ids.len() + 1 {
                    state.removed = Some(index);
                }
                if ids.len() == state.ids.len() + 1 {
                    state.added = Some(index);
                }
            }
            state.since = now;
            state.ids = ids;
        }
        state.pass = pass;
        state.progress = if motion_enabled(ui.ctx()) {
            ((now - state.since) / 0.16).clamp(0., 1.) as f32
        } else {
            1.
        };
        if state.progress < 1. && (state.added.is_some() || state.removed.is_some()) {
            ui.ctx().request_repaint();
        }
        ui.data_mut(|d| d.insert_temp(key, state.clone()));
        state
    }
    pub(crate) fn gap(&self, ui: &mut Ui, index: usize, height: f32) {
        if self.removed == Some(index) && self.progress < 1. {
            ui.add_space(height * (1. - self.progress).powi(2));
        }
    }
    pub(crate) fn entering(&self, index: usize) -> f32 {
        if self.added == Some(index) {
            (1. - self.progress).powi(2)
        } else {
            0.
        }
    }
}

pub(super) fn flag_invalid(ui: &Ui, reason: &str) {
    let label = match reason {
        "Enter a profile name." => "Имя профиля",
        "Enter a server hostname or IP address." => "Адрес SSH",
        "Enter a valid SSH username." => "Имя пользователя",
        "Select an existing private key file." => "Файл приватного ключа",
        _ if reason.contains("пароль SSH") || reason.contains("SSH password") => "Пароль SSH",
        _ => return,
    };
    let pass = ui.ctx().cumulative_pass_nr();
    let time = ui.input(|i| i.time);
    ui.data_mut(|d| d.insert_temp(ui.layer_id().id.with("invalid"), (pass, time, label)));
    ui.ctx().request_repaint();
}

pub(super) fn field_feedback(ui: &Ui, label: &str, r: &Response) {
    let key = ui.layer_id().id.with("invalid");
    let Some((pass, time, field)) = ui.data(|d| d.get_temp::<(u64, f64, &'static str)>(key)) else {
        return;
    };
    if field != label {
        return;
    }
    let elapsed = ui.input(|i| i.time) - time;
    if r.changed() || elapsed >= 1.2 {
        ui.data_mut(|d| d.remove::<(u64, f64, &'static str)>(key));
        return;
    }
    if ui.ctx().cumulative_pass_nr() == pass + 1 {
        r.request_focus();
        r.scroll_to_me(None);
    }
    let opacity = if motion_enabled(ui.ctx()) {
        (elapsed / 0.14).min((1.2 - elapsed) / 0.16).clamp(0., 1.) as f32
    } else {
        1.
    };
    ui.painter().rect_filled(
        r.rect.expand(3.),
        5,
        error_color().gamma_multiply(0.17 * opacity),
    );
    ui.ctx()
        .request_repaint_after(Duration::from_millis(if opacity < 1. { 16 } else { 100 }));
}
