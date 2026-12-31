use crate::apps;
use crate::bar::{fmt_mmss, state};
use crate::ffi::*;
use crate::util::*;
use std::ffi::c_void;

pub struct Row {
    pub display: String,
    pub target: String,
    pub icon: HICON,
}

const START_W: i32 = 460;
const START_ROW_H: f32 = 44.0;
const CLOCK_W: i32 = 324;
const CLOCK_H: i32 = 362;
const MAX_ROWS: usize = 9;

pub fn create(hinst: HINSTANCE) {
    unsafe {
        let s = state();
        let cur = w("RustBarStartPopup");
        let mut wc: WNDCLASSEXW = zero();
        wc.cbSize = std::mem::size_of::<WNDCLASSEXW>() as u32;
        wc.style = CS_HREDRAW | CS_VREDRAW;
        wc.lpfnWndProc = start_proc as *const () as usize;
        wc.hInstance = hinst;
        wc.hCursor = LoadCursorW(0, IDC_ARROW as *const u16);
        wc.lpszClassName = cur.as_ptr();
        RegisterClassExW(&wc);
        let h1 = CreateWindowExW(
            WS_EX_TOPMOST | WS_EX_TOOLWINDOW,
            cur.as_ptr(),
            cur.as_ptr(),
            WS_POPUP,
            0,
            0,
            400,
            400,
            0,
            0,
            hinst,
            std::ptr::null_mut::<c_void>(),
        );
        set_round_corners(h1, DWMWCP_ROUND);
        s.popup_start = h1;

        let ccl = w("RustBarClockPopup");
        let mut wc2: WNDCLASSEXW = zero();
        wc2.cbSize = std::mem::size_of::<WNDCLASSEXW>() as u32;
        wc2.style = CS_HREDRAW | CS_VREDRAW;
        wc2.lpfnWndProc = clock_proc as *const () as usize;
        wc2.hInstance = hinst;
        wc2.hCursor = LoadCursorW(0, IDC_ARROW as *const u16);
        wc2.lpszClassName = ccl.as_ptr();
        RegisterClassExW(&wc2);
        let h2 = CreateWindowExW(
            WS_EX_TOPMOST | WS_EX_TOOLWINDOW,
            ccl.as_ptr(),
            ccl.as_ptr(),
            WS_POPUP,
            0,
            0,
            320,
            360,
            0,
            0,
            hinst,
            std::ptr::null_mut::<c_void>(),
        );
        set_round_corners(h2, DWMWCP_ROUND);
        s.popup_clock = h2;
    }
}

pub fn clock_visible() -> bool {
    unsafe {
        let s = state();
        s.popup_clock != 0 && IsWindowVisible(s.popup_clock) != 0
    }
}

// ---------------- Start / search popup ----------------

fn recompute(s: &mut crate::bar::AppState) {
    s.start_rows.clear();
    let q = s.start_query.trim().to_lowercase();
    if q.is_empty() {
        for e in s.launcher.iter().take(MAX_ROWS) {
            s.start_rows.push(Row {
                display: e.name.clone(),
                target: e.target.clone(),
                icon: e.icon,
            });
        }
    } else {
        for e in s.launcher.iter() {
            if e.lower.contains(&q) {
                s.start_rows.push(Row {
                    display: e.name.clone(),
                    target: e.target.clone(),
                    icon: e.icon,
                });
                if s.start_rows.len() >= MAX_ROWS {
                    break;
                }
            }
        }
        if s.start_rows.len() < MAX_ROWS {
            s.start_rows.push(Row {
                display: format!("Run \"{}\"", s.start_query.trim()),
                target: s.start_query.trim().to_string(),
                icon: 0,
            });
        }
    }
    if s.start_sel >= s.start_rows.len() {
        s.start_sel = 0;
    }
}

fn start_geom() -> (i32, i32, i32, i32) {
    let s = state();
    let sc = s.scale;
    let rows = s.start_rows.len().max(1) as i32;
    let w = (START_W as f32 * sc).round() as i32;
    let h = ((58.0 + START_ROW_H * rows as f32 + 10.0) * sc).round() as i32;
    let x = s.bar_rect.left + (20.0 * sc).round() as i32;
    let y = s.bar_rect.top - h - (10.0 * sc).round() as i32;
    (x, y.max(0), w, h)
}

