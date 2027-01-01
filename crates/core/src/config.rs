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

macro_rules! choice {
    ($name:ident { $($variant:ident => $text:literal),+ $(,)? }) => {
        impl $name {
            pub fn name(self) -> &'static str {
                match self {
                    $($name::$variant => $text),+
                }
            }
            pub fn from_name(s: &str) -> Option<$name> {
                match s.trim().to_ascii_lowercase().as_str() {
                    $($text => Some($name::$variant)),+,
                    _ => None,
                }
            }
        }
    };
}

/// What sits behind the glass: live blur, wallpaper, or a solid colour.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BackdropChoice {
    Live,
    Wallpaper,
    Solid,
}
choice!(BackdropChoice { Live => "live", Wallpaper => "wallpaper", Solid => "solid" });

/// Glass island border: none, normal, or clearer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BorderChoice {
    Off,
    Normal,
    Clearer,
}
choice!(BorderChoice { Off => "off", Normal => "normal", Clearer => "clearer" });

/// What one app button does when the app has several windows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MultiWindow {
    /// One icon per app. A click goes to the next window.
    NextOne,
    /// One icon per app. A click lists all windows.
    ShowAll,
    /// One icon for each window.
    IconEach,
}
choice!(MultiWindow { NextOne => "next", ShowAll => "all", IconEach => "each" });

/// What the mouse wheel over an app button does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScrollOver {
    Off,
    Windows,
    Volume,
}
choice!(ScrollOver { Off => "off", Windows => "windows", Volume => "volume" });

/// Which open apps show on a bar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpenApps {
    /// Every open app on every bar.
    EveryApp,
    /// All apps on the main screen only.
    AllOnMain,
    /// Only the apps that sit on that screen.
    OnlyOwn,
}
choice!(OpenApps { EveryApp => "every", AllOnMain => "main", OnlyOwn => "own" });

/// Power saving for the glass backdrop.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SavePower {
    LikeWindows,
    Always,
    Never,
}
choice!(SavePower { LikeWindows => "likewindows", Always => "always", Never => "never" });

