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
    let action_icon = |label| icons::action_icon(label).map(|icon| icon.name);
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
            egui::Shape::Mesh(mesh)
                if mesh.calc_bounds().size() == vec2(icons::ICON_SIZE, icons::ICON_SIZE) =>
            {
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

#[cfg(windows)]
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
            servers: Vec::new(),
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
    assert!(desktop.new_profile_editor.is_some());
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

fn frame_has_crown(ctx: &egui::Context, frame: &egui::FullOutput) -> bool {
    let icon = egui::Id::new(("lucide", "crown"));
    let texture = ctx.data(|data| data.get_temp::<egui::TextureHandle>(icon));
    texture.is_some_and(|texture| {
        frame
            .shapes
            .iter()
            .any(|s| matches!(&s.shape, egui::Shape::Mesh(mesh) if mesh.texture_id == texture.id()))
    })
}

#[test]
fn crown_follows_saved_owner_across_protocols() {
    let ctx = egui::Context::default();
    let mut d = layout_fixture(&ctx);
    let has_crown = |d: &mut Desktop| {
        let frame = ctx.run(Default::default(), |ctx| d.paint(ctx));
        frame_has_crown(&ctx, &frame)
    };
    let mut login = d.client.draft.clone();
    login.connection.user = "root".into();
    login.authentication = Authentication::Key;
    for mode in [Mode::Awg, Mode::Vless] {
        let mut device = d.client.draft.clone();
        device.mode = mode;
        device.managed_host = Some(login.connection.server.clone());
        device.connection.server = "vpn.example.org:443".into();
        login.methods.push(device);
    }
    d.client.profiles.entries[0] = login;
    for mode in [Mode::SystemVpn, Mode::Awg, Mode::Vless] {
        if mode != Mode::SystemVpn {
            d.client.profiles.activate_method(0, 0);
        }
        d.client.draft = d.client.profiles.entries[0].clone();
        assert!(d.client.draft.mode == mode);
        assert!(has_crown(&mut d));
    }
    d.client.profiles.servers.clear();
    assert!(!has_crown(&mut d));
}

#[test]
fn server_management_requires_direct_root_login() {
    let mut p = crate::SavedProfile::default();
    p.connection.user = "root".into();
    for mode in [Mode::SystemVpn, Mode::Socks5] {
        p.mode = mode;
        assert!(p.manages_server());
    }
    p.mode = Mode::Awg;
    assert!(!p.manages_server());
    p.mode = Mode::Socks5;
    p.connection.user = "stv_0123456789abcdef".into();
    p.connection.host_key = Some("pinned key".into());
    assert!(!p.manages_server());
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
            servers: Vec::new(),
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
fn home_subscription_details_toggle() {
    for size in [vec2(700., 520.), vec2(3440., 1376.)] {
        let ctx = egui::Context::default();
        let mut d = layout_fixture(&ctx);
        d.appearance.scene = 8;
        d.home.visible = true;
        let mut profile = d.client.draft.clone();
        profile.mode = Mode::Vless;
        profile.subscription = Some(crate::vless::Subscription {
            announcement: None,
            source: vec![],
            selected: 0,
            nodes: ["node-one", "node-two"]
                .into_iter()
                .map(|name| crate::vless::Node {
                    name: name.into(),
                    endpoint: format!("{name}.example.org:443"),
                })
                .collect(),
        });
        d.client.profiles.entries = vec![profile.clone()];
        d.client.profiles.selected = Some(0);
        d.client.draft = profile;
        let mut draw = |events| {
            ctx.run(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(pos2(0., 0.), size)),
                    events,
                    ..Default::default()
                },
                |ctx| {
                    egui::CentralPanel::default()
                        .frame(egui::Frame::NONE)
                        .show(ctx, |ui| {
                            d.paint_home(ui);
                        });
                },
            )
        };
        let find = |frame: &egui::FullOutput, label: &str| {
            frame.shapes.iter().find_map(|s| match &s.shape {
                egui::Shape::Text(t) if t.galley.job.text == label => {
                    Some(t.pos + t.galley.size() * 0.5)
                }
                _ => None,
            })
        };
        let mut previous = None;
        for expanded in [false, true, false] {
            let mut steps = 0;
            for _ in 0..28 {
                let frame = draw(vec![]);
                let y = find(&frame, "Подключить").unwrap().y;
                if let Some(last) = previous {
                    let delta: f32 = y - last;
                    assert!(delta.abs() < size.y * 0.04, "jump: {delta}");
                    if delta.abs() > 0.01 {
                        assert_eq!(delta < 0., expanded);
                        steps += 1;
                    }
                }
                previous = Some(y);
            }
            if expanded {
                assert!(steps > 8);
            }
            let frame = draw(vec![]);
            let pos = find(
                &frame,
                if expanded {
                    "Скрыть подробности"
                } else {
                    "Подробнее о подписке"
                },
            )
            .unwrap();
            assert!(pos.y < size.y);
            assert_eq!(find(&frame, "node-two").is_some(), expanded);
            assert!(frame.shapes.iter().any(|s|matches!(&s.shape,egui::Shape::Mesh(mesh) if mesh.vertices.iter().any(|v|v.pos.y==size.y && v.pos.x==0.))));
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
    }
}

#[test]
fn double_click_connects_selected_subscription_node() {
    let ctx = egui::Context::default();
    let temp = tempfile::tempdir().unwrap();
    let profile = crate::SavedProfile {
        mode: Mode::Vless,
        subscription: Some(crate::vless::Subscription {
            announcement: None,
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
            servers: Vec::new(),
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
fn footer_keeps_primary_on_the_right_and_wraps_without_overflow() {
    let ctx = egui::Context::default();
    for width in [190., 410.] {
        let _ = ctx.run(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(width, 180.))),
                ..Default::default()
            },
            |ctx| {
                egui::CentralPanel::default()
                    .frame(Frame::NONE)
                    .show(ctx, |ui| {
                        let bounds = ui.available_rect_before_wrap();
                        let (primary, cancel) = right_actions(ui, |ui| {
                            let primary = pill(ui, "Сохранить", 112., true).rect;
                            let cancel = pill(ui, "Отмена", 90., false).rect;
                            (primary, cancel)
                        })
                        .inner;
                        assert!((primary.right() - bounds.right()).abs() <= 1.);
                        assert!(cancel.left() >= bounds.left() - 1.);
                        if width < 210. {
                            assert!(cancel.top() >= primary.bottom());
                            assert!((cancel.right() - primary.right()).abs() <= 1.);
                        } else {
                            assert!((primary.left() - cancel.right() - 8.).abs() <= 1.);
                            assert!((primary.center().y - cancel.center().y).abs() <= 1.);
                        }
                    });
            },
        );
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
        for (width, height) in [(700., 520.), (700., 660.), (1000., 660.)] {
            let mut password_top = 0.;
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
                                vec2(width, height),
                            )),
                            ..Default::default()
                        },
                        |ctx| desktop.paint(ctx),
                    )
                };
                // Measure the settled screen, after the outgoing layer has left.
                for _ in 0..(SELECTION_SECONDS * 60.).ceil() as usize + 2 {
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
                    assert!(y >= 20. && center("Отмена") < height - 20., "{page}: {y}");
                    if page == "password" {
                        password_top = y;
                        assert!(
                            (center("Протокол") - center("SSH")).abs() <= 1.,
                            "protocol {} SSH {}",
                            center("Протокол"),
                            center("SSH")
                        );
                    }
                    if page == "key" {
                        assert!(
                            center("Пароль приватного ключа") + 50. < center("Отмена"),
                            "passphrase cut off at {height}"
                        );
                        assert!(
                            (y - password_top).abs() <= 1.,
                            "key tab shifted: {y} vs {password_top}"
                        );
                    }
                    if page == "subscription" {
                        assert!(
                            (y - password_top).abs() <= 1.,
                            "import tab shifted: {y} vs {password_top}"
                        );
                    }
                    if page == "import" {
                        assert!((center("Конфигурация AWG") - center("Открыть .conf")).abs() <= 1.);
                    }
                    if page == "xray" {
                        assert!((center("Проверить сервер") - center("Отмена")).abs() <= 1.);
                        assert!(center("Пароль SSH") < center("Отмена"));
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

pub(super) fn layout_fixture(ctx: &egui::Context) -> Desktop {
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
            servers: Vec::new(),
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
fn routing_tab_resizes_continuously_in_both_directions() {
    for user in ["user", "root"] {
        check_routing_transition(user);
    }
}

fn check_routing_transition(user: &str) {
    let ctx = egui::Context::default();
    let mut d = layout_fixture(&ctx);
    d.client.profiles.entries[0].connection.user = user.into();
    d.client.draft = d.client.profiles.entries[0].clone();
    d.animate_connection = true;
    let mut draw = |time, events| {
        ctx.run(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    vec2(1000., 660.),
                )),
                time: Some(time),
                events,
                ..Default::default()
            },
            |ctx| d.paint(ctx),
        )
    };
    draw(0., vec![]);
    let mut frame = draw(0.1, vec![]);
    for (start, label) in [(1., "Маршрутизация"), (2., "Подключение")] {
        let pos = frame
            .shapes
            .iter()
            .find_map(|s| match &s.shape {
                egui::Shape::Text(t) if t.galley.job.text == label => {
                    Some(t.pos + t.galley.size() * 0.5)
                }
                _ => None,
            })
            .unwrap();
        let click = |pressed| {
            vec![
                egui::Event::PointerMoved(pos),
                egui::Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: Default::default(),
                },
            ]
        };
        frame = draw(start - 0.01, click(true));
        let mut heights = Vec::new();
        let mut option_y = None;
        for i in 0..21 {
            let panel = frame
                .shapes
                .iter()
                .find_map(|s| match &s.shape {
                    egui::Shape::Rect(r)
                        if r.rect.width() > 400. && r.rect.top() > 95. && r.rect.contains(pos) =>
                    {
                        Some(r.rect)
                    }
                    _ => None,
                })
                .unwrap();
            heights.push(panel.height());
            if label == "Маршрутизация" {
                assert!(
                    frame.shapes.iter().any(|s| matches!(&s.shape,
                        egui::Shape::Text(t) if t.galley.job.text == label
                            && s.clip_rect.contains(pos)
                            && (t.pos + t.galley.size() * 0.5).distance(pos) < 1.
                    )),
                    "Missing tab label at frame {i}"
                );
                for s in &frame.shapes {
                    if let egui::Shape::Text(t) = &s.shape {
                        // Ignore the outgoing connection summary farther down the card.
                        if t.galley.job.text == "Весь IPv4-трафик" && t.pos.y < panel.top() + 160.
                        {
                            let y = option_y.get_or_insert(t.pos.y);
                            assert!((*y - t.pos.y).abs() < 1., "Option jumped at frame {i}");
                        }
                    }
                }
            }
            frame = draw(
                start + i as f64 / 60.,
                if i == 0 { click(false) } else { vec![] },
            );
        }
        if label == "Маршрутизация" {
            assert!(option_y.is_some());
            assert!(!frame.shapes.iter().any(|s| matches!(&s.shape,
                egui::Shape::Text(t) if t.galley.job.text == label && t.pos.y > pos.y + 20.
            )));
        }
        let delta = heights.last().unwrap() - heights[0];
        assert!(delta.abs() > 1., "{label}: {heights:?}");
        for pair in heights.windows(2) {
            let step = (pair[1] - pair[0]) / delta;
            assert!((-0.001..=0.25).contains(&step), "{label}: {heights:?}");
        }
    }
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
    assert!(!has_label(&desktop_frame, "Доступы"));
    for label in [
        "Домашний сервер",
        "SSH (VPN)",
        "SOCKS5",
        "Профили",
        "Управление сервером",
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
        assert!(has_label(&frame, "Домашний сервер"));
        assert!(!has_label(&frame, "AWG"));
        assert!(!has_label(&frame, "VLESS"));
    }
    let mut awg = desktop.client.draft.clone();
    awg.mode = Mode::Awg;
    awg.name = "fr".into();
    desktop.client.profiles.entries.push(awg.clone());
    for (label, expected) in [("fr", 1), ("Домашний сервер", 0), ("fr", 1)] {
        let frame = ctx.run(input(), |ctx| desktop.paint(ctx));
        let pos = frame
            .shapes
            .iter()
            .find_map(|s| match &s.shape {
                egui::Shape::Text(t) if t.galley.job.text == label => {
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
        assert!(has_label(&frame, "fr") && has_label(&frame, "Домашний сервер"));
        assert_eq!(desktop.client.profiles.selected, Some(expected));
        assert!(desktop.client.tunnel.is_none());
    }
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
    for label in ["Импорт конфигурации", "Свой сервер", "Импорт конфигурации"]
    {
        let wizard = ctx.run(input(), |ctx| desktop.paint(ctx));
        if label == "Свой сервер" {
            assert!(has_label(&wizard, "Импорт конфигурации"));
            assert!(has_label(&wizard, "Конфигурация AWG"));
            desktop.new_profile_editor.as_mut().unwrap().password = "sample configuration".into();
        } else if desktop.self_hosted {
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
            assert!(has_label(&wizard, "Проверить сервер"));
            assert!(!has_label(&wizard, "Настроить AWG"));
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
    assert_eq!(desktop.toasts.len(), 1);
    assert_eq!(desktop.client.notices.len(), 1);
    for notice in &desktop.toasts {
        assert_eq!(
            notice.expires + TOAST_MOTION - notice.entered,
            if notice.error {
                Duration::from_secs(6)
            } else {
                Duration::from_millis(1500)
            }
        );
    }
    let toast = &desktop.toasts[0];
    assert_eq!(toast.message, "Ошибка SSH.");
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
    assert_eq!(desktop.toasts[0].message, "Сохранено.");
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
    assert!(!desktop.client.notices.iter().any(|(m, _)| m == "Нет сети"));
    desktop.update = Some(UpdateJob::Check {
        automatic: false,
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
    assert_eq!(desktop.toasts.len(), 1);
    assert_eq!(desktop.toasts[0].message, "B");
    assert_eq!(desktop.client.notices[0].0, "A");
    assert_eq!(desktop.client.notices[1].0, "C");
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
fn routing_tab_and_summary_fit_small_screens() {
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
    assert!(frame.shapes.iter().any(|s|matches!(&s.shape,egui::Shape::Text(t) if t.galley.job.text=="Весь IPv4-трафик" && t.pos.y <500.)));
    let pos = frame
        .shapes
        .iter()
        .find_map(|s| match &s.shape {
            egui::Shape::Text(t) if t.galley.job.text == "Маршрутизация" => {
                Some(t.pos + t.galley.size() * 0.5)
            }
            _ => None,
        })
        .expect("routing tab");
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
            ("Second notification for this profile".into(), false),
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
        let body = position(&after, "First\nline two\nline three");
        assert!(body.y < 60. && body.y + 40. < edit.y);
        assert!(body.x < position(&after, "Не подключено").x);
        click(&mut d, edit);
        assert!(d.client.editing, "blocked edit button at {width}");
        d.client.editing = false;
        draw(&mut d, vec![]);
        let close = after
            .shapes
            .iter()
            .find_map(|s| match &s.shape {
                egui::Shape::Rect(r)
                    if r.rect.contains(body) && r.rect.height() <= 55. && r.rect.width() > 70. =>
                {
                    Some(r.rect.right_center() - vec2(15., 0.))
                }
                _ => None,
            })
            .expect("notice");
        click(&mut d, close);
        draw(&mut d, vec![]);
        assert_eq!(d.toasts.len(), 1);
        assert_eq!(d.toasts[0].message, "Second notification for this profile");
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

#[test]
fn sidebar_scroll_selects_a_hidden_profile_without_connecting() {
    let ctx = egui::Context::default();
    let mut desktop = layout_fixture(&ctx);
    let temp = tempfile::tempdir().unwrap();
    desktop.client.directory = Ok(temp.path().into());
    for i in 1..12 {
        let mut p = desktop.client.draft.clone();
        p.name = format!("Profile {i}");
        desktop.client.profiles.entries.push(p);
    }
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
    let click = |pos, pressed| {
        vec![
            egui::Event::PointerMoved(pos),
            egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: Default::default(),
            },
        ]
    };
    draw(vec![]);
    draw(vec![
        egui::Event::PointerMoved(pos2(80., 212.)),
        egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: vec2(0., -180.),
            modifiers: Default::default(),
        },
    ]);
    for _ in 0..30 {
        draw(vec![]);
    }
    let frame = draw(vec![]);
    let pos = frame
        .shapes
        .iter()
        .find_map(|s| match &s.shape {
            egui::Shape::Text(t) if t.galley.job.text == "Profile 4" => {
                Some(t.pos + t.galley.size() * 0.5)
            }
            _ => None,
        })
        .expect("profile in sidebar");
    for pressed in [true, false] {
        draw(click(pos, pressed));
    }
    let frame = draw(vec![]);
    assert!(frame.shapes.iter().any(|s|matches!(&s.shape,egui::Shape::Text(t) if t.pos.x<184. && t.galley.job.text=="Profile 4")));
    assert_eq!(desktop.client.profiles.selected, Some(4));
    assert!(desktop.client.tunnel.is_none());
}

#[test]
fn server_technology_clicks_use_selected_owner_without_connecting() {
    for label in ["AWG", "VLESS", "OpenFlux"] {
        let ctx = egui::Context::default();
        let mut d = layout_fixture(&ctx);
        let temp = tempfile::tempdir().unwrap();
        d.client.directory = Ok(temp.path().into());
        let mut other = d.client.draft.clone();
        other.connection.user = "root".into();
        other.connection.server = "other.example.org".into();
        other.openflux_host = Some(other.connection.server.clone());
        other.authentication = Authentication::Key;
        d.client.profiles.entries.insert(0, other);
        d.client.profiles.selected = Some(1);
        d.client.draft.connection.user = "root".into();
        d.client.draft.authentication = Authentication::Key;
        d.client.profiles.entries[1] = d.client.draft.clone();
        let mut draw = |events| {
            ctx.run(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(700., 520.))),
                    events,
                    ..Default::default()
                },
                |ctx| d.paint(ctx),
            )
        };
        draw(vec![]);
        let frame = draw(vec![]);
        let pos = frame
            .shapes
            .iter()
            .find_map(|s| match &s.shape {
                egui::Shape::Text(t) if t.pos.x > 190. && t.galley.job.text == label => {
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
        for _ in 0..(SELECTION_SECONDS * 60.).ceil() as usize + 2 {
            draw(vec![]);
        }
        let frame = draw(vec![]);
        if label == "OpenFlux" {
            let has = |name: &str| {
                frame.shapes.iter().any(
                    |s| matches!(&s.shape,egui::Shape::Text(t) if t.galley.job.text.contains(name)),
                )
            };
            assert!(has("OpenFlux · home.example.com"));
            assert!(!has("other.example.org"));
            assert!(d.client.profiles.entries[1].openflux_host.is_none());
        } else {
            assert_eq!(d.hosted_access, 2);
            assert_eq!(d.self_hosted, label == "AWG");
            assert_eq!(d.vless_host.is_some(), label == "VLESS");
            let editor = d.new_profile_editor.as_ref().unwrap();
            assert!(editor.password.is_empty());
            assert_eq!(editor.draft.name, d.client.draft.name);
        }
        assert!(d.client.tunnel.is_none() && d.awg_setup.is_none() && d.profile_setup.is_none());
    }
}

#[test]
fn managed_awg_uses_vault_for_all_methods_without_creating_ssh_profiles() {
    let ctx = egui::Context::default();
    let mut d = layout_fixture(&ctx);
    let temp = tempfile::tempdir().unwrap();
    d.client.directory = Ok(temp.path().into());
    let mut owner = d.client.draft.clone();
    owner.connection.user = "root".into();
    owner.authentication = Authentication::Key;
    let mut unrelated = owner.clone();
    unrelated.connection.server = "other.example.org".into();
    d.client.profiles.servers = vec![unrelated, owner];
    let p = &mut d.client.draft;
    p.mode = Mode::Awg;
    p.name = "aezaAWG".into();
    p.connection.server = "vpn.example.org:37681".into();
    p.awg_peer = Some(crate::profiles::AwgPeer {
        host: "home.example.com".into(),
        container: "amnezia-awg2".into(),
        public_key: "test".into(),
    });
    d.client.profiles.entries[0] = p.clone();
    assert_eq!(d.client.profiles.server_owner(0), Some(2));
    let mut draw = |events| {
        ctx.run(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(700., 520.))),
                events,
                ..Default::default()
            },
            |ctx| d.paint(ctx),
        )
    };
    draw(vec![]);
    let mut frame = draw(vec![]);
    let has_label = |frame: &egui::FullOutput, label: &str| {
        frame.shapes.iter().any(|shape|
            matches!(&shape.shape, egui::Shape::Text(text) if text.galley.job.text == label))
    };
    for (method, expected, after_cancel) in [
        ("SSH", "Весь IPv4-трафик", None),
        ("OpenFlux", "OpenFlux · home.example.com", None),
        (
            "VLESS",
            "Проверить сервер",
            Some("OpenFlux · home.example.com"),
        ),
        ("AWG", "Сервер AWG", None),
        ("VLESS", "Проверить сервер", Some("Сервер AWG")),
        ("VLESS", "Проверить сервер", None),
    ] {
        let pos = frame
            .shapes
            .iter()
            .find_map(|s| match &s.shape {
                egui::Shape::Text(t) if t.pos.x > 190. && t.galley.job.text == method => {
                    Some(t.pos + t.galley.size() * 0.5)
                }
                _ => None,
            })
            .expect(method);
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
        for _ in 0..(SELECTION_SECONDS * 60.).ceil() as usize + 2 {
            draw(vec![]);
        }
        frame = draw(vec![]);
        assert!(has_label(&frame, expected), "{method}: {expected}");
        assert!(frame_has_crown(&ctx, &frame), "Missing crown for {method}");
        if let Some(previous) = after_cancel {
            draw(vec![egui::Event::Key {
                key: egui::Key::Escape,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Default::default(),
            }]);
            for _ in 0..16 {
                draw(vec![]);
            }
            frame = draw(vec![]);
            assert!(has_label(&frame, previous));
            assert!(!has_label(&frame, "Настроить VLESS"));
            assert!(
                ctx.memory(|m| m.focused()).is_none(),
                "Pointer-opened VLESS restored keyboard focus"
            );
        }
    }
    assert_eq!(d.hosted_access, 2);
    assert_eq!(d.client.profiles.entries.len(), 1);
    assert!(d.client.draft.mode == Mode::Awg);
    assert!(d.client.tunnel.is_none() && d.profile_setup.is_none());
    let editor = d.new_profile_editor.as_mut().unwrap();
    let owner = editor.profiles.servers[1].clone();
    let mut device = crate::SavedProfile {
        mode: Mode::Vless,
        name: "VLESS".into(),
        ..Default::default()
    };
    device.connection.server = "other-endpoint.test:443".into();
    editor.profiles.attach_method(owner, device, None);
    editor.load_selection();
    d.vless_host = None;
    let _ = ctx.run(egui::RawInput::default(), |ctx| d.paint(ctx));
    assert!(d.client.draft.mode == Mode::Vless);
    assert_eq!(d.client.profiles.entries.len(), 1);
    assert_eq!(d.client.draft.name, "aezaAWG");
    assert_eq!(d.client.draft.methods.len(), 1);
    assert!(d.client.draft.methods[0].mode == Mode::Awg);
}

#[test]
fn transition_eases_to_rest_and_respects_disabled_motion() {
    let ctx = egui::Context::default();
    assert_eq!(enter_progress(&ctx, 0.), 0.);
    let middle = enter_progress(&ctx, 0.1);
    assert!(middle > 0.5 && middle < 1.);
    assert_eq!(enter_progress(&ctx, ENTER_SECONDS), 1.);
    ctx.data_mut(|d| d.insert_temp(egui::Id::new("motion-enabled"), false));
    assert_eq!(enter_progress(&ctx, 0.), 1.);
}

#[test]
fn closing_modal_fades_and_blocks_the_page_until_finished() {
    let ctx = egui::Context::default();
    let id = egui::Id::new("closing-test");
    let draw = |time, open| {
        let output = ctx.run(
            egui::RawInput {
                time: Some(time),
                ..Default::default()
            },
            |ctx| {
                if open {
                    animated_modal(ctx, id).show(ctx, |ui| {
                        let (rect, _) =
                            ui.allocate_exact_size(vec2(70., 30.), egui::Sense::hover());
                        ui.painter().rect_filled(rect, 0., Color32::GREEN);
                    });
                }
                finish_modals(ctx);
            },
        );
        output.shapes.iter().find_map(|s| match &s.shape {
            egui::Shape::Rect(r) if r.fill.g() > 0 && r.fill.r() == 0 && r.fill.b() == 0 => {
                Some((r.rect.top(), r.fill.a()))
            }
            _ => None,
        })
    };
    draw(0., true);
    draw(0.1, true);
    let shown = draw(0.5, true).unwrap();
    assert_eq!(draw(0.51, false), Some(shown));
    let middle = draw(0.62, false).unwrap();
    assert!(middle.0 > shown.0 && middle.1 < shown.1 && middle.1 > 0);
    assert!(!ctx.memory(|m| m.allows_interaction(egui::LayerId::background())));
    assert!(draw(0.8, false).is_none());
    draw(0.82, false);
    assert!(ctx.memory(|m| m.allows_interaction(egui::LayerId::background())));
}

#[test]
fn management_shows_only_current_server_credentials_and_services() {
    let ctx = egui::Context::default();
    let mut desktop = layout_fixture(&ctx);
    let mut other = desktop.client.draft.clone();
    other.connection.server = "other.example.com".into();
    other.connection.user = "root".into();
    other.name = "Other login".into();
    desktop.client.profiles.servers.push(other);
    let draw = |d: &mut Desktop, events| {
        ctx.run(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(700., 520.))),
                events,
                ..Default::default()
            },
            |ctx| d.paint(ctx),
        )
    };
    let rect_for = |frame: &egui::FullOutput, label: &str| {
        frame.shapes.iter().find_map(|s| match &s.shape {
            egui::Shape::Text(t) if t.galley.job.text == label => {
                Some(Rect::from_min_size(t.pos, t.galley.size()))
            }
            _ => None,
        })
    };
    let click = |d: &mut Desktop, label: &str| {
        let frame = draw(d, vec![]);
        let pos = rect_for(&frame, label).expect(label).center();
        assert!(pos.x > 184. && pos.y < 520., "{label}: {pos:?}");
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
        for _ in 0..45 {
            draw(d, vec![]);
        }
        draw(d, vec![])
    };
    draw(&mut desktop, vec![]);
    let frame = click(&mut desktop, "Управление сервером");
    assert!(rect_for(&frame, "Other login").is_none());
    for label in [
        "Скрыть SSH",
        "Показать SSH",
        "Все доступы",
        "Добавить доступ",
        "Доступ по SSH",
    ] {
        assert!(rect_for(&frame, label).is_none());
    }
    for label in ["Учётные данные SSH", "Установленные службы"] {
        assert!(rect_for(&frame, label).unwrap().bottom() < 520.);
    }
    desktop.profile_tab = ProfileTab::Routing;
    desktop.animate_connection = false;
    let frame = draw(&mut desktop, vec![]);
    let header = rect_for(&frame, "Управление сервером").unwrap();
    let tab = rect_for(&frame, "Маршрутизация").unwrap();
    assert!(rect_for(&frame, "Учётные данные SSH").is_some());
    assert!(!frame.shapes.iter().any(|s| matches!(&s.shape, egui::Shape::Rect(r)
        if r.rect.contains(tab.center()) && r.rect.contains(header.center()) && r.rect.left() > 200.)));
    assert_eq!(desktop.client.profiles.servers.len(), 1);
}

