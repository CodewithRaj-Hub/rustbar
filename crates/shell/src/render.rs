//! Headless render check: `rustbar.exe --render bar out.png [scale=1.5]`.
//!
//! Paints one view with made-up data into a memory bitmap (no window, no
//! desktop change) and writes it as a PNG. This is how every visual phase is
//! checked without running the bar.

use crate::paint;
use rustbar_compose::glass::GlassStyle;
use rustbar_compose::png;
use rustbar_core::layout;
use rustbar_platform::ffi::*;
use rustbar_platform::util::{make_font, rect, Gfx};
use rustbar_shapes::{Mode, Theme};
use std::ffi::c_void;
use std::path::Path;

pub fn render(view: &str, out: &Path, scale: f32) -> Result<(), String> {
    if view != "bar" {
        return Err(format!("unknown view \"{}\" (known views: bar)", view));
    }
    let scale = if scale.is_finite() { scale.clamp(0.5, 4.0) } else { 1.0 };
    let w = (1200.0 * scale).round() as i32;
    let h = (110.0 * scale).round() as i32;
    unsafe {
        let screen = CreateCompatibleDC(0);
        if screen == 0 {
            return Err("could not create a drawing surface".into());
        }
        let bmi = BITMAPINFOHEADER {
            biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: w,
            biHeight: -h,
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB,
            biSizeImage: 0,
            biXPelsPerMeter: 0,
            biYPelsPerMeter: 0,
            biClrUsed: 0,
            biClrImportant: 0,
        };
        let mut bits: *mut c_void = std::ptr::null_mut();
        let bmp = CreateDIBSection(screen, &bmi, DIB_RGB_COLORS, &mut bits, 0, 0);
        if bmp == 0 || bits.is_null() {
            DeleteDC(screen);
            return Err("could not allocate the picture".into());
        }

        let gfx = Gfx { dc: screen };
        let theme = Theme::for_mode(Mode::Dark);
        gfx.fill_round(rect(0, 0, w, h), 0, theme.page.to_colorref());
        let glass = GlassStyle::from_theme(&theme);
        let edge = glass.fill.mix(theme.line, 0.55).to_colorref();
        let fill = glass.fill.mix(theme.page, 0.10).mix(theme.accent, 0.07).to_colorref();
        let gloss = glass.fill.mix(theme.rim, 0.20).mix(theme.accent, 0.12).to_colorref();
        let rim_hi = theme.rim.mix(theme.accent, 0.22).to_colorref();
        let accent = theme.accent.to_colorref();
        let soft_accent = theme.accent.mix(theme.card, 0.72).to_colorref();
        let ink = theme.ink.to_colorref();
        let dim = theme.dim.to_colorref();
        let surface = theme.quiet.to_colorref();
        let active = theme.press.to_colorref();
        let track = theme.dot.to_colorref();
        let line = theme.line.to_colorref();

        let px = |v: f32| -> i32 { (v * scale).round() as i32 };
        let font = make_font(13.0 * scale, FW_SEMIBOLD, "Segoe UI");
        let font_small = make_font(11.0 * scale, FW_NORMAL, "Segoe UI");
        let font_big = make_font(17.0 * scale, FW_BOLD, "Segoe UI");
        let font_pop = make_font(15.0 * scale, FW_NORMAL, "Segoe UI");
        let center = DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX;

        // Floating islands over the page, like the real bar.
        let top = h - px(50.0);
        let bot = h - px(8.0);
        let ih = bot - top;
        let mid = (top + bot) / 2;
        let gap = px(8.0);
        let margin = px(12.0);
        let rad = px(16.0);
        let island = |r: RECT, radius: i32| {
            gfx.fill_round(r, radius, edge);
            let inner = rect(r.left + 1, r.top + 1, r.right - 1, r.bottom - 1);
            gfx.fill_round(inner, (radius - 1).max(1), fill);
            let h = inner.bottom - inner.top;
            if h >= 6 && inner.right - inner.left >= 8 {
                let sheen = rect(inner.left + 1, inner.top, inner.right - 1, inner.top + (h * 42 / 100).max(2));
                gfx.fill_round(sheen, ((radius - 1) - 1).max(1), gloss);
                let inset = (radius * 45 / 100).max(1);
                gfx.fill_round(rect(r.left + inset, r.top, r.right - inset, r.top + 1), 1, rim_hi);
            }
        };

        // Right: desktop, clock, tray, stats.
        let desktop = rect(w - margin - ih, top, w - margin, bot);
        island(desktop, px(14.0));
        let ds = px(13.0);
        let dx = desktop.left + (desktop.right - desktop.left - ds) / 2;
        let dy = mid - ds / 2;
        let t = px(2.0).max(1);
        gfx.fill_round(rect(dx, dy, dx + ds, dy + t), px(1.0), accent);
        gfx.fill_round(rect(dx, dy + ds - t, dx + ds, dy + ds), px(1.0), accent);
        gfx.fill_round(rect(dx, dy, dx + t, dy + ds), px(1.0), accent);
        gfx.fill_round(rect(dx + ds - t, dy, dx + ds, dy + ds), px(1.0), accent);

        let clock = rect(desktop.left - gap - px(104.0), top, desktop.left - gap, bot);
        island(clock, rad);
        gfx.text("14:32", rect(clock.left, mid - px(19.0), clock.right, mid + px(1.0)), font_big, ink, center);
        gfx.text("31 Dec 2026", rect(clock.left, mid + px(1.0), clock.right, mid + px(17.0)), font_small, dim, center);

        let tray = rect(clock.left - gap - px(202.0), top, clock.left - gap, bot);
        island(tray, rad);
        gfx.text("|<   >   >|", tray, font_small, accent, center);
        gfx.text("VOL 42%   CLIP", rect(tray.left + px(60.0), tray.top, tray.right, tray.bottom), font_small, ink, center);

        let stats = rect(tray.left - gap - px(132.0), top, tray.left - gap, bot);
        island(stats, rad);
        gfx.text("CPU 4%  RAM 38%", stats, font_small, dim, center);

        // Centre live pill: greeting with the user name and an accent dot.
        let hello = "Good morning, Alex";
        let hw = gfx.text_width(hello, font_pop);
        let pw = px(18.0) + px(10.0) + hw + px(20.0);
        let pill = rect(w / 2 - pw / 2, mid - px(17.0), w / 2 + pw / 2, mid + px(17.0));
        island(pill, px(17.0));
        let dot = px(4.0);
        let dx = pill.left + px(18.0);
        gfx.fill_round(rect(dx - dot, mid - dot, dx + dot, mid + dot), dot, accent);
        gfx.text(
            hello,
            rect(dx + px(10.0), pill.top, pill.right - px(12.0), pill.bottom),
            font_pop,
            ink,
            DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
        );
        let _ = soft_accent;

        // Left: Start and two app buttons.
        let left = rect(margin, top, margin + px(331.0), bot);
        island(left, rad);
        let start = rect(left.left + px(6.0), mid - px(17.0), left.left + px(40.0), mid + px(17.0));
        gfx.fill_round(start, px(10.0), surface);
        let q = px(7.0);
        let sg = px(3.0);
        let ox = start.left + (start.right - start.left - (q * 2 + sg)) / 2;
        let oy = start.top + (start.bottom - start.top - (q * 2 + sg)) / 2;
        for i in 0..4 {
            let qx = ox + (i % 2) * (q + sg);
            let qy = oy + (i / 2) * (q + sg);
            gfx.fill_round(rect(qx, qy, qx + q, qy + q), px(2.0), accent);
        }
        let dvx = start.right + px(8.0);
        gfx.fill_round(rect(dvx, mid - px(10.0), dvx + px(1.0), mid + px(10.0)), px(1.0), line);
        let mut x = dvx + px(9.0);
        for (i, title) in ["Rust Bar", "Music"].iter().enumerate() {
            let r = rect(x, mid - px(17.0), x + px(138.0), mid + px(17.0));
            if i == 0 {
                gfx.fill_round(r, px(10.0), active);
                let cx = (r.left + r.right) / 2;
                gfx.fill_round(rect(cx - px(8.0), r.bottom - px(5.0), cx + px(8.0), r.bottom - px(2.0)), px(2.0), accent);
            }
            let iz = px(20.0);
            let ix = r.left + px(9.0);
            gfx.fill_round(rect(ix, mid - iz / 2, ix + iz, mid + iz / 2), px(5.0), if i == 0 { accent } else { track });
            gfx.text(title, rect(ix + iz + px(8.0), r.top, r.right - px(8.0), r.bottom), font, if i == 0 { ink } else { dim }, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX);
            x += px(142.0);
        }

        // Keep the layout crate in the dependency chain for the shared metrics.
        let _ = (layout::BAR_HEIGHT, layout::DOCK_PAD, theme.soft, paint::glass as fn(&Gfx, RECT, i32, &GlassStyle));

        // Read the pixels back (BGRA, top-down) and turn them into RGBA.
        let n = (w as usize) * (h as usize);
        let src = std::slice::from_raw_parts(bits as *const u8, n * 4);
        let mut rgba = vec![0u8; n * 4];
        for i in 0..n {
            rgba[i * 4] = src[i * 4 + 2];
            rgba[i * 4 + 1] = src[i * 4 + 1];
            rgba[i * 4 + 2] = src[i * 4];
            rgba[i * 4 + 3] = 255;
        }

        DeleteObject(bmp);
        DeleteDC(screen);
        DeleteObject(font);
        DeleteObject(font_small);
        DeleteObject(font_big);
        DeleteObject(font_pop);

        let data = png::encode_rgba(w as u32, h as u32, &rgba);
        std::fs::write(out, data).map_err(|e| format!("could not write {}: {e}", out.display()))?;
        Ok(())
    }
}
