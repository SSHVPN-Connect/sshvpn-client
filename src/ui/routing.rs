use super::*;
impl Desktop {
    pub(super) fn routing_panel(&mut self, ui: &mut Ui) {
        if self.routing.is_none() {
            self.ru_ranges = None;
            self.site_picker = Default::default();
        }
        let routing = self
            .routing
            .get_or_insert_with(|| self.client.draft.ipv4_routing.clone());
        #[cfg(windows)]
        let picking = self.running_apps.is_open();
        #[cfg(target_os = "macos")]
        let picking = false;
        if self.site_picker.is_open() {
            self.site_picker.show(ui, routing, &mut self.client.notices);
            return;
        }
        let remaining = ui.clip_rect().bottom() - ui.cursor().top();
        let body_height = (remaining - 92.).max(104.);
        let mut ru_validation = Ok(());
        let mut clean = false;
        let mut refreshed = false;
        egui::ScrollArea::vertical()
            .id_salt("route-options")
            .max_height(body_height)
            .auto_shrink([false, true])
            .show(ui, |ui| {
                if picking {
                    ui.label(
                        RichText::new(tr("Запущенные приложения"))
                            .size(16.)
                            .strong(),
                    );
                    ui.add_space(4.);
                }
                routing_fields(
                    ui,
                    routing,
                    &mut self.site_picker,
                    #[cfg(windows)]
                    &mut self.running_apps,
                    &mut self.client.notices,
                    self.client.draft.mode == Mode::Awg,
                    self.client.draft.mode == Mode::Vless,
                );
                if picking || self.site_picker.is_open() {
                    return;
                }
                if self.client.draft.mode != Mode::Awg || routing.split {
                    ui.add_space(8.0);
                }
                if ru_exclusion_control(ui, routing) {
                    self.ru_ranges = None;
                }
                if self
                    .ru_worker
                    .as_ref()
                    .is_some_and(|worker| worker.is_finished())
                {
                    self.ru_ranges = self.ru_worker.take().map(|worker| {
                        worker
                            .join()
                            .unwrap_or_else(|_| Err("Не удалось прочитать список IPv4 РФ.".into()))
                    });
                    if let Some(Err(error)) = &self.ru_ranges {
                        self.client.report(Err(error.clone()), None);
                    }
                }
                clean = *routing == self.client.draft.ipv4_routing;
                refreshed = self
                    .site_picker
                    .poll_refresh(routing, &mut self.client.notices);
                if refreshed && !clean {
                    self.client
                        .notices
                        .push((tr("Адреса обновлены. Сохраните изменения.").into(), false));
                }

                if routing.exclude_ru && !routing.by_application && !routing.empty_split() {
                    if self.ru_ranges.is_none() && self.ru_worker.is_none() {
                        let directory = self.client.directory.clone();
                        self.ru_worker =
                            Some(thread::spawn(move || crate::ru_ranges::load(&directory?)));
                    }
                    ru_validation = match &self.ru_ranges {
                        None => {
                            ui.ctx().request_repaint_after(Duration::from_millis(100));
                            let message = "Загрузка списка IPv4 РФ…";
                            ui.label(RichText::new(tr(message)).color(muted()).size(12.0));
                            Err(message.to_owned())
                        }
                        Some(Err(error)) => {
                            let error = error.clone();
                            crate::ui::right_actions(ui, |ui| {
                                if compact_pill(ui, "Повторить", 108.0, false).clicked() {
                                    self.ru_ranges = None;
                                    ui.ctx().request_repaint();
                                }
                            });
                            Err(error)
                        }
                        Some(Ok(ranges)) => {
                            if ranges.from_ipdeny {
                                ui.label(
                                    RichText::new(tr(
                                        "Используется резервный список IPv4 от IPdeny.",
                                    ))
                                    .color(muted())
                                    .size(12.0),
                                );
                            }
                            let conflict = routing
                                .routes()
                                .ok()
                                .flatten()
                                .and_then(|routes| ranges.validate_included(&routes).err());
                            if let Some(message) = conflict {
                                Err(message)
                            } else {
                                Ok(())
                            }
                        }
                    };
                }
            });
        if picking || self.site_picker.is_open() {
            return;
        }
        ui.add_space(8.0);
        let mut save = false;
        let mut cancel = false;
        let pending = self.site_picker.busy();
        ui.add_enabled_ui(
            pending || *routing != self.client.draft.ipv4_routing,
            |ui| {
                crate::ui::right_actions(ui, |ui| {
                    save = ui
                        .add_enabled_ui(!pending, |ui| {
                            pill(
                                ui,
                                if showing_done(ui, egui::Id::new("routing-saved"))
                                    && *routing == self.client.draft.ipv4_routing
                                {
                                    "Готово"
                                } else {
                                    "Сохранить"
                                },
                                112.0,
                                true,
                            )
                        })
                        .inner
                        .clicked();
                    cancel = pill(ui, "Отмена", 90.0, false).clicked();
                })
            },
        );
        if cancel {
            self.discard_routing();
        } else if save || (refreshed && clean) {
            let validation = if routing.by_application {
                routing.application_paths().map(|_| ())
            } else if routing.empty_split() {
                // Allow clearing the last entry, but keep routes() strict at connection time.
                Ok(())
            } else {
                routing.routes().map(|_| ())
            };
            let result = validation.and(ru_validation).and_then(|()| {
                let index = self.client.profiles.selected.ok_or("Выберите профиль.")?;
                let mut updated = self.client.profiles.clone();
                updated.entries[index].ipv4_routing = routing.clone();
                self.client.store(updated)?;
                self.client.draft.ipv4_routing = routing.clone();
                Ok(())
            });
            if result.is_ok() {
                if save {
                    mark_done(ui.ctx(), egui::Id::new("routing-saved"));
                }
                self.discard_routing();
            }
            self.client.report(
                result,
                Some(if refreshed && clean {
                    "Адреса обновлены и сохранены."
                } else if self.client.draft.ipv4_routing.empty_split() {
                    "Список очищен. Перед подключением добавьте маршруты."
                } else {
                    "Настройки маршрутизации сохранены."
                }),
            );
        }
    }
}
pub(super) fn ru_exclusion_control(
    ui: &mut Ui,
    routing: &mut crate::profiles::Ipv4Routing,
) -> bool {
    let before = routing.exclude_ru;
    surface(rail(), 9, 12).show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.label(RichText::new(tr("Российские IP напрямую")).strong());
            info_tip(ui,tr(if routing.by_application {
                "Доступно в режимах «Весь IPv4-трафик» и «Список CIDR»."
            } else {
                "IP из списка РФ идут напрямую. Большой список маршрутов может влиять на производительность и увеличить время подключения."
            }));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.add_enabled_ui(!routing.by_application, |ui| {
                    let (rect, response) = ui.allocate_exact_size(vec2(38.0, 22.0), Sense::click());
                    let response = response.on_hover_cursor(egui::CursorIcon::PointingHand);
                    if response.clicked() {
                        routing.exclude_ru = !routing.exclude_ru;
                    }
                    response.widget_info(|| {
                        egui::WidgetInfo::selected(
                            egui::WidgetType::Checkbox,
                            ui.is_enabled(),
                            routing.exclude_ru,
                            tr("Российские IP напрямую"),
                        )
                    });
                    let active = routing.exclude_ru;
                    let t=animated_flag(ui,response.id.with("ru"),active,0.2);
                    let track=mix(row(),accent_fill(),t);
                    let knob=mix(muted(),palette(0x0c1218,0xecf1f4),t);
                    let x=egui::lerp(rect.left()+11.0..=rect.right()-11.,t);
                    let outline = if response.has_focus() || response.hovered() {
                        accent()
                    } else {
                        border()
                    };
                    ui.painter().rect_filled(rect, 11.0, track);
                    ui.painter().rect_stroke(
                        rect,
                        11.0,
                        Stroke::new(1.0_f32, outline),
                        StrokeKind::Inside,
                    );
                    ui.painter().circle_filled(pos2(x, rect.center().y), 7.0, knob);
                });
            });
        });

    });
    before != routing.exclude_ru
}

