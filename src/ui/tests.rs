use super::*;

#[test]
fn first_frame_keeps_app_colors_when_windows_reports_the_opposite_theme() {
    for light in [false, true] {
        let ctx = egui::Context::default();
        Desktop::apply_appearance(
            &ctx,
            &Appearance {
                light,
                ..Default::default()
            },
        );
        let input = egui::RawInput {
            system_theme: Some(if light {
                egui::Theme::Dark
            } else {
                egui::Theme::Light
            }),
            ..Default::default()
        };
        let _ = ctx.run(input, |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                assert_eq!(ui.visuals().dark_mode, !light);
                assert_eq!(ui.visuals().override_text_color, Some(text_color()));
                assert_eq!(ui.visuals().panel_fill, card());
            });
        });
    }
    LIGHT.set(false);
}

#[test]
fn zapret_actions_have_distinct_icons_and_english_labels() {
    ENGLISH.set(true);
    assert_eq!(tr("Отключить"), "Disconnect");
    assert_eq!(tr("Подключить"), "Connect");
    assert_eq!(tr("Установить Zapret"), "Install Zapret");
    ENGLISH.set(false);
    let action_icon = |label| icons::action_icon(label).name;
    assert_ne!(action_icon("Отключить"), action_icon("Подождите…"));
    for label in ["Zapret", "Установить Zapret", "Отключить", "Подключить"]
    {
        assert_ne!(action_icon(label), action_icon(""));
    }
}

#[test]
fn remove_last_dns_site_and_save_empty_cidr_list() {
    let ctx = egui::Context::default();
    let mut desktop = layout_fixture(&ctx);
    let dir = tempfile::tempdir().unwrap();
    desktop.client.directory = Ok(dir.path().to_owned());
    let mut routing = crate::Ipv4Routing {
        split: true,
        ..Default::default()
    };
    routing.sites.push(crate::profiles::RouteSite {
        name: "2ip.io".into(),
        networks: vec!["192.0.2.10/32".into()],
        iplist: false,
    });
    desktop.client.profiles.entries[0].ipv4_routing = routing.clone();
    desktop.client.draft.ipv4_routing = routing;
    desktop.client.profiles.save(dir.path()).unwrap();
    let mut draw = |events| {
        ctx.run(
            egui::RawInput {
                events,
                screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(690., 660.))),
                ..Default::default()
            },
            |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| desktop.routing_panel(ui));
            },
        )
    };
    for label in ["2ip.io", "Сохранить"] {
        let frame = draw(vec![]);
        let mut pos = frame
            .shapes
            .iter()
            .find_map(|s| match &s.shape {
                egui::Shape::Text(t) if t.galley.job.text == label => {
                    Some(t.pos + t.galley.size() * 0.5)
                }
                _ => None,
            })
            .expect(label);
        if label == "2ip.io" {
            pos = frame
                .shapes
                .iter()
                .filter_map(|s| match &s.shape {
                    egui::Shape::Rect(r)
                        if r.rect.size() == vec2(36., 36.)
                            && (r.rect.center().y - pos.y).abs() < 3. =>
                    {
                        Some(r.rect.center())
                    }
                    _ => None,
                })
                .max_by(|a, b| a.x.total_cmp(&b.x))
                .expect("delete button");
        }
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
    }
    let restored = crate::Profiles::load(dir.path()).unwrap();
    let routes = &restored.entries[0].ipv4_routing;
    assert!(routes.empty_split());
    assert!(routes.routes().is_err());
}

#[test]
fn leaving_routing_restores_saved_settings_without_warning() {
    let ctx = egui::Context::default();
    let mut desktop = layout_fixture(&ctx);
    desktop.profile_tab = ProfileTab::Routing;
    let saved = desktop.client.draft.ipv4_routing.clone();
    desktop.routing = Some(crate::Ipv4Routing {
        split: true,
        cidrs: "192.0.2.0/24".into(),
        ..saved.clone()
    });
    let input = || egui::RawInput {
        screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(1000., 660.))),
        ..Default::default()
    };
    for label in ["Подключение", "Маршрутизация"] {
        let frame = ctx.run(input(), |ctx| desktop.paint(ctx));
        let pos = frame
            .shapes
            .iter()
            .find_map(|s| match &s.shape {
                egui::Shape::Text(t) if t.galley.job.text == label && t.pos.x > 220. => {
                    Some(t.pos + t.galley.size() * 0.5)
                }
                _ => None,
            })
            .unwrap();
        for pressed in [true, false] {
            let mut click = input();
            click.events.push(egui::Event::PointerMoved(pos));
            click.events.push(egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: Default::default(),
            });
            let _ = ctx.run(click, |ctx| desktop.paint(ctx));
        }
        if label == "Подключение" {
            assert!(desktop.routing.is_none());
            assert!(desktop.guard_routing());
        }
    }
    assert!(desktop.routing.as_ref() == Some(&saved));
    assert!(desktop.client.notices.is_empty());
}

