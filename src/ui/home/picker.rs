use super::*;
#[derive(Clone, Copy)]
pub(super) struct Picker {
    pub id: egui::Id,
    pub point: egui::Pos2,
    pub enabled: bool,
}

impl Desktop {
    pub(super) fn pick_home_node(&mut self, index: usize, n: usize) {
        if self.focus_subscription(index) {
            self.home.resume = false;
            self.select_vless_node(index, n, self.client.tunnel.is_some());
        }
    }

    pub(super) fn quick_nodes(&mut self, ui: &mut Ui, picker: Picker, index: usize) {
        let profile = &self.client.profiles.entries[index];
        let Some(sub) = &profile.subscription else {
            return;
        };
        let Some(node) = sub.nodes.get(sub.selected) else {
            return;
        };
        let id = crate::vless::probe_id(profile);
        let caption = local("Узел подписки", "Subscription node");
        let measured = self.latency.values.get(&(id, sub.selected)).copied();
        let name = node.name.clone();
        let button = self.quick_button(ui, picker, 248., caption, &name);
        if let Some(delay) = measured {
            ui.painter().text(
                picker.point + vec2(90., -10.),
                Align2::RIGHT_CENTER,
                latency_label(delay),
                FontId::proportional(12.),
                latency_color(delay),
            );
        }
        let mut pick = None;
        if let Some(mut button) = button {
            button.rect.min.x = button.rect.right() - 344.;
            let sub = self.client.profiles.entries[index]
                .subscription
                .as_ref()
                .unwrap();
            dropdown::popup(ui, picker.id, &button, egui::AboveOrBelow::Above, |ui| {
                let search = sub.nodes.len() > 5;
                if search {
                    text_input(
                        ui,
                        egui::TextEdit::singleline(&mut self.home.search)
                            .hint_text(local("Поиск узла", "Search nodes"))
                            .font(FontId::proportional(13.)),
                    );
                }
                let query = self.home.search.trim().to_lowercase();
                dropdown::list(
                    ui,
                    dropdown::Rows::Profiles { search },
                    button.clicked().then_some(sub.selected),
                    |ui| {
                        let mut found = false;
                        for (n, node) in sub.nodes.iter().enumerate() {
                            if !query.is_empty()
                                && !node.name.to_lowercase().contains(&query)
                                && !node.endpoint.to_lowercase().contains(&query)
                            {
                                continue;
                            }
                            found = true;
                            let key = (id, n);
                            let endpoint = short_name(ui.painter(), &node.endpoint, 195.);
                            let detail = if let Some(delay) = self.latency.values.get(&key) {
                                format!("{} · {endpoint}", latency_label(*delay))
                            } else if self.latency.active.contains(&key) {
                                format!("{}… · {endpoint}", tr("Проверка"))
                            } else {
                                endpoint
                            };
                            if dropdown::item(ui, &node.name, Some(&detail), n == sub.selected)
                                .on_hover_text(node_hint(
                                    node,
                                    self.latency.values.get(&key).copied().flatten(),
                                ))
                                .clicked()
                            {
                                ui.memory_mut(|m| m.close_popup());
                                if n != sub.selected {
                                    pick = Some(n);
                                }
                            }
                        }
                        if !found {
                            ui.colored_label(muted(), local("Узлы не найдены", "No nodes found"));
                        }
                    },
                );
            });
        }
        if let Some(n) = pick {
            if self.client.tunnel.is_some() {
                self.home.confirm = Some(Switch::Node(index, n));
            } else {
                self.pick_home_node(index, n);
            }
        }
        self.subscription_table(
            ui,
            index,
            picker.point.y + 36.,
            picker.enabled && !ui.memory(|m| m.any_popup_open()),
        );
    }