/// When to show previews of app windows on hover.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PreviewChoice {
    Always,
    Several,
    Off,
}
choice!(PreviewChoice { Always => "always", Several => "several", Off => "off" });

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
    // --- v0.5: glass, bar and app options from the Smooth settings pages ---
    /// What sits behind the glass.
    pub backdrop: BackdropChoice,
    /// Glass tint in percent (0..=100): how strongly the accent colours the glass.
    pub tint: u8,
    /// Rim strength in percent (0..=100).
    pub shadows: u8,
    /// Corner roundness in percent (0..=100).
    pub corners: u8,
    /// Island border style.
    pub border: BorderChoice,
    /// Power saving choice (stored for the settings page).
    pub save_power: SavePower,
    /// Use the album cover colour for the accent (stored for now).
    pub album_color: bool,
    /// Gap between the bar and the screen edge, in pixels (0..=20).
    pub bar_gap: u8,
    /// Keep screen space for the bar.
    pub keep_space: bool,
    /// Start with Windows (stored for the settings page).
    pub start_windows: bool,
    /// Which open apps show on a bar.
    pub open_apps: OpenApps,
    /// How several windows of one app show.
    pub multi_window: MultiWindow,
    /// Mouse wheel over an app button.
    pub scroll_over: ScrollOver,
    /// Recently used apps on the bar (0..=10; stored for now).
    pub recently_used: u8,
    /// Middle click on an app closes all its windows.
    pub middle_close: bool,
    /// Show the Recycle Bin behind the apps (stored for now).
    pub recycle_bin: bool,
    /// Show the app name on the pill while pointing at an app icon.
    pub show_names: bool,
    /// Extra items in the app menu (stored for now).
    pub app_menu: bool,
    /// Show a count badge on grouped app icons.
    pub badges: bool,
    /// Window previews on hover (stored for now).
    pub previews: PreviewChoice,
    /// Grow the home panel from the pill.
    pub panel_grow: bool,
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
            backdrop: BackdropChoice::Live,
            tint: 50,
            shadows: 100,
            corners: 100,
            border: BorderChoice::Normal,
            save_power: SavePower::LikeWindows,
            album_color: false,
            bar_gap: 8,
            keep_space: true,
            start_windows: false,
            open_apps: OpenApps::EveryApp,
            multi_window: MultiWindow::NextOne,
            scroll_over: ScrollOver::Off,
            recently_used: 0,
            middle_close: false,
            recycle_bin: false,
            show_names: true,
            app_menu: true,
            badges: true,
            previews: PreviewChoice::Always,
            panel_grow: true,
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
            "tint" => s.tint = clamp_u8(&v, 0, 100, 50),
            "shadows" => s.shadows = clamp_u8(&v, 0, 100, 100),
            "corners" => s.corners = clamp_u8(&v, 0, 100, 100),
            "bargap" => s.bar_gap = clamp_u8(&v, 0, 20, 8),
            "recent" => s.recently_used = clamp_u8(&v, 0, 10, 0),
            "backdrop" => {
                if let Some(x) = BackdropChoice::from_name(&v) {
                    s.backdrop = x;
                }
            }
            "border" => {
                if let Some(x) = BorderChoice::from_name(&v) {
                    s.border = x;
                }
            }
            "savepower" => {
                if let Some(x) = SavePower::from_name(&v) {
                    s.save_power = x;
                }
            }
            "openapps" => {
                if let Some(x) = OpenApps::from_name(&v) {
                    s.open_apps = x;
                }
            }
            "multiwin" => {
                if let Some(x) = MultiWindow::from_name(&v) {
                    s.multi_window = x;
                }
            }
            "scrollover" => {
                if let Some(x) = ScrollOver::from_name(&v) {
                    s.scroll_over = x;
                }
            }
            "previews" => {
                if let Some(x) = PreviewChoice::from_name(&v) {
                    s.previews = x;
                }
            }
            "albumcolor" if on || off => s.album_color = on,
            "keepspace" if on || off => s.keep_space = on,
            "startwindows" if on || off => s.start_windows = on,
            "middleclose" if on || off => s.middle_close = on,
            "recyclebin" if on || off => s.recycle_bin = on,
            "shownames" if on || off => s.show_names = on,
            "appmenu" if on || off => s.app_menu = on,
            "badges" if on || off => s.badges = on,
            "panelgrow" if on || off => s.panel_grow = on,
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
        "# Rust Bar settings\nclock24={}\nseconds={}\nclips={}\nedge={}\nhide={}\nstrip={}\ntheme={}\naccent={}\nclock={}\nfirstday={}\nmotion={}\nname={}\nlanguage={}\nsize={}\ngreeting={}\nstats={}\ntray={}\nbackdrop={}\ntint={}\nshadows={}\ncorners={}\nborder={}\nsavepower={}\nalbumcolor={}\nbargap={}\nkeepspace={}\nstartwindows={}\nopenapps={}\nmultiwin={}\nscrollover={}\nrecent={}\nmiddleclose={}\nrecyclebin={}\nshownames={}\nappmenu={}\nbadges={}\npreviews={}\npanelgrow={}\n",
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
        s.backdrop.name(),
        s.tint,
        s.shadows,
        s.corners,
        s.border.name(),
        s.save_power.name(),
        Settings::bit(s.album_color),
        s.bar_gap,
        Settings::bit(s.keep_space),
        Settings::bit(s.start_windows),
        s.open_apps.name(),
        s.multi_window.name(),
        s.scroll_over.name(),
        s.recently_used,
        Settings::bit(s.middle_close),
        Settings::bit(s.recycle_bin),
        Settings::bit(s.show_names),
        Settings::bit(s.app_menu),
        Settings::bit(s.badges),
        s.previews.name(),
        Settings::bit(s.panel_grow),
    )
}