fn resize_start() {
    unsafe {
        let s = state();
        let (x, y, w, h) = start_geom();
        SetWindowPos(s.popup_start, HWND_TOPMOST, x, y, w, h, SWP_NOACTIVATE | SWP_SHOWWINDOW);
    }
}

fn show_start() {
    unsafe {
        let s = state();
        let (x, y, w, h) = start_geom();
        SetWindowPos(s.popup_start, HWND_TOPMOST, x, y, w, h, SWP_SHOWWINDOW);
        SetForegroundWindow(s.popup_start);
        InvalidateRect(s.popup_start, std::ptr::null(), 0);
    }
}

pub fn toggle_start() {
    unsafe {
        let s = state();
        if s.popup_clock != 0 && IsWindowVisible(s.popup_clock) != 0 {
            ShowWindow(s.popup_clock, SW_HIDE);
        }
        if s.popup_start != 0 && IsWindowVisible(s.popup_start) != 0 {
            ShowWindow(s.popup_start, SW_HIDE);
            return;
        }
        s.start_query.clear();
        s.start_sel = 0;
        s.start_hover = -1;
        if !s.launcher_loaded {
            s.launcher = apps::load_launcher();
            s.launcher_loaded = true;
        }
        recompute(s);
        show_start();
    }
}

fn launch_sel() {
    unsafe {
        let s = state();
        if s.start_rows.is_empty() {
            return;
        }
        let idx = s.start_sel.min(s.start_rows.len() - 1);
        let target = s.start_rows[idx].target.clone();
        ShowWindow(s.popup_start, SW_HIDE);
        apps::launch(&target);
    }
}

fn paint_start(hwnd: HWND) {
    let s = state();
    let buf = match begin_buffer(hwnd) {
        Some(b) => b,
        None => return,
    };
    let g = Gfx { dc: buf.mem };
    let ww = buf.rc.right;
    let hh = buf.rc.bottom;
    let sc = s.scale;
    let px = |v: f32| -> i32 { (v * sc).round() as i32 };

    // Rounded panel with a thin edge.
    g.card(rect(0, 0, ww, hh), px(18.0), PANEL, EDGE);

    // Search field: a pill.
    let sb = rect(px(10.0), px(11.0), ww - px(10.0), px(49.0));
    g.fill_round(sb, px(19.0), FIELD);
    let tr = rect(sb.left + px(16.0), sb.top, sb.right - px(14.0), sb.bottom);
    if s.start_query.is_empty() {
        g.text(
            "Search apps, settings or type a command",
            tr,
            s.font_pop,
            DIM,
            DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
        );
    } else {
        g.text(
            &s.start_query,
            tr,
            s.font_pop,
            TEXT,
            DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
        );
        let tw = g.text_width(&s.start_query, s.font_pop);
        let cx = tr.left + tw + px(2.0);
        if cx < sb.right - px(8.0) {
            g.fill_round(rect(cx, sb.top + px(11.0), cx + px(2.0), sb.bottom - px(11.0)), px(1.0), ACCENT);
        }
    }

    // Rows
    s.start_rects.clear();
    let rh = px(START_ROW_H);
    let mut y = px(58.0);
    if s.start_rows.is_empty() {
        g.text(
            "No results",
            rect(px(10.0), y, ww - px(10.0), y + rh),
            s.font_pop,
            DIM,
            DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
        );
        end_buffer(buf);
        return;
    }
    for (i, row) in s.start_rows.iter().enumerate() {
        let r = rect(px(8.0), y + px(2.0), ww - px(8.0), y + rh - px(2.0));
        s.start_rects.push(rect(px(8.0), y, ww - px(8.0), y + rh));
        let selected = i == s.start_sel || i as i32 == s.start_hover;
        if selected {
            g.fill_round(r, px(11.0), ACTIVE);
            g.fill_round(
                rect(r.left + px(1.0), r.top + px(9.0), r.left + px(4.0), r.bottom - px(9.0)),
                px(2.0),
                ACCENT,
            );
        }
        let isz = px(24.0);
        let ix = r.left + px(14.0);
        let iy = r.top + (r.bottom - r.top - isz) / 2;
        if row.icon != 0 {
            g.icon(row.icon, ix, iy, isz);
        } else {
            g.fill_round(rect(ix, iy, ix + isz, iy + isz), px(7.0), RUST_SOFT);
            let glyph = if row.display.starts_with("Run ") { ">".to_string() } else {
                row.display.chars().next().map(|c| c.to_uppercase().to_string()).unwrap_or_default()
            };
            g.text(
                &glyph,
                rect(ix, iy, ix + isz, iy + isz),
                s.font,
                if row.display.starts_with("Run ") { RUST } else { ACCENT },
                DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
            );
        }
        g.text(
            &row.display,
            rect(ix + isz + px(12.0), r.top, r.right - px(12.0), r.bottom),
            s.font_pop,
            if row.display.starts_with("Run ") { RUST } else { TEXT },
            DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX,
        );
        y += rh;
    }

    end_buffer(buf);
}

