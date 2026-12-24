use super::*;
#[test]
fn onboarding_actions_are_separate_from_the_decorative_plus() {
    for (x, page) in [
        (270., editor::Welcome::Import),
        (460., editor::Welcome::Server),
    ] {
        let ctx = egui::Context::default();
        let mut d = super::super::tests::layout_fixture(&ctx);
        d.client.profiles = Default::default();
        d.client.load_selection();
        d.client.editing = false;
        d.start_home();
        click(&ctx, &mut d, pos2(350., 212.));
        assert!(d.new_profile_editor.is_none());
        click(&ctx, &mut d, pos2(x, 404.));
        assert!(d.welcome == Some(page));
        assert!(d.new_profile_editor.is_some());
        if page == editor::Welcome::Server {
            assert_eq!(
                d.new_profile_editor.as_ref().unwrap().draft.connection.user,
                "root"
            );
            let frame = idle_frame(&ctx, &mut d, 1.0, vec![]);
            let has = |s: &str| {
                frame.shapes.iter().any(
                    |shape| matches!(&shape.shape, egui::Shape::Text(t) if t.galley.job.text == s),
                )
            };
            assert!(has("Адрес SSH") && has("Добавить сервер"));
            assert!(!has("Протокол") && !has("AWG") && !has("VLESS"));
        }
        click(&ctx, &mut d, pos2(12., 12.));
    }
}
fn click(ctx: &egui::Context, d: &mut Desktop, pos: egui::Pos2) {
    for pressed in [None, Some(true), Some(false)] {
        let mut input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(700., 520.))),
            ..Default::default()
        };
        input.events.push(egui::Event::PointerMoved(pos));
        if let Some(pressed) = pressed {
            input.events.push(egui::Event::PointerButton {
                pos,
                pressed,
                button: egui::PointerButton::Primary,
                modifiers: Default::default(),
            });
        }
        let _ = ctx.run(input, |ctx| d.paint(ctx));
    }
}

