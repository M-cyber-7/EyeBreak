//! macOS desktop integration. Core Graphics reports bounds in logical points.
use crate::platform::Screen;
use eframe::egui::{pos2, vec2, Pos2, Rect};
use std::{
    fs,
    io::{self, Write},
    process::Command,
};

#[repr(C)]
#[derive(Clone, Copy)]
struct Point {
    x: f64,
    y: f64,
}
#[repr(C)]
struct Bounds {
    origin: Point,
    width: f64,
    height: f64,
}
#[link(name = "CoreGraphics", kind = "framework")]
extern "C" {
    fn CGGetActiveDisplayList(limit: u32, displays: *mut u32, count: *mut u32) -> i32;
    fn CGDisplayBounds(id: u32) -> Bounds;
    fn CGMainDisplayID() -> u32;
    fn CGWarpMouseCursorPosition(p: Point) -> i32;
}
pub fn monitors(scale: f32) -> Vec<Screen> {
    let mut ids = [0u32; 32];
    let mut n = 0;
    if unsafe { CGGetActiveDisplayList(ids.len() as u32, ids.as_mut_ptr(), &mut n) } != 0 {
        return vec![];
    }
    let primary = unsafe { CGMainDisplayID() };
    let mut screens = Vec::new();
    for &id in ids.iter().take(n as usize) {
        let r = unsafe { CGDisplayBounds(id) };
        let screen = Screen {
            id: format!("Display {id}"),
            scale,
            bounds: Rect::from_min_size(
                pos2(r.origin.x as f32, r.origin.y as f32) * scale,
                vec2(r.width as f32, r.height as f32) * scale,
            ),
        };
        if id == primary {
            screens.insert(0, screen)
        } else {
            screens.push(screen)
        }
    }
    screens
}
pub fn move_pointer(point: Pos2, scale: f32) {
    unsafe {
        CGWarpMouseCursorPosition(Point {
            x: (point.x / scale) as f64,
            y: (point.y / scale) as f64,
        });
    }
}

pub fn play(bytes: &[u8]) {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static INDEX: AtomicUsize = AtomicUsize::new(0);
    let name = format!(
        "eyebreak-{}-{}.wav",
        std::process::id(),
        INDEX.fetch_add(1, Ordering::Relaxed)
    );
    let file = std::env::temp_dir().join(name);
    if let Ok(mut output) = fs::File::create_new(&file) {
        if output.write_all(bytes).is_ok() {
            drop(output);
            let _ = Command::new("/usr/bin/afplay").arg(&file).status();
        }
        let _ = fs::remove_file(file);
    }
}
pub fn startup(on: bool) -> io::Result<()> {
    let home =
        std::env::var_os("HOME").ok_or_else(|| io::Error::other("Home folder unavailable"))?;
    let dir = std::path::PathBuf::from(home).join("Library/LaunchAgents");
    let file = dir.join("app.eyebreak.desktop.plist");
    if !on {
        return match fs::remove_file(file) {
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
            r => r,
        };
    }
    fs::create_dir_all(dir)?;
    let exe = std::env::current_exe()?
        .to_string_lossy()
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;");
    fs::write(
        file,
        format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<plist version="1.0"><dict>
<key>Label</key><string>app.eyebreak.desktop</string>
<key>ProgramArguments</key><array><string>{exe}</string><string>--startup</string></array>
<key>RunAtLoad</key><true/>
</dict></plist>"#
        ),
    )
}
