use super::*;
#[cfg(test)]
use crate::profiles::MAX_ROUTES;
use crate::profiles::{Ipv4Routing, RouteSite};
use crate::route_catalog::{
    apply, catalog, domain, fetch, from_iplist, refresh_all, resolve, Batch, Catalog, IPLIST,
};
use std::collections::BTreeSet;
fn lang(ru: &'static str, en: &'static str) -> &'static str {
    if ENGLISH.get() {
        en
    } else {
        ru
    }
}
#[derive(Default)]
pub(super) struct Picker {
    query: String,
    details: Option<String>,
    manual: Option<bool>,
    open: bool,
    loading: Option<JoinHandle<Result<Catalog, ()>>>,
    items: Catalog,
    selected: BTreeSet<String>,
    refreshing: Option<String>,
    job: Option<JoinHandle<Result<RouteSite, ()>>>,
    batch: Option<JoinHandle<Batch>>,
}

impl Picker {
    pub fn is_open(&self) -> bool {
        self.open
    }

    fn add_selected(&self, routing: &mut Ipv4Routing) -> Result<(), String> {
        // Validate the combined route limit before changing the draft.
        let mut next = routing.clone();
        for name in &self.selected {
            let site = self
                .items
                .get(name)
                .and_then(|values| from_iplist(name, values).ok())
                .ok_or_else(|| {
                    format!(
                        "{name} · {}",
                        lang("Нет доступных IPv4", "No usable IPv4 addresses")
                    )
                })?;
            next.sites.retain(|s| s.name != *name);
            next.sites.push(site);
        }
        next.routes()?;
        routing.sites = next.sites;
        Ok(())
    }

