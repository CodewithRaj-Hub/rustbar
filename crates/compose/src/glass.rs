//! Glass style: what a glass card is made of (backdrop, tint, rim, shadow).
//! Painting the style with GDI is the shell's work.

use rustbar_shapes::{Mode, Rgb, Theme};

/// What sits behind the glass.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Backdrop {
    /// Blurred windows behind (needs a live DWM backdrop).
    Live,
    /// A blurred wallpaper picture painted once.
    Wallpaper,
    /// Plain solid colour (also used when transparency is off or in contrast themes).
    Solid,
}

/// One glass look, derived from the theme tokens.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GlassStyle {
    pub backdrop: Backdrop,
    /// Body colour of the card.
    pub fill: Rgb,
    /// 1px rim highlight.
    pub rim: Rgb,
    /// Soft shadow colour under the card.
    pub shadow: Rgb,
    /// Whether to draw a shadow at all.
    pub shadow_on: bool,
    /// Corner radius in logical pixels.
    pub radius: f32,
}

impl GlassStyle {
    /// Build the glass for a theme. Dark themes use darker glass; light themes
    /// use near-white glass. Contrast mode calls `solid`.
    pub fn from_theme(t: &Theme) -> Self {
        let strength = match t.mode {
            Mode::Dark => 0.84,
            Mode::Light => 0.74,
        };
        let fill = t.page.mix(t.glass, strength);
        GlassStyle {
            backdrop: Backdrop::Wallpaper,
            fill,
            rim: t.rim,
            shadow: t.page.mix(Rgb::new(0, 0, 0), 0.45),
            shadow_on: true,
            radius: 16.0,
        }
    }

    /// Plain solid look for contrast themes: no glass, strong outline colour.
    pub fn solid(t: &Theme) -> Self {
        GlassStyle {
            backdrop: Backdrop::Solid,
            fill: t.card,
            rim: t.line,
            shadow: t.page,
            shadow_on: false,
            radius: 12.0,
        }
    }

    /// 1px inner offset rectangle for the fill (rim stays visible around it).
    pub fn fill_inset(&self) -> f32 {
        1.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dark_and_light_glass_are_different() {
        let d = GlassStyle::from_theme(&Theme::dark());
        let l = GlassStyle::from_theme(&Theme::light());
        assert!(d.fill.luma() < l.fill.luma());
        assert!(d.shadow_on);
    }

    #[test]
    fn solid_has_no_shadow_and_outline_rim() {
        let t = Theme::dark();
        let s = GlassStyle::solid(&t);
        assert_eq!(s.backdrop, Backdrop::Solid);
        assert!(!s.shadow_on);
        assert_eq!(s.rim, t.line);
        assert_eq!(s.fill, t.card);
    }

    #[test]
    fn glass_stays_close_to_its_theme_page() {
        for mode in [Mode::Light, Mode::Dark] {
            let t = Theme::for_mode(mode);
            let s = GlassStyle::from_theme(&t);
            assert!(s.fill.contrast(t.page) < 1.6, "glass should feel like the page");
        }
    }
}
