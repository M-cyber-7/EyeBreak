//! Native reminder surface. There is no second GL context, pointer capture,
//! software cursor, or mouse-motion handler on a reminder display.
use super::*;
use std::{
    cell::{Cell, RefCell},
    ptr::{null, null_mut},
    sync::OnceLock,
};
use windows_sys::{
    core::w,
    Win32::{
        Foundation::*, Graphics::Gdi::*, System::LibraryLoader::GetModuleHandleW,
        UI::WindowsAndMessaging::*,
    },
};

#[derive(PartialEq)]
pub struct Content {
    pub title: String,
    pub detail: String,
    pub primary: String,
    pub secondary: String,
    pub hint: String,
    pub full: bool,
    pub rtl: bool,
    pub preview: bool,
    pub through: bool,
    pub font: i32,
    pub animate: bool,
    pub background: Color32,
    pub bright: Color32,
    pub ink: Color32,
}
struct State {
    body: RefCell<Content>,
    scale: f32,
    started: Instant,
    pixels: RefCell<Vec<u32>>,
    pressed: Cell<Option<bool>>,
    action: Cell<Option<bool>>,
}
pub struct Window {
    hwnd: HWND,
    state: Box<State>,
}
impl Window {
    pub fn new(
        bounds: Rect,
        scale: f32,
        take: bool,
        alpha: u32,
        content: Content,
    ) -> std::io::Result<Self> {
        static REGISTER: OnceLock<bool> = OnceLock::new();
        let class = w!("EyeBreakNativeReminder");
        let mut state = Box::new(State {
            body: RefCell::new(content),
            scale,
            started: Instant::now(),
            pixels: RefCell::new(Vec::new()),
            pressed: Cell::new(None),
            action: Cell::new(None),
        });
        unsafe {
            let module = GetModuleHandleW(null());
            if !REGISTER.get_or_init(|| {
                let wc = WNDCLASSW {
                    lpfnWndProc: Some(handle),
                    lpszClassName: class,
                    hInstance: module,
                    hCursor: LoadCursorW(null_mut(), IDC_ARROW),
                    ..Default::default()
                };
                RegisterClassW(&wc) != 0
            }) {
                return Err(std::io::Error::last_os_error());
            }
            let mut style = WS_EX_TOPMOST | WS_EX_LAYERED | WS_EX_TOOLWINDOW;
            if !take {
                style |= WS_EX_NOACTIVATE;
            }
            if state.body.borrow().through {
                style |= WS_EX_TRANSPARENT;
            }
            let hwnd = CreateWindowExW(
                style,
                class,
                w!("Eye Break reminder"),
                WS_POPUP,
                bounds.left().round() as i32,
                bounds.top().round() as i32,
                bounds.width().round() as i32,
                bounds.height().round() as i32,
                null_mut(),
                null_mut(),
                module,
                null(),
            );
            if hwnd.is_null() {
                return Err(std::io::Error::last_os_error());
            }
            // The Box remains at a fixed address until Drop clears the pointer.
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, state.as_mut() as *mut State as isize);
            let window = Self { hwnd, state };
            let full = window.state.body.borrow().full;
            if full
                && SetLayeredWindowAttributes(hwnd, 0, (alpha * 255 / 100) as u8, LWA_ALPHA) == 0
            {
                return Err(std::io::Error::last_os_error());
            }
            if !full {
                present_banner(hwnd, &window.state)?;
            }
            // A 16 ms timer can round up to two 15.6 ms Windows ticks. Use the
            // shortest normal UI tick and compute the phase from elapsed time.
            if window.state.body.borrow().animate {
                SetTimer(hwnd, 1, USER_TIMER_MINIMUM, None);
            }
            ShowWindow(hwnd, if take { SW_SHOW } else { SW_SHOWNOACTIVATE });
            if take {
                SetForegroundWindow(hwnd);
            }
            Ok(window)
        }
    }
    pub fn update(&self, content: Content) -> Option<bool> {
        if *self.state.body.borrow() != content {
            let toggle_timer = self.state.body.borrow().animate != content.animate;
            let animate = content.animate;
            let full = content.full;
            *self.state.body.borrow_mut() = content;
            unsafe {
                if toggle_timer {
                    if animate {
                        SetTimer(self.hwnd, 1, USER_TIMER_MINIMUM, None);
                    } else {
                        KillTimer(self.hwnd, 1);
                    }
                }
                if full {
                    InvalidateRect(self.hwnd, null(), 0);
                } else {
                    let _ = present_banner(self.hwnd, &self.state);
                }
            }
        }
        self.state.action.take()
    }
}
impl Drop for Window {
    fn drop(&mut self) {
        unsafe {
            KillTimer(self.hwnd, 1);
            SetWindowLongPtrW(self.hwnd, GWLP_USERDATA, 0);
            DestroyWindow(self.hwnd);
        }
    }
}
fn button_area(center: Pos2, b: &Content, primary: bool, scale: f32) -> Rect {
    let rect = reminder::control(b.full, b.preview, b.rtl, primary);
    Rect::from_center_size(
        center + rect.center().to_vec2() * scale,
        rect.size() * scale,
    )
}
unsafe extern "system" fn handle(hwnd: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    let state = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *const State;
    if state.is_null() {
        return DefWindowProcW(hwnd, msg, w, l);
    }
    let state = &*state;
    match msg {
        WM_CLOSE => {
            state.action.set(Some(false));
            0
        }
        WM_KEYDOWN if w == 27 => {
            state.action.set(Some(false));
            0
        }
        WM_LBUTTONDOWN | WM_LBUTTONUP => {
            let mut r = RECT::default();
            GetClientRect(hwnd, &mut r);
            let center = pos2(r.right as f32 / 2., r.bottom as f32 / 2.);
            let point = pos2(l as i16 as f32, (l >> 16) as i16 as f32);
            let b = state.body.borrow();
            let hit = [true, false]
                .into_iter()
                .find(|&first| button_area(center, &b, first, state.scale).contains(point));
            if msg == WM_LBUTTONDOWN {
                state.pressed.set(hit)
            } else if state.pressed.take() == hit {
                state.action.set(hit)
            }
            0
        }
        WM_TIMER if w == 1 => {
            // Independent from the tray's slow timer. Only invalidate the eye tile.
            let mut r = RECT::default();
            GetClientRect(hwnd, &mut r);
            let tile = eye_tile(r, state.scale);
            InvalidateRect(hwnd, &tile, 0);
            0
        }
        WM_ERASEBKGND => 1,
        WM_PAINT => {
            let mut paint = PAINTSTRUCT::default();
            let dc = BeginPaint(hwnd, &mut paint);
            let mut r = RECT::default();
            GetClientRect(hwnd, &mut r);
            let b = state.body.borrow();
            if b.full && !dc.is_null() && r.right > 0 && r.bottom > 0 {
                let tile = eye_tile(r, state.scale);
                let dirty = paint.rcPaint;
                if dirty.left >= tile.left
                    && dirty.top >= tile.top
                    && dirty.right <= tile.right
                    && dirty.bottom <= tile.bottom
                {
                    paint_eye(dc, state, &b, tile);
                } else {
                    let buffer = CreateCompatibleDC(dc);
                    let bmp = CreateCompatibleBitmap(dc, r.right, r.bottom);
                    if !buffer.is_null() && !bmp.is_null() {
                        let old = SelectObject(buffer, bmp);
                        draw(buffer, r, &b, state.scale);
                        paint_eye(buffer, state, &b, tile);
                        BitBlt(dc, 0, 0, r.right, r.bottom, buffer, 0, 0, SRCCOPY);
                        SelectObject(buffer, old);
                    } else {
                        draw(dc, r, &b, state.scale);
                        paint_eye(dc, state, &b, tile);
                    }
                    DeleteObject(bmp);
                    DeleteDC(buffer);
                }
            }
            EndPaint(hwnd, &paint);
            0
        }
        _ => DefWindowProcW(hwnd, msg, w, l),
    }
}
fn rgb(col: Color32) -> u32 {
    u32::from_le_bytes([col.r(), col.g(), col.b(), 0])
}
unsafe fn pill(dc: HDC, r: Rect, color: Color32) {
    let brush = CreateSolidBrush(rgb(color));
    let prev = SelectObject(dc, brush);
    RoundRect(
        dc,
        r.left() as i32,
        r.top() as i32,
        r.right() as i32,
        r.bottom() as i32,
        r.height() as i32,
        r.height() as i32,
    );
    SelectObject(dc, prev);
    DeleteObject(brush);
}
unsafe fn draw(dc: HDC, r: RECT, b: &Content, s: f32) {
    let brush = CreateSolidBrush(rgb(b.background));
    FillRect(dc, &r, brush);
    DeleteObject(brush);
    SetBkMode(dc, TRANSPARENT as i32);
    let oldpen = SelectObject(dc, GetStockObject(NULL_PEN));
    let center = pos2(r.right as f32 / 2., r.bottom as f32 / 2.);
    let text = |at: Pos2, txt: &str, height: i32, color: Color32, leading: bool| {
        let utf: Vec<u16> = txt.encode_utf16().collect();
        let font = CreateFontW(
            -(height as f32 * s).round() as i32,
            0,
            0,
            0,
            FW_SEMIBOLD as i32,
            0,
            0,
            0,
            DEFAULT_CHARSET as u32,
            0,
            0,
            ANTIALIASED_QUALITY as u32,
            0,
            w!("Segoe UI"),
        );
        let old = SelectObject(dc, font);
        SetTextColor(dc, rgb(color));
        let mut area = RECT {
            left: at.x as i32 - r.right,
            top: at.y as i32 - r.bottom,
            right: at.x as i32 + r.right,
            bottom: at.y as i32 + r.bottom,
        };
        let alignment = if !leading {
            DT_CENTER
        } else if b.rtl {
            area.right = at.x as i32;
            DT_RIGHT
        } else {
            area.left = at.x as i32;
            DT_LEFT
        };
        DrawTextW(
            dc,
            utf.as_ptr(),
            utf.len() as i32,
            &mut area,
            DT_NOCLIP
                | alignment
                | DT_VCENTER
                | DT_SINGLELINE
                | DT_NOPREFIX
                | if b.rtl { DT_RTLREADING } else { 0 },
        );
        SelectObject(dc, old);
        DeleteObject(font);
    };
    let y = |v| center + vec2(0., v * s);
    let dir = if b.rtl { -1. } else { 1. };
    let anchor = if b.full {
        center
    } else {
        let m = pos2(
            if b.rtl {
                r.right as f32 - 49. * s
            } else {
                49. * s
            },
            center.y,
        );
        draw_badge(dc, m, s, b);
        m + vec2(dir * 38. * s, 0.)
    };
    text(
        anchor
            - vec2(
                0.,
                s * if b.full {
                    57.
                } else if b.through {
                    21.
                } else {
                    12.
                },
            ),
        &b.title,
        if b.full { 38 } else { 18 },
        Color32::WHITE,
        !b.full,
    );
    text(
        anchor
            + vec2(
                0.,
                s * if b.full {
                    37.
                } else if b.through {
                    0.
                } else {
                    13.
                },
            ),
        &b.detail,
        if b.full { b.font } else { 15 },
        b.bright,
        !b.full,
    );
    if b.through {
        text(
            if b.full {
                y(156.)
            } else {
                anchor + vec2(0., 21. * s)
            },
            &b.hint,
            13,
            b.bright,
            !b.full,
        )
    } else {
        for primary in [true, false] {
            if !primary && b.preview {
                break;
            }
            let area = button_area(center, b, primary, s);
            pill(
                dc,
                area,
                if primary {
                    b.bright
                } else {
                    b.ink.lerp_to_gamma(b.bright, 0.18)
                },
            );
            text(
                area.center(),
                if primary { &b.primary } else { &b.secondary },
                15,
                if primary { b.ink } else { Color32::WHITE },
                false,
            );
        }
    }
    SelectObject(dc, oldpen);
}

