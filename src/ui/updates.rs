use super::*;
impl Desktop {
    pub(super) fn check_for_update(&mut self, automatic: bool) {
        if cfg!(feature = "isolated-preview") {
            if !automatic {
                self.client.report(
                    Ok(()),
                    Some(home::local(
                        "В тестовой сборке обновления отключены.",
                        "Updates are disabled in this preview.",
                    )),
                );
            }
            return;
        }
        self.update_feedback = None;
        self.update = Some(UpdateJob::Check {
            automatic,
            worker: thread::spawn(crate::updater::check),
        });
    }

    pub(super) fn update_block_reason(&self) -> Option<&'static str> {
        if (cfg!(windows) && self.client.tunnel.is_some())
            || self.client.disconnecting.is_some()
            || self.pending_switch.is_some()
        {
            return Some("Отключите туннель перед обновлением.");
        }
        if self.client.dirty()
            || self.new_profile_editor.is_some()
            || self
                .routing
                .as_ref()
                .is_some_and(|routing| routing != &self.client.draft.ipv4_routing)
        {
            return Some("Сохраните правки профиля перед обновлением.");
        }
        None
    }

    pub(super) fn update_dialog(&mut self, ctx: &egui::Context) {
        let Some(version) = self.available_update.as_ref() else {
            return;
        };
        let downloading = matches!(self.update, Some(UpdateJob::Download(..)));
        let blocked = self.update_block_reason();
        let dialog = crate::ui::animated_modal(ctx, egui::Id::new("available_update"))
            .frame(dialog_frame())
            .show(ctx, |ui| {
                ui.set_width(386.0);
                action_row(ui, |ui| {
                    let (mark, _) = ui.allocate_exact_size(vec2(36.0, 36.0), Sense::hover());
                    ui.painter().rect(
                        mark,
                        10,
                        row(),
                        Stroke::new(1.0_f32, border()),
                        StrokeKind::Inside,
                    );
                    paint_action_icon(ui, mark.center(), "Загрузить обновление", mint());
                    let heading = if downloading {
                        if ENGLISH.get() {
                            "Updating app"
                        } else {
                            "Обновляем приложение"
                        }
                    } else {
                        tr("Доступно обновление")
                    };
                    ui.heading(RichText::new(heading).size(19.0).strong());
                });
                ui.add_space(10.0);
                surface(rail(), 10, 11).show(ui, |ui| {
                    let (rect, _) =
                        ui.allocate_exact_size(vec2(ui.available_width(), 48.), Sense::hover());
                    let painter = ui.painter();
                    for (left, title, version, color) in [
                        (
                            true,
                            "Текущая версия",
                            env!("CARGO_PKG_VERSION"),
                            text_color(),
                        ),
                        (
                            false,
                            "Новая версия",
                            version.trim_start_matches('v'),
                            mint(),
                        ),
                    ] {
                        let x = if left {
                            rect.left()
                        } else {
                            rect.center().x + 24.
                        };
                        painter.text(
                            pos2(x, rect.top() + 2.),
                            Align2::LEFT_TOP,
                            tr(title),
                            FontId::proportional(12.),
                            muted(),
                        );
                        painter.text(
                            pos2(x, rect.bottom() - 2.),
                            Align2::LEFT_BOTTOM,
                            version,
                            FontId::monospace(16.),
                            color,
                        );
                    }
                    painter.text(
                        rect.center(),
                        Align2::CENTER_CENTER,
                        "→",
                        FontId::proportional(18.),
                        muted(),
                    );
                });
                ui.add_space(12.0);
                if !self.release_notes.trim().is_empty() {
                    egui::ScrollArea::vertical()
                        .max_height(125.0)
                        .show(ui, |ui| {
                            ui.label(&self.release_notes);
                        });
                    ui.add_space(8.0);
                }
                #[cfg(target_os = "macos")]
                if self.client.tunnel.is_some() {
                    ui.label(tr("Перед установкой VPN отключится."));
                }
                if let Some(UpdateJob::Download(_, status)) = &self.update {
                    let progress = *status.lock().unwrap();
                    let en = ENGLISH.get();
                    let (step, label) = if progress.verifying {
                        (3, tr("Проверяем SHA-256…").to_owned())
                    } else if progress.attempt == 0 {
                        (1, tr("Проверяем релиз…").to_owned())
                    } else if progress.attempt > 1 {
                        (2, format!("{} {}/3", tr("Попытка"), progress.attempt))
                    } else {
                        (
                            2,
                            if en {
                                "Downloading…"
                            } else {
                                "Скачиваем…"
                            }
                            .to_owned(),
                        )
                    };
                    let counter = if en {
                        format!("Step {step} of 3")
                    } else {
                        format!("Этап {step} из 3")
                    };
                    let goal = progress.percent.min(100) as f32 / 100.;
                    let shown = if motion_enabled(ctx) && !progress.verifying {
                        ctx.animate_value_with_time(
                            ui.id().with(("download", progress.attempt, progress.api)),
                            goal,
                            0.16,
                        )
                        .min(goal)
                    } else {
                        goal
                    };
                    let response = segmented_progress(
                        ui,
                        if en {
                            "Installer"
                        } else {
                            "Установщик"
                        },
                        &format!("{}%", progress.percent.min(100)),
                        ProgressFill::Download(shown),
                        &label,
                        &counter,
                    );
                    if step == 2 {
                        response.on_hover_text(if progress.api { "GitHub API" } else { "GitHub" });
                    }
                    return (false, false);
                }
                if let Some(reason) = blocked {
                    ui.label(RichText::new(tr(reason)).color(muted()));
                    ui.add_space(8.0);
                }
                crate::ui::right_actions(ui, |ui| {
                    let install = ui
                        .add_enabled_ui(blocked.is_none(), |ui| {
                            pill(ui, "Обновить", 122.0, true).clicked()
                        })
                        .inner;
                    let later = pill(ui, "Позже", 104.0, false).clicked();
                    (later, install)
                })
                .inner
            });
        let (later, install) = dialog.inner;
        if install {
            let confirmed = version.clone();
            let status = crate::updater::Status::default();
            let progress = status.clone();
            let worker = thread::spawn(move || crate::updater::prepare(&confirmed, progress));
            self.update = Some(UpdateJob::Download(worker, status));
        } else if !downloading && (later || dialog.should_close()) {
            self.available_update = None;
        }
    }

    pub(super) fn poll_update(&mut self, ctx: &egui::Context) {
        let finished = match &self.update {
            Some(UpdateJob::Check { worker, .. }) => worker.is_finished(),
            Some(UpdateJob::Download(worker, _)) => worker.is_finished(),
            None => return,
        };
        if !finished {
            ctx.request_repaint_after(Duration::from_millis(120));
            return;
        }
        match self.update.take().expect("finished update job") {
            UpdateJob::Check { automatic, worker } => {
                let result = worker
                    .join()
                    .unwrap_or_else(|_| Err("Проверка обновлений остановилась.".into()));
                if !automatic && !matches!(&result, Ok(Some(_))) {
                    self.update_feedback = Some((ctx.input(|i| i.time), result.is_ok()));
                }
                match result {
                    Ok(Some((version, notes))) => {
                        self.release_notes = notes;
                        self.available_update = Some(version);
                    }
                    Ok(None) if !automatic => {
                        self.client
                            .report(Ok(()), Some("Установлена последняя версия."));
                    }
                    Err(_) if automatic => {}
                    Err(error) => self.client.report(Err(error), None),
                    Ok(None) => {}
                }
            }
            UpdateJob::Download(worker, _) => {
                self.available_update = None;
                let result = worker
                    .join()
                    .unwrap_or_else(|_| Err("Скачивание обновления остановилось.".into()));
                let result = result.and_then(|installer| {
                    if let Some(reason) = self.update_block_reason() {
                        return Err(reason.to_owned());
                    }
                    if self.client.tunnel.is_some() {
                        self.pending_installer = Some(installer);
                        self.client.disconnect();
                        return Ok(());
                    }
                    crate::updater::launch(installer)
                        .map_err(|error| format!("Не удалось запустить установщик: {error}"))
                });
                match result {
                    Ok(()) => self.closing = self.pending_installer.is_none(),
                    Err(error) => self.client.report(Err(error), None),
                }
            }
        }
    }
}
