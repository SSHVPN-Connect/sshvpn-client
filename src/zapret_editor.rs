use super::*;
use std::io::Write;

#[derive(Default, Deserialize, serde::Serialize, Clone)]
pub(super) struct Rule {
    strategy: String,
    name: String,
    disabled: bool,
    repeats: u8,
    #[serde(skip)]
    adjustable: bool,
}

pub(super) struct Editor {
    strategy: String,
    path: String,
    rules: Vec<Rule>,
    lists: [String; 2],
    domains: bool,
    failed: bool,
}

pub(super) fn stage(ticket: &str, bytes: &[u8]) -> Result<tempfile::TempPath, String> {
    let dir = std::env::var_os("LOCALAPPDATA").ok_or("LOCALAPPDATA")?;
    let mut file = tempfile::Builder::new()
        .prefix(&format!("ssh-tunnel-edit-{ticket}.json"))
        .rand_bytes(0)
        .tempfile_in(dir)
        .map_err(|e| e.to_string())?;
    file.write_all(bytes).map_err(|e| e.to_string())?;
    // Close the write handle before Windows PowerShell opens the request for shared reading.
    Ok(file.into_temp_path())
}

fn normalize(raw: &str) -> Result<String, String> {
    let mut unique = std::collections::BTreeSet::new();
    for (i, line) in raw.lines().enumerate() {
        let name = line.trim().trim_end_matches('.').to_ascii_lowercase();
        if line.trim().is_empty() {
            continue;
        }
        if name.len() > 253
            || !name.contains('.')
            || !name.bytes().any(|b| b.is_ascii_alphabetic())
            || name.split('.').any(|s| {
                s.is_empty()
                    || s.len() > 63
                    || s.starts_with('-')
                    || s.ends_with('-')
                    || !s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
            })
        {
            return Err(format!(
                "{} {}",
                lang("Проверьте домен в строке", "Check domain on line"),
                i + 1
            ));
        }
        unique.insert(name);
    }
    let result = unique.into_iter().collect::<Vec<_>>().join("\n");
    if result.len() > 131072 {
        return Err(lang("Список больше 128 КБ", "List exceeds 128 KB").into());
    }
    Ok(result)
}

impl Editor {
    pub(super) fn open(setup: &Setup, domains: bool) -> Self {
        let strategy = setup.names[setup.index].clone();
        let path = std::path::Path::new(&setup.path);
        let source = std::fs::read_to_string(path.join(format!("{strategy}.bat")));
        let mut rules = Vec::<Rule>::new();
        for line in source.as_deref().unwrap_or_default().lines() {
            if let Some(name) = line
                .trim()
                .strip_prefix("--name=\"")
                .and_then(|s| s.split_once('"'))
                .map(|p| p.0)
            {
                rules.push(
                    setup
                        .edits
                        .iter()
                        .find(|r| r.strategy == strategy && r.name == name)
                        .cloned()
                        .unwrap_or_else(|| Rule {
                            strategy: strategy.clone(),
                            name: name.into(),
                            ..Default::default()
                        }),
                );
            } else if line.contains(":repeats=") {
                if let Some(rule) = rules.last_mut() {
                    rule.adjustable = true
                }
            }
        }
        let mut failed = source.is_err() || rules.is_empty();
        let lists = ["general", "exclude"].map(|kind| {
            match std::fs::read_to_string(path.join(format!("lists/list-{kind}-user.txt"))) {
                Ok(text) if text.trim() == "domain.example.abc" => String::new(),
                Ok(text) => text,
                Err(_) => {
                    failed = true;
                    String::new()
                }
            }
        });
        Self {
            strategy,
            path: setup.path.clone(),
            rules,
            lists,
            domains,
            failed,
        }
    }

    pub(super) fn request(&self) -> Result<Vec<u8>, String> {
        if self.failed {
            return Err(lang(
                "Не удалось прочитать файлы Zapret.",
                "Could not read Zapret files.",
            )
            .into());
        }
        if self.rules.iter().all(|r| r.disabled) {
            return Err(lang(
                "Оставьте хотя бы одно правило.",
                "Keep at least one rule enabled.",
            )
            .into());
        }
        let include = normalize(&self.lists[0])
            .map_err(|e| format!("{} · {e}", lang("Обработка", "Include")))?;
        let exclude = normalize(&self.lists[1])
            .map_err(|e| format!("{} · {e}", lang("Исключения", "Exclude")))?;
        let excluded = exclude.lines().collect::<std::collections::HashSet<_>>();
        if let Some(d) = include.lines().find(|d| excluded.contains(d)) {
            return Err(format!(
                "{d} · {}",
                lang("Домен в обоих списках", "Domain in both lists")
            ));
        }
        let rules = self
            .rules
            .iter()
            .filter(|r| r.disabled || r.repeats > 0)
            .collect::<Vec<_>>();
        serde_json::to_vec(&serde_json::json!({"strategy":self.strategy,"path":self.path,"rules":rules,"include":include,"exclude":exclude})).map_err(|e|e.to_string())
    }

