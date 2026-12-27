use super::*;

#[derive(Default)]
pub(super) struct Editor {
    pub(super) connected: bool,
    search: String,
    exit_search: String,
    selected: String,
    name: String,
    allowed: Vec<String>,
    share: Option<awg_server::Share>,
    pub(super) message: Option<Result<&'static str, String>>,
    guest_id: Option<Vec<u8>>,
}

pub(super) fn issue(owner: &SavedProfile, mut req: Value) -> Result<Value, String> {
    // Save new or edited grants before provisioning, retaining a retryable draft.
    let mut draft = req.clone();
    draft["op"] = json!("pool");
    let saved = request(owner, &draft)?;
    let id = saved["selected_pool"].as_str().ok_or("stale")?;
    let record = rows(&saved["pools"])
        .iter()
        .find(|p| p["id"] == id && p["device"].is_null())
        .ok_or("stale")?;
    req["id"] = json!(id);
    req["version"] = record["version"].clone();
    req["revision"] = saved["revision"].clone();
    let dir = tempfile::tempdir().map_err(|e| e.to_string())?;
    let file = dir.path().join("pool");
    let public = crate::invites::generate(&file)?;
    let private = std::fs::read_to_string(file).map_err(|e| e.to_string())?;
    let container = s(&req["container"]).to_owned();
    let name = s(&req["name"]).to_owned();
    let mut read = req.clone();
    read["op"] = json!("read");
    let before = request(owner, &read)?;
    if before["revision"] != req["revision"]
        || !rows(&before["pools"]).iter().any(|p| {
            p["id"] == req["id"] && p["version"] == req["version"] && p["device"].is_null()
        })
    {
        return Err("stale".into());
    }
    let (key, config) = awg_server::pool_peer(owner, &container, name)?;
    req["op"] = json!("pool");
    req["awg_key"] = json!(key);
    req["pub"] = json!(public);
    req["source"] = json!(SCRIPT);
    let bind = || {
        for _ in 0..15 {
            match request(owner, &req) {
                Err(e) if e == "sync" => thread::sleep(Duration::from_secs(2)),
                result => return result,
            }
        }
        Err("sync".to_string())
    };
    let mut result = bind().map_err(|error| {
        if awg_server::undo_pool_peer(owner, &container, &key).is_err() {
            return format!(
                "{} · {}",
                super::error(&error),
                l(
                    "Проверьте устройство в списке пользователей AWG.",
                    "Check the AWG user list."
                )
            );
        }
        error
    })?;
    result["issued_key"] = json!(key);
    let ticket = json!({"host":owner.connection.server,"pin":result["host_key"],"key":private});
    result["export"] = json!(format!(
        "{}\n# 22-pool={}\n",
        config.trim_end(),
        STANDARD.encode(ticket.to_string())
    ));
    Ok(result)
}

fn single_server_to_select(state: &Value) -> Option<&str> {
    let [server] = rows(&state["exits"]) else {
        return None;
    };
    server["id"]
        .as_str()
        .filter(|id| !id.is_empty() && state["current"] != *id)
}

#[test]
fn cascade_auto_selects_only_a_missing_single_server() {
    let mut state = json!({"exits":[{"id":"a"}]});
    assert_eq!(single_server_to_select(&state), Some("a"));
    state["current"] = json!("a");
    assert_eq!(single_server_to_select(&state), None);
    state["current"] = Value::Null;
    state["exits"] = json!([{"id":"a"},{"id":"b"}]);
    assert_eq!(single_server_to_select(&state), None);
    state["exits"] = json!([]);
    assert_eq!(single_server_to_select(&state), None);
}

fn guest(profile: SavedProfile, payload: Value) -> Result<Value, String> {
    let config = Client::connection_secret(&profile)?;
    let token = config
        .lines()
        .find_map(|x| x.strip_prefix("# 22-pool="))
        .ok_or("target")?;
    let ticket: Value = serde_json::from_slice(&STANDARD.decode(token).map_err(|_| "target")?)
        .map_err(|_| "target")?;
    let host = s(&ticket["host"]);
    let key = s(&ticket["key"]);
    if !key.starts_with("-----BEGIN OPENSSH PRIVATE KEY-----")
        || !crate::invites::valid_public_key(s(&ticket["pin"]))
        || !profile
            .connection
            .server
            .rsplit_once(':')
            .is_some_and(|(h, _)| h.trim_matches(['[', ']']).eq_ignore_ascii_case(host))
    {
        return Err("target".into());
    }
    let dir = tempfile::tempdir().map_err(|e| e.to_string())?;
    let file = dir.path().join("pool");
    crate::invites::write_bootstrap_key(&file, key.as_bytes()).map_err(|e| e.to_string())?;
    let ssh = crate::tunnel::Profile {
        server: host.into(),
        user: "stpool".into(),
        key: file.to_string_lossy().into_owned(),
        host_key: Some(s(&ticket["pin"]).into()),
        ..Default::default()
    };
    let result: Value = crate::invites::exchange(
        &ssh,
        false,
        String::new(),
        "route",
        &format!("{}\n", payload),
        60,
        true,
    )?;
    if result["guest"] != true {
        return Err(result["error"]
            .as_str()
            .unwrap_or("pool_unavailable")
            .into());
    }
    if payload["op"].is_null() && payload["path"].is_null() {
        if let Some(id) = single_server_to_select(&result) {
            return guest(profile, json!({"path":id}));
        }
    }
    Ok(result)
}

