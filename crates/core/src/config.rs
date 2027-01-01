//! Settings file: small `key=value` text, one per line.
//! The real file lives in `%LOCALAPPDATA%\Rust Bar\settings.ini`; this module
//! handles the text, the fallback rules and the safe write (temp file + rename).
//! Old files with only the three keys still load; missing keys take defaults.

use std::path::{Path, PathBuf};

/// Screen edge the bar sits on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Edge {
    Bottom,
    Top,
}

/// When the bar hides by itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HideMode {
    /// Always shown.
    Never,
    /// Hidden until the pointer reaches the screen edge.
    Always,
    /// Shown only while a window reaches the bar strip.
    Reaching,
}

/// Dark, light, or follow the system look.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThemeChoice {
    Auto,
    Dark,
    Light,
}

/// Clock format: follow the old `clock24` flag, always 24 h, or always 12 h.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClockMode {
    Auto,
    H24,
    H12,
}

impl ClockMode {
    pub fn name(self) -> &'static str {
        match self {
            ClockMode::Auto => "auto",
            ClockMode::H24 => "24",
            ClockMode::H12 => "12",
        }
    }
    pub fn from_name(s: &str) -> Option<ClockMode> {
        match s.to_ascii_lowercase().as_str() {
            "auto" => Some(ClockMode::Auto),
            "24" | "24h" => Some(ClockMode::H24),
            "12" | "12h" => Some(ClockMode::H12),
            _ => None,
        }
    }
}

/// First day of the week for calendars.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FirstDay {
    Auto,
    Monday,
    Saturday,
    Sunday,
}

impl FirstDay {
    pub fn name(self) -> &'static str {
        match self {
            FirstDay::Auto => "auto",
            FirstDay::Monday => "mon",
            FirstDay::Saturday => "sat",
            FirstDay::Sunday => "sun",
        }
    }
    pub fn from_name(s: &str) -> Option<FirstDay> {
        match s.to_ascii_lowercase().as_str() {
            "auto" => Some(FirstDay::Auto),
            "mon" | "monday" => Some(FirstDay::Monday),
            "sat" | "saturday" => Some(FirstDay::Saturday),
            "sun" | "sunday" => Some(FirstDay::Sunday),
            _ => None,
        }
    }
}

/// How much motion the bar uses.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MotionChoice {
    /// Quick springs with a small overshoot.
    Full,
    /// Slower springs with no bounce.
    Calm,
    /// No animation: states change at once.
    Off,
}

impl MotionChoice {
    pub fn name(self) -> &'static str {
        match self {
            MotionChoice::Full => "full",
            MotionChoice::Calm => "calm",
            MotionChoice::Off => "off",
        }
    }
    pub fn from_name(s: &str) -> Option<MotionChoice> {
        match s.to_ascii_lowercase().as_str() {
            "full" | "bouncy" => Some(MotionChoice::Full),
            "calm" => Some(MotionChoice::Calm),
            "off" | "none" => Some(MotionChoice::Off),
            _ => None,
        }
    }
}

/// Accent colour (one of the four wallpaper palettes).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AccentChoice {
    Dusk,
    Sea,
    Mint,
    Rose,
}

