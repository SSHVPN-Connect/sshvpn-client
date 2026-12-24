use super::server_access::lang;
use super::*;
use crate::SavedProfile;

#[derive(serde::Deserialize)]
struct Container {
    name: String,
    running: bool,
    supported: bool,
}

#[derive(serde::Deserialize)]
struct Reply {
    rows: Option<Vec<Container>>,
    error: Option<String>,
}

#[derive(serde::Deserialize)]
struct Inventory {
    awg: Vec<Container>,
    vless: Vec<Container>,
}

fn unique_running(rows: &[Container]) -> Option<String> {
    let mut candidates = rows.iter().filter(|r| r.running && r.supported);
    let first = candidates.next()?;
    candidates.next().is_none().then(|| first.name.clone())
}

// Keep SSH as the primary login. Only attach existing services, never install
// optional protocols or pick an arbitrary container when there are several.
pub(super) fn attach_running(owner: &mut SavedProfile) -> Result<String, String> {
    let inventory: Inventory = crate::invites::exchange(
        &owner.connection,
        owner.authentication == Authentication::Password,
        Client::connection_secret(owner)?,
        "python3 -I -B -",
        &services::script("discover", "server"),
        45,
        false,
    )?;
    let mut summary = vec!["SSH".to_owned()];
    for (label, rows) in [("VLESS", inventory.vless), ("AWG", inventory.awg)] {
        let Some(name) = unique_running(&rows) else {
            if !rows.is_empty() {
                summary.push(format!(
                    "{label} · {}",
                    lang("проверьте во вкладке", "check its tab")
                ));
            }
            continue;
        };
        let result = if label == "VLESS" {
            vless_server::Form::default()
                .start(
                    owner.clone(),
                    Client::connection_secret(owner)?,
                    Default::default(),
                    Some(name),
                )
                .and_then(|job| job.join().unwrap_or_else(|_| Err("VLESS".into())))
        } else {
            awg_server::setup(owner.clone(), Default::default(), Some(name))
                .map(|setup| setup.profile)
        };
        match result {
            Ok(mut method) => {
                method.managed_host = Some(owner.connection.server.clone());
                owner.methods.push(method);
                summary.push(label.to_owned());
            }
            Err(_) => summary.push(format!("{label} · {}", lang("не добавлен", "not added"))),
        }
    }
    Ok(format!(
        "{} · {}",
        lang("Сервер добавлен", "Server added"),
        summary.join(", ")
    ))
}

#[derive(Default)]
pub(super) struct Check {
    pub summary: std::sync::Arc<std::sync::OnceLock<String>>,
    owner: Option<SavedProfile>,
    worker: Option<JoinHandle<Result<Vec<Container>, String>>>,
    result: Option<Result<Vec<Container>, String>>,
    selected: usize,
}

impl Check {
    pub fn start(&mut self, owner: SavedProfile, awg: bool) {
        let p = owner.clone();
        let en = ENGLISH.get();
        *self = Self {
            owner: Some(owner),
            worker: Some(thread::spawn(move || {
                ENGLISH.set(en);
                if cfg!(test) {
                    return Err("Offline test".into());
                }
                if !p.has_server_access() {
                    return Err(
                        lang("Нужен доступ по SSH от root.", "Root SSH access required.").into(),
                    );
                }
                let reply: Reply = crate::invites::exchange(
                    &p.connection,
                    p.authentication == Authentication::Password,
                    Client::connection_secret(&p)?,
                    "python3 -I -B -",
                    &services::script("discover", if awg { "awg" } else { "vless" }),
                    45,
                    false,
                )?;
                let mut rows = reply
                    .rows
                    .ok_or_else(|| reply.error.unwrap_or_else(|| "Invalid SSH reply".into()))?;
                rows.sort_by_key(|r| (!r.supported, !r.running, r.name == "amnezia-awg"));
                Ok(rows)
            })),
            ..Default::default()
        };
    }

    pub fn poll(&mut self, ctx: &egui::Context) {
        if let Some(job) = &self.worker {
            if !job.is_finished() {
                ctx.request_repaint_after(Duration::from_millis(100));
                return;
            }
            self.result = Some(
                self.worker
                    .take()
                    .unwrap()
                    .join()
                    .unwrap_or_else(|_| Err("SSH interrupted".into())),
            );
        }
    }

