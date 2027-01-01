//! Take accent colours from the picture behind the bar.
//!
//! The input is a small list of samples (for example a wallpaper scaled down to
//! 32x18 pixels). The result is one accent for the light theme and one for the dark
//! theme, both readable on the page.

use crate::color::Rgb;

/// Wallpaper sample size we expect: small enough to be cheap, large enough to
/// hold the colours of the picture.
pub const SAMPLE_W: usize = 32;
pub const SAMPLE_H: usize = 18;

/// Find the most "colourful, common" colour in a list of samples.
/// Greys, near-white and near-black are ignored. Returns `None` when the picture
/// has no usable colour (a black and white wallpaper, for example).
pub fn dominant_color(samples: &[Rgb]) -> Option<Rgb> {
    // 4 bits per channel: 16 x 16 x 16 buckets.
    let mut count = [0u32; 4096];
    let mut sum = [(0u64, 0u64, 0u64); 4096];
    for &c in samples {
        let key = bucket(c);
        count[key] += 1;
        sum[key].0 += c.r as u64;
        sum[key].1 += c.g as u64;
        sum[key].2 += c.b as u64;
    }
    let mut best: Option<(f32, Rgb)> = None;
    for key in 0..4096 {
        let n = count[key];
        if n == 0 {
            continue;
        }
        let avg = Rgb::new(
            (sum[key].0 / n as u64) as u8,
            (sum[key].1 / n as u64) as u8,
            (sum[key].2 / n as u64) as u8,
        );
        let sat = avg.saturation();
        let luma = avg.luma();
        // Skip near-grey and extreme light/dark colours.
        if sat < 0.18 || luma < 0.12 || luma > 0.88 {
            continue;
        }
        // Prefer colour with presence: amount x saturation.
        let score = n as f32 * (0.35 + sat);
        if best.map_or(true, |(s, _)| score > s) {
            best = Some((score, avg));
        }
    }
    best.map(|(_, c)| c)
}

fn bucket(c: Rgb) -> usize {
    ((c.r as usize >> 4) << 8) | ((c.g as usize >> 4) << 4) | (c.b as usize >> 4)
}

/// Make an accent usable on the page: light accents are darkened a little so text
/// on them stays readable; dark accents are lightened.
pub fn fit_for_mode(mut c: Rgb, dark_mode: bool) -> Rgb {
    const WHITE: Rgb = Rgb::new(0xFF, 0xFF, 0xFF);
    const DARK: Rgb = Rgb::new(0x17, 0x14, 0x1C);
    let mut steps = 0;
    while Rgb::readable_text(c).contrast(c) < 4.5 && steps < 12 {
        c = if dark_mode { c.mix(WHITE, 0.12) } else { c.mix(DARK, 0.12) };
        steps += 1;
    }
    c
}

/// Accent pair from a wallpaper: (light theme accent, dark theme accent).
pub fn from_samples(samples: &[Rgb]) -> Option<(Rgb, Rgb)> {
    let base = dominant_color(samples)?;
    Some((fit_for_mode(base, false), fit_for_mode(base, true)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picks_the_saturated_colour_from_a_mixed_picture() {
        let mut v = vec![Rgb::new(40, 40, 40); 200];
        v.extend(vec![Rgb::new(230, 80, 60); 120]);
        v.extend(vec![Rgb::new(250, 250, 250); 100]);
        let c = dominant_color(&v).unwrap();
        assert!(c.r > 200 && c.g < 110 && c.b < 90, "got {c:?}");
    }

    #[test]
    fn greyscale_picture_has_no_accent() {
        let v: Vec<Rgb> = (0..=255).step_by(5).map(|g| Rgb::new(g, g, g)).collect();
        assert_eq!(dominant_color(&v), None);
        assert_eq!(from_samples(&v), None);
    }

    #[test]
    fn empty_input_is_none() {
        assert_eq!(dominant_color(&[]), None);
    }

    #[test]
    fn fitted_accents_carry_readable_text() {
        let v = vec![Rgb::new(20, 120, 220); 50];
        let (light, dark) = from_samples(&v).unwrap();
        assert!(Rgb::readable_text(light).contrast(light) >= 4.5);
        assert!(Rgb::readable_text(dark).contrast(dark) >= 4.5);
    }
}