#[test]
fn routing_info_click_pins_hint_without_changing_switch() {
    let ctx = egui::Context::default();
    let mut routing = crate::Ipv4Routing::default();
    let initial = routing.exclude_ru;
    let mut draw = |events| {
        ctx.run(
            egui::RawInput {
                events,
                ..Default::default()
            },
            |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    assert!(!ru_exclusion_control(ui, &mut routing));
                });
            },
        )
    };
    let frame = draw(vec![]);
    let pos = frame
        .shapes
        .iter()
        .find_map(|s| match &s.shape {
            egui::Shape::Mesh(mesh) if mesh.calc_bounds().size() == vec2(20., 20.) => {
                Some(mesh.calc_bounds().center())
            }
            _ => None,
        })
        .expect("info icon");
    let visible = |frame: &egui::FullOutput| {
        frame.shapes.iter().any(|s| {
            matches!(&s.shape,
            egui::Shape::Text(t) if t.galley.job.text.contains("Большой список маршрутов"))
        })
    };
    for (target, pinned) in [
        (pos, true),
        (pos, false),
        (pos, true),
        (pos2(5., 180.), false),
    ] {
        for pressed in [true, false] {
            draw(vec![
                egui::Event::PointerMoved(target),
                egui::Event::PointerButton {
                    pos: target,
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: Default::default(),
                },
            ]);
        }
        let frame = draw(vec![egui::Event::PointerGone]);
        assert_eq!(visible(&frame), pinned);
    }
    assert_eq!(routing.exclude_ru, initial);
}

#[test]
fn ru_exclusion_shows_the_saved_state_when_editing_is_disabled() {
    for enabled in [false, true] {
        let ctx = egui::Context::default();
        let mut routing = crate::profiles::Ipv4Routing {
            exclude_ru: enabled,
            ..Default::default()
        };
        let frame = ctx.run(egui::RawInput::default(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                ui.add_enabled_ui(false, |ui| {
                    assert!(!ru_exclusion_control(ui, &mut routing));
                });
            });
        });
        let track = frame.shapes.iter().find_map(|shape| match &shape.shape {
            egui::Shape::Rect(track) if track.rect.size() == vec2(38.0, 22.0) => Some(track.rect),
            _ => None,
        });
        let knob = frame.shapes.iter().find_map(|shape| match &shape.shape {
            egui::Shape::Circle(knob)
                if knob.radius == 7.0 && track.unwrap().contains(knob.center) =>
            {
                Some(knob.center)
            }
            _ => None,
        });
        assert_eq!(knob.unwrap().x > track.unwrap().center().x, enabled);
        assert_eq!(routing.exclude_ru, enabled);
    }
}

#[test]
fn english_share_and_bypass_render_in_english() {
    let ctx = egui::Context::default();
    let client = Client {
        adapters: Default::default(),
        directory: Ok(std::path::PathBuf::new()),
        profiles: crate::Profiles::default(),
        draft: crate::SavedProfile::default(),
        local_port: "1080".into(),
        password: String::new(),
        tunnel: None,
        active_profile: None,
        disconnecting: None,
        notices: Vec::new(),
        confirming_delete: false,
        editing: false,
        keep_selection_on_insert: None,
    };
    let mut desktop = Desktop::new(&ctx, client).unwrap();
    ENGLISH.set(true);
    desktop.invitations.open(crate::invite_ui::Operation::Share);
    for apps in [false, true] {
        let mut routing = crate::Ipv4Routing {
            by_application: apps,
            ..Default::default()
        };
        let mut render = || {
            ctx.run(egui::RawInput::default(), |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    ru_exclusion_control(ui, &mut routing);
                });
                desktop
                    .invitations
                    .show(ctx, &mut desktop.client, None, None);
            })
        };
        let _ = render();
        let frame = render();
        let labels = frame
            .shapes
            .iter()
            .filter_map(|shape| match &shape.shape {
                egui::Shape::Text(t) => Some(t.galley.job.text.as_str()),
                _ => None,
            })
            .collect::<Vec<_>>()
            .join(" ");
        assert!(
            labels.contains("Share access") && labels.contains("30 minutes"),
            "{labels}"
        );
        assert!(labels.contains("Bypass VPN for Russian IPs"), "{labels}");
        assert!(
            !labels.contains(if apps { "Available in" } else { "performance" }),
            "{labels}"
        );
        assert!(
            !labels.chars().any(|c| ('А'..='я').contains(&c)),
            "{labels}"
        );
    }
    ENGLISH.set(false);
}

#[test]
fn update_dialog_shows_the_version_and_later_does_not_download() {
    let ctx = egui::Context::default();
    let client = Client {
        adapters: Default::default(),
        directory: Ok(std::path::PathBuf::new()),
        profiles: crate::Profiles::default(),
        draft: crate::SavedProfile::default(),
        local_port: "1080".into(),
        password: String::new(),
        tunnel: None,
        active_profile: None,
        disconnecting: None,
        notices: Vec::new(),
        confirming_delete: false,
        editing: false,
        keep_selection_on_insert: None,
    };
    let mut desktop = Desktop::new(&ctx, client).unwrap();
    desktop.available_update = Some("v0.4.17".into());
    let input = |events| egui::RawInput {
        screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(1000.0, 660.0))),
        events,
        ..Default::default()
    };
    let _ = ctx.run(input(vec![]), |ctx| desktop.update_dialog(ctx));
    let frame = ctx.run(input(vec![]), |ctx| desktop.update_dialog(ctx));
    let position = |label| {
        frame.shapes.iter().find_map(|shape| match &shape.shape {
            egui::Shape::Text(text) if text.galley.job.text == label => {
                Some(text.pos + text.galley.rect.center().to_vec2())
            }
            _ => None,
        })
    };
    assert!(position("0.4.17").is_some());
    assert!(position("Обновить").is_some());
    let pos = position("Позже").unwrap();
    for pressed in [true, false] {
        let _ = ctx.run(
            input(vec![
                egui::Event::PointerMoved(pos),
                egui::Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: egui::Modifiers::NONE,
                },
            ]),
            |ctx| desktop.update_dialog(ctx),
        );
    }
    assert!(desktop.available_update.is_none());
    assert!(desktop.update.is_none());
}