fn dib_info(w: i32, h: i32) -> BITMAPINFO {
    let mut info = BITMAPINFO::default();
    info.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
    info.bmiHeader.biWidth = w;
    info.bmiHeader.biHeight = -h;
    info.bmiHeader.biPlanes = 1;
    info.bmiHeader.biBitCount = 32;
    info
}
fn eye_tile(r: RECT, scale: f32) -> RECT {
    let x = r.right / 2;
    let y = r.bottom / 2 - (145. * scale).round() as i32;
    let radius = (62. * scale).ceil() as i32;
    RECT {
        left: x - radius,
        top: y - radius,
        right: x + radius,
        bottom: y + radius,
    }
}
fn blend(a: Color32, b: Color32, t: f32) -> u32 {
    let mix = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t + 0.5) as u8;
    u32::from_le_bytes([mix(a.b(), b.b()), mix(a.g(), b.g()), mix(a.r(), b.r()), 0])
}
fn eye_bitmap(pixels: &mut Vec<u32>, side: usize, s: f32, b: &Content, pulse: f32, mini: bool) {
    pixels.resize(side * side, 0);
    let radius = 46. + 7. * pulse;
    let center = (side as f32 - 1.) * 0.5;
    let scale = if mini { s * 0.59 } else { s };
    let cover = |distance: f32| (0.5 - distance * scale).clamp(0., 1.);
    let bg = b.background;
    for (i, pixel) in pixels.iter_mut().enumerate() {
        let x = (i % side) as f32 - center;
        let y = (i / side) as f32 - center;
        let dx = x / scale;
        let dy = y / scale;
        let dist = (dx * dx + dy * dy).sqrt();
        let light = if mini {
            0.13 * cover(dist - 42.)
        } else {
            let edge = dist - radius;
            let glow = (1. - (edge.abs() / 8.).min(1.)).powi(2);
            let halo = (0.105 + 0.025 * pulse) * cover(edge) + 0.046 * glow;
            halo + 0.23 * cover(edge.abs() - 0.7) + 0.07 * cover(dist - 35.)
        };
        // Distance to the intersection of two circular arcs, with subpixel coverage.
        let lid = (dx * dx + (dy.abs() + 15.).powi(2)).sqrt() - 28.;
        let line = cover(lid.abs() - 1.7).max(cover(dist - 7.4));
        *pixel = blend(bg, b.bright, light + (1. - light) * line);
    }
}
unsafe fn blit_eye(dc: HDC, x: i32, y: i32, n: i32, pixels: &[u32]) {
    SetDIBitsToDevice(
        dc,
        x,
        y,
        n as u32,
        n as u32,
        0,
        0,
        0,
        n as u32,
        pixels.as_ptr().cast(),
        &dib_info(n, n),
        DIB_RGB_COLORS,
    );
}
unsafe fn paint_eye(dc: HDC, state: &State, b: &Content, tile: RECT) {
    let n = tile.right - tile.left;
    let pulse = if b.animate {
        reminder::breath(state.started.elapsed().as_secs_f32())
    } else {
        0.
    };
    let mut pixels = state.pixels.borrow_mut();
    eye_bitmap(&mut pixels, n as usize, state.scale, b, pulse, false);
    blit_eye(dc, tile.left, tile.top, n, &pixels);
}
unsafe fn draw_badge(dc: HDC, center: Pos2, s: f32, b: &Content) {
    let n = (54. * s).ceil() as i32;
    let mut pixels = Vec::new();
    eye_bitmap(&mut pixels, n as usize, s, b, 0., true);
    blit_eye(
        dc,
        center.x as i32 - n / 2,
        center.y as i32 - n / 2,
        n,
        &pixels,
    );
}

