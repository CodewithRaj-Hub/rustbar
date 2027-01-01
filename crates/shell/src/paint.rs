//! Painting helpers that turn the pure `compose` styles into GDI calls.

use rustbar_compose::glass::GlassStyle;
use rustbar_platform::ffi::RECT;
use rustbar_platform::util::{rect, Gfx};

/// Draw a glass card: soft shadow under it, a 1px rim, then the fill inside.
/// `radius_px` is already in physical pixels.
pub fn glass(gfx: &Gfx, r: RECT, radius_px: i32, s: &GlassStyle) {
    if r.right <= r.left || r.bottom <= r.top {
        return;
    }
    let radius = radius_px.max(1);
    if s.shadow_on {
        gfx.fill_round(
            rect(r.left + 1, r.top + 3, r.right - 1, r.bottom + 4),
            radius + 1,
            s.shadow.to_colorref(),
        );
    }
    gfx.fill_round(r, radius, s.rim.to_colorref());
    let d = s.fill_inset() as i32;
    gfx.fill_round(
        rect(r.left + d, r.top + d, r.right - d, r.bottom - d),
        (radius - d).max(1),
        s.fill.to_colorref(),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_rect_is_skipped_without_a_surface() {
        // A GDI-free sanity check of the geometry guard: no panic and no call.
        let gfx = Gfx { dc: 0 };
        glass(&gfx, rect(10, 10, 10, 20), 8, &GlassStyle::from_theme(&rustbar_shapes::Theme::dark()));
        glass(&gfx, rect(10, 10, 5, 20), 8, &GlassStyle::from_theme(&rustbar_shapes::Theme::dark()));
    }
}