#[test]
fn browsing_another_profile_keeps_the_last_quick_connection_target() {
    let ctx = egui::Context::default();
    let temp = tempfile::tempdir().unwrap();
    let home = crate::SavedProfile {
        name: "Дом".into(),
        connection: crate::tunnel::Profile {
            server: "home.example".into(),
            ..Default::default()
        },
        mode: Mode::SystemVpn,
        ..Default::default()
    };
    let office = crate::SavedProfile {
        name: "Офис".into(),
        mode: Mode::Socks5,
        ..Default::default()
    };
    let client = Client {
        adapters: Default::default(),
        directory: Ok(temp.path().to_owned()),
        profiles: crate::Profiles {
            issued_awg: Vec::new(),
            entries: vec![home.clone(), office.clone()],
            selected: Some(0),
        },
        active_profile: Some(crate::ActiveProfile::new(&home, Some(0))),
        draft: home,
        local_port: "1080".into(),
        password: String::new(),
        tunnel: None,
        disconnecting: Some(thread::spawn(|| Ok(()))),
        notices: Vec::new(),
        confirming_delete: false,
        editing: false,
        keep_selection_on_insert: None,
    };
    let mut desktop = Desktop::new(&ctx, client).unwrap();
    desktop.appearance.last = Some(("Дом".into(), "home.example".into()));
    desktop.client.select(Some(1)).unwrap();
    assert_eq!(desktop.client.profiles.selected, Some(1));
    assert!(desktop.client.draft == office);
    assert_eq!(desktop.last_profile_index(), Some(0));
    assert_eq!(desktop.client.active_profile.as_ref().unwrap().name, "Дом");
    desktop
        .client
        .disconnecting
        .take()
        .unwrap()
        .join()
        .unwrap()
        .unwrap();
    let local = crate::tunnel::Profile {
        server: "127.0.0.1".into(),
        ..Default::default()
    };
    // No poll, no SSH or VPN connection. Stop while the local resolution is pending.
    desktop.client.tunnel = Some(Connection::Apps(Box::new(
        crate::app_tunnel::AppTunnel::start(&local, false, String::new(), vec![]).unwrap(),
    )));
    assert!(desktop.profile_switch_on(Some(0)));
    assert!(!desktop.profile_switch_on(Some(1)));
    let frame = ctx.run(egui::RawInput::default(), |ctx| desktop.paint(ctx));
    assert!(frame
        .shapes
        .iter()
        .any(|s| matches!(&s.shape,egui::Shape::Text(t)
            if t.galley.job.text.contains("Подключается профиль"))));
    desktop.toggle_selected(Some(1));
    assert_eq!(desktop.pending_switch, Some((1, None, true)));
    assert!(desktop.client.tunnel.is_none() && desktop.client.disconnecting.is_some());
    desktop
        .client
        .disconnecting
        .take()
        .unwrap()
        .join()
        .unwrap()
        .unwrap();
    desktop.pending_switch = None;
    let mut duplicate = desktop.client.profiles.entries[0].clone();
    duplicate.adapter_id = Some(42);
    desktop.client.profiles.entries.push(duplicate);
    assert_eq!(desktop.last_profile_index(), None);
    desktop.appearance.last_id = Some("2a".into());
    assert_eq!(desktop.last_profile_index(), Some(2));
    desktop.routing = Some(crate::Ipv4Routing {
        split: true,
        ..Default::default()
    });
    desktop.new_profile();
    assert_eq!(desktop.client.profiles.selected, Some(1));
    assert!(desktop.routing_dirty());
}

#[test]
fn renders_flag_and_infinity_as_images() {
    let ctx = egui::Context::default();
    let frame = ctx.run(egui::RawInput::default(), |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| {
            name_text(
                ui.painter(),
                pos2(20., 40.),
                "🇩🇪 ♾️ Германия",
                13.,
                text_color(),
            );
        });
    });
    let mut images = 0;
    let mut text = String::new();
    for shape in frame.shapes {
        match shape.shape {
            egui::Shape::Mesh(_) => images += 1,
            egui::Shape::Text(t) => text.push_str(&t.galley.job.text),
            _ => {}
        }
    }
    assert_eq!(images, 2);
    assert_eq!(text.trim(), "Германия");
    assert!(emoji_svg("🇰🇿").is_some());
    assert!(emoji_svg("👩‍💻").is_some());
}

#[test]
fn crown_matches_server_management() {
    let mut p = crate::SavedProfile::default();
    p.connection.user = "root".into();
    for mode in [Mode::SystemVpn, Mode::Socks5] {
        p.mode = mode;
        assert!(manages_server(&p));
    }
    p.mode = Mode::Awg;
    assert!(!manages_server(&p));
    p.mode = Mode::Socks5;
    p.connection.user = "stv_0123456789abcdef".into();
    p.connection.host_key = Some("pinned key".into());
    assert!(!manages_server(&p));
}

