use super::home::local;
use super::*;

fn subscription_notice(ui: &mut Ui, sub: &crate::vless::Subscription) {
    let Some(bytes) = &sub.announcement else {
        return;
    };
    let id = egui::Id::new(("subscription-notice", bytes));
    let text = ui
        .ctx()
        .data_mut(|d| d.get_temp::<std::sync::Arc<String>>(id))
        .unwrap_or_else(|| {
            let value = std::sync::Arc::new(crate::credentials::decrypt(bytes).unwrap_or_default());
            ui.ctx().data_mut(|d| d.insert_temp(id, value.clone()));
            value
        });
    if text.is_empty() {
        return;
    }
    let width = ui.available_width();
    let tint = palette(0xffc364, 0x885000);
    let expanded = ui.data(|d| d.get_temp::<bool>(id.with("expanded")).unwrap_or(false));
    let multiline = text.lines().count() > 1;
    let lines = if expanded {
        text.lines().count().clamp(1, 4)
    } else {
        1
    };
    let (r, response) =
        ui.allocate_exact_size(vec2(width, 12. + lines as f32 * 16.), Sense::click());
    if multiline {
        if response.clicked() {
            ui.data_mut(|d| d.insert_temp(id.with("expanded"), !expanded));
        }
        paint_menu_arrow(ui, r.shrink(4.), if expanded { 1. } else { 0. });
        response
            .clone()
            .on_hover_cursor(egui::CursorIcon::PointingHand);
    }
    let p = ui.painter();
    p.rect(
        r,
        9,
        palette(0x231f19, 0xfff6df),
        Stroke::new(1_f32, palette(0x514129, 0xe7ce95)),
        StrokeKind::Inside,
    );
    let start = r.left_top() + vec2(12., 14.);
    name_text(p, start, "🔔", 13., tint);
    let mut clipped = text.lines().count() > lines;
    for (i, line) in text.lines().take(lines).enumerate() {
        let shown = compact_name(p, line, width - 72., 12.);
        clipped |= shown != line;
        name_text(
            p,
            start + vec2(23., i as f32 * 16.),
            &shown,
            12.,
            palette(0xeee1cc, 0x55390e),
        );
    }
    if clipped {
        response.on_hover_text(text.as_str());
    }
    ui.add_space(7.);
}

impl Desktop {
    pub(super) fn vless_panel(&mut self, ui: &mut Ui, editable: bool) {
        let Some(index) = self.client.profiles.selected else {
            return;
        };
        let profile = &self.client.draft;
        detail_row(ui, "Сервер VLESS", &profile.connection.server);
        if let Some(sub) = &profile.subscription {
            subscription_notice(ui, sub);
        }
        crate::ui::right_actions(ui, |ui| self.vless_actions(ui, index, editable));
        self.vless_nodes(ui, index, editable);
    }

    pub(super) fn vless_actions(&mut self, ui: &mut Ui, index: usize, editable: bool) {
        let profile = &self.client.profiles.entries[index];
        let subscription = profile.subscription.is_some();
        let label = if subscription {
            "Пинг всех"
        } else {
            "Проверить VLESS"
        };
        let width = if subscription { 144. } else { 172. };
        if self.latency.running() {
            let (rect, _) = ui.allocate_exact_size(vec2(width, 36.), Sense::hover());
            ui.painter().rect_filled(rect, 10, row());
            activity_icon(ui, rect.left_center() + vec2(18., 0.));
            let label = if self.latency.checking(profile) {
                format!(
                    "{} {}/{}",
                    tr("Проверка"),
                    self.latency.values.len(),
                    self.latency.total
                )
            } else {
                local("Другой профиль", "Another profile").to_owned()
            };
            ui.painter().text(
                rect.left_center() + vec2(35., 0.),
                Align2::LEFT_CENTER,
                label,
                FontId::proportional(12.),
                text_color(),
            );
        } else if compact_pill(ui, label, width, false)
            .on_hover_text(local(
                "Только этот профиль. Пинг ≈ время HTTPS-запроса через узел ÷ 3,3.",
                "This profile only. Estimated ping = HTTPS request time through the node ÷ 3.3.",
            ))
            .clicked()
        {
            self.latency.start(profile);
        }
        if subscription {
            if ui
                .add_enabled_ui(editable && !self.latency.checking(profile), |ui| {
                    compact_pill(ui, "Обновить подписку", 184., false)
                })
                .inner
                .on_disabled_hover_text(local(
                    "Дождитесь окончания проверки и отключите профиль для обновления.",
                    "Wait for the check to finish and disconnect before refreshing.",
                ))
                .clicked()
                && self.focus_subscription(index)
            {
                let draft = self.client.draft.clone();
                let Some(sub) = &draft.subscription else {
                    return;
                };
                let source = sub.source.clone();
                self.profile_setup = Some(thread::spawn(move || {
                    let url = crate::credentials::decrypt(&source)
                        .map_err(|_| "Не удалось открыть подписку.")?;
                    crate::vless::prepare(draft, &url)
                }));
                self.client.editing = true;
            }
        }
    }

