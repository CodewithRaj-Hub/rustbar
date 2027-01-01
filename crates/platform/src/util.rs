//! Win32 helpers: wide strings, data folder, log, fonts, GDI drawing and
//! double buffering. Pure math (clock, colours) lives in the other crates.

use crate::ffi::*;
use std::path::PathBuf;

#[link(name = "gdi32")]
extern "system" {
    fn CreateRoundRectRgn(x1: i32, y1: i32, x2: i32, y2: i32, w: i32, h: i32) -> isize;
    fn CombineRgn(dst: isize, src1: isize, src2: isize, mode: i32) -> i32;
    fn FillRgn(hdc: HDC, hrgn: isize, hbr: HBRUSH) -> BOOL;
    fn SelectClipRgn(hdc: HDC, hrgn: isize) -> i32;
}

#[link(name = "user32")]
extern "system" {
    fn SetWindowRgn(hWnd: HWND, hRgn: isize, bRedraw: BOOL) -> i32;
}

pub fn w(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

pub fn null() -> *const u16 {
    std::ptr::null()
}

pub fn zero<T>() -> T {
    unsafe { std::mem::zeroed() }
}

pub const fn rgb(r: u32, g: u32, b: u32) -> u32 {
    (r & 0xFF) | ((g & 0xFF) << 8) | ((b & 0xFF) << 16)
}

pub fn rect(l: i32, t: i32, r: i32, b: i32) -> RECT {
    RECT { left: l, top: t, right: r, bottom: b }
}

pub fn inside(r: &RECT, x: i32, y: i32) -> bool {
    x >= r.left && x < r.right && y >= r.top && y < r.bottom
}

// Legacy flat colours used by the 0.2 views until they move to the theme tokens.
// Kept unchanged here so the views' behaviour does not change in this step.
pub const DOCK_TOP: u32 = rgb(27, 31, 43);
pub const DOCK_BOT: u32 = rgb(15, 17, 25);
pub const PANEL: u32 = rgb(24, 27, 37);
pub const FIELD: u32 = rgb(34, 39, 53);
pub const HOVER: u32 = rgb(35, 40, 56);
pub const ACTIVE: u32 = rgb(46, 53, 75);
pub const TRACK: u32 = rgb(45, 50, 64);
pub const LINE: u32 = rgb(42, 46, 58);
pub const EDGE: u32 = rgb(52, 59, 78);
pub const SURFACE: u32 = rgb(32, 37, 51);
pub const SURFACE_HI: u32 = rgb(44, 51, 70);
pub const ACCENT: u32 = rgb(122, 162, 247);
pub const RUST: u32 = rgb(224, 113, 58);
pub const RUST_SOFT: u32 = rgb(62, 36, 26);
pub const TEXT: u32 = rgb(238, 241, 248);
pub const DIM: u32 = rgb(150, 158, 178);
pub const WARN: u32 = rgb(247, 193, 122);

/// Data folder: `%LOCALAPPDATA%\Rust Bar` (or `./Rust Bar` when the variable is missing).
pub fn data_dir() -> PathBuf {
    let base = std::env::var("LOCALAPPDATA").unwrap_or_else(|_| ".".to_string());
    let p = PathBuf::from(base).join("Rust Bar");
    let _ = std::fs::create_dir_all(&p);
    p
}

/// Append one line to `rustbar.log` in the data folder. Never fails the caller.
pub fn log(msg: &str) {
    use std::io::Write;
    let dir = data_dir();
    let path = dir.join("rustbar.log");
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
        let _ = writeln!(f, "{}", msg);
    }
}

pub fn make_font(px: f32, weight: i32, face: &str) -> HFONT {
    let f = w(face);
    unsafe {
        CreateFontW(
            -(px.round() as i32),
            0,
            0,
            0,
            weight,
            0,
            0,
            0,
            DEFAULT_CHARSET,
            0,
            0,
            CLEARTYPE_QUALITY,
            0,
            f.as_ptr(),
        )
    }
}

pub fn set_round_corners(hwnd: HWND, pref: u32) {
    unsafe {
        DwmSetWindowAttribute(
            hwnd,
            DWMWA_WINDOW_CORNER_PREFERENCE,
            &pref as *const u32 as *const std::ffi::c_void,
            4,
        );
    }
}

// Rounds the window shape itself: the window fills its box, but only the
// rounded dock is drawn and clickable. Used for the floating bar.
pub fn set_window_round_region(hwnd: HWND, r: RECT, radius: i32) {
    unsafe {
        let hr = CreateRoundRectRgn(r.left, r.top, r.right + 1, r.bottom + 1, radius * 2, radius * 2);
        if hr != 0 {
            SetWindowRgn(hwnd, hr, 1);
        }
    }
}

// Glass look: the window as a whole is a little see-through, so the desktop
// shows faintly through the painted islands. Pixels in `key` are fully clear,
// so the gaps between islands stay open even if the window region fails.
// Needs WS_EX_LAYERED on the window.
pub fn set_window_glass(hwnd: HWND, key: u32, alpha: u8) {
    unsafe {
        SetLayeredWindowAttributes(hwnd, key, alpha, LWA_ALPHA | LWA_COLORKEY);
    }
}

// Window shape made of several rounded islands: the gaps between them stay
// transparent and clicks there fall through to the window below.
pub fn set_window_round_regions(hwnd: HWND, rects: &[(RECT, i32)]) {
    const RGN_OR: i32 = 2;
    unsafe {
        let mut combined: isize = 0;
        for (r, radius) in rects {
            if r.right <= r.left || r.bottom <= r.top {
                continue;
            }
            let hr = CreateRoundRectRgn(r.left, r.top, r.right + 1, r.bottom + 1, radius * 2, radius * 2);
            if hr == 0 {
                continue;
            }
            if combined == 0 {
                combined = hr;
            } else {
                CombineRgn(combined, combined, hr, RGN_OR);
                DeleteObject(hr);
            }
        }
        if combined != 0 {
            SetWindowRgn(hwnd, combined, 1);
        }
    }
}