#[test]
fn subscription_menu_and_scoped_ping_at_minimum_width() {
    assert_eq!(location_flag("⚡ 🇦🇹 ♾ Австрия"), Some("🇦🇹"));
    assert_eq!(location_flag("⚡ Автовыбор"), None);
    for light in [false, true] {
        let ctx = egui::Context::default();
        let mut d = super::super::tests::layout_fixture(&ctx);
        let dir = tempfile::tempdir().unwrap();
        d.client.directory = Ok(dir.path().into());
        d.animate_connection = false;
        Desktop::apply_appearance(
            &ctx,
            &Appearance {
                light,
                ..Default::default()
            },
        );
        let mut p = d.client.draft.clone();
        p.mode = Mode::Vless;
        p.name = "Wizard".into();
        p.subscription = Some(crate::vless::Subscription {
            announcement: Some(
                crate::credentials::encrypt("Account 123\nUnlimited\n30 GB\nHelp").unwrap(),
            ),
            source: vec![],
            selected: 0,
            nodes: (0..32)
                .map(|i| crate::vless::Node {
                    name: format!("Server {i}"),
                    endpoint: format!("node-{i}.example.org:443"),
                })
                .collect(),
        });
        d.client.profiles.entries[0] = p.clone();
        p.name = "Other".into();
        p.subscription.as_mut().unwrap().nodes.truncate(3);
        d.client.profiles.entries.push(p);
        d.client.load_selection();
        d.start_home();
        d.home.demo = Some(Demo::Online);
        for height in [520., 660., 900.] {
            let frame = ctx.run(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(700., height))),
                    ..Default::default()
                },
                |ctx| d.paint(ctx),
            );
            let mut rates = 0;
            for shape in frame.shapes {
                if let egui::Shape::Text(t) = shape.shape {
                    let text = &t.galley.job.text;
                    if text.starts_with("12,5 ")
                        || text.starts_with("12.5 ")
                        || text.starts_with("320 ")
                    {
                        assert!(
                            (t.pos.y + t.galley.size().y / 2.
                                - (height * 0.5 - (height * 0.13).clamp(73., 88.) - 76.))
                                .abs()
                                < 2.
                        );
                        rates += 1;
                    }
                }
            }
            assert_eq!(rates, 2);
        }
        d.home.demo = None;
        let draw = |d: &mut Desktop| {
            ctx.run(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(700., 520.))),
                    ..Default::default()
                },
                |ctx| d.paint(ctx),
            )
        };
        draw(&mut d);
        let frame = draw(&mut d);
        assert!(!frame
            .shapes
            .iter()
            .any(|s| matches!(&s.shape,egui::Shape::Text(t)
            if matches!(t.galley.job.text.as_str(), "Узел подписки" | "Все узлы" | "Пинг всех" | "Поиск по узлам"))));
        click(&ctx, &mut d, pos2(658., 32.));
        assert!(!d.home.visible);
        draw(&mut d);
        let find = |d: &mut Desktop, label: &str| {
            draw(d)
                .shapes
                .iter()
                .find_map(|s| match &s.shape {
                    egui::Shape::Text(t) if t.galley.job.text == label => {
                        let center = t.pos + t.galley.size() * 0.5;
                        s.clip_rect.contains(center).then_some(center)
                    }
                    _ => None,
                })
                .unwrap_or_else(|| panic!("missing visible label {label}"))
        };
        let open = find(&mut d, "Все узлы");
        click(&ctx, &mut d, open);
        assert_eq!(d.home.expanded_nodes, Some(0));
        draw(&mut d);
        find(&mut d, "node-9.example.org:443");
        click(&ctx, &mut d, pos2(90., 94.));
        let type_query = |d: &mut Desktop, value: &str| {
            let _ = ctx.run(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(700., 520.))),
                    events: vec![egui::Event::Text(value.into())],
                    ..Default::default()
                },
                |ctx| d.paint(ctx),
            );
        };
        type_query(&mut d, "NODE-27.");
        assert_eq!(d.home.node_query, "NODE-27.");
        let chosen = find(&mut d, "node-27.example.org:443");
        click(&ctx, &mut d, chosen);
        assert_eq!(d.client.draft.subscription.as_ref().unwrap().selected, 27);
        assert!(d.client.tunnel.is_none());
        assert_eq!(d.client.draft.connection.server, "node-27.example.org:443");
        assert_eq!(
            crate::Profiles::load(dir.path()).unwrap().entries[0]
                .subscription
                .as_ref()
                .unwrap()
                .selected,
            27
        );
        d.home.node_query = "unknown".into();
        find(&mut d, "Узлы не найдены");
        click(&ctx, &mut d, pos2(310., 94.));
        assert!(d.home.node_query.is_empty());
        let id = crate::vless::probe_id(&d.client.draft);
        for (n, https_ms) in [(7, 290), (22, 75)] {
            d.latency
                .values
                .insert((id, n), Some(crate::vless::Measurement { https_ms }));
        }
        click(&ctx, &mut d, pos2(620., 133.));
        assert_eq!(d.home.ping_sort, 1);
        assert!(
            find(&mut d, "node-22.example.org:443").y < find(&mut d, "node-7.example.org:443").y
        );
        let back = find(&mut d, "Назад");
        click(&ctx, &mut d, back);
        assert_eq!(d.home.expanded_nodes, None);
        draw(&mut d);
        let ping = find(&mut d, "Пинг всех");
        click(&ctx, &mut d, ping);
        assert_eq!(d.latency.total, 32);
    }
}

#[test]
fn protocol_menu_applies_ssh_mode_without_connecting() {
    let ctx = egui::Context::default();
    let mut d = super::super::tests::layout_fixture(&ctx);
    let dir = tempfile::tempdir().unwrap();
    d.client.directory = Ok(dir.path().into());
    d.animate_connection = false;
    d.start_home();
    assert_eq!(d.available_methods(0).len(), 2);
    assert!(d.apply_home_method(0, Method::Profile(Mode::Awg)).is_err());
    click(&ctx, &mut d, pos2(458., 392.));
    let draw = |d: &mut Desktop| {
        ctx.run(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(700., 520.))),
                ..Default::default()
            },
            |ctx| d.paint(ctx),
        )
    };
    draw(&mut d);
    let frame = draw(&mut d);
    let socks = frame
        .shapes
        .iter()
        .find_map(|s| match &s.shape {
            egui::Shape::Text(t) if t.galley.job.text == "SSH · SOCKS5" => {
                Some(t.pos + t.galley.size() * 0.5)
            }
            _ => None,
        })
        .expect("SOCKS5 option");
    click(&ctx, &mut d, socks);
    assert!(d.client.draft.mode == Mode::Socks5);
    assert!(d.client.tunnel.is_none() && d.pending_switch.is_none());
    assert!(!ctx.memory(|m| m.any_popup_open()));
}