#[test]
fn figma_assets_load_at_their_native_layout_sizes() {
    let ctx = egui::Context::default();
    let assets = Assets::load(&ctx).unwrap();
    assert_eq!(assets.mark.size, vec2(32.0, 32.0));
    for icon in [&assets.server, &assets.close] {
        assert_eq!(icon.size, vec2(20.0, 20.0));
    }
}

#[test]
fn invited_profiles_hide_users_and_credentials_but_keep_routing() {
    let ctx = egui::Context::default();
    let profile = crate::SavedProfile {
        name: "Мой VPN".into(),
        connection: crate::tunnel::Profile {
            server: "vpn.example.com".into(),
            user: "stv_0123456789abcdef".into(),
            host_key: Some("pinned key".into()),
            ..Default::default()
        },
        mode: Mode::Socks5,
        authentication: Authentication::Key,
        ..Default::default()
    };
    let client = Client {
        adapters: Default::default(),
        directory: Ok(std::path::PathBuf::new()),
        profiles: crate::Profiles {
            issued_awg: Vec::new(),
            entries: vec![profile.clone()],
            selected: Some(0),
        },
        draft: profile,
        local_port: "1080".into(),
        password: String::new(),
        tunnel: None,
        active_profile: None,
        disconnecting: None,
        notices: Vec::new(),
        confirming_delete: false,
        editing: false,
        keep_selection_on_insert: None,
    };
    let mut desktop = Desktop::new(&ctx, client).unwrap();
    desktop.profile_tab = ProfileTab::Users;
    let frame = ctx.run(
        egui::RawInput {
            screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(1000.0, 660.0))),
            ..Default::default()
        },
        |ctx| desktop.paint(ctx),
    );
    let has_label = |label| {
        frame.shapes.iter().any(|shape| {
                matches!(&shape.shape, egui::Shape::Text(text) if text.galley.job.text == label)
            })
    };
    assert!(desktop.profile_tab == ProfileTab::Connection);
    for label in [
        "Параметры профиля",
        "Способ входа",
        "По приглашению",
        "Маршрутизация",
    ] {
        assert!(has_label(label), "Missing {label}");
    }
    for label in [
        "Пользователи",
        "Адрес SSH",
        "Имя пользователя",
        "Файл приватного ключа",
        "Локальный порт SOCKS5",
    ] {
        assert!(!has_label(label), "Unexpected {label}");
    }
}

#[test]
fn double_click_connects_selected_subscription_node() {
    let ctx = egui::Context::default();
    let temp = tempfile::tempdir().unwrap();
    let profile = crate::SavedProfile {
        mode: Mode::Vless,
        subscription: Some(crate::vless::Subscription {
            source: vec![],
            selected: 0,
            nodes: ["node-one", "node-two"]
                .into_iter()
                .map(|name| crate::vless::Node {
                    name: name.into(),
                    endpoint: format!("{name}.example.org:443"),
                })
                .collect(),
        }),
        name: "Домашний сервер".into(),
        connection: crate::tunnel::Profile {
            server: "home.example.com".into(),
            ..Default::default()
        },
        ..Default::default()
    };
    let client = Client {
        adapters: Default::default(),
        directory: Ok(temp.path().to_owned()),
        profiles: crate::Profiles {
            issued_awg: Vec::new(),
            entries: vec![profile.clone()],
            selected: Some(0),
        },
        draft: profile,
        local_port: "1080".into(),
        password: String::new(),
        tunnel: None,
        active_profile: None,
        disconnecting: None,
        notices: Vec::new(),
        confirming_delete: false,
        editing: false,
        keep_selection_on_insert: None,
    };
    let mut desktop = Desktop::new(&ctx, client).unwrap();
    let input = || egui::RawInput {
        screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(1000.0, 660.0))),
        ..Default::default()
    };
    // A missing encrypted secret makes connect_profile open the editor,
    // so the test exercises the real double-click path without touching Windows routes.
    let _ = ctx.run(input(), |ctx| desktop.paint(ctx));
    let frame = ctx.run(input(), |ctx| desktop.paint(ctx));
    let pos = frame
        .shapes
        .iter()
        .find_map(|s| match &s.shape {
            egui::Shape::Text(t) if t.galley.job.text == "node-two" => {
                Some(t.pos + t.galley.size() * 0.5)
            }
            _ => None,
        })
        .unwrap();
    for click in 0..2 {
        for pressed in [true, false] {
            let mut event = input();
            event.time = Some(1.0 + click as f64 * 0.1 + if pressed { 0.0 } else { 0.04 });
            event.events.push(egui::Event::PointerMoved(pos));
            event.events.push(egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: Default::default(),
            });
            let _ = ctx.run(event, |ctx| desktop.paint(ctx));
        }
        assert_eq!(
            desktop.client.draft.subscription.as_ref().unwrap().selected,
            1
        );
        assert_eq!(desktop.client.editing, click == 1);
    }
}