pub struct Gfx {
    pub dc: HDC,
}

impl Gfx {
    // Filled rectangle with rounded corners.
    pub fn fill_round(&self, r: RECT, radius: i32, color: u32) {
        unsafe {
            let hr = CreateRoundRectRgn(r.left, r.top, r.right + 1, r.bottom + 1, radius * 2, radius * 2);
            if hr == 0 {
                return;
            }
            let br = CreateSolidBrush(color);
            FillRgn(self.dc, hr, br);
            DeleteObject(br);
            DeleteObject(hr);
        }
    }

    // Rounded shape filled with a smooth vertical gradient. The gradient is
    // clipped to the rounded shape, so the corners stay round and clean.
    pub fn fill_round_grad(&self, r: RECT, radius: i32, top: u32, bot: u32) {
        if r.right <= r.left || r.bottom <= r.top {
            return;
        }
        unsafe {
            let hr = CreateRoundRectRgn(r.left, r.top, r.right + 1, r.bottom + 1, radius * 2, radius * 2);
            if hr == 0 {
                return;
            }
            SelectClipRgn(self.dc, hr);
            self.vgrad(r, top, bot);
            SelectClipRgn(self.dc, 0);
            DeleteObject(hr);
        }
    }

    // Vertical gradient, one line at a time.
    pub fn vgrad(&self, r: RECT, top: u32, bot: u32) {
        let h = r.bottom - r.top;
        if h <= 0 {
            return;
        }
        let ch = |c: u32, sh: u32| ((c >> sh) & 0xFF) as f32;
        let mix = |a: u32, b: u32, t: f32| -> u32 {
            let f = |sh: u32| -> u32 {
                (ch(a, sh) + (ch(b, sh) - ch(a, sh)) * t).round().clamp(0.0, 255.0) as u32
            };
            rgb(f(0), f(8), f(16))
        };
        unsafe {
            for y in r.top..r.bottom {
                let t = (y - r.top) as f32 / (h - 1).max(1) as f32;
                let color = mix(top, bot, t);
                let sb = CreateSolidBrush(color);
                let line = rect(r.left, y, r.right, y + 1);
                FillRect(self.dc, &line, sb);
                DeleteObject(sb);
            }
        }
    }

    // Rounded card with a 1px edge: edge colour outside, fill colour inside.
    pub fn card(&self, r: RECT, radius: i32, fill: u32, edge: u32) {
        self.fill_round(r, radius, edge);
        self.fill_round(rect(r.left + 1, r.top + 1, r.right - 1, r.bottom - 1), (radius - 1).max(1), fill);
    }

    pub fn text(&self, s: &str, mut r: RECT, font: HFONT, color: u32, flags: u32) {
        let wide = w(s);
        unsafe {
            let old = SelectObject(self.dc, font);
            SetTextColor(self.dc, color);
            SetBkMode(self.dc, TRANSPARENT);
            DrawTextW(self.dc, wide.as_ptr(), wide.len() as i32 - 1, &mut r, flags);
            SelectObject(self.dc, old);
        }
    }

    pub fn text_width(&self, s: &str, font: HFONT) -> i32 {
        let wide = w(s);
        let mut r = rect(0, 0, 0, 0);
        unsafe {
            let old = SelectObject(self.dc, font);
            let h = DrawTextW(
                self.dc,
                wide.as_ptr(),
                wide.len() as i32 - 1,
                &mut r,
                DT_CALCRECT | DT_SINGLELINE | DT_NOPREFIX,
            );
            SelectObject(self.dc, old);
            let _ = h;
            r.right
        }
    }

    pub fn icon(&self, hicon: HICON, x: i32, y: i32, size: i32) {
        if hicon != 0 {
            unsafe {
                DrawIconEx(self.dc, x, y, hicon, size, size, 0, 0, DI_NORMAL);
            }
        }
    }
}

// Returns a DC holding a double buffer, or None when the window has no area.
pub struct Buffer {
    pub hwnd: HWND,
    pub hdc: HDC,
    pub mem: HDC,
    pub bmp: HBITMAP,
    pub old: isize,
    pub ps: PAINTSTRUCT,
    pub rc: RECT,
}

pub fn begin_buffer(hwnd: HWND) -> Option<Buffer> {
    unsafe {
        let mut ps: PAINTSTRUCT = zero();
        let hdc = BeginPaint(hwnd, &mut ps);
        let mut rc: RECT = zero();
        GetClientRect(hwnd, &mut rc);
        if rc.right <= 0 || rc.bottom <= 0 {
            EndPaint(hwnd, &ps);
            return None;
        }
        let mem = CreateCompatibleDC(hdc);
        let bmp = CreateCompatibleBitmap(hdc, rc.right, rc.bottom);
        let old = SelectObject(mem, bmp);
        Some(Buffer { hwnd, hdc, mem, bmp, old, ps, rc })
    }
}

pub fn end_buffer(b: Buffer) {
    unsafe {
        BitBlt(b.hdc, 0, 0, b.rc.right, b.rc.bottom, b.mem, 0, 0, SRCCOPY);
        SelectObject(b.mem, b.old);
        DeleteObject(b.bmp);
        DeleteDC(b.mem);
        EndPaint(b.hwnd, &b.ps);
    }
}

pub fn now_local() -> SYSTEMTIME {
    let mut st: SYSTEMTIME = zero();
    unsafe { GetLocalTime(&mut st) }
    st
}