#[test]
fn search_matches_name_or_host_without_changing_selection() {
    let ctx = egui::Context::default();
    let mut d = layout_fixture(&ctx);
    for i in 1..7 {
        let mut p = d.client.draft.clone();
        p.name = format!("Москва {i}");
        p.connection.server = format!("node{i}.example.com");
        d.client.profiles.entries.push(p);
    }
    for (q, label) in [
        ("москВА 6", "Москва 6"),
        ("NODE4", "Москва 4"),
        ("missing", "Профили не найдены"),
    ] {
        d.profile_search = q.into();
        let out = ctx.run(Default::default(), |ctx| d.paint(ctx));
        assert!(out
            .shapes
            .iter()
            .any(|s| matches!(&s.shape,egui::Shape::Text(t) if t.galley.job.text==label)));
        assert_eq!(d.client.profiles.selected, Some(0));
    }
}

#[test]
fn copy_full_error_without_dismissing() {
    let ctx = egui::Context::default();
    let mut d = layout_fixture(&ctx);
    d.animate_connection = false;
    let message = "Test error ".repeat(60);
    d.client.notices.push((message.clone(), true));
    let mut draw = |events| {
        ctx.run(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(1000., 660.))),
                events,
                ..Default::default()
            },
            |ctx| d.paint(ctx),
        )
    };
    draw(vec![]);
    let out = draw(vec![]);
    let y = out
        .shapes
        .iter()
        .find_map(|s| match &s.shape {
            egui::Shape::Text(t) if t.galley.job.text.starts_with("Test error") => {
                Some(t.pos.y + t.galley.size().y * 0.5)
            }
            _ => None,
        })
        .unwrap();
    let pos = out
        .shapes
        .iter()
        .find_map(|s| match &s.shape {
            egui::Shape::Rect(r)
                if (r.rect.center().y - y).abs() < 1.
                    && r.rect.width() > 270.
                    && r.rect.height() < 55. =>
            {
                Some(r.rect.right_center() - vec2(45., 0.))
            }
            _ => None,
        })
        .expect("error notification");
    draw(vec![egui::Event::PointerMoved(pos)]);
    let button = |pressed| egui::Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: Default::default(),
    };
    draw(vec![button(true)]);
    let out = draw(vec![button(false)]);
    assert!(out
        .platform_output
        .commands
        .iter()
        .any(|c| matches!(c,egui::OutputCommand::CopyText(s) if *s==message)));
    assert_eq!(d.toasts.len(), 1);
}

