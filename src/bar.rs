use crate::apps::{self, AppWindow};
use crate::ffi::*;
use crate::popups;
use crate::sysmon;
use crate::taskbar;
use crate::util::*;
use std::ffi::c_void;

pub const WM_APPBAR: u32 = WM_APP + 1;
pub const BAR_H: i32 = 46;
const TIMER_ID: usize = 1;

pub struct Btn {
    pub rect: RECT,
    pub hwnd: HWND,
}

pub struct AppState {
    pub hinst: HINSTANCE,
    pub hwnd: HWND,
    pub try_mode: bool,
    pub appbar: bool,
    pub scale: f32,
    pub bar_h: i32,
    pub bar_rect: RECT,
    pub font: HFONT,
    pub font_small: HFONT,
    pub font_big: HFONT,
    pub font_pop: HFONT,
    pub windows: Vec<AppWindow>,
    pub buttons: Vec<Btn>,
    pub start_rect: RECT,
    pub clock_rect: RECT,
    pub desktop_rect: RECT,
    pub timer_rect: RECT,
    pub hover: HWND,
    pub cpu: u32,
    pub ram: u32,
    pub ticks: u32,
    pub prev_cpu: (u64, u64, u64),
    pub clock_key: String,
    pub timer_end: u64,
    pub timer_total: u64,
    pub timer_done_until: u64,
    pub popup_start: HWND,
    pub popup_clock: HWND,
    pub launcher_loaded: bool,
    pub launcher: Vec<apps::Launcher>,
    pub start_query: String,
    pub start_sel: usize,
    pub start_rows: Vec<popups::Row>,
    pub start_rects: Vec<RECT>,
    pub start_hover: i32,
    pub month_offset: i32,
    pub cal_prev: RECT,
    pub cal_next: RECT,
    pub t15_rect: RECT,
    pub t25_rect: RECT,
    pub t50_rect: RECT,
    pub tstop_rect: RECT,
}

static mut STATE: *mut AppState = std::ptr::null_mut();

pub fn state() -> &'static mut AppState {
    unsafe { &mut *STATE }
}

impl AppState {
    fn button_at(&self, x: i32, y: i32) -> Option<HWND> {
        self.buttons
            .iter()
            .find(|b| inside(&b.rect, x, y))
            .map(|b| b.hwnd)
    }
}

pub fn fmt_mmss(secs: u64) -> String {
    format!("{:02}:{:02}", secs / 60, secs % 60)
}

fn mouse_pos(lp: LPARAM) -> (i32, i32) {
    let x = ((lp as u32) & 0xFFFF) as u16 as i16 as i32;
    let y = (((lp as u32) >> 16) & 0xFFFF) as u16 as i16 as i32;
    (x, y)
}