#[test]
fn home_methods_keep_one_profile_and_owner() {
    let ctx = egui::Context::default();
    let mut d = super::super::tests::layout_fixture(&ctx);
    let dir = tempfile::tempdir().unwrap();
    d.client.directory = Ok(dir.path().into());
    let mut owner = d.client.draft.clone();
    owner.connection.user = "root".into();
    owner.authentication = Authentication::Key;
    owner.openflux_host = Some(owner.connection.server.clone());
    owner.openflux_secret = Some(vec![0]);
    for mode in [Mode::Awg, Mode::Vless] {
        let mut item = d.client.draft.clone();
        item.mode = mode;
        item.managed_host = Some(owner.connection.server.clone());
        owner.methods.push(item);
    }
    d.client.profiles.entries[0] = owner;
    d.client.load_selection();
    d.start_home();
    for mode in [Mode::Awg, Mode::Vless, Mode::Socks5, Mode::SystemVpn] {
        d.apply_home_method(0, Method::Profile(mode)).unwrap();
        assert!(d.client.draft.mode == mode);
        assert_eq!(d.client.profiles.entries.len(), 1);
        assert!(d.client.tunnel.is_none());
        #[cfg(windows)]
        {
            d.apply_home_method(0, Method::Flux(true)).unwrap();
            assert!(matches!(d.home_route(), Route::Flux(_, true)));
        }
    }
}

#[cfg(windows)]
#[test]
fn protocol_choice_survives_reload_per_server() {
    let ctx = egui::Context::default();
    let dir = tempfile::tempdir().unwrap();
    let mut d = super::super::tests::layout_fixture(&ctx);
    d.client.directory = Ok(dir.path().into());
    let mut owner = d.client.draft.clone();
    owner.connection.user = "root".into();
    owner.authentication = Authentication::Key;
    owner.openflux_host = Some(owner.connection.server.clone());
    owner.openflux_secret = Some(vec![0]);
    let mut awg = d.client.draft.clone();
    awg.mode = Mode::Awg;
    awg.managed_host = Some(owner.connection.server.clone());
    owner.methods.push(awg);
    let mut other = d.client.draft.clone();
    other.connection.server = "second.example.org".into();
    d.client.profiles.entries = vec![owner, other];
    d.client.load_selection();
    d.apply_home_method(0, Method::Profile(Mode::Awg)).unwrap();
    d.apply_home_method(0, Method::Flux(true)).unwrap();
    d.apply_home_method(1, Method::Profile(Mode::Socks5))
        .unwrap();
    let mut reopened = super::super::tests::layout_fixture(&ctx);
    reopened.client.directory = Ok(dir.path().into());
    reopened.client.profiles = crate::Profiles::load(dir.path()).unwrap();
    reopened.client.load_selection();
    reopened.appearance.last_openflux = Some((
        d.client.profiles.entries[0].managed_host.clone().unwrap(),
        false,
    ));
    reopened.start_home();
    assert!(matches!(reopened.home_route(), Route::Native(1)));
    assert!(reopened.client.draft.mode == Mode::Socks5);
    reopened.client.select(Some(0)).unwrap();
    reopened.restore_method(0);
    assert!(matches!(reopened.home_route(), Route::Flux(_, true)));
    reopened.start_home();
    assert!(matches!(reopened.home_route(), Route::Flux(_, true)));
    reopened
        .apply_home_method(0, Method::Profile(Mode::Awg))
        .unwrap();
    reopened.client.profiles = crate::Profiles::load(dir.path()).unwrap();
    reopened.start_home();
    assert!(matches!(reopened.home_route(), Route::Native(0)));
    assert!(reopened.client.tunnel.is_none());
}