#[test]
fn background_install_merges_latest_profiles_and_keeps_selection() {
    let ctx = egui::Context::default();
    let mut d = layout_fixture(&ctx);
    let temp = tempfile::tempdir().unwrap();
    d.client.directory = Ok(temp.path().to_owned());
    d.new_profile();
    let mut new = d.client.draft.clone();
    new.name = "Installed".into();
    new.connection.server = "other.test".into();
    let (tx, rx) = std::sync::mpsc::channel();
    d.profile_setup = Some(thread::spawn(move || rx.recv().unwrap()));
    d.setup_minimized = true;
    d.tools.page = 0;
    let frame = ctx.run(Default::default(), |ctx| d.paint(ctx));
    assert!(frame
        .shapes
        .iter()
        .any(|s| matches!(&s.shape,egui::Shape::Text(t) if t.galley.job.text.contains("1/5"))));
    d.client.profiles.entries[0].name = "Edited while waiting".into();
    tx.send(Ok(new)).unwrap();
    while !d.profile_setup.as_ref().unwrap().is_finished() {
        thread::yield_now();
    }
    let _ = ctx.run(Default::default(), |ctx| d.paint(ctx));
    assert_eq!(d.client.profiles.selected, Some(0));
    assert_eq!(d.client.profiles.entries[0].name, "Edited while waiting");
    assert_eq!(d.client.profiles.entries.len(), 2);
    assert!(!d.setup_minimized && d.new_profile_editor.is_none());
}