impl AccentChoice {
    pub const NAMES: [&'static str; 4] = ["dusk", "sea", "mint", "rose"];
    pub fn name(self) -> &'static str {
        match self {
            AccentChoice::Dusk => "dusk",
            AccentChoice::Sea => "sea",
            AccentChoice::Mint => "mint",
            AccentChoice::Rose => "rose",
        }
    }
    pub fn from_name(s: &str) -> Option<AccentChoice> {
        match s.to_ascii_lowercase().as_str() {
            "dusk" => Some(AccentChoice::Dusk),
            "sea" => Some(AccentChoice::Sea),
            "mint" => Some(AccentChoice::Mint),
            "rose" => Some(AccentChoice::Rose),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Settings {
    pub clock24: bool,
    pub seconds: bool,
    pub clips: bool,
    /// Bottom (default) or top screen edge.
    pub edge: Edge,
    /// Never (default), always, or reaching.
    pub hide: HideMode,
    /// One full-width strip of glass instead of a floating dock.
    pub strip: bool,
    /// Auto (default), dark or light.
    pub theme: ThemeChoice,
    /// Accent palette; dusk is the default.
    pub accent: AccentChoice,
    /// Clock format choice (`Auto` uses `clock24`).
    pub clock_mode: ClockMode,
    /// First day of the week in calendars.
    pub first_day: FirstDay,
    /// Animation style.
    pub motion: MotionChoice,
    /// Name used in the greeting; empty means the Windows user name.
    pub name: String,
    /// Interface language code: `auto`, `en`, `de`, `ja`.
    pub language: String,
    /// Bar size in percent (70..=150).
    pub size: u8,
    /// Live pill shows the greeting when nothing else is active.
    pub greeting: bool,
    /// Show the stats island (CPU, RAM, battery).
    pub stats: bool,
    /// Show the tray island (media keys, volume, clipboard).
    pub tray: bool,
}

/// Smallest and largest bar size in percent.
pub const SIZE_MIN: u8 = 70;
pub const SIZE_MAX: u8 = 150;

impl Default for Settings {
    fn default() -> Self {
        Settings {
            clock24: true,
            seconds: false,
            clips: true,
            edge: Edge::Bottom,
            hide: HideMode::Never,
            strip: false,
            theme: ThemeChoice::Auto,
            accent: AccentChoice::Dusk,
            clock_mode: ClockMode::Auto,
            first_day: FirstDay::Auto,
            motion: MotionChoice::Full,
            name: String::new(),
            language: "auto".to_string(),
            size: 100,
            greeting: true,
            stats: true,
            tray: true,
        }
    }
}

impl Settings {
    /// `0` for off, `1` for on.
    pub fn bit(b: bool) -> u8 {
        if b {
            1
        } else {
            0
        }
    }

    /// True when the clock shows 24 hours (0..23).
    pub fn use_24h(&self) -> bool {
        match self.clock_mode {
            ClockMode::H24 => true,
            ClockMode::H12 => false,
            ClockMode::Auto => self.clock24,
        }
    }

    /// Name for the greeting: the chosen name, else the Windows user name.
    pub fn user_name(&self, env_user: &str) -> String {
        let n = self.name.trim();
        if n.is_empty() {
            env_user.trim().to_string()
        } else {
            n.to_string()
        }
    }
}

/// A name as stored: one line, no control characters, at most 24 characters.
pub fn clean_name(raw: &str) -> String {
    raw.chars()
        .filter(|c| !c.is_control())
        .take(24)
        .collect::<String>()
        .trim()
        .to_string()
}

/// Read settings from text. Unknown keys are ignored. A wrong value falls back
/// to its default alone; the rest of the file still applies.
pub fn parse(text: &str) -> Settings {
    let mut s = Settings::default();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((k, raw)) = line.split_once('=') else { continue };
        let key = k.trim();
        let raw = raw.trim();
        let v = raw.to_ascii_lowercase();
        let on = v == "1" || v == "true";
        let off = v == "0" || v == "false";
        match key {
            "clock24" if on || off => s.clock24 = on,
            "clock" => {
                if let Some(m) = ClockMode::from_name(&v) {
                    s.clock_mode = m;
                }
            }
            "firstday" => {
                if let Some(f) = FirstDay::from_name(&v) {
                    s.first_day = f;
                }
            }
            "motion" => {
                if let Some(m) = MotionChoice::from_name(&v) {
                    s.motion = m;
                }
            }
            "name" => s.name = clean_name(raw),
            "language" => {
                if matches!(v.as_str(), "auto" | "en" | "de" | "ja") {
                    s.language = v;
                }
            }
            "size" => {
                if let Ok(n) = v.parse::<i32>() {
                    s.size = n.clamp(SIZE_MIN as i32, SIZE_MAX as i32) as u8;
                }
            }
            "greeting" if on || off => s.greeting = on,
            "stats" if on || off => s.stats = on,
            "tray" if on || off => s.tray = on,
            "seconds" if on || off => s.seconds = on,
            "clips" if on || off => s.clips = on,
            "strip" if on || off => s.strip = on,
            "edge" => match v.as_str() {
                "bottom" => s.edge = Edge::Bottom,
                "top" => s.edge = Edge::Top,
                _ => {}
            },
            "hide" => match v.as_str() {
                "never" => s.hide = HideMode::Never,
                "always" => s.hide = HideMode::Always,
                "reaching" => s.hide = HideMode::Reaching,
                _ => {}
            },
            "theme" => match v.as_str() {
                "auto" => s.theme = ThemeChoice::Auto,
                "dark" => s.theme = ThemeChoice::Dark,
                "light" => s.theme = ThemeChoice::Light,
                _ => {}
            },
            "accent" => {
                if let Some(a) = AccentChoice::from_name(&v) {
                    s.accent = a;
                }
            }
            _ => {}
        }
    }
    s
}

/// Settings as text, in a fixed key order, with a short comment header.
pub fn render(s: &Settings) -> String {
    let edge = match s.edge {
        Edge::Bottom => "bottom",
        Edge::Top => "top",
    };
    let hide = match s.hide {
        HideMode::Never => "never",
        HideMode::Always => "always",
        HideMode::Reaching => "reaching",
    };
    let theme = match s.theme {
        ThemeChoice::Auto => "auto",
        ThemeChoice::Dark => "dark",
        ThemeChoice::Light => "light",
    };
    format!(
        "# Rust Bar settings\nclock24={}\nseconds={}\nclips={}\nedge={}\nhide={}\nstrip={}\ntheme={}\naccent={}\nclock={}\nfirstday={}\nmotion={}\nname={}\nlanguage={}\nsize={}\ngreeting={}\nstats={}\ntray={}\n",
        Settings::bit(s.use_24h()),
        Settings::bit(s.seconds),
        Settings::bit(s.clips),
        edge,
        hide,
        Settings::bit(s.strip),
        theme,
        s.accent.name(),
        s.clock_mode.name(),
        s.first_day.name(),
        s.motion.name(),
        clean_name(&s.name),
        s.language,
        s.size,
        Settings::bit(s.greeting),
        Settings::bit(s.stats),
        Settings::bit(s.tray),
    )
}

/// The settings file in a data folder, the backup name and the temp name.
pub fn settings_path(dir: &Path) -> PathBuf {
    dir.join("settings.ini")
}
pub fn broken_path(dir: &Path) -> PathBuf {
    dir.join("settings.broken.ini")
}
fn temp_path(dir: &Path) -> PathBuf {
    dir.join("settings.ini.tmp")
}

/// Load from a data folder. A missing file gives defaults. A file that cannot be
/// read as text is kept aside as `settings.broken.ini` (once; an older backup is
/// not overwritten) and defaults are used.
pub fn load_from_dir(dir: &Path) -> Settings {
    let path = settings_path(dir);
    match std::fs::read(&path) {
        Ok(bytes) => match String::from_utf8(bytes) {
            Ok(text) => parse(&text),
            Err(_) => {
                let broken = broken_path(dir);
                if !broken.exists() {
                    let _ = std::fs::copy(&path, &broken);
                }
                Settings::default()
            }
        },
        Err(_) => Settings::default(),
    }
}

/// Save into a data folder safely: write a temp file next to the old one, then
/// swap it in. A power cut leaves either the old or the new file, never half.
pub fn save_to_dir(dir: &Path, s: &Settings) -> std::io::Result<()> {
    std::fs::create_dir_all(dir)?;
    let tmp = temp_path(dir);
    let dst = settings_path(dir);
    std::fs::write(&tmp, render(s))?;
    match std::fs::rename(&tmp, &dst) {
        Ok(()) => Ok(()),
        Err(e) => {
            let _ = std::fs::remove_file(&tmp);
            Err(e)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(name: &str) -> PathBuf {
        let p = std::env::temp_dir().join(format!("rustbar-core-test-{}-{}", name, std::process::id()));
        let _ = std::fs::remove_dir_all(&p);
        std::fs::create_dir_all(&p).unwrap();
        p
    }

    #[test]
    fn defaults_round_trip() {
        let s = Settings::default();
        assert_eq!(parse(&render(&s)), s);
        assert_eq!(s.edge, Edge::Bottom);
        assert_eq!(s.hide, HideMode::Never);
        assert_eq!(s.theme, ThemeChoice::Auto);
        assert_eq!(s.accent, AccentChoice::Dusk);
    }

    #[test]
    fn old_files_with_three_keys_still_load() {
        let s = parse("# Rust Bar settings\nclock24=0\nseconds=1\nclips=1\n");
        assert!(!s.clock24);
        assert!(s.seconds);
        assert!(s.clips);
        assert_eq!(s.edge, Edge::Bottom);
        assert_eq!(s.hide, HideMode::Never);
        assert_eq!(s.theme, ThemeChoice::Auto);
    }

    #[test]
    fn parse_accepts_comments_blanks_unknown_and_sloppy_values() {
        let s = parse("# note\n\n clock24 = 0 \nseconds=true\nclips=maybe\nother=1\n");
        assert!(!s.clock24);
        assert!(s.seconds);
        assert!(s.clips, "wrong value falls back to default, not false");
    }

    #[test]
    fn new_keys_parse_and_round_trip() {
        for (text, edge, hide, strip, theme, accent) in [
            ("edge=top\nhide=always\nstrip=1\ntheme=light\naccent=sea\n", Edge::Top, HideMode::Always, true, ThemeChoice::Light, AccentChoice::Sea),
            ("edge=bottom\nhide=reaching\nstrip=0\ntheme=dark\naccent=mint\n", Edge::Bottom, HideMode::Reaching, false, ThemeChoice::Dark, AccentChoice::Mint),
            ("edge=sideways\nhide=sometimes\ntheme=neon\naccent=blue\n", Edge::Bottom, HideMode::Never, false, ThemeChoice::Auto, AccentChoice::Dusk),
        ] {
            let s = parse(text);
            assert_eq!((s.edge, s.hide, s.strip, s.theme, s.accent), (edge, hide, strip, theme, accent), "{text}");
            assert_eq!(parse(&render(&s)), s, "round trip for {text}");
        }
    }

    #[test]
    fn accent_names_are_stable() {
        for n in AccentChoice::NAMES {
            let a = AccentChoice::from_name(n).unwrap();
            assert_eq!(a.name(), n);
        }
        assert_eq!(AccentChoice::from_name("SEA"), Some(AccentChoice::Sea));
        assert_eq!(AccentChoice::from_name("nope"), None);
    }

    #[test]
    fn save_then_load_gives_the_same_values() {
        let dir = temp_dir("roundtrip");
        let s = Settings {
            clock24: false,
            seconds: true,
            clips: false,
            edge: Edge::Top,
            hide: HideMode::Always,
            strip: true,
            theme: ThemeChoice::Light,
            accent: AccentChoice::Rose,
            clock_mode: ClockMode::H12,
            first_day: FirstDay::Monday,
            motion: MotionChoice::Calm,
            name: "Alex".to_string(),
            language: "de".to_string(),
            size: 115,
            greeting: false,
            stats: false,
            tray: true,
        };
        save_to_dir(&dir, &s).unwrap();
        assert_eq!(load_from_dir(&dir), s);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn clock_mode_and_old_clock24_work_together() {
        let auto = parse("clock24=0\nclock=auto\n");
        assert!(!auto.use_24h(), "auto follows the old flag");
        let h24 = parse("clock24=0\nclock=24\n");
        assert!(h24.use_24h(), "explicit 24 h wins");
        let h12 = parse("clock24=1\nclock=12\n");
        assert!(!h12.use_24h(), "explicit 12 h wins");
        assert_eq!(parse(&render(&h12)).clock_mode, ClockMode::H12);
    }

    #[test]
    fn new_customisation_keys_parse_with_fallbacks() {
        let s = parse("motion=calm\nfirstday=sat\nsize=999\nname=  Rajkumar \t.bad\nlanguage=fr\ngreeting=0\nstats=0\ntray=0\n");
        assert_eq!(s.motion, MotionChoice::Calm);
        assert_eq!(s.first_day, FirstDay::Saturday);
        assert_eq!(s.size, SIZE_MAX, "clamped to the top");
        assert_eq!(s.name, "Rajkumar .bad");
        assert_eq!(s.language, "auto", "unknown language keeps the default");
        assert!(!s.greeting && !s.stats && !s.tray);
        let small = parse("size=10\n");
        assert_eq!(small.size, SIZE_MIN);
        assert_eq!(parse("size=abc\n").size, 100);
    }

    #[test]
    fn name_falls_back_to_the_windows_user_and_is_cleaned() {
        let d = Settings::default();
        assert_eq!(d.user_name("raj"), "raj");
        let named = parse("name=Alex\n");
        assert_eq!(named.user_name("raj"), "Alex");
        assert_eq!(clean_name("a\nb\tc"), "abc");
        assert_eq!(clean_name(&"x".repeat(50)).chars().count(), 24);
    }

    #[test]
    fn missing_file_gives_defaults() {
        let dir = temp_dir("missing");
        assert_eq!(load_from_dir(&dir), Settings::default());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn unreadable_file_is_kept_as_broken() {
        let dir = temp_dir("broken");
        let path = settings_path(&dir);
        std::fs::write(&path, [0xFFu8, 0xFE, 0x00, 0x80]).unwrap();
        let s = load_from_dir(&dir);
        assert_eq!(s, Settings::default());
        assert!(broken_path(&dir).exists(), "broken copy kept");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
