use super::*;
#[test]
fn probe_only_reports_changed_exit_or_ip() {
    let data = json!([{"id":"a","endpoint":"192.0.2.1:51820"},{"id":"b","name":"Backup"}]);
    let exits = rows(&data);
    assert!(probe_detail(exits, "a", &json!({"ip":"192.0.2.1","via":"up:a"})).is_none());
    assert!(
        probe_detail(exits, "a", &json!({"ip":"192.0.2.2","via":"up:a"}))
            .unwrap()
            .ends_with("192.0.2.2")
    );
    assert!(
        probe_detail(exits, "a", &json!({"ip":"192.0.2.2","via":"up:b"}))
            .unwrap()
            .ends_with("Backup")
    );
}

#[test]
fn cascade_exit_uses_resolved_endpoint() {
    let exits =
        json!([{"id":"a","endpoint":"192.0.2.9:51820"},{"id":"b","endpoint":"[2001:db8::1]:443"}]);
    assert_eq!(exit_address(rows(&exits), "up:a"), Some("192.0.2.9"));
    assert_eq!(exit_address(rows(&exits), "up:b"), Some("2001:db8::1"));
    assert_eq!(exit_address(rows(&exits), "block"), None);
}

#[test]
fn cascade_menu_and_route_labels_fit_narrow_windows() {
    for (light, devices, section) in [false, true]
        .into_iter()
        .flat_map(|light| (0..=10).map(move |section| (light, section != 6, section)))
    {
        let ctx = egui::Context::default();
        let mut d = super::super::tests::layout_fixture(&ctx);
        d.appearance.light = light;
        Desktop::apply_appearance(&ctx, &d.appearance);
        let mut owner = d.client.draft.clone();
        owner.connection.user = "root".into();
        owner.authentication = Authentication::Key;
        let host = owner.connection.server.clone();
        d.client.profiles.servers = vec![owner];
        let profile = &mut d.client.draft;
        profile.mode = Mode::Awg;
        profile.connection.server = "home.example.com:51820".into();
        profile.awg_peer = Some(crate::profiles::AwgPeer {
            host: host.clone(),
            container: "amnezia-awg2".into(),
            public_key: "test".into(),
        });
        d.client.profiles.entries[0] = profile.clone();
        d.profile_tab = ProfileTab::Cascade;
        d.cascade = Panel {
            session: json!({"cookie":"test","public":true}),
            peer: "test".into(),
            host,
            container: "amnezia-awg2".into(),
            state: json!({
                "installed":true,"default":"direct","balance":false,"effective":"direct",
                "exits":[{"id":"u01","name":"Exit 01","endpoint":"exit.example.com:51820","status":"up","fallback":"block"}],
                "shared":[{"id":"panel","name":"RU","countries":["RU"],"enabled":true,"path":"direct"}],
                "personal":[{"id":"r01","name":"Office","path":"up:u01","enabled":true}]
            }),
            ..Default::default()
        };
        if devices {
            d.cascade.state["clients"] = json!([
                {"id":"a","current":true,"name":"Phone","ip":"10.8.1.2","path":"inherit","effective":"direct"},
                {"id":"b","name":"Tablet","ip":"10.8.1.3","path":"up:u01","effective":"up:u01"}
            ]);
        }
        if devices {
            for n in 4..7 {
                d.cascade.state["clients"].as_array_mut().unwrap().push(json!({"id":format!("id{n}"),"name":"Admin [Windows 11 Version 25H2]","ip":format!("10.8.1.{n}"),"path":"direct","effective":"direct"}));
            }
        }
        d.cascade.section = section.min(3);
        if section == 7 {
            d.cascade.state["pools"] = json!([{"id":"test","device":"a","name":"Phone","current":true,"ip":"10.8.1.2","allowed":["u01"]}]);
            d.cascade.pool.select(
                &d.cascade.state["pools"][0],
                rows(&d.cascade.state["exits"]),
            );
            d.cascade.section = 0;
        } else if section == 6 {
            d.cascade.section = 0;
        } else if section == 0 {
            d.cascade.state["pools"] = json!([{"id":"test","name":"Alex","allowed":["u01"]}]);
            d.cascade.section = 0;
        } else if section >= 8 {
            d.client.draft.awg_peer = None;
            d.client.draft.connection.user = "AWG-Pool".into();
            d.client.draft.encrypted_secret = None;
            d.client.profiles.entries[0] = d.client.draft.clone();
            d.cascade = Panel {
                state: json!({"guest":true,"personal":[{"id":"test","name":"example.org","enabled":true,"path":"up:u01"}],"exits":[{"id":"u01","name":"Exit 01"}],"current":"u01"}),
                ..Default::default()
            };
            if section == 9 {
                d.cascade.state["exits"]
                    .as_array_mut()
                    .unwrap()
                    .push(json!({"id":"u02","name":"Exit 02"}));
            }
        }
        d.cascade.login_open = section == 4;
        if section == 5 {
            d.cascade.pending = Some(
                json!({"op":"remove","summary":"Убрать сервер «Выход»? Пользователь AWG останется на сервере."}),
            );
        }
        d.cascade.add_rule = section == 2 || section == 10;
        if section == 1 {
            d.cascade.exit_editor = Some(exits::Editor::new(&d.cascade.state["exits"][0]));
        }
        let height = if devices { 850. } else { 520. };
        let mut draw = |events| {
            ctx.run(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(700., height))),
                    events,
                    ..Default::default()
                },
                |ctx| d.paint(ctx),
            )
        };
        let find = |frame: &egui::FullOutput, label: &str| {
            frame.shapes.iter().find_map(|s| match &s.shape {
                egui::Shape::Text(t) if t.galley.job.text == label => {
                    Some(Rect::from_min_size(t.pos, t.galley.size()))
                }
                _ => None,
            })
        };
        for _ in 0..24 {
            draw(vec![]);
        }
        let frame = draw(vec![]);
        for label in match section {
            1 => &["Если сервер недоступен"][..],
            2 => &["Тип адреса"],
            3 => &["Домен или IP"],
            4 => &["Код 2FA"],
            5 => &["Удалить"],
            6 => &["Получатель", "Выбрано 0 из 1"],
            7 => &["Мой профиль", "Выбрано 1 из 1"],
            8 => &["Мой сервер", "Exit 01"],
            9 => &["Выберите сервер", "Exit 01", "Exit 02", "Мои правила"],
            10 => &["Тип адреса", "Добавить правило"],
            _ => &["Получатели", "Выбрано 0 из 1", "Выдать доступ"],
        } {
            let r = find(&frame, label).unwrap_or_else(|| panic!("section {section}: {label}"));
            assert!(r.right() <= 700. && r.bottom() <= height, "{label}: {r:?}");
        }
        for label in [
            "Настройка маршрутов",
            "Применить маршрут",
            "Как видит получатель",
        ] {
            assert!(find(&frame, label).is_none());
        }
        assert!(d.cascade.job.is_none());
    }
}