    pub fn busy(&self) -> bool {
        self.job.is_some() || self.batch.is_some()
    }
    pub fn poll_refresh(
        &mut self,
        routing: &mut Ipv4Routing,
        notices: &mut Vec<(String, bool)>,
    ) -> bool {
        if !self.batch.as_ref().is_some_and(|job| job.is_finished()) {
            return false;
        }
        let Ok(batch) = self.batch.take().unwrap().join() else {
            notices.push((
                lang("Обновление прервано.", "Refresh interrupted.").into(),
                true,
            ));
            return false;
        };
        if !batch.failed.is_empty() {
            notices.push((
                format!(
                    "{} {}",
                    lang(
                        "Оставлены прежние адреса для",
                        "Kept previous addresses for"
                    ),
                    batch.failed.join(", ")
                ),
                true,
            ));
        }
        if batch.failed.len() == batch.sites.len() {
            return false;
        }
        let mut next = routing.clone();
        next.sites = batch.sites;
        if let Err(e) = next.routes() {
            notices.push((e, true));
            return false;
        }
        if next.sites == routing.sites {
            if batch.failed.is_empty() {
                notices.push((
                    lang("Адреса уже актуальны.", "Addresses are up to date.").into(),
                    false,
                ));
            }
            return false;
        }
        routing.sites = next.sites;
        true
    }
    pub fn show(
        &mut self,
        ui: &mut Ui,
        routing: &mut Ipv4Routing,
        notices: &mut Vec<(String, bool)>,
    ) {
        let mut result = None;
        if self.job.as_ref().is_some_and(|job| job.is_finished()) {
            self.refreshing = None;
            result = Some(self.job.take().unwrap().join().unwrap_or(Err(())));
        }
        let busy = self.busy();
        if self.loading.is_some() || busy {
            ui.ctx().request_repaint_after(Duration::from_millis(100));
        }
        let mut start = None;
        if !self.open {
            action_row(ui, |ui| {
                let compact = ui.available_width() < 466.;
                if ui
                    .add_enabled_ui(!busy, |ui| {
                        form_action(
                            ui,
                            if compact {
                                lang("+ Добавить", "+ Add")
                            } else {
                                lang("+ Добавить сайт или приложение", "+ Add site or app")
                            },
                            if compact { 120. } else { 258. },
                            true,
                        )
                    })
                    .inner
                    .clicked()
                {
                    self.open = true;
                    self.loading = Some(thread::spawn(|| catalog(&fetch(IPLIST)?)));
                }
                info_tip(ui,lang("Сети приложений загружаются из IPList при открытии списка. Общие сети могут включать другие сайты. Для отдельных доменов используется Google DNS.","IPList networks load when the list opens. Shared networks may include other sites. Custom domains use Google DNS."));
                if !routing.sites.is_empty() && !self.open {
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if self.batch.is_some() {
                            busy_action(ui, 148., lang("Обновление…", "Refreshing…"));
                        } else if ui
                            .add_enabled_ui(!busy, |ui| {
                                compact_pill(ui, "Обновить все", 148., false)
                            })
                            .inner
                            .clicked()
                        {
                            let sites = routing.sites.clone();
                            self.batch = Some(thread::spawn(move || refresh_all(sites, fetch)));
                            ui.ctx().request_repaint();
                        }
                    });
                }
            });
        }
        if self.open {
            if self.loading.as_ref().is_some_and(|j| j.is_finished()) {
                match self.loading.take().unwrap().join().unwrap_or(Err(())) {
                    Ok(items) => {
                        self.selected.retain(|name| items.contains_key(name));
                        self.items = items;
                    }
                    Err(()) => notices.push((
                        lang(
                            "IPList недоступен. Повторите запрос или введите домен.",
                            "IPList unavailable. Retry or enter a domain.",
                        )
                        .into(),
                        true,
                    )),
                }
            }
            let mut close = false;
            surface(rail(), 9, 8).show(ui, |ui| {
                action_row(ui, |ui| {
                    ui.strong("IPList");
                    ui.colored_label(muted(), self.items.len().to_string());
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let (r, x) = toolbar_button(ui, "Закрыть");
                        paint_action_icon(ui, r.center(), "×", text_color());
                        close = x.clicked();
                        if refresh_button(ui, self.loading.is_some()).clicked() {
                            self.loading = Some(thread::spawn(|| catalog(&fetch(IPLIST)?)));
                        }
                    });
                });
                let r = text_input(
                    ui,
                    egui::TextEdit::singleline(&mut self.query)
                        .hint_text(lang(
                            "Поиск приложения или домена",
                            "Search apps or domains",
                        ))
                        .char_limit(2048),
                );
                let term = self.query.trim().to_lowercase();
                let mut matches = self
                    .items
                    .keys()
                    .filter(|n| n.to_lowercase().contains(&term))
                    .collect::<Vec<_>>();
                matches.sort_by_key(|s| !s.to_lowercase().starts_with(&term));
                let host = domain(&term);
                let mut chosen = None;
                if self.loading.is_none() {
                    if let Some(host) = host
                        .as_ref()
                        .filter(|h| self.selected.is_empty() && !self.items.contains_key(*h))
                    {
                        if ui
                            .selectable_label(false, format!("+  {host}   ·   DNS"))
                            .clicked()
                        {
                            start = Some((host.clone(), false));
                        }
                    }
                    if matches.is_empty()
                        && (host.is_none() || !self.selected.is_empty())
                        && !self.items.is_empty()
                    {
                        ui.colored_label(muted(), lang("Ничего не найдено", "No matches"));
                    }
                    if r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                        if let Some(h) = host {
                            if self.items.contains_key(&h) {
                                chosen = Some(h)
                            } else if self.selected.is_empty() {
                                start = Some((h, false))
                            }
                        } else if matches.len() == 1 {
                            chosen = Some(matches[0].clone());
                        }
                    }
                    let row_height = if ui.clip_rect().height() < 540. {
                        29.
                    } else {
                        34.
                    };
                    let mut list = egui::ScrollArea::vertical()
                        .id_salt("iplist-results")
                        .max_height(
                            (ui.clip_rect().bottom() - ui.cursor().top() - 110.).clamp(38., 172.),
                        )
                        .auto_shrink([false, true]);
                    if r.changed() {
                        list = list.vertical_scroll_offset(0.);
                    }
                    list.show_rows(ui, row_height, matches.len(), |ui, range| {
                        for idx in range {
                            let name = matches[idx];
                            let saved = routing.sites.iter().any(|s| s.name == *name && s.iplist);
                            let checked = self.selected.contains(name);
                            let (rect, response) = ui.allocate_exact_size(
                                vec2(ui.available_width(), row_height),
                                if saved {
                                    Sense::hover()
                                } else {
                                    Sense::click()
                                },
                            );
                            response.widget_info(|| {
                                egui::WidgetInfo::selected(
                                    egui::WidgetType::Checkbox,
                                    !saved && ui.is_enabled(),
                                    checked || saved,
                                    name,
                                )
                            });
                            let response = response.on_hover_cursor(if saved {
                                egui::CursorIcon::Default
                            } else {
                                egui::CursorIcon::PointingHand
                            });
                            let fill = if checked {
                                hover_color()
                            } else if !saved && response.hovered() {
                                row()
                            } else {
                                rail()
                            };
                            ui.painter().rect_filled(rect, 7, fill);
                            paint_action_icon(
                                ui,
                                rect.left_center() + vec2(16., 0.),
                                "Сайты",
                                muted(),
                            );
                            let title = short_name(ui.painter(), name, rect.width() - 72.);
                            ui.painter().text(
                                rect.left_center() + vec2(34., 0.),
                                Align2::LEFT_CENTER,
                                title,
                                FontId::proportional(14.),
                                if saved { muted() } else { text_color() },
                            );
                            let center = rect.right_center() - vec2(18., 0.);
                            if !saved {
                                ui.painter().rect(
                                    Rect::from_center_size(center, vec2(19., 19.)),
                                    5,
                                    if checked { accent_fill() } else { rail() },
                                    Stroke::new(
                                        1_f32,
                                        if checked { accent_fill() } else { muted() },
                                    ),
                                    StrokeKind::Inside,
                                );
                            }
                            if checked || saved {
                                paint_action_icon(
                                    ui,
                                    center,
                                    "Готово",
                                    if saved {
                                        muted()
                                    } else {
                                        Color32::from_rgb(30, 50, 11)
                                    },
                                );
                            }
                            if !saved && response.clicked() {
                                chosen = Some(name.clone());
                            }
                        }
                    });
                }
                if let Some(name) = chosen {
                    if !routing.sites.iter().any(|s| s.name == name && s.iplist)
                        && !self.selected.remove(&name)
                    {
                        self.selected.insert(name);
                    }
                }
                divider(ui);
                action_row(ui, |ui| {
                    let count = self.selected.len();
                    let pulse = changed(ui, ui.id().with("site-count"), count, 0.25);
                    ui.colored_label(
                        mix(muted(), accent(), pulse),
                        format!("{} · {count}", lang("Выбрано", "Selected")),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let add = ui
                            .add_enabled_ui(count > 0 && self.loading.is_none(), |ui| {
                                form_action(
                                    ui,
                                    lang("Добавить выбранные", "Add selected"),
                                    178.,
                                    true,
                                )
                            })
                            .inner;
                        if add.clicked() {
                            match self.add_selected(routing) {
                                Ok(()) => {
                                    close = true;
                                    notices.push((
                                        lang(
                                            "Добавлено в список. Сохраните изменения.",
                                            "Added to the list. Save your changes.",
                                        )
                                        .into(),
                                        false,
                                    ));
                                }
                                Err(e) => notices.push((e, true)),
                            }
                        }
                        if count > 0
                            && form_action(ui, lang("Сбросить", "Clear"), 88., false).clicked()
                        {
                            self.selected.clear();
                        }
                    });
                });
            });
            if close || result.is_some() || start.is_some() {
                self.open = false;
                self.items.clear();
                self.selected.clear();
                self.query.clear();
                self.loading = None;
            } else {
                return;
            }
        }
        if let Some(result) = result {
            match result
                .map_err(|_| {
                    lang(
                        "Не удалось получить IPv4. Проверьте адрес и повторите запрос.",
                        "Could not load IPv4 addresses. Check the name and retry.",
                    )
                    .to_owned()
                })
                .and_then(|site| apply(routing, site))
            {
                Ok(updated) => notices.push((
                    if updated {
                        lang("Адреса обновлены.", "Addresses refreshed.")
                    } else {
                        lang(
                            "Добавлено в список. Сохраните изменения.",
                            "Added to the list. Save your changes.",
                        )
                    }
                    .into(),
                    false,
                )),
                Err(e) => notices.push((e, true)),
            }
        }
        let mut remove = None;
        for (i, site) in routing.sites.iter().enumerate() {
            ui.add_space(4.);
            surface(rail(), 9, 8).show(ui, |ui| {
                let open = self.details.as_ref() == Some(&site.name);
                action_row(ui, |ui| {
                    let name = short_name(
                        ui.painter(),
                        &site.name,
                        (ui.available_width() - 205.).max(40.),
                    );
                    ui.label(RichText::new(name).strong())
                        .on_hover_text(&site.name);
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.add_enabled_ui(!self.busy(), |ui| {
                            let (r, button) = icon_button(ui, "Удалить", true);
                            paint_action_icon(ui, r.center(), "Удалить", error_color());
                            if button.clicked() {
                                remove = Some(i)
                            }
                            if refresh_button(ui, self.refreshing.as_ref() == Some(&site.name))
                                .clicked()
                            {
                                start = Some((site.name.clone(), site.iplist))
                            }
                        });
                        if form_action(
                            ui,
                            if open {
                                lang("Скрыть", "Hide")
                            } else {
                                lang("Подробнее", "Details")
                            },
                            100.,
                            false,
                        )
                        .clicked()
                        {
                            self.details = (!open).then(|| site.name.clone());
                        }
                    });
                });
                let t = animated_flag(ui, ui.id().with(("details", &site.name)), open, 0.16);
                if t > 0. {
                    divider(ui);
                    egui::ScrollArea::vertical()
                        .id_salt(("networks", i))
                        .max_height(136. * t)
                        .show(ui, |ui| {
                            ui.label(
                                RichText::new(site.networks.join("\n"))
                                    .monospace()
                                    .color(muted()),
                            );
                        });
                }
            });
        }
        if let Some(i) = remove {
            routing.sites.remove(i);
            self.details = None;
        }
        if let Some((name, iplist)) = start {
            self.refreshing = Some(name.clone());
            self.job = Some(thread::spawn(move || resolve(&name, iplist, fetch)));
            ui.ctx().request_repaint();
        }
        ui.add_space(6.);
        let manual = *self.manual.get_or_insert(!routing.cidrs.is_empty());
        let title = lang("Ввести CIDR вручную", "Enter CIDR manually");
        let (r, response, hover) = control(ui, vec2(ui.available_width(), 32.), title);
        let tint = mix(muted(), text_color(), hover);
        let middle = r.left_center() + vec2(10., 0.);
        let rot = egui::emath::Rot2::from_angle(if manual {
            std::f32::consts::FRAC_PI_2
        } else {
            0.
        });
        ui.painter().add(egui::Shape::line(
            [vec2(-2., -4.), vec2(2., 0.), vec2(-2., 4.)]
                .into_iter()
                .map(|p| middle + rot * p)
                .collect(),
            Stroke::new(1.5_f32, tint),
        ));
        ui.painter().text(
            middle + vec2(14., 0.),
            Align2::LEFT_CENTER,
            title,
            FontId::proportional(13.),
            tint,
        );
        if response.clicked() {
            self.manual = Some(!manual);
        }
        if manual {
            text_input(
                ui,
                egui::TextEdit::multiline(&mut routing.cidrs)
                    .hint_text("192.0.2.0/24\n198.51.100.10/32")
                    .desired_rows(3),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn site_profiles_and_manual_routes_roundtrip() {
        let mut r: Ipv4Routing =
            serde_json::from_str(r#"{"split":true,"cidrs":"192.0.2.1"}"#).unwrap();
        assert_eq!(
            domain("https://Example.org/private?a=1#x").unwrap(),
            "example.org"
        );
        for bad in [
            "localhost",
            "http://user:pass@org.test",
            "127.0.0.1",
            "file:///test",
            "bad&x.org",
        ] {
            assert!(domain(bad).is_none())
        }
        let site=resolve("example.org",false,|url|{
            assert_eq!(url,"https://dns.google/resolve?name=example.org&type=A");
            Ok(br#"{"Status":0,"Answer":[{"type":5,"data":"alias.org"},{"type":1,"data":"192.0.2.1"},{"type":1,"data":"192.0.2.2"}]}"#.to_vec())
        }).unwrap();
        assert!(!apply(&mut r, site).unwrap());
        assert_eq!(r.routes().unwrap().unwrap().len(), 2);
        let mut restored: Ipv4Routing =
            serde_json::from_slice(&serde_json::to_vec(&r).unwrap()).unwrap();
        assert!(r == restored);
        assert!(apply(
            &mut restored,
            RouteSite {
                name: "example.org".into(),
                iplist: false,
                networks: vec!["192.0.2.3/32".into()]
            }
        )
        .unwrap());
        assert_eq!(restored.sites.len(), 1);
        assert_eq!(
            restored.routes().unwrap().unwrap()[1].to_string(),
            "192.0.2.3/32"
        );
        restored.sites.clear();
        assert_eq!(restored.routes().unwrap().unwrap().len(), 1);
        for bad in ["0.0.0.0/0", "127.0.0.1", "::1", "10.0.0.0/8", ""] {
            assert!(resolve("Telegram", false, |_| Ok(bad.as_bytes().to_vec())).is_err());
        }
    }

    #[test]
    fn addresses_stay_hidden_until_details_clicked() {
        let ctx = egui::Context::default();
        let mut picker = Picker::default();
        let mut routing = Ipv4Routing {
            split: true,
            ..Default::default()
        };
        apply(
            &mut routing,
            RouteSite {
                name: "example.org".into(),
                iplist: false,
                networks: vec!["192.0.2.3/32".into()],
            },
        )
        .unwrap();
        let mut frame = |events| {
            ctx.run(
                egui::RawInput {
                    events,
                    screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(420., 560.))),
                    ..Default::default()
                },
                |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| {
                        picker.show(ui, &mut routing, &mut Vec::new());
                        assert!(ui.min_rect().right() <= 420., "{:?}", ui.min_rect());
                    });
                },
            )
        };
        let label = |f: &egui::FullOutput, name: &str| {
            f.shapes.iter().find_map(|s| match &s.shape {
                egui::Shape::Text(t) if t.galley.job.text == name => {
                    Some(t.pos + t.galley.size() * 0.5)
                }
                _ => None,
            })
        };
        let f = frame(vec![]);
        let pos = label(&f, "Подробнее").unwrap();
        assert!(pos.y < 130.);
        assert!(label(&f, "example.org").is_some());
        assert!(label(&f, "192.0.2.3/32").is_none());
        for pressed in [true, false] {
            frame(vec![
                egui::Event::PointerMoved(pos),
                egui::Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: Default::default(),
                },
            ]);
        }
        assert!(label(&frame(vec![]), "192.0.2.3/32").is_some());
    }

    #[test]
    fn picker_accumulates_choices_across_searches() {
        let ctx = egui::Context::default();
        let mut picker = Picker {
            open: true,
            items: catalog(br#"{"a.test":["1.1.1.1/32"],"b.test":["8.8.8.8/32"]}"#).unwrap(),
            ..Default::default()
        };
        let mut routing = Ipv4Routing {
            split: true,
            ..Default::default()
        };
        let click = |picker: &mut Picker, routing: &mut Ipv4Routing, label: &str| {
            let mut draw = |events| {
                ctx.run(
                    egui::RawInput {
                        events,
                        screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(420., 560.))),
                        ..Default::default()
                    },
                    |ctx| {
                        egui::CentralPanel::default().show(ctx, |ui| {
                            picker.show(ui, routing, &mut Vec::new());
                            assert!(ui.min_rect().right() <= 420., "{:?}", ui.min_rect());
                        });
                    },
                )
            };
            let pos = draw(vec![])
                .shapes
                .iter()
                .find_map(|s| match &s.shape {
                    egui::Shape::Text(t) if t.galley.job.text == label => {
                        Some(t.pos + t.galley.size() * 0.5)
                    }
                    _ => None,
                })
                .expect(label);
            for pressed in [true, false] {
                draw(vec![
                    egui::Event::PointerMoved(pos),
                    egui::Event::PointerButton {
                        pos,
                        button: egui::PointerButton::Primary,
                        pressed,
                        modifiers: Default::default(),
                    },
                ]);
            }
        };
        for term in ["a.test", "b.test", "b.test", "b.test"] {
            picker.query = term[..2].into();
            click(&mut picker, &mut routing, term);
            assert!(picker.open && routing.sites.is_empty());
        }
        assert_eq!(picker.selected.len(), 2);
        click(&mut picker, &mut routing, "Добавить выбранные");
        assert!(picker.items.is_empty() && picker.selected.is_empty() && !picker.open);
        assert_eq!(routing.sites.len(), 2);
        assert_eq!(routing.routes().unwrap().unwrap().len(), 2);
    }

    #[test]
    fn failed_batch_keeps_original_routes_and_selection() {
        let picker = Picker {
            open: true,
            items: catalog(br#"{"a.test":["1.1.1.1/32"],"b.test":["8.8.8.8/32"]}"#).unwrap(),
            selected: ["a.test".into(), "b.test".into()].into_iter().collect(),
            ..Default::default()
        };
        let mut routing = Ipv4Routing {
            split: true,
            cidrs: (0..MAX_ROUTES - 1)
                .map(|i| format!("10.0.{}.{}", i / 256, i % 256))
                .collect::<Vec<_>>()
                .join(","),
            ..Default::default()
        };
        assert!(picker.add_selected(&mut routing).is_err());
        assert!(routing.sites.is_empty());
        assert_eq!(picker.selected.len(), 2);
    }

    #[test]
    fn one_catalog_request_preserves_failed_sites_and_refreshes_dns() {
        let old = |name: &str, iplist| RouteSite {
            name: name.into(),
            iplist,
            networks: vec!["1.1.1.1/32".into()],
        };
        let calls = std::cell::Cell::new(0);
        let batch = refresh_all(
            vec![
                old("a", true),
                old("b", true),
                old("2ip.io", false),
                old("gone", true),
            ],
            |url| {
                if url == IPLIST {
                    calls.set(calls.get() + 1);
                    Ok(br#"{"a":["8.8.8.8/32"],"b":["9.9.9.9/32"]}"#.to_vec())
                } else {
                    assert_eq!(url, "https://dns.google/resolve?name=2ip.io&type=A");
                    Ok(br#"{"Status":0,"Answer":[{"type":1,"data":"8.8.4.4"}]}"#.to_vec())
                }
            },
        );
        assert_eq!(calls.get(), 1);
        assert_eq!(batch.failed, ["gone"]);
        assert_eq!(batch.sites[0].networks, ["8.8.8.8/32"]);
        assert_eq!(batch.sites[1].networks, ["9.9.9.9/32"]);
        assert_eq!(batch.sites[2].networks, ["8.8.4.4/32"]);
        assert_eq!(batch.sites[3].networks, ["1.1.1.1/32"]);
    }

    #[test]
    fn runtime_catalog_and_refresh() {
        let json =
            br#"{"foo.test":["1.1.1.0/24","1.1.1.0/24","127.0.0.0/8"],"bar@cdn":["8.8.8.8/32"]}"#;
        let entries = catalog(json).unwrap();
        assert_eq!(entries.len(), 2);
        let site = from_iplist("foo.test", &entries["foo.test"]).unwrap();
        assert_eq!(site.networks, ["1.1.1.0/24"]);
        let refreshed = resolve("bar@cdn", true, |u| {
            assert_eq!(
                u,
                "https://iplist.opencck.org/?format=json&data=cidr4&site=bar%40cdn"
            );
            Ok(json.to_vec())
        })
        .unwrap();
        assert_eq!(refreshed.networks, ["8.8.8.8/32"]);
        assert!(refreshed.iplist);
        assert!(resolve("missing.test", true, |_| Ok(json.to_vec())).is_err());
    }
}
