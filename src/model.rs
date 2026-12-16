use chrono::Local;
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, fs, path::PathBuf};

pub const SOUNDS: [&str; 10] = [
    "Chime",
    "Soft",
    "Bell",
    "Marimba",
    "Ding-Dong",
    "Beep",
    "Digital",
    "Alarm",
    "Drop",
    "Rise",
];
pub const STYLES: [&str; 3] = ["Full screen", "Banner", "Hybrid"];
pub const SCREENS: [&str; 3] = ["Primary", "Secondary", "All monitors"];
pub const THEMES: [&str; 4] = ["Forest", "Ocean", "Sunset", "Midnight"];
#[derive(Default, Debug, Copy, Clone, PartialEq, Serialize, Deserialize)]
pub enum MouseMode {
    #[default]
    Keep,
    Move,
    Through,
}
impl MouseMode {
    pub fn name(self) -> &'static str {
        match self {
            Self::Keep => "Keep pointer in place",
            Self::Move => "Move pointer to popup",
            Self::Through => "Click through",
        }
    }
}
pub fn full_screen(style: &str, elapsed: f64, delay: u32) -> bool {
    style == "Full screen" || (style == "Hybrid" && elapsed < delay as f64)
}
#[derive(Default, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Binding {
    pub label: String,
    pub keys: String,
}
#[derive(Default, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Keys {
    pub rest: Binding,
    pub drink: Binding,
}
#[derive(Default, Clone, Copy, Serialize, Deserialize, PartialEq, Debug)]
#[serde(default)]
pub struct Day {
    pub breaks: u32,
    pub glasses: u32,
    pub skipped: u32,
}