#[test]
fn profile_controls_align_in_both_themes() {
    let ctx = egui::Context::default();
    let mut desktop = layout_fixture(&ctx);
    for light in [false, true] {
        Desktop::apply_appearance(
            &ctx,
            &Appearance {
                light,
                ..Default::default()
            },
        );
        for width in [700., 1000.] {
            let mut modal_top = None;
            for page in [
                "SSH",
                "AWG",
                "VLESS",
                "SOCKS5",
                "routes",
                "apps",
                "CIDR",
                "password",
                "key",
                "import",
                "host",
                "host_key",
                "subscription",
                "xray",
                "invite",
                "edit",
                "update",
                "delete",
            ] {
                desktop.client.editing = page == "edit";
                desktop.client.confirming_delete = page == "delete";
                desktop.available_update = (page == "update").then(|| "9.9.9".to_string());
                desktop.new_profile_editor = None;
                desktop.self_hosted = matches!(page, "host" | "host_key");
                desktop.vless_host = (page == "xray").then(Default::default);
                desktop.invitations.close_import();
                desktop.routing = None;
                desktop.profile_tab = ProfileTab::Connection;
                desktop.client.draft.mode = match page {
                    "AWG" | "CIDR" => Mode::Awg,
                    "VLESS" => Mode::Vless,
                    "SOCKS5" => Mode::Socks5,
                    _ => Mode::SystemVpn,
                };
                if matches!(page, "routes" | "apps" | "CIDR") {
                    desktop.profile_tab = ProfileTab::Routing;
                    desktop.routing = Some(crate::Ipv4Routing {
                        by_application: page == "apps",
                        split: page == "CIDR",
                        ..Default::default()
                    });
                }
                let wizard = matches!(
                    page,
                    "password"
                        | "key"
                        | "import"
                        | "host"
                        | "host_key"
                        | "subscription"
                        | "xray"
                        | "invite"
                );
                if wizard {
                    desktop.new_profile_editor = Some(desktop.client.new_profile_editor());
                    let p = &mut desktop.new_profile_editor.as_mut().unwrap().draft;
                    match page {
                        "key" | "host_key" => p.authentication = Authentication::Key,
                        "import" => p.mode = Mode::Awg,
                        "subscription" => p.mode = Mode::Vless,
                        "invite" => desktop
                            .invitations
                            .open(crate::invite_ui::Operation::Import),
                        _ => {}
                    }
                }
                let mut draw = || {
                    ctx.run(
                        egui::RawInput {
                            screen_rect: Some(Rect::from_min_size(
                                egui::Pos2::ZERO,
                                vec2(width, 660.),
                            )),
                            ..Default::default()
                        },
                        |ctx| desktop.paint(ctx),
                    )
                };
                // Settle the modal's opening animation before comparing layouts.
                for _ in 0..if wizard { 16 } else { 2 } {
                    draw();
                }
                let frame = draw();
                let center = |label: &str| {
                    frame
                        .shapes
                        .iter()
                        .rev()
                        .find_map(|s| match &s.shape {
                            egui::Shape::Text(t) if t.galley.job.text == label => {
                                Some(t.pos.y + t.galley.size().y / 2.)
                            }
                            _ => None,
                        })
                        .unwrap_or_else(|| panic!("{page}: {label}"))
                };
                if wizard {
                    let y = center("Новый профиль");
                    assert!((y - *modal_top.get_or_insert(y)).abs() <= 1., "{page}: {y}");
                    if page == "import" {
                        assert!((center("Конфигурация AWG") - center("Открыть .conf")).abs() <= 1.);
                    }
                    if page == "xray" {
                        assert!((center("Настроить VLESS") - center("Отмена")).abs() <= 1.);
                        assert!(center("Транспорт VLESS") > center("Пароль SSH"));
                    }
                } else if matches!(page, "apps" | "routes" | "CIDR") {
                    assert!((center("Сохранить") - center("Отмена")).abs() <= 1.);
                } else if page == "update" {
                    center("Доступно обновление");
                } else if page == "delete" {
                    center("Удалить профиль");
                } else if page == "edit" {
                    center("Редактирование профиля");
                } else {
                    assert!((center("Параметры профиля") - center("Редактировать")).abs() <= 1.);
                }
            }
        }
    }
    LIGHT.set(false);
}

fn layout_fixture(ctx: &egui::Context) -> Desktop {
    let profile = crate::SavedProfile {
        name: "Домашний сервер".into(),
        connection: crate::tunnel::Profile {
            server: "home.example.com".into(),
            ..Default::default()
        },
        ..Default::default()
    };
    let client = Client {
        adapters: Default::default(),
        directory: Ok(std::path::PathBuf::new()),
        profiles: crate::Profiles {
            issued_awg: Vec::new(),
            entries: vec![profile.clone()],
            selected: Some(0),
        },
        draft: profile,
        local_port: "1080".into(),
        password: String::new(),
        tunnel: None,
        active_profile: None,
        disconnecting: None,
        notices: Vec::new(),
        confirming_delete: false,
        editing: false,
        keep_selection_on_insert: None,
    };
    Desktop::new(ctx, client).unwrap()
}

#[test]
fn sidebar_reverses_without_jumping() {
    let ctx = egui::Context::default();
    let height = |open, motion| {
        let mut delta = 0.;
        let _ = ctx.run(Default::default(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                let header = ui.button("SSH");
                let y = ui.cursor().top();
                sidebar_body(ui, &header, open, motion, 100., Color32::WHITE);
                delta = ui.cursor().top() - y;
            });
        });
        delta
    };
    assert_eq!(height(false, true), 0.);
    for _ in 0..7 {
        height(true, true);
    }
    let mid = height(true, true);
    assert!(mid > 0. && mid < 100.);
    let closing = height(false, true);
    assert!(closing > 0. && closing < mid);
    assert_eq!(height(true, false), 100.);
    assert_eq!(height(false, false), 0.);
}