impl Editor {
    fn changed(&self, p: &Value) -> bool {
        let old = rows(&p["allowed"]);
        old.len() != self.allowed.len() || !old.iter().all(|k| self.allowed.iter().any(|v| k == v))
    }
    pub(super) fn select(&mut self, p: &Value, exits: &[Value]) {
        self.exit_search.clear();
        self.selected = p["id"].as_str().unwrap_or_default().into();
        self.name = p["name"].as_str().unwrap_or_default().into();
        self.allowed = rows(&p["allowed"])
            .iter()
            .filter(|k| exits.iter().any(|e| e["id"] == **k))
            .map(|k| s(k).to_owned())
            .collect();
    }
    pub(super) fn sync(
        &mut self,
        state: &mut Value,
        client: &mut Client,
        host: &str,
        container: &str,
    ) {
        if state["selected_pool"].is_string() {
            self.search.clear();
        }
        let people = rows(&state["pools"]);
        let id = state["selected_pool"].as_str().unwrap_or(&self.selected);
        if let Some(p) = people
            .iter()
            .find(|p| p["id"] == id)
            .or_else(|| people.iter().find(|p| p["current"] == true))
            .or_else(|| people.first())
        {
            self.select(p, rows(&state["exits"]));
        } else {
            self.select(&Value::Null, &[]);
        }
        if let Value::String(config) = state["export"].take() {
            let saved = (|| -> Result<(), String> {
                let mut updated = client.profiles.clone();
                let server = config
                    .lines()
                    .find_map(|line| {
                        line.split_once('=')
                            .filter(|(k, _)| k.trim() == "Endpoint")
                            .map(|(_, v)| v.trim().to_owned())
                    })
                    .ok_or("AWG: Endpoint")?;
                updated.issued_awg.push(SavedProfile {
                    name: self.name.clone(),
                    mode: Mode::Awg,
                    awg_peer: Some(crate::profiles::AwgPeer {
                        host: host.into(),
                        container: container.into(),
                        public_key: s(&state["issued_key"]).into(),
                    }),
                    encrypted_secret: Some(
                        crate::credentials::encrypt(&config).map_err(|e| e.to_string())?,
                    ),
                    connection: crate::tunnel::Profile {
                        server,
                        user: "AWG".into(),
                        ..Default::default()
                    },
                    ..Default::default()
                });
                client.store(updated)
            })();
            if saved.is_err() {
                self.message = Some(Err(l(
                    "Сохраните файл сейчас. Локальная копия недоступна.",
                    "Save the file now. Local copy unavailable.",
                )
                .into()));
            }
            self.share = Some(awg_server::Share::new(&self.name, config));
        }
    }
    pub(super) fn owner(&mut self, ui: &mut Ui, state: &Value) -> Option<Value> {
        if self
            .share
            .as_mut()
            .is_some_and(|share| share.show(ui.ctx(), &mut self.message))
        {
            self.share = None;
        }
        let people = rows(&state["pools"]);
        let exits = rows(&state["exits"]);
        ui.add_space(6.);
        ui.spacing_mut().item_spacing = vec2(12., 9.);
        if people.is_empty() {
            return self.form(ui, people, exits);
        }
        if ui.available_width() >= 490. {
            let width = ui.available_width();
            return ui
                .horizontal_top(|ui| {
                    surface(rail(), 15, 12).show(ui, |ui| {
                        ui.vertical(|ui| {
                            ui.set_width((width * 0.32 - 24.).clamp(148., 226.));
                            self.recipients(ui, people, exits);
                        });
                    });
                    let available = ui.available_width();
                    surface(card(), 15, 14)
                        .show(ui, |ui| {
                            ui.vertical(|ui| {
                                ui.set_width(available - 31.);
                                self.form(ui, people, exits)
                            })
                            .inner
                        })
                        .inner
                })
                .inner;
        }
        self.recipients(ui, people, exits);
        divider(ui);
        self.form(ui, people, exits)
    }

