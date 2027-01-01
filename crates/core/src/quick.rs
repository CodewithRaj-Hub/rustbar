//! Quick-settings tiles: which tiles are on the panel, in which order.
//! The shell draws and runs each tile; this file holds the rules and names.

/// The tiles the panel can show. (Only the choice is here, not the action.)
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Tile {
    Wifi,
    Bluetooth,
    Sound,
    PerAppVolume,
    Brightness,
    PowerMode,
    NightLight,
    ColourPicker,
    Language,
    TrayIcons,
    DarkMode,
    Airplane,
    Hotspot,
    Vpn,
    BatterySaver,
    MuteMics,
}

impl Tile {
    /// Stable name used in `settings.ini` (`quick=` line).
    pub fn name(self) -> &'static str {
        match self {
            Tile::Wifi => "wifi",
            Tile::Bluetooth => "bluetooth",
            Tile::Sound => "sound",
            Tile::PerAppVolume => "perapp",
            Tile::Brightness => "brightness",
            Tile::PowerMode => "power",
            Tile::NightLight => "nightlight",
            Tile::ColourPicker => "colour",
            Tile::Language => "language",
            Tile::TrayIcons => "tray",
            Tile::DarkMode => "dark",
            Tile::Airplane => "airplane",
            Tile::Hotspot => "hotspot",
            Tile::Vpn => "vpn",
            Tile::BatterySaver => "battery",
            Tile::MuteMics => "muted",
        }
    }

    pub fn from_name(s: &str) -> Option<Tile> {
        ALL.iter().copied().find(|t| t.name() == s.trim())
    }

    /// Localized label is the shell's work; this is the English fallback.
    pub fn label(self) -> &'static str {
        match self {
            Tile::Wifi => "Wi-Fi",
            Tile::Bluetooth => "Bluetooth",
            Tile::Sound => "Sound",
            Tile::PerAppVolume => "App volume",
            Tile::Brightness => "Brightness",
            Tile::PowerMode => "Power mode",
            Tile::NightLight => "Night light",
            Tile::ColourPicker => "Colour picker",
            Tile::Language => "Language",
            Tile::TrayIcons => "Tray icons",
            Tile::DarkMode => "Dark mode",
            Tile::Airplane => "Airplane mode",
            Tile::Hotspot => "Hotspot",
            Tile::Vpn => "VPN",
            Tile::BatterySaver => "Battery saver",
            Tile::MuteMics => "Mute mics",
        }
    }
}

pub const ALL: [Tile; 16] = [
    Tile::Wifi,
    Tile::Bluetooth,
    Tile::Sound,
    Tile::PerAppVolume,
    Tile::Brightness,
    Tile::PowerMode,
    Tile::NightLight,
    Tile::ColourPicker,
    Tile::Language,
    Tile::TrayIcons,
    Tile::DarkMode,
    Tile::Airplane,
    Tile::Hotspot,
    Tile::Vpn,
    Tile::BatterySaver,
    Tile::MuteMics,
];

/// Tiles on the panel at first start.
pub const DEFAULT_ON: [Tile; 6] =
    [Tile::Wifi, Tile::Bluetooth, Tile::Sound, Tile::Brightness, Tile::PowerMode, Tile::NightLight];

/// The chosen tiles and their order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tiles {
    pub on: Vec<Tile>,
}

impl Tiles {
    pub fn default_layout() -> Self {
        Tiles { on: DEFAULT_ON.to_vec() }
    }

    /// From a settings line: comma-separated names. Unknown names are skipped.
    /// An empty line gives the default layout.
    pub fn parse(text: &str) -> Self {
        let mut on: Vec<Tile> = Vec::new();
        for part in text.split(',') {
            if let Some(t) = Tile::from_name(part) {
                if !on.contains(&t) {
                    on.push(t);
                }
            }
        }
        if on.is_empty() {
            Tiles::default_layout()
        } else {
            Tiles { on }
        }
    }

