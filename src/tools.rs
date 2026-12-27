use super::*;
#[cfg(windows)]
#[path = "zapret_editor.rs"]
mod editor;
#[cfg(windows)]
use crate::diagnostics::launch;

use crate::diagnostics::{check, reach, urls, Report, SiteReport};
#[cfg(windows)]
use crate::tunnel::system_program;
#[cfg(windows)]
use serde::Deserialize;
use std::net::IpAddr;
#[cfg(windows)]
use std::process::{Command, Stdio};

fn lang(ru: &'static str, en: &'static str) -> &'static str {
    if ENGLISH.get() {
        en
    } else {
        ru
    }
}
#[cfg(windows)]
fn dir() -> std::path::PathBuf {
    std::env::current_exe()
        .expect("Client executable")
        .parent()
        .expect("Client directory")
        .to_owned()
}
#[cfg(windows)]
#[derive(Default, Deserialize)]
struct Setup {
    #[serde(default)]
    path: String,
    #[serde(default)]
    edits: Vec<editor::Rule>,
    names: Vec<String>,
    version: String,
    index: usize,
    auto: u8,
    game: u8,
}
#[cfg(windows)]
#[derive(Deserialize)]
struct ControlSample {
    discord: u32,
    youtube: u32,
    discord_error: String,
    youtube_error: String,
}
#[cfg(windows)]
#[derive(Deserialize)]
struct Score {
    before: Option<ControlSample>,
    after: Option<ControlSample>,
    name: String,
    discord: u32,
    youtube: u32,
    #[serde(default)]
    discord_error: String,
    #[serde(default)]
    youtube_error: String,
}
#[cfg(windows)]
fn controls(scores: &[Score]) -> Option<(&ControlSample, &ControlSample)> {
    let first = scores.first()?;
    Some((first.before.as_ref()?, first.after.as_ref()?))
}
#[cfg(windows)]
fn best(scores: &[Score]) -> Option<&Score> {
    let (a, b) = controls(scores)?;
    let d = a.discord == 0 && b.discord == 0;
    let y = a.youtube == 0 && b.youtube == 0;
    scores
        .iter()
        .filter(|s| {
            let gain = (d && s.discord > 0) || (y && s.youtube > 0);
            let lost = (!d && s.discord == 0) || (!y && s.youtube == 0);
            gain && !lost
        })
        .min_by_key(|s| {
            (
                s.discord == 0 || s.youtube == 0,
                if d { u64::from(s.discord) } else { 0 } + if y { u64::from(s.youtube) } else { 0 },
            )
        })
}
#[cfg(windows)]
fn outcome(ms: u32, reason: &str) -> String {
    if ms > 0 {
        return format!("{} {}", ms, tr("мс"));
    }
    match reason {
        "curl 6" => lang("Ошибка DNS", "DNS error"),
        "curl 7" => lang("Нет соединения", "Connect failed"),
        "curl 28" => lang("Тайм-аут", "Timed out"),
        "curl 35" => lang("Ошибка TLS", "TLS error"),
        "curl 60" => lang("Сертификат", "Certificate error"),
        "curl 56" => lang("Сбой приёма", "Receive error"),
        "curl 52" => lang("Пустой ответ", "Empty reply"),
        "engine" => lang("Сбой Zapret", "Zapret stopped"),
        "" | "unknown" => lang("Нет данных", "No details"),
        other => other,
    }
    .to_owned()
}
#[cfg(windows)]
fn zapret_dir() -> std::path::PathBuf {
    // The Windows helper only accepts changes from the installed application directory.
    #[cfg(debug_assertions)]
    if let Some(installed) = crate::resources::installed_dir() {
        if installed.join("tools-zapret.ps1").is_file() {
            return installed;
        }
    }
    dir()
}