// Keep the banner's corners and shadow genuinely transparent. All color channels
// sent to UpdateLayeredWindow are premultiplied by the final pixel coverage.
struct Dib {
    dc: HDC,
    bmp: HBITMAP,
    old: HGDIOBJ,
    bits: *mut u32,
    len: usize,
}
impl Dib {
    unsafe fn new(w: i32, h: i32) -> std::io::Result<Self> {
        let dc = CreateCompatibleDC(null_mut());
        if dc.is_null() {
            return Err(std::io::Error::last_os_error());
        }
        let mut bits = null_mut();
        let bmp = CreateDIBSection(
            dc,
            &dib_info(w, h),
            DIB_RGB_COLORS,
            &mut bits,
            null_mut(),
            0,
        );
        if bmp.is_null() {
            let e = std::io::Error::last_os_error();
            DeleteDC(dc);
            return Err(e);
        }
        let old = SelectObject(dc, bmp);
        Ok(Self {
            dc,
            bmp,
            old,
            bits: bits.cast(),
            len: w as usize * h as usize,
        })
    }
    fn data(&mut self) -> &mut [u32] {
        // The DIB is top-down 32bpp with no row padding. Finish GDI drawing first.
        unsafe {
            GdiFlush();
            std::slice::from_raw_parts_mut(self.bits, self.len)
        }
    }
}
impl Drop for Dib {
    fn drop(&mut self) {
        unsafe {
            SelectObject(self.dc, self.old);
            DeleteObject(self.bmp);
            DeleteDC(self.dc);
        }
    }
}
fn compose_banner(src: &[u32], dst: &mut [u32], w: usize, h: usize, s: f32, bright: Color32) {
    let radius = 32. * s;
    let half_w = w as f32 * 0.5;
    let half_h = h as f32 * 0.5;
    let border = [bright.b(), bright.g(), bright.r()];
    for (i, out) in dst.iter_mut().enumerate() {
        let x = i % w;
        let y = i / w;
        let dx = ((x as f32 + 0.5 - half_w).abs() - half_w + 10. * s + radius).max(0.);
        let dy = ((y as f32 + 0.5 - half_h).abs() - half_h + 12. * s + radius).max(0.);
        let d = (dx * dx + dy * dy).sqrt() - radius;
        let coverage = (0.5 - d).clamp(0., 1.);
        let edge = 0.24 * (d + s + 0.5).clamp(0., 1.);
        let shadow = 0.23 * (1. - (d / (10. * s)).clamp(0., 1.)).powi(2);
        let alpha = coverage + (1. - coverage) * shadow;
        let j = y * 4 * w + 2 * x;
        let mut bytes = [0u8; 4];
        for k in 0..3 {
            let sample = |index: usize| ((src[index] >> (8 * k)) & 255) as f32;
            let c = (sample(j) + sample(j + 1) + sample(j + 2 * w) + sample(j + 2 * w + 1)) * 0.25;
            bytes[k] = ((c + (border[k] as f32 - c) * edge) * coverage + 0.5) as u8;
        }
        bytes[3] = (alpha * 255. + 0.5) as u8;
        *out = u32::from_le_bytes(bytes);
    }
}
unsafe fn present_banner(hwnd: HWND, state: &State) -> std::io::Result<()> {
    let mut r = RECT::default();
    if GetClientRect(hwnd, &mut r) == 0 {
        return Err(std::io::Error::last_os_error());
    }
    let (w, h) = (r.right, r.bottom);
    let mut canvas = Dib::new(2 * w, 2 * h)?;
    let mut output = Dib::new(w, h)?;
    let b = state.body.borrow();
    draw(
        canvas.dc,
        RECT {
            right: 2 * w,
            bottom: 2 * h,
            ..Default::default()
        },
        &b,
        state.scale * 2.,
    );
    compose_banner(
        canvas.data(),
        output.data(),
        w as usize,
        h as usize,
        state.scale,
        b.bright,
    );
    let blend = BLENDFUNCTION {
        BlendOp: AC_SRC_OVER as u8,
        BlendFlags: 0,
        SourceConstantAlpha: 255,
        AlphaFormat: AC_SRC_ALPHA as u8,
    };
    if UpdateLayeredWindow(
        hwnd,
        null_mut(),
        null(),
        &SIZE { cx: w, cy: h },
        output.dc,
        &POINT::default(),
        0,
        &blend,
        ULW_ALPHA,
    ) == 0
    {
        return Err(std::io::Error::last_os_error());
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn banner_corners_and_edges_have_real_transparency() {
        let (w, h) = (580, 110);
        let mut dst = vec![0; w * h];
        compose_banner(
            &vec![0x00ffffff; 4 * w * h],
            &mut dst,
            w,
            h,
            1.,
            Color32::WHITE,
        );
        assert_eq!(dst[0], 0);
        assert_eq!(dst[w * h - 1], 0);
        assert_eq!(dst[w * 55 + 290], u32::MAX);
        assert!(dst.iter().any(|px| (1..255).contains(&(px >> 24))));
    }
}
