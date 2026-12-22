use super::*;
#[derive(Clone, Copy)]
pub(super) struct Picker {
    pub id: egui::Id,
    pub point: egui::Pos2,
    pub enabled: bool,
}

impl Desktop {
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
        let k = animated_flag(ui, id.with("arrow"), open, 0.16);
        let hover = animated_flag(
            ui,
            id.with("hover"),
            enabled && (open || button.hovered() || button.has_focus()),
            0.14,
        );
        let p = ui.painter();
        p.rect(
            rect,
            14,
            mix(rail(), row(), hover),
            Stroke::new(1.0_f32, mix(border(), muted(), hover)),
            StrokeKind::Inside,
        );
        let title = compact_name(
            p,
            value,
            rect.width() - if enabled { 44. } else { 24. },
            14.,
        );
        let origin = rect.left_center() + vec2(13., 0.);
        p.text(
            origin - vec2(0., 10.),
            Align2::LEFT_CENTER,
            caption,
            FontId::proportional(12.),
            muted(),
        );
        p.text(
            origin + vec2(0., 10.),
            Align2::LEFT_CENTER,
            title,
            FontId::proportional(14.),
            text_color(),
        );
        if enabled {
            paint_menu_arrow(ui, rect.shrink(8.), 1. - k);
        }
        if !open {
            return None;
        }
        button.rect = Rect::from_center_size(
            pos2(ui.available_rect_before_wrap().center().x, point.y - 7.),
            vec2(332., 54.),
        );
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
        egui::popup::popup_above_or_below_widget(
            ui,
            picker.id,
            &button,
            egui::AboveOrBelow::Above,
            egui::popup::PopupCloseBehavior::CloseOnClickOutside,
            |ui| {
                ui.spacing_mut().item_spacing.y = 5.;
                for &option in options {
                    let selected = option.label() == method;
                    let (r, response, hover) =
                        control(ui, vec2(ui.available_width(), 40.), option.label());
                    let p = ui.painter();
                    p.rect_filled(
                        r,
                        9,
                        mix(if selected { hover_color() } else { rail() }, row(), hover),
                    );
                    p.text(
                        r.left_center() + vec2(12., 0.),
                        Align2::LEFT_CENTER,
                        option.label(),
                        FontId::proportional(14.),
                        text_color(),
                    );
                    if selected {
                        paint_action_icon(ui, r.right_center() - vec2(20., 0.), "Готово", accent());
                    }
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
            },
        );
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
        let Some(button) = self.quick_button(ui, picker, 208., tr("Профиль"), name) else {
            return;
        };
        let mut chosen = None;
        let mut add = false;
        let entries = &self.client.profiles.entries;
        let labels: Vec<_> = (0..entries.len())
            .map(|i| self.preferred_method(i).label())
            .collect();
        let connected = self.client.tunnel.is_some();
        egui::popup::popup_above_or_below_widget(
            ui,
            picker.id,
            &button,
            egui::AboveOrBelow::Above,
            egui::popup::PopupCloseBehavior::CloseOnClickOutside,
            |ui| {
                ui.spacing_mut().item_spacing.y = 5.;
                if entries.len() > 5 {
                    text_input(
                        ui,
                        egui::TextEdit::singleline(&mut self.home.search)
                            .hint_text(tr("Поиск профилей"))
                            .font(FontId::proportional(13.)),
                    );
                }
                let query = self.home.search.trim().to_lowercase();
                egui::ScrollArea::vertical()
                    .id_salt("quick-list")
                    .max_height(if entries.len() > 5 { 180. } else { 218. })
                    .auto_shrink([false, entries.len() <= 5])
                    .show(ui, |ui| {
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
                            let (row_rect, response, hover) =
                                control(ui, vec2(ui.available_width(), 48.), &item.name);
                            let p = ui.painter();
                            p.rect_filled(
                                row_rect,
                                9,
                                mix(if selected { hover_color() } else { rail() }, row(), hover),
                            );
                            let origin = row_rect.left_center() + vec2(12., 0.);
                            let title = short_name(p, &item.name, row_rect.width() - 54.);
                            p.text(
                                origin - vec2(0., 9.),
                                Align2::LEFT_CENTER,
                                title,
                                FontId::proportional(14.),
                                text_color(),
                            );
                            p.text(
                                origin + vec2(0., 10.),
                                Align2::LEFT_CENTER,
                                if selected { method } else { labels[i] },
                                FontId::proportional(12.),
                                muted(),
                            );
                            if selected {
                                paint_action_icon(
                                    ui,
                                    row_rect.right_center() - vec2(20., 0.),
                                    "Готово",
                                    accent(),
                                );
                            }
                            if response
                                .on_hover_text(format!(
                                    "{} · {}",
                                    item.name, item.connection.server
                                ))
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
                    });
                if self.client.directory.is_ok() && self.home.demo.is_none() {
                    divider(ui);
                    add = compact_pill(ui, "Новый профиль", ui.available_width(), false).clicked();
                }
            },
        );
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