#[cfg(windows)]
fn load<T: serde::de::DeserializeOwned + Default>(name: &str) -> T {
    std::fs::read(zapret_dir().join("Flowseal").join(name))
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default()
}
#[derive(Default)]
pub(super) struct Tools {
    pub page: u8,
    open: bool,
    #[cfg(windows)]
    confirm_remove: bool,
    #[cfg(windows)]
    finished: bool,
    #[cfg(windows)]
    ticket: String,
    #[cfg(windows)]
    zap_time: Option<Instant>,
    check_time: Option<Instant>,
    counts: std::sync::Arc<std::sync::Mutex<(usize, usize)>>,
    #[cfg(windows)]
    setup: Setup,
    #[cfg(windows)]
    editor: Option<editor::Editor>,
    #[cfg(windows)]
    scores: Vec<Score>,
    #[cfg(windows)]
    running: bool,
    #[cfg(windows)]
    latest: String,
    #[cfg(windows)]
    zap: Option<JoinHandle<Result<(bool, String), String>>>,
    #[cfg(windows)]
    task: String,
    #[cfg(windows)]
    last: Option<Instant>,
    mode: usize,
    sites: String,
    manual: bool,
    remote: bool,
    admin: usize,
    ip: String,
    port: String,
    worker: Option<JoinHandle<Result<Report, String>>>,
    result: Option<SiteReport>,
}
#[cfg(windows)]
fn zap_command() -> Result<Command, String> {
    let mut cmd = launch(system_program(r"WindowsPowerShell\v1.0\powershell.exe")?);
    cmd.args([
        "-NoProfile",
        "-NonInteractive",
        "-ExecutionPolicy",
        "Bypass",
        "-File",
    ])
    .arg(zapret_dir().join("tools-zapret.ps1"));
    Ok(cmd)
}
fn progress(ui: &mut Ui, label: &str, percent: Option<usize>, since: Option<Instant>) {
    let elapsed = since.map_or(0, |t| t.elapsed().as_secs());
    ui.add_space(10.);
    ui.horizontal_wrapped(|ui| {
        crate::ui::activity(ui);
        ui.strong(label);
        if let Some(n) = percent {
            ui.colored_label(accent(), format!("{n}%"));
        }
        ui.label(
            RichText::new(format!("·  {:02}:{:02}", elapsed / 60, elapsed % 60)).color(muted()),
        );
    });
    if let Some(n) = percent {
        ui.add_space(4.);
        let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 6.), egui::Sense::hover());
        ui.painter().rect_filled(r, 3, border());
        if n > 0 {
            let fraction = n.min(100) as f32 / 100.;
            let shown = if motion_enabled(ui.ctx()) {
                ui.ctx()
                    .animate_value_with_time(ui.id().with(("check", since)), fraction, 0.14)
                    .min(fraction)
            } else {
                fraction
            };
            ui.painter().rect_filled(
                egui::Rect::from_min_size(r.min, vec2(r.width() * shown, 6.)),
                3,
                accent(),
            );
        }
    }
}
#[cfg(windows)]
fn step(ticket: &str) -> serde_json::Value {
    let v: serde_json::Value = load("progress.json");
    if v["ticket"] == ticket {
        v
    } else {
        serde_json::Value::Null
    }
}
#[cfg(windows)]
fn run_zap(
    task: &str,
    index: usize,
    auto: u8,
    game: u8,
    ticket: String,
    request: Option<Vec<u8>>,
) -> Result<(bool, String), String> {
    let _draft = request
        .map(|bytes| editor::stage(&ticket, &bytes))
        .transpose()?;
    let mut latest = String::new();
    if task == "Check" {
        let out = launch(system_program("curl.exe")?)
            .args([
                "-q",
                "--silent",
                "--fail",
                "--max-time",
                "18",
                "https://api.github.com/repos/Flowseal/zapret-discord-youtube/releases/latest",
            ])
            .output()
            .map_err(|e| e.to_string())?;
        let data: serde_json::Value =
            serde_json::from_slice(&out.stdout).map_err(|_| "GitHub API")?;
        latest = data["tag_name"].as_str().ok_or("GitHub API")?.to_owned();
    } else if task != "State" {
        let status = zap_command()?
            .args([
                "-Action",
                "Elevate",
                "-Task",
                task,
                "-Ticket",
                &ticket,
                "-Index",
                &index.to_string(),
                "-Auto",
                &auto.to_string(),
                "-Game",
                &game.to_string(),
            ])
            .stdout(Stdio::null())
            .status()
            .map_err(|e| e.to_string())?;
        if !status.success() {
            return Err(match status.code() {
                Some(6) => "Zapret already running outside SSH Tunnel.",
                Some(7) => "Stop Zapret before updating.",
                Some(9) => "Zapret is busy.",
                Some(1223) => "UAC cancelled.",
                Some(11) => "Failed to request elevation.",
                Some(12) => "Invalid installation directory.",
                _ => {
                    return Err(format!(
                        "Zapret · {} · {}",
                        status,
                        step(&ticket)["message"].as_str().unwrap_or("PowerShell")
                    ))
                }
            }
            .into());
        }
    }
    let status = zap_command()?
        .args(["-Action", "State"])
        .stdout(Stdio::null())
        .status()
        .map_err(|e| e.to_string())?;
    Ok((status.success(), latest))
}

