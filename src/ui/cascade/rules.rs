use super::*;

#[derive(Default)]
pub(super) struct SharedDraft {
    id: Option<String>,
    selected: Vec<String>,
    balanced: bool,
}

fn move_button(ui: &mut Ui, up: bool, enabled: bool) -> bool {
    let tip = if up {
        l("Выше", "Move up")
    } else {
        l("Ниже", "Move down")
    };
    ui.add_enabled_ui(enabled, |ui| {
        let (r, response) = icon_button(ui, tip, false);
        let c = r.center();
        let d = if up { -1. } else { 1. };
        let stroke = egui::Stroke::new(
            1.6_f32,
            if enabled {
                text_color()
            } else {
                muted().gamma_multiply(0.42)
            },
        );
        let tip = c + vec2(0., 6. * d);
        ui.painter()
            .line_segment([c - vec2(0., 6. * d), tip], stroke);
        for x in [-5., 5.] {
            ui.painter().line_segment([tip, c + vec2(x, d)], stroke);
        }
        response.clicked()
    })
    .inner
}

pub(super) fn rule_rows(
    ui: &mut Ui,
    rules: &[Value],
    paths: &[(String, String)],
    shared: bool,
) -> Option<Value> {
    let mut action = None;
    for (i, rule) in rules.iter().enumerate() {
        let id = s(&rule["id"]);
        let title = pools::rule_title(rule, paths);
        ui.push_id((shared,id),|ui|{
            rounded(rail(),10,8).show(ui,|ui|{
                ui.set_min_width(ui.available_width());
                let narrow=shared && ui.available_width()<430.;
                let heading=|ui:&mut Ui|{
                    if shared {field_label(ui,&(i+1).to_string());}
                    ui.add(egui::Label::new(&title).truncate()).on_hover_text(&title);
                };
                if narrow {ui.horizontal(|ui|{heading(ui);});}
                action_row(ui,|ui|{
                    ui.with_layout(Layout::right_to_left(Align::Center),|ui|{
                        if exit_action(ui,"Удалить",true).clicked(){
                            let mut req=json!({"op":if shared{"shared_delete"}else{"delete"},"id":id});
                            if shared || rule["external"]==true {
                                req["summary"]=json!(format!("{}\n{}",title,l("AWG-Router удалит правило и списки, которые больше нигде не используются.","AWG-Router removes this rule and any lists no longer used.")));
                            }
                            action=Some(req);
                        }
                        if shared {
                            if exit_action(ui,"Редактировать",false).clicked(){action=Some(json!({"op":"open_editor","id":id}));}
                            if move_button(ui,false,i+1<rules.len()){action=Some(json!({"op":"shared_move","id":id,"step":1}));}
                            if move_button(ui,true,i>0){action=Some(json!({"op":"shared_move","id":id,"step":-1}));}
                        }
                        let mut on=rule["enabled"]==true;
                        if setting_switch(ui,&title,&mut on){
                            action=Some(json!({"op":if shared{"shared_toggle"}else{"toggle"},"id":id}));
                        }
                        if !narrow {
                            ui.with_layout(Layout::left_to_right(Align::Center),|ui|{
                                if rule["external"]==true && ui.available_width()>240. {badge(ui,"AWG-Router",false);}
                                heading(ui);
                            });
                        }
                    });
                });
            });
        });
        ui.add_space(3.);
    }
    action
}