    fn my_label(&self) -> &'static str {
        if self.connected {
            l("Мой · в сети", "Mine · online")
        } else {
            l("Мой профиль", "My profile")
        }
    }
    fn recipients(&mut self, ui: &mut Ui, people: &[Value], exits: &[Value]) {
        count_heading(ui, l("Получатели", "Recipients"), people.len());
        ui.add_space(3.);
        if compact_pill(
            ui,
            l("+ Добавить", "+ Add"),
            ui.available_width().min(210.),
            false,
        )
        .clicked()
        {
            self.search.clear();
            self.select(&Value::Null, exits);
        }
        ui.add_space(5.);
        if people.is_empty() {
            field_label(
                ui,
                l(
                    "На сервере пока нет устройств.",
                    "No devices registered yet.",
                ),
            );
            return;
        }
        if people.len() > 5 {
            text_input(
                ui,
                egui::TextEdit::singleline(&mut self.search)
                    .hint_text(l("Имя или IP", "Name or IP")),
            );
        } else {
            self.search.clear();
        }
        let query = self.search.trim().to_lowercase();
        let limit = if ui.available_width() > 290. {
            3. * TILE_HEIGHT + 2. * ui.spacing().item_spacing.y
        } else {
            5. * TILE_HEIGHT + 4. * ui.spacing().item_spacing.y
        };
        reserve_scroll(ui);
        egui::ScrollArea::vertical()
            .id_salt(("recipient-devices", &query))
            .max_height(limit)
            .auto_shrink([false, true])
            .show(ui, |ui| {
                let mut shown = 0;
                for draft in [false, true] {
                    let mut header = false;
                    for p in people.iter().filter(|p| p["device"].is_string() != draft) {
                        let ip = p["ip"].as_str().unwrap_or("").trim_end_matches("/32");
                        if !s(&p["name"]).to_lowercase().contains(&query) && !ip.contains(&query) {
                            continue;
                        }
                        if draft && !header {
                            field_label(ui, l("Черновики", "Drafts"));
                            header = true;
                        }
                        let count = exits
                            .iter()
                            .filter(|e| rows(&p["allowed"]).contains(&e["id"]))
                            .count();
                        let status = if draft {
                            l("Черновик", "Draft")
                        } else if ip.is_empty() {
                            l("Устройство", "Device")
                        } else {
                            ip
                        };
                        let mine = p["current"] == true;
                        let caption = if mine {
                            self.my_label().to_owned()
                        } else if draft {
                            format!("{} · {count}", l("Серверы", "Servers"))
                        } else if count == 0 {
                            status.to_owned()
                        } else {
                            format!("{status} · {count} {}", l("в пуле", "in pool"))
                        };
                        if tile(ui, s(&p["name"]), &caption, mine, p["id"] == self.selected) {
                            self.select(p, exits);
                        }
                        shown += 1;
                    }
                }
                if shown == 0 {
                    field_label(ui, l("Ничего не найдено", "No matches"));
                }
            });
    }

    fn form(&mut self, ui: &mut Ui, people: &[Value], exits: &[Value]) -> Option<Value> {
        let selected = people.iter().find(|p| p["id"] == self.selected);
        let issued = selected.is_some_and(|p| p["device"].is_string());
        if selected.is_none() {
            field(
                ui,
                l("Получатель", "Recipient"),
                &mut self.name,
                l("Имя", "Name"),
                false,
            );
        } else {
            ui.add(egui::Label::new(RichText::new(&self.name).size(18.).strong()).truncate())
                .on_hover_text(&self.name);
            if let Some(p) = selected.filter(|_| issued) {
                let ip = p["ip"].as_str().unwrap_or("").trim_end_matches("/32");
                ui.horizontal_wrapped(|ui| {
                    if p["current"] == true {
                        badge(ui, l("Мой профиль", "My profile"), true);
                        if self.connected {
                            status_light(ui, Signal::Online, l("Подключено", "Connected"));
                        }
                    }
                    field_label(ui, ip);
                });
                if p["current"] != true
                    && (p["managed_only"] == true || self.selected.starts_with("device:"))
                {
                    field_label(
                        ui,
                        l(
                            "Для выбора выхода выдайте новую конфигурацию.",
                            "Owner-managed. The original configuration has no exit selection key.",
                        ),
                    );
                }
            } else {
                field_label(
                    ui,
                    l(
                        "Устройство ещё не зарегистрировано",
                        "Device not registered yet",
                    ),
                );
            }
        }
        divider(ui);
        ui.horizontal_wrapped(|ui| {
            ui.add_sized(
                [if ENGLISH.get() { 85. } else { 120. }, 26.],
                egui::Label::new(RichText::new(l("Серверы выхода", "Exit servers")).strong())
                    .extend(),
            );
            badge(
                ui,
                &format!(
                    "{} {} {} {}",
                    l("Выбрано", "Selected"),
                    self.allowed.len(),
                    l("из", "of"),
                    exits.len()
                ),
                true,
            );
        });
        ui.add_space(3.);
        if exits.is_empty() {
            ui.label(l(
                "Добавьте сервер во вкладке «Выходы».",
                "Add a server on the Exits tab.",
            ));
            return None;
        }
        let visible = filter_exits(ui, exits, &mut self.exit_search);
        if exits.len() > 5 && !visible.is_empty() {
            let all = visible
                .iter()
                .all(|e| self.allowed.iter().any(|id| e["id"] == *id));
            let caption = match (all, self.exit_search.trim().is_empty()) {
                (true, true) => l("Снять все", "Clear all"),
                (false, true) => l("Выбрать все", "Select all"),
                (true, false) => l("Снять найденные", "Clear matches"),
                (false, false) => l("Выбрать найденные", "Select matches"),
            };
            if ui.link(RichText::new(caption).color(accent())).clicked() {
                for e in &visible {
                    let id = s(&e["id"]);
                    if all {
                        self.allowed.retain(|v| v != id);
                    } else if !self.allowed.iter().any(|v| v == id) {
                        self.allowed.push(id.to_owned());
                    }
                }
            }
        }
        exit_grid(
            ui,
            &visible,
            (&self.selected, &self.exit_search),
            |col, e| {
                let id = s(&e["id"]);
                let on = self.allowed.iter().any(|v| v == id);
                if exit_tile(col, e, on) {
                    if on {
                        self.allowed.retain(|v| v != id);
                    } else {
                        self.allowed.push(id.to_owned());
                    }
                }
            },
        );
        let dirty = selected.is_none_or(|p| self.changed(p));
        let mut action = None;
        ui.add_space(10.);
        let enabled =
            !self.allowed.is_empty() && !self.name.trim().is_empty() && (dirty || !issued);
        if issued && !dirty {
            return None;
        }
        let label = if issued {
            l("Сохранить", "Save")
        } else {
            l("Выдать доступ", "Grant access")
        };
        right_actions(ui, |ui| {
            if ui
                .add_enabled_ui(enabled, |ui| compact_pill(ui, label, 148., true))
                .inner
                .clicked()
            {
                let mut req = json!({
                    "op":"pool","name":self.name.trim(),"id":self.selected,
                    "version":selected.map(|p|&p["version"]),"allowed":self.allowed
                });
                if let Some(p) = selected.filter(|_| issued && dirty) {
                    let path = s(&p["path"]).strip_prefix("up:");
                    if !self.allowed.iter().any(|id| Some(id.as_str()) == path) {
                        let name = exits
                            .iter()
                            .find(|e| e["id"] == self.allowed[0])
                            .map_or("—", |e| s(&e["name"]));
                        req["summary"] = json!(format!(
                            "{} · {} → {name}. {}",
                            self.name,
                            s(&p["ip"]),
                            l(
                                "Устройство переключится на этот сервер.",
                                "The device route changes immediately after confirmation."
                            )
                        ));
                    }
                }
                if !issued {
                    req["op"] = json!("issue_pool");
                    req["summary"]=json!(l(
                        "На сервере будет создано устройство AWG и настроен ограниченный SSH-доступ для выбора сервера. Передайте конфигурацию только получателю.",
                        "Create an AWG device and restricted SSH access for choosing an exit. Only share the configuration with its recipient."
                    ));
                }
                action = Some(req);
            }
            if dirty && compact_pill(ui, l("Отмена", "Cancel"), 95., false).clicked() {
                self.select(
                    selected.or_else(|| people.first()).unwrap_or(&Value::Null),
                    exits,
                );
            }
        });
        action
    }
}

