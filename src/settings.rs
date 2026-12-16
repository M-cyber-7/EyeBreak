use super::*;
fn row(ui: &mut Ui, title: &str, f: impl FnOnce(&mut Ui)) {
    let ar = i18n::rtl(ui.ctx());
    ui.horizontal(|ui| {
        let (r, _) = ui.allocate_exact_size(vec2(177., 32.), Sense::hover());
        label(
            ui.painter(),
            if ar {
                r.right_center()
            } else {
                r.left_center()
            },
            if ar {
                Align2::RIGHT_CENTER
            } else {
                Align2::LEFT_CENTER
            },
            title,
            15.,
            ui_colors(ui).ink,
            false,
        );
        ui.push_id(title, f);
    });
}
fn number(ui: &mut Ui, n: &mut u32, min: u32, max: u32, unit: &str) {
    let ar = i18n::rtl(ui.ctx());
    ui.add_sized(
        [88., 33.],
        DragValue::new(n)
            .range(min..=max)
            .suffix(if ar {
                format!(" {}", i18n::text(ar, unit))
            } else {
                unit.into()
            })
            .speed(0.3),
    )
    .on_hover_text(i18n::text(ar, "Click to type or drag to adjust"));
}
fn switch(ui: &mut Ui, value: &mut bool, title: &str) {
    let (rect, response) = ui.allocate_exact_size(
        vec2(
            (64. + title.len() as f32 * 7.8).min(ui.available_width()),
            32.,
        ),
        Sense::click(),
    );
    if response.clicked() {
        *value = !*value;
    }
    let colors = ui_colors(ui);
    let a = ui.ctx().animate_bool(response.id, *value);
    let ar = i18n::rtl(ui.ctx());
    let anchor = if ar {
        rect.right_center()
    } else {
        rect.left_center()
    };
    let dir = if ar { -1. } else { 1. };
    let track = Rect::from_center_size(anchor + vec2(dir * 20., 0.), vec2(40., 23.));
    let p = ui.painter();
    p.rect_filled(
        track,
        12.,
        colors
            .card
            .lerp_to_gamma(colors.muted, 0.32)
            .lerp_to_gamma(colors.accent, a),
    );
    p.circle_filled(
        track.left_center() + vec2(11.5 + 17. * a, 0.),
        8.5,
        colors.card,
    );
    label(
        p,
        anchor + vec2(dir * 53., 0.),
        if ar {
            Align2::RIGHT_CENTER
        } else {
            Align2::LEFT_CENTER
        },
        title,
        15.,
        colors.ink,
        false,
    );
    response.on_hover_cursor(CursorIcon::PointingHand);
}
fn choice(ui: &mut Ui, s: &mut String, items: &[&str]) {
    let ar = i18n::rtl(ui.ctx());
    ComboBox::from_id_salt("options")
        .width(149.)
        .selected_text(i18n::text(ar, s))
        .show_ui(ui, |ui| {
            for item in items {
                ui.selectable_value(s, item.to_string(), i18n::text(ar, item));
            }
        });
}
fn ui_colors(ui: &Ui) -> Palette {
    ui.ctx()
        .data(|d| d.get_temp::<Palette>(Id::new("palette")))
        .unwrap_or_else(|| palette("Forest"))
}
fn heading(ui: &mut Ui, s: &str) {
    let colors = ui_colors(ui);
    ui.add_space(5.);
    ui.label(
        RichText::new(i18n::text(i18n::rtl(ui.ctx()), s))
            .font(FontId::new(22., FontFamily::Name("strong".into())))
            .color(colors.ink),
    );
}
fn capture(ui: &Ui) -> Option<Binding> {
    ui.input(|i| {
        i.events.iter().find_map(|event| {
            if let Event::Key {
                key,
                pressed: true,
                repeat: false,
                modifiers: m,
                ..
            } = event
            {
                let name = key.name().to_lowercase();
                let function =
                    name.starts_with('f') && name.len() > 1 && name[1..].parse::<u32>().is_ok();
                if !(function
                    || ((m.ctrl || m.shift || m.alt || m.mac_cmd)
                        && name.len() == 1
                        && name.as_bytes()[0].is_ascii_alphanumeric()))
                {
                    return None;
                }
                let mut labels = vec![];
                let mut keys = vec![];
                for (on, label, token) in [
                    (m.ctrl, "Ctrl", "<ctrl>"),
                    (m.shift, "Shift", "<shift>"),
                    (m.alt, "Alt", "<alt>"),
                    (m.mac_cmd, "Win", "<cmd>"),
                ] {
                    if on {
                        labels.push(label.to_owned());
                        keys.push(token.to_owned());
                    }
                }
                labels.push(name.to_uppercase());
                keys.push(if function { format!("<{name}>") } else { name });
                Some(Binding {
                    keys: keys.join("+"),
                    label: labels.join(" + "),
                })
            } else {
                None
            }
        })
    })
}
impl App {
    pub fn settings(&mut self, ui: &mut Ui, r: Rect, now: f64) {
        let colors = palette(&self.cfg.theme);
        ui.ctx()
            .data_mut(|d| d.insert_temp(Id::new("palette"), colors));
        ui.painter().rect_filled(r, 22., colors.card);
        let inner = r.shrink2(vec2(22., 23.));
        let ar = self.cfg.arabic;
        let side = Rect::from_min_size(
            if ar {
                inner.right_top() - vec2(145., 0.)
            } else {
                inner.min
            },
            vec2(155., inner.height()),
        );
        for (i, s) in ["Timers", "Reminders", "Sounds", "General", "Themes"]
            .iter()
            .enumerate()
        {
            let item = Rect::from_min_size(side.min + vec2(0., i as f32 * 53.), vec2(145., 43.));
            let active = self.section == i;
            if button(
                ui,
                s,
                item,
                s,
                if active { colors.pale } else { colors.card },
                if active { colors.accent } else { colors.muted },
            ) {
                self.section = i;
                self.capture = None;
            }
        }
        let lang = Rect::from_min_size(side.left_bottom() - vec2(0., 44.), vec2(145., 42.));
        if button(
            ui,
            "language",
            lang,
            if ar { "English" } else { "العربية" },
            colors.pale,
            colors.accent,
        ) {
            self.cfg.arabic = !ar;
            self.capture = None;
        }
        let x = if ar {
            side.left() - 19.
        } else {
            side.right() + 9.
        };
        ui.painter().line_segment(
            [pos2(x, inner.top()), pos2(x, inner.bottom())],
            (1., colors.pale),
        );
        let content = if ar {
            Rect::from_min_max(inner.min, pos2(x - 27., inner.bottom()))
        } else {
            Rect::from_min_max(pos2(x + 27., inner.top()), inner.max)
        };
        ui.allocate_new_ui(
            UiBuilder::new()
                .max_rect(content)
                .layout(Layout::top_down(if ar { Align::Max } else { Align::Min })),
            |ui| {
                ScrollArea::vertical()
                    .id_salt(self.section)
                    .auto_shrink([false, false])
                    .show(ui, |ui| self.settings_body(ui, now));
            },
        );
    }
    fn settings_body(&mut self, ui: &mut Ui, now: f64) {
        let colors = palette(&self.cfg.theme);
        let cfg = &mut self.cfg;
        let ar = cfg.arabic;
        let tr = |s: &str| i18n::text(ar, s);
        match self.section {
            0 => {
                heading(ui, "Eye breaks");
                row(ui, "Focus duration", |ui| {
                    number(ui, &mut cfg.work_min, 0, 180, " min");
                    number(ui, &mut cfg.work_sec, 0, 59, " sec");
                });
                row(ui, "Break duration", |ui| {
                    number(ui, &mut cfg.rest_min, 0, 180, " min");
                    number(ui, &mut cfg.rest_sec, 0, 59, " sec");
                });
                ui.weak(tr(
                    "Minimum 5 seconds. Changes apply next session or after reset.",
                ));
                switch(ui, &mut cfg.rest_manual, "Wait for me to start each break");
                ui.separator();
                heading(ui, "Hydration");
                switch(ui, &mut cfg.water_on, "Remind me to drink water");
                row(ui, "Remind every", |ui| {
                    number(ui, &mut cfg.water_every, 1, 480, " min")
                });
                row(ui, "Snooze for", |ui| {
                    number(ui, &mut cfg.snooze, 1, 60, " min")
                });
                row(ui, "Glass size", |ui| {
                    number(ui, &mut cfg.water_glass_ml, 50, 1000, " ml")
                });
                row(ui, "Daily goal", |ui| {
                    number(ui, &mut cfg.water_goal, 1, 30, " glasses");
                    ui.label(if ar {
                        i18n::visual(&format!("{} مل", cfg.water_goal * cfg.water_glass_ml))
                    } else {
                        format!("{} ml", cfg.water_goal * cfg.water_glass_ml)
                    });
                });
            }
            1 => {
                if ui
                    .horizontal(|ui| {
                        ui.selectable_value(&mut self.reminder_water, false, tr("Eye breaks"));
                        ui.selectable_value(&mut self.reminder_water, true, tr("Hydration"));
                        ui.add_space(8.);
                        ui.button(tr("Preview popup")).clicked()
                    })
                    .inner
                {
                    self.preview = Some((self.reminder_water, now));
                }
                ui.separator();
                let water = self.reminder_water;
                let (on, style, monitor, seconds, mouse) = if water {
                    (
                        &mut cfg.water_overlay_on,
                        &mut cfg.water_style,
                        &mut cfg.water_monitor,
                        &mut cfg.water_full_sec,
                        &mut cfg.water_mouse,
                    )
                } else {
                    (
                        &mut cfg.overlay_on,
                        &mut cfg.eye_style,
                        &mut cfg.eye_monitor,
                        &mut cfg.eye_full_sec,
                        &mut cfg.eye_mouse,
                    )
                };
                ui.push_id(water, |ui| {
                    switch(ui, on, "Show popup");
                    if !water {
                        switch(ui, &mut cfg.rest_manual, "Ask before starting the break");
                        if cfg.rest_manual {
                            ui.weak(tr("The countdown waits until you choose Start break."));
                        }
                    }
                    row(ui, "Show on", |ui| {
                        let screens = &self.monitors;
                        let selected = platform::selected_screen(screens, monitor);
                        let missing = !SCREENS.contains(&monitor.as_str())
                            && !screens.iter().any(|s| s.id == *monitor);
                        let current = if missing {
                            "Offline · using primary".into()
                        } else {
                            selected
                                .and_then(|i| screens.get(i).map(|s| s.label(i == 0, ar)))
                                .unwrap_or_else(|| monitor.clone())
                        };
                        ComboBox::from_id_salt("monitor")
                            .width(258.)
                            .selected_text(tr(&current))
                            .show_ui(ui, |ui| {
                                ui.selectable_value(
                                    monitor,
                                    "Primary".into(),
                                    tr("Follow primary screen"),
                                );
                                for (i, s) in screens.iter().enumerate() {
                                    ui.selectable_value(
                                        monitor,
                                        s.id.clone(),
                                        tr(&s.label(i == 0, ar)),
                                    );
                                }
                                ui.selectable_value(
                                    monitor,
                                    "All monitors".into(),
                                    tr("All monitors"),
                                );
                            });
                    });
                    row(ui, "Mouse", |ui| {
                        ComboBox::from_id_salt("mouse")
                            .width(220.)
                            .selected_text(tr(mouse.name()))
                            .show_ui(ui, |ui| {
                                for m in [MouseMode::Keep, MouseMode::Move, MouseMode::Through] {
                                    ui.selectable_value(mouse, m, tr(m.name()));
                                }
                            });
                    });
                    if *mouse == MouseMode::Through {
                        ui.weak(tr(if water {
                            "Use Today or the tray to log water. Set auto-snooze below."
                        } else {
                            "Clicks go to your apps. The Start prompt stays clickable."
                        }));
                    }
                    if *mouse == MouseMode::Move {
                        ui.weak(tr(
                            "Focuses the popup and moves the pointer to the main button.",
                        ));
                    }
                    row(ui, "Start as", |ui| {
                        if ui
                            .selectable_label(style != "Banner", tr("Full screen"))
                            .clicked()
                            && style == "Banner"
                        {
                            *style = "Full screen".into();
                        }
                        if ui
                            .selectable_label(style == "Banner", tr("Small popup"))
                            .clicked()
                        {
                            *style = "Banner".into();
                        }
                    });
                    if style != "Banner" {
                        let mut shrink = style == "Hybrid";
                        switch(ui, &mut shrink, "Shrink to a small popup automatically");
                        *style = if shrink { "Hybrid" } else { "Full screen" }.into();
                        if shrink {
                            row(ui, "Shrink after", |ui| number(ui, seconds, 1, 120, " sec"));
                        }
                    }
                    if water && style != "Full screen" {
                        row(ui, "Auto-snooze popup", |ui| {
                            number(ui, &mut cfg.water_banner_sec, 0, 600, " sec");
                            ui.weak(tr("0 keeps it open"));
                        });
                    }
                });
            }
            4 => {
                heading(ui, "Choose a theme");
                ui.weak(tr("Applies to the dashboard, settings and reminders."));
                ui.add_space(10.);
                let width = (ui.available_width() - 16.) * 0.5;
                for pair in THEMES.chunks(2) {
                    ui.horizontal(|ui| {
                        for name in pair {
                            let theme = palette(name);
                            let (r, resp) =
                                ui.allocate_exact_size(vec2(width, 142.), Sense::click());
                            let p = ui.painter();
                            p.rect_filled(r, 14., theme.bg);
                            let sky =
                                Rect::from_min_size(r.min + vec2(6., 6.), vec2(width - 12., 92.));
                            scene(p, sky, 0., theme);
                            label(
                                p,
                                sky.left_center() + vec2(9., 0.),
                                Align2::LEFT_CENTER,
                                "20:00",
                                21.,
                                theme.ink,
                                true,
                            );
                            label(
                                p,
                                r.left_bottom() + vec2(15., -22.),
                                Align2::LEFT_CENTER,
                                name,
                                16.,
                                theme.ink,
                                true,
                            );
                            if cfg.theme == *name {
                                p.rect_stroke(r.shrink(1.), 14., (2., colors.accent));
                                p.circle_filled(
                                    r.right_bottom() - vec2(22., 22.),
                                    6.,
                                    theme.accent,
                                );
                            } else if resp.hovered() {
                                p.rect_stroke(r.shrink(1.), 14., (1., colors.muted));
                            }
                            if resp.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                                cfg.theme = name.to_string();
                            }
                        }
                    });
                }
            }
            2 => {
                heading(ui, "Sound cues");
                switch(ui, &mut cfg.sound_on, "Play reminder sounds");
                row(ui, "Volume", |ui| {
                    ui.add(Slider::new(&mut cfg.volume, 0..=100).suffix("%"));
                });
                for (title, s) in [
                    ("Break starts", &mut cfg.sound_start),
                    ("Break ends", &mut cfg.sound_end),
                    ("Drink water", &mut cfg.sound_water),
                ] {
                    row(ui, title, |ui| {
                        choice(ui, s, &SOUNDS);
                        if ui.button(tr("Play")).clicked() {
                            platform::play(s, cfg.volume);
                        }
                    });
                }
            }
            _ => {
                heading(ui, "Desktop");
                switch(
                    ui,
                    &mut cfg.auto_start_timer,
                    "Start focus timer when I open Eye Break",
                );
                switch(
                    ui,
                    &mut cfg.run_at_startup,
                    "Launch and start timer at sign-in",
                );
                switch(ui, &mut cfg.always_on_top, "Keep dashboard on top");
                switch(ui, &mut cfg.reduced_motion, "Reduce motion");
                if self.shell.available() {
                    switch(
                        ui,
                        &mut cfg.close_to_tray,
                        "Keep running in the tray when closed",
                    );
                }
                ui.separator();
                heading(ui, "Shortcuts");
                ui.weak(tr("Space starts or pauses the timer on Today."));
                {
                    if ui.input(|i| i.key_pressed(Key::Escape)) {
                        self.capture = None;
                    }
                    if let Some(water) = self.capture {
                        if let Some(k) = capture(ui) {
                            if water {
                                cfg.hotkeys.drink = k
                            } else {
                                cfg.hotkeys.rest = k
                            }
                            self.capture = None;
                        }
                    }
                    for (water, title, b) in [
                        (false, "Take a break", &mut cfg.hotkeys.rest),
                        (true, "Log a glass", &mut cfg.hotkeys.drink),
                    ] {
                        row(ui, title, |ui| {
                            if ui
                                .button(tr(if self.capture == Some(water) {
                                    "Press shortcut..."
                                } else if b.label.is_empty() {
                                    "Set shortcut"
                                } else {
                                    &b.label
                                }))
                                .clicked()
                            {
                                self.capture = Some(water);
                            }
                            if ui.button(tr("Clear")).clicked() {
                                *b = Binding::default();
                                self.capture = None;
                            }
                        });
                    }
                    ui.weak(tr(
                        "Use a modifier with a letter or digit, or a function key. Esc cancels.",
                    ));
                }
                ui.add_space(12.);
                if ui.button(tr("Quit Eye Break")).clicked() {
                    self.act(ui.ctx(), Action::Quit, now)
                }
            }
        }
    }
}
