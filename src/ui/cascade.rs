use super::awg_server::lang as l;
use super::*;
use crate::SavedProfile;
use base64::{engine::general_purpose::STANDARD, Engine};
use serde_json::{json, Value};

mod exits;
mod pools;
mod rules;
const SCRIPT: &str = concat!(
    include_str!("../../server/cascade.py"),
    "\n",
    include_str!("../../server/pools.py")
);

type Exit = (SavedProfile, String);
type Job = JoinHandle<Result<Value, String>>;

fn request(owner: &SavedProfile, req: &Value) -> Result<Value, String> {
    if !owner.manages_server() {
        return Err("root".into());
    }
    // Send configurations over SSH stdin, never through a process argument.
    let mut req = req.clone();
    if req["op"] == "read" {
        req["guest_source"] = json!(SCRIPT);
    }
    let script = format!("{}\nrun('{}')\n", SCRIPT, STANDARD.encode(req.to_string()));
    let answer: Value = crate::invites::exchange(
        &owner.connection,
        owner.authentication == Authentication::Password,
        Client::connection_secret(owner)?,
        "python3 -I -B -",
        &script,
        match req["op"].as_str() {
            Some("install") => 900,
            Some("assign" | "probe_all") => 600,
            _ => 75,
        },
        false,
    )?;
    if let Some(code) = answer["error"].as_str() {
        return Err(code.into());
    }
    Ok(answer)
}

fn error(code: &str) -> String {
    match code{
        "address"=>l("Введите домен без https:// или сеть IPv4 в формате CIDR.","Enter a domain without https:// or an IPv4 CIDR."),
        "duplicate_rule"=>l("Для этого адреса уже есть правило.","This destination already has a rule."),
        "sudo"=>l("Установите sudo на входном сервере.","Install sudo on the entry server."),
        "duplicate"=>l("Такой получатель уже есть.","Recipient already exists."),
        "sync"=>l("Устройство пока не видно в AWG-Router. Повторите привязку.","Device not found in AWG-Router. Retry binding."),
        "denied"=>l("Выход больше недоступен. Обновите список.","Exit unavailable. Refresh the list."),
        "pool_unavailable"=>l("Владелец должен обновить сессию панели или проверить доступ устройства.","Ask the owner to refresh the panel session or check device access."),
        "cycle"=>l("Резервный маршрут образует петлю.","The fallback route creates a loop."),
        "partial"=>l("Не все изменения подтверждены. Выполнена попытка отката. Обновите список.","Some writes failed. Rollback attempted. Refresh the list."),
        "auth"=>l("Введите пароль панели AWG-Router.","Enter your AWG-Router password."),
        "need_code"=>l("Введите код из приложения для аутентификации.","Enter a code from your authenticator."),
        "wrong_code"=>l("Проверьте пароль и введите новый код.","Check your password and enter a fresh code."),
        "limited"=>l("Слишком много попыток. Попробуйте позже.","Too many attempts. Try again later."),
        "url"=>l("Укажите HTTPS-адрес панели или HTTP на 127.0.0.1.","Use an HTTPS panel URL or HTTP on 127.0.0.1."),
        "tls"=>l("Сертификат панели не прошёл проверку.","Panel certificate verification failed."),
        "multiple"=>l("Найдено несколько панелей. Укажите адрес нужной.","Multiple panels found. Enter the panel address."),
        "target"=>l("Проверьте контейнер AWG на входном сервере. Автоустановка требует один активный контейнер.","Check the entry AWG container. Installation requires a single running container."),
        "stale"=>l("Маршруты изменились. Обновите список.","Routes changed. Refresh first."),
        "existing"=>l("Каталог AWG-Router уже существует. Проверьте установку.","AWG-Router directory exists. Check the installation."),
        "checksum"=>l("Контрольная сумма установщика не совпала.","Installer checksum mismatch."),
        "install"=>l("Установка AWG-Router не завершена. Проверьте Docker.","AWG-Router installation failed. Check Docker."),
        "api"=>l("Панель отклонила запрос. Проверьте параметры и зависимости маршрутов.","Panel rejected the request. Check settings and route dependencies."),
        "unavailable"|"missing"=>l("Панель AWG-Router недоступна.","AWG-Router is unavailable."),
        _=>code,
    }.into()
}

#[derive(Default)]
pub(super) struct Panel {
    probes: Value,
    pool: pools::Editor,

    host: String,
    container: String,
    job: Option<Job>,
    state: Value,
    pending: Option<Value>,
    exit: usize,
    add_exit: bool,
    add_rule: bool,
    shared_editor: Option<rules::SharedDraft>,
    exit_search: String,

