use crate::model::*;
use eframe::egui::*;
pub fn icon() -> IconData {
    let rgba = crate::icon::pixels();
    IconData {
        rgba,
        width: 64,
        height: 64,
    }
}
pub fn play(name: &str, volume: u32) {
    if volume == 0 {
        return;
    }
    let kind = SOUNDS.iter().position(|s| *s == name).unwrap_or(0);
    std::thread::spawn(move || {
        let notes: &[(f32, f32)] = match kind {
            1 => &[(523., 0.3), (659., 0.7)],
            2 => &[(660., 1.4)],
            3 => &[(784., 0.18), (988., 0.18), (1175., 0.45)],
            4 => &[(988., 0.35), (784., 0.7)],
            5 => &[(1000., 0.15), (0., 0.08), (1000., 0.15)],
            6 => &[(1500., 0.13); 4],
            7 => &[(800., 0.16), (1000., 0.16), (800., 0.16), (1000., 0.16)],
            8 => &[(1400., 0.45)],
            9 => &[(400., 0.45)],
            _ => &[(880., 0.16), (1175., 0.16), (1568., 0.6)],
        };
        let mut data = Vec::new();
        for &(f, len) in notes {
            for i in 0..(22050. * len) as usize {
                let t = i as f32 / 22050.;
                let q = t / len;
                let phase = std::f32::consts::TAU
                    * t
                    * (f + match kind {
                        8 => -550. * q,
                        9 => 500. * q,
                        _ => 0.,
                    });
                let wave = match kind {
                    2 => phase.sin() + 0.5 * (phase * 2.76).sin(),
                    3 => phase.sin() + 0.3 * (phase * 4.).sin(),
                    5..=7 if f > 0. => phase.sin().signum() * 0.65,
                    _ => phase.sin(),
                };
                let s = wave
                    * (t * 200.).min(1.)
                    * ((len - t) * 100.).min(1.)
                    * (-4. * q).exp()
                    * 190.
                    * volume as f32;
                data.extend((s as i16).to_le_bytes());
            }
        }
        let n = data.len() as u32;
        let mut wav = b"RIFF".to_vec();
        wav.extend((n + 36).to_le_bytes());
        wav.extend(b"WAVEfmt \x10\0\0\0\x01\0\x01\0");
        wav.extend(22050u32.to_le_bytes());
        wav.extend(44100u32.to_le_bytes());
        wav.extend(b"\x02\0\x10\0data");
        wav.extend(n.to_le_bytes());
        wav.extend(data);
        #[cfg(windows)]
        unsafe {
            use windows_sys::Win32::Media::Audio::*;
            // Synchronous playback keeps the buffer alive until WinMM returns.
            PlaySoundW(
                wav.as_ptr().cast(),
                std::ptr::null_mut(),
                SND_MEMORY | SND_NODEFAULT,
            );
        }
        #[cfg(target_os = "macos")]
        crate::mac::play(&wav);
        #[cfg(target_os = "linux")]
        {
            use std::{io::Write, process::*};
            for cmd in ["paplay", "aplay"] {
                if let Ok(mut child) = Command::new(cmd).stdin(Stdio::piped()).spawn() {
                    if let Some(mut input) = child.stdin.take() {
                        let _ = input.write_all(&wav);
                    }
                    if child.wait().is_ok_and(|v| v.success()) {
                        break;
                    }
                }
            }
        }
    });
}
use tray_icon::{
    menu::{Menu, MenuEvent, MenuItem},
    TrayIcon, TrayIconBuilder, TrayIconEvent,
};
fn make_tray(ar: bool) -> Option<TrayIcon> {
    let menu = Menu::new();
    for (i, label) in [
        "Open Eye Break",
        "Take a break",
        "Log a glass",
        "Start / pause",
        "Quit",
    ]
    .iter()
    .enumerate()
    {
        let _ = menu.append(&MenuItem::with_id(
            i.to_string(),
            crate::i18n::raw(ar, label),
            true,
            None,
        ));
    }
    TrayIconBuilder::new()
        .with_tooltip(crate::i18n::raw(ar, "Eye Break"))
        .with_icon(tray_icon::Icon::from_rgba(icon().rgba, 64, 64).unwrap())
        .with_menu(Box::new(menu))
        .with_menu_on_left_click(false)
        .build()
        .ok()
}
fn tray_events(out: &mut Vec<Result<Action, String>>) {
    for event in MenuEvent::receiver().try_iter() {
        if let Ok(i) = event.id.0.parse::<usize>() {
            if let Some(a) = [
                Action::Show,
                Action::Rest,
                Action::Drink,
                Action::Toggle,
                Action::Quit,
            ]
            .get(i)
            {
                out.push(Ok(*a))
            }
        }
    }
    for event in TrayIconEvent::receiver().try_iter() {
        if matches!(
            event,
            TrayIconEvent::Click {
                button: tray_icon::MouseButton::Left,
                ..
            }
        ) {
            out.push(Ok(Action::Show))
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct Screen {
    pub id: String,
    pub bounds: Rect, // physical pixels in virtual desktop coordinates
    pub scale: f32,
}
impl Screen {
    pub fn label(&self, primary: bool, ar: bool) -> String {
        if ar {
            return format!(
                "{}{}  ·  {}x{}",
                self.id.replace("Display ", "شاشة "),
                if primary { " · الرئيسية" } else { "" },
                self.bounds.width() as u32,
                self.bounds.height() as u32
            );
        }
        format!(
            "{}{}  ({} × {})",
            self.id,
            if primary { " · Primary" } else { "" },
            self.bounds.width() as u32,
            self.bounds.height() as u32
        )
    }
}
pub fn selected_screen(screens: &[Screen], selection: &str) -> Option<usize> {
    match selection {
        "All monitors" => None,
        "Primary" => Some(0),
        "Secondary" => Some(usize::from(screens.len() > 1)),
        _ => Some(screens.iter().position(|s| s.id == selection).unwrap_or(0)),
    }
}
#[cfg(windows)]
mod native {
    use super::*;
    use std::{ptr::null_mut, sync::mpsc::*};
    use windows_sys::Win32::{
        Foundation::*,
        Graphics::Gdi::*,
        UI::{Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
    };

    pub fn monitors(_: f32) -> Vec<Screen> {
        unsafe extern "system" fn collect(h: HMONITOR, _: HDC, _: *mut RECT, data: LPARAM) -> i32 {
            use windows_sys::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};
            let mut info = MONITORINFOEXW::default();
            info.monitorInfo.cbSize = std::mem::size_of::<MONITORINFOEXW>() as u32;
            if GetMonitorInfoW(h, &mut info.monitorInfo) != 0 {
                let out = &mut *(data as *mut Vec<Screen>);
                let r = info.monitorInfo.rcMonitor;
                let mut dx = 96;
                let mut dy = 96;
                GetDpiForMonitor(h, MDT_EFFECTIVE_DPI, &mut dx, &mut dy);
                let name = String::from_utf16_lossy(&info.szDevice);
                let id = name
                    .trim_end_matches('\0')
                    .trim_start_matches(r"\\.\")
                    .replace("DISPLAY", "Display ");
                let screen = Screen {
                    id,
                    bounds: Rect::from_min_max(
                        pos2(r.left as f32, r.top as f32),
                        pos2(r.right as f32, r.bottom as f32),
                    ),
                    scale: dx.max(96) as f32 / 96.,
                };
                if info.monitorInfo.dwFlags & 1 != 0 {
                    out.insert(0, screen)
                } else {
                    out.push(screen)
                }
            }
            1
        }
        let mut screens = Vec::<Screen>::new();
        // The callback is synchronous and only borrows this local vector.
        unsafe {
            EnumDisplayMonitors(
                null_mut(),
                std::ptr::null(),
                Some(collect),
                &mut screens as *mut _ as isize,
            );
        }
        screens
    }
    pub fn move_pointer(point: Pos2) {
        unsafe {
            SetCursorPos(point.x.round() as i32, point.y.round() as i32);
        }
    }
    pub fn startup(on: bool) -> std::io::Result<()> {
        use winreg::{enums::*, RegKey};
        let key = RegKey::predef(HKEY_CURRENT_USER).open_subkey_with_flags(
            r"Software\Microsoft\Windows\CurrentVersion\Run",
            KEY_SET_VALUE,
        )?;
        if on {
            key.set_value(
                "EyeBreak",
                &format!("\"{}\" --startup", std::env::current_exe()?.display()),
            )
        } else {
            key.delete_value("EyeBreak")
        }
    }
    fn parse(keys: &str) -> Option<(u32, u32)> {
        let mut flags = MOD_NOREPEAT;
        let mut key = None;
        for part in keys.split('+') {
            let part = part.trim_matches(['<', '>']);
            match part {
                "ctrl" => flags |= MOD_CONTROL,
                "alt" => flags |= MOD_ALT,
                "shift" => flags |= MOD_SHIFT,
                "cmd" => flags |= MOD_WIN,
                "space" => key = Some(32),
                "enter" => key = Some(13),
                s if s.len() == 1
                    && flags != MOD_NOREPEAT
                    && s.as_bytes()[0].is_ascii_alphanumeric() =>
                {
                    key = Some(s.as_bytes()[0].to_ascii_uppercase() as u32)
                }
                s if s.starts_with('f') => {
                    key = Some(
                        111 + s[1..]
                            .parse::<u32>()
                            .ok()
                            .filter(|n| (1..=24).contains(n))?,
                    )
                }
                _ => return None,
            }
        }
        Some((flags, key?))
    }
    pub struct Shell {
        pub tray: Option<TrayIcon>,
        tx: Sender<Keys>,
        rx: Receiver<Result<Action, String>>,
    }
    impl Shell {
        pub fn new(cc: &eframe::CreationContext, keys: &Keys, ar: bool) -> Self {
            use raw_window_handle::{HasWindowHandle, RawWindowHandle};
            let ctx = &cc.egui_ctx;
            let hwnd = match cc.window_handle().map(|h| h.as_raw()) {
                Ok(RawWindowHandle::Win32(h)) => h.hwnd.get(),
                _ => 0,
            };
            let tray = make_tray(ar);
            let (tx, commands) = channel::<Keys>();
            let (events, rx) = channel();
            let ctx = ctx.clone();
            std::thread::spawn(move || unsafe {
                let mut msg = MSG::default();
                loop {
                    match commands.recv_timeout(std::time::Duration::from_millis(80)) {
                        Ok(keys) => {
                            for id in [1, 2] {
                                UnregisterHotKey(null_mut(), id);
                            }
                            for (id, b) in [(1, keys.rest), (2, keys.drink)] {
                                if !b.keys.is_empty()
                                    && !parse(&b.keys).is_some_and(|(m, k)| {
                                        RegisterHotKey(null_mut(), id, m, k) != 0
                                    })
                                {
                                    let _ = events
                                        .send(Err(format!("Shortcut unavailable: {}", b.label)));
                                    ctx.request_repaint();
                                }
                            }
                        }
                        Err(RecvTimeoutError::Disconnected) => break,
                        _ => {}
                    }
                    // Hidden windows may receive no redraw events from the compositor.
                    if hwnd != 0
                        && (IsWindowVisible(hwnd as HWND) == 0 || IsIconic(hwnd as HWND) != 0)
                    {
                        PostMessageW(hwnd as HWND, WM_PAINT, 0, 0);
                    }
                    while PeekMessageW(&mut msg, null_mut(), WM_HOTKEY, WM_HOTKEY, PM_REMOVE) != 0 {
                        let _ = events.send(Ok(if msg.wParam == 1 {
                            Action::Rest
                        } else {
                            Action::Drink
                        }));
                        ctx.request_repaint();
                    }
                }
            });
            let shell = Self { tray, tx, rx };
            shell.bind(keys);
            shell
        }
        pub fn bind(&self, k: &Keys) {
            let _ = self.tx.send(k.clone());
        }
        pub fn language(&mut self, ar: bool) {
            if let Some(tray) = make_tray(ar) {
                self.tray = Some(tray);
            }
        }
        pub fn available(&self) -> bool {
            self.tray.is_some()
        }
        pub fn poll(&self) -> Vec<Result<Action, String>> {
            let mut out: Vec<_> = self.rx.try_iter().collect();
            tray_events(&mut out);
            out
        }
    }
}
#[cfg(not(windows))]
mod native {
    use super::*;
    use global_hotkey::{hotkey::HotKey, GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState};
    pub struct Shell {
        tray: Option<TrayIcon>,
        manager: Option<GlobalHotKeyManager>,
        registered: Vec<(HotKey, Action)>,
        errors: Vec<String>,
    }
    impl Shell {
        pub fn new(_: &eframe::CreationContext, keys: &Keys, ar: bool) -> Self {
            let mut shell = Self {
                tray: make_tray(ar),
                manager: GlobalHotKeyManager::new().ok(),
                registered: vec![],
                errors: vec![],
            };
            shell.bind(keys);
            shell
        }
        pub fn language(&mut self, ar: bool) {
            if let Some(tray) = make_tray(ar) {
                self.tray = Some(tray);
            }
        }
        pub fn available(&self) -> bool {
            self.tray.is_some()
        }
        pub fn bind(&mut self, k: &Keys) {
            if let Some(manager) = &self.manager {
                for (key, _) in self.registered.drain(..) {
                    let _ = manager.unregister(key);
                }
            }
            for (b, a) in [(&k.rest, Action::Rest), (&k.drink, Action::Drink)] {
                if b.keys.is_empty() {
                    continue;
                }
                let text = b.keys.replace(['<', '>'], "").replace("cmd", "super");
                if let (Some(m), Ok(key)) = (&self.manager, text.parse::<HotKey>()) {
                    if m.register(key).is_ok() {
                        self.registered.push((key, a));
                        continue;
                    }
                }
                self.errors
                    .push(format!("Shortcut unavailable: {}", b.label));
            }
        }
        pub fn poll(&mut self) -> Vec<Result<Action, String>> {
            let mut out: Vec<_> = self.errors.drain(..).map(Err).collect();
            tray_events(&mut out);
            for event in GlobalHotKeyEvent::receiver().try_iter() {
                if event.state == HotKeyState::Pressed {
                    if let Some((_, a)) = self.registered.iter().find(|(k, _)| k.id() == event.id) {
                        out.push(Ok(*a));
                    }
                }
            }
            out
        }
    }
    #[cfg(target_os = "macos")]
    pub use crate::mac::{monitors, move_pointer, startup};
    #[cfg(target_os = "linux")]
    pub fn move_pointer(point: Pos2) {
        let _ = std::process::Command::new("xdotool")
            .args([
                "mousemove",
                &(point.x as i32).to_string(),
                &(point.y as i32).to_string(),
            ])
            .status();
    }
    #[cfg(target_os = "linux")]
    pub fn monitors(scale: f32) -> Vec<Screen> {
        let Ok(output) = std::process::Command::new("xrandr")
            .arg("--listactivemonitors")
            .output()
        else {
            return vec![];
        };
        let mut out = vec![];
        for line in String::from_utf8_lossy(&output.stdout).lines().skip(1) {
            if let Some(g) = line.split_whitespace().nth(2) {
                let numbers: Vec<f32> = g
                    .replace('x', "+")
                    .replace('-', "+-")
                    .split('+')
                    .filter_map(|s| s.split('/').next()?.parse::<f32>().ok())
                    .collect();
                if let [w, h, x, y] = numbers[..] {
                    let r = Screen {
                        id: line
                            .split_whitespace()
                            .last()
                            .unwrap_or("Display")
                            .to_owned(),
                        bounds: Rect::from_min_size(pos2(x, y), vec2(w, h)),
                        scale,
                    };
                    if line.contains('*') {
                        out.insert(0, r)
                    } else {
                        out.push(r)
                    }
                }
            }
        }
        out
    }
    #[cfg(target_os = "linux")]
    pub fn startup(on: bool) -> std::io::Result<()> {
        let dir = folder().parent().unwrap().join("autostart");
        std::fs::create_dir_all(&dir)?;
        let path = dir.join("eyebreak.desktop");
        if on {
            std::fs::write(
                path,
                format!(
                    "[Desktop Entry]\nType=Application\nName=Eye Break\nExec=\"{}\" --startup\n",
                    std::env::current_exe()?.display()
                ),
            )
        } else {
            std::fs::remove_file(path)
        }
    }
}
pub use native::*;