pub(super) fn reserve_scroll(ui: &mut Ui) {
    let scroll = &mut ui.spacing_mut().scroll;
    scroll.floating = false;
    scroll.bar_width = 5.;
    scroll.bar_inner_margin = 9.;
    scroll.bar_outer_margin = 1.;
}

fn filter_exits<'a>(ui: &mut Ui, exits: &'a [Value], search: &mut String) -> Vec<&'a Value> {
    if exits.len() > 5 {
        text_input(
            ui,
            egui::TextEdit::singleline(search)
                .hint_text(l("Сервер, страна или IP", "Server, country or IP")),
        );
    } else {
        search.clear();
    }
    let q = search.trim().to_lowercase();
    let result: Vec<_> = exits.iter().filter(|e| matches_exit(e, &q)).collect();
    if result.is_empty() && !exits.is_empty() {
        field_label(ui, l("Ничего не найдено", "No matches"));
    }
    result
}

const TILE_HEIGHT: f32 = 62.;

fn exit_grid(
    ui: &mut Ui,
    items: &[&Value],
    key: impl std::hash::Hash,
    mut draw: impl FnMut(&mut Ui, &Value),
) {
    reserve_scroll(ui);
    // Keep room for the flag, checkbox and server suffix when names are long.
    let cell = if items.iter().any(|e| s(&e["name"]).chars().count() > 16) {
        274.
    } else {
        182.
    };
    let columns = ((ui.available_width() - 15.) / cell).floor().clamp(1., 4.) as usize;
    let gap = ui.spacing().item_spacing.y;
    let step = TILE_HEIGHT + gap;
    let limit = ((ui.ctx().screen_rect().height() * 0.43 + gap) / step)
        .floor()
        .clamp(3., 7.)
        * step
        - gap;
    egui::ScrollArea::vertical()
        .id_salt(("pool-grid", key))
        .max_height(limit)
        .auto_shrink([false, true])
        .show_rows(
            ui,
            TILE_HEIGHT,
            items.len().div_ceil(columns),
            |ui, range| {
                for index in range {
                    ui.columns(columns, |cols| {
                        for (col, e) in cols.iter_mut().zip(&items[index * columns..]) {
                            draw(col, e);
                        }
                    });
                }
            },
        );
}

