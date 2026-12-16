use super::*;
use platform::{selected_screen, Screen};

pub(crate) const BANNER: Vec2 = vec2(580., 110.);
pub(crate) const PASSIVE: Vec2 = vec2(440., 110.);

fn popup_rect(bounds: Rect, full: bool, through: bool, dpi: f32) -> (Rect, f32) {
    if full {
        return (bounds, dpi);
    }
    let size = if through { PASSIVE } else { BANNER };
    let scale = dpi
        .min(bounds.width() / size.x)
        .min(bounds.height() / (size.y + 12.));
    let center = pos2(
        bounds.center().x,
        bounds.top() + (12. + size.y / 2.) * scale,
    );
    (Rect::from_center_size(center, size * scale), scale)
}

// All platforms use the same bounds for drawing, clicks, and optional pointer placement.
pub(crate) fn control(full: bool, preview: bool, rtl: bool, primary: bool) -> Rect {
    let dir = if rtl { -1. } else { 1. };
    let (x, y, w, h) = if full {
        (
            if preview {
                0.
            } else if primary {
                -85.
            } else {
                85.
            },
            156.,
            160.,
            41.,
        )
    } else if preview {
        (184., 0., 154., 42.)
    } else {
        (if primary { 76. } else { 202. }, 0., 118., 42.)
    };
    Rect::from_center_size(pos2(dir * x, y), vec2(w, h))
}

pub(crate) fn breath(elapsed: f32) -> f32 {
    (elapsed * std::f32::consts::TAU / 4.8).sin()
}

#[derive(Default)]
pub struct Popup {
    key: Option<Id>,
    #[cfg(windows)]
    windows: std::collections::HashMap<usize, crate::popup_win::Window>,
    last_move: [Option<u64>; 3],
}

// Match the original Tk window alpha for the entire reminder, including its controls.
fn opacity(full: bool) -> u32 {
    if full {
        93
    } else {
        100
    }
}
impl Popup {
    fn take_once(&mut self, mode: MouseMode, drink: bool, preview: bool, since: f64) -> bool {
        // An eye break can interrupt a water popup. Remember each separately.
        let slot = if preview { 2 } else { usize::from(drink) };
        let event = since.to_bits();
        if self.last_move[slot] == Some(event) {
            return false;
        }
        self.last_move[slot] = Some(event);
        mode == MouseMode::Move
    }
}
fn interactive(mouse: MouseMode, waiting: bool, paused: bool) -> bool {
    mouse != MouseMode::Through || waiting || paused
}