#[test]
fn dashboard_and_editor_paint_the_figma_assets() {
    let ctx = egui::Context::default();
    let mut desktop = layout_fixture(&ctx);
    let input = || egui::RawInput {
        screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(1000.0, 660.0))),
        ..Default::default()
    };
    let desktop_frame = ctx.run(input(), |ctx| desktop.paint(ctx));
    let has_label = |frame: &egui::FullOutput, label: &str| {
        frame.shapes.iter().any(|shape|
            matches!(&shape.shape, egui::Shape::Text(text) if text.galley.job.text == label))
    };
    assert!(!has_label(&desktop_frame, "Другие протоколы"));
    for label in [
        "Домашний сервер",
        "SSH (VPN)",
        "SOCKS5",
        "AWG",
        "Другое",
        "Маршрутизация",
    ] {
        assert!(has_label(&desktop_frame, label), "Missing {label}");
    }
    let temp = tempfile::tempdir().unwrap();
    desktop.client.directory = Ok(temp.path().to_owned());
    for mode in [Mode::Socks5, Mode::SystemVpn] {
        desktop.client.set_mode(mode).unwrap();
        assert_eq!(desktop.client.profiles.selected, Some(0));
        let frame = ctx.run(input(), |ctx| desktop.paint(ctx));
        let sidebar_y = |label: &str| {
            frame
                .shapes
                .iter()
                .find_map(|s| match &s.shape {
                    egui::Shape::Text(t) if t.pos.x < 220.0 && t.galley.job.text == label => {
                        Some(t.pos.y)
                    }
                    _ => None,
                })
                .unwrap()
        };
        let y = sidebar_y("Домашний сервер");
        assert!(y > sidebar_y("SSH"));
        assert!(y < sidebar_y("AWG"));
    }
    let mut awg = desktop.client.draft.clone();
    awg.mode = Mode::Awg;
    awg.name = "fr".into();
    desktop.client.profiles.entries.push(awg.clone());
    for (label, ssh_visible, awg_visible) in [
        ("AWG", true, true),
        ("SSH", false, true),
        ("SSH", true, true),
        ("AWG", true, false),
    ] {
        let frame = ctx.run(input(), |ctx| desktop.paint(ctx));
        let pos = frame
            .shapes
            .iter()
            .find_map(|s| match &s.shape {
                egui::Shape::Text(t) if t.pos.x < 220.0 && t.galley.job.text == label => {
                    Some(t.pos + t.galley.size() * 0.5)
                }
                _ => None,
            })
            .unwrap();
        for pressed in [true, false] {
            let mut click = input();
            click.events.push(egui::Event::PointerMoved(pos));
            click.events.push(egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: Default::default(),
            });
            let _ = ctx.run(click, |ctx| desktop.paint(ctx));
        }
        for _ in 0..18 {
            let _ = ctx.run(input(), |ctx| desktop.paint(ctx));
        }
        let frame = ctx.run(input(), |ctx| desktop.paint(ctx));
        assert_eq!(has_label(&frame, "fr"), awg_visible);
        let ssh_in_sidebar = frame.shapes.iter().any(|shape| {
            matches!(&shape.shape,
                egui::Shape::Text(t) if t.pos.x < 220.0 && t.galley.job.text == "Домашний сервер")
        });
        assert_eq!(ssh_in_sidebar, ssh_visible);
        assert_eq!(desktop.client.profiles.selected, Some(0));
    }
    desktop.client.profiles.selected = Some(1);
    desktop.client.draft = awg;
    for width in [700.0, 1000.0] {
        let frame = ctx.run(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(width, 660.0))),
                ..Default::default()
            },
            |ctx| desktop.paint(ctx),
        );
        assert!(has_label(&frame, "fr"));
        for shape in frame.shapes {
            if let egui::Shape::Text(text) = shape.shape {
                if matches!(text.galley.job.text.as_str(), "SSH (VPN)" | "SOCKS5") {
                    panic!("SSH controls visible in AWG view");
                }
            }
        }
    }
    desktop.client.profiles.selected = Some(0);
    desktop.client.draft = desktop.client.profiles.entries[0].clone();
    desktop.client.profiles.entries.pop();
    desktop.new_profile();
    let _ = ctx.run(input(), |ctx| desktop.paint(ctx));
    for label in ["AWG", "Свой сервер", "Импорт конфигурации"] {
        let wizard = ctx.run(input(), |ctx| desktop.paint(ctx));
        if label == "Свой сервер" {
            assert!(has_label(&wizard, "Импорт конфигурации"));
            assert!(has_label(&wizard, "Конфигурация AWG"));
            desktop.new_profile_editor.as_mut().unwrap().password = "sample configuration".into();
        } else if label == "Импорт конфигурации" {
            assert!(desktop.self_hosted);
            assert_eq!(
                desktop
                    .new_profile_editor
                    .as_ref()
                    .unwrap()
                    .draft
                    .connection
                    .user,
                "root"
            );
            assert!(desktop
                .new_profile_editor
                .as_mut()
                .unwrap()
                .password
                .is_empty());
            assert!(has_label(&wizard, "Настроить AWG"));
            assert!(has_label(&wizard, "Адрес SSH"));
            desktop.new_profile_editor.as_mut().unwrap().password = "sample password".into();
        }
        let target = wizard
            .shapes
            .iter()
            .find_map(|s| match &s.shape {
                egui::Shape::Text(t) if t.pos.x > 220. && t.galley.job.text == label => {
                    Some(t.pos + t.galley.size() * 0.5)
                }
                _ => None,
            })
            .expect("AWG source selector");
        for pressed in [true, false] {
            let mut click = input();
            click.events.push(egui::Event::PointerMoved(target));
            click.events.push(egui::Event::PointerButton {
                pos: target,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: Default::default(),
            });
            let _ = ctx.run(click, |ctx| desktop.paint(ctx));
        }
        let _ = ctx.run(input(), |ctx| desktop.paint(ctx));
    }
    let wizard = ctx.run(input(), |ctx| desktop.paint(ctx));
    assert!(!desktop.self_hosted);
    assert!(desktop
        .new_profile_editor
        .as_mut()
        .unwrap()
        .password
        .is_empty());
    assert!(has_label(&wizard, "Конфигурация AWG"));
    assert!(!has_label(&wizard, "Настроить AWG"));
    let mut escape = input();
    escape.events.push(egui::Event::Key {
        key: egui::Key::Escape,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Default::default(),
    });
    let _ = ctx.run(escape, |ctx| desktop.paint(ctx));
    assert!(desktop.new_profile_editor.is_none());
    assert_eq!(desktop.client.profiles.selected, Some(0));
    let meshes = ctx.tessellate(desktop_frame.shapes, desktop_frame.pixels_per_point);
    {
        let image = &desktop.assets.mark;
        assert!(
            meshes.iter().any(|item| matches!(&item.primitive,
                egui::epaint::Primitive::Mesh(mesh) if mesh.texture_id == image.texture.id())),
            "Missing artwork: {}",
            image.texture.name()
        );
    }
    desktop.client.editing = true;
    let _ = ctx.run(input(), |ctx| desktop.paint(ctx));
    let editor_frame = ctx.run(input(), |ctx| desktop.paint(ctx));
    assert!(ctx
        .tessellate(editor_frame.shapes, editor_frame.pixels_per_point)
        .iter()
        .any(
            |item| matches!(&item.primitive, egui::epaint::Primitive::Mesh(mesh)
                if mesh.texture_id == desktop.assets.close.texture.id())
        ));
    desktop.client.report(Ok(()), Some("Сохранено."));
    desktop.client.report(Err("Ошибка SSH.".into()), None);
    let _ = ctx.run(input(), |ctx| desktop.paint(ctx));
    assert_eq!(desktop.toasts.len(), 2);
    assert!(desktop.client.notices.is_empty());
    for notice in &desktop.toasts {
        assert_eq!(
            notice.expires + TOAST_MOTION - notice.entered,
            Duration::from_millis(1500)
        );
    }
    let toast = &desktop.toasts[0];
    assert_eq!(toast.offset(toast.entered, TOAST_MOTION), 1.0);
    assert_eq!(
        toast.offset(toast.entered + TOAST_MOTION / 2, TOAST_MOTION),
        0.5
    );
    assert_eq!(
        toast.offset(toast.expires + TOAST_MOTION, TOAST_MOTION),
        1.0
    );
    desktop.toasts[0].expires = Instant::now() - TOAST_MOTION;
    let _ = ctx.run(input(), |ctx| desktop.paint(ctx));
    assert_eq!(desktop.toasts.len(), 1);
    assert_eq!(desktop.toasts[0].message, "Ошибка SSH.");
    assert_eq!(
        localized_notice("Cannot use local address 127.0.0.1".into()),
        "Недоступен локальный адрес 127.0.0.1"
    );
    desktop.update = Some(UpdateJob::Check {
        automatic: true,
        worker: thread::spawn(|| Err("Нет сети".into())),
    });
    while desktop.update.is_some() {
        desktop.poll_update(&ctx);
        thread::yield_now();
    }
    assert!(desktop
        .client
        .notices
        .iter()
        .any(|(m, error)| *error && m == "Нет сети"));
}