    pub(super) fn focus_subscription(&mut self, index: usize) -> bool {
        if self.client.editing || self.setup_pending() || !self.guard_routing() {
            return false;
        }
        if let Err(e) = self.client.select(Some(index)) {
            self.client.report(Err(e), None);
            return false;
        }
        self.discard_routing();
        true
    }

    fn vless_nodes(&mut self, ui: &mut Ui, index: usize, editable: bool) {
        let profile = &self.client.draft;
        let Some(sub) = &profile.subscription else {
            return;
        };
        ui.add_space(8.);
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(format!("{} · {}", tr("Узлы подписки"), sub.nodes.len())).strong(),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if compact_pill(ui, local("Все узлы", "All nodes"), 116., false).clicked() {
                    self.home.expanded_nodes = Some(index);
                }
            });
        });
        let id = crate::vless::probe_id(profile);
        ui.label(
            RichText::new(tr("Двойной щелчок подключает к узлу"))
                .size(12.)
                .color(muted()),
        );
        let mut pick = None;
        let list_height = (ui.ctx().screen_rect().height() * 0.65).max(328.);
        egui::ScrollArea::vertical()
            .id_salt(("vless-nodes", index))
            .min_scrolled_height(list_height)
            .max_height(list_height)
            .show_rows(ui, 48., sub.nodes.len(), |ui, range| {
                for n in range {
                    let node = &sub.nodes[n];
                    let (rect, response, hover) =
                        control(ui, vec2(ui.available_width(), 48.), &node.name);
                    let current = sub.selected == n;
                    ui.painter().rect_filled(
                        rect,
                        8,
                        mix(if current { row() } else { rail() }, hover_color(), hover),
                    );
                    let clip = ui
                        .painter()
                        .with_clip_rect(Rect::from_min_max(rect.min, rect.max - vec2(109., 0.)));
                    name_text(
                        &clip,
                        rect.min + vec2(12., 15.),
                        &node.name,
                        13.,
                        if current { accent() } else { text_color() },
                    );
                    clip.text(
                        rect.min + vec2(12., 33.),
                        Align2::LEFT_CENTER,
                        &node.endpoint,
                        FontId::proportional(12.),
                        muted(),
                    );
                    let response = response.on_hover_text(node_hint(
                        node,
                        self.latency.values.get(&(id, n)).copied().flatten(),
                    ));
                    if self.latency.active.contains(&(id, n)) {
                        egui::Spinner::new().color(accent()).paint_at(
                            ui,
                            Rect::from_center_size(
                                rect.right_center() - vec2(21., 0.),
                                vec2(16., 16.),
                            ),
                        );
                    } else if let Some(delay) = self.latency.values.get(&(id, n)) {
                        ui.painter().text(
                            rect.right_center() - vec2(12., 0.),
                            Align2::RIGHT_CENTER,
                            latency_label(*delay),
                            FontId::proportional(12.),
                            latency_color(*delay),
                        );
                    }
                    if response.double_clicked() {
                        pick = Some((n, true));
                    } else if response.clicked() && !current && editable {
                        pick = Some((n, false));
                    }
                }
            });
        if let Some((n, connect)) = pick {
            self.select_vless_node(index, n, connect);
        }
    }

    pub(super) fn select_vless_node(&mut self, index: usize, n: usize, connect: bool) {
        if self.closing
            || self.client.disconnecting.is_some()
            || self.client.editing
            || self.client.profiles.selected != Some(index)
            || !self.guard_routing()
        {
            return;
        }
        let Some(p) = self.client.profiles.entries.get(index) else {
            return;
        };
        let Some(sub) = &p.subscription else { return };
        let Some(node) = sub.nodes.get(n) else { return };
        if connect && self.client.tunnel.is_some() {
            if self.client.active_profile.as_ref().and_then(|a| a.index) == Some(index)
                && sub.selected == n
            {
                return;
            }
            // Wait for the previous TUN and its routes to be released before starting another.
            self.request_switch(index, Some(n));
            return;
        }
        if !self.client.can_edit_profile(index) {
            return;
        }
        if sub.selected != n {
            let mut updated = self.client.profiles.clone();
            let entry = &mut updated.entries[index];
            entry.subscription.as_mut().unwrap().selected = n;
            entry.connection.server = node.endpoint.clone();
            if let Err(e) = self.client.store(updated) {
                self.client.report(Err(e), None);
                return;
            }
            self.client.load_selection();
        }
        if connect {
            let result = self.client.connect_profile(index);
            self.client.report(result, None);
        }
    }
}