#[derive(Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Config {
    pub work_min: u32,
    pub work_sec: u32,
    pub rest_min: u32,
    pub rest_sec: u32,
    pub rest_manual: bool,
    pub theme: String,
    pub arabic: bool,
    pub eye_mouse: MouseMode,
    pub water_mouse: MouseMode,
    pub sound_on: bool,
    pub sound_start: String,
    pub sound_end: String,
    pub sound_water: String,
    pub volume: u32,
    pub overlay_on: bool,
    pub eye_style: String,
    pub eye_monitor: String,
    pub eye_full_sec: u32,
    pub water_overlay_on: bool,
    pub water_style: String,
    pub water_monitor: String,
    pub water_full_sec: u32,
    pub water_banner_sec: u32,
    pub always_on_top: bool,
    pub auto_start_timer: bool,
    pub run_at_startup: bool,
    pub close_to_tray: bool,
    pub water_on: bool,
    pub water_every: u32,
    pub water_glass_ml: u32,
    pub water_goal: u32,
    pub hotkeys: Keys,
    pub history: BTreeMap<String, Day>,
    pub reduced_motion: bool,
    pub snooze: u32,
}
impl Default for Config {
    fn default() -> Self {
        Self {
            work_min: 20,
            work_sec: 0,
            rest_min: 0,
            rest_sec: 20,
            rest_manual: false,
            theme: THEMES[0].into(),
            arabic: false,
            eye_mouse: MouseMode::Keep,
            water_mouse: MouseMode::Keep,
            sound_on: true,
            sound_start: "Chime".into(),
            sound_end: "Soft".into(),
            sound_water: "Ding-Dong".into(),
            volume: 70,
            overlay_on: true,
            eye_style: STYLES[0].into(),
            eye_monitor: SCREENS[0].into(),
            eye_full_sec: 5,
            water_overlay_on: true,
            water_style: STYLES[1].into(),
            water_monitor: SCREENS[0].into(),
            water_full_sec: 5,
            water_banner_sec: 0,
            always_on_top: false,
            auto_start_timer: false,
            run_at_startup: false,
            close_to_tray: true,
            water_on: true,
            water_every: 45,
            water_glass_ml: 250,
            water_goal: 8,
            hotkeys: Keys::default(),
            history: BTreeMap::new(),
            reduced_motion: false,
            snooze: 5,
        }
    }
}
pub fn folder() -> PathBuf {
    std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(
                if cfg!(target_os = "macos") {
                    "Library/Application Support"
                } else {
                    ".config"
                },
            )
        })
        .join("EyeBreak")
}
impl Config {
    pub fn load() -> Result<Self, String> {
        let path = folder().join("rust.json");
        let legacy = !path.exists();
        let file = if legacy {
            folder().join("config.json")
        } else {
            path
        };
        if !file.exists() {
            return Ok(Self::default());
        }
        let raw = fs::read(file).map_err(|e| e.to_string())?;
        Self::parse(&raw, legacy).map_err(|e| e.to_string())
    }
    fn parse(raw: &[u8], legacy: bool) -> serde_json::Result<Self> {
        let mut c: Self = serde_json::from_slice(raw)?;
        if legacy {
            let v: serde_json::Value = serde_json::from_slice(raw)?;
            for (key, field) in [("stats", "count"), ("water_stats", "glasses")] {
                if let Some(date) = v[key]["date"].as_str().filter(|s| !s.is_empty()) {
                    let d = c.history.entry(date.into()).or_default();
                    let n = v[key][field].as_u64().unwrap_or_default().min(1000000) as u32;
                    if key == "stats" {
                        d.breaks = n
                    } else {
                        d.glasses = n
                    }
                }
            }
            // Startup belongs to the executable that registered it.
            c.run_at_startup = false;
        }
        c.work_min = c.work_min.min(180);
        c.rest_min = c.rest_min.min(180);
        c.work_sec = c.work_sec.min(59);
        c.rest_sec = c.rest_sec.min(59);
        c.volume = c.volume.min(100);
        if !THEMES.contains(&c.theme.as_str()) {
            c.theme = THEMES[0].into();
        }
        c.water_every = c.water_every.clamp(1, 480);
        c.water_goal = c.water_goal.clamp(1, 30);
        c.water_glass_ml = c.water_glass_ml.clamp(50, 1000);
        c.eye_full_sec = c.eye_full_sec.clamp(1, 120);
        c.water_full_sec = c.water_full_sec.clamp(1, 120);
        c.water_banner_sec = c.water_banner_sec.min(600);
        c.snooze = c.snooze.clamp(1, 60);
        Ok(c)
    }
    pub fn save(&self) -> std::io::Result<()> {
        let dir = folder();
        fs::create_dir_all(&dir)?;
        let tmp = dir.join("rust.tmp");
        fs::write(&tmp, serde_json::to_vec_pretty(self)?)?;
        fs::rename(tmp, dir.join("rust.json"))
    }
    pub fn duration(&self, rest: bool) -> f64 {
        (if rest {
            self.rest_min * 60 + self.rest_sec
        } else {
            self.work_min * 60 + self.work_sec
        })
        .max(5) as f64
    }
    pub fn today(&mut self) -> &mut Day {
        self.history
            .entry(Local::now().date_naive().to_string())
            .or_default()
    }
}
#[derive(PartialEq, Clone, Copy, Debug)]
pub enum Phase {
    Focus,
    Waiting,
    Rest,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Action {
    Toggle,
    Reset,
    Rest,
    Skip,
    Drink,
    Undo,
    Snooze,
    Show,
    Quit,
}
pub struct Timer {
    pub phase: Phase,
    pub running: bool,
    pub left: f64,
    pub total: f64,
    pub since: f64,
    pub water_at: f64,
    pub due: bool,
    last: f64,
    nag: f64,
}
impl Timer {
    pub fn new(c: &Config, now: f64, start: bool) -> Self {
        Self {
            phase: Phase::Focus,
            running: start,
            left: c.duration(false),
            total: c.duration(false),
            since: now,
            water_at: now + c.water_every as f64 * 60.,
            due: false,
            last: now,
            nag: 0.,
        }
    }
    fn begin(&mut self, c: &Config, now: f64, p: Phase) {
        // A confirmation starts the countdown but does not restart the popup's shrink delay.
        if self.phase != Phase::Waiting || p != Phase::Rest {
            self.since = now;
        }
        self.phase = p;
        self.running = true;
        self.last = now;
        self.total = c.duration(p == Phase::Rest);
        self.left = if p == Phase::Waiting { 0. } else { self.total };
        self.nag = now + 60.;
    }
    pub fn water_reset(&mut self, c: &Config, now: f64) {
        self.due = false;
        self.water_at = now + c.water_every as f64 * 60.
    }
    pub fn act(&mut self, c: &mut Config, now: f64, a: Action) -> Option<String> {
        use Action::*;
        match a {
            Toggle if self.phase != Phase::Waiting => {
                self.running = !self.running;
                self.last = now;
            }
            Toggle | Rest => {
                if self.phase == Phase::Rest {
                    self.running = true;
                    self.last = now;
                } else {
                    let sound = self.phase == Phase::Focus;
                    self.begin(c, now, Phase::Rest);
                    if sound {
                        return Some(c.sound_start.clone());
                    }
                }
            }
            Reset => {
                self.begin(c, now, Phase::Focus);
                self.running = false;
            }
            Skip if self.phase != Phase::Focus => {
                c.today().skipped += 1;
                self.begin(c, now, Phase::Focus);
            }
            Drink => {
                c.today().glasses += 1;
                self.water_reset(c, now)
            }
            Undo => {
                let d = c.today();
                d.glasses = d.glasses.saturating_sub(1)
            }
            Snooze => {
                self.due = false;
                self.water_at = now + c.snooze as f64 * 60.
            }
            _ => {}
        }
        None
    }
    pub fn tick(&mut self, c: &mut Config, now: f64) -> Vec<String> {
        let mut sounds = Vec::new();
        let delta = (now - self.last).max(0.);
        self.last = now;
        if self.running {
            if self.phase == Phase::Waiting {
                if now >= self.nag {
                    sounds.push(c.sound_start.clone());
                    self.nag = now + 60.
                }
            } else {
                self.left = (self.left - delta).max(0.);
                if self.left == 0. {
                    if self.phase == Phase::Focus {
                        self.begin(
                            c,
                            now,
                            if c.rest_manual {
                                Phase::Waiting
                            } else {
                                Phase::Rest
                            },
                        );
                        sounds.push(c.sound_start.clone())
                    } else {
                        c.today().breaks += 1;
                        self.begin(c, now, Phase::Focus);
                        sounds.push(c.sound_end.clone())
                    }
                }
            }
        }
        if c.water_on && now >= self.water_at {
            if !self.due {
                self.due = true;
                self.water_at = now;
                sounds.push(c.sound_water.clone());
            }
            let delay = if c.water_style == "Hybrid" {
                c.water_full_sec
            } else {
                0
            };
            if c.water_overlay_on
                && c.water_style != "Full screen"
                && c.water_banner_sec > 0
                && now - self.water_at >= (delay + c.water_banner_sec) as f64
            {
                self.act(c, now, Action::Snooze);
            }
        }
        sounds
    }
}
pub fn clock(t: f64) -> String {
    let s = t.max(0.).ceil() as u32;
    format!("{:02}:{:02}", s / 60, s % 60)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn imported_settings() {
        let c=Config::parse(br#"{"work_min":35,"water_goal":0,"run_at_startup":true,"stats":{"date":"2026-01-01","count":4},"water_stats":{"date":"2026-01-01","glasses":7}}"#,true).unwrap();
        assert_eq!(
            c.history["2026-01-01"],
            Day {
                breaks: 4,
                skipped: 0,
                glasses: 7
            }
        );
        assert_eq!(c.water_goal, 1);
        assert_eq!(c.duration(false), 2100.);
        assert!(!c.run_at_startup);
        let saved = serde_json::to_vec(&c).unwrap();
        assert!(Config::parse(&saved, false).unwrap() == c);
    }
    #[test]
    fn cycle_and_pause() {
        let mut c = Config::default();
        let mut t = Timer::new(&c, 0., true);
        t.tick(&mut c, 20.);
        t.act(&mut c, 20., Action::Toggle);
        t.tick(&mut c, 80.);
        assert_eq!(t.left, 1180.);
        t.act(&mut c, 80., Action::Toggle);
        t.tick(&mut c, 1260.);
        assert_eq!(t.phase, Phase::Rest);
        t.tick(&mut c, 1280.);
        assert_eq!(t.phase, Phase::Focus);
        assert_eq!(c.today().breaks, 1);
        t.act(&mut c, 1290., Action::Rest);
        t.act(&mut c, 1292., Action::Skip);
        assert_eq!(c.today().skipped, 1);
        assert_eq!(c.today().breaks, 1);
    }
    #[test]
    fn manual_break_waits_and_repeats() {
        let mut c = Config {
            rest_manual: true,
            eye_style: "Hybrid".into(),
            ..Default::default()
        };
        let mut t = Timer::new(&c, 0., true);
        t.tick(&mut c, 1200.);
        assert_eq!(t.phase, Phase::Waiting);
        assert!(t.tick(&mut c, 1259.).is_empty());
        assert_eq!(t.tick(&mut c, 1260.), vec!["Chime"]);
        t.act(&mut c, 1261., Action::Toggle);
        assert!(!full_screen(&c.eye_style, 1261. - t.since, c.eye_full_sec));
        assert_eq!(t.phase, Phase::Rest);
        assert_eq!(t.left, 20.);
        t.act(&mut c, 1262., Action::Reset);
        assert!(!t.running);
        assert_eq!(t.phase, Phase::Focus);
    }
    #[test]
    fn early_confirmation_keeps_the_original_shrink_deadline() {
        let mut c = Config {
            rest_manual: true,
            eye_style: "Hybrid".into(),
            ..Default::default()
        };
        let mut t = Timer::new(&c, 0., true);
        t.tick(&mut c, 1200.);
        t.act(&mut c, 1202., Action::Toggle);
        assert_eq!(t.left, 20.);
        assert!(full_screen(&c.eye_style, 1204. - t.since, 5));
        assert!(!full_screen(&c.eye_style, 1205. - t.since, 5));
        assert!(full_screen("Full screen", 500., 5));
        assert!(!full_screen("Banner", 0., 5));
    }
    #[test]
    fn reminder_preferences_migrate_and_round_trip() {
        let old = Config::parse(
            br#"{"eye_style":"Hybrid","eye_full_sec":8,"rest_manual":true}"#,
            false,
        )
        .unwrap();
        assert!(old.rest_manual);
        assert!(!old.arabic);
        assert_eq!(old.eye_mouse, MouseMode::Keep);
        let c = Config {
            theme: "Sunset".into(),
            arabic: true,
            eye_monitor: "Display 3".into(),
            eye_mouse: MouseMode::Through,
            water_mouse: MouseMode::Move,
            ..old
        };
        let new = Config::parse(&serde_json::to_vec(&c).unwrap(), false).unwrap();
        assert!(new == c);
    }
    #[test]
    fn independent_water() {
        let mut c = Config {
            water_every: 1,
            water_style: "Hybrid".into(),
            water_banner_sec: 10,
            ..Default::default()
        };
        let mut t = Timer::new(&c, 0., false);
        t.tick(&mut c, 60.);
        assert!(t.due);
        t.tick(&mut c, 74.);
        assert!(t.due);
        t.tick(&mut c, 75.);
        assert!(!t.due);
        assert_eq!(t.water_at, 375.);
        t.act(&mut c, 80., Action::Drink);
        assert_eq!(c.today().glasses, 1);
        assert_eq!(t.water_at, 140.);
        for _ in 0..2 {
            t.act(&mut c, 81., Action::Undo);
        }
        assert_eq!(c.today().glasses, 0);
    }
    #[test]
    fn minimum_duration_and_rounding() {
        let c = Config {
            work_min: 0,
            rest_sec: 0,
            ..Default::default()
        };
        assert_eq!(c.duration(false), 5.);
        assert_eq!(c.duration(true), 5.);
        assert_eq!(clock(59.01), "01:00");
    }
}
