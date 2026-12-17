use super::*;
impl Desktop {
    pub(super) fn vless_panel(&mut self, ui: &mut Ui, editable: bool) {
        let Some(index) = self.client.profiles.selected else {
            return;
        };
        let profile = &self.client.draft;
        detail_row(ui, "Сервер VLESS", &profile.connection.server);
        ui.horizontal_wrapped(|ui| {
            if self.latency.running() {
                let (rect, _) = ui.allocate_exact_size(vec2(160., 36.), Sense::hover());
                ui.painter().rect_filled(rect, 10, row());
                egui::Spinner::new().color(accent()).paint_at(
                    ui,
                    Rect::from_center_size(rect.left_center() + vec2(18., 0.), vec2(17., 17.)),
                );
                let label = format!(
                    "{} {}/{}",
                    tr("Проверка"),
                    self.latency.values.len(),
                    self.latency.total
                );
                ui.painter().text(
                    rect.left_center() + vec2(35., 0.),
                    Align2::LEFT_CENTER,
                    label,
                    FontId::proportional(12.),
                    text_color(),
                );
            } else if compact_pill(ui, "Пинг всех VLESS", 160., false).clicked() {
                self.latency.start(&self.client.profiles.entries);
            }
            if let Some(sub) = &profile.subscription {
                if ui
                    .add_enabled_ui(editable, |ui| {
                        compact_pill(ui, "Обновить подписку", 184., false)
                    })
                    .inner
                    .clicked()
                {
                    let source = sub.source.clone();
                    let draft = profile.clone();
                    self.profile_setup = Some(thread::spawn(move || {
                        let url = crate::credentials::decrypt(&source)
                            .map_err(|_| "Не удалось открыть подписку.")?;
                        crate::vless::prepare(draft, &url)
                    }));
                    self.client.editing = true;
                }
            }
        });
        ui.label(
            RichText::new(if ENGLISH.get() {
                "HTTPS via VLESS · TCP means only the server port responded"
            } else {
                "HTTPS через VLESS · TCP — ответил только порт сервера"
            })
            .color(muted())
            .size(12.),
        );
        let Some(sub) = &profile.subscription else {
            return;
        };
        ui.add_space(8.);
        ui.label(RichText::new(format!("{} · {}", tr("Узлы подписки"), sub.nodes.len())).strong());
        let id = crate::vless::probe_id(profile);
        ui.label(
            RichText::new(tr("Двойной щелчок подключает к узлу"))
                .size(12.)
                .color(muted()),
        );
        let mut pick = None;
        egui::ScrollArea::vertical()
            .id_salt(("vless-nodes", index))
            .max_height(280.)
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
                    let response =
                        response.on_hover_text(format!("{}\n{}", node.name, node.endpoint));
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
                            if matches!(delay, Some(crate::vless::Measurement::Https(_))) {
                                mint()
                            } else {
                                muted()
                            },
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