#[test]
fn body_slide_tracks_selection_in_both_directions() {
    for steps in 1..=3 {
        let ctx = egui::Context::default();
        let draw = |time, target, events| {
            let mut content = Rect::NOTHING;
            let mut end = 0.;
            let out = ctx.run(
                egui::RawInput {
                    time: Some(time),
                    events,
                    ..Default::default()
                },
                |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| {
                        let next = selection_group(
                            ui,
                            "server-technology",
                            target,
                            &[
                                (0, "SSH", 72.),
                                (1, "AWG", 76.),
                                (2, "VLESS", 88.),
                                (3, "OpenFlux", 110.),
                            ],
                        )
                        .unwrap_or(target);
                        screen_strip(ui, "technology", next, true, |ui, _| {
                            content = ui.allocate_exact_size(vec2(120., 40.), Sense::click()).0;
                        });
                        end = ui.cursor().top();
                    });
                },
            );
            let highlight = out
                .shapes
                .iter()
                .find_map(|s| match &s.shape {
                    egui::Shape::Rect(r) if r.fill == hover_color() && r.rect.height() == 36. => {
                        Some(r.rect)
                    }
                    _ => None,
                })
                .unwrap();
            (content, highlight, end)
        };
        let (rest, ssh, bottom) = draw(0., 0, vec![]);
        let (_, other, _) = draw(0.1, steps, vec![]);
        for (time, from, to, index) in [(2., other, ssh, 0), (4., ssh, other, steps)] {
            let pos = to.center();
            let click = |pressed| {
                vec![
                    egui::Event::PointerMoved(pos),
                    egui::Event::PointerButton {
                        pos,
                        button: egui::PointerButton::Primary,
                        pressed,
                        modifiers: Default::default(),
                    },
                ]
            };
            draw(time - 0.01, steps - index, click(true));
            let (start, _, _) = draw(time, steps - index, click(false));
            assert!((start.left() - rest.left()) * (to.left() - from.left()) > 0.);
            for t in [0.1, 0.5, 0.75, 1.] {
                let (body, marker, end) = draw(time + t * SELECTION_SECONDS, index, vec![]);
                let a = (body.left() - start.left()) / (rest.left() - start.left());
                let b = (marker.left() - from.left()) / (to.left() - from.left());
                assert!((a - b).abs() < 0.002, "{a} vs {b}");
                assert_eq!(end, bottom);
                if t == 1. {
                    assert_eq!(body, rest);
                }
            }
        }
        ctx.data_mut(|d| d.insert_temp(egui::Id::new("motion-enabled"), false));
        assert_eq!(draw(6., 0, vec![]).0, rest);
    }
}