#[test]
fn quick_choice_selects_without_connecting() {
    let ctx = egui::Context::default();
    let mut d = super::super::tests::layout_fixture(&ctx);
    let dir = tempfile::tempdir().unwrap();
    d.client.directory = Ok(dir.path().into());
    d.animate_connection = false;
    let mut other = d.client.draft.clone();
    other.name = "Other".into();
    other.connection.server = "other.example.org".into();
    d.client.profiles.entries.push(other);
    for i in 0..6 {
        let mut item = d.client.draft.clone();
        item.name = format!("Profile {i}");
        d.client.profiles.entries.push(item);
    }
    d.start_home();
    let draw = |d: &mut Desktop| {
        ctx.run(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(700., 520.))),
                ..Default::default()
            },
            |ctx| d.paint(ctx),
        )
    };
    let picker = pos2(350., 392.);
    click(&ctx, &mut d, picker);
    draw(&mut d);
    let search_pos = |frame: &egui::FullOutput| {
        frame
            .shapes
            .iter()
            .find_map(|s| match &s.shape {
                egui::Shape::Text(t) if t.galley.job.text == "Поиск профилей" => {
                    Some(t.pos.y)
                }
                _ => None,
            })
            .expect("search visible")
    };
    let before = search_pos(&draw(&mut d));
    d.home.search = "OTHER.example".into();
    draw(&mut d);
    let frame = draw(&mut d);
    let other = frame
        .shapes
        .iter()
        .find_map(|s| match &s.shape {
            egui::Shape::Text(t) if t.galley.job.text == "Other" => {
                Some(t.pos + t.galley.size() * 0.5)
            }
            _ => None,
        })
        .expect("second profile");
    d.home.search.clear();
    draw(&mut d);
    assert_eq!(before, search_pos(&draw(&mut d)));
    d.home.search = "OTHER.example".into();
    draw(&mut d);
    click(&ctx, &mut d, other);
    assert_eq!(d.client.profiles.selected, Some(1));
    assert!(matches!(d.home_route(), Route::Native(1)));
    assert!(d.client.tunnel.is_none() && d.client.notices.is_empty() && d.toasts.is_empty());
    click(&ctx, &mut d, picker);
    draw(&mut d);
    click(&ctx, &mut d, pos2(80., 160.));
    assert!(!ctx.memory(|m| m.any_popup_open()));
    assert_eq!(d.client.profiles.selected, Some(1));
}

#[test]
fn switch_dialog_requires_explicit_confirmation() {
    for (x, expected) in [(350., false), (480., true), (50., false)] {
        let ctx = egui::Context::default();
        let pos = pos2(x, 339.);
        let mut result = None;
        for (step, pressed) in [None, None, None, Some(true), Some(false)]
            .into_iter()
            .enumerate()
        {
            let mut input = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(700., 520.))),
                time: Some(step as f64 * 0.4),
                ..Default::default()
            };
            input.events.push(egui::Event::PointerMoved(pos));
            if let Some(pressed) = pressed {
                input.events.push(egui::Event::PointerButton {
                    pos,
                    pressed,
                    button: egui::PointerButton::Primary,
                    modifiers: Default::default(),
                });
            }
            let _ = ctx.run(input, |ctx| {
                result = switch_dialog(ctx, "Сменить протокол?", "AmneziaWG", "SSH · SOCKS5");
            });
            if step < 4 {
                assert_eq!(result, None);
            }
        }
        assert_eq!(result, Some(expected), "click at {x}");
    }
}

#[test]
fn demo_never_runs_profile_actions() {
    let ctx = egui::Context::default();
    let mut d = super::super::tests::layout_fixture(&ctx);
    d.start_home();
    let demo = pos2(350., 484.);
    let power = pos2(350., 260.);
    click(&ctx, &mut d, demo);
    assert!(matches!(d.home.demo, Some(Demo::Connecting(_))));
    d.home.demo = Some(Demo::Connecting(-5.));
    click(&ctx, &mut d, power);
    assert!(matches!(d.home.demo, Some(Demo::Disconnecting(_))));
    d.home.demo = Some(Demo::Disconnecting(-5.));
    click(&ctx, &mut d, power);
    assert!(matches!(d.home.demo, Some(Demo::Connecting(_))));
    click(&ctx, &mut d, demo);
    assert!(d.home.demo.is_none());
    assert!(d.client.tunnel.is_none() && d.client.notices.is_empty() && d.toasts.is_empty());
}

#[test]
fn home_first_run_opens_profile_creator() {
    let ctx = egui::Context::default();
    let mut d = super::super::tests::layout_fixture(&ctx);
    d.client.profiles = Default::default();
    d.client.load_selection();
    d.client.editing = false;
    d.start_home();
    click(&ctx, &mut d, pos2(270., 404.));
    assert!(d.new_profile_editor.is_some());
    assert!(d.welcome == Some(editor::Welcome::Import));
    assert!(d.client.tunnel.is_none());
}

