//! Theme tokens: one table for light, one for dark, plus named wallpaper accents.

use crate::color::Rgb;

/// Light or dark look, before a wallpaper palette is applied.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Light,
    Dark,
}

/// All colours a view needs. Names come from the design document.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Theme {
    /// Page / desktop background.
    pub page: Rgb,
    /// Headings and body text.
    pub ink: Rgb,
    /// Secondary text.
    pub soft: Rgb,
    /// Captions and footer.
    pub dim: Rgb,
    /// Hairlines and card borders.
    pub line: Rgb,
    /// Subtle fills and code blocks.
    pub quiet: Rgb,
    /// Pressed state.
    pub press: Rgb,
    /// Small dots and bullets.
    pub dot: Rgb,
    /// Card background on a tinted page.
    pub card: Rgb,
    /// Primary accent: buttons, links, highlights.
    pub accent: Rgb,
    /// Text on top of `accent`.
    pub on_accent: Rgb,
    /// Glass tint.
    pub glass: Rgb,
    /// Glass rim highlight.
    pub rim: Rgb,
    pub mode: Mode,
}

impl Theme {
    pub const fn light() -> Theme {
        Theme {
            page: Rgb::new(0xFF, 0xFF, 0xFF),
            ink: Rgb::new(0x18, 0x16, 0x1C),
            soft: Rgb::new(0x5C, 0x58, 0x66),
            dim: Rgb::new(0x71, 0x6D, 0x7B),
            line: Rgb::new(0xE4, 0xE2, 0xE8),
            quiet: Rgb::new(0xF3, 0xF2, 0xF5),
            press: Rgb::new(0xE8, 0xE6, 0xEC),
            dot: Rgb::new(0xCB, 0xC7, 0xD2),
            card: Rgb::new(0xFF, 0xFF, 0xFF),
            accent: Rgb::new(0x7A, 0x4F, 0xC4),
            on_accent: Rgb::new(0xFF, 0xFF, 0xFF),
            glass: Rgb::new(0xF7, 0xF5, 0xFA),
            rim: Rgb::new(0xFF, 0xFF, 0xFF),
            mode: Mode::Light,
        }
    }

    pub const fn dark() -> Theme {
        Theme {
            page: Rgb::new(0x14, 0x12, 0x17),
            ink: Rgb::new(0xF4, 0xF2, 0xF7),
            soft: Rgb::new(0xAB, 0xA6, 0xB5),
            dim: Rgb::new(0x8B, 0x86, 0x95),
            line: Rgb::new(0x2E, 0x2B, 0x34),
            quiet: Rgb::new(0x21, 0x1F, 0x26),
            press: Rgb::new(0x2C, 0x29, 0x32),
            dot: Rgb::new(0x4A, 0x46, 0x53),
            card: Rgb::new(0x2C, 0x29, 0x33),
            accent: Rgb::new(0xB7, 0x96, 0xF2),
            on_accent: Rgb::new(0x17, 0x14, 0x1C),
            glass: Rgb::new(0x10, 0x13, 0x16),
            rim: Rgb::new(0xFF, 0xFF, 0xFF),
            mode: Mode::Dark,
        }
    }

    pub const fn for_mode(mode: Mode) -> Theme {
        match mode {
            Mode::Light => Theme::light(),
            Mode::Dark => Theme::dark(),
        }
    }

    /// The same theme with another accent colour and a fitting text colour on it.
    pub fn with_accent(mut self, accent: Rgb) -> Theme {
        self.accent = accent;
        self.on_accent = Rgb::readable_text(accent);
        self
    }
}

/// An accent for the light and the dark theme, taken from one wallpaper.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Accent {
    pub light: Rgb,
    pub dark: Rgb,
}

/// Default accent (a calm violet).
pub const DUSK: Accent = Accent { light: Rgb::from_hex(0x7A4FC4), dark: Rgb::from_hex(0xB796F2) };
pub const SEA: Accent = Accent { light: Rgb::from_hex(0x1267C4), dark: Rgb::from_hex(0x7DB8FF) };
pub const MINT: Accent = Accent { light: Rgb::from_hex(0x0B7A66), dark: Rgb::from_hex(0x5FD6BB) };
pub const ROSE: Accent = Accent { light: Rgb::from_hex(0xB3304F), dark: Rgb::from_hex(0xFFA0B4) };

pub const ALL_ACCENTS: [(&str, Accent); 4] =
    [("dusk", DUSK), ("sea", SEA), ("mint", MINT), ("rose", ROSE)];

/// Theme for a mode with a named accent.
pub fn themed(mode: Mode, accent: Accent) -> Theme {
    let c = match mode {
        Mode::Light => accent.light,
        Mode::Dark => accent.dark,
    };
    Theme::for_mode(mode).with_accent(c)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: Rgb, b: Rgb) -> bool {
        (a.r as i32 - b.r as i32).abs() <= 2
            && (a.g as i32 - b.g as i32).abs() <= 2
            && (a.b as i32 - b.b as i32).abs() <= 2
    }

    #[test]
    fn body_text_passes_wcag_aa_in_both_themes() {
        for t in [Theme::light(), Theme::dark()] {
            for (name, c) in [("ink", t.ink), ("soft", t.soft), ("dim", t.dim)] {
                let r = c.contrast(t.page);
                assert!(r >= 4.5, "{name} on page is {r:.2} in {:?}", t.mode);
            }
        }
    }

    #[test]
    fn accent_text_passes_wcag_aa_on_its_own_colour() {
        for a in [DUSK, SEA, MINT, ROSE] {
            for mode in [Mode::Light, Mode::Dark] {
                let t = themed(mode, a);
                let r = t.on_accent.contrast(t.accent);
                assert!(r >= 4.5, "on_accent on accent is {r:.2} in {mode:?}");
            }
        }
    }

    #[test]
    fn named_accents_match_the_spec() {
        assert_eq!(DUSK.light, Rgb::from_hex(0x7A4FC4));
        assert_eq!(SEA.dark, Rgb::from_hex(0x7DB8FF));
        assert_eq!(MINT.light, Rgb::from_hex(0x0B7A66));
        assert_eq!(ROSE.dark, Rgb::from_hex(0xFFA0B4));
        assert_eq!(ALL_ACCENTS.len(), 4);
    }

    #[test]
    fn with_accent_changes_only_accent_and_on_accent() {
        let base = Theme::dark();
        let t = base.with_accent(SEA.dark);
        assert_eq!(t.accent, SEA.dark);
        assert_eq!(t.page, base.page);
        assert_eq!(t.ink, base.ink);
        // dark blue accent gets white text, light yellow would get dark text
        assert!(close(t.on_accent, Rgb::readable_text(SEA.dark)));
    }
}