#[test]
fn compact_routes_keep_actions_in_view() {
    for apps in [false, true] {
        let ctx = egui::Context::default();
        let mut desktop = layout_fixture(&ctx);
        desktop.profile_tab = ProfileTab::Routing;
        desktop.routing = Some(crate::Ipv4Routing {
            split: !apps,
            by_application: apps,
            ..Default::default()
        });
        let mut run = || {
            ctx.run(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(700., 520.))),
                    ..Default::default()
                },
                |ctx| desktop.paint(ctx),
            )
        };
        run();
        let frame = run();
        for label in ["Сохранить", "Отмена"] {
            assert!(frame.shapes.iter().any(|s|matches!(&s.shape,egui::Shape::Text(t) if t.galley.job.text==label && t.pos.y+t.galley.size().y <= s.clip_rect.bottom().min(510.))),"{label} apps={apps}");
        }
    }
}

#[test]
fn compact_notices_wait_for_a_visible_slot() {
    let ctx = egui::Context::default();
    let mut desktop = layout_fixture(&ctx);
    desktop.client.notices = vec![("A".into(), false), ("B".into(), true), ("C".into(), false)];
    let _ = ctx.run(
        egui::RawInput {
            screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(700., 520.))),
            ..Default::default()
        },
        |ctx| {
            desktop.show_toasts(ctx, ctx.screen_rect());
        },
    );
    assert_eq!(desktop.toasts.len(), 2);
    assert_eq!(desktop.client.notices[0].0, "C");
}