pub fn run(try_mode: bool) {
    unsafe {
        let s = Box::new(AppState {
            hinst: 0,
            hwnd: 0,
            try_mode,
            appbar: false,
            scale: 1.0,
            bar_h: BAR_H,
            bar_rect: rect(0, 0, 0, 0),
            font: 0,
            font_small: 0,
            font_big: 0,
            font_pop: 0,
            windows: Vec::new(),
            buttons: Vec::new(),
            start_rect: rect(0, 0, 0, 0),
            clock_rect: rect(0, 0, 0, 0),
            desktop_rect: rect(0, 0, 0, 0),
            timer_rect: rect(0, 0, 0, 0),
            hover: 0,
            cpu: 0,
            ram: 0,
            ticks: 0,
            prev_cpu: sysmon::cpu_init(),
            clock_key: String::new(),
            timer_end: 0,
            timer_total: 0,
            timer_done_until: 0,
            popup_start: 0,
            popup_clock: 0,
            launcher_loaded: false,
            launcher: Vec::new(),
            start_query: String::new(),
            start_sel: 0,
            start_rows: Vec::new(),
            start_rects: Vec::new(),
            start_hover: -1,
            month_offset: 0,
            cal_prev: rect(0, 0, 0, 0),
            cal_next: rect(0, 0, 0, 0),
            t15_rect: rect(0, 0, 0, 0),
            t25_rect: rect(0, 0, 0, 0),
            t50_rect: rect(0, 0, 0, 0),
            tstop_rect: rect(0, 0, 0, 0),
        });
        STATE = Box::into_raw(s);
        let s = state();

        let hinst = GetModuleHandleW(null());
        s.hinst = hinst;

        let cls = w("RustBarWindow");
        let mut wc: WNDCLASSEXW = zero();
        wc.cbSize = std::mem::size_of::<WNDCLASSEXW>() as u32;
        wc.style = CS_HREDRAW | CS_VREDRAW;
        wc.lpfnWndProc = bar_proc as *const () as usize;
        wc.hInstance = hinst;
        wc.hCursor = LoadCursorW(0, IDC_ARROW as *const u16);
        wc.lpszClassName = cls.as_ptr();
        RegisterClassExW(&wc);

        let ex = WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE;
        let title = w("Rust Bar");
        let hwnd = CreateWindowExW(
            ex,
            cls.as_ptr(),
            title.as_ptr(),
            WS_POPUP,
            0,
            0,
            640,
            BAR_H,
            0,
            0,
            hinst,
            std::ptr::null_mut::<c_void>(),
        );
        if hwnd == 0 {
            log("error: could not create the bar window");
            return;
        }
        s.hwnd = hwnd;
        set_round_corners(hwnd, DWMWCP_ROUNDSMALL);

        let dpi = GetDpiForWindow(hwnd);
        if dpi > 0 {
            s.scale = dpi as f32 / 96.0;
        }
        s.bar_h = (BAR_H as f32 * s.scale).round() as i32;

        s.font = make_font(13.0 * s.scale, FW_SEMIBOLD, "Segoe UI");
        s.font_small = make_font(11.0 * s.scale, FW_NORMAL, "Segoe UI");
        s.font_big = make_font(17.0 * s.scale, FW_BOLD, "Segoe UI");
        s.font_pop = make_font(15.0 * s.scale, FW_NORMAL, "Segoe UI");

        popups::create(hinst);

        if !s.try_mode {
            let mut abd: APPBARDATA = zero();
            abd.cbSize = std::mem::size_of::<APPBARDATA>() as u32;
            abd.hWnd = hwnd;
            abd.uCallbackMessage = WM_APPBAR;
            if SHAppBarMessage(ABM_NEW, &mut abd) != 0 {
                s.appbar = true;
            } else {
                log("appbar: register failed, running like --try");
            }
        }

        place_bar(s);
        let mut r: RECT = zero();
        GetWindowRect(hwnd, &mut r);
        s.bar_rect = r;

        ShowWindow(hwnd, SW_SHOW);
        UpdateWindow(hwnd);
        SetTimer(hwnd, TIMER_ID, 500, 0);
        tick(hwnd);

        let mut msg: MSG = zero();
        while GetMessageW(&mut msg, 0, 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        log("bar: message loop ended");
    }
}

pub fn place_bar(s: &mut AppState) {
    unsafe {
        if s.appbar {
            let sw = GetSystemMetrics(SM_CXSCREEN);
            let sh = GetSystemMetrics(SM_CYSCREEN);
            let mut abd: APPBARDATA = zero();
            abd.cbSize = std::mem::size_of::<APPBARDATA>() as u32;
            abd.hWnd = s.hwnd;
            abd.uCallbackMessage = WM_APPBAR;
            abd.uEdge = ABE_BOTTOM;
            abd.rc = rect(0, sh - s.bar_h, sw, sh);
            SHAppBarMessage(ABM_QUERYPOS, &mut abd);
            abd.rc.left = 0;
            abd.rc.right = sw;
            abd.rc.top = abd.rc.bottom - s.bar_h;
            SHAppBarMessage(ABM_SETPOS, &mut abd);
            let ww = abd.rc.right - abd.rc.left;
            let hh = abd.rc.bottom - abd.rc.top;
            if ww > 0 && hh > 0 {
                MoveWindow(s.hwnd, abd.rc.left, abd.rc.top, ww, hh, 1);
            }
            s.bar_rect = abd.rc;
        } else {
            let sw = GetSystemMetrics(SM_CXSCREEN);
            let sh = GetSystemMetrics(SM_CYSCREEN);
            let mut bottom = sh;
            let tray_cls = w("Shell_TrayWnd");
            let tray = FindWindowW(tray_cls.as_ptr(), null());
            if tray != 0 {
                let mut tr: RECT = zero();
                GetWindowRect(tray, &mut tr);
                if tr.top > sh / 2 && tr.top < sh {
                    bottom = tr.top;
                }
            }
            let top = bottom - s.bar_h;
            MoveWindow(s.hwnd, 0, top, sw, s.bar_h, 1);
            s.bar_rect = rect(0, top, sw, bottom);
        }
    }
}

fn tick(hwnd: HWND) {
    unsafe {
        let s = state();
        if !s.try_mode {
            taskbar::hide();
        }
        let now = GetTickCount64();
        let mut dirty = false;

        if s.timer_end != 0 && now >= s.timer_end {
            s.timer_end = 0;
            s.timer_done_until = now + 15000;
            MessageBeep(MB_ICONASTERISK);
            dirty = true;
        }

        let st = now_local();
        let key = format!("{:02}:{:02}", st.wHour, st.wMinute);
        if key != s.clock_key {
            s.clock_key = key;
            dirty = true;
        }
        if s.timer_end != 0 || now < s.timer_done_until {
            dirty = true;
        }

        let cur = apps::list_windows(GetCurrentProcessId());
        let changed = cur.len() != s.windows.len()
            || cur
                .iter()
                .zip(s.windows.iter())
                .any(|(a, b)| a.hwnd != b.hwnd || a.title != b.title);
        if changed {
            s.windows = cur;
            if s.hover != 0 && !s.windows.iter().any(|w| w.hwnd == s.hover) {
                s.hover = 0;
            }
            dirty = true;
        }

        s.ticks = s.ticks.wrapping_add(1);
        if s.ticks % 4 == 0 {
            let c = sysmon::cpu_percent(&mut s.prev_cpu);
            let r = sysmon::ram_percent();
            if c != s.cpu || r != s.ram {
                s.cpu = c;
                s.ram = r;
                dirty = true;
            }
        }

        if dirty {
            InvalidateRect(hwnd, std::ptr::null(), 0);
        }
        if popups::clock_visible() {
            InvalidateRect(s.popup_clock, std::ptr::null(), 0);
        }
    }
}

fn paint_bar(hwnd: HWND) {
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

    g.fill(buf.rc, BG);
    g.fill(rect(0, 0, ww, 1), LINE);

    // Start button
    let sz = px(32.0);
    let sy = (hh - sz) / 2;
    s.start_rect = rect(px(8.0), sy, px(8.0) + sz, sy + sz);
    g.fill(s.start_rect, HOVER);
    let q = px(7.0);
    let gap = px(3.0);
    let total = q * 2 + gap;
    let ox = s.start_rect.left + (sz - total) / 2;
    let oy = s.start_rect.top + (sz - total) / 2;
    for i in 0..4 {
        let cx = ox + (i % 2) * (q + gap);
        let cy = oy + (i / 2) * (q + gap);
        g.fill(rect(cx, cy, cx + q, cy + q), ACCENT);
    }

    // Show desktop button (far right)
    let desk_w = px(18.0);
    s.desktop_rect = rect(ww - desk_w, 0, ww, hh);
    let gs = px(10.0);
    let gx = s.desktop_rect.left + (desk_w - gs) / 2;
    let gy = (hh - gs) / 2;
    let t = (2.0 * sc).round().max(1.0) as i32;
    g.fill(rect(gx, gy, gx + gs, gy + t), DIM);
    g.fill(rect(gx, gy + gs - t, gx + gs, gy + gs), DIM);
    g.fill(rect(gx, gy, gx + t, gy + gs), DIM);
    g.fill(rect(gx + gs - t, gy, gx + gs, gy + gs), DIM);

    // Clock
    let now = now_local();
    let cw = px(100.0);
    let cright = s.desktop_rect.left - px(6.0);
    let cleft = cright - cw;
    s.clock_rect = rect(cleft, 0, cright, hh);
    let time_s = format!("{:02}:{:02}", now.wHour, now.wMinute);
    let date_s = format!(
        "{} {} {}",
        now.wDay,
        MONTHS_SHORT[(now.wMonth as usize).saturating_sub(1).min(11)],
        now.wYear
    );
    g.text(
        &time_s,
        rect(cleft, px(3.0), cright - px(4.0), px(27.0)),
        s.font_big,
        TEXT,
        DT_RIGHT | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
    );
    g.text(
        &date_s,
        rect(cleft, px(25.0), cright - px(4.0), hh - px(2.0)),
        s.font_small,
        DIM,
        DT_RIGHT | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
    );

    // Focus timer chip
    let tick_now = unsafe { GetTickCount64() };
    let timer_on = s.timer_end != 0 || tick_now < s.timer_done_until;
    let mut right_edge = cleft;
    s.timer_rect = rect(0, 0, 0, 0);
    if timer_on {
        let tw = px(70.0);
        let tr = cleft - px(8.0);
        let tl = tr - tw;
        s.timer_rect = rect(tl, px(10.0), tr, hh - px(10.0));
        g.fill(s.timer_rect, TRACK);
        let label = if s.timer_end != 0 {
            let ms = s.timer_end.saturating_sub(tick_now);
            fmt_mmss((ms + 999) / 1000)
        } else {
            "Done".to_string()
        };
        let col = if s.timer_end != 0 { ACCENT } else { WARN };
        g.text(
            &label,
            s.timer_rect,
            s.font,
            col,
            DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
        );
        right_edge = tl;
    }

    // System monitor text
    let stats_right = right_edge - px(12.0);
    let stats = format!("CPU {}%   RAM {}%", s.cpu, s.ram);
    let room_for_stats = stats_right - (s.start_rect.right + px(170.0)) > px(120.0);
    if room_for_stats {
        g.text(
            &stats,
            rect(stats_right - px(160.0), 0, stats_right, hh),
            s.font_small,
            DIM,
            DT_RIGHT | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
        );
    }

    // App buttons
    s.buttons.clear();
    let x0 = s.start_rect.right + px(8.0);
    let x1 = if room_for_stats {
        stats_right - px(168.0)
    } else {
        stats_right
    };
    let bw = px(168.0);
    let bgap = px(4.0);
    let mut x = x0;
    if s.windows.is_empty() {
        g.text(
            "No open windows",
            rect(x, 0, x1.max(x + px(120.0)), hh),
            s.font,
            DIM,
            DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
        );
    }
    for win in &s.windows {
        if x + bw > x1 {
            break;
        }
        let r = rect(x, px(4.0), x + bw, hh - px(4.0));
        s.buttons.push(Btn { rect: r, hwnd: win.hwnd });
        let active = unsafe { GetForegroundWindow() } == win.hwnd;
        if active {
            g.fill(r, ACTIVE);
            g.fill(rect(x, r.bottom - px(2.0), x + bw, r.bottom), ACCENT);
        } else if s.hover == win.hwnd {
            g.fill(r, HOVER);
        }
        let isz = px(20.0);
        let iy = r.top + (r.bottom - r.top - isz) / 2;
        let ix = x + px(10.0);
        if win.icon != 0 {
            g.icon(win.icon, ix, iy, isz);
        } else {
            g.fill(rect(ix, iy, ix + isz, iy + isz), TRACK);
        }
        g.text(
            &win.title,
            rect(ix + isz + px(8.0), r.top, x + bw - px(8.0), r.bottom),
            s.font,
            if active { TEXT } else { DIM },
            DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX,
        );
        x += bw + bgap;
    }

    end_buffer(buf);
}

unsafe extern "system" fn bar_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_PAINT => {
            paint_bar(hwnd);
            0
        }
        WM_ERASEBKGND => 1,
        WM_TIMER => {
            tick(hwnd);
            0
        }
        WM_LBUTTONDOWN => {
            let (x, y) = mouse_pos(lp);
            let action = {
                let s = state();
                if inside(&s.start_rect, x, y) {
                    1
                } else if inside(&s.clock_rect, x, y) || (s.timer_end != 0 && inside(&s.timer_rect, x, y)) {
                    2
                } else if inside(&s.desktop_rect, x, y) {
                    3
                } else if let Some(h) = s.button_at(x, y) {
                    if GetForegroundWindow() == h {
                        ShowWindowAsync(h, SW_MINIMIZE);
                    } else {
                        apps::activate(h);
                    }
                    4
                } else {
                    0
                }
            };
            match action {
                1 => popups::toggle_start(),
                2 => popups::toggle_clock(),
                3 => {
                    let s = state();
                    apps::toggle_desktop(&s.windows);
                    InvalidateRect(hwnd, std::ptr::null(), 0);
                }
                _ => {}
            }
            0
        }
        WM_RBUTTONUP => {
            let (x, y) = mouse_pos(lp);
            let target = state().button_at(x, y);
            if let Some(win_hwnd) = target {
                let hmenu = CreatePopupMenu();
                if hmenu != 0 {
                    let a = w("Bring to front");
                    let b = w("Minimize");
                    let c = w("Close window");
                    AppendMenuW(hmenu, MF_STRING, 1, a.as_ptr());
                    AppendMenuW(hmenu, MF_STRING, 2, b.as_ptr());
                    AppendMenuW(hmenu, MF_STRING, 3, c.as_ptr());
                    let mut pt: POINT = zero();
                    GetCursorPos(&mut pt);
                    SetForegroundWindow(hwnd);
                    let cmd = TrackPopupMenu(
                        hmenu,
                        TPM_RETURNCMD | TPM_RIGHTBUTTON,
                        pt.x,
                        pt.y,
                        0,
                        hwnd,
                        std::ptr::null(),
                    );
                    PostMessageW(hwnd, WM_NULL, 0, 0);
                    DestroyMenu(hmenu);
                    match cmd {
                        1 => apps::activate(win_hwnd),
                        2 => {
                            ShowWindowAsync(win_hwnd, SW_MINIMIZE);
                        }
                        3 => {
                            PostMessageW(win_hwnd, WM_CLOSE, 0, 0);
                        }
                        _ => {}
                    }
                }
            }
            0
        }
        WM_MOUSEMOVE => {
            let (x, y) = mouse_pos(lp);
            let s = state();
            let target = s.button_at(x, y).unwrap_or(0);
            if s.hover != target {
                s.hover = target;
                InvalidateRect(hwnd, std::ptr::null(), 0);
            }
            0
        }
        WM_APPBAR => {
            if wp as u32 == ABN_POSCHANGED {
                let s = state();
                place_bar(s);
                InvalidateRect(hwnd, std::ptr::null(), 0);
            }
            0
        }
        WM_CLOSE => {
            let s = state();
            if s.appbar {
                let mut abd: APPBARDATA = zero();
                abd.cbSize = std::mem::size_of::<APPBARDATA>() as u32;
                abd.hWnd = hwnd;
                SHAppBarMessage(ABM_REMOVE, &mut abd);
                s.appbar = false;
            }
            if !s.try_mode {
                taskbar::show();
            }
            if s.popup_start != 0 {
                DestroyWindow(s.popup_start);
                s.popup_start = 0;
            }
            if s.popup_clock != 0 {
                DestroyWindow(s.popup_clock);
                s.popup_clock = 0;
            }
            DestroyWindow(hwnd);
            0
        }
        WM_DESTROY => {
            PostQuitMessage(0);
            0
        }
        _ => DefWindowProcW(hwnd, msg, wp, lp),
    }
}