unsafe extern "system" fn start_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_PAINT => {
            paint_start(hwnd);
            0
        }
        WM_ERASEBKGND => 1,
        WM_ACTIVATE => {
            if (wp as u32 & 0xFFFF) == WA_INACTIVE {
                ShowWindow(hwnd, SW_HIDE);
            }
            0
        }
        WM_KEYDOWN => {
            let vk = wp as u32;
            let s = state();
            match vk {
                VK_ESCAPE => {
                    ShowWindow(hwnd, SW_HIDE);
                }
                VK_RETURN => launch_sel(),
                VK_DOWN => {
                    if !s.start_rows.is_empty() && s.start_sel + 1 < s.start_rows.len() {
                        s.start_sel += 1;
                        InvalidateRect(hwnd, std::ptr::null(), 0);
                    }
                }
                VK_UP => {
                    if s.start_sel > 0 {
                        s.start_sel -= 1;
                        InvalidateRect(hwnd, std::ptr::null(), 0);
                    }
                }
                _ => {}
            }
            0
        }
        WM_CHAR => {
            let ch = wp as u32;
            let s = state();
            if ch == 0x08 {
                if s.start_query.pop().is_some() {
                    s.start_sel = 0;
                    recompute(s);
                    resize_start();
                    InvalidateRect(hwnd, std::ptr::null(), 0);
                }
            } else if ch >= 0x20 && ch != 0x7F {
                if let Some(c) = char::from_u32(ch) {
                    if s.start_query.chars().count() < 80 {
                        s.start_query.push(c);
                        s.start_sel = 0;
                        recompute(s);
                        resize_start();
                        InvalidateRect(hwnd, std::ptr::null(), 0);
                    }
                }
            }
            0
        }
        WM_LBUTTONDOWN => {
            let (x, y) = mouse_pos(lp);
            let s = state();
            for (i, r) in s.start_rects.iter().enumerate() {
                if inside(r, x, y) {
                    s.start_sel = i;
                    launch_sel();
                    break;
                }
            }
            0
        }
        WM_MOUSEMOVE => {
            let (x, y) = mouse_pos(lp);
            let s = state();
            let mut idx: i32 = -1;
            for (i, r) in s.start_rects.iter().enumerate() {
                if inside(r, x, y) {
                    idx = i as i32;
                    break;
                }
            }
            if idx != s.start_hover {
                s.start_hover = idx;
                InvalidateRect(hwnd, std::ptr::null(), 0);
            }
            0
        }
        _ => DefWindowProcW(hwnd, msg, wp, lp),
    }
}

fn mouse_pos(lp: LPARAM) -> (i32, i32) {
    let x = ((lp as u32) & 0xFFFF) as u16 as i16 as i32;
    let y = (((lp as u32) >> 16) & 0xFFFF) as u16 as i16 as i32;
    (x, y)
}

// ---------------- Clock / calendar / focus timer popup ----------------