#[test]
fn translated_auth_and_confirmation() {
    ENGLISH.set(true);
    assert_eq!(tr("Приватный ключ"), "Private key");
    assert_eq!(
        tr("Вы уверены, что хотите удалить профиль?"),
        "Are you sure you want to delete this profile?"
    );
    ENGLISH.set(false);
}

#[test]
fn ordinary_profiles_hide_management_and_keep_distinct_suffixes() {
    let ctx = egui::Context::default();
    let mut desktop = layout_fixture(&ctx);
    desktop.profile_tab = ProfileTab::Users;
    let out = ctx.run(egui::RawInput::default(), |ctx| {
        desktop.paint(ctx);
        let painter = ctx.debug_painter();
        let name = compact_name(&painter, "Admin Windows 11 Laptop 42", 100., 14.);
        assert!(
            name.starts_with('A') && name.contains('…') && name.ends_with("42"),
            "{name}"
        );
    });
    assert!(desktop.profile_tab == ProfileTab::Connection);
    assert!(!out
        .shapes
        .iter()
        .any(|s| matches!(&s.shape,egui::Shape::Text(t) if t.galley.job.text=="Пользователи")));
}

#[test]
fn route_shortcut_fits_and_opens_on_small_screens() {
    let ctx = egui::Context::default();
    let mut desktop = layout_fixture(&ctx);
    let mut draw = |events| {
        ctx.run(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(700., 520.))),
                events,
                ..Default::default()
            },
            |ctx| desktop.paint(ctx),
        )
    };
    draw(vec![]);
    let frame = draw(vec![]);
    let pos = frame
        .shapes
        .iter()
        .find_map(|s| match &s.shape {
            egui::Shape::Text(t) if t.galley.job.text == "Весь IPv4-трафик" => {
                Some(t.pos + t.galley.size() * 0.5)
            }
            _ => None,
        })
        .expect("routing shortcut");
    assert!(pos.y < 500., "{pos:?}");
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
    assert!(desktop.profile_tab == ProfileTab::Routing);
}

#[test]
fn notices_do_not_shift_or_block_profile_controls() {
    for width in [700., 1000.] {
        let ctx = egui::Context::default();
        let mut d = layout_fixture(&ctx);
        let temp = tempfile::tempdir().unwrap();
        d.client.directory = Ok(temp.path().to_owned());
        d.animate_connection = false;
        let draw = |d: &mut Desktop, events| {
            ctx.run(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(width, 520.))),
                    events,
                    ..Default::default()
                },
                |ctx| d.paint(ctx),
            )
        };
        let position = |out: &egui::FullOutput, label: &str| {
            out.shapes
                .iter()
                .find_map(|s| match &s.shape {
                    egui::Shape::Text(t) if t.galley.job.text == label => {
                        Some(t.pos + t.galley.size() * 0.5)
                    }
                    _ => None,
                })
                .expect(label)
        };
        draw(&mut d, vec![]);
        let before = draw(&mut d, vec![]);
        d.client.notices = vec![
            ("First\nline two\nline three".into(), false),
            ("Second notification for this profile".into(), true),
        ];
        draw(&mut d, vec![]);
        let after = draw(&mut d, vec![]);
        for label in [
            "Не подключено",
            "SOCKS5",
            "Редактировать",
            "Параметры профиля",
        ] {
            assert_eq!(position(&before, label), position(&after, label));
        }
        let click = |d: &mut Desktop, pos| {
            for pressed in [true, false] {
                draw(
                    d,
                    vec![
                        egui::Event::PointerMoved(pos),
                        egui::Event::PointerButton {
                            pos,
                            button: egui::PointerButton::Primary,
                            pressed,
                            modifiers: Default::default(),
                        },
                    ],
                );
            }
        };
        let edit = position(&after, "Редактировать");
        let body = position(&after, "Second notification for this profile");
        assert!(
            (edit.y - body.y).abs() <= 18. && (edit.x - body.x).abs() < 95.,
            "test needs overlapping controls: {edit:?} {body:?}"
        );
        click(&mut d, edit);
        assert!(d.client.editing, "blocked edit button at {width}");
        d.client.editing = false;
        draw(&mut d, vec![]);
        let close = pos2(
            width - 31.,
            position(&after, "First\nline two\nline three").y + 8.,
        );
        click(&mut d, close);
        draw(&mut d, vec![]);
        assert_eq!(d.toasts.len(), 1);
        let pos = position(&after, "RU");
        click(&mut d, pos);
        assert!(d.appearance.english, "blocked language button at {width}");
        ENGLISH.set(false);
    }
}

#[test]
fn field_edges_contrast_with_fill_in_both_themes() {
    let lum = |c: Color32| {
        let [r, g, b, _] = egui::Rgba::from(c).to_array();
        0.2126 * r + 0.7152 * g + 0.0722 * b
    };
    for light in [false, true] {
        LIGHT.set(light);
        let frame = input_frame();
        let a = lum(frame.fill);
        let b = lum(frame.stroke.color);
        assert!((a.max(b) + 0.05) / (a.min(b) + 0.05) >= 3.);
    }
    LIGHT.set(false);
}