    client_id: String,

    rule_path: usize,
    kind: usize,

    address: String,
    source: String,
    exit_editor: Option<exits::Editor>,
    failed: bool,
    section: usize,
    peer: String,
    endpoint: String,
    session: Value,
    password: String,
    code: String,
    login_open: bool,
    pub(super) check_on_open: bool,
    need_code: bool,
}

fn matches_exit(e: &Value, q: &str) -> bool {
    q.is_empty()
        || ["name", "endpoint", "country", "cc"]
            .iter()
            .any(|k| e[*k].as_str().is_some_and(|v| v.to_lowercase().contains(q)))
}

fn exit_action(ui: &mut Ui, label: &str, danger: bool) -> Response {
    let (rect, response) = icon_button(ui, label, danger);
    paint_action_icon(
        ui,
        rect.center(),
        label,
        if danger { error_color() } else { text_color() },
    );
    response
}

fn rows(v: &Value) -> &[Value] {
    v.as_array().map(Vec::as_slice).unwrap_or_default()
}
fn s(v: &Value) -> &str {
    v.as_str().unwrap_or("—")
}
fn choices(state: &Value) -> Vec<(String, String)> {
    let mut list = vec![
        (
            "direct".into(),
            l("Через первый сервер", "Entry server only").into(),
        ),
        (
            "block".into(),
            l("Блокировать интернет", "Block internet").into(),
        ),
    ];
    for u in rows(&state["exits"]) {
        list.push((format!("up:{}", s(&u["id"])), s(&u["name"]).to_owned()));
    }
    list
}
fn label<'a>(paths: &'a [(String, String)], id: &'a str) -> &'a str {
    paths
        .iter()
        .find(|p| p.0 == id)
        .map_or(id, |p| p.1.as_str())
}
fn exit_address<'a>(exits: &'a [Value], path: &str) -> Option<&'a str> {
    let id = path.strip_prefix("up:")?;
    let exit = exits.iter().find(|u| u["id"] == id)?;
    let endpoint = exit["endpoint"].as_str()?.trim();
    let host = endpoint
        .rsplit_once(':')
        .filter(|(h, port)| (!h.contains(':') || h.ends_with(']')) && port.parse::<u16>().is_ok())
        .map_or(endpoint, |(h, _)| h)
        .trim_matches(['[', ']']);
    (!host.is_empty()).then_some(host)
}

fn probe_detail(exits: &[Value], id: &str, probe: &Value) -> Option<String> {
    let own = format!("up:{id}");
    let via = s(&probe["via"]);
    let ip = s(&probe["ip"]);
    if via != own && !via.is_empty() {
        let target = if via == "direct" {
            l("Первый сервер", "Entry server")
        } else {
            exits
                .iter()
                .find(|e| via.strip_prefix("up:") == e["id"].as_str() && via.starts_with("up:"))
                .and_then(|e| e["name"].as_str())
                .unwrap_or(ip)
        };
        if !target.is_empty() {
            return Some(format!("{} → {target}", l("Выход", "Exit")));
        }
    }
    (!ip.is_empty() && exit_address(exits, &own) != Some(ip))
        .then(|| format!("{} · {ip}", l("Внешний IP", "Public IP")))
}

fn diagram(ui: &mut Ui, source: &str, host: &str, out: &str, hops: usize) {
    let moving =
        hops > 0 && motion_enabled(ui.ctx()) && ui.is_rect_visible(ui.available_rect_before_wrap());
    let phase = if moving {
        ui.ctx()
            .request_repaint_after(std::time::Duration::from_millis(32));
        ui.input(|input| (input.time / 0.8 % (hops as f64 + 0.45)) as f32)
    } else {
        -1.
    };
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 76.), Sense::hover());
    ui.painter().rect_filled(rect, 12, rail());
    let gap = (rect.width() * 0.075).clamp(22., 60.);
    let width = (rect.width() - 2. * gap) / 3.;
    for (i, (icon, caption, value)) in [
        ("Запущенные приложения", l("Источник", "Source"), source),
        ("Сервер", l("Первый сервер", "First server"), host),
        ("Сайты", l("Выход в сеть", "Internet exit"), out),
    ]
    .into_iter()
    .enumerate()
    {
        let r = Rect::from_min_size(
            rect.min + vec2(i as f32 * (width + gap), 0.),
            vec2(width, rect.height()),
        );
        let painter = ui.painter().clone();
        paint_action_icon(
            ui,
            r.center_top() + vec2(0., 16.),
            icon,
            if i <= hops && hops > 0 {
                mint()
            } else if i == 1 {
                accent()
            } else {
                muted()
            },
        );
        for (text, offset, font, color) in [
            (caption, 38., 12., muted()),
            (value, 58., 14., text_color()),
        ] {
            let line =
                Rect::from_center_size(r.center_top() + vec2(0., offset), vec2(width - 12., 19.));
            let font = if value == text && width < 142. && text.len() >= 14 {
                12.
            } else {
                font
            };
            let mut cell = ui.new_child(
                egui::UiBuilder::new()
                    .max_rect(line)
                    .layout(Layout::top_down(Align::Center)),
            );
            cell.add(egui::Label::new(RichText::new(text).size(font).color(color)).truncate())
                .on_hover_text(text);
        }
        if i < 2 {
            let start = r.right_top() + vec2(6., 16.);
            painter.arrow(
                start,
                vec2(gap - 12., 0.),
                Stroke::new(1.5_f32, if i < hops { mint() } else { muted() }),
            );
            let t = phase - i as f32;
            if i < hops && (0.0..1.0).contains(&t) {
                let pos = start + vec2((gap - 12.) * t, 0.);
                let intensity = (t * std::f32::consts::PI).sin();
                painter.circle_filled(pos, 7., mint().gamma_multiply(0.25 * intensity));
                painter.circle_filled(pos, 3.2, mint().gamma_multiply(intensity));
            }
        }
    }
}

