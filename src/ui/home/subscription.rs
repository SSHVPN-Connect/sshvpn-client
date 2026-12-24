use super::*;

impl Desktop {
    pub(in crate::ui) fn expanded_subscription(&mut self, ui: &mut Ui) -> bool {
        let Some(index) = self.home.expanded_nodes else {
            return false;
        };
        let Some(profile) = self
            .client
            .profiles
            .entries
            .get(index)
            .filter(|p| p.subscription.is_some() && p.mode == Mode::Vless)
        else {
            self.home.expanded_nodes = None;
            self.home.confirm = None;
            return false;
        };
        let sub = profile.subscription.as_ref().unwrap();
        let current = sub.selected;
        let active = self.client.tunnel.is_some();
        let here = active
            && self
                .client
                .active_profile
                .as_ref()
                .is_some_and(|p| p.index == Some(index) && p.mode == Mode::Vless);
        let pending = self.client.tunnel.as_ref().is_some_and(|t| !t.is_ready());
        let enabled = !self.closing
            && !self.setup_pending()
            && !self.client.editing
            && self.client.disconnecting.is_none()
            && self.pending_switch.is_none()
            && !pending;
        let rect = ui.max_rect();
        let top = rect.top() + 14.;
        let left = rect.left() + 20.;
        let mut header = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(Rect::from_min_size(
                    pos2(left, top),
                    vec2(rect.width() - 40., 40.),
                ))
                .layout(Layout::left_to_right(Align::Center)),
        );
        let back = compact_pill(&mut header, local("Назад", "Back"), 100., false);
        let p = ui.painter();
        let x = left + 116.;
        let width = rect.width() - 344.;
        let title = format!("{} · {}", tr("Узлы подписки"), profile.name);
        name_text(
            p,
            pos2(x, top + 10.),
            &compact_name(p, &title, width, 16.),
            16.,
            text_color(),
        );
        if let Some(node) = sub.nodes.get(current) {
            let state = if here && pending {
                tr("Подключение…")
            } else if here {
                tr("Подключено")
            } else {
                local("Выбран", "Selected")
            };
            let detail = format!("{state} · {}", node.name);
            name_text(
                p,
                pos2(x, top + 31.),
                &compact_name(p, &detail, width, 12.),
                12.,
                if here { mint() } else { muted() },
            );
        }
        let action = header
            .with_layout(Layout::right_to_left(Align::Center), |ui| {
                let label = if here && pending {
                    local("Отменить", "Cancel")
                } else if here {
                    "Отключить"
                } else if active {
                    local("Переключить", "Switch")
                } else {
                    "Подключить"
                };
                ui.add_enabled_ui(enabled || (here && pending && !self.closing), |ui| {
                    compact_pill(ui, label, 166., !here)
                })
                .inner
                .clicked()
            })
            .inner;
        let escape = self.home.confirm.is_none()
            && !self.client.editing
            && ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape));
        if back.clicked() || (escape && self.home.node_query.is_empty()) {
            self.home.expanded_nodes = None;
            self.home.confirm = None;
            ui.ctx().request_repaint();
            return true;
        }
        if escape {
            self.home.node_query.clear();
        }
        if action {
            if here {
                self.change_connection(None);
            } else if active {
                self.home.confirm = Some(Switch::Node(index, current));
            } else if self.focus_subscription(index) {
                self.home.resume = false;
                self.select_vless_node(index, current, true);
            }
        }
        self.subscription_table(ui, index, top + 54., enabled);
        if let Some(Switch::Node(i, n)) = self.home.confirm {
            let next = self.client.profiles.entries[index]
                .subscription
                .as_ref()
                .and_then(|s| s.nodes.get(n));
            let from = self.client.active_profile.as_ref().map(|a| a.name.as_str());
            if let Some((node, source)) = next.zip(from).filter(|_| i == index && active && enabled)
            {
                let from = self.client.profiles.entries[index]
                    .subscription
                    .as_ref()
                    .filter(|_| here)
                    .and_then(|s| s.nodes.get(s.selected))
                    .map_or(source, |n| n.name.as_str());
                if let Some(accept) = switch_dialog(
                    ui.ctx(),
                    local("Сменить узел?", "Switch node?"),
                    from,
                    &node.name,
                ) {
                    self.home.confirm = None;
                    if accept {
                        self.pick_home_node(index, n);
                    }
                }
            } else {
                self.home.confirm = None;
            }
        }
        true
    }

    fn subscription_table(&mut self, parent: &mut Ui, index: usize, top: f32, enabled: bool) {
        let screen = parent.max_rect();
        let width = screen.width() - 40.;
        let left = screen.center().x - width / 2.;
        let bounds = Rect::from_min_max(pos2(left, top), pos2(left + width, screen.bottom() - 8.));
        let mut panel = parent.new_child(
            egui::UiBuilder::new()
                .id_salt(("subscription", index))
                .max_rect(bounds)
                .layout(Layout::top_down(Align::Min)),
        );
        let ui = &mut panel;
        ui.set_clip_rect(bounds.intersect(parent.clip_rect()));
        ui.spacing_mut().item_spacing.y = 0.;
        let Some(sub) = &self.client.profiles.entries[index].subscription else {
            return;
        };
        let source = (
            index,
            crate::vless::probe_id(&self.client.profiles.entries[index]),
        );
        if self.home.node_source != Some(source) {
            self.home.node_source = Some(source);
            self.home.node_query.clear();
            self.home.ping_sort = 0;
        }
        let count = sub.nodes.len();
        let table = ui.available_rect_before_wrap();
        ui.painter().rect(
            table,
            10,
            rail(),
            Stroke::new(1_f32, border()),
            StrokeKind::Inside,
        );
        let search_width = width - 360.;
        let clearable = !self.home.node_query.is_empty();
        let mut search = ui.new_child(egui::UiBuilder::new().id_salt("node-search").max_rect(
            Rect::from_min_size(
                table.min + vec2(8., 7.),
                vec2(search_width - if clearable { 42. } else { 0. }, 38.),
            ),
        ));
        let search_box = text_input(
            &mut search,
            egui::TextEdit::singleline(&mut self.home.node_query)
                .hint_text(RichText::new(local("Поиск по узлам", "Search nodes")).color(muted()))
                .font(FontId::proportional(13.))
                .min_size(vec2(0., 18.)),
        );
        if clearable {
            let rect =
                Rect::from_min_size(table.min + vec2(search_width - 28., 8.), vec2(36., 36.));
            let mut clear = ui.new_child(
                egui::UiBuilder::new()
                    .id_salt("clear-search")
                    .max_rect(rect),
            );
            let (r, button) = toolbar_button(&mut clear, local("Очистить поиск", "Clear search"));
            paint_action_icon(&clear, r.center(), "×", muted());
            if button.clicked() {
                self.home.node_query.clear();
                search_box.request_focus();
            }
        }
        let query = self.home.node_query.trim().to_lowercase();
        ui.add_space(6.);
        ui.add_enabled_ui(enabled, |ui| {
            right_actions(ui, |ui| {
                ui.add_space(8.);
                self.vless_actions(ui, index, self.client.can_edit_profile(index));
            });
        });
        ui.add_space(6.);
        let (header, _) = ui.allocate_exact_size(vec2(width, 26.), Sense::hover());
        ui.painter().rect_filled(header, 0, row());
        let address = left + width * 0.49;
        let right = table.right() - 22.;
        let sort = ui
            .interact(
                Rect::from_min_max(header.right_top() - vec2(125., 0.), header.max),
                ui.id().with("ping-sort"),
                Sense::click(),
            )
            .on_hover_cursor(egui::CursorIcon::PointingHand);
        if enabled && sort.clicked() {
            self.home.ping_sort = match self.home.ping_sort {
                0 => 1,
                1 => -1,
                _ => 0,
            };
        }
        let order = self.home.ping_sort;
        let profile = &self.client.profiles.entries[index];
        let sub = profile.subscription.as_ref().unwrap();
        let id = source.1;
        let mut indices: Vec<_> = (0..count)
            .filter(|&n| {
                let node = &sub.nodes[n];
                query.is_empty()
                    || node.name.to_lowercase().contains(&query)
                    || node.endpoint.to_lowercase().contains(&query)
            })
            .collect();
        let total = if query.is_empty() {
            count.to_string()
        } else {
            format!("{} / {count}", indices.len())
        };
        let title = format!("{} · {total}", local("Узел", "Node"));
        for (x, label) in [
            (left + 38., title.as_str()),
            (address, local("Адрес", "Address")),
        ] {
            ui.painter().text(
                pos2(x, header.center().y),
                Align2::LEFT_CENTER,
                label,
                FontId::proportional(12.),
                muted(),
            );
        }
        ui.painter().text(
            pos2(right, header.center().y),
            Align2::RIGHT_CENTER,
            format!(
                "{} {}",
                local("Пинг", "Ping"),
                match order {
                    1 => "↑",
                    -1 => "↓",
                    _ => "↕",
                }
            ),
            FontId::proportional(12.),
            if sort.hovered() { accent() } else { muted() },
        );
        if order != 0 {
            indices.sort_by_key(
                |&n| match self.latency.values.get(&(id, n)).copied().flatten() {
                    Some(m) => (
                        false,
                        if order > 0 {
                            m.https_ms
                        } else {
                            u128::MAX - m.https_ms
                        },
                    ),
                    None => (true, 0),
                },
            );
        }
        if indices.is_empty() {
            ui.painter().text(
                ui.available_rect_before_wrap().center(),
                Align2::CENTER_CENTER,
                local("Узлы не найдены", "No nodes found"),
                FontId::proportional(14.),
                muted(),
            );
            return;
        }
        let h = (screen.height() / 18.).clamp(34., 42.);
        let mut pick = None;
        ui.spacing_mut().scroll.floating = false;
        ui.spacing_mut().scroll.bar_width = 5.;
        let mut list = egui::ScrollArea::vertical().id_salt(("nodes", index, id, order));
        if search_box.changed() || sort.clicked() || (clearable && query.is_empty()) {
            list = list.vertical_scroll_offset(0.);
        }
        list.auto_shrink([false, false])
            .max_height(ui.available_height() - 4.)
            .show_rows(ui, h, indices.len(), |ui, range| {
                for &n in &indices[range] {
                    let node = &sub.nodes[n];
                    let chosen = n == sub.selected;
                    let (r, response, hover) =
                        control(ui, vec2(ui.available_width(), h), &node.name);
                    let p = ui.painter();
                    let y = r.center().y;
                    if chosen || hover > 0. {
                        p.rect_filled(
                            r,
                            4,
                            if chosen {
                                palette(0x203b35, 0xe4f3df)
                            } else {
                                row()
                            },
                        );
                    }
                    if chosen {
                        paint_action_icon(ui, pos2(left + 18., y), "Готово", accent());
                    }
                    let title = compact_name(p, &node.name, address - left - 52., 13.);
                    name_text(
                        p,
                        pos2(left + 38., y),
                        &title,
                        13.,
                        if chosen { accent() } else { text_color() },
                    );
                    let host = compact_name(p, &node.endpoint, right - address - 110., 12.);
                    p.text(
                        pos2(address, y),
                        Align2::LEFT_CENTER,
                        host,
                        FontId::proportional(12.),
                        muted(),
                    );
                    let key = (id, n);
                    let result = self.latency.values.get(&key);
                    let pos = pos2(right, y);
                    if let Some(value) = result {
                        p.text(
                            pos,
                            Align2::RIGHT_CENTER,
                            latency_label(*value),
                            FontId::proportional(13.),
                            latency_color(*value),
                        );
                    } else if self.latency.active.contains(&key) {
                        activity_icon(ui, pos - vec2(8., 0.));
                    } else {
                        p.text(
                            pos,
                            Align2::RIGHT_CENTER,
                            if self.latency.checking(profile) {
                                "…"
                            } else {
                                "—"
                            },
                            FontId::proportional(12.),
                            muted(),
                        );
                    }
                    p.line_segment(
                        [r.left_bottom(), r.right_bottom()],
                        Stroke::new(0.5_f32, border()),
                    );
                    let response =
                        response.on_hover_text(node_hint(node, result.copied().flatten()));
                    if enabled && (response.double_clicked() || response.clicked()) {
                        pick = Some((n, response.double_clicked()));
                    }
                }
            });
        let current = sub.selected;
        if let Some((n, connect)) = pick {
            if self.client.tunnel.is_some() {
                if n != current
                    || self.client.active_profile.as_ref().and_then(|p| p.index) != Some(index)
                {
                    self.home.confirm = Some(Switch::Node(index, n));
                }
            } else if connect && self.focus_subscription(index) {
                self.home.resume = false;
                self.select_vless_node(index, n, true);
            } else if n != current {
                self.pick_home_node(index, n);
            }
        }
    }
}