#[test]
fn outgoing_screen_moves_without_live_controls_or_overlapping_content() {
    for region in [
        "technology",
        "profile-tab",
        "profile",
        "page",
        "connection-mode",
        "checker-mode",
        "cascade-view",
        "cascade-pages",
    ] {
        let ctx = egui::Context::default();
        let colors = [Color32::RED, Color32::GREEN, Color32::BLUE];
        let render = |time, target: usize| {
            let mut calls = 0;
            let out = ctx.run(
                egui::RawInput {
                    time: Some(time),
                    screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(700., 520.))),
                    ..Default::default()
                },
                |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| {
                        screen_body(ui, region, target, |ui| {
                            calls += 1;
                            let (rect, _) =
                                ui.allocate_exact_size(ui.available_size(), Sense::click());
                            ui.painter().rect_filled(rect, 0, colors[target]);
                        });
                    });
                },
            );
            assert_eq!(calls, 1);
            colors.map(|color| {
                out.shapes.iter().find_map(|s| match &s.shape {
                    egui::Shape::Rect(r)
                        if r.fill == color && r.rect.intersect(s.clip_rect).is_positive() =>
                    {
                        Some(r.rect.intersect(s.clip_rect))
                    }
                    _ => None,
                })
            })
        };
        let initial = render(0., 0);
        let full = initial[0].unwrap();
        assert_eq!(render(1., 1), initial);
        let mid = render(1.16, 1);
        let (old, new) = (mid[0].unwrap(), mid[1].unwrap());
        assert!(!old.intersects(new), "{region}");
        if region == "profile" {
            assert!(old.bottom() < new.top() && new.top() < full.bottom());
        } else {
            assert!(old.right() < new.left() && new.left() < full.right());
        }
        // Switching again continues from the composite rather than flashing the destination.
        assert_eq!(render(1.17, 2), mid);
        assert_eq!(render(1.8, 2), [None, None, Some(full)]);
        ctx.data_mut(|d| d.insert_temp(egui::Id::new("motion-enabled"), false));
        assert_eq!(render(1.9, 0), initial);
    }
}