fn tile(ui: &mut Ui, name: &str, subtitle: &str, mine: bool, selected: bool) -> bool {
    let (rect, response) =
        ui.allocate_exact_size(vec2(ui.available_width(), TILE_HEIGHT), Sense::click());
    let p = ui.painter();
    let response = response.on_hover_cursor(egui::CursorIcon::PointingHand);
    response.widget_info(|| {
        egui::WidgetInfo::selected(
            egui::WidgetType::SelectableLabel,
            ui.is_enabled(),
            selected,
            name,
        )
    });
    if selected || response.hovered() || response.has_focus() {
        p.rect_filled(
            rect,
            9,
            if response.is_pointer_button_down_on() {
                mix(hover_color(), text_color(), 0.1)
            } else if selected {
                hover_color()
            } else {
                row()
            },
        );
    }
    if selected {
        p.rect_filled(
            Rect::from_center_size(rect.left_center() + vec2(2., 0.), vec2(3., 28.)),
            2,
            accent(),
        );
    }
    let left = if rect.width() > 182. {
        paint_action_icon(
            ui,
            rect.left_center() + vec2(20., 0.),
            if mine {
                "Запущенные приложения"
            } else {
                "Пользователи"
            },
            if mine {
                text_color()
            } else if selected {
                accent()
            } else {
                muted()
            },
        );
        38.
    } else {
        12.
    };
    for (value, y, size, color) in [
        (name, -11., 14., text_color()),
        (
            subtitle,
            11.,
            13.,
            if mine { text_color() } else { muted() },
        ),
    ] {
        let line = super::super::names::compact_name(p, value, rect.width() - left - 6., size);
        super::super::names::name_text(p, rect.left_center() + vec2(left, y), &line, size, color);
    }
    response
        .on_hover_text(format!("{name} · {subtitle}"))
        .clicked()
}

fn flag(ui: &Ui, center: egui::Pos2, cc: &str) -> bool {
    let white = Color32::WHITE;
    let red = Color32::from_rgb(218, 53, 73);
    let blue = Color32::from_rgb(38, 84, 159);
    let gold = Color32::from_rgb(255, 195, 56);
    let green = Color32::from_rgb(28, 145, 98);
    let black = Color32::from_rgb(20, 24, 28);
    let code = cc.to_ascii_uppercase();
    let (vertical, colors) = match code.as_str() {
        "DE" => (false, [black, red, gold]),
        "NL" => (false, [red, white, blue]),
        "RU" => (false, [white, blue, red]),
        "AT" => (false, [red, white, red]),
        "EE" => (false, [Color32::from_rgb(71, 154, 220), black, white]),
        "IT" => (true, [green, white, red]),
        "IE" => (true, [green, white, Color32::from_rgb(248, 145, 59)]),
        "FR" => (true, [blue, white, red]),
        "ES" => (false, [red, gold, red]),
        "FI" | "PL" => (false, [white; 3]),
        _ => return false,
    };
    let rect = Rect::from_center_size(center, vec2(24., 16.));
    let p = ui.painter();
    p.rect_filled(rect, 3, colors[0]);
    let band = |x: f32, y: f32, w: f32, h: f32, color| {
        p.rect_filled(
            Rect::from_min_size(rect.min + vec2(x, y), vec2(w, h)),
            0,
            color,
        );
    };
    match code.as_str() {
        "FI" => {
            band(0., 6., 24., 4., blue);
            band(7., 0., 4., 16., blue);
        }
        "PL" => band(0., 8., 24., 8., red),
        "ES" => band(0., 4., 24., 8., gold),
        _ if vertical => {
            band(8., 0., 8., 16., colors[1]);
            band(16., 0., 8., 16., colors[2]);
        }
        _ => {
            band(0., 5., 24., 6., colors[1]);
            band(0., 11., 24., 5., colors[2]);
        }
    }
    true
}

