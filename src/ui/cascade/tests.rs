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
            d.cascade.fallback = Some(("u01".into(), 1));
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