impl Panel {
    fn start(&mut self, owner: &SavedProfile, mut req: Value, exit: Option<Exit>) {
        let owner = owner.clone();
        req["container"] = json!(self.container);
        req["peer"] = json!(self.peer);
        let mut login = self.session.clone();
        login["url"] = json!(self.endpoint.trim());
        if self.login_open {
            login["password"] = json!(self.password);
            login["code"] = json!(self.code.trim());
            self.code.clear();
        }
        req["login"] = login;
        req["revision"] = self.state["revision"].clone();
        self.job = Some(thread::spawn(move || {
            if req["op"] == "issue_pool" {
                return pools::issue(&owner, req);
            }
            if let Some((server, container)) = exit {
                let mut preflight = req.clone();
                preflight["op"] = json!("read");
                let check = request(&owner, &preflight)?;
                if check["revision"] != req["revision"] || check["installed"] != true {
                    return Err("stale".into());
                }
                let name = format!("Cascade {}", owner.connection.server)
                    .chars()
                    .take(64)
                    .collect();
                req["config"] = json!(awg_server::cascade_peer(&server, &container, name)?);
                return request(&owner, &req).map_err(|e| {
                    format!(
                        "{} · AWG peer created on {}. Check before retrying.",
                        e, server.connection.server
                    )
                });
            }
            request(&owner, &req)
        }));
    }
    pub(super) fn poll(&mut self, ctx: &egui::Context, client: &mut Client) {
        if let Some(result) = self.pool.message.take() {
            match result {
                Ok(m) => client.report(Ok(()), Some(m)),
                Err(e) => client.report(Err(e), None),
            }
        }
        let Some(job) = &self.job else { return };
        if !job.is_finished() {
            ctx.request_repaint_after(Duration::from_millis(100));
            return;
        }
        let result = self
            .job
            .take()
            .unwrap()
            .join()
            .unwrap_or_else(|_| Err("unavailable".into()));

        self.failed = result.is_err();
        match result {
            Err(e) => {
                if matches!(
                    e.as_str(),
                    "auth" | "need_code" | "wrong_code" | "limited" | "multiple" | "url" | "tls"
                ) {
                    self.login_open = true;
                    self.session = Value::Null;
                    self.need_code = matches!(e.as_str(), "need_code" | "wrong_code");
                }
                if !self.need_code {
                    self.password.clear();
                }
                client.report(Err(error(&e)), None);
            }
            Ok(mut state) => {
                if state["guest"] == true {
                    self.state = state;
                    client.report(
                        Ok(()),
                        Some(if self.state["changed"] == true {
                            l("Правила сохранены.", "Rules saved.")
                        } else {
                            l("Список серверов обновлён.", "Servers refreshed.")
                        }),
                    );
                    return;
                }
                self.pool
                    .sync(&mut state, client, &self.host, &self.container);
                self.session = state["session"].take();
                self.password.clear();
                self.code.clear();
                self.login_open = false;
                self.need_code = false;
                if state["probes"].is_object() {
                    self.probes = state["probes"].clone();
                } else if let Some(id) = state["probe"]["id"].as_str() {
                    self.probes[id] = state["probe"].clone();
                } else {
                    self.probes = Value::Null;
                }
                if let Some(exits) = state["exits"].as_array_mut() {
                    for exit in exits {
                        let cc = self.probes[s(&exit["id"])]["cc"].clone();
                        if cc.is_string() {
                            exit["cc"] = cc;
                        }
                    }
                }
                self.state = state;
                self.exit_editor = None;
                self.add_exit = false;
                self.add_rule = false;
                self.shared_editor = None;
                self.source.clear();
                self.rule_path = 0;
                client.report(Ok(()), Some(l("Каскад обновлён.", "Cascade refreshed.")));
            }
        }
    }
    pub(super) fn show(&mut self, ui: &mut Ui, client: &Client, owner: &SavedProfile) {
        let view = if self.login_open {
            1
        } else if self.pending.is_some() {
            2
        } else {
            0
        };
        screen_body(ui, "cascade-view", view, |ui| {
            self.show_view(ui, client, owner)
        });
    }