/// Read an integer setting inside `lo..=hi`; a bad value gives `dflt`.
fn clamp_u8(raw: &str, lo: u8, hi: u8, dflt: u8) -> u8 {
    match raw.trim().parse::<i32>() {
        Ok(n) => n.clamp(lo as i32, hi as i32) as u8,
        Err(_) => dflt,
    }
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
    fn v05_glass_and_app_keys_parse_with_clamps() {
        let s = parse(
            "backdrop=wallpaper\ntint=999\nshadows=0\ncorners=55\nborder=clearer\nsavepower=always\nalbumcolor=1\nbargap=99\nkeepspace=0\nstartwindows=1\nopenapps=own\nmultiwin=all\nscrollover=volume\nrecent=77\nmiddleclose=1\nrecyclebin=1\nshownames=0\nappmenu=0\nbadges=0\npreviews=several\npanelgrow=0\n",
        );
        assert_eq!(s.backdrop, BackdropChoice::Wallpaper);
        assert_eq!(s.tint, 100, "tint is clamped");
        assert_eq!(s.shadows, 0);
        assert_eq!(s.corners, 55);
        assert_eq!(s.border, BorderChoice::Clearer);
        assert_eq!(s.save_power, SavePower::Always);
        assert!(s.album_color);
        assert_eq!(s.bar_gap, 20, "bar gap is clamped");
        assert!(!s.keep_space && s.start_windows);
        assert_eq!(s.open_apps, OpenApps::OnlyOwn);
        assert_eq!(s.multi_window, MultiWindow::ShowAll);
        assert_eq!(s.scroll_over, ScrollOver::Volume);
        assert_eq!(s.recently_used, 10);
        assert!(s.middle_close && s.recycle_bin);
        assert!(!s.show_names && !s.app_menu && !s.badges);
        assert_eq!(s.previews, PreviewChoice::Several);
        assert!(!s.panel_grow);
        assert_eq!(parse(&render(&s)), s);
    }

    #[test]
    fn v05_bad_values_keep_defaults_and_names_are_stable() {
        let d = Settings::default();
        let s = parse("backdrop=glass\ntint=abc\nbargap=-5\nborder=thick\nmultiwin=two\npreviews=nope\n");
        assert_eq!((s.backdrop, s.tint, s.border, s.multi_window, s.previews), (d.backdrop, d.tint, d.border, d.multi_window, d.previews));
        assert_eq!(s.bar_gap, 0, "a number below the range is clamped, not reset");
        for n in ["live", "wallpaper", "solid"] {
            assert_eq!(BackdropChoice::from_name(n).unwrap().name(), n);
        }
        for n in ["off", "normal", "clearer"] {
            assert_eq!(BorderChoice::from_name(n).unwrap().name(), n);
        }
        for n in ["next", "all", "each"] {
            assert_eq!(MultiWindow::from_name(n).unwrap().name(), n);
        }
        for n in ["every", "main", "own"] {
            assert_eq!(OpenApps::from_name(n).unwrap().name(), n);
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
            backdrop: BackdropChoice::Solid,
            tint: 80,
            shadows: 40,
            corners: 60,
            border: BorderChoice::Clearer,
            save_power: SavePower::Never,
            album_color: true,
            bar_gap: 14,
            keep_space: false,
            start_windows: true,
            open_apps: OpenApps::OnlyOwn,
            multi_window: MultiWindow::ShowAll,
            scroll_over: ScrollOver::Volume,
            recently_used: 4,
            middle_close: true,
            recycle_bin: true,
            show_names: false,
            app_menu: false,
            badges: false,
            previews: PreviewChoice::Off,
            panel_grow: false,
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
    fn keep_space_defaults_on_and_bar_gap_defaults_to_eight() {
        let d = Settings::default();
        assert!(d.keep_space && d.keep_space && d.panel_grow);
        assert_eq!(d.bar_gap, 8);
        assert_eq!(d.multi_window, MultiWindow::NextOne, "one icon per app by default");
        assert_eq!(d.open_apps, OpenApps::EveryApp);
        assert!(d.badges && d.show_names);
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