impl Tools {
    pub fn sidebar(&mut self, ui: &mut Ui, motion: bool) {
        let w = ui.available_width();
        let (r, response, hover) = control(ui, vec2(w, 40.), tr("Другое"));
        ui.painter().rect_filled(
            r,
            9,
            mix(
                if matches!(self.page, 1 | 2) {
                    row()
                } else {
                    rail()
                },
                hover_color(),
                hover,
            ),
        );
        ui.painter().text(
            r.left_center() + vec2(32., 0.),
            Align2::LEFT_CENTER,
            tr("Другое"),
            FontId::proportional(14.),
            text_color(),
        );
        #[cfg(windows)]
        if self.running {
            ui.painter()
                .circle_filled(r.right_center() - vec2(14., 0.), 3.5, mint());
        }
        if response.clicked() {
            self.open = !self.open
        }
        let items = [
            #[cfg(windows)]
            (1, "Zapret"),
            (2, "RKN Block Checker"),
        ];
        let height = items.len() as f32 * (36. + ui.spacing().item_spacing.y);
        if let Some(mut body) = sidebar_body(ui, &response, self.open, motion, height, accent()) {
            let ui = &mut body;
            for (id, label) in items {
                let (mut r, response, hover) = control(ui, vec2(w, 36.), label);
                r.min.x += 12.;
                ui.painter().rect_filled(
                    r,
                    8,
                    mix(
                        if self.page == id {
                            hover_color()
                        } else {
                            rail()
                        },
                        row(),
                        hover,
                    ),
                );
                if response.clicked() {
                    self.page = id
                }
                let active = self.page == id;
                let t = if motion {
                    ui.ctx().animate_bool_with_time(
                        response.id.with("fill"),
                        active,
                        SELECTION_SECONDS as f32,
                    )
                } else {
                    u8::from(active) as f32
                };
                let fill = t * t * (3. - 2. * t);
                let color = mix(muted(), accent(), fill);
                icons::paint(ui, r.left_center() + vec2(19., 0.), label, color, fill);
                ui.painter().text(
                    r.left_center() + vec2(36., 0.),
                    Align2::LEFT_CENTER,
                    label,
                    FontId::proportional(13.),
                    color,
                );
            }
        }
    }
    #[cfg(windows)]
    fn begin(&mut self, task: &str) {
        if self.zap.is_some() {
            return;
        }
        let (index, auto, game) = (self.setup.index, self.setup.auto, self.setup.game);
        self.task = task.to_owned();
        self.zap_time = Some(Instant::now());
        self.ticket = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_micros()
            .to_string();
        let ticket = self.ticket.clone();
        if task == "Test" {
            self.finished = false;
            self.scores.clear();
        }
        if task != "State" {
            self.confirm_remove = false;
        }
        let task = self.task.clone();
        let request = if task == "Edit" {
            self.editor.as_ref().and_then(|e| e.request().ok())
        } else {
            None
        };
        self.zap = Some(thread::spawn(move || {
            run_zap(&task, index, auto, game, ticket, request)
        }));
    }
    pub fn poll(&mut self, ctx: &egui::Context, client: &mut Client) {
        if self.worker.as_ref().is_some_and(|t| t.is_finished()) {
            match self
                .worker
                .take()
                .unwrap()
                .join()
                .unwrap_or_else(|_| Err("RKN Block Checker".into()))
            {
                Err(e) => client.report(Err(e), None),
                Ok(Report::Port {
                    source,
                    latency_ms: Some(ms),
                }) => client.report(
                    Ok(()),
                    Some(&format!(
                        "{} · {} · {ms} {}",
                        source,
                        lang("Порт доступен", "Port reachable"),
                        tr("мс")
                    )),
                ),
                Ok(Report::Port {
                    source,
                    latency_ms: None,
                }) => client.report(
                    Err(format!(
                        "{} · {}",
                        source,
                        lang("Соединение не установлено", "Connection failed")
                    )),
                    None,
                ),
                Ok(Report::Sites(r)) => {
                    client.report(
                        Ok(()),
                        Some(lang("Проверка сайтов завершена.", "Site checks completed.")),
                    );
                    self.result = Some(r);
                }
            }
        }
        #[cfg(target_os = "macos")]
        if self.worker.is_some() {
            ctx.request_repaint_after(Duration::from_millis(130));
        }
        #[cfg(windows)]
        {
            if self.zap.as_ref().is_some_and(|t| t.is_finished()) {
                let result = self
                    .zap
                    .take()
                    .unwrap()
                    .join()
                    .unwrap_or_else(|_| Err("Zapret".into()));
                self.setup = load("state.json");
                match result {
                    Ok((run, version)) => {
                        self.running = run;
                        if !version.is_empty() {
                            self.latest = version
                        }
                        if matches!(self.task.as_str(), "Fetch" | "Purge" | "Edit") {
                            self.editor = None;
                            self.finished = false;
                            self.scores.clear();
                        }
                        if self.task == "Fetch" {
                            self.latest = self.setup.version.clone();
                        }
                        if self.task == "Test" {
                            self.scores = load("tests.json");
                            self.finished = !self.scores.is_empty()
                                && self.scores.len() == self.setup.names.len();
                        }
                        let notice = match self.task.as_str() {
                            "Start" => Some(lang("Zapret запущен.", "Zapret started.")),
                            "Stop" => Some(lang("Zapret остановлен.", "Zapret stopped.")),
                            "Apply" | "Edit" => Some(lang(
                                "Настройки Zapret сохранены.",
                                "Zapret settings saved.",
                            )),
                            "Fetch" => Some(lang("Zapret установлен.", "Zapret installed.")),
                            "Purge" => Some(lang("Zapret удалён.", "Zapret removed.")),
                            "Test" if self.finished => Some(lang(
                                "Проверка стратегий завершена.",
                                "Strategy tests completed.",
                            )),
                            "Test" => {
                                client.report(
                                    Err(lang(
                                        "Неполный отчёт проверки.",
                                        "Incomplete test report.",
                                    )
                                    .into()),
                                    None,
                                );
                                None
                            }
                            "Check" if self.latest == self.setup.version => Some(lang(
                                "Zapret обновлён до последней версии.",
                                "Zapret is up to date.",
                            )),
                            "Check" => {
                                client.report(
                                    Ok(()),
                                    Some(&format!(
                                        "{} · {}",
                                        lang("Доступна версия Zapret", "Available Zapret version"),
                                        self.latest
                                    )),
                                );
                                None
                            }
                            _ => None,
                        };
                        client.report(Ok(()), notice);
                    }
                    Err(e) => client.report(Err(e), None),
                }

                self.last = Some(Instant::now());
            }
            if self.zap.is_some() || self.worker.is_some() {
                ctx.request_repaint_after(Duration::from_millis(130));
                if self.task == "Test"
                    && self.zap.is_some()
                    && self
                        .last
                        .is_none_or(|t| t.elapsed() > Duration::from_millis(500))
                {
                    if !step(&self.ticket).is_null() {
                        self.scores = load("tests.json");
                    }
                    self.last = Some(Instant::now());
                }
            }
            if self.page == 1
                && self.editor.is_none()
                && self
                    .last
                    .is_none_or(|t| t.elapsed() > Duration::from_secs(30))
                && self.zap.is_none()
            {
                self.setup = load("state.json");
                if self.last.is_none() && !self.setup.names.is_empty() {
                    self.scores = load("tests.json");
                    self.finished = self.scores.len() == self.setup.names.len()
                        && self
                            .scores
                            .iter()
                            .zip(&self.setup.names)
                            .all(|(s, n)| s.name == *n);
                    if !self.finished {
                        self.scores.clear();
                    }
                }
                self.last = Some(Instant::now());
                if !self.setup.names.is_empty() {
                    self.begin("State")
                }
            }
        }
    }
    pub fn paint(&mut self, ui: &mut Ui, client: &Client) {
        #[cfg(windows)]
        if self.page == 1 {
            self.zapret(ui);
            return;
        }
        self.checker(ui, client)
    }
    #[cfg(windows)]
    fn zapret(&mut self, ui: &mut Ui) {
        let busy = self.zap.is_some();
        if let Some(editor) = &mut self.editor {
            match ui.add_enabled_ui(!busy, |ui| editor.show(ui)).inner {
                Some(true) => self.begin("Edit"),
                Some(false) => self.editor = None,
                None => {}
            }
            if busy { ui.spinner(); }
            return;
        }
        let checking = busy && self.task == "Check";
        let installed = !self.setup.names.is_empty();
        let mut action = None;
        let wide = ui.available_width() >= 530.;
        ui.spacing_mut().item_spacing.y = 16.;
        ui.horizontal(|ui| {
            let (icon, _) = ui.allocate_exact_size(vec2(42., 42.), Sense::hover());
            ui.painter().rect_filled(icon, 12, accent_fill());
            paint_action_icon(ui, icon.center(), "Zapret", Color32::from_rgb(30, 50, 11));
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 2.;
                ui.horizontal(|ui|{
                    ui.label(RichText::new("Zapret").size(21.).strong());
                    info_tip(ui,lang("Zapret работает отдельно от VPN. Для изменений нужны права администратора (WinDivert).","Zapret runs independently of the VPN. Changes require administrator rights (WinDivert)."));
                });
                ui.label(RichText::new("Discord · YouTube").size(13.).color(muted()));
            });
            if installed {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui.add_enabled_ui(!busy, |ui| tunnel_switch(ui, self.running,false)).inner.clicked() {
                        action = Some(if self.running { "Stop" } else { "Start" });
                    }
                    status_light(ui,if self.running {Signal::Online}else{Signal::Offline},
                        if self.running { lang("Включён", "On") } else { lang("Выключен", "Off") });
                });
            }
        });
        surface(rail(), 14, 16).show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 8.;
            if installed {
                ui.strong(lang("Стратегия", "Strategy"));
                self.setup.index = self.setup.index.min(self.setup.names.len() - 1);
                let prev = self.setup.index;
                ui.add_enabled_ui(!busy, |ui| {
                    dropdown::list_picker(
                        ui,
                        "zapret-strategies",
                        &self.setup.names,
                        &mut self.setup.index,
                    )
                });
                if prev != self.setup.index && !busy {
                    action = Some("Apply");
                }
                ui.add_enabled_ui(!busy && action.is_none(), |ui| {
                    ui.horizontal_wrapped(|ui| {
                        for (domains, label, width) in [
                            (false, lang("Изменить стратегию", "Edit strategy"), 197.),
                            (true, lang("Мои домены", "My domains"), 145.),
                        ] {
                            if form_action(ui, label, width, false).clicked() {
                                self.editor = Some(editor::Editor::open(&self.setup, domains));
                            }
                        }
                    });
                });
                ui.add_enabled_ui(!busy, |ui| {
                    ui.spacing_mut().interact_size.y = 38.;
                    for (value, label) in [
                        (
                            &mut self.setup.auto,
                            lang("Запускать вместе с Windows", "Start with Windows"),
                        ),
                        (&mut self.setup.game, lang("Игровой режим", "Game mode")),
                    ] {
                        ui.horizontal(|ui| {
                            ui.label(label);
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                let mut on = *value == 1;
                                if setting_switch(ui, label, &mut on) {
                                    *value = if on { 1 } else { 0 };
                                    action = Some("Apply");
                                }
                            });
                        });
                    }
                });
            } else {
                ui.label(
                    RichText::new(lang("Zapret не установлен", "Zapret is not installed"))
                        .size(17.)
                        .strong(),
                );
                ui.add_space(2.);
                crate::ui::right_actions(ui, |ui| {
                    if ui
                        .add_enabled_ui(!busy, |ui| {
                            compact_pill(ui, "Установить Zapret", 178., true)
                        })
                        .inner
                        .clicked()
                    {
                        action = Some("Fetch");
                    }
                });
            }
            ui.add_space(4.);
            divider(ui);
            ui.add_space(4.);
            ui.spacing_mut().interact_size.y = 36.;
            ui.horizontal(|ui| {
                let version = if installed {
                    format!("Flowseal {}", self.setup.version)
                } else {
                    "Flowseal".into()
                };
                ui.label(RichText::new(version).color(muted()).size(13.));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if checking {
                        let elapsed = self.zap_time.map_or(0, |t| t.elapsed().as_secs());
                        let label = format!(
                            "{}  ·  {:02}:{:02}",
                            lang("Проверяем обновления…", "Checking for updates…"),
                            elapsed / 60,
                            elapsed % 60
                        );
                        if wide {
                            busy_action(ui, 246., &label);
                        } else {
                            let (rect, response) =
                                ui.allocate_exact_size(vec2(36., 36.), Sense::hover());
                            ui.painter().rect_filled(rect, 9, row());
                            activity_icon(ui, rect.center());
                            response.on_hover_text(label);
                        }
                        return;
                    }
                    let check = ui
                        .add_enabled_ui(!busy, |ui| {
                            if wide {
                                compact_pill(ui, "Проверить обновления Zapret", 246., false)
                            } else {
                                let (rect, response) =
                                    toolbar_button(ui, "Проверить обновления Zapret");
                                paint_action_icon(
                                    ui,
                                    rect.center(),
                                    "Проверить обновления",
                                    text_color(),
                                );
                                response
                            }
                        })
                        .inner;
                    if check.clicked() {
                        action = Some("Check");
                    }
                });
            });
            if installed && !self.latest.is_empty() && self.latest != self.setup.version {
                crate::ui::right_actions(ui, |ui| {
                    let label = format!("{} {}", lang("Обновить до", "Update to"), self.latest);
                    if ui
                        .add_enabled_ui(!busy && !self.running, |ui| {
                            compact_pill(ui, &label, 180., true)
                        })
                        .inner
                        .on_disabled_hover_text(lang(
                            "Отключите Zapret для обновления",
                            "Turn off Zapret to update",
                        ))
                        .clicked()
                    {
                        action = Some("Fetch");
                    }
                });
            }
        });

        if busy && !checking && self.task != "State" {
            let info = step(&self.ticket);
            let pct = info["percent"].as_u64().unwrap_or(0).min(100) as usize;
            match self.task.as_str() {
                "Fetch" => {
                    let label = match pct {
                        0 => lang(
                            "Ожидание прав администратора",
                            "Waiting for administrator approval",
                        ),
                        5 => lang("Подготовка", "Preparing"),
                        10 => lang("Получение версии", "Getting release information"),
                        20 => lang("Загрузка с GitHub", "Downloading from GitHub"),
                        30 => lang("Загрузка через GitHub API", "Downloading via GitHub API"),
                        45 => lang("Проверка SHA-256", "Verifying SHA-256"),
                        60 => lang("Распаковка Zapret", "Extracting Zapret"),
                        80 => lang("Проверка стратегий", "Validating strategies"),
                        _ => lang("Завершение установки", "Finishing installation"),
                    };
                    progress(ui, label, Some(pct), self.zap_time);
                }
                "Test" => progress(
                    ui,
                    &format!(
                        "{}  {} / {}  ·  {}",
                        tr("Проверка"),
                        self.scores.len(),
                        self.setup.names.len(),
                        self.setup
                            .names
                            .get(self.scores.len())
                            .map(String::as_str)
                            .unwrap_or_else(|| lang("Итоговая проверка", "Final check"))
                    ),
                    Some(pct),
                    self.zap_time,
                ),
                _ => progress(ui, lang("Выполняется…", "Working…"), None, self.zap_time),
            }
        }
        if installed {
            surface(rail(),14,16).show(ui,|ui|{
                ui.set_min_width(ui.available_width());
                ui.spacing_mut().item_spacing.y = 8.;
                let previous_height = ui.spacing().interact_size.y;
                ui.spacing_mut().interact_size.y = 36.;
                ui.horizontal(|ui| {
                    ui.strong(lang("Проверка стратегий", "Strategy tests"));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui.add_enabled_ui(!busy, |ui| compact_pill(ui, "Проверить все", 136., false)).inner.clicked() {
                            action = Some("Test");
                        }
                    });
                });
                ui.spacing_mut().interact_size.y = previous_height;
                ui.label(RichText::new(lang("После проверки вернётся текущая стратегия.","Your current strategy will be restored after the test.")).color(muted()).size(13.));
                let winner=if self.finished{best(&self.scores)}else{None};
                if self.finished{
                    ui.add_space(10.);
                    surface(card(),12,12).show(ui,|ui|{
                        ui.set_min_width(ui.available_width());
                        crate::ui::count_heading(ui, lang("Проверка завершена","Test complete"), self.scores.len());
                        if let Some((a,b))=controls(&self.scores){
                            {ui.label(lang("Без Zapret · HTTPS до / после","Without Zapret · HTTPS before / after"));}
                            for (name,x,y,ex,ey) in [("Discord",a.discord,b.discord,&a.discord_error,&b.discord_error),("YouTube",a.youtube,b.youtube,&a.youtube_error,&b.youtube_error)]{
                                ui.label(format!("{name} · {} / {}",outcome(x,ex),outcome(y,ey)));
                            }
                        }
                        if let Some(top)=winner{
                            ui.colored_label(accent(),format!("{} · {}",lang("Лучшая стратегия","Best strategy"),top.name));
                            ui.horizontal_wrapped(|ui|{
                                for (label,ms,reason) in [("Discord",top.discord,&top.discord_error),("YouTube",top.youtube,&top.youtube_error)]{
                                    ui.colored_label(if ms>0{mint()}else{error_color()},format!("{label} · {}",outcome(ms,reason)));
                                }
                            });
                            {ui.label(RichText::new(lang("Учитываем адреса, которые не отвечали в обеих контрольных проверках.","Only endpoints that failed both controls count as gains.")).size(12.).color(muted()));}
                            if let Some(i)=self.setup.names.iter().position(|v|v==&top.name){
                                if self.setup.index==i{ui.label(lang("Уже выбрана","Already selected"));}
                                else if right_actions(ui, |ui|ui.add_enabled_ui(!busy,|ui|form_action(ui,lang("Применить лучшую","Apply best"),184.,true)).inner.clicked()).inner{
                                    self.setup.index=i;action=Some("Apply");
                                }
                            }
                        }else{
                            ui.label(match controls(&self.scores){
                                None=>lang("Нет контрольных замеров. Повторите проверку для сравнения.","No controls available. Run again to compare."),
                                Some((a,b)) if [a.discord,a.youtube,b.discord,b.youtube].iter().all(|v|*v>0)=>
                                    lang("Zapret не нужен для доступа к проверенным адресам Discord и YouTube. Возможно, у вас включён VPN.","You don’t need Zapret to reach the tested Discord and YouTube endpoints. A VPN may be active."),
                                Some((a,b)) if (a.discord>0)!=(b.discord>0)||(a.youtube>0)!=(b.youtube>0)=>
                                    lang("Контрольные результаты различаются. Вывод ненадёжен.","Control results changed. Comparison inconclusive."),
                                _=>lang("Устойчивого улучшения доступности не выявлено.","No consistent gain detected.")
                            });
                        }
                        if self.scores.iter().any(|s|(s.discord==0 && s.discord_error.is_empty()) || (s.youtube==0 && s.youtube_error.is_empty())){
                            ui.label(lang("В старом отчёте нет причин ошибок. Повторите проверку для уточнения.","Older results lack error details. Run the tests again."));
                        }
                    });
                }
                if !self.scores.is_empty(){
                    ui.add_space(8.);
                    if let Some(i)=strategy_table(ui,&self.scores,&self.setup,busy){
                        self.setup.index=i;
                        action=Some("Apply");
                    }
                }
            });
        }
        if installed {
            ui.add_enabled_ui(!busy, |ui| {
                if self.confirm_remove {
                    ui.label(lang(
                        "Остановить Zapret и удалить службу, стратегии, настройки и результаты? Архив останется для переустановки.",
                        "Stop Zapret and remove its service, strategies, settings and results? The installer archive will be kept."
                    ));
                }
                crate::ui::right_actions(ui, |ui| {
                    let label = if self.confirm_remove {
                        lang("Подтвердить удаление", "Confirm removal")
                    } else {
                        lang("Удалить Zapret", "Remove Zapret")
                    };
                    if danger_action(ui, label, if self.confirm_remove { 194. } else { 150. }).clicked() {
                        if self.confirm_remove { action = Some("Purge"); } else { self.confirm_remove = true; }
                    }
                    if self.confirm_remove && form_action(ui, tr("Отмена"), 108., false).clicked() {
                        self.confirm_remove = false;
                    }
                });
            });
        }
        if let Some(task) = action {
            self.begin(task)
        }
    }
    fn checker(&mut self, ui: &mut Ui, client: &Client) {
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 2.;
            ui.label(RichText::new("RKN Block Checker").size(21.).strong())
                .on_hover_text("MayersScott · 0.6.0");
        });
        ui.add_space(8.);
        let busy = self.worker.is_some();
        let admins = client
            .profiles
            .all()
            .filter(|p| p.manages_server())
            .collect::<Vec<_>>();
        let mut start = false;
        ui.add_enabled_ui(!busy,|ui|{
            if let Some(m)=selection_group(ui,"tools-mode",self.mode,&[(0,lang("Моя сеть","Network"),120.),(1,lang("Сайты","Sites"),100.),(2,lang("Сервер","Server"),115.)]){
                self.mode=m;self.result=None;
            }
            crate::ui::screen_strip(ui,"checker-mode",self.mode,true,|ui,preview|{
            if preview.is_some(){
                ui.add_space(8.);
                surface(rail(),14,16).show(ui,|ui|{
                    ui.set_min_width(ui.available_width());
                    ui.label(lang("Домены или URL без параметров, по одному на строку","Domains or URLs without queries, one per line"));
                    let mut sites=self.sites.as_str();
                    text_input(ui,egui::TextEdit::multiline(&mut sites).interactive(false).desired_rows(4).hint_text("youtube.com\ndiscord.com"));
                    crate::ui::right_actions(ui,|ui|{compact_pill(ui,lang("Проверить сайты","Check sites"),215.,true);});
                });
                return;
            }
            ui.add_space(8.);
            surface(rail(),14,16).show(ui,|ui|{
                ui.set_min_width(ui.available_width());
                let mut valid=true;
                match self.mode{
                    0=>{
                        ui.strong(lang("Проверка доступности сайтов","Website availability"));
                        ui.label(lang("VPN и Zapret могут повлиять на результат.","VPN and Zapret may affect results."));
                    },
                    1=>{
                        ui.label(lang("Домены или URL без параметров, по одному на строку","Domains or URLs without queries, one per line"));
                        if text_input(ui,egui::TextEdit::multiline(&mut self.sites).desired_rows(4).hint_text("youtube.com\ndiscord.com")).changed(){self.result=None}
                    },
                    _=>{
                        if admins.is_empty(){self.manual=true;}
                        if let Some(v)=selection_group(ui,"server-source",self.manual,&[(false,lang("Мои серверы","My servers"),150.),(true,lang("Ввести IP","Enter IP"),130.)]){
                            self.manual=v;self.result=None
                        }
                        ui.add_space(8.);
                        let old=(self.ip.clone(),self.port.clone());
                        if self.manual{
                            let width=ui.available_width();
                            let mut address=|ui:&mut Ui|form_field(ui,lang("IP-адрес сервера","Server IP address"),egui::TextEdit::singleline(&mut self.ip).hint_text("IPv4 / IPv6"));
                            let mut port=|ui:&mut Ui|form_field(ui,lang("Порт TCP","TCP port"),egui::TextEdit::singleline(&mut self.port).char_limit(5).hint_text("22"));
                            if width>345.{
                                ui.horizontal_top(|ui|{
                                    let w=width-120.-ui.spacing().item_spacing.x;
                                    ui.allocate_ui_with_layout(vec2(w,60.),Layout::top_down(Align::Min),&mut address);
                                    ui.allocate_ui_with_layout(vec2(120.,60.),Layout::top_down(Align::Min),&mut port);
                                });
                            }else{address(ui);port(ui);}
                            valid=self.ip.trim().parse::<IpAddr>().is_ok();
                        }else if admins.is_empty(){
                            ui.label(lang("Нет профилей SSH с правами root.","No root SSH profiles."));valid=false;
                        }else{
                            self.admin=self.admin.min(admins.len()-1);
                            let names:Vec<_>=admins.iter().map(|p|format!("{} · {}",p.name,p.connection.server)).collect();
                            let previous=self.admin;
                            dropdown::list_picker(ui,"admin-profile",&names,&mut self.admin);
                            if self.admin!=previous {self.result=None;}
                            if let Some(v)=selection_group(ui,"remote",self.remote,&[(false,lang("Доступность","Reachability"),154.),(true,lang("Сеть на сервере","Server network"),172.)]){
                                self.remote=v;self.result=None;
                            }
                        }
                        if !self.manual && self.remote{
                            ui.label(lang("На выбранном сервере через SSH временно запустится RKN Block Checker. Нужен Python 3.10+. Установка пакетов не требуется.","Runs RKN Block Checker temporarily over SSH. Requires Python 3.10+ on the server. No package installation."));
                        }else{
                            if !self.manual{
                                ui.add_space(6.);
                                ui.vertical(|ui|{
                                    ui.set_max_width(120.);
                                    form_field(ui,lang("Порт TCP","TCP port"),egui::TextEdit::singleline(&mut self.port).char_limit(5).hint_text("22"));
                                });
                            }
                            if old.0!=self.ip || old.1!=self.port{self.result=None;}
                            let invalid_port=!self.port.trim().is_empty() && self.port.trim().parse::<u16>().unwrap_or(0)==0;
                            let invalid_ip=self.manual && !self.ip.trim().is_empty() && !valid;
                            valid &= !invalid_port;
                            ui.add_space(4.);
                            if invalid_ip{ui.colored_label(error_color(),tr("Invalid IP"));}
                            else if invalid_port{ui.colored_label(error_color(),tr("Invalid port"));}

                        }
                    }
                }
                ui.add_space(8.);
                let label=match self.mode{
                    0=>lang("Проверить мою сеть","Check my network"),
                    1=>lang("Проверить сайты","Check sites"),
                    _ if self.remote&&!self.manual=>lang("Проверить по SSH","Check over SSH"),
                    _=>lang("Проверить доступность","Check availability")
                };
                crate::ui::right_actions(ui, |ui| {
                    start=ui.add_enabled_ui(valid,|ui|compact_pill(ui,label,215.,true)).inner.clicked();
                });
            });
            });
        });
        if start {
            let mode = self.mode;
            let sites = self.sites.clone();
            let port = self.port.trim().to_owned();
            let ip = self.ip.trim().to_owned();
            let server = if !self.manual && mode == 2 {
                admins.get(self.admin).copied().cloned()
            } else {
                None
            };
            let remote = self.remote && !self.manual;
            let local = lang("Текущая сеть", "Current network").to_owned();
            self.result = None;
            self.check_time = Some(Instant::now());
            self.counts = Default::default();
            let counts = self.counts.clone();
            self.worker = Some(thread::spawn(move || match mode {
                0 => check(local, vec![], None, counts),
                1 => check(local, urls(&sites)?, None, counts),
                _ if remote => {
                    let p = server.ok_or("SSH profile required")?;
                    check(format!("SSH · {}", p.name), vec![], Some(p), counts)
                }
                _ => {
                    let host = if let Some(p) = server {
                        p.connection.server
                    } else {
                        ip.parse::<IpAddr>().map_err(|_| "Invalid IP")?.to_string()
                    };
                    let n = if port.is_empty() {
                        22
                    } else {
                        port.parse::<u16>()
                            .ok()
                            .filter(|v| *v != 0)
                            .ok_or("Invalid port")?
                    };
                    reach(host, n)
                }
            }));
        }
        if self.worker.is_some() {
            let (n, total) = *self.counts.lock().unwrap();
            if total > 0 {
                progress(
                    ui,
                    &format!(
                        "{}  {n} / {total}",
                        lang("Проверено сайтов", "Sites checked")
                    ),
                    Some(n * 100 / total),
                    self.check_time,
                );
            } else {
                let label = if self.mode != 2 {
                    lang("Запуск проверки сайтов", "Preparing site checks")
                } else if self.remote && !self.manual {
                    lang("Диагностика сети по SSH", "Checking network over SSH")
                } else {
                    lang("Подключение к TCP-порту", "Connecting to TCP port")
                };
                progress(ui, label, None, self.check_time);
            }
        }
        if let Some(r) = &self.result {
            ui.add_space(8.);
            surface(rail(), 14, 14).show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                ui.strong(&r.source);
                let ok = r.rows.iter().filter(|v| v["verdict"] == "OK").count();
                let signs = r.rows.iter().any(|v| {
                    matches!(
                        v["verdict"].as_str(),
                        Some("DNS_BLOCK" | "TCP_RESET" | "TLS_BLOCK" | "HTTP_STUB")
                    )
                });
                let summary = if signs {
                    lang(
                        "Есть признаки ограничений",
                        "Possible restrictions detected",
                    )
                } else if ok == r.rows.len() {
                    lang(
                        "На проверенных сайтах ограничений не обнаружено",
                        "No restrictions on tested sites",
                    )
                } else {
                    lang(
                        "Часть сайтов недоступна. Причина не установлена.",
                        "Some sites are unreachable. Cause unknown.",
                    )
                };
                ui.colored_label(
                    if ok == r.rows.len() {
                        mint()
                    } else {
                        palette(0xf4ca80, 0x765317)
                    },
                    format!("{summary} · OK {ok}/{}", r.rows.len()),
                );
                report_table(ui, r);
            });
        }
    }
}