#[test]
fn distant_methods_pass_through_each_slot_and_clip_inside_panel() {
    let ctx = egui::Context::default();
    let panel = Rect::from_min_size(pos2(40., 80.), vec2(620., 180.));
    let render = |time, target| {
        let mut visible = vec![];
        let frame = ctx.run(
            egui::RawInput {
                time: Some(time),
                screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(700., 520.))),
                ..Default::default()
            },
            |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    let mut area = ui.new_child(egui::UiBuilder::new().max_rect(panel));
                    screen_strip(&mut area, "technology", target, true, |ui, preview| {
                        if let Some(slot) = preview {
                            assert!(ui.clip_rect().intersect(panel) == ui.clip_rect());
                            visible.push(slot);
                        }
                        let (r, _) = ui.allocate_exact_size(panel.size(), Sense::hover());
                        // Even a custom painter extending outside the layout must be clipped.
                        ui.painter().with_clip_rect(ctx.screen_rect()).text(
                            r.min,
                            Align2::LEFT_TOP,
                            ["SSH", "AWG", "VLESS", "OpenFlux"][preview.unwrap_or(target)],
                            FontId::proportional(14.),
                            text_color(),
                        );
                    });
                });
            },
        );
        if !visible.is_empty() {
            for shape in frame
                .shapes
                .iter()
                .filter(|s| matches!(s.shape, egui::Shape::Text(_)))
            {
                assert!(
                    panel.contains_rect(shape.clip_rect),
                    "{:?}",
                    shape.clip_rect
                );
            }
        }
        visible
    };
    render(0., 0);
    for (time, target, expected) in [(1., 3, vec![1, 2]), (3., 0, vec![2, 1])] {
        let mut seen = vec![];
        for step in 0..=(SELECTION_SECONDS * 60.).ceil() as usize {
            for slot in render(time + step as f64 / 60., target) {
                if !seen.contains(&slot) {
                    seen.push(slot);
                }
            }
        }
        assert_eq!(seen, expected);
    }
}