fn routing_fields(
    ui: &mut Ui,
    routing: &mut crate::profiles::Ipv4Routing,
    sites: &mut route_sites::Picker,
    #[cfg(windows)] picker: &mut crate::running_apps::Picker,
    notices: &mut Vec<(String, bool)>,
    awg: bool,
    vless: bool,
) {
    #[cfg(windows)]
    if picker.is_open() && routing.by_application {
        picker.show(ui, &mut routing.applications, notices);
        return;
    }
    surface(rail(), 9, 4).show(ui, |ui| {
        if let Some((split, apps)) = selection_group(
            ui,
            "routing",
            (routing.split, routing.by_application),
            if vless || (cfg!(target_os = "macos") && !awg) {
                &[
                    ((false, false), "Весь IPv4-трафик", 144.0),
                    ((true, false), "Список CIDR", 114.0),
                ]
            } else if awg {
                &[
                    ((false, false), "Из профиля", 134.0),
                    ((true, false), "Список CIDR", 114.0),
                ]
            } else {
                &[
                    ((false, false), "Весь IPv4-трафик", 144.0),
                    ((true, false), "Список CIDR", 114.0),
                    ((false, true), "По приложениям", 140.0),
                ]
            },
        ) {
            routing.split = split;
            routing.by_application = apps;
            *sites = Default::default();
        }
    });
    ui.add_space(8.0);
    let mode = if routing.by_application {
        2
    } else if routing.split {
        1
    } else {
        0
    };
    screen_body(ui, "routing-options", mode, |ui| {
        if awg && routing.split {
            ui.horizontal(|ui| {
                ui.label(tr("Список CIDR"));
                info_tip(
                    ui,
                    tr("Можно выбрать только адреса, разрешённые в профиле AWG."),
                );
            });
        }
        if routing.by_application {
            #[cfg(windows)]
            {
                ui.label(
                    RichText::new(tr(
                        "Через туннель пойдёт TCP-трафик выбранных программ. UDP блокируется.",
                    ))
                    .color(muted()),
                );
                ui.add_space(8.0);
                crate::ui::right_actions(ui, |ui| {
                    if pill(ui, "Запущенные приложения", 194.0, false).clicked()
                    {
                        picker.open(&routing.applications);
                    }
                    if pill(ui, "Выбрать файл (.exe)", 164.0, false).clicked() {
                        match select_application() {
                            Ok(Some(path)) => {
                                crate::running_apps::add_unique(&mut routing.applications, path)
                            }
                            Ok(None) => {}
                            Err(error) => notices.push((error, true)),
                        }
                    }
                });
                ui.add_space(8.0);
                let mut remove = None;
                surface(rail(), 9, 10).show(ui, |ui| {
                    ui.set_min_width(ui.available_width());
                    if routing.applications.is_empty() {
                        ui.label(RichText::new(tr("Приложения пока не выбраны")).color(muted()));
                    }
                    egui::ScrollArea::vertical()
                        .id_salt("tunnel-apps")
                        .max_height(132.0)
                        .show(ui, |ui| {
                            for (index, path) in routing.applications.iter().enumerate() {
                                ui.horizontal(|ui| {
                                    ui.add(
                                        egui::Label::new(
                                            path.file_name()
                                                .unwrap_or(path.as_os_str())
                                                .to_string_lossy(),
                                        )
                                        .truncate(),
                                    )
                                    .on_hover_text(path.display().to_string());
                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        if pill(ui, "×", 40.0, false)
                                            .on_hover_text("Убрать приложение")
                                            .clicked()
                                        {
                                            remove = Some(index);
                                        }
                                    });
                                });
                            }
                        });
                });
                if let Some(index) = remove {
                    routing.applications.remove(index);
                }
            }
        } else if routing.split {
            sites.show(ui, routing, notices);
        } else if !awg {
            let description = if routing.exclude_ru {
                "Весь IPv4-трафик, кроме исключений, идёт через VPN."
            } else {
                "Через VPN пойдёт весь IPv4-трафик устройства."
            };
            ui.label(RichText::new(tr(description)).color(muted()));
        }
    });
}