#[cfg(windows)]
fn strategy_table(ui: &mut Ui, scores: &[Score], setup: &Setup, busy: bool) -> Option<usize> {
    let mut selected = None;
    data_table(
        ui,
        "zap-table",
        [
            lang("Стратегия", "Strategy"),
            "Discord API",
            "YouTube HTTPS",
        ],
        [154., 138., 138.],
        |ui, widths| {
            for score in scores {
                let idx = setup.names.iter().position(|v| v == &score.name);
                let active = !busy && idx == Some(setup.index);
                let enabled = !busy && idx.is_some();
                let (mut cells, response) = Cells::start(ui, widths, active, enabled);
                if enabled
                    && response
                        .on_hover_cursor(egui::CursorIcon::PointingHand)
                        .clicked()
                {
                    selected = idx;
                }
                cells.cell(
                    ui,
                    &score.name,
                    if active { accent() } else { text_color() },
                    false,
                    "",
                );
                for (discord, ms, reason) in [
                    (true, score.discord, &score.discord_error),
                    (false, score.youtube, &score.youtube_error),
                ] {
                    let gain = controls(scores).is_some_and(|(a, b)| {
                        if discord {
                            a.discord == 0 && b.discord == 0
                        } else {
                            a.youtube == 0 && b.youtube == 0
                        }
                    });
                    let color = if ms == 0 {
                        error_color()
                    } else if gain {
                        mint()
                    } else {
                        text_color()
                    };
                    cells.cell(ui, &outcome(ms, reason), color, ms == 0, reason);
                }
            }
        },
    );
    selected
}