#[test]
fn intermediate_slides_ignore_clicks_without_dimming() {
    let ctx = egui::Context::default();
    let pointer = pos2(230., 100.);
    let mut clicked = false;
    for (time, target, pressed) in [
        (0., 0, None),
        (1., 3, None),
        (1.095, 3, None),
        (1.096, 3, Some(true)),
        (1.097, 3, Some(false)),
    ] {
        let mut events = vec![egui::Event::PointerMoved(pointer)];
        if let Some(pressed) = pressed {
            events.push(egui::Event::PointerButton {
                pos: pointer,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: Default::default(),
            });
        }
        let mut visible = false;
        let _ = ctx.run(
            egui::RawInput {
                time: Some(time),
                events,
                screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(700., 520.))),
                ..Default::default()
            },
            |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    screen_strip(ui, "technology", target, true, |ui, preview| {
                        let (r, response) =
                            ui.allocate_exact_size(vec2(680., 240.), Sense::click());
                        if preview.is_some()
                            && ui.clip_rect().contains(pointer)
                            && r.contains(pointer)
                        {
                            visible = true;
                            clicked |= response.clicked();
                        }
                    });
                });
            },
        );
        if pressed.is_some() {
            assert!(visible);
        }
    }
    assert!(!clicked);
}

#[test]
fn manual_update_has_immediate_feedback_but_automatic_check_is_silent() {
    let ctx = egui::Context::default();
    let mut desktop = layout_fixture(&ctx);
    for automatic in [false, true] {
        desktop.update_feedback = None;
        desktop.update = Some(UpdateJob::Check {
            automatic,
            worker: thread::spawn(|| Ok(None)),
        });
        while desktop.update.is_some() {
            desktop.poll_update(&ctx);
            thread::yield_now();
        }
        assert_eq!(
            desktop.update_feedback.map(|v| v.1),
            (!automatic).then_some(true)
        );
    }
}

#[test]
fn new_error_preempts_success_and_keeps_other_messages_queued() {
    let ctx = egui::Context::default();
    let mut d = layout_fixture(&ctx);
    let show = |d: &mut Desktop| {
        let _ = ctx.run(Default::default(), |ctx| {
            d.show_toasts(ctx, ctx.screen_rect())
        });
    };
    d.client.notices.push(("Saved".into(), false));
    show(&mut d);
    d.client.notices.extend([
        ("Next".into(), false),
        ("Offline".into(), true),
        ("Offline".into(), true),
    ]);
    show(&mut d);
    assert_eq!(d.toasts.len(), 1);
    assert_eq!(d.toasts[0].message, "Offline");
    assert_eq!(d.client.notices, vec![("Next".into(), false)]);
}