    fn quick_button(
        &mut self,
        ui: &mut Ui,
        picker: Picker,
        width: f32,
        caption: &str,
        value: &str,
    ) -> Option<Response> {
        let Picker { id, point, enabled } = picker;
        let rect = Rect::from_center_size(point, vec2(width, 54.));
        let mut button = ui.interact(
            rect,
            id.with("button"),
            if enabled {
                Sense::click()
            } else {
                Sense::hover()
            },
        );
        button.widget_info(|| {
            egui::WidgetInfo::labeled(
                egui::WidgetType::ComboBox,
                enabled,
                format!("{caption} · {value}"),
            )
        });
        if enabled {
            button = button.on_hover_cursor(egui::CursorIcon::PointingHand);
        }
        if button.clicked() {
            self.home.search.clear();
            self.home.confirm = None;
            ui.memory_mut(|m| m.toggle_popup(id));
        }
        let open = ui.memory(|m| m.is_popup_open(id));
        if open && (!enabled || !self.home.visible || self.new_profile_editor.is_some()) {
            ui.memory_mut(|m| m.close_popup());
            return None;
        }
        dropdown::trigger(ui, &button, id, Some(caption), value, enabled);
        if !open {
            return None;
        }

        Some(button)
    }
    pub(super) fn quick_methods(
        &mut self,
        ui: &mut Ui,
        picker: Picker,
        method: &str,
        current: Option<usize>,
        options: &[Method],
    ) {
        let Some(button) = self.quick_button(
            ui,
            Picker {
                enabled: picker.enabled && options.iter().any(|m| m.label() != method),
                ..picker
            },
            176.,
            local("Протокол", "Protocol"),
            method,
        ) else {
            return;
        };
        let Some(index) = current else { return };
        let connected = self.client.tunnel.is_some();
        let mut chosen = None;
        dropdown::popup(ui, picker.id, &button, egui::AboveOrBelow::Above, |ui| {
            let labels: Vec<_> = options.iter().map(|option| option.label()).collect();
            let width = widest_label(ui, &FontId::proportional(14.), &labels) + 48.;
            ui.set_width(ui.available_width().max(width));
            for &option in options {
                let selected = option.label() == method;
                let response = dropdown::item(ui, option.label(), None, selected);
                if response.clicked() {
                    if selected {
                        ui.memory_mut(|m| m.close_popup());
                    } else if connected {
                        ui.memory_mut(|m| m.close_popup());
                        self.home.confirm = Some(Switch::Protocol(index, option));
                    } else {
                        chosen = Some(option);
                    }
                }
            }
        });
        if let Some(next) = chosen {
            ui.memory_mut(|m| m.close_popup());
            if let Err(error) = self.apply_home_method(index, next) {
                self.client.report(Err(error), None);
            }
        }
    }

    pub(super) fn choose_home_profile(&mut self, i: usize) {
        if let Err(e) = self.client.select(Some(i)) {
            self.client.report(Err(e), None);
            return;
        }
        self.home.resume = false;
        self.discard_routing();
        if self.client.profiles.entries[i].preferred.is_none() {
            self.remember_method(i, PreferredMethod::Native);
        }
        self.restore_method(i);
        self.profile_search.clear();
        self.profile_tab = ProfileTab::Connection;
        if self.client.tunnel.is_some() {
            self.switch_home_connection(i, self.preferred_method(i));
        }
    }

    pub(super) fn switch_home_connection(&mut self, index: usize, next: Method) {
        if self.client.dirty() || self.client.directory.is_err() {
            self.client.report(
                Err(local(
                    "Проверьте настройки профиля перед переключением.",
                    "Check profile settings before switching.",
                )
                .into()),
                None,
            );
            return;
        }
        self.request_switch(index, None);
        if self.pending_switch.is_some() {
            self.home.pending_method = Some(next);
        }
    }

    pub(super) fn quick_profiles(
        &mut self,
        ui: &mut Ui,
        picker: Picker,
        name: &str,
        method: &str,
        current: Option<usize>,
    ) {
        let Some(mut button) = self.quick_button(ui, picker, 208., tr("Профиль"), name)
        else {
            return;
        };
        let mut chosen = None;
        button.rect.max.x = button.rect.left() + 332.;
        let mut add = false;
        let entries = &self.client.profiles.entries;
        let labels: Vec<_> = (0..entries.len())
            .map(|i| self.preferred_method(i).label())
            .collect();
        let connected = self.client.tunnel.is_some();
        dropdown::popup(ui, picker.id, &button, egui::AboveOrBelow::Above, |ui| {
            if entries.len() > 5 {
                text_input(
                    ui,
                    egui::TextEdit::singleline(&mut self.home.search)
                        .hint_text(tr("Поиск профилей"))
                        .font(FontId::proportional(13.)),
                );
            }
            let query = self.home.search.trim().to_lowercase();
            dropdown::list(
                ui,
                dropdown::Rows::Profiles {
                    search: entries.len() > 5,
                },
                current.filter(|_| button.clicked()),
                |ui| {
                    let mut found = false;
                    for (i, item) in entries.iter().enumerate() {
                        if !query.is_empty()
                            && !item.name.to_lowercase().contains(&query)
                            && !item.connection.server.to_lowercase().contains(&query)
                        {
                            continue;
                        }
                        found = true;
                        let selected = current == Some(i);
                        let response = dropdown::item(
                            ui,
                            &item.name,
                            Some(if selected { method } else { labels[i] }),
                            selected,
                        );
                        if response
                            .on_hover_text(format!("{} · {}", item.name, item.connection.server))
                            .clicked()
                        {
                            if selected {
                                ui.memory_mut(|m| m.close_popup());
                            } else if connected {
                                ui.memory_mut(|m| m.close_popup());
                                self.home.confirm = Some(Switch::Profile(i));
                            } else {
                                chosen = Some(i);
                            }
                        }
                    }
                    if !found {
                        ui.colored_label(muted(), tr("Профили не найдены"));
                    }
                },
            );
            if self.client.directory.is_ok() && self.home.demo.is_none() {
                divider(ui);
                add = compact_pill(ui, "Новый профиль", ui.available_width(), false).clicked();
            }
        });
        if chosen.is_some() || add {
            ui.memory_mut(|m| m.close_popup());
            self.home.confirm = None;
            self.home.search.clear();
            if let Some(i) = chosen {
                self.choose_home_profile(i);
            } else {
                self.new_profile();
            }
        }
    }
}