fn report_table(ui: &mut Ui, r: &SiteReport) {
    data_table(
        ui,
        "network-report",
        [
            lang("Сайт", "Site"),
            "DNS",
            "TCP",
            "TLS",
            "HTTP",
            lang("Результат", "Result"),
        ],
        [97., 42., 62., 62., 49., 104.],
        |ui, widths| {
            for item in &r.rows {
                let (mut cells, _) = Cells::start(ui, widths, false, false);
                let site = item["name"].as_str().unwrap_or("?");
                cells.cell(
                    ui,
                    site,
                    text_color(),
                    false,
                    item["url"].as_str().unwrap_or(""),
                );
                let ip = item["sys_ip"].as_str();
                cells.cell(
                    ui,
                    if ip.is_some() { "OK" } else { "—" },
                    if ip.is_some() { mint() } else { muted() },
                    false,
                    ip.unwrap_or(""),
                );
                for key in ["tcp_time_ms", "tls_time_ms"] {
                    let time = item[key]
                        .as_f64()
                        .map(|n| format!("{n:.0} {}", tr("мс")))
                        .unwrap_or_else(|| "—".into());
                    cells.cell(ui, &time, muted(), false, "");
                }
                let code = item["status_code"]
                    .as_u64()
                    .map(|n| n.to_string())
                    .unwrap_or_else(|| "—".into());
                cells.cell(ui, &code, text_color(), false, "");
                let verdict = item["verdict"].as_str().unwrap_or("?");
                cells.cell(
                    ui,
                    verdict,
                    if verdict == "OK" {
                        mint()
                    } else {
                        error_color()
                    },
                    true,
                    item["confidence"].as_str().unwrap_or(""),
                );
            }
        },
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[cfg(windows)]
    fn rank_strategies() {
        let base = |discord, youtube| {
            Some(ControlSample {
                discord,
                youtube,
                discord_error: String::new(),
                youtube_error: String::new(),
            })
        };
        let sample = |d, y| Score {
            before: base(0, 0),
            after: base(0, 0),
            name: "test".into(),
            discord: d,
            youtube: y,
            discord_error: String::new(),
            youtube_error: String::new(),
        };
        assert!(best(&[sample(0, 0)]).is_none());
        let rows = [sample(0, 8), sample(190, 50), sample(60, 80)];
        assert_eq!(best(&rows).unwrap().discord, 60);
        let old: Score =
            serde_json::from_str(r#"{"discord":0,"youtube":180,"name":"general"}"#).unwrap();
        assert!(best(&[old]).is_none());
        let mut both = sample(180, 188);
        both.before = base(193, 194);
        both.after = base(192, 190);
        assert!(best(std::slice::from_ref(&both)).is_none());
        both.before = base(0, 194);
        assert!(best(std::slice::from_ref(&both)).is_none());
        both.after = base(0, 190);
        assert!(best(&[both, sample(12, 0)]).is_some_and(|s| s.discord == 180));
        assert_ne!(outcome(0, "curl 28"), outcome(0, "HTTP 403"));
    }
    #[test]
    fn diagnostic_sites() {
        assert_eq!(
            urls("example.org, https://example.org\nhttps://example.net")
                .unwrap()
                .len(),
            2
        );
        for bad in [
            "",
            "file:///test",
            "https://u:pw@example.org",
            "--flag:88",
            "https://example.org/?token=a",
        ] {
            assert!(urls(bad).is_err())
        }
    }
    #[test]
    #[cfg(windows)]
    fn render_both_screens() {
        let ctx = egui::Context::default();
        let mut tools = Tools {
            open: true,
            ..Default::default()
        };
        let mut client = Client {
            adapters: Default::default(),
            directory: Ok(std::path::PathBuf::new()),
            profiles: Default::default(),
            draft: Default::default(),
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
        for (page, mode, label) in [
            (1, 0, "Установить Zapret"),
            (2, 0, "Проверить мою сеть"),
            (2, 1, "Проверить сайты"),
            (2, 2, "Проверить доступность"),
        ] {
            tools.page = page;
            tools.mode = mode;
            let mut draw = |time| {
                ctx.run(
                    egui::RawInput {
                        time: Some(time),
                        ..Default::default()
                    },
                    |ctx| {
                        egui::CentralPanel::default().show(ctx, |ui| tools.paint(ui, &client));
                    },
                )
            };
            // The new tab starts outside the clip rect on the first frame.
            let start = f64::from(page) * 10. + mode as f64;
            draw(start);
            let frame = draw(start + crate::ui::SELECTION_SECONDS + 0.01);
            assert!(
                frame
                    .shapes
                    .iter()
                    .any(|s| matches!(&s.shape,egui::Shape::Text(t) if t.galley.job.text==label)),
                "{label}"
            );
        }
        tools.page = 1;
        tools.setup.names = vec!["Example".into()];
        for light in [false, true] {
            Desktop::apply_appearance(
                &ctx,
                &Appearance {
                    light,
                    ..Default::default()
                },
            );
            for width in [420., 716.] {
                for confirm in [false, true] {
                    tools.confirm_remove = confirm;
                    let frame = ctx.run(
                        egui::RawInput {
                            screen_rect: Some(Rect::from_min_size(
                                egui::Pos2::ZERO,
                                vec2(width, 820.),
                            )),
                            ..Default::default()
                        },
                        |ctx| {
                            egui::CentralPanel::default().show(ctx, |ui| tools.paint(ui, &client));
                        },
                    );
                    let center = |label: &str| {
                        frame
                            .shapes
                            .iter()
                            .find_map(|s| match &s.shape {
                                egui::Shape::Text(t) if t.galley.job.text == label => {
                                    Some(t.pos.y + t.galley.size().y / 2.)
                                }
                                _ => None,
                            })
                            .unwrap_or_else(|| panic!("{label}"))
                    };
                    let connect_labels = frame.shapes.iter().filter(|s| {
                        matches!(&s.shape, egui::Shape::Text(t) if matches!(t.galley.job.text.as_str(), "Подключить" | "Отключить"))
                    }).count();
                    assert!(
                        connect_labels <= 1,
                        "Only the connection switch should have a connection label"
                    );
                    assert!((center("Проверка стратегий") - center("Проверить все")).abs() <= 1.);
                    let remove = center(if confirm {
                        "Подтвердить удаление"
                    } else {
                        "Удалить Zapret"
                    });
                    assert!(remove > center("Проверить все"));
                }
            }
        }
        LIGHT.set(false);
        tools.page = 2;
        tools.worker = Some(thread::spawn(|| Err("diagnostic error".into())));
        while !tools.worker.as_ref().unwrap().is_finished() {
            thread::yield_now();
        }
        tools.poll(&ctx, &mut client);
        tools.poll(&ctx, &mut client);
        assert!(tools.result.is_none());
        assert_eq!(client.notices, vec![("diagnostic error".to_string(), true)]);
    }
    #[cfg(windows)]
    #[test]
    fn zapret_check_keeps_strategy_section_in_place() {
        let ctx = egui::Context::default();
        for width in [420., 716.] {
            let mut tools = Tools::default();
            tools.setup.names.push("Example".into());
            let draw = |tools: &mut Tools| {
                ctx.run(
                    egui::RawInput {
                        screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(width, 820.))),
                        ..Default::default()
                    },
                    |ctx| {
                        egui::CentralPanel::default().show(ctx, |ui| tools.zapret(ui));
                    },
                )
            };
            let baseline = draw(&mut tools);
            tools.task = "Check".into();
            tools.zap = Some(thread::spawn(|| Ok((false, String::new()))));
            let checking = draw(&mut tools);
            let section = |f: &egui::FullOutput| {
                f.shapes
                    .iter()
                    .find_map(|s| match &s.shape {
                        egui::Shape::Text(t) if t.galley.job.text == "Проверка стратегий" => {
                            Some(t.pos.y)
                        }
                        _ => None,
                    })
                    .unwrap()
            };
            assert_eq!(section(&baseline), section(&checking));
            if width > 530. {
                assert!(checking.shapes.iter().any(|s| matches!(&s.shape,egui::Shape::Text(t) if t.galley.job.text.starts_with("Проверяем обновления"))));
            }
        }
    }

    #[test]
    fn single_port() {
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        assert!(matches!(
            reach("127.0.0.1".into(), l.local_addr().unwrap().port()),
            Ok(Report::Port {
                latency_ms: Some(_),
                ..
            })
        ));
    }
}