fn exit_tile(ui: &mut Ui, e: &Value, selected: bool) -> bool {
    let status = match s(&e["status"]) {
        "up" => l("В сети", "Online"),
        "down" => l("Недоступен", "Offline"),
        _ => l("Нет данных", "Unknown"),
    };
    let subtitle = if let Some(location) = e["country"].as_str() {
        if e["status"] == "down" {
            status.to_owned()
        } else {
            location.to_owned()
        }
    } else {
        status.into()
    };
    let (rect, response) =
        ui.allocate_exact_size(vec2(ui.available_width(), TILE_HEIGHT), Sense::click());
    let p = ui.painter();
    let response = response.on_hover_cursor(egui::CursorIcon::PointingHand);
    response.widget_info(|| {
        egui::WidgetInfo::selected(
            egui::WidgetType::Checkbox,
            ui.is_enabled(),
            selected,
            s(&e["name"]),
        )
    });
    let fill = if response.is_pointer_button_down_on() {
        mix(hover_color(), text_color(), 0.12)
    } else if selected {
        hover_color()
    } else if response.hovered() || response.has_focus() {
        hover_color()
    } else {
        rail()
    };
    p.rect(
        rect,
        10,
        fill,
        Stroke::new(
            1_f32,
            if selected {
                mix(border(), accent(), 0.47)
            } else {
                border()
            },
        ),
        egui::StrokeKind::Inside,
    );
    let center = rect.right_center() - vec2(19., 0.);
    let box_rect = Rect::from_center_size(center, vec2(17., 17.));
    p.rect(
        box_rect,
        5,
        if selected {
            accent_fill()
        } else {
            Color32::TRANSPARENT
        },
        Stroke::new(1_f32, if selected { accent() } else { muted() }),
        egui::StrokeKind::Inside,
    );
    if selected {
        p.add(egui::Shape::line(
            vec![
                center + vec2(-4., 0.),
                center + vec2(-1., 3.),
                center + vec2(5., -4.),
            ],
            Stroke::new(2_f32, Color32::from_rgb(27, 48, 31)),
        ));
    }
    let wide = rect.width() > 170.;
    if wide && !flag(ui, rect.left_center() + vec2(21., 0.), s(&e["cc"])) {
        paint_action_icon(
            ui,
            rect.left_center() + vec2(21., 0.),
            "Сайты",
            if selected { accent() } else { muted() },
        );
    }
    let left = if wide { 40. } else { 10. };
    for (text, y, size, color) in [
        (s(&e["name"]), -11., 14., text_color()),
        (
            subtitle.as_str(),
            11.,
            13.,
            if e["status"] == "down" {
                error_color()
            } else {
                muted()
            },
        ),
    ] {
        let text = super::super::names::compact_name(p, text, rect.width() - left - 34., size);
        super::super::names::name_text(p, rect.left_center() + vec2(left, y), &text, size, color);
    }
    response
        .on_hover_text(format!("{} · {status}", s(&e["name"])))
        .clicked()
}