    fn show_view(&mut self, ui: &mut Ui, client: &Client, owner: &SavedProfile) {
        let Some(peer) = &client.draft.awg_peer else {
            return;
        };
        let busy = self.job.is_some();

        if busy
            && ((self.state.is_null() && !self.login_open)
                || self.peer != peer.public_key
                || self.host != owner.connection.server
                || self.container != peer.container)
        {
            ui.horizontal(|ui| {
                activity(ui);
                ui.label(format!("AWG-Router · {}", self.host));
            });
            return;
        }
        if busy {
            ui.disable();
        }
        let check = std::mem::take(&mut self.check_on_open);
        if self.host != owner.connection.server
            || self.container != peer.container
            || self.peer != peer.public_key
        {
            *self = Self {
                host: owner.connection.server.clone(),
                container: peer.container.clone(),
                peer: peer.public_key.clone(),
                ..Default::default()
            };
        }
        self.pool.connected = client.active_profile.as_ref().is_some_and(|a| {
            a.mode == Mode::Awg && a.index.is_some() && a.index == client.profiles.selected
        }) && client.tunnel.as_ref().is_some_and(Connection::is_ready);
        if check {
            self.section = 0;
        }
        if check && !busy && !self.login_open && self.pending.is_none() {
            self.start(owner, json!({"op":"read"}), None);
            activity(ui);
            ui.ctx().request_repaint();
            return;
        }
        if self.login_open {
            ui.label(
                RichText::new(l("Вход в AWG-Router", "Sign in to AWG-Router"))
                    .strong()
                    .size(16.),
            );
            ui.add_space(4.);
            field_label(ui, &format!("SSH · {}", self.host));
            ui.add_space(4.);
            field(
                ui,
                l("Адрес панели", "Panel URL"),
                &mut self.endpoint,
                l(
                    "Автопоиск или https://server:port/path",
                    "Auto-detect or https://server:port/path",
                ),
                false,
            );
            ui.columns(2, |cols| {
                field(
                    &mut cols[0],
                    l("Пароль панели", "Panel password"),
                    &mut self.password,
                    l("Пароль AWG-Router", "AWG-Router password"),
                    true,
                );
                field(
                    &mut cols[1],
                    l("Код 2FA", "2FA code"),
                    &mut self.code,
                    if self.need_code {
                        l("6 цифр из приложения", "6 digits from your app")
                    } else {
                        l("Если включён", "If enabled")
                    },
                    true,
                );
            });
            ui.add_space(6.);
            let valid = (!self.need_code && self.code.is_empty())
                || (self.code.len() == 6 && self.code.bytes().all(|b| b.is_ascii_digit()));
            right_actions(ui, |ui| {
                if busy {
                    busy_action(ui, 116., l("Вход…", "Signing in…"));
                } else if ui
                    .add_enabled_ui(valid, |ui| {
                        compact_pill(ui, l("Войти", "Sign in"), 116., true)
                    })
                    .inner
                    .clicked()
                {
                    self.start(owner, json!({"op":"read"}), None);
                }
                if compact_pill(ui, "Отмена", 106., false).clicked() {
                    *self = Self::default();
                }
            });
            return;
        }
        let mut servers = Vec::new();
        for p in &client.profiles.entries {
            let Some(other) = std::iter::once(p)
                .chain(&p.methods)
                .filter(|m| m.mode == Mode::Awg)
                .find_map(|m| m.awg_peer.as_ref())
            else {
                continue;
            };
            if crate::profiles::same_server(&other.host, &self.host) {
                continue;
            }
            if let Some(o) = client.profiles.all().find(|o| {
                o.has_server_access()
                    && crate::profiles::same_server(&o.connection.server, &other.host)
            }) {
                servers.push((
                    format!("{} · {}", p.name, other.host),
                    (o.clone(), other.container.clone()),
                ));
            }
        }
        if let Some(req) = self.pending.clone() {
            let title = match s(&req["op"]) {
                "pool" => l("Сменить сервер клиента?", "Switch client server?"),
                "issue_pool" => l("Создать конфигурацию?", "Create configuration?"),
                "assign" => l("Изменить маршруты?", "Change routes?"),
                "shared_delete" => l("Удалить общее правило?", "Delete shared rule?"),
                "shared_edit" => l("Изменить общее правило?", "Edit shared rule?"),
                "shared_default" => l("Изменить выход по умолчанию?", "Change default exit?"),
                "delete" => l("Удалить правило AWG-Router?", "Delete AWG-Router rule?"),
                "remove" => l("Удаление сервера выхода", "Remove exit server"),
                "add" => l("Новый сервер выхода", "Add exit server"),
                "disable_shared" => l("Отключить общие правила?", "Disable shared rules?"),
                "install" => l("Установка AWG-Router", "Install AWG-Router"),
                "fallback" => l("Маршрут при сбое", "Fallback route"),
                _ => l("Изменить правила?", "Change rules?"),
            };
            ui.label(RichText::new(title).size(16.).strong());
            field_label(ui, &self.host);
            ui.add_space(4.);
            ui.label(s(&req["summary"]));

            ui.add_space(6.);
            right_actions(ui, |ui| {
                let confirm = if matches!(s(&req["op"]), "remove" | "delete" | "shared_delete") {
                    danger_pill(ui, "Удалить")
                } else if req["path"] == "block" {
                    danger_action(ui, l("Заблокировать", "Block"), 158.)
                } else {
                    compact_pill(ui, l("Подтвердить", "Confirm"), 152., true)
                };
                if confirm.clicked() {
                    let exit = if req["op"] == "add" {
                        let Some(pair) = servers.iter().find(|x| x.0 == req["name"]) else {
                            self.pending = None;
                            return;
                        };
                        Some(pair.1.clone())
                    } else {
                        None
                    };
                    self.pending = None;
                    self.start(owner, req, exit);
                }
                if compact_pill(ui, "Отмена", 106., false).clicked() {
                    self.pending = None;
                }
            });
            return;
        }

        let mut action = None;
        let connected = self.session["cookie"].is_string();
        let mut change_login = false;
        action_row(ui, |ui| {
            ui.label(RichText::new("AWG-Router").strong().size(16.));
            if connected && !self.failed && ui.available_width() > 305. {
                let name = if self.session["public"] == true {
                    l("Публичная панель", "Public panel")
                } else {
                    l("Локальная панель", "Local panel")
                };
                status_light(ui, Signal::Online, name);
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if refresh_button(ui, busy)
                    .on_hover_text(l("Проверить сервер", "Check server"))
                    .clicked()
                {
                    action = Some(json!({"op":"read"}));
                }
                let title = if connected {
                    l("Выйти", "Sign out")
                } else {
                    l("Войти в панель", "Sign in")
                };
                change_login = compact_pill(ui, title, if connected { 88. } else { 148. }, false)
                    .on_hover_text(l("Доступ к панели AWG-Router", "AWG-Router panel access"))
                    .clicked();
            });
        });
        if change_login {
            *self = Self {
                host: self.host.clone(),
                container: self.container.clone(),
                peer: self.peer.clone(),
                login_open: !connected,
                ..Default::default()
            };
            return;
        }
        if self.failed {
            status_light(
                ui,
                Signal::Failed,
                l("Панель недоступна", "Panel unavailable"),
            );
        }
        let ready = self.state["installed"] == true && !self.failed;
        if ready {
            if let Some(section) = selection_group(
                ui,
                "cascade-pages",
                self.section,
                &[
                    (0, l("Доступ", "Access"), 76.),
                    (1, l("Выходы", "Exits"), 92.),
                    (2, l("Правила", "Rules"), 96.),
                    (3, l("Проверка", "Test"), 94.),
                ],
            ) {
                self.add_exit = false;
                self.add_rule = false;
                self.shared_editor = None;
                if section == 2 && self.section != section && !busy {
                    action = Some(json!({"op":"read"}));
                }
                self.section = section;
                self.exit_editor = None;
            }
            divider(ui);
        }
        screen_body(ui, "cascade-pages", self.section, |ui| {
            if let Some(request) = self.page(ui, &servers, ready) {
                action = Some(request);
            }
        });
        if ready && self.section == 1 && !busy {
            if let Some((req, replacement)) = self.exit_dialog(ui.ctx(), &servers) {
                self.probes[s(&req["id"])] = Value::Null;
                self.start(owner, req, replacement);
                return;
            }
        }
        if ready && self.section == 2 && self.add_rule && !busy {
            action = self.rule_dialog(ui.ctx());
        }
        if let Some(req) = action {
            if req["summary"].is_string() {
                self.pending = Some(req)
            } else {
                self.start(owner, req, None);
            }
        }
    }

    fn page(&mut self, ui: &mut Ui, servers: &[(String, Exit)], ready: bool) -> Option<Value> {
        let mut action = None;
        if ready && self.section == 0 {
            return self.pool.owner(ui, &self.state);
        }
        if ready && self.section == 2 {
            return self.personal_rules(ui);
        }
        let state = &self.state;
        let paths = choices(state);

        let clients = rows(&state["clients"]);
        let mut device = None;
        if ready && self.section == 3 {
            if clients.is_empty() {
                field_label(ui, l("Нет устройств для проверки.", "No devices to test."));
                return None;
            }
            let mut selected = clients
                .iter()
                .position(|c| c["id"] == self.client_id)
                .or_else(|| clients.iter().position(|c| c["current"] == true))
                .unwrap_or(0);
            field_label(ui, l("Текущие маршруты устройств", "Current device routes"));
            ui.scope(|ui| {
                pools::reserve_scroll(ui);
                egui::ScrollArea::vertical()
                    .id_salt("device_routes")
                    .max_height(190.)
                    .auto_shrink([false, true])
                    .show(ui, |ui| {
                        for (i, c) in clients.iter().enumerate() {
                            let path = s(&c["effective"]);
                            let route = match path {
                                "block" => l("Заблокировано", "Blocked"),
                                "direct" => l("Первый сервер", "Entry server"),
                                _ => label(&paths, path),
                            };
                            let (rect, response) = ui.allocate_exact_size(
                                vec2(ui.available_width(), 48.),
                                egui::Sense::click(),
                            );
                            if response.clicked() {
                                selected = i;
                            }
                            let active = selected == i;
                            let painter = ui.painter();
                            painter.rect_filled(
                                rect,
                                8.,
                                if active || response.hovered() {
                                    ui.visuals().widgets.hovered.bg_fill
                                } else {
                                    rail()
                                },
                            );
                            let middle = rect.left() + rect.width() * 0.52;
                            let left = painter.with_clip_rect(egui::Rect::from_min_max(
                                rect.min,
                                egui::pos2(middle - 5., rect.bottom()),
                            ));
                            for (y, text, size, color) in [
                                (14., s(&c["name"]), 14., ui.visuals().text_color()),
                                (33., s(&c["ip"]), 12., muted()),
                            ] {
                                left.text(
                                    egui::pos2(rect.left() + 12., rect.top() + y),
                                    egui::Align2::LEFT_CENTER,
                                    text,
                                    egui::FontId::proportional(size),
                                    color,
                                );
                            }
                            let right = painter.with_clip_rect(egui::Rect::from_min_max(
                                egui::pos2(middle, rect.top()),
                                rect.max,
                            ));
                            right.text(
                                egui::pos2(rect.right() - 12., rect.center().y),
                                egui::Align2::RIGHT_CENTER,
                                route,
                                egui::FontId::proportional(14.),
                                if path == "block" {
                                    error_color()
                                } else {
                                    ui.visuals().text_color()
                                },
                            );
                            if active {
                                painter.rect_filled(
                                    egui::Rect::from_min_size(
                                        rect.min + vec2(0., 8.),
                                        vec2(3., 32.),
                                    ),
                                    2.,
                                    ui.visuals().selection.stroke.color,
                                );
                            }
                            response.on_hover_text(format!(
                                "{} · {} → {}",
                                s(&c["name"]),
                                self.host,
                                route
                            ));
                        }
                    });
            });
            device = clients.get(selected);
            self.client_id = s(&clients[selected]["id"]).to_owned();
        }
        let exits = rows(&state["exits"]);

        if !ready {
            ui.label(l("Вы подключаетесь к первому серверу, а сайты видят IP второго.",
                       "A cascade links two VPN servers. You connect to the first, and sites see the IP of the second."));
            ui.colored_label(muted(), l("Пример маршрута", "Example path"));
            diagram(
                ui,
                l("Ваш компьютер", "Your computer"),
                &self.host,
                l("Второй сервер", "Second server"),
                0,
            );
        } else if self.section == 3 {
            let trace = state["trace"]["client"] == self.client_id
                && state["trace"]["address"] == self.address.trim();
            let path = if trace {
                &state["trace"]["effective"]
            } else {
                device.map_or(&state["effective"], |c| &c["effective"])
            };
            let out = if path == "direct" {
                &self.host
            } else if path == "block" {
                l("Нет доступа", "Blocked")
            } else {
                exit_address(exits, s(path)).unwrap_or_else(|| label(&paths, s(path)))
            };

            diagram(ui, device.map_or("", |c| s(&c["name"])), &self.host, out, 0);
            if path == "block" && !trace {
                ui.colored_label(
                    error_color(),
                    l(
                        "Выход заблокирован. Исключения могут разрешать отдельные адреса.",
                        "Internet blocked. Exceptions may allow specific destinations.",
                    ),
                );
            }
        }
        if !ready {
            if state["installed"] == false && !self.failed {
                ui.label(l(
                    "Для настройки второго сервера установите AWG-Router на первый.",
                    "AWG-Router is not installed on the entry server.",
                ));
                right_actions(ui, |ui| {
                    if compact_pill(
                        ui,
                        l("Установить AWG-Router", "Install AWG-Router"),
                        218.,
                        true,
                    )
                    .clicked()
                    {
                        action = Some(
                            json!({"op":"install","summary":l("Установить AWG-Router 1.26.0? Контейнер получит полные права на сервере и доступ к Docker. Панель будет доступна только через SSH.","Install AWG-Router 1.26.0? The privileged container gets Docker and host access. Panel access is SSH only.")}),
                        );
                    }
                });
            } else if !self.failed {
                ui.colored_label(
                    muted(),
                    l(
                        "Нажмите кнопку обновления для проверки через SSH.",
                        "Check the entry server over SSH to load routes.",
                    ),
                );
            }
        } else {
            if self.section == 1 {
                action_row(ui, |ui| {
                    ui.label(
                        RichText::new(l("Серверы выхода", "Exit servers"))
                            .size(16.)
                            .strong(),
                    );
                    badge(ui, &exits.len().to_string(), false);
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if !servers.is_empty()
                            && compact_pill(
                                ui,
                                if self.add_exit {
                                    l("Отмена", "Cancel")
                                } else {
                                    l("+ Добавить", "+ Add")
                                },
                                126.,
                                false,
                            )
                            .clicked()
                        {
                            self.add_exit = !self.add_exit;
                        }
                    });
                });
                if self.add_exit || (servers.is_empty() && exits.is_empty()) {
                    if servers.is_empty() && exits.is_empty() {
                        ui.colored_label(
                        muted(),
                        l(
                            "Создайте ещё один профиль AWG с доступом по SSH. Он появится здесь.",
                            "Add another SSH-managed AWG profile for the exit.",
                        ),
                    );
                    } else if !servers.is_empty() {
                        field_label(ui, l("Профиль AWG", "AWG profile"));
                        self.exit = self.exit.min(servers.len() - 1);
                        dropdown::list_picker(
                            ui,
                            "cascade-exit",
                            &servers.iter().map(|x| x.0.clone()).collect::<Vec<_>>(),
                            &mut self.exit,
                        );
                        right_actions(ui, |ui| {
                            if compact_pill(ui, l("Добавить сервер", "Add server"), 172., true)
                                .clicked()
                            {
                                let name = &servers[self.exit].0;
                                action = Some(
                                    json!({"op":"add","name":name,"summary":format!("{} {}. {}",l("Создать отдельного пользователя AWG на","Create a dedicated AWG peer on"),name,l("Ключ будет передан входному серверу. Основной маршрут не изменится.","The entry receives its key. The default route stays unchanged."))}),
                                );
                            }
                        });
                    }
                } else if exits.is_empty() {
                    field_label(
                        ui,
                        l(
                            "Добавьте выход, чтобы назначить его устройствам.",
                            "Add an exit to assign it to devices.",
                        ),
                    );
                }
                if exits.len() > 5 {
                    text_input(
                        ui,
                        egui::TextEdit::singleline(&mut self.exit_search)
                            .hint_text(l("Название или IP", "Name or IP")),
                    );
                } else {
                    self.exit_search.clear();
                }
                let query = self.exit_search.trim().to_lowercase();
                let mut found = false;
                pools::reserve_scroll(ui);
                ui.spacing_mut().item_spacing.y = 8.;
                egui::ScrollArea::vertical().id_salt(("exit-list",&query)).max_height((ui.ctx().screen_rect().height()*0.58).clamp(260.,600.)).auto_shrink([false,true]).show(ui,|ui|{
                for u in exits.iter().filter(|e| matches_exit(e, &query)) {
                    found = true;
                    let id = s(&u["id"]);
                    ui.push_id(id,|ui|{
                    surface(rail(),12,10).show(ui,|ui|{
                        ui.set_min_width(ui.available_width());
                        let (signal,text)=match s(&u["status"]){
                            "up"=>(Signal::Online,l("Доступен","Online")),
                            "connecting"=>(Signal::Pending,l("Подключение","Connecting")),
                            "disabled"=>(Signal::Offline,l("Выключен","Disabled")),
                            "down"|"failed"=>(Signal::Failed,l("Недоступен","Offline")),
                            _=>(Signal::Offline,l("Нет данных","Unknown")),
                        };
                        let probe=&state["probe"];
                        let checked=probe["id"]==id;
                        let latency=if checked && probe["ok"]==true {
                            probe["latency_ms"].as_f64().map(|ms|format!("{ms:.0} {}",l("мс","ms")))
                        }else{None};
                        action_row(ui, |ui| {
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if exit_action(ui,"Удалить",true).clicked(){
                                    action=Some(json!({"op":"remove","id":id,"summary":format!("{} «{}»? {}",l("Убрать сервер","Remove server"),s(&u["name"]),l("Пользователь AWG останется на сервере.","The AWG peer will remain on the server."))}));
                                }
                                if exit_action(ui,"Настройки",false).clicked(){
                                    self.exit_editor = Some(exits::Editor::new(u));
                                }
                                if exit_action(ui,"Проверить",false).clicked(){action=Some(json!({"op":"probe","id":id}));}
                                let show_status=ui.available_width()>276.; if show_status{status_light(ui,signal,text);}
                                let width=ui.available_width();
                                ui.allocate_ui_with_layout(vec2(width,36.),Layout::top_down(Align::Min),|ui|{
                                    ui.spacing_mut().item_spacing.y=2.;
                                    let title=s(&u["name"]);
                                    let endpoint=s(&u["endpoint"]);
                                    let short=title.split_once(" · ").filter(|(_,ip)|endpoint.starts_with(ip)).map_or(title,|(n,_)|n);
                                    ui.add(egui::Label::new(RichText::new(short).strong()).truncate()).on_hover_text(title);
                                    let mut info=if !show_status{format!("{text} · {endpoint}")}else{endpoint.into()};
                                    if let Some(ms)=&latency {info.push_str(" · ");info.push_str(ms);}
                                    ui.add(egui::Label::new(RichText::new(&info).size(12.).color(muted())).truncate()).on_hover_text(info);
                                });
                            });
                        });
                        if u["participating"]==true{ui.colored_label(mint(),l("В балансировке","In balancing pool"));}
                        if checked {
                            if probe["ok"]!=true {
                                ui.colored_label(error_color(),l("Нет ответа","No response"));
                            }else if let Some(detail)=probe_detail(exits,id,probe) {
                                ui.colored_label(mint(),detail);
                            }
                        }

                    });
                });
                }
                });
                if !found && !query.is_empty() {
                    field_label(ui, l("Ничего не найдено", "No matches"));
                }
            }
            if self.section == 3 {
                field(
                    ui,
                    l("Домен или IP", "Domain or IP"),
                    &mut self.address,
                    "example.org",
                    false,
                );
                if let Some(address) = state["trace"]["address"]
                    .as_str()
                    .filter(|_| state["trace"]["client"] == self.client_id)
                {
                    if self.address.trim() == address {
                        let path = s(&state["trace"]["effective"]);
                        let out = match path {
                            "direct" => self.host.as_str(),
                            "block" => l("Заблокировано", "Blocked"),
                            _ => exit_address(exits, path).unwrap_or_else(|| label(&paths, path)),
                        };
                        action_row(ui, |ui| {
                            let blocked = path == "block";
                            status_light(
                                ui,
                                if blocked {
                                    Signal::Failed
                                } else {
                                    Signal::Online
                                },
                                if blocked {
                                    l("Заблокировано", "Blocked")
                                } else {
                                    l("Выход", "Exit")
                                },
                            );
                            if !blocked {
                                ui.add(egui::Label::new(out).truncate()).on_hover_text(out);
                            }
                        });
                    }
                }
                right_actions(ui, |ui| {
                    if ui
                        .add_enabled_ui(!self.address.trim().is_empty(), |ui| {
                            compact_pill(ui, l("Проверить путь", "Trace route"), 168., true)
                        })
                        .inner
                        .clicked()
                    {
                        action = Some(
                            json!({"op":"trace","address":self.address.trim(),"client":self.client_id}),
                        );
                    }
                });
            }
        }
        action
    }
}

#[cfg(test)]
mod tests;