#[test]
fn logo_returns_to_connection_without_connecting() {
    for (x, active) in [(40., true), (56., false)] {
        let ctx = egui::Context::default();
        let mut d = layout_fixture(&ctx);
        let dir = tempfile::tempdir().unwrap();
        d.client.directory = Ok(dir.path().into());
        let mut other = d.client.draft.clone();
        other.name = "Other".into();
        other.connection.server = "other.example.org".into();
        d.client.profiles.entries.push(other.clone());
        d.appearance.last_id = None;
        d.appearance.last = Some((other.name.clone(), other.connection.server.clone()));
        if active {
            d.client.active_profile =
                Some(crate::client::ActiveProfile::new(&d.client.draft, Some(0)));
        }
        d.profile_tab = ProfileTab::Routing;
        d.tools.page = 1;
        d.profile_search = "hidden".into();
        let pos = pos2(x, 31.);
        for events in [
            vec![],
            vec![egui::Event::PointerMoved(pos)],
            vec![true, false]
                .into_iter()
                .map(|pressed| egui::Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: Default::default(),
                })
                .collect(),
        ] {
            let _ = ctx.run(
                egui::RawInput {
                    events,
                    ..Default::default()
                },
                |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| {
                        d.appbar(ui);
                    });
                },
            );
        }
        assert_eq!(d.tools.page, 0);
        assert!(d.profile_search.is_empty());
        assert!(d.profile_tab == ProfileTab::Connection);
        assert_eq!(d.client.profiles.selected, Some(if active { 0 } else { 1 }));
        assert!(d.client.tunnel.is_none() && d.pending_switch.is_none());
    }
}

#[test]
fn connection_labels_clear_the_switch_in_both_languages() {
    let ctx = egui::Context::default();
    let _desktop = layout_fixture(&ctx);
    for english in [false, true] {
        ENGLISH.set(english);
        let mut previous_width = None;
        for (enabled, pending) in [(false, false), (true, true), (true, false)] {
            let output = ctx.run(Default::default(), |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    let width = tunnel_switch(ui, enabled, pending).rect.width();
                    assert_eq!(*previous_width.get_or_insert(width), width);
                });
            });
            let label = output
                .shapes
                .iter()
                .find_map(|s| match &s.shape {
                    egui::Shape::Text(t) => Some(t.pos.x + t.galley.size().x),
                    _ => None,
                })
                .unwrap();
            let track = output
                .shapes
                .iter()
                .find_map(|s| match &s.shape {
                    egui::Shape::Rect(r) if r.rect.size() == vec2(39., 22.) => Some(r.rect.left()),
                    _ => None,
                })
                .unwrap();
            assert!(track - label >= 11., "gap = {}", track - label);
        }
    }
    ENGLISH.set(false);
}

#[test]
fn switch_waits_for_ready_and_reverses_without_motion() {
    let ctx = egui::Context::default();
    ctx.data_mut(|d| d.insert_temp(egui::Id::new("motion-enabled"), false));
    let draw = |enabled, pending| {
        ctx.run(Default::default(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                tunnel_switch(ui, enabled, pending);
            });
        })
        .shapes
        .iter()
        .find_map(|s| match &s.shape {
            egui::Shape::Circle(c) if c.radius == 8. => Some(c.center.x),
            _ => None,
        })
        .unwrap()
    };
    let off = draw(false, false);
    let middle = draw(true, true);
    let on = draw(true, false);
    assert!(off < middle && middle < on);
    assert_eq!(off, draw(false, false));
}

#[test]
fn scrolling_does_not_stretch_profile_cards() {
    for tab in [ProfileTab::Users, ProfileTab::Routing] {
        let ctx = egui::Context::default();
        let mut d = layout_fixture(&ctx);
        d.profile_tab = tab;
        let mut measure = |scroll: f32| {
            let mut height = 0.;
            let _ = ctx.run(egui::RawInput::default(), |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    let bounds = Rect::from_min_size(pos2(0., -scroll), vec2(768., 2000.));
                    let mut body = ui.new_child(egui::UiBuilder::new().max_rect(bounds));
                    d.dashboard(&mut body);
                    height = body.min_rect().height();
                });
            });
            height
        };
        measure(0.);
        let top = measure(0.);
        let scrolled = measure(450.);
        assert!(
            top > 100. && (top - scrolled).abs() < 1.,
            "{top} vs {scrolled}"
        );
    }
}

#[test]
fn shared_controls_pointer_states_and_dropdown_at_700() {
    for light in [false, true] {
        let ctx = egui::Context::default();
        Desktop::apply_appearance(
            &ctx,
            &Appearance {
                light,
                ..Default::default()
            },
        );
        let mut selected = 99;
        let options: Vec<_> = (0..35).map(|i| format!("Server {i}")).collect();
        let mut center = egui::Pos2::ZERO;
        let mut toggle_value = false;
        for step in 0..10 {
            let mut events = vec![];
            if step > 0 {
                events.push(egui::Event::PointerMoved(center));
                if step == 2 || step == 3 {
                    events.push(egui::Event::PointerButton {
                        pos: center,
                        button: egui::PointerButton::Primary,
                        pressed: step == 2,
                        modifiers: Default::default(),
                    });
                }
            }
            let frame = ctx.run(
                egui::RawInput {
                    events,
                    screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(700., 520.))),
                    ..Default::default()
                },
                |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| {
                        ui.set_width(320.);
                        ui.horizontal(|ui| {
                            let b = badge(ui, "Мой профиль", true);
                            assert!(!b.sense.senses_click());
                            assert!(b.rect.height() >= 26.);
                            ui.add_enabled_ui(false, |ui| {
                                assert!(!compact_pill(ui, "Сохранить", 130., true).enabled());
                                assert!(!setting_switch(ui, "VPN", &mut toggle_value));
                            });
                        });
                        center = ui.next_widget_position() + vec2(55., 20.);
                        dropdown::list_picker(ui, "audit", &options, &mut selected);
                        assert_eq!(selected, 34);
                    });
                },
            );
            if step == 9 {
                assert!(frame.shapes.iter().any(
                    |s| matches!(&s.shape,egui::Shape::Text(t) if t.galley.job.text=="Server 33")
                ));
            }
        }
    }
}