#[test]
fn home_uses_last_then_explicit_selection_without_autoconnect() {
    let ctx = egui::Context::default();
    let mut d = super::super::tests::layout_fixture(&ctx);
    d.animate_connection = false;
    let mut other = d.client.draft.clone();
    other.name = "Other".into();
    d.appearance = Default::default();
    d.appearance.last = Some((other.name.clone(), other.connection.server.clone()));
    d.client.profiles.entries.push(other);
    d.start_home();
    assert!(matches!(d.home_route(), Route::Native(1)));
    click(&ctx, &mut d, pos2(658., 32.));
    assert!(!d.home.visible);
    click(&ctx, &mut d, pos2(42., 31.));
    assert!(d.home.visible);
    assert!(matches!(d.home_route(), Route::Native(0)));
    click(&ctx, &mut d, pos2(100., 31.));
    assert!(d.home.visible);
    let dir = tempfile::tempdir().unwrap();
    d.client.directory = Ok(dir.path().into());
    click(&ctx, &mut d, pos2(42., 31.));
    assert!(!d.home.visible);
    assert_eq!(d.client.profiles.selected, Some(1));
    assert!(d.client.tunnel.is_none());
}

fn idle_frame(
    ctx: &egui::Context,
    d: &mut Desktop,
    time: f64,
    events: Vec<egui::Event>,
) -> egui::FullOutput {
    ctx.run(
        egui::RawInput {
            time: Some(time),
            events,
            screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(700., 520.))),
            ..Default::default()
        },
        |ctx| d.paint(ctx),
    )
}

#[test]
fn idle_return_uses_root_slide_and_resets_on_input() {
    let ctx = egui::Context::default();
    let mut d = super::super::tests::layout_fixture(&ctx);
    d.start_home();
    d.home.visible = false;
    d.animate_connection = true;
    let selected = d.client.profiles.selected;
    idle_frame(&ctx, &mut d, 0., vec![]);
    idle_frame(
        &ctx,
        &mut d,
        299.,
        vec![egui::Event::PointerMoved(pos2(1., 1.))],
    );
    idle_frame(&ctx, &mut d, 301., vec![]);
    assert!(!d.home.visible);
    idle_frame(&ctx, &mut d, 598., vec![egui::Event::Text("x".into())]);
    idle_frame(&ctx, &mut d, 897.99, vec![]);
    assert!(!d.home.visible);
    let frame = idle_frame(&ctx, &mut d, 898., vec![]);
    assert!(d.home.visible);
    assert_eq!(selected, d.client.profiles.selected);
    let has_sidebar = |f: &egui::FullOutput| {
        f.shapes
            .iter()
            .any(|s| matches!(&s.shape,egui::Shape::Text(t) if t.galley.job.text=="Профили"))
    };
    assert!(has_sidebar(&frame));
    assert!(!has_sidebar(&idle_frame(&ctx, &mut d, 899., vec![])));
}

#[test]
fn idle_return_waits_for_edits_and_restarts_after_closing() {
    let ctx = egui::Context::default();
    let mut d = super::super::tests::layout_fixture(&ctx);
    d.start_home();
    d.home.visible = false;
    idle_frame(&ctx, &mut d, 0., vec![]);
    d.new_profile();
    idle_frame(&ctx, &mut d, 301., vec![]);
    assert!(!d.home.visible);
    d.new_profile_editor = None;
    // Allow egui to retire the previous modal layer before editing routes.
    idle_frame(&ctx, &mut d, 301.1, vec![]);
    idle_frame(&ctx, &mut d, 301.2, vec![]);
    d.profile_tab = ProfileTab::Routing;
    let mut routes = d.client.draft.ipv4_routing.clone();
    routes.split = !routes.split;
    d.routing = Some(routes.clone());
    idle_frame(&ctx, &mut d, 602., vec![]);
    assert!(!d.home.visible);
    assert!(d.routing.as_ref() == Some(&routes));
    d.discard_routing();
    idle_frame(&ctx, &mut d, 603., vec![]);
    idle_frame(&ctx, &mut d, 902., vec![]);
    assert!(!d.home.visible);
    idle_frame(&ctx, &mut d, 903., vec![]);
    assert!(d.home.visible);
}

#[test]
fn idle_return_can_be_disabled_and_reenabled_with_a_custom_interval() {
    let ctx = egui::Context::default();
    let mut d = super::super::tests::layout_fixture(&ctx);
    d.start_home();
    d.home.visible = false;
    idle_frame(&ctx, &mut d, 0., vec![]);
    d.appearance.idle_return.enabled = false;
    idle_frame(&ctx, &mut d, 3600., vec![]);
    assert!(!d.home.visible);
    d.appearance.idle_return.enabled = true;
    d.appearance.idle_return.minutes = 1;
    idle_frame(&ctx, &mut d, 3601., vec![]);
    idle_frame(&ctx, &mut d, 3660.9, vec![]);
    assert!(!d.home.visible);
    idle_frame(&ctx, &mut d, 3661., vec![]);
    assert!(d.home.visible);
}