impl Panel {
    pub(super) fn shared_rules(&mut self, ui: &mut Ui) -> Option<Value> {
        let rules = rows(&self.state["shared"]);
        let mut paths = choices(&self.state);
        let mut add = false;
        divider(ui);
        action_row(ui, |ui| {
            ui.strong(l("Общие правила", "Shared rules"));
            badge(ui, &rules.len().to_string(), false);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                add = compact_pill(ui, l("+ Правило", "+ Rule"), 126., false).clicked();
            });
        });
        let own = rows(&self.state["clients"])
            .iter()
            .find(|c| c["current"] == true);
        field_label(
            ui,
            if own.is_some_and(|c| c["inherits_rules"] == false) {
                l("Этот профиль использует личные правила. Общие действуют для остальных устройств без личных правил.","This profile uses personal rules. Shared rules apply to devices without their own rules.")
            } else {
                l(
                    "Для устройств без личных правил. Срабатывает первое совпадение.",
                    "Devices without personal rules use the first match.",
                )
            },
        );
        ui.add_space(6.);
        paths[1].1 = l("Блокировать адрес", "Block destination").into();
        let mut action = rule_rows(ui, rules, &paths, true);
        let editing = action
            .as_ref()
            .is_some_and(|req| req["op"] == "open_editor");
        if add || editing {
            let rule = action
                .take()
                .and_then(|req| rules.iter().find(|r| r["id"] == req["id"]));
            let balanced = rule.is_some_and(|r| !rows(&r["balance"]).is_empty());
            self.rule_path = if balanced {
                paths.len()
            } else {
                paths
                    .iter()
                    .position(|p| rule.is_some_and(|r| r["path"] == p.0))
                    .unwrap_or(0)
            };
            self.shared_editor = Some(SharedDraft {
                id: rule.map(|r| s(&r["id"]).to_owned()),
                selected: rule
                    .map(|r| rows(&r["lists"]).iter().map(|k| s(k).to_owned()).collect())
                    .unwrap_or_default(),
                balanced,
            });
            self.kind = if editing { 3 } else { 0 };
            self.source.clear();
            self.add_rule = true;
        }
        let paths = choices(&self.state);
        let mut names: Vec<_> = paths.iter().map(|p| p.1.clone()).collect();
        let current = if self.state["balance"] == true {
            names.push(l("Балансировка", "Load balancing").to_owned());
            paths.len()
        } else {
            paths
                .iter()
                .position(|p| self.state["default"] == p.0)
                .unwrap_or(0)
        };
        let mut selected = current;
        field_label(ui, l("Выход по умолчанию", "Default exit"));
        dropdown::list_picker(ui, "shared-default", &names, &mut selected);
        if selected != current && selected < paths.len() {
            let mut summary = format!("{} → {}", names[current], names[selected]);
            if self.state["balance"] == true {
                summary.push_str(l(
                    "\nБалансировка будет отключена.",
                    "\nLoad balancing will be disabled.",
                ));
            }
            if paths[selected].0 == "block" {
                summary.push_str(l(
                    "\nТрафик без совпадений будет заблокирован.",
                    "\nUnmatched traffic will be blocked.",
                ));
            }
            action =
                Some(json!({"op":"shared_default","path":paths[selected].0,"summary":summary}));
        }
        if self.state["legacy_rules"] == true {
            right_actions(ui, |ui| {
                if compact_pill(ui, l("Отключить все", "Disable all"), 160., false).clicked()
                {
                    action = Some(
                        json!({"op":"disable_shared","summary":l("Отключить все общие правила? Личные правила сохранятся.","Disable all shared rules? Personal rules will be kept.")}),
                    );
                }
            });
        }
        action
    }
    pub(super) fn rule_dialog(&mut self, ctx: &egui::Context) -> Option<Value> {
        let guest = self.state["guest"] == true;
        let shared = self.shared_editor.is_some() && !guest;
        let editing = shared && self.shared_editor.as_ref().is_some_and(|d| d.id.is_some());
        let mut paths = choices(&self.state);
        if guest {
            paths.drain(..2);
        }
        if paths.is_empty() {
            self.add_rule = false;
            return None;
        }
        let mut names: Vec<_> = paths.iter().map(|p| p.1.clone()).collect();
        if !guest {
            names[1] = l("Блокировать адрес", "Block destination").into();
        }
        if shared && self.shared_editor.as_ref().is_some_and(|d| d.balanced) {
            names.push(l("Сохранить балансировку", "Keep balancing").into());
        }
        let mut cancel = false;
        let mut save = false;
        let modal = animated_modal(ctx, egui::Id::new("cascade-rule-editor"))
            .frame(dialog_frame())
            .show(ctx, |ui| {
                ui.set_width(492.);
                dialog_title(
                    ui,
                    if editing {
                        l("Изменить правило", "Edit rule")
                    } else if shared {
                        l("Новое общее правило", "New shared rule")
                    } else {
                        l("Новое правило", "New rule")
                    },
                    "Маршрутизация",
                );
                ui.add_space(6.);
                field_label(
                    ui,
                    if shared {
                        l(
                            "Для устройств без личных правил.",
                            "Applies to devices without personal rules.",
                        )
                    } else {
                        l("Только для этого устройства.", "Only affects this device.")
                    },
                );
                ui.add_space(10.);
                let mut types = vec![
                    l("Домен", "Domain").into(),
                    l("Сеть CIDR", "CIDR network").into(),
                ];
                let catalog = rows(&self.state["catalog"]);
                if shared {
                    types.push(l("Страна", "Country").into());
                }
                if shared && !catalog.is_empty() {
                    types.push(l("Списки панели", "Panel lists").into());
                }
                let previous = self.kind;
                field_label(ui, l("Тип адреса", "Address type"));
                dropdown::list_picker(ui, "cascade-kind", &types, &mut self.kind);
                if previous != self.kind {
                    self.source.clear();
                }
                let valid = if self.kind == 3 {
                    let draft = self.shared_editor.as_mut()?;
                    ui.scope(|ui| {
                        pools::reserve_scroll(ui);
                        egui::ScrollArea::vertical()
                            .id_salt("cascade-panel-lists")
                            .max_height(122.)
                            .show(ui, |ui| {
                                for item in catalog {
                                    let key = s(&item["id"]);
                                    let mut checked = draft.selected.iter().any(|k| k == key);
                                    let allowed = checked
                                        || !catalog.iter().any(|other| {
                                            draft.selected.iter().any(|k| other["id"] == *k)
                                                && (other["kind"] == "domains")
                                                    != (item["kind"] == "domains")
                                        });
                                    let name = match (s(&item["kind"]), s(&item["name"])) {
                                        ("country", "RU") => l("Россия", "Russia"),
                                        (_, name) => name,
                                    };
                                    ui.push_id(key, |ui| {
                                        ui.add_enabled_ui(allowed, |ui| {
                                            ui.horizontal(|ui| {
                                                if setting_switch(ui, name, &mut checked) {
                                                    if checked {
                                                        draft.selected.push(key.into());
                                                    } else {
                                                        draft.selected.retain(|k| k != key);
                                                    }
                                                }
                                                ui.add(egui::Label::new(name).truncate())
                                                    .on_hover_text(name);
                                            });
                                        });
                                    });
                                }
                            });
                    });
                    !draft.selected.is_empty()
                } else if self.kind == 2 {
                    let codes: Vec<_> = rows(&self.state["countries"])
                        .iter()
                        .map(|v| s(v).to_ascii_uppercase())
                        .collect();
                    let mut index = codes
                        .iter()
                        .position(|v| v == &self.source)
                        .unwrap_or_default();
                    field_label(ui, l("Код страны", "Country code"));
                    dropdown::list_picker(ui, "country", &codes, &mut index);
                    self.source = codes.get(index).cloned().unwrap_or_default();
                    !self.source.is_empty()
                } else {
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
                    let text = self.source.trim();
                    !text.is_empty()
                };
                field_label(ui, l("Куда направить трафик", "Send traffic through"));
                dropdown::list_picker(ui, "cascade-destination", &names, &mut self.rule_path);
                ui.add_space(12.);
                right_actions(ui, |ui| {
                    save = ui
                        .add_enabled_ui(valid, |ui| {
                            compact_pill(
                                ui,
                                if editing {
                                    l("Сохранить", "Save")
                                } else {
                                    l("Добавить правило", "Add rule")
                                },
                                188.,
                                true,
                            )
                        })
                        .inner
                        .clicked();
                    cancel = compact_pill(ui, l("Отмена", "Cancel"), 105., false).clicked();
                });
                Some(())
            });
        if !save && !cancel && !modal.should_close() {
            return None;
        }
        self.add_rule = false;
        let draft = self.shared_editor.take();
        let kind = std::mem::take(&mut self.kind);
        let source = std::mem::take(&mut self.source);
        let index = std::mem::take(&mut self.rule_path);
        if !save {
            return None;
        }
        let op = if editing {
            "shared_edit"
        } else if shared {
            "shared_add"
        } else {
            "rule"
        };
        let mut request = json!({"op":op,"path":paths.get(index).map(|p|&p.0)});
        if kind == 3 {
            request["lists"] = json!(draft.as_ref()?.selected);
        } else {
            request["kind"] = json!(match kind {
                0 => "domains",
                2 => "country",
                _ => "manual",
            });
            request["source"] = json!(source.trim());
        }
        if editing {
            let d = draft?;
            request["id"] = json!(d.id);
            let old = rows(&self.state["shared"])
                .iter()
                .find(|r| r["id"] == request["id"])?;
            if old["lists"] != request["lists"] || (d.balanced && index < paths.len()) {
                request["summary"]=json!(l("Правило изменится в панели. Неиспользуемые списки будут удалены. Выбор одного выхода заменяет балансировку правила.","The panel will remove unused lists. Selecting one exit replaces rule balancing."));
            }
        }
        Some(request)
    }
}
