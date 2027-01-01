//! Plain sRGB colour with the few rules the UI needs.

/// Red, green and blue, 0..=255 each.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Rgb {
    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Rgb { r, g, b }
    }

    /// From `0xRRGGBB`.
    pub const fn from_hex(hex: u32) -> Self {
        Rgb {
            r: ((hex >> 16) & 0xFF) as u8,
            g: ((hex >> 8) & 0xFF) as u8,
            b: (hex & 0xFF) as u8,
        }
    }

    /// To `0x00BBGGRR`, the byte order Windows GDI expects (COLORREF).
    pub const fn to_colorref(self) -> u32 {
        (self.r as u32) | ((self.g as u32) << 8) | ((self.b as u32) << 16)
    }

    /// Blend `self` towards `other`; `t` is clamped to 0..=1.
    pub fn mix(self, other: Rgb, t: f32) -> Rgb {
        let t = t.clamp(0.0, 1.0);
        let f = |a: u8, b: u8| -> u8 { (a as f32 + (b as f32 - a as f32) * t).round().clamp(0.0, 255.0) as u8 };
        Rgb::new(f(self.r, other.r), f(self.g, other.g), f(self.b, other.b))
    }

    /// Perceived brightness, 0 (black) .. 1 (white) (ITU-R BT.709 luma).
    pub fn luma(self) -> f32 {
        (0.2126 * self.r as f32 + 0.7152 * self.g as f32 + 0.0722 * self.b as f32) / 255.0
    }

    /// Saturation guess: how far the channel spread is from grey, 0..1.
    pub fn saturation(self) -> f32 {
        let max = self.r.max(self.g).max(self.b) as f32;
        let min = self.r.min(self.g).min(self.b) as f32;
        (max - min) / 255.0
    }

    /// WCAG relative luminance, 0..1 (linearised).
    pub fn relative_luminance(self) -> f32 {
        fn lin(c: u8) -> f32 {
            let s = c as f32 / 255.0;
            if s <= 0.04045 {
                s / 12.92
            } else {
                ((s + 0.055) / 1.055).powf(2.4)
            }
        }
        0.2126 * lin(self.r) + 0.7152 * lin(self.g) + 0.0722 * lin(self.b)
    }

    /// WCAG contrast ratio between two colours, 1..21.
    pub fn contrast(self, other: Rgb) -> f32 {
        let a = self.relative_luminance();
        let b = other.relative_luminance();
        let (hi, lo) = if a >= b { (a, b) } else { (b, a) };
        (hi + 0.05) / (lo + 0.05)
    }

    /// Pick a readable text colour (near-black or white) on this background.
    pub fn readable_text(on: Rgb) -> Rgb {
        const LIGHT: Rgb = Rgb::new(0xFF, 0xFF, 0xFF);
        const DARK: Rgb = Rgb::new(0x17, 0x14, 0x1C);
        if on.contrast(LIGHT) >= on.contrast(DARK) {
            LIGHT
        } else {
            DARK
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hex_and_colorref() {
        let c = Rgb::from_hex(0x7a4fc4);
        assert_eq!(c, Rgb::new(0x7a, 0x4f, 0xc4));
        assert_eq!(c.to_colorref(), 0x00c4_4f7a);
    }

    #[test]
    fn mix_ends_and_middle() {
        let a = Rgb::new(0, 0, 0);
        let b = Rgb::new(200, 100, 50);
        assert_eq!(a.mix(b, 0.0), a);
        assert_eq!(a.mix(b, 1.0), b);
        assert_eq!(a.mix(b, 0.5), Rgb::new(100, 50, 25));
        assert_eq!(a.mix(b, 2.0), b, "clamped");
        assert_eq!(a.mix(b, -1.0), a, "clamped");
    }

    #[test]
    fn contrast_black_on_white_is_max() {
        let b = Rgb::new(0, 0, 0);
        let w = Rgb::new(255, 255, 255);
        assert!((b.contrast(w) - 21.0).abs() < 0.01);
        assert!((b.contrast(b) - 1.0).abs() < 0.001);
    }

    #[test]
    fn readable_text_picks_dark_on_light_and_light_on_dark() {
        let dark = Rgb::readable_text(Rgb::new(255, 255, 255));
        assert!(dark.luma() < 0.2);
        let light = Rgb::readable_text(Rgb::new(20, 18, 23));
        assert!(light.luma() > 0.8);
    }

    #[test]
    fn saturation_of_grey_is_zero() {
        assert_eq!(Rgb::new(128, 128, 128).saturation(), 0.0);
        assert!(Rgb::new(255, 0, 0).saturation() > 0.9);
    }
}
