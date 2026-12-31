use crate::ffi::*;
use std::path::PathBuf;

#[link(name = "gdi32")]
extern "system" {
    fn CreateRoundRectRgn(x1: i32, y1: i32, x2: i32, y2: i32, w: i32, h: i32) -> isize;
    fn FillRgn(hdc: HDC, hrgn: isize, hbr: HBRUSH) -> BOOL;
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

// Colours (COLORREF is 0x00BBGGRR)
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

pub fn data_dir() -> PathBuf {
    let base = std::env::var("LOCALAPPDATA").unwrap_or_else(|_| ".".to_string());
    let p = PathBuf::from(base).join("Rust Bar");
    let _ = std::fs::create_dir_all(&p);
    p
}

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
    unsafe { GetLocalTime(&mut st) };
    st
}

pub const MONTHS: [&str; 12] = [
    "January", "February", "March", "April", "May", "June", "July", "August", "September",
    "October", "November", "December",
];
pub const MONTHS_SHORT: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];
pub const WEEKDAYS: [&str; 7] = [
    "Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday",
];

// Clock text in 24-hour or 12-hour form, with or without seconds.
pub fn fmt_clock(h: u16, m: u16, s: u16, clock24: bool, secs: bool) -> String {
    if clock24 {
        if secs {
            format!("{:02}:{:02}:{:02}", h, m, s)
        } else {
            format!("{:02}:{:02}", h, m)
        }
    } else {
        let h12 = if h % 12 == 0 { 12 } else { h % 12 };
        let ampm = if h < 12 { "AM" } else { "PM" };
        if secs {
            format!("{}:{:02}:{:02} {}", h12, m, s, ampm)
        } else {
            format!("{}:{:02} {}", h12, m, ampm)
        }
    }
}

pub fn days_from_civil(y: i32, m: u32, d: u32) -> i64 {
    let y = if m <= 2 { y - 1 } else { y } as i64;
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = (m as i64 + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d as i64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}

// 0 = Monday .. 6 = Sunday
pub fn weekday_mon0(y: i32, m: u32, d: u32) -> u32 {
    let days = days_from_civil(y, m, d);
    let sun0 = (days + 4).rem_euclid(7); // 1970-01-01 was Thursday
    ((sun0 + 6) % 7) as u32
}

// 0 = Sunday .. 6 = Saturday
pub fn weekday_sun0(y: i32, m: u32, d: u32) -> u32 {
    let days = days_from_civil(y, m, d);
    ((days + 4).rem_euclid(7)) as u32
}

pub fn is_leap(y: i32) -> bool {
    (y % 4 == 0 && y % 100 != 0) || y % 400 == 0
}

pub fn days_in_month(y: i32, m: u32) -> u32 {
    match m {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if is_leap(y) {
                29
            } else {
                28
            }
        }
        _ => 30,
    }
}