    pub fn render(&self) -> String {
        self.on.iter().map(|t| t.name()).collect::<Vec<_>>().join(",")
    }

    pub fn contains(&self, t: Tile) -> bool {
        self.on.contains(&t)
    }

    /// Switch a tile on (at the end) or off. Returns the new state (true = on).
    pub fn toggle(&mut self, t: Tile) -> bool {
        if let Some(i) = self.on.iter().position(|&x| x == t) {
            self.on.remove(i);
            false
        } else {
            self.on.push(t);
            true
        }
    }

    /// Move a tile one place earlier (`delta` -1) or later (+1). Returns its new index.
    pub fn move_by(&mut self, index: usize, delta: i32) -> Option<usize> {
        if index >= self.on.len() {
            return None;
        }
        let to = (index as i32 + delta).clamp(0, self.on.len() as i32 - 1) as usize;
        let t = self.on.remove(index);
        self.on.insert(to, t);
        Some(to)
    }

    /// Tiles not on the panel yet, in the fixed list order.
    pub fn available(&self) -> Vec<Tile> {
        ALL.iter().copied().filter(|t| !self.on.contains(t)).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_layout_has_six_tiles_in_order() {
        let t = Tiles::default_layout();
        assert_eq!(t.on.len(), 6);
        assert_eq!(t.on[0], Tile::Wifi);
        assert!(t.contains(Tile::NightLight));
        assert!(!t.contains(Tile::Vpn));
    }

    #[test]
    fn toggle_adds_at_the_end_and_removes() {
        let mut t = Tiles::default_layout();
        assert!(t.toggle(Tile::DarkMode));
        assert_eq!(*t.on.last().unwrap(), Tile::DarkMode);
        assert!(!t.toggle(Tile::DarkMode));
        assert!(!t.contains(Tile::DarkMode));
        assert_eq!(t.on.len(), 6);
    }

    #[test]
    fn move_by_clamps_at_the_ends() {
        let mut t = Tiles::default_layout();
        assert_eq!(t.move_by(0, -1), Some(0));
        assert_eq!(t.on[0], Tile::Wifi, "already first");
        assert_eq!(t.move_by(5, 1), Some(5));
        assert_eq!(t.on[5], Tile::NightLight, "already last");
        assert_eq!(t.move_by(1, 1), Some(2));
        assert_eq!(t.on[2], Tile::Bluetooth);
        assert_eq!(t.move_by(99, 1), None);
    }

    #[test]
    fn parse_and_render_round_trip_and_skip_unknown() {
        let mut t = Tiles::default_layout();
        t.toggle(Tile::Vpn);
        let text = t.render();
        assert_eq!(Tiles::parse(&text), t);
        let p = Tiles::parse("wifi, nope ,dark,wifi,bluetooth");
        assert_eq!(p.on, vec![Tile::Wifi, Tile::DarkMode, Tile::Bluetooth], "unknown and duplicate skipped");
        assert_eq!(Tiles::parse(""), Tiles::default_layout(), "empty line = defaults");
        assert_eq!(Tiles::parse("nope"), Tiles::default_layout());
    }

    #[test]
    fn available_lists_the_rest_in_fixed_order() {
        let t = Tiles::default_layout();
        let a = t.available();
        assert!(!a.contains(&Tile::Wifi));
        assert_eq!(a.len(), ALL.len() - 6);
        for (i, w) in a.windows(2).enumerate() {
            let pos = |tile: Tile| ALL.iter().position(|&x| x == tile).unwrap();
            assert!(pos(w[0]) < pos(w[1]), "fixed order at {i}");
        }
    }

    #[test]
    fn names_are_unique_and_round_trip() {
        let mut seen = Vec::new();
        for t in ALL {
            assert!(Tile::from_name(t.name()) == Some(t));
            assert!(!seen.contains(&t.name()), "duplicate name {}", t.name());
            seen.push(t.name());
            assert!(!t.label().is_empty());
        }
    }
}