pub fn toggle_clock() {
    unsafe {
        let s = state();
        if s.popup_start != 0 && IsWindowVisible(s.popup_start) != 0 {
            ShowWindow(s.popup_start, SW_HIDE);
        }
        if s.popup_clock != 0 && IsWindowVisible(s.popup_clock) != 0 {
            ShowWindow(s.popup_clock, SW_HIDE);
            return;
        }
        s.month_offset = 0;
        let sc = s.scale;
        let ww = (CLOCK_W as f32 * sc).round() as i32;
        let hh = (CLOCK_H as f32 * sc).round() as i32;
        let mut x = s.bar_rect.right - ww - (18.0 * sc).round() as i32;
        if x < 0 {
            x = 0;
        }
        let y = (s.bar_rect.top - hh - (10.0 * sc).round() as i32).max(0);
        SetWindowPos(s.popup_clock, HWND_TOPMOST, x, y, ww, hh, SWP_SHOWWINDOW);
        SetForegroundWindow(s.popup_clock);
        InvalidateRect(s.popup_clock, std::ptr::null(), 0);
    }
}

fn start_timer(minutes: u64) {
    unsafe {
        let s = state();
        let now = GetTickCount64();
        s.timer_total = minutes * 60;
        s.timer_end = now + minutes * 60_000;
        s.timer_done_until = 0;
        InvalidateRect(s.hwnd, std::ptr::null(), 0);
        InvalidateRect(s.popup_clock, std::ptr::null(), 0);
        log(&format!("timer: started {} min", minutes));
    }
}

fn paint_clock(hwnd: HWND) {
    let s = state();
    let buf = match begin_buffer(hwnd) {
        Some(b) => b,
        None => return,
    };
    let g = Gfx { dc: buf.mem };
    let ww = buf.rc.right;
    let hh = buf.rc.bottom;
    let sc = s.scale;
    let px = |v: f32| -> i32 { (v * sc).round() as i32 };

    // Rounded panel with a thin edge.
    g.card(rect(0, 0, ww, hh), px(18.0), PANEL, EDGE);

    let now = now_local();
    let time_s = format!("{:02}:{:02}:{:02}", now.wHour, now.wMinute, now.wSecond);
    g.text(
        &time_s,
        rect(0, px(12.0), ww, px(44.0)),
        s.font_big,
        TEXT,
        DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
    );
    let wd = WEEKDAYS[weekday_sun0(now.wYear as i32, now.wMonth as u32, now.wDay as u32) as usize];
    let date_s = format!(
        "{}, {} {} {}",
        wd,
        now.wDay,
        MONTHS[(now.wMonth as usize).saturating_sub(1).min(11)],
        now.wYear
    );
    g.text(
        &date_s,
        rect(0, px(44.0), ww, px(66.0)),
        s.font_pop,
        DIM,
        DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
    );
    g.fill_round(rect(px(18.0), px(74.0), ww - px(18.0), px(75.0)), px(1.0), EDGE);

    // Calendar month (with offset)
    let total = now.wYear as i32 * 12 + (now.wMonth as i32 - 1) + s.month_offset;
    let yy = total.div_euclid(12);
    let mm = total.rem_euclid(12) as u32 + 1;
    let header = format!("{} {}", MONTHS[(mm - 1) as usize], yy);
    g.text(
        &header,
        rect(px(44.0), px(80.0), ww - px(44.0), px(104.0)),
        s.font_pop,
        TEXT,
        DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
    );
    s.cal_prev = rect(px(12.0), px(80.0), px(42.0), px(104.0));
    s.cal_next = rect(ww - px(42.0), px(80.0), ww - px(12.0), px(104.0));
    g.fill_round(s.cal_prev, px(8.0), SURFACE);
    g.fill_round(s.cal_next, px(8.0), SURFACE);
    g.text(
        "<",
        s.cal_prev,
        s.font_pop,
        ACCENT,
        DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
    );
    g.text(
        ">",
        s.cal_next,
        s.font_pop,
        ACCENT,
        DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
    );

    let grid_l = px(14.0);
    let grid_r = ww - px(14.0);
    let colw = (grid_r - grid_l) / 7;
    let names = ["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"];
    for (i, n) in names.iter().enumerate() {
        let x = grid_l + i as i32 * colw;
        g.text(
            n,
            rect(x, px(108.0), x + colw, px(126.0)),
            s.font_small,
            DIM,
            DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
        );
    }
    let first = weekday_mon0(yy, mm, 1) as i32;
    let dim = days_in_month(yy, mm) as i32;
    let cellh = px(21.0);
    let gy = px(126.0);
    let today = s.month_offset == 0;
    for day in 1..=dim {
        let idx = first + day - 1;
        let col = idx % 7;
        let row = idx / 7;
        let x = grid_l + col * colw;
        let y = gy + row * cellh;
        let r = rect(x, y, x + colw, y + cellh);
        let is_today = today && day == now.wDay as i32;
        if is_today {
            g.fill_round(rect(x + px(3.0), y, x + colw - px(3.0), y + cellh), cellh / 2, ACCENT);
        }
        g.text(
            &day.to_string(),
            r,
            s.font_small,
            if is_today { DOCK_BOT } else { TEXT },
            DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
        );
    }
    g.fill_round(rect(px(18.0), px(262.0), ww - px(18.0), px(263.0)), px(1.0), EDGE);

    // Focus timer
    g.text(
        "Focus timer",
        rect(px(16.0), px(268.0), ww - px(16.0), px(288.0)),
        s.font_small,
        DIM,
        DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
    );
    let gap = px(8.0);
    let bw = (ww - px(32.0) - gap * 3) / 4;
    let by = px(292.0);
    let bh = px(30.0);
    let bx = px(16.0);
    let labels = [
        ("15", &mut s.t15_rect),
        ("25", &mut s.t25_rect),
        ("50", &mut s.t50_rect),
        ("Stop", &mut s.tstop_rect),
    ];
    let mut x = bx;
    let running = s.timer_end != 0;
    for (label, slot) in labels {
        let r = rect(x, by, x + bw, by + bh);
        *slot = r;
        let is_stop = label == "Stop";
        if is_stop && running {
            g.fill_round(r, px(9.0), RUST_SOFT);
        } else {
            g.fill_round(r, px(9.0), SURFACE);
        }
        let col = if is_stop {
            if running {
                RUST
            } else {
                DIM
            }
        } else {
            TEXT
        };
        g.text(
            label,
            r,
            s.font_small,
            col,
            DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
        );
        x += bw + gap;
    }
    let tick_now = unsafe { GetTickCount64() };
    let status = if s.timer_end != 0 {
        let ms = s.timer_end.saturating_sub(tick_now);
        format!("Running - {} left", fmt_mmss((ms + 999) / 1000))
    } else if tick_now < s.timer_done_until {
        "Focus session finished".to_string()
    } else {
        "No timer running. Click minutes to start.".to_string()
    };
    g.text(
        &status,
        rect(px(16.0), px(328.0), ww - px(16.0), px(352.0)),
        s.font_small,
        if s.timer_end != 0 { WARN } else { DIM },
        DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
    );

    end_buffer(buf);
}

