#![cfg_attr(windows, windows_subsystem = "windows")]
mod art;
mod i18n;
mod icon;
#[cfg(target_os = "macos")]
mod mac;
mod model;
mod platform;
#[cfg(windows)]
mod popup_win;
mod reminder;
mod settings;
use art::*;
use chrono::Local;
use eframe::egui::*;
use model::*;
use std::time::{Duration, Instant};

struct App {
    cfg: Config,
    timer: Timer,
    start: Instant,
    shell: platform::Shell,
    page: usize,
    section: usize,
    reminder_water: bool,
    capture: Option<bool>,
    preview: Option<(bool, f64)>,
    notice: String,
    readonly: bool,
    hidden: bool,
    quit: bool,
    monitors: Vec<platform::Screen>,
    popup: reminder::Popup,
    scan: f64,
}
fn setup(ctx: &Context) {
    let mut fonts = FontDefinitions::default();
    let base = FontFamily::Proportional;
    let strong = FontFamily::Name("strong".into());
    fonts
        .families
        .insert(strong.clone(), fonts.families[&base].clone());
    for (family, name, path) in [
        (base, "ui", "C:/Windows/Fonts/segoeui.ttf"),
        (strong, "bold", "C:/Windows/Fonts/seguisb.ttf"),
    ] {
        if let Ok(data) = std::fs::read(path) {
            fonts
                .font_data
                .insert(name.into(), FontData::from_owned(data));
            fonts
                .families
                .get_mut(&family)
                .unwrap()
                .insert(0, name.into());
        }
    }
    // Arabic presentation forms are missing from the bundled Latin font.
    for (face, win, linux) in [
        ("arabic", "tahoma.ttf", "DejaVuSans.ttf"),
        ("arabic-bold", "tahomabd.ttf", "DejaVuSans-Bold.ttf"),
    ] {
        let file = std::fs::read(format!("C:/Windows/Fonts/{win}"))
            .or_else(|_| {
                std::fs::read(if face == "arabic" {
                    "/System/Library/Fonts/Supplemental/Arial.ttf"
                } else {
                    "/System/Library/Fonts/Supplemental/Arial Bold.ttf"
                })
            })
            .or_else(|_| std::fs::read(format!("/usr/share/fonts/truetype/dejavu/{linux}")))
            .or_else(|_| std::fs::read(format!("/usr/share/fonts/dejavu/{linux}")));
        let mut fallback = fonts.families[&FontFamily::Proportional].clone();
        if let Ok(data) = file {
            fonts
                .font_data
                .insert(face.into(), FontData::from_owned(data));
            fallback.insert(0, face.into());
            for family in [FontFamily::Proportional, FontFamily::Name("strong".into())] {
                fonts.families.get_mut(&family).unwrap().push(face.into());
            }
        }
        fonts
            .families
            .insert(FontFamily::Name(face.into()), fallback);
    }
    ctx.set_fonts(fonts);

    ctx.style_mut(|s| {
        s.spacing.interact_size.y = 31.;
        s.spacing.item_spacing = vec2(8., 9.);
        s.text_styles
            .insert(TextStyle::Body, FontId::proportional(15.));
        s.text_styles
            .insert(TextStyle::Button, FontId::proportional(15.));
    });
}
impl App {
    fn new(cc: &eframe::CreationContext, startup: bool) -> Self {
        let ctx = &cc.egui_ctx;
        setup(ctx);
        let result = Config::load();
        let readonly = result.is_err();
        ctx.style_mut(|s| {
            s.animation_time = if result.as_ref().is_ok_and(|c| c.reduced_motion) {
                0.0
            } else {
                0.16
            }
        });
        let mut notice = if readonly {
            "Settings unreadable. Saving disabled to protect your file.".into()
        } else {
            String::new()
        };
        let cfg = result.unwrap_or_default();
        palette(&cfg.theme).apply(ctx);
        i18n::set(ctx, cfg.arabic);
        ctx.send_viewport_cmd(ViewportCommand::Title(
            i18n::raw(cfg.arabic, "Eye Break").into(),
        ));
        let shell = platform::Shell::new(cc, &cfg.hotkeys, cfg.arabic);
        if !shell.available() {
            notice = "Tray unavailable. Closing the window will exit.".into();
        }
        let timer = Timer::new(&cfg, 0., cfg.auto_start_timer || startup);
        let hidden = startup && shell.available();
        Self {
            cfg,
            timer,
            start: Instant::now(),
            shell,
            page: 0,
            section: 0,
            reminder_water: false,
            capture: None,
            preview: None,
            notice,
            readonly,
            hidden,
            quit: false,
            monitors: vec![],
            popup: Default::default(),
            scan: -10.,
        }
    }
    fn play(&self, s: &str) {
        if self.cfg.sound_on {
            platform::play(s, self.cfg.volume)
        }
    }
    fn act(&mut self, ctx: &Context, a: Action, now: f64) {
        match a {
            Action::Show => {
                self.hidden = false;
                ctx.send_viewport_cmd(ViewportCommand::Visible(true));
                ctx.send_viewport_cmd(ViewportCommand::Minimized(false));
                ctx.send_viewport_cmd(ViewportCommand::Focus);
            }
            Action::Quit => {
                self.quit = true;
                ctx.send_viewport_cmd(ViewportCommand::Close);
            }
            _ => {
                if let Some(s) = self.timer.act(&mut self.cfg, now, a) {
                    self.play(&s)
                }
            }
        }
    }
    fn dashboard(&mut self, ui: &mut Ui, r: Rect, now: f64) {
        let t = &self.timer;
        let cfg = &self.cfg;
        let ar = cfg.arabic;
        let lead = if ar {
            Align2::RIGHT_CENTER
        } else {
            Align2::LEFT_CENTER
        };
        let trailing = if ar {
            Align2::LEFT_CENTER
        } else {
            Align2::RIGHT_CENTER
        };
        let side = |r: Rect, offset: f32, y: f32, right: bool| {
            pos2(
                if right {
                    r.right() - offset
                } else {
                    r.left() + offset
                },
                r.top() + y,
            )
        };
        let colors = palette(&cfg.theme);
        let day = cfg
            .history
            .get(&Local::now().date_naive().to_string())
            .copied()
            .unwrap_or_default();
        let p = ui.painter().clone();
        let h = (r.height() * 0.545).clamp(274., 400.);
        let hero = Rect::from_min_size(r.min, vec2(r.width(), h));
        let time = if cfg.reduced_motion { 0. } else { now as f32 };
        scene(&p, hero, time, colors);
        let origin = r.min + vec2(34., 0.);
        let at = |x: f32, y: f32| origin + vec2(x, y * h);
        let focus = t.phase == Phase::Focus;
        let waiting = t.phase == Phase::Waiting;
        let status = if waiting {
            "BREAK DUE"
        } else if !t.running && t.left < t.total {
            "PAUSED"
        } else if focus {
            "FOCUS TIMER"
        } else {
            "EYE BREAK"
        };
        p.circle_filled(at(if ar { 268. } else { 5. }, 0.15), 5., colors.accent);
        label(
            &p,
            at(if ar { 252. } else { 21. }, 0.15),
            lead,
            status,
            13.,
            colors.accent,
            true,
        );
        label(
            &p,
            at(if ar { 275. } else { -4. }, 0.365),
            lead,
            clock(if waiting { cfg.duration(true) } else { t.left }),
            (h * 0.285).min(93.),
            colors.ink,
            true,
        );
        let desc = if focus && ar {
            format!(
                "استراحة لمدة {} بعد كل جلسة تركيز",
                duration_text(cfg.duration(true), ar)
            )
        } else if focus {
            format!(
                "{} break after each focus session",
                duration_text(cfg.duration(true), ar)
            )
        } else if waiting {
            "Start when you're ready".into()
        } else {
            "Relax your eyes and look into the distance".into()
        };
        label(
            &p,
            at(if ar { 273. } else { 0. }, 0.565),
            lead,
            desc,
            15.,
            colors.muted,
            false,
        );
        let bar = Rect::from_min_size(at(0., 0.66), vec2(273., 5.));
        p.rect_filled(bar, 3., colors.sky.lerp_to_gamma(colors.accent, 0.23));
        let progress = if waiting { 1. } else { 1. - t.left / t.total };
        p.rect_filled(
            Rect::from_min_size(bar.min, vec2(bar.width() * progress as f32, 5.)),
            3.,
            colors.accent,
        );
        let btn =
            |x, w| Rect::from_min_size(at(if ar { 351. - x - w } else { x }, 0.755), vec2(w, 44.));
        let mut action = None;
        let text = if waiting {
            "Start break"
        } else if t.running {
            "Ⅱ   Pause"
        } else if t.left < t.total {
            "▶   Resume"
        } else {
            "▶   Start focus"
        };
        if button(ui, "start", btn(0., 137.), text, colors.accent, colors.card) {
            action = Some(Action::Toggle)
        }
        if button(
            ui,
            "rest",
            btn(146., 130.),
            if focus { "Break now" } else { "Skip break" },
            colors.card,
            colors.ink,
        ) {
            action = Some(if focus { Action::Rest } else { Action::Skip })
        }
        if button(
            ui,
            "reset",
            btn(285., 66.),
            "Reset",
            colors.pale,
            colors.accent,
        ) {
            action = Some(Action::Reset)
        }
        let top = hero.bottom() + 18.;
        let card = |x1, x2| Rect::from_min_max(pos2(x1, top), pos2(x2, r.bottom()));
        let water = card(r.left(), r.center().x - 9.);
        let stats = card(r.center().x + 9., r.right());
        let (water, stats) = if ar { (stats, water) } else { (water, stats) };
        for (rect, title) in [(water, "Hydration"), (stats, "Eye breaks")] {
            p.rect_filled(rect, 20., colors.card);
            p.rect_stroke(rect, 20., (1., colors.pale));
            let m = side(rect, 40., 36., ar);
            let is_water = rect == water;
            p.circle_filled(m, 18., if is_water { colors.water } else { colors.pale });
            if is_water {
                p.circle_filled(m + vec2(0., 3.), 7., colors.blue);
                p.add(Shape::convex_polygon(
                    vec![m - vec2(0., 11.), m + vec2(6.4, 0.), m + vec2(-6.4, 0.)],
                    colors.blue,
                    Stroke::NONE,
                ));
            } else {
                eye(&p, m, 11., colors.accent);
            }
            label(
                &p,
                side(rect, 69., 36., ar),
                lead,
                title,
                19.,
                colors.ink,
                true,
            );
        }
        let wp = |x, y| water.min + vec2(x, y * water.height());
        let next = if !cfg.water_on {
            "Off".into()
        } else if t.due {
            "Drink now".into()
        } else {
            if ar {
                format!("التالي بعد {}", clock(t.water_at - now))
            } else {
                format!("Next in {}", clock(t.water_at - now))
            }
        };
        label(
            &p,
            side(water, 22., 36., !ar),
            trailing,
            next,
            14.,
            colors.blue,
            true,
        );
        label(
            &p,
            side(water, 23., water.height() * 0.37, ar),
            lead,
            format!("{} / {}", day.glasses, cfg.water_goal),
            30.,
            colors.ink,
            true,
        );
        label(
            &p,
            side(water, 22., water.height() * 0.37, !ar),
            trailing,
            if ar {
                format!(
                    "{} مل اليوم",
                    day.glasses as u64 * cfg.water_glass_ml as u64
                )
            } else {
                format!(
                    "{} ml today",
                    day.glasses as u64 * cfg.water_glass_ml as u64
                )
            },
            15.,
            colors.muted,
            false,
        );
        let step = (water.width() - 44.) / cfg.water_goal as f32;
        for i in 0..cfg.water_goal {
            let b = Rect::from_min_size(
                wp(
                    22. + step * (if ar { cfg.water_goal - i - 1 } else { i }) as f32,
                    0.526,
                ),
                vec2(step * 0.86, water.height() * 0.136),
            );
            p.rect_filled(b, 6., colors.water);
            let fill = if cfg.reduced_motion {
                (i < day.glasses) as u8 as f32
            } else {
                ui.ctx()
                    .animate_bool_with_time(ui.id().with(("water", i)), i < day.glasses, 0.32)
            };
            if fill > 0. {
                p.rect_filled(
                    Rect::from_min_max(b.left_bottom() - vec2(0., b.height() * fill), b.max),
                    6.,
                    c(0x5ba8cb),
                );
            }
        }
        let y = water.bottom() - 62.;
        let log = Rect::from_min_size(
            pos2(water.left() + if ar { 121. } else { 22. }, y),
            vec2(water.width() - 143., 42.),
        );
        if button(
            ui,
            "log",
            log,
            &if ar {
                format!("+ تسجيل {} مل", cfg.water_glass_ml)
            } else {
                format!("+   Log {} ml", cfg.water_glass_ml)
            },
            colors.water,
            colors.blue,
        ) {
            action = Some(Action::Drink)
        }
        if button(
            ui,
            "undo",
            Rect::from_min_size(
                if ar {
                    pos2(water.left() + 22., y)
                } else {
                    log.right_top() + vec2(8., 0.)
                },
                vec2(91., 42.),
            ),
            if t.due { "Snooze" } else { "Undo" },
            colors.bg,
            colors.muted,
        ) {
            action = Some(if t.due { Action::Snooze } else { Action::Undo })
        }
        label(
            &p,
            side(stats, 22., 36., !ar),
            trailing,
            "Last 7 days",
            14.,
            colors.muted,
            false,
        );
        label(
            &p,
            side(stats, 23., stats.height() * 0.365, ar),
            lead,
            if ar {
                format!("{} اليوم", day.breaks)
            } else {
                format!("{} today", day.breaks)
            },
            26.,
            colors.ink,
            true,
        );
        label(
            &p,
            side(stats, 22., stats.height() * 0.365, !ar),
            trailing,
            if ar {
                format!("تم تخطي {}", day.skipped)
            } else {
                format!("{} skipped", day.skipped)
            },
            14.,
            colors.muted,
            false,
        );
        let days: Vec<_> = (0..7)
            .rev()
            .map(|i| {
                let d = Local::now().date_naive() - chrono::Duration::days(i);
                (
                    d,
                    cfg.history.get(&d.to_string()).copied().unwrap_or_default(),
                )
            })
            .collect();
        let peak = days.iter().map(|(_, d)| d.breaks).max().unwrap().max(1);
        let step = (stats.width() - 38.) / 7.;
        for (i, (date, d)) in days.iter().enumerate() {
            let x = stats.left() + 19. + step * ((if ar { 6 - i } else { i }) as f32 + 0.5);
            let base = stats.bottom() - 47.;
            let height = stats.height() * 0.30;
            let b = Rect::from_min_size(pos2(x - 12., base - height), vec2(24., height));
            p.rect_filled(b, 7., colors.pale);
            let a = if cfg.reduced_motion {
                1.
            } else {
                (time * 2.).min(1.)
            };
            p.rect_filled(
                Rect::from_min_max(
                    b.left_bottom()
                        - vec2(0., 4. + a * (height - 4.) * d.breaks as f32 / peak as f32),
                    b.max,
                ),
                6.,
                if i == 6 {
                    colors.accent
                } else {
                    colors.accent.lerp_to_gamma(colors.card, 0.46)
                },
            );
            label(
                &p,
                pos2(x, base + 22.),
                Align2::CENTER_CENTER,
                date.format("%a"),
                if ar { (step / 3.9).min(13.) } else { 13. },
                if i == 6 { colors.accent } else { colors.muted },
                i == 6,
            );
            ui.interact(b.expand(5.), ui.id().with(("chart", i)), Sense::hover())
                .on_hover_text(if ar {
                    i18n::visual(&format!(
                        "{date}  •  الاستراحات: {}، التخطي: {}، الأكواب: {}",
                        d.breaks, d.skipped, d.glasses
                    ))
                } else {
                    format!(
                        "{}   •   {} breaks, {} skipped, {} glasses",
                        date, d.breaks, d.skipped, d.glasses
                    )
                });
        }
        if !self.hidden
            && ui.input(|i| i.focused && i.key_pressed(Key::Space))
            && !ui.ctx().wants_keyboard_input()
        {
            action = Some(Action::Toggle)
        }
        if let Some(a) = action {
            self.act(ui.ctx(), a, now)
        }
    }
}
fn duration_text(t: f64, ar: bool) -> String {
    let s = t as u32;
    if s < 60 {
        if ar {
            format!("{s} ثانية")
        } else {
            format!("{s} sec")
        }
    } else if s.is_multiple_of(60) {
        if ar {
            format!("{} د", s / 60)
        } else {
            format!("{} min", s / 60)
        }
    } else {
        clock(t)
    }
}
impl eframe::App for App {
    fn update(&mut self, ctx: &Context, _: &mut eframe::Frame) {
        let now = self.start.elapsed().as_secs_f64();
        let before = self.cfg.clone();
        let colors = palette(&self.cfg.theme);
        if self.page == 1 && self.section == 1 {
            self.scan_monitors(ctx, now);
        }
        let previous = self.timer.phase;
        if ctx.input(|i| i.viewport().close_requested())
            && !self.quit
            && self.cfg.close_to_tray
            && self.shell.available()
        {
            ctx.send_viewport_cmd(ViewportCommand::CancelClose);
            self.hidden = true;
        }
        if self.hidden && (now < 0.5 || ctx.input(|i| i.viewport().close_requested())) {
            ctx.send_viewport_cmd(ViewportCommand::Visible(false));
        }
        for sound in self.timer.tick(&mut self.cfg, now) {
            self.play(&sound)
        }
        for event in self.shell.poll() {
            match event {
                Ok(a) => self.act(ctx, a, now),
                Err(e) => self.notice = e,
            }
        }
        if self.timer.phase != previous && self.timer.phase != Phase::Focus && !self.cfg.overlay_on
        {
            self.page = 0;
            self.act(ctx, Action::Show, now);
        }
        if !self.hidden {
            CentralPanel::default()
                .frame(Frame::none().fill(colors.bg))
                .show(ctx, |ui| {
                    let width = ui.max_rect().width().min(1150.);
                    let r = Rect::from_center_size(
                        ui.max_rect().center(),
                        vec2(width - 56., ui.max_rect().height() - 40.),
                    );
                    let ar = self.cfg.arabic;
                    let m = pos2(
                        if ar { r.right() - 21. } else { r.left() + 21. },
                        r.top() + 22.,
                    );
                    ui.painter().circle_filled(m, 21., colors.ink);
                    eye(ui.painter(), m, 14., colors.pale);
                    label(
                        ui.painter(),
                        m + vec2(if ar { -34. } else { 34. }, -1.),
                        if ar {
                            Align2::RIGHT_CENTER
                        } else {
                            Align2::LEFT_CENTER
                        },
                        "Eye Break",
                        24.,
                        colors.ink,
                        true,
                    );
                    let nav = Rect::from_center_size(pos2(r.center().x, m.y), vec2(224., 44.));
                    ui.painter().rect_filled(nav, 22., colors.pale);
                    for (i, s) in ["Today", "Settings"].iter().enumerate() {
                        let active = self.page == i;
                        if button(
                            ui,
                            s,
                            Rect::from_min_size(
                                nav.min + vec2(4. + (if ar { 1 - i } else { i }) as f32 * 108., 4.),
                                vec2(108., 36.),
                            ),
                            s,
                            if active { colors.card } else { colors.pale },
                            if active { colors.ink } else { colors.muted },
                        ) {
                            self.page = i;
                            self.capture = None;
                        }
                    }
                    label(
                        ui.painter(),
                        pos2(if ar { r.left() } else { r.right() }, m.y),
                        if ar {
                            Align2::LEFT_CENTER
                        } else {
                            Align2::RIGHT_CENTER
                        },
                        i18n::date(ar),
                        15.,
                        colors.muted,
                        true,
                    );
                    let mut body = Rect::from_min_max(r.min + vec2(0., 65.), r.max);
                    if !self.notice.is_empty() {
                        label(
                            ui.painter(),
                            body.left_bottom(),
                            Align2::LEFT_BOTTOM,
                            &self.notice,
                            14.,
                            if colors.dark {
                                c(0xffac87)
                            } else {
                                c(0x9d442a)
                            },
                            false,
                        );
                        body.max.y -= 28.;
                    }
                    if self.page == 0 {
                        self.dashboard(ui, body, now)
                    } else {
                        self.settings(ui, body, now)
                    }
                });
        }
        self.overlays(ctx, now);
        if before != self.cfg {
            if before.arabic != self.cfg.arabic {
                i18n::set(ctx, self.cfg.arabic);
                ctx.send_viewport_cmd(ViewportCommand::Title(
                    i18n::raw(self.cfg.arabic, "Eye Break").into(),
                ));
                self.shell.language(self.cfg.arabic);
                ctx.request_repaint();
            }
            if before.theme != self.cfg.theme {
                palette(&self.cfg.theme).apply(ctx);
                ctx.request_repaint();
            }
            if before.reduced_motion != self.cfg.reduced_motion {
                ctx.style_mut(|s| {
                    s.animation_time = if self.cfg.reduced_motion { 0.0 } else { 0.16 }
                });
            }
            if before.run_at_startup != self.cfg.run_at_startup {
                if let Err(e) = platform::startup(self.cfg.run_at_startup) {
                    self.cfg.run_at_startup = before.run_at_startup;
                    self.notice = format!("Startup setting failed: {e}");
                }
            }
            if before.hotkeys != self.cfg.hotkeys {
                self.notice.clear();
                self.shell.bind(&self.cfg.hotkeys);
            }
            if before.water_every != self.cfg.water_every || before.water_on != self.cfg.water_on {
                self.timer.water_reset(&self.cfg, now)
            }
            if self.timer.phase == Phase::Focus
                && !self.timer.running
                && self.timer.left == self.timer.total
            {
                self.timer.total = self.cfg.duration(false);
                self.timer.left = self.timer.total;
            }
            if !self.readonly {
                if let Err(e) = self.cfg.save() {
                    self.notice = format!("Could not save: {e}")
                }
            }
        }
        if before.always_on_top != self.cfg.always_on_top || now < 0.2 {
            ctx.send_viewport_cmd(ViewportCommand::WindowLevel(if self.cfg.always_on_top {
                WindowLevel::AlwaysOnTop
            } else {
                WindowLevel::Normal
            }));
        }
        let animate = !self.cfg.reduced_motion
            && ((self.page == 0
                && !self.hidden
                && ctx.input(|i| i.viewport().minimized != Some(true)))
                || self.timer.phase != Phase::Focus);
        ctx.request_repaint_after(Duration::from_millis(if animate { 20 } else { 180 }));
    }
}
fn main() {
    std::panic::set_hook(Box::new(|info| report(&info.to_string())));
    if let Err(e) = run() {
        report(&e.to_string())
    }
}
fn report(msg: &str) {
    let dir = model::folder();
    let _ = std::fs::create_dir_all(&dir);
    let _ = std::fs::write(dir.join("error.log"), msg);
    eprintln!("{msg}");
}
fn run() -> eframe::Result<()> {
    let Ok(_lock) = std::net::TcpListener::bind(("127.0.0.1", 47653)) else {
        #[cfg(windows)]
        unsafe {
            use windows_sys::Win32::UI::WindowsAndMessaging::*;
            let ar = Config::load().is_ok_and(|cfg| cfg.arabic);
            let message = if ar {
                "التطبيق قيد التشغيل أو المنفذ 47653 مشغول. تحقق من أيقونة التطبيق بجوار الساعة."
            } else {
                "Eye Break is already running or port 47653 is busy. Check the system tray."
            };
            let wide = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<_>>();
            MessageBoxW(
                std::ptr::null_mut(),
                wide(message).as_ptr(),
                wide(i18n::raw(ar, "Eye Break")).as_ptr(),
                MB_OK | if ar { MB_RTLREADING | MB_RIGHT } else { 0 },
            );
        }
        return Ok(());
    };
    let startup = std::env::args().any(|s| s == "--startup");
    let options = eframe::NativeOptions {
        viewport: ViewportBuilder::default()
            .with_transparent(!cfg!(windows))
            .with_inner_size([940., 692.])
            .with_min_inner_size([790., 630.])
            .with_icon(platform::icon()),
        centered: true,
        ..Default::default()
    };
    eframe::run_native(
        "Eye Break",
        options,
        Box::new(move |cc| Ok(Box::new(App::new(cc, startup)))),
    )
}