    pub fn checked(&self) -> bool {
        self.owner.is_some()
    }
    pub fn pending(&self) -> bool {
        self.worker.is_some()
    }
    pub fn missing(&self) -> bool {
        matches!(&self.result, Some(Ok(rows)) if self.selected == rows.len())
    }
    fn current(&self) -> Option<&Container> {
        self.result.as_ref()?.as_ref().ok()?.get(self.selected)
    }
    pub fn existing(&self) -> bool {
        self.current()
            .is_some_and(|row| row.running && row.supported)
    }
    pub fn single_running(&self) -> bool {
        self.existing()
            && matches!(&self.result, Some(Ok(rows)) if rows.iter().filter(|r| r.running && r.supported).count() == 1)
    }
    pub fn selection(&self) -> Result<(SavedProfile, Option<String>), String> {
        if self.missing() || self.existing() {
            if let Some(p) = &self.owner {
                return Ok((p.clone(), self.current().map(|r| r.name.clone())));
            }
        }
        Err(lang("Сначала проверьте сервер.", "Check the server first.").into())
    }
    pub fn show(&mut self, ui: &mut Ui, awg: bool, linked: bool) {
        let Some(p) = &self.owner else { return };
        detail_row(ui, "Сервер SSH", &p.connection.server);
        ui.add_space(8.);
        match &self.result {
            None => {
                status_light(
                    ui,
                    Signal::Pending,
                    lang("Проверяем контейнеры…", "Checking containers…"),
                );
            }
            Some(Err(e)) => {
                ui.colored_label(
                    error_color(),
                    lang("Не удалось проверить сервер", "Server check failed"),
                );
                ui.label(e);
            }
            Some(Ok(rows)) if rows.is_empty() => {
                ui.label(if awg {lang("Контейнер AWG не найден. При настройке установим AmneziaWG и при необходимости Docker.", "No AWG container found. Setup installs AmneziaWG and Docker if needed.")}
                    else {lang("Контейнер VLESS не найден. Выберите параметры нового сервиса.", "No VLESS container found. Choose settings for the new service.")});
            }
            Some(Ok(rows)) => {
                if rows.len() > 1 || !awg {
                    let mut names = rows.iter().map(|r| r.name.clone()).collect::<Vec<_>>();
                    if !awg {
                        names.push(
                            lang("Новый VLESS на другом порту", "New VLESS on another port").into(),
                        );
                    }
                    dropdown::list_picker(ui, "discovered-containers", &names, &mut self.selected);
                    ui.add_space(6.);
                }
                let Some(row) = rows.get(self.selected) else {
                    ui.label(lang(
                        "Укажите другой свободный TCP-порт.",
                        "Use another available TCP port.",
                    ));
                    return;
                };
                ui.strong(&row.name);
                if !row.supported {
                    ui.label(lang(
                        "Внешняя установка. Импортируйте готовую конфигурацию в новый профиль.",
                        "External installation. Import its configuration into a new profile.",
                    ));
                } else if !row.running {
                    ui.label(lang("Контейнер остановлен. Запустите его в управлении службами и повторите проверку.", "Container stopped. Start it in service management and check again."));
                } else {
                    status_light(ui, Signal::Online, lang("Работает", "Running"));
                    ui.label(if awg {
                        lang(
                            "Конфигурация 22SSH будет создана для этого устройства.",
                            "A 22SSH configuration will be created for this device.",
                        )
                    } else {
                        lang(
                            "Загрузим профиль из действующего VLESS без изменения сервера.",
                            "Import the existing VLESS profile without changing the server.",
                        )
                    });
                }
            }
        }
        if !linked
            && !self.pending()
            && form_action(ui, lang("Изменить доступ", "Edit credentials"), 180., false).clicked()
        {
            *self = Self::default();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_a_successful_empty_check_allows_installation() {
        let mut check = Check {
            owner: Some(Default::default()),
            ..Default::default()
        };
        assert!(check.selection().is_err());
        check.result = Some(Err("offline".into()));
        assert!(check.selection().is_err());
        check.result = Some(Ok(vec![]));
        assert!(check.selection().unwrap().1.is_none());
        for (running, supported) in [(true, true), (false, true), (true, false)] {
            check.result = Some(Ok(vec![Container {
                name: "amnezia-awg2".into(),
                running,
                supported,
            }]));
            assert!(!check.missing());
            assert_eq!(check.selection().is_ok(), running && supported);
            assert_eq!(check.single_running(), running && supported);
        }
        check.result = Some(Ok(["amnezia-awg2", "amnezia-awg"]
            .into_iter()
            .map(|s| Container {
                name: s.into(),
                running: true,
                supported: true,
            })
            .collect()));
        assert!(!check.single_running());
        assert!(unique_running(check.result.as_ref().unwrap().as_ref().unwrap()).is_none());
    }
}