unsafe extern "system" fn clock_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_PAINT => {
            paint_clock(hwnd);
            0
        }
        WM_ERASEBKGND => 1,
        WM_ACTIVATE => {
            if (wp as u32 & 0xFFFF) == WA_INACTIVE {
                ShowWindow(hwnd, SW_HIDE);
            }
            0
        }
        WM_KEYDOWN => {
            if wp as u32 == VK_ESCAPE {
                ShowWindow(hwnd, SW_HIDE);
            }
            0
        }
        WM_LBUTTONDOWN => {
            let (x, y) = mouse_pos(lp);
            let s = state();
            if inside(&s.cal_prev, x, y) {
                s.month_offset -= 1;
                InvalidateRect(hwnd, std::ptr::null(), 0);
            } else if inside(&s.cal_next, x, y) {
                s.month_offset += 1;
                InvalidateRect(hwnd, std::ptr::null(), 0);
            } else if inside(&s.t15_rect, x, y) {
                start_timer(15);
            } else if inside(&s.t25_rect, x, y) {
                start_timer(25);
            } else if inside(&s.t50_rect, x, y) {
                start_timer(50);
            } else if inside(&s.tstop_rect, x, y) {
                if s.timer_end != 0 {
                    s.timer_end = 0;
                    s.timer_done_until = 0;
                    InvalidateRect(s.hwnd, std::ptr::null(), 0);
                    InvalidateRect(hwnd, std::ptr::null(), 0);
                }
            }
            0
        }
        _ => DefWindowProcW(hwnd, msg, wp, lp),
    }
}
