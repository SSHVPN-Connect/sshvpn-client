use super::*;

impl Panel {
    pub(super) fn rule_dialog(&mut self, ctx: &egui::Context) -> Option<Value> {
        let personal = self.state["guest"] == true;
        let mut paths = choices(&self.state);
        if personal {
            paths.drain(..2);
        }
        if paths.is_empty() {
            self.add_rule = false;
            return None;
        }
        let mut names: Vec<_> = paths.iter().map(|p| p.1.clone()).collect();
        if !personal {
            names[1] = l("Блокировать доступ к адресу", "Block this destination").into();
        }
        self.rule_path = self.rule_path.min(paths.len() - 1);
        let mut save = false;
        let mut cancel = false;
        let modal = animated_modal(ctx, egui::Id::new("cascade-rule-editor"))
            .frame(dialog_frame())
            .show(ctx, |ui| {
                ui.set_width(492.);
                dialog_title(ui, l("Новое правило", "New rule"), "Маршрутизация");
                ui.add_space(6.);
                field_label(
                    ui,
                    l("Только для этого устройства.", "Only affects this device."),
                );
                ui.add_space(10.);
                let previous = self.kind;
                ui.columns(2, |cols| {
                    let ui = &mut cols[0];
                    field_label(ui, l("Тип адреса", "Address type"));
                    dropdown::list_picker(
                        ui,
                        "cascade-kind",
                        &[
                            l("Домен", "Domain").into(),
                            l("Сеть CIDR", "CIDR network").into(),
                        ],
                        &mut self.kind,
                    );
                    if previous != self.kind {
                        self.source.clear();
                    }
                    let ui = &mut cols[1];
                    field(
                        ui,
                        if self.kind == 0 {
                            l("Домен", "Domain")
                        } else {
                            l("Адрес сети", "Network address")
                        },
                        &mut self.source,
                        if self.kind == 0 {
                            "example.org"
                        } else {
                            "192.0.2.0/24"
                        },
                        false,
                    );
                });
                field_label(ui, l("Куда направить трафик", "Send traffic through"));
                dropdown::list_picker(ui, "cascade-destination", &names, &mut self.rule_path);

                ui.add_space(12.);
                right_actions(ui, |ui| {
                    save = ui
                        .add_enabled_ui(!self.source.trim().is_empty(), |ui| {
                            compact_pill(ui, l("Добавить правило", "Add rule"), 188., true)
                        })
                        .inner
                        .clicked();
                    cancel = compact_pill(ui, l("Отмена", "Cancel"), 105., false).clicked();
                });
            });
        if save || cancel || modal.should_close() {
            self.add_rule = false;
            let source = self.source.trim().to_owned();
            let req=save.then(||json!({"op":"rule","kind":if self.kind==0{"domains"}else{"manual"},"source":source,"name":source,"path":paths[self.rule_path].0}));
            self.source.clear();
            self.kind = 0;
            self.rule_path = 0;
            return req;
        }
        None
    }
}