    pub(super) fn show(&mut self, ui: &mut Ui) -> Option<bool> {
        ui.heading(format!("Zapret · {}", self.strategy));
        ui.horizontal_wrapped(|ui| {
            for (mode, label) in [
                (false, lang("Правила", "Rules")),
                (true, lang("Мои домены", "My domains")),
            ] {
                if form_action(ui, label, 144., mode == self.domains).clicked() {
                    self.domains = mode
                }
            }
        });
        surface(rail(),14,16).show(ui,|ui|{
            ui.set_min_width(ui.available_width());
            ui.spacing_mut().item_spacing.y=8.;
            if self.domains{
                ui.label(lang("Для всех стратегий. По одному домену в строке, без https:// и путей. Для кириллицы используйте Punycode.","Shared across strategies. One domain per line, without https:// or paths. Use Punycode for international names."));
                for (i,label) in [lang("Обрабатывать","Include"),lang("Исключить","Exclude")].iter().enumerate(){
                    ui.strong(*label);
                    ui.push_id(i,|ui|{
                        input_frame().show(ui,|ui|{
                            egui::ScrollArea::vertical().id_salt(i).max_height(122.).show(ui,|ui|{
                                ui.add(egui::TextEdit::multiline(&mut self.lists[i]).frame(false).desired_rows(4).desired_width(f32::INFINITY).hint_text("example.org"));
                            });
                        });
                    });
                }
            }else{
                ui.label(lang("Изменения только для этой стратегии. Повторы применяются ко всему правилу. 0 — как в оригинале.","Only this strategy changes. Repeats apply to the entire rule. 0 uses the original values."));
                for rule in &mut self.rules{
                    ui.push_id(&rule.name,|ui|ui.horizontal_wrapped(|ui|{
                        let mut on = !rule.disabled;
                        if setting_switch(ui, &rule.name, &mut on) {
                            rule.disabled = !on;
                        }
                        ui.strong(&rule.name);
                        if rule.adjustable{
                            ui.add_enabled(on,egui::DragValue::new(&mut rule.repeats).range(0..=32).prefix(lang("Повторы · ","Repeats · ")));
                        }
                    }));
                }
                if form_action(ui,lang("Сбросить правила","Reset rules"),182.,false).clicked(){
                    for rule in &mut self.rules{rule.disabled=false;rule.repeats=0}
                }
            }
        });
        let validation = self.request();
        if let Err(e) = &validation {
            ui.colored_label(ui.visuals().error_fg_color, e);
        }
        ui.label(
            RichText::new(lang(
                "При сохранении активный Zapret перезапустится.",
                "Saving restarts Zapret if it is running.",
            ))
            .color(muted()),
        );
        let mut result = None;
        ui.horizontal_wrapped(|ui| {
            if ui
                .add_enabled_ui(validation.is_ok(), |ui| {
                    form_action(ui, tr("Сохранить"), 138., true)
                })
                .inner
                .clicked()
            {
                result = Some(true)
            }
            if form_action(ui, tr("Отмена"), 110., false).clicked() {
                result = Some(false)
            }
        });
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn editor_round_trip() {
        let dir = tempfile::tempdir().unwrap();
        let lists = dir.path().join("lists");
        std::fs::create_dir(&lists).unwrap();
        std::fs::write(
            dir.path().join("general.bat"),
            "--name=\"Domain TLS\" ^\n--arg=x:repeats=3\n--name=\"Youtube\" ^",
        )
        .unwrap();
        std::fs::write(lists.join("list-general-user.txt"), "example.org").unwrap();
        std::fs::write(lists.join("list-exclude-user.txt"), "domain.example.abc").unwrap();
        let setup = Setup {
            path: dir.path().display().to_string(),
            names: vec!["general".into()],
            ..Default::default()
        };
        let mut editor = Editor::open(&setup, false);
        assert!(editor.rules[0].adjustable);
        editor.rules[0].repeats = 5;
        editor.rules[1].disabled = true;
        let data = editor.request().unwrap();
        let ticket = std::process::id().to_string();
        let path = stage(&ticket, &data).unwrap();
        assert!(path.ends_with(format!("ssh-tunnel-edit-{ticket}.json")));
        let sent: serde_json::Value =
            serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        assert_eq!(sent["rules"][0]["repeats"], 5);
        assert_eq!(sent["rules"][1]["disabled"], true);
        assert_eq!(sent["exclude"], "");
        editor.lists[1] = "Example.Org".into();
        assert!(editor.request().is_err());
        editor.lists[1].clear();
        editor.rules[0].disabled = true;
        assert!(editor.request().is_err());
    }
    #[test]
    fn domain_lists() {
        assert_eq!(
            normalize(" WWW.Example.org.\nwww.example.org\n").unwrap(),
            "www.example.org"
        );
        for bad in [
            "127.0.0.1",
            "https://example.org",
            "a..com",
            "-foo.com",
            "example.org & cmd",
        ] {
            assert!(normalize(bad).is_err())
        }
    }
}
