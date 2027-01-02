use super::*;
use crate::ui::vless_panel::subscription_notice;

impl Desktop {
    pub(super) fn subscription_table(
        &mut self,
        parent: &mut Ui,
        index: usize,
        top: f32,
        enabled: bool,
        reveal: f32,
    ) {
        let screen = parent.max_rect();
        let width = (screen.width() - 40.).min(940.);
        let left = screen.center().x - width / 2.;
        let bounds = Rect::from_min_max(pos2(left, top), pos2(left + width, screen.bottom() - 8.));
        let mut panel = parent.new_child(
            egui::UiBuilder::new()
                .id_salt(("subscription", index))
                .max_rect(bounds)
                .layout(Layout::top_down(Align::Min)),
        );
        let ui = &mut panel;
        let mut visible = bounds;
        visible.max.y = egui::lerp(bounds.top()..=bounds.bottom(), reveal);
        ui.set_clip_rect(visible.intersect(parent.clip_rect()));
        ui.multiply_opacity(reveal);
        let enabled = enabled && reveal >= 1.;
        ui.spacing_mut().item_spacing.y = 0.;
        let Some(sub) = &self.client.profiles.entries[index].subscription else {
            return;
        };
        subscription_notice(ui, sub);
        let count = sub.nodes.len();
        let table = ui.available_rect_before_wrap();
        ui.painter().rect(
            table,
            10,
            rail(),
            Stroke::new(1_f32, border()),
            StrokeKind::Inside,
        );
        let toolbar = table.top() + 24.;
        if picker::details_button(
            ui,
            Rect::from_center_size(pos2(left + 106., toolbar), vec2(192., 36.)),
            true,
        ) && !ui.memory(|m| m.any_popup_open())
            && self.home.confirm.is_none()
        {
            self.home.details_open = false;
            ui.ctx().request_repaint();
        }
        if width >= 746. {
            ui.painter().text(
                pos2(left + 216., toolbar),
                Align2::LEFT_CENTER,
                format!("{} · {count}", tr("Узлы подписки")),
                FontId::proportional(14.),
                text_color(),
            );
        }
        ui.add_space(4.);
        ui.add_enabled_ui(enabled, |ui| {
            right_actions(ui, |ui| {
                ui.add_space(10.);
                self.vless_actions(ui, index, self.client.can_edit_profile(index));
            });
        });
        ui.add_space(4.);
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
        for (x, label) in [
            (left + 38., local("Узел", "Node")),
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
        let profile = &self.client.profiles.entries[index];
        let sub = profile.subscription.as_ref().unwrap();
        let id = crate::vless::probe_id(profile);
        let mut indices: Vec<_> = (0..count).collect();
        if order != 0 {
            indices.sort_by_key(
                |&n| match self.latency.values.get(&(id, n)).copied().flatten() {
                    Some(m) => (
                        false,
                        if order > 0 {
                            m.estimated_ms()
                        } else {
                            u128::MAX - m.estimated_ms()
                        },
                    ),
                    None => (true, 0),
                },
            );
        }
        let h = if screen.height() < 600. { 32. } else { 39. };
        let mut pick = None;
        ui.spacing_mut().scroll.floating = false;
        ui.spacing_mut().scroll.bar_width = 5.;
        egui::ScrollArea::vertical()
            .id_salt(("nodes", id, order))
            .auto_shrink([false, false])
            .max_height(ui.available_height() - 4.)
            .show_rows(ui, h, count, |ui, range| {
                for &n in &indices[range] {
                    let node = &sub.nodes[n];
                    let chosen = n == sub.selected;
                    let (r, response, hover) =
                        control(ui, vec2(ui.available_width(), h), &node.name);
                    let p = ui.painter();
                    let y = r.center().y;
                    if chosen || hover > 0. {
                        p.rect_filled(r, 4, if chosen { hover_color() } else { row() });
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
                                local("Нет замера", "Not tested")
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
                if n != current {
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