impl Panel {
    pub(super) fn personal_rules(&mut self, ui: &mut Ui) -> Option<Value> {
        let mut edit = None;
        let rules = rows(&self.state["personal"]);
        action_row(ui, |ui| {
            ui.strong(l("Мои правила", "My rules"));
            badge(ui, &rules.len().to_string(), false);
            if self.state["personal"].is_array()
                && (self.state["guest"] != true || !rows(&self.state["exits"]).is_empty())
            {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui
                        .add_enabled_ui(rules.len() < 32, |ui| {
                            compact_pill(ui, l("+ Правило", "+ Rule"), 126., false)
                        })
                        .inner
                        .clicked()
                    {
                        self.add_rule = true;
                    }
                });
            }
        });
        let guest = self.state["guest"] == true;
        if self.state.get("personal").is_none() {
            field_label(
                ui,
                l(
                    "Попросите владельца обновить каскад на сервере.",
                    "Ask the owner to refresh Cascade on the server.",
                ),
            );
        } else if self.state["personal"].is_null() {
            field_label(
                ui,
                if !guest
                    && !rows(&self.state["clients"])
                        .iter()
                        .any(|c| c["current"] == true)
                {
                    l(
                        "Профиль не найден среди устройств сервера.",
                        "This profile was not found on the server.",
                    )
                } else {
                    l(
                        "Правила устройства настроены в панели AWG-Router.",
                        "Device rules are managed in AWG-Router.",
                    )
                },
            );
        } else if rules.is_empty() && self.state["legacy_rules"] != true {
            field_label(
                ui,
                l(
                    "Для всех адресов используется маршрут этого устройства.",
                    "All destinations use this device’s route.",
                ),
            );
        }
        if self.state["legacy_rules"] == true {
            if guest {
                field_label(
                    ui,
                    l(
                        "На сервере ещё действуют старые правила. Обратитесь к владельцу.",
                        "Legacy rules are active. Contact the owner.",
                    ),
                );
            } else {
                field_label(
                    ui,
                    l(
                        "На сервере остались общие правила.",
                        "The server still has shared rules.",
                    ),
                );
                right_actions(ui, |ui| {
                    if compact_pill(
                        ui,
                        l("Отключить общие правила", "Disable shared rules"),
                        222.,
                        false,
                    )
                    .clicked()
                    {
                        edit = Some(
                            json!({"op":"disable_shared","summary":l("Устройства без личных правил будут использовать свой основной маршрут. Старые блокировки по адресам перестанут действовать. Личные правила сохранятся.","Devices without personal rules will use their default route. Old destination blocks will stop applying. Personal rules will be preserved.")}),
                        );
                    }
                });
            }
        }
        let mut paths = choices(&self.state);
        paths[1].1 = l("Блокировать адрес", "Block destination").into();
        for rule in rules {
            ui.push_id(s(&rule["id"]), |ui| {
                let title = format!("{} → {}", s(&rule["name"]), label(&paths, s(&rule["path"])));
                let mut enabled = rule["enabled"] == true;
                action_row(ui, |ui| {
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if exit_action(ui, "Удалить", true).clicked() {
                            edit = Some(json!({"op":"delete","id":rule["id"]}));
                        }
                        ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                            if toggle(ui, &title, &mut enabled) {
                                edit = Some(json!({"op":"toggle","id":rule["id"]}));
                            }
                        });
                    });
                });
            });
        }
        edit
    }

    pub(in crate::ui) fn guest_view(&mut self, ui: &mut Ui, profile: &SavedProfile) {
        if self.job.is_some() {
            activity(ui);
            return;
        }
        if self.pool.guest_id != profile.encrypted_secret {
            *self = Self::default();
            self.pool.guest_id = profile.encrypted_secret.clone();
            self.check_on_open = true;
        }
        let mut refresh = std::mem::take(&mut self.check_on_open);
        action_row(ui, |ui| {
            let exits = rows(&self.state["exits"]);
            ui.strong(if exits.len() > 1 {
                l("Выберите сервер", "Choose a server")
            } else {
                l("Мой сервер", "My server")
            });
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                refresh |= refresh_button(ui, false).clicked()
            });
        });
        let mut path = None;
        if self.state["guest"] == true {
            let current = s(&self.state["current"]);
            match rows(&self.state["exits"]) {
                [] => {
                    ui.label(l(
                        "Нет доступных серверов. Обратитесь к владельцу.",
                        "No servers available. Contact the owner.",
                    ));
                }
                [only] => {
                    ui.heading(s(&only["name"]));
                    if only["id"] != current {
                        ui.colored_label(
                            error_color(),
                            l(
                                "Не удалось выбрать сервер. Обновите список.",
                                "Server selection failed. Refresh the list.",
                            ),
                        );
                    }
                }
                exits => {
                    let visible = filter_exits(ui, exits, &mut self.pool.exit_search);
                    exit_grid(ui, &visible, &self.pool.exit_search, |ui, e| {
                        let active = e["id"] == current;
                        if exit_tile(ui, e, active) && !active {
                            path = Some(s(&e["id"]).to_owned());
                        }
                    });
                }
            }
        }
        let mut edit = None;
        if self.state["guest"] == true {
            ui.add_space(12.);
            ui.separator();
            edit = self.personal_rules(ui);
            if self.add_rule {
                edit = self.rule_dialog(ui.ctx());
            }
        }
        if refresh || path.is_some() || edit.is_some() {
            let mut payload = edit.unwrap_or_else(|| json!({"path":path}));
            payload["revision"] = self.state["revision"].clone();
            let profile = profile.clone();
            self.job = Some(thread::spawn(move || guest(profile, payload)));
            ui.ctx().request_repaint();
        }
    }
}

#[cfg(debug_assertions)]
impl Panel {
    pub(in crate::ui) fn demo_access() -> Self {
        let mut panel = Self::default();
        let cities = [
            ("Хельсинки", "Финляндия"),
            ("Франкфурт", "Германия"),
            ("Амстердам", "Нидерланды"),
            ("Варшава", "Польша"),
            ("Париж", "Франция"),
            ("Милан", "Италия"),
            ("Таллин", "Эстония"),
            ("Вена", "Австрия"),
            ("Дублин", "Ирландия"),
            ("Мадрид", "Испания"),
        ];
        let exits: Vec<_> = cities
            .iter()
            .enumerate()
            .map(|(i, (city, country))| json!({"id":i.to_string(),"name":city,"country":country,"cc":(["FI","DE","NL","PL","FR","IT","EE","AT","IE","ES"][i])}))
            .collect();
        panel.state = json!({"exits":exits,"pools":[
            {"id":"a","name":"Даня","allowed":["0","1","2","3","4"]},
            {"id":"b","name":"Ноутбук","current":true,"allowed":["1","3","6"],"device":"b","ip":"10.8.1.3","path":"up:3"},
            {"id":"c","name":"Алексей","allowed":["0","2","4","5","6","7","8","9"],"device":"c","ip":"10.8.1.4","path":"up:2"}
        ]});
        if std::env::args_os().any(|a| a == "--large-pool") {
            for i in 10..110 {
                panel.state["exits"].as_array_mut().unwrap().push(json!({"id":i.to_string(),"name":format!("Сервер с длинным именем {i}"),"endpoint":format!("192.0.2.{i}"),"status":"up"}));
                panel.state["pools"].as_array_mut().unwrap().push(json!({"id":i.to_string(),"name":format!("Устройство {i}"),"device":i.to_string(),"ip":format!("10.8.1.{i}"),"allowed":[]}));
            }
        }
        for (i, e) in panel.state["exits"]
            .as_array_mut()
            .unwrap()
            .iter_mut()
            .take(10)
            .enumerate()
        {
            e["endpoint"] = json!(format!("192.0.2.{}:51820", i + 1));
            e["status"] = json!(if i == 3 { "down" } else { "up" });
        }
        panel
            .pool
            .select(&panel.state["pools"][1], rows(&panel.state["exits"]));
        panel
    }