impl App {
    pub fn scan_monitors(&mut self, ctx: &Context, now: f64) {
        if now - self.scan < 4. {
            return;
        }
        self.scan = now;
        let scale = ctx.native_pixels_per_point().unwrap_or(1.);
        let mut screens = platform::monitors(scale);
        if screens.is_empty() {
            screens.push(Screen {
                id: "Display 1".into(),
                bounds: Rect::from_min_size(
                    Pos2::ZERO,
                    ctx.input(|i| i.viewport().monitor_size.unwrap_or(vec2(1024., 720.)))
                        * ctx.pixels_per_point(),
                ),
                scale,
            });
        }
        if self.monitors != screens {
            self.monitors = screens;
            self.popup.key = None;
            #[cfg(windows)]
            self.popup.windows.clear();
        }
    }
    pub fn overlays(&mut self, ctx: &Context, now: f64) {
        if self.preview.is_some_and(|(_, s)| now - s >= 8.) {
            self.preview = None;
        }
        let eye = self.timer.phase != Phase::Focus && self.cfg.overlay_on;
        let water = self.timer.due && self.cfg.water_overlay_on;
        if !eye && !water && self.preview.is_none() {
            self.popup = Popup::default();
            return;
        }
        self.scan_monitors(ctx, now);
        let preview = self.preview.is_some();
        let (drink, since) = self.preview.unwrap_or(if eye {
            (false, self.timer.since)
        } else {
            (true, self.timer.water_at)
        });
        let cfg = &self.cfg;
        let colors = palette(&cfg.theme);
        let ar = cfg.arabic;
        let tr = |s: &str| i18n::raw(ar, s).to_owned();
        let (style, screen, delay, mouse) = if drink {
            (
                &cfg.water_style,
                &cfg.water_monitor,
                cfg.water_full_sec,
                cfg.water_mouse,
            )
        } else {
            (
                &cfg.eye_style,
                &cfg.eye_monitor,
                cfg.eye_full_sec,
                cfg.eye_mouse,
            )
        };
        let full = full_screen(
            style,
            now - since,
            if preview { delay.min(3) } else { delay },
        );
        let wait = !preview && !drink && self.timer.phase == Phase::Waiting;
        let paused = !preview && !drink && !self.timer.running;
        let through = !interactive(mouse, wait, paused);
        let selected = selected_screen(&self.monitors, screen);
        let key = Id::new((
            drink,
            full,
            preview,
            since.to_bits(),
            selected,
            mouse.name(),
            through,
            ctx.zoom_factor().to_bits(),
        ));
        let opening = self.popup.key != Some(key);
        if opening {
            self.popup.key = Some(key);
            #[cfg(windows)]
            self.popup.windows.clear();
        }
        let title = if preview {
            "Reminder preview"
        } else if drink {
            "Time for water"
        } else if wait {
            "Ready for a break?"
        } else {
            "Look into the distance"
        };
        let detail = if preview {
            format!(
                "{}   •   {}",
                tr(if drink { "Hydration" } else { "Eye break" }),
                tr(if full { "Full screen" } else { "Small popup" })
            )
        } else if drink && ar {
            let n = cfg
                .history
                .get(&Local::now().date_naive().to_string())
                .copied()
                .unwrap_or_default()
                .glasses;
            format!("{} من {} أكواب اليوم", n, cfg.water_goal)
        } else if drink {
            format!(
                "{} of {} glasses today",
                cfg.history
                    .get(&Local::now().date_naive().to_string())
                    .copied()
                    .unwrap_or_default()
                    .glasses,
                cfg.water_goal
            )
        } else if wait {
            let duration = duration_text(cfg.duration(true), ar);
            if ar {
                format!("استراحة لمدة {duration}")
            } else {
                format!("Rest for {duration}")
            }
        } else {
            format!(
                "{}{}",
                if paused && ar {
                    "متوقف مؤقتًا   "
                } else if paused {
                    "Paused   "
                } else {
                    ""
                },
                clock(self.timer.left)
            )
        };
        let mut result = None;
        let take_once = opening && self.popup.take_once(mouse, drink, preview, since);
        let mut first = true;
        let primary = if preview {
            "Close preview"
        } else if drink {
            "Log a glass"
        } else if wait {
            "Start break"
        } else if paused {
            "Resume"
        } else {
            "Pause"
        };
        let secondary = if drink {
            if ar {
                format!("تأجيل {} د", cfg.snooze)
            } else {
                format!("Snooze {} min", cfg.snooze)
            }
        } else {
            tr("Skip break")
        };
        let hint = if preview {
            "Click-through preview · closes automatically"
        } else if drink {
            "Log a glass from Today or the tray"
        } else {
            "Click-through · controls on Today"
        };
        let bright = if colors.dark {
            colors.accent
        } else {
            colors.sky
        };
        let font = if full && !drink && !preview && !wait {
            if paused {
                56
            } else {
                100
            }
        } else {
            18
        };
        let primary_offset = control(full, preview, ar, true).center().to_vec2();
        for (index, display) in self.monitors.iter().enumerate() {
            if selected.is_some_and(|i| index != i) {
                continue;
            }
            let bounds = display.bounds;
            // Winit creates a viewport at the primary display's scale, then sizes it
            // at the destination display's scale. Positions use desktop pixels.
            #[cfg(not(windows))]
            let origin_scale = self.monitors[0].scale * ctx.zoom_factor();
            let (rect, scale) =
                popup_rect(bounds, full, through, display.scale * ctx.zoom_factor());
            let origin = rect.min;
            let size = rect.size() / scale;
            let take = first && take_once;
            first = false;
            let mut answer = None;
            #[cfg(windows)]
            {
                let body = crate::popup_win::Content {
                    title: tr(title),
                    detail: detail.clone(),
                    primary: tr(primary),
                    secondary: secondary.clone(),
                    hint: tr(hint),
                    full,
                    rtl: ar,
                    preview,
                    through,
                    font,
                    animate: full && !cfg.reduced_motion,
                    background: if full { c(0x05070b) } else { colors.overlay },
                    bright,
                    ink: colors.overlay,
                };
                use std::collections::hash_map::Entry;
                match self.popup.windows.entry(index) {
                    Entry::Occupied(entry) => answer = entry.get().update(body),
                    Entry::Vacant(entry) => {
                        match crate::popup_win::Window::new(rect, scale, take, opacity(full), body)
                        {
                            Ok(win) => {
                                entry.insert(win);
                            }
                            Err(e) => {
                                self.notice = format!(
                                    "{} {e}",
                                    if ar {
                                        "تعذر عرض التذكير"
                                    } else {
                                        "Could not display reminder"
                                    }
                                );
                                continue;
                            }
                        }
                    }
                }
            }
            #[cfg(not(windows))]
            {
                let builder = ViewportBuilder::default()
                    .with_title(tr("Eye Break"))
                    .with_transparent(true)
                    .with_position(origin / origin_scale)
                    .with_inner_size(size)
                    .with_decorations(false)
                    .with_resizable(false)
                    .with_always_on_top()
                    .with_active(take)
                    .with_mouse_passthrough(through)
                    .with_taskbar(false);
                ctx.show_viewport_immediate(
                    ViewportId::from_hash_of(("reminder", index, key)),
                    builder,
                    |sub, _| {
                        let background = if full {
                            Color32::from_rgba_unmultiplied(
                                5,
                                7,
                                11,
                                (opacity(true) * 255 / 100) as u8,
                            )
                        } else {
                            colors.overlay
                        };
                        CentralPanel::default()
                            .frame(Frame::none().fill(if full {
                                background
                            } else {
                                Color32::TRANSPARENT
                            }))
                            .show(sub, |ui| {
                                let mid = ui.max_rect().center();
                                let p = ui.painter();
                                let dir = if ar { -1. } else { 1. };
                                let (anchor, align) = if full {
                                    let center = mid - vec2(0., 145.);
                                    let t = if cfg.reduced_motion {
                                        0.
                                    } else {
                                        breath((now - since) as f32)
                                    };
                                    p.circle_filled(
                                        center,
                                        45. + t * 8.,
                                        background.lerp_to_gamma(bright, 0.15 + 0.03 * t),
                                    );
                                    p.circle_stroke(
                                        center,
                                        45. + t * 8.,
                                        (1.2, background.lerp_to_gamma(bright, 0.36)),
                                    );
                                    art::eye(p, center, 22., bright);
                                    (mid, Align2::CENTER_CENTER)
                                } else {
                                    let card = ui.max_rect().shrink2(vec2(10., 12.));
                                    p.rect_filled(card, 32., background);
                                    p.rect_stroke(
                                        card,
                                        32.,
                                        (1., background.lerp_to_gamma(bright, 0.25)),
                                    );
                                    let m = mid - vec2(dir * (card.width() / 2. - 39.), 0.);
                                    p.circle_filled(m, 25., background.lerp_to_gamma(bright, 0.13));
                                    art::eye(p, m, 15., bright);
                                    (
                                        m + vec2(dir * 38., 0.),
                                        if ar {
                                            Align2::RIGHT_CENTER
                                        } else {
                                            Align2::LEFT_CENTER
                                        },
                                    )
                                };
                                label(
                                    p,
                                    anchor
                                        - vec2(
                                            0.,
                                            if full {
                                                57.
                                            } else if through {
                                                21.
                                            } else {
                                                12.
                                            },
                                        ),
                                    align,
                                    title,
                                    if full { 38. } else { 18. },
                                    Color32::WHITE,
                                    true,
                                );
                                label(
                                    p,
                                    anchor
                                        + vec2(
                                            0.,
                                            if full {
                                                37.
                                            } else if through {
                                                0.
                                            } else {
                                                13.
                                            },
                                        ),
                                    align,
                                    &detail,
                                    if full { font as f32 } else { 15. },
                                    bright,
                                    true,
                                );
                                let btn = |primary| {
                                    control(full, preview, ar, primary).translate(mid.to_vec2())
                                };
                                if through {
                                    label(
                                        p,
                                        anchor + vec2(0., if full { 156. } else { 21. }),
                                        align,
                                        hint,
                                        13.,
                                        bright,
                                        false,
                                    )
                                } else if button(
                                    ui,
                                    "primary",
                                    btn(true),
                                    primary,
                                    bright,
                                    colors.overlay,
                                ) {
                                    answer = Some(true)
                                } else if (!preview
                                    && button(
                                        ui,
                                        "secondary",
                                        btn(false),
                                        &secondary,
                                        colors.overlay.lerp_to_gamma(bright, 0.18),
                                        Color32::WHITE,
                                    ))
                                    || sub.input(|i| {
                                        i.viewport().close_requested() || i.key_pressed(Key::Escape)
                                    })
                                {
                                    answer = Some(false)
                                }
                            });
                    },
                );
            }
            if take {
                let target = origin + (size * 0.5 + primary_offset) * scale;
                #[cfg(target_os = "macos")]
                platform::move_pointer(target, display.scale);
                #[cfg(not(target_os = "macos"))]
                platform::move_pointer(target);
            }
            if let Some(yes) = answer {
                result = Some(match (drink, yes) {
                    (true, true) => Action::Drink,
                    (true, false) => Action::Snooze,
                    (false, true) => Action::Toggle,
                    (false, false) => Action::Skip,
                });
            }
        }
        if let Some(a) = result {
            if preview {
                self.preview = None
            } else {
                self.act(ctx, a, now)
            }
            ctx.request_repaint();
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_move_once_even_if_popup_changes() {
        let mut popup = Popup::default();
        assert!(!popup.take_once(MouseMode::Keep, false, false, 1.));
        assert!(!popup.take_once(MouseMode::Through, false, false, 2.));
        assert!(popup.take_once(MouseMode::Move, false, false, 3.));
        assert!(!popup.take_once(MouseMode::Move, false, false, 3.));
        assert!(popup.take_once(MouseMode::Move, false, false, 4.));
        assert!(popup.take_once(MouseMode::Move, true, false, 5.));
        assert!(!popup.take_once(MouseMode::Move, false, false, 4.));
    }
    #[test]
    fn banner_is_top_center_on_scaled_and_offset_screens() {
        for x in [-1920., 0., 2560.] {
            let screen = Rect::from_min_size(pos2(x, -160.), vec2(1920., 1080.));
            for pass in [false, true] {
                let (r, s) = popup_rect(screen, false, pass, 1.5);
                assert_eq!(r.center().x, screen.center().x);
                assert_eq!(r.top(), screen.top() + 12. * s);
                assert!(screen.contains_rect(r));
            }
        }
    }
    #[test]
    fn animation_keeps_subpixel_motion() {
        let changes = (0..60)
            .filter(|i| breath(*i as f32 / 60.) != breath((*i + 1) as f32 / 60.))
            .count();
        assert_eq!(changes, 60);
    }
    #[test]
    fn original_window_alpha() {
        assert_eq!(opacity(true) * 255 / 100, 237);
        assert_eq!(opacity(false) * 255 / 100, 255);
    }
    #[test]
    fn start_and_resume_stay_clickable() {
        assert!(!interactive(MouseMode::Through, false, false));
        assert!(interactive(MouseMode::Through, true, false));
        assert!(interactive(MouseMode::Through, false, true));
        assert!(interactive(MouseMode::Keep, false, false));
    }
    #[test]
    fn monitor_identity_survives_reordering_and_missing_screens() {
        let display = |n| Screen {
            id: format!("Display {n}"),
            bounds: Rect::NOTHING,
            scale: 1.,
        };
        let screens = [display(2), display(1), display(3)];
        assert_eq!(selected_screen(&screens, "Display 3"), Some(2));
        assert_eq!(selected_screen(&screens, "Display 2"), Some(0));
        assert_eq!(selected_screen(&screens, "Display 4"), Some(0));
        assert_eq!(selected_screen(&screens, "Secondary"), Some(1));
        assert_eq!(selected_screen(&screens, "All monitors"), None);
    }
}