#[test]
fn synced_rule_shows_all_lists_and_balanced_exits() {
    let paths = choices(&json!({"exits":[{"id":"a","name":"Paris"},{"id":"b","name":"Oslo"}]}));
    let mut rule = json!({"name":"Media, News","path":"up:a","balance":["up:a","up:b"]});
    assert_eq!(
        pools::rule_title(&rule, &paths),
        "Media, News → Paris / Oslo"
    );
    rule["balance"] = Value::Null;
    assert_eq!(pools::rule_title(&rule, &paths), "Media, News → Paris");
}

#[test]
fn shared_dropdowns_at_700_in_both_themes() {
    for light in [false, true] {
        for picker in [
            "default",
            "kind",
            "country",
            "destination",
            "source",
            "fallback",
        ] {
            let ctx = egui::Context::default();
            let mut d = super::super::tests::layout_fixture(&ctx);
            d.appearance.light = light;
            Desktop::apply_appearance(&ctx, &d.appearance);
            let mut panel = Panel {
                state: json!({"default":"direct","shared":[],"personal":[],"countries":["ru","fr","nl"],"exits":[{"id":"a","name":"Paris"}]}),
                add_rule: picker != "default",
                shared_editor: Some(Default::default()),
                kind: 2,
                ..Default::default()
            };
            let servers = vec![(
                "Test AWG".to_owned(),
                (d.client.draft.clone(), "awg".to_owned()),
            )];
            let exit_picker = matches!(picker, "source" | "fallback");
            if exit_picker {
                let current = json!({"id":"b","name":"Berlin","endpoint":"example.org:443","fallback":"block"});
                panel.exit_editor = Some(exits::Editor::new(&current));
                panel.state["exits"].as_array_mut().unwrap().push(current);
            }
            let mut draw = |events| {
                ctx.run(
                    egui::RawInput {
                        screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(700., 580.))),
                        events,
                        ..Default::default()
                    },
                    |ctx| {
                        egui::CentralPanel::default().show(ctx, |ui| {
                            ui.set_width(414.);
                            if picker == "default" {
                                assert!(panel.shared_rules(ui).is_none());
                            }
                        });
                        if exit_picker {
                            assert!(panel.exit_dialog(ctx, &servers).is_none());
                        } else if picker != "default" {
                            assert!(panel.rule_dialog(ctx).is_none());
                        }
                    },
                )
            };
            let find = |out: &egui::FullOutput, name: &str| {
                out.shapes.iter().find_map(|s| match &s.shape {
                    egui::Shape::Text(t) if t.galley.job.text == name => {
                        Some(Rect::from_min_size(t.pos, t.galley.size()))
                    }
                    _ => None,
                })
            };
            for _ in 0..24 {
                draw(vec![]);
            }
            if picker == "source" {
                assert!(find(&draw(vec![]), "Выберите сервер").is_none());
                let frame = draw(vec![]);
                let address = find(&frame, "example.org:443").unwrap();
                for caption in ["Текущий адрес", "Название выхода", "Если сервер недоступен"]
                {
                    assert!((address.left() - find(&frame, caption).unwrap().left()).abs() < 2.);
                }
                let pos = find(&frame, "Заменить").unwrap().center();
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
                let mut positions = Vec::new();
                for _ in 0..30 {
                    let frame = draw(vec![]);
                    if let Some(rect) = find(&frame, "Если сервер недоступен") {
                        positions.push(rect.top().round() as i32);
                    }
                }
                positions.dedup();
                assert!(
                    positions.len() > 3,
                    "missing expansion animation: {positions:?}"
                );
            }
            if picker == "source" {
                let initial = find(&draw(vec![]), "Если сервер недоступен").unwrap().top();
                for label in [
                    "Вставить конфигурацию",
                    "Выбрать сервер",
                    "Отменить замену",
                    "Заменить",
                ] {
                    let pos = find(&draw(vec![]), label).unwrap().center();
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
                    let mut frames = vec![];
                    for _ in 0..32 {
                        let frame = draw(vec![]);
                        frames.push(
                            find(&frame, "Если сервер недоступен")
                                .unwrap()
                                .top()
                                .round() as i32,
                        );
                    }
                    frames.dedup();
                    if label == "Отменить замену" || label == "Заменить" {
                        assert!(frames.len() > 3, "{label}: {frames:?}");
                    } else {
                        assert!(
                            frames.iter().all(|y| (*y as f32 - initial).abs() < 2.),
                            "{label}: {frames:?}"
                        );
                    }
                }
            }
            let (selected, other) = match picker {
                "source" => ("Выберите сервер", "Test AWG"),
                "fallback" => ("Блокировать интернет", "Paris"),
                "kind" => ("Страна", "Домен"),
                "country" => ("RU", "NL"),
                _ => ("Через первый сервер", "Paris"),
            };
            let pos = find(&draw(vec![]), selected)
                .unwrap_or_else(|| panic!("{picker} trigger"))
                .center();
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
            for _ in 0..8 {
                draw(vec![]);
            }
            let rect = find(&draw(vec![]), other).unwrap_or_else(|| panic!("{picker} popup"));
            assert!(
                rect.left() >= 0.
                    && rect.top() >= 0.
                    && rect.right() <= 700.
                    && rect.bottom() <= 580.
            );
        }
    }
}