    pub(in crate::ui) fn preview_access(&mut self, ctx: &egui::Context) -> bool {
        let mut close = ctx.input(|i| i.key_pressed(egui::Key::Escape));
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(card()).inner_margin(20))
            .show(ctx, |ui| {
                action_row(ui, |ui| {
                    ui.heading("22   Каскад");
                    field_label(ui, "Демо · без подключения к серверу");
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        close |= compact_pill(ui, "К профилям", 122., false).clicked();
                    });
                });
                divider(ui);
                egui::ScrollArea::vertical().show(ui, |ui| {
                    ui.set_min_width(ui.available_width());
                    if std::env::args_os().any(|a| a == "--preview-exits") {
                        self.section = 1;
                        self.page(ui, &[], true);
                        return;
                    }
                    if let Some(req) = self.pool.owner(ui, &self.state) {
                        let list = self.state["pools"].as_array_mut().unwrap();
                        let index = list
                            .iter()
                            .position(|p| p["id"] == req["id"])
                            .unwrap_or_else(|| {
                                let id = format!("demo-{}", list.len());
                                list.push(json!({"id":id,"name":req["name"]}));
                                list.len() - 1
                            });
                        list[index]["allowed"] = req["allowed"].clone();
                        if req["op"] == "issue_pool" {
                            list[index]["device"] = json!("demo");
                        }
                        self.pool
                            .select(&self.state["pools"][index], rows(&self.state["exits"]));
                    }
                });
            });
        if std::env::args_os().any(|a| a == "--snapshot-pools") {
            let n = ctx.cumulative_pass_nr();
            if n == 5 {
                ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(Default::default()));
            }
            if n <= 6 {
                ctx.request_repaint();
            }
            ctx.input(|i| {
                for event in &i.events {
                    if let egui::Event::Screenshot { image, .. } = event {
                        let bytes: Vec<_> =
                            image.pixels.iter().flat_map(|p| p.to_array()).collect();
                        let _ = image::save_buffer(
                            if self.section == 1 {
                                "diagrams/native-exits.png"
                            } else {
                                "diagrams/native-pool.png"
                            },
                            &bytes,
                            image.width() as u32,
                            image.height() as u32,
                            image::ColorType::Rgba8,
                        );
                    }
                }
            });
        }
        close
    }
}

#[test]
fn cascade_large_pool_has_separate_scrollbar_and_filters() {
    let ctx = egui::Context::default();
    let exits:Vec<_>=(0..200).map(|i|json!({"id":format!("{i}"),"name":format!("Long server name {i}"),"endpoint":format!("192.0.2.{i}")})).collect();
    for width in [180., 420., 720.] {
        let mut count = 0;
        for _ in 0..10 {
            count = 0;
            let _ = ctx.run(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(width, 520.))),
                    ..Default::default()
                },
                |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| {
                        let right = ui.max_rect().right();
                        let items = filter_exits(ui, &exits, &mut String::new());
                        exit_grid(ui, &items, "test", |ui, e| {
                            count += 1;
                            exit_tile(ui, e, true);
                            if ctx.cumulative_pass_nr() > 3 {
                                assert!(ui.min_rect().right() <= right - 8.);
                            }
                        });
                        let filtered = filter_exits(ui, &exits, &mut "192.0.2.199".to_string());
                        assert_eq!(filtered.len(), 1);
                    });
                },
            );
        }
        assert!((1..40).contains(&count));
    }
}

#[test]
fn cascade_reselect_keeps_saved_grant() {
    let mut editor = Editor::default();
    let record = json!({"allowed":["x","y"]});
    editor.allowed.push("y".into());
    assert!(editor.changed(&record));
    editor.allowed.push("x".into());
    assert!(!editor.changed(&record));
}
