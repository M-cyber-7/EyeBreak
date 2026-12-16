use eframe::egui::*;
pub const fn c(n: u32) -> Color32 {
    Color32::from_rgb((n >> 16) as u8, (n >> 8) as u8, n as u8)
}
#[derive(Clone, Copy)]
pub struct Palette {
    pub bg: Color32,
    pub card: Color32,
    pub ink: Color32,
    pub accent: Color32,
    pub muted: Color32,
    pub pale: Color32,
    pub blue: Color32,
    pub water: Color32,
    pub sky: Color32,
    pub hills: [Color32; 5],
    pub dark: bool,
    pub overlay: Color32,
}
pub fn palette(name: &str) -> Palette {
    let [bg, card, ink, accent, muted, pale, blue, water, sky, far, mid, near, front, base, overlay] =
        match name {
            "Ocean" => [
                0xf0f6fa, 0xffffff, 0x12394e, 0x146581, 0x496b7d, 0xd9edf5, 0x225ba4, 0xe1edfc,
                0xdbeff8, 0xb2d4e2, 0x80b6ca, 0x5596b2, 0x276585, 0x1c4965, 0x13394e,
            ],
            "Sunset" => [
                0xfcf5ee, 0xfffdfa, 0x542d35, 0x9d463f, 0x835b5b, 0xf9e1d6, 0x6c528f, 0xeee8f9,
                0xffe5ce, 0xeebda1, 0xd99281, 0xbe746d, 0x894f59, 0x5b3748, 0x532f3b,
            ],
            "Midnight" => [
                0x101421, 0x1c2336, 0xeff2ff, 0xb4bfff, 0xb3bfd8, 0x2e3856, 0x8dd6f4, 0x233e58,
                0x232d4b, 0x5f6697, 0x444f7b, 0x353e68, 0x222844, 0x151931, 0x1c233d,
            ],
            _ => [
                0xf5f6f0, 0xffffff, 0x173f36, 0x21634f, 0x597369, 0xe3eee5, 0x286c90, 0xe0f2fb,
                0xe3f0df, 0xb9d6b1, 0x88b899, 0x55987d, 0x296952, 0x184f42, 0x173f36,
            ],
        }
        .map(c);
    Palette {
        bg,
        card,
        ink,
        accent,
        muted,
        pale,
        blue,
        water,
        sky,
        hills: [far, mid, near, front, base],
        dark: name == "Midnight",
        overlay,
    }
}
impl Palette {
    pub fn apply(self, ctx: &Context) {
        let mut v = if self.dark {
            Visuals::dark()
        } else {
            Visuals::light()
        };
        v.override_text_color = Some(self.ink);
        v.panel_fill = self.bg;
        v.window_fill = self.card;
        v.selection.bg_fill = self.pale.lerp_to_gamma(self.accent, 0.24);
        v.selection.stroke = Stroke::new(1_f32, self.ink);
        v.widgets.inactive.bg_fill = self.pale;
        v.widgets.inactive.weak_bg_fill = self.pale;
        v.widgets.hovered.weak_bg_fill = self.pale.lerp_to_gamma(self.accent, 0.15);
        v.widgets.active.bg_fill = self.accent;
        v.widgets.inactive.rounding = 8.0.into();
        v.widgets.hovered.rounding = 8.0.into();
        ctx.set_visuals(v);
    }
}
pub fn label(
    p: &Painter,
    x: Pos2,
    a: Align2,
    s: impl ToString,
    size: f32,
    col: Color32,
    bold: bool,
) {
    let text = crate::i18n::text(crate::i18n::rtl(p.ctx()), &s.to_string());
    let arabic = text
        .chars()
        .any(|ch| ('\u{fe70}'..='\u{feff}').contains(&ch));
    p.text(
        x,
        a,
        text,
        FontId::new(
            size,
            if arabic {
                FontFamily::Name(if bold { "arabic-bold" } else { "arabic" }.into())
            } else if bold {
                FontFamily::Name("strong".into())
            } else {
                FontFamily::Proportional
            },
        ),
        col,
    );
}
pub fn eye(p: &Painter, m: Pos2, r: f32, col: Color32) {
    for side in [-1., 1.] {
        p.add(Shape::line(
            (0..=32)
                .map(|i| {
                    let t = i as f32 / 16. - 1.;
                    m + vec2(t, side * 0.62 * (1. - t * t)) * r
                })
                .collect(),
            Stroke::new(r * 0.14, col),
        ));
    }
    p.circle_filled(m, r * 0.33, col);
}
pub fn button(ui: &mut Ui, id: &str, r: Rect, s: &str, fill: Color32, ink: Color32) -> bool {
    let resp = ui
        .interact(r, ui.id().with(id), Sense::click())
        .on_hover_cursor(CursorIcon::PointingHand);
    let a = ui.ctx().animate_bool_with_time(
        resp.id.with("hover"),
        resp.hovered() || resp.has_focus(),
        0.14,
    );
    let p = ui.painter();
    p.rect_filled(
        r,
        r.height().min(44.) * 0.45,
        fill.lerp_to_gamma(
            ink,
            if resp.is_pointer_button_down_on() {
                0.18
            } else {
                a * 0.09
            },
        ),
    );
    if resp.has_focus() {
        p.rect_stroke(r.expand(2.), 22., (1., ink));
    }
    label(p, r.center(), Align2::CENTER_CENTER, s, 15., ink, true);
    resp.clicked()
}
fn band(
    p: &Painter,
    r: Rect,
    start: f32,
    end: f32,
    col: Color32,
    top: impl Fn(f32) -> f32,
    bottom: impl Fn(f32) -> f32,
) {
    let mut mesh = Mesh::default();
    for i in 0..=140 {
        let x = start + (end - start) * i as f32 / 140.;
        for y in [top(x), bottom(x)] {
            mesh.colored_vertex(r.min + vec2(x * r.width(), y * r.height()), col);
        }
        if i > 0 {
            let j = i * 2;
            mesh.add_triangle(j - 2, j - 1, j);
            mesh.add_triangle(j, j - 1, j + 1);
        }
    }
    p.add(mesh);
}
fn pine(p: &Painter, b: Pos2, h: f32, col: Color32) {
    p.line_segment([b, b - vec2(0., h * 0.75)], (h * 0.047, col));
    for i in 0..4 {
        let y = i as f32 * 0.166;
        let w = h * (0.103 + y * 0.22);
        let t = b - vec2(0., h * (1. - y));
        p.add(Shape::convex_polygon(
            vec![t, t + vec2(w, h * 0.39), t + vec2(-w, h * 0.39)],
            col,
            Stroke::NONE,
        ));
    }
}
pub fn scene(p: &Painter, r: Rect, time: f32, colors: Palette) {
    let p = &p.with_clip_rect(r.intersect(p.clip_rect()));
    let sky = colors.sky;
    let [far, mid_color, near, trees, base] = colors.hills;
    p.rect_filled(r, 24., sky);
    let pt = |x: f32, y: f32| r.min + vec2(x * r.width(), y * r.height());
    let sun = pt(0.765, 0.325);
    for (radius, color) in [
        (
            0.235,
            if colors.dark {
                c(0x343f65)
            } else {
                sky.lerp_to_gamma(c(0xffdc82), 0.17)
            },
        ),
        (
            0.184,
            if colors.dark {
                c(0x48547c)
            } else {
                sky.lerp_to_gamma(c(0xffdc82), 0.38)
            },
        ),
        (
            0.136,
            if colors.dark {
                c(0xffefc9)
            } else {
                c(0xffbe5c)
            },
        ),
    ] {
        p.circle_filled(sun, r.height() * radius, color);
    }
    if colors.dark {
        for i in 0..32 {
            let m = pt(
                0.46 + (i * 37 % 51) as f32 * 0.01,
                0.045 + (i * 23 % 35) as f32 * 0.01,
            );
            p.circle_filled(m, 1. + 0.35 * (time + i as f32).sin(), colors.ink);
        }
    }
    let cloud = if colors.dark {
        c(0x66759d)
    } else {
        c(0xfffdf0)
    };
    for (x, y, w) in [(0.55, 0.24, 0.09), (0.87, 0.185, 0.07), (0.71, 0.405, 0.08)] {
        let m = pt(x + 0.017 * (time * 0.21 + x * 17.).sin(), y);
        let w = w * r.width();
        for (dx, z) in [(0., 0.105), (-0.18, 0.068), (0.14, 0.072)] {
            p.circle_filled(m + vec2(dx * w, 0.), w * z, cloud);
        }
        p.rect_filled(
            Rect::from_center_size(m + vec2(0., w * 0.056), vec2(w * 0.86, w * 0.105)),
            8.,
            cloud,
        );
    }
    for (i, (x, y)) in [(0.62, 0.32), (0.65, 0.275), (0.667, 0.34)]
        .into_iter()
        .enumerate()
    {
        let b = pt(x + 0.012 * (time * 0.32).sin(), y);
        let flap = 3. + 1.7 * (time * 2. + i as f32).sin();
        p.add(Shape::line(
            vec![
                b + vec2(-7., -flap),
                b + vec2(-3., -flap * 0.8),
                b,
                b + vec2(3., -flap * 0.8),
                b + vec2(7., -flap),
            ],
            (1.55, colors.accent),
        ));
    }
    let back = |x: f32| 0.53 + 0.065 * (x * 21. - 1.).sin() + 0.028 * (x * 42.).cos() - 0.115 * x;
    band(p, r, 0.38, 1., far, back, |_| 1.);
    let mid = |x: f32| 0.57 + 0.089 * (x * 14. + 3.4).sin() + 0.022 * (x * 30.).sin();
    band(p, r, 0.37, 1., mid_color, mid, |_| 1.);
    for i in 0..90 {
        let x = 0.39 + i as f32 * 0.0069;
        pine(
            p,
            pt(x, mid(x) + 0.01),
            5. + (i * 31 % 13) as f32,
            mid_color,
        );
    }
    band(
        p,
        r,
        0.39,
        1.,
        mid_color.lerp_to_gamma(sky, 0.42),
        |_| 0.635,
        |_| 1.,
    );
    for i in 0..24 {
        let y = 0.65 + 0.013 * i as f32;
        let m = pt(0.74 + 0.05 * (time * 0.46 + i as f32 * 3.52).sin(), y);
        p.rect_filled(
            Rect::from_center_size(m, vec2(14. + (i * 13 % 44) as f32, 2.)),
            2.,
            far.lerp_to_gamma(colors.ink, if colors.dark { 0.36 } else { 0.0 })
                .lerp_to_gamma(sky, if colors.dark { 0.0 } else { 0.85 }),
        );
    }
    let left = |x: f32| 0.56 + 0.25 * ((x - 0.45) * 7.).sin() + 0.2 * (x - 0.45);
    band(p, r, 0.36, 0.705, near, left, |x| 0.98 - (x - 0.36) * 0.32);
    let right = |x: f32| 0.805 - 0.35 * ((x - 0.8) * 7.).sin();
    band(p, r, 0.79, 1., near.lerp_to_gamma(trees, 0.3), right, |x| {
        0.835 + (x - 0.79) * 0.55
    });
    for i in 0..30 {
        let x = 0.846 + i as f32 * 0.0053;
        pine(
            p,
            pt(x, right(x) + 0.035),
            14. + (i * 23 % 34) as f32,
            near.lerp_to_gamma(trees, 0.3),
        );
    }
    let front = |x: f32| 0.93 - 0.14 * (x * 12. + 1.75).sin() - 0.08 * x;
    band(p, r, 0.35, 1., trees, front, |_| 1.05);
    for (x, h) in [
        (0.54, 0.2),
        (0.565, 0.32),
        (0.602, 0.15),
        (0.86, 0.29),
        (0.897, 0.47),
        (0.94, 0.32),
        (0.99, 0.57),
    ] {
        pine(p, pt(x, front(x) + 0.065), h * r.height(), trees);
    }
    band(
        p,
        r,
        0.57,
        1.,
        base,
        |x| 1.04 - (x - 0.57) * 0.59 + 0.032 * (x * 23.).cos(),
        |_| 1.06,
    );
    // Fade the hills into the timer area.
    let mut mesh = Mesh::default();
    for i in 0..=60 {
        let x = 0.05 + i as f32 * 0.008;
        let a = ((0.54 - x) / 0.19).clamp(0., 1.);
        for y in [0.12, 1.] {
            mesh.colored_vertex(pt(x, y), sky.gamma_multiply(a * a * (3. - 2. * a)));
        }
        if i > 0 {
            let j = i * 2;
            mesh.add_triangle(j - 2, j - 1, j);
            mesh.add_triangle(j, j - 1, j + 1);
        }
    }
    p.add(mesh);
    for sy in [-1., 1.] {
        let corner = pos2(r.right(), if sy < 0. { r.top() } else { r.bottom() });
        let center = corner - vec2(24., 24. * sy);
        let mut mask = Mesh::default();
        mask.colored_vertex(corner, colors.bg);
        for i in 0..=24 {
            let a = i as f32 * std::f32::consts::FRAC_PI_2 / 24.;
            mask.colored_vertex(center + vec2(a.cos(), a.sin() * sy) * 24., colors.bg);
            if i > 0 {
                mask.add_triangle(0, i, i + 1);
            }
        }
        p.add(mask);
    }
}
