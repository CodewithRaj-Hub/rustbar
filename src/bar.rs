use crate::apps::{self, AppWindow};
use crate::audio;
use crate::clips;
use crate::ffi::*;
use crate::popups;
use crate::settings;
use crate::sysmon;
use crate::taskbar;
use crate::util::*;
use std::ffi::c_void;

pub const WM_APPBAR: u32 = WM_APP + 1;
// Total space the bar reserves. The visible dock is inside it, with a small gap.
pub const BAR_H: i32 = 58;
const TIMER_ID: usize = 1;

pub struct Btn {
    pub rect: RECT,
    pub hwnd: HWND,
}

impl Btn {
    fn hit(&self, x: i32, y: i32) -> bool {
        inside(&self.rect, x, y)
    }
}

// One bar window per screen (monitor).
pub struct Bar {
    pub hwnd: HWND,
    pub monitor: HMONITOR,
    pub scale: f32,
    pub bar_rect: RECT,
    pub font: HFONT,
    pub font_small: HFONT,
    pub font_big: HFONT,
    pub font_pop: HFONT,
    pub appbar: bool,
    pub buttons: Vec<Btn>,
    pub hover: HWND,
    pub hover_more: bool,
    pub start_rect: RECT,
    pub clock_rect: RECT,
    pub desktop_rect: RECT,
    pub timer_rect: RECT,
    pub more_rect: RECT,
    // Index of the first app window that did not fit on this bar.
    pub more_from: usize,
    // Tray pill hit areas: media keys, volume, clipboard.
    pub hover_tray: i32,
    pub prev_rect: RECT,
    pub play_rect: RECT,
    pub next_rect: RECT,
    pub vol_rect: RECT,
    pub clip_rect: RECT,
}

impl Bar {
    fn button_at(&self, x: i32, y: i32) -> Option<HWND> {
        self.buttons.iter().find(|b| b.hit(x, y)).map(|b| b.hwnd)
    }
}

pub struct AppState {
    pub hinst: HINSTANCE,
    pub try_mode: bool,
    // Anchor bar: popups open at this bar and use its DPI and fonts.
    pub hwnd: HWND,
    pub bar_rect: RECT,
    pub scale: f32,
    pub font: HFONT,
    pub font_small: HFONT,
    pub font_big: HFONT,
    pub font_pop: HFONT,
    pub bars: Vec<Bar>,
    pub windows: Vec<AppWindow>,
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
    // v0.2: settings, tray pill, clipboard history, volume popup.
    pub clock24: bool,
    pub show_seconds: bool,
    pub clips_enabled: bool,
    pub volume: u32,
    pub muted: bool,
    pub vol_before_mute: u32,
    pub battery: Option<(u32, bool)>,
    pub clips: Vec<String>,
    pub popup_clips: HWND,
    pub popup_vol: HWND,
    pub clip_rects: Vec<RECT>,
    pub clip_hover: i32,
    pub vol_slider: RECT,
    pub vol_minus: RECT,
    pub vol_mute: RECT,
    pub vol_plus: RECT,
    pub set24_rect: RECT,
    pub setsec_rect: RECT,
    pub hotkey_hwnd: HWND,
}

static mut STATE: *mut AppState = std::ptr::null_mut();

pub fn state() -> &'static mut AppState {
    unsafe { &mut *STATE }
}

pub fn fmt_mmss(secs: u64) -> String {
    format!("{:02}:{:02}", secs / 60, secs % 60)
}

fn mouse_pos(lp: LPARAM) -> (i32, i32) {
    let x = ((lp as u32) & 0xFFFF) as u16 as i16 as i32;
    let y = (((lp as u32) >> 16) & 0xFFFF) as u16 as i16 as i32;
    (x, y)
}

// Rounded shape of the floating dock, in window pixels.
fn dock_rect(ww: i32, hh: i32, sc: f32) -> RECT {
    let px = |v: f32| -> i32 { (v * sc).round() as i32 };
    rect(px(8.0), px(4.0), ww - px(8.0), hh - px(4.0))
}

pub fn invalidate_all() {
    unsafe {
        let s = state();
        for b in s.bars.iter() {
            InvalidateRect(b.hwnd, std::ptr::null(), 0);
        }
    }
}

fn bar_index(hwnd: HWND) -> Option<usize> {
    state().bars.iter().position(|b| b.hwnd == hwnd)
}

struct Mon {
    hmon: HMONITOR,
    rc: RECT,
    primary: bool,
}

unsafe extern "system" fn mon_cb(h: HMONITOR, _hdc: HDC, rc: *mut RECT, lp: LPARAM) -> BOOL {
    if !rc.is_null() {
        let v = &mut *(lp as *mut Vec<Mon>);
        let mut mi: MONITORINFO = zero();
        mi.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
        let primary = GetMonitorInfoW(h, &mut mi) != 0 && (mi.dwFlags & MONITORINFOF_PRIMARY) != 0;
        v.push(Mon { hmon: h, rc: *rc, primary });
    }
    1
}

fn monitors() -> Vec<Mon> {
    let mut v: Vec<Mon> = Vec::new();
    unsafe {
        EnumDisplayMonitors(0, std::ptr::null(), mon_cb, &mut v as *mut Vec<Mon> as LPARAM);
    }
    // Primary screen first.
    v.sort_by(|a, b| b.primary.cmp(&a.primary));
    v
}

fn set_anchor(s: &mut AppState, bi: usize) {
    if bi >= s.bars.len() {
        return;
    }
    let b = &s.bars[bi];
    s.hwnd = b.hwnd;
    s.bar_rect = b.bar_rect;
    s.scale = b.scale;
    s.font = b.font;
    s.font_small = b.font_small;
    s.font_big = b.font_big;
    s.font_pop = b.font_pop;
}

pub fn run(try_mode: bool) {
    unsafe {
        let cfg = settings::load();
        let s = Box::new(AppState {
            hinst: 0,
            try_mode,
            hwnd: 0,
            bar_rect: rect(0, 0, 0, 0),
            scale: 1.0,
            font: 0,
            font_small: 0,
            font_big: 0,
            font_pop: 0,
            bars: Vec::new(),
            windows: Vec::new(),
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
            clock24: cfg.clock24,
            show_seconds: cfg.seconds,
            clips_enabled: cfg.clips,
            volume: audio::read_volume(),
            muted: false,
            vol_before_mute: 50,
            battery: sysmon::battery(),
            clips: clips::load(),
            popup_clips: 0,
            popup_vol: 0,
            clip_rects: Vec::new(),
            clip_hover: -1,
            vol_slider: rect(0, 0, 0, 0),
            vol_minus: rect(0, 0, 0, 0),
            vol_mute: rect(0, 0, 0, 0),
            vol_plus: rect(0, 0, 0, 0),
            set24_rect: rect(0, 0, 0, 0),
            setsec_rect: rect(0, 0, 0, 0),
            hotkey_hwnd: 0,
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

        popups::create(hinst);

        let mons = monitors();
        for m in mons.iter() {
            create_bar(s, m);
        }
        for i in 0..s.bars.len() {
            place_bar(s, i);
            let h = s.bars[i].hwnd;
            ShowWindow(h, SW_SHOW);
            UpdateWindow(h);
        }
        if !s.bars.is_empty() {
            set_anchor(s, 0);
            register_hotkey(s);
            SetTimer(s.hwnd, TIMER_ID, 500, 0);
            tick(s.hwnd);
        }

        let mut msg: MSG = zero();
        while GetMessageW(&mut msg, 0, 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        log("bar: message loop ended");
    }
}

fn create_bar(s: &mut AppState, m: &Mon) {
    unsafe {
        let hinst = s.hinst;
        let cls = w("RustBarWindow");
        let ex = WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE;
        let title = w("Rust Bar");
        let hwnd = CreateWindowExW(
            ex,
            cls.as_ptr(),
            title.as_ptr(),
            WS_POPUP,
            m.rc.left,
            m.rc.top,
            640,
            BAR_H,
            0,
            0,
            hinst,
            std::ptr::null_mut::<c_void>(),
        );
        if hwnd == 0 {
            log("error: could not create a bar window");
            return;
        }
        let dpi = GetDpiForWindow(hwnd);
        let scale = if dpi > 0 { dpi as f32 / 96.0 } else { 1.0 };
        let mut b = Bar {
            hwnd,
            monitor: m.hmon,
            scale,
            bar_rect: rect(0, 0, 0, 0),
            font: make_font(13.0 * scale, FW_SEMIBOLD, "Segoe UI"),
            font_small: make_font(11.0 * scale, FW_NORMAL, "Segoe UI"),
            font_big: make_font(17.0 * scale, FW_BOLD, "Segoe UI"),
            font_pop: make_font(15.0 * scale, FW_NORMAL, "Segoe UI"),
            appbar: false,
            buttons: Vec::new(),
            hover: 0,
            hover_more: false,
            start_rect: rect(0, 0, 0, 0),
            clock_rect: rect(0, 0, 0, 0),
            desktop_rect: rect(0, 0, 0, 0),
            timer_rect: rect(0, 0, 0, 0),
            more_rect: rect(0, 0, 0, 0),
            more_from: 0,
            hover_tray: -1,
            prev_rect: rect(0, 0, 0, 0),
            play_rect: rect(0, 0, 0, 0),
            next_rect: rect(0, 0, 0, 0),
            vol_rect: rect(0, 0, 0, 0),
            clip_rect: rect(0, 0, 0, 0),
        };
        // Tell this window when the clipboard changes (clipboard history).
        AddClipboardFormatListener(hwnd);
        if !s.try_mode {
            let mut abd: APPBARDATA = zero();
            abd.cbSize = std::mem::size_of::<APPBARDATA>() as u32;
            abd.hWnd = hwnd;
            abd.uCallbackMessage = WM_APPBAR;
            if SHAppBarMessage(ABM_NEW, &mut abd) != 0 {
                b.appbar = true;
            } else {
                log("appbar: register failed, running like --try");
            }
        }
        s.bars.push(b);
    }
}

fn place_bar(s: &mut AppState, bi: usize) {
    unsafe {
        if bi >= s.bars.len() {
            return;
        }
        let hmon = s.bars[bi].monitor;
        let hwnd = s.bars[bi].hwnd;
        let sc = s.bars[bi].scale;
        let appbar = s.bars[bi].appbar;

        let mut mi: MONITORINFO = zero();
        mi.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
        if GetMonitorInfoW(hmon, &mut mi) == 0 {
            return;
        }
        let bar_h = (BAR_H as f32 * sc).round() as i32;
        let mon = mi.rcMonitor;

        if appbar {
            let mut abd: APPBARDATA = zero();
            abd.cbSize = std::mem::size_of::<APPBARDATA>() as u32;
            abd.hWnd = hwnd;
            abd.uCallbackMessage = WM_APPBAR;
            abd.uEdge = ABE_BOTTOM;
            abd.rc = rect(mon.left, mon.bottom - bar_h, mon.right, mon.bottom);
            SHAppBarMessage(ABM_QUERYPOS, &mut abd);
            abd.rc.left = mon.left;
            abd.rc.right = mon.right;
            abd.rc.top = abd.rc.bottom - bar_h;
            SHAppBarMessage(ABM_SETPOS, &mut abd);
            let ww = abd.rc.right - abd.rc.left;
            let hh = abd.rc.bottom - abd.rc.top;
            if ww > 0 && hh > 0 {
                MoveWindow(hwnd, abd.rc.left, abd.rc.top, ww, hh, 1);
                set_window_round_region(hwnd, dock_rect(ww, hh, sc), (17.0 * sc) as i32);
                s.bars[bi].bar_rect = abd.rc;
            }
        } else {
            // --try mode: sit above the normal taskbar.
            let bottom = if mi.rcWork.bottom > mon.top && mi.rcWork.bottom < mon.bottom {
                mi.rcWork.bottom
            } else {
                mon.bottom
            };
            let top = bottom - bar_h;
            let ww = mon.right - mon.left;
            let hh = bar_h;
            MoveWindow(hwnd, mon.left, top, ww, hh, 1);
            set_window_round_region(hwnd, dock_rect(ww, hh, sc), (17.0 * sc) as i32);
            s.bars[bi].bar_rect = rect(mon.left, top, mon.right, bottom);
        }
    }
}

// After a screen is added, removed or moved: close old bars, open new ones.
fn sync_bars(hwnd: HWND) {
    unsafe {
        let s = state();
        let mons = monitors();
        let cur = hwnd;
        // Bars for screens that are gone: close after this message returns.
        for b in s.bars.iter() {
            if !mons.iter().any(|m| m.hmon == b.monitor) {
                if b.appbar {
                    let mut abd: APPBARDATA = zero();
                    abd.cbSize = std::mem::size_of::<APPBARDATA>() as u32;
                    abd.hWnd = b.hwnd;
                    SHAppBarMessage(ABM_REMOVE, &mut abd);
                }
                if b.hwnd != cur {
                    DestroyWindow(b.hwnd);
                } else {
                    PostMessageW(b.hwnd, WM_CLOSE, 0, 0);
                }
            }
        }
        s.bars.retain(|b| mons.iter().any(|m| m.hmon == b.monitor));
        // Existing screens: place again. New screens: open a bar.
        let mut newbars = false;
        for m in mons.iter() {
            if let Some(bi) = s.bars.iter().position(|b| b.monitor == m.hmon) {
                place_bar(s, bi);
                let h = s.bars[bi].hwnd;
                InvalidateRect(h, std::ptr::null(), 0);
            } else {
                create_bar(s, m);
                let bi = s.bars.len() - 1;
                place_bar(s, bi);
                ShowWindow(s.bars[bi].hwnd, SW_SHOW);
                UpdateWindow(s.bars[bi].hwnd);
                newbars = true;
            }
        }
        if s.bars.is_empty() {
            return;
        }
        // Move the anchor to a bar that still exists.
        if bar_index(s.hwnd).is_none() {
            set_anchor(s, 0);
            register_hotkey(s);
            SetTimer(s.hwnd, TIMER_ID, 500, 0);
        }
        if newbars {
            invalidate_all();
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
                .any(|(a, b)| a.hwnd != b.hwnd || a.title != b.title || a.monitor != b.monitor);
        if changed {
            s.windows = cur;
            for b in s.bars.iter_mut() {
                if b.hover != 0 && !s.windows.iter().any(|w| w.hwnd == b.hover) {
                    b.hover = 0;
                }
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
        if s.ticks % 8 == 0 {
            let v = audio::read_volume();
            if v != s.volume {
                s.volume = v;
                if v > 0 {
                    s.muted = false;
                }
                dirty = true;
            }
            let bat = sysmon::battery();
            if bat != s.battery {
                s.battery = bat;
                dirty = true;
            }
        }

        if dirty {
            invalidate_all();
        }
        let _ = hwnd;
        if popups::clock_visible() {
            InvalidateRect(s.popup_clock, std::ptr::null(), 0);
        }
        if popups::popup_visible(s.popup_vol) {
            InvalidateRect(s.popup_vol, std::ptr::null(), 0);
        }
    }
}

// Ctrl+Alt+V opens clipboard history on the anchor bar window.
fn register_hotkey(s: &mut AppState) {
    unsafe {
        if s.hotkey_hwnd != 0 {
            UnregisterHotKey(s.hotkey_hwnd, 1);
            s.hotkey_hwnd = 0;
        }
        if s.hwnd != 0 {
            let ok = RegisterHotKey(s.hwnd, 1, MOD_CONTROL | MOD_ALT | MOD_NOREPEAT, 0x56);
            if ok != 0 {
                s.hotkey_hwnd = s.hwnd;
            } else {
                log("hotkey: Ctrl+Alt+V is not available");
            }
        }
    }
}

fn paint_bar(hwnd: HWND) {
    let s = state();
    let bi = match bar_index(hwnd) {
        Some(i) => i,
        None => return,
    };
    let buf = match begin_buffer(hwnd) {
        Some(b) => b,
        None => return,
    };
    let g = Gfx { dc: buf.mem };
    let ww = buf.rc.right;
    let hh = buf.rc.bottom;
    let sc = s.bars[bi].scale;
    let font = s.bars[bi].font;
    let font_small = s.bars[bi].font_small;
    let font_big = s.bars[bi].font_big;
    let hover = s.bars[bi].hover;
    let hover_more = s.bars[bi].hover_more;
    let mon = s.bars[bi].monitor;
    let px = |v: f32| -> i32 { (v * sc).round() as i32 };

    // Floating dock: rounded by the window region, dark gradient, thin edges.
    let dock = dock_rect(ww, hh, sc);
    g.vgrad(dock, DOCK_TOP, DOCK_BOT);
    // Soft highlight near the top edge and a darker line at the bottom.
    g.fill_round(
        rect(dock.left + px(70.0), dock.top, dock.right - px(70.0), dock.top + px(1.0)),
        px(1.0),
        SURFACE_HI,
    );
    g.fill_round(
        rect(dock.left + px(20.0), dock.bottom - px(1.0), dock.right - px(20.0), dock.bottom),
        px(1.0),
        EDGE,
    );

    let mid = (dock.top + dock.bottom) / 2;

    // ---- Start button ----
    let sz = px(36.0);
    let start_rect = rect(dock.left + px(10.0), mid - sz / 2, dock.left + px(10.0) + sz, mid - sz / 2 + sz);
    g.fill_round(start_rect, px(11.0), SURFACE);
    let q = px(7.0);
    let gap = px(3.0);
    let total = q * 2 + gap;
    let ox = start_rect.left + (sz - total) / 2;
    let oy = start_rect.top + (sz - total) / 2;
    for i in 0..4 {
        let cx = ox + (i % 2) * (q + gap);
        let cy = oy + (i / 2) * (q + gap);
        g.fill_round(rect(cx, cy, cx + q, cy + q), px(2.0), ACCENT);
    }

    // Divider after Start.
    let dvx = start_rect.right + px(9.0);
    g.fill_round(rect(dvx, mid - px(10.0), dvx + px(1.0), mid + px(10.0)), px(1.0), LINE);

    // ---- Show desktop button (far right) ----
    let dw = px(32.0);
    let desktop_rect = rect(dock.right - px(9.0) - dw, mid - dw / 2, dock.right - px(9.0), mid - dw / 2 + dw);
    g.fill_round(desktop_rect, px(10.0), SURFACE);
    let gs = px(12.0);
    let gx = desktop_rect.left + (dw - gs) / 2;
    let gy = mid - gs / 2;
    let t = (2.0 * sc).round().max(1.0) as i32;
    g.fill_round(rect(gx, gy, gx + gs, gy + t), px(1.0), ACCENT);
    g.fill_round(rect(gx, gy + gs - t, gx + gs, gy + gs), px(1.0), ACCENT);
    g.fill_round(rect(gx, gy, gx + t, gy + gs), px(1.0), ACCENT);
    g.fill_round(rect(gx + gs - t, gy, gx + gs, gy + gs), px(1.0), ACCENT);

    // ---- Clock ----
    let now = now_local();
    let time_s = fmt_clock(now.wHour, now.wMinute, now.wSecond, s.clock24, s.show_seconds);
    let cw = px(if s.show_seconds {
        150.0
    } else if s.clock24 {
        96.0
    } else {
        112.0
    });
    let cright = desktop_rect.left - px(8.0);
    let cleft = cright - cw;
    let clock_rect = rect(cleft, dock.top, cright, dock.bottom);
    let date_s = format!(
        "{} {} {}",
        now.wDay,
        MONTHS_SHORT[(now.wMonth as usize).saturating_sub(1).min(11)],
        now.wYear
    );
    g.text(
        &time_s,
        rect(cleft, mid - px(19.0), cright - px(4.0), mid + px(1.0)),
        font_big,
        TEXT,
        DT_RIGHT | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
    );
    g.text(
        &date_s,
        rect(cleft, mid + px(1.0), cright - px(4.0), mid + px(17.0)),
        font_small,
        DIM,
        DT_RIGHT | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
    );

    // ---- Focus timer chip ----
    let tick_now = unsafe { GetTickCount64() };
    let timer_on = s.timer_end != 0 || tick_now < s.timer_done_until;
    let mut right_edge = cleft - px(4.0);
    let mut timer_rect = rect(0, 0, 0, 0);
    if timer_on {
        let tw = px(74.0);
        let th = px(28.0);
        let tr = right_edge - px(6.0);
        let tl = tr - tw;
        timer_rect = rect(tl, mid - th / 2, tr, mid - th / 2 + th);
        let done = s.timer_end == 0;
        g.fill_round(timer_rect, th / 2, if done { RUST } else { RUST_SOFT });
        let label = if !done {
            let ms = s.timer_end.saturating_sub(tick_now);
            fmt_mmss((ms + 999) / 1000)
        } else {
            "Done".to_string()
        };
        g.text(
            &label,
            timer_rect,
            font,
            if done { DOCK_BOT } else { RUST },
            DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
        );
        right_edge = tl;
    }

    // ---- Tray pill: media keys, volume, clipboard ----
    let tray_h = px(30.0);
    let sw = px(26.0);
    let vol_w = px(72.0);
    let clip_w = px(42.0);
    let tray_w = sw * 3 + vol_w + clip_w + px(10.0);
    let tray_r = right_edge - px(6.0);
    let tray_l = tray_r - tray_w;
    let tray_rect = rect(tray_l, mid - tray_h / 2, tray_r, mid - tray_h / 2 + tray_h);
    g.fill_round(tray_rect, tray_h / 2, PANEL);
    let mut tx = tray_l + px(5.0);
    let prev_rect = rect(tx, tray_rect.top, tx + sw, tray_rect.bottom);
    tx += sw;
    let play_rect = rect(tx, tray_rect.top, tx + sw, tray_rect.bottom);
    tx += sw;
    let next_rect = rect(tx, tray_rect.top, tx + sw, tray_rect.bottom);
    tx += sw;
    let vol_rect = rect(tx, tray_rect.top, tx + sw.max(vol_w), tray_rect.bottom);
    tx += vol_w;
    let clip_rect = rect(tx, tray_rect.top, tx + clip_w, tray_rect.bottom);
    let hover_tray = s.bars[bi].hover_tray;
    let center = DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX;
    for (i, r) in [
        (0, prev_rect),
        (1, play_rect),
        (2, next_rect),
        (3, vol_rect),
        (4, clip_rect),
    ] {
        if hover_tray == i {
            g.fill_round(r, px(9.0), ACTIVE);
        }
    }
    g.text("|<", prev_rect, font_small, ACCENT, center);
    g.text(">", play_rect, font_small, ACCENT, center);
    g.text(">|", next_rect, font_small, ACCENT, center);
    let vol_label = if s.muted {
        "VOL OFF".to_string()
    } else {
        format!("VOL {}%", s.volume)
    };
    g.text(
        &vol_label,
        vol_rect,
        font_small,
        if s.muted { WARN } else { TEXT },
        center,
    );
    g.text("CLIP", clip_rect, font_small, ACCENT, center);
    right_edge = tray_l;

    // ---- CPU / RAM / battery chip ----
    let left_edge = dvx + px(11.0);
    let has_bat = s.battery.is_some();
    let stats_w = px(if has_bat { 214.0 } else { 132.0 });
    let th = px(28.0);
    let stats_right = right_edge - px(4.0);
    let stats_left = stats_right - stats_w;
    let show_stats = stats_left - px(12.0) - (left_edge + px(130.0)) > 0;
    if show_stats {
        let r = rect(stats_left, mid - th / 2, stats_right, mid - th / 2 + th);
        g.fill_round(r, th / 2, PANEL);
        let stats = match s.battery {
            Some((pct, charging)) => format!(
                "CPU {}%  RAM {}%  BAT {}{}",
                s.cpu,
                s.ram,
                pct,
                if charging { "+" } else { "" }
            ),
            None => format!("CPU {}%  RAM {}%", s.cpu, s.ram),
        };
        g.text(
            &stats,
            r,
            font_small,
            DIM,
            DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
        );
    }

    // ---- App buttons (this screen only) ----
    let wins: Vec<AppWindow> = s.windows.iter().filter(|w| w.monitor == mon).cloned().collect();
    let x0 = left_edge;
    let x1 = if show_stats { stats_left - px(12.0) } else { right_edge - px(6.0) };
    let bw = px(168.0);
    let bh = px(38.0);
    let bgap = px(6.0);
    let mw = px(46.0);

    let mut buttons: Vec<Btn> = Vec::new();
    let mut more_rect = rect(0, 0, 0, 0);
    let mut more_from = wins.len();

    if wins.is_empty() {
        g.text(
            "No open windows",
            rect(x0 + px(6.0), dock.top, x1.max(x0 + px(120.0)), dock.bottom),
            font,
            DIM,
            DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
        );
    } else {
        // Does every window fit? If not, keep room at the end for a "+N" button.
        let all_need = wins.len() as i32 * (bw + bgap) - bgap;
        let avail = x1 - x0;
        let reserve = if all_need > avail { mw + bgap } else { 0 };
        let limit = x1 - reserve;
        let mut x = x0;
        for win in wins.iter() {
            if x + bw > limit {
                break;
            }
            let r = rect(x, mid - bh / 2, x + bw, mid - bh / 2 + bh);
            buttons.push(Btn { rect: r, hwnd: win.hwnd });
            let active = unsafe { GetForegroundWindow() } == win.hwnd;
            if active {
                g.fill_round(r, px(11.0), ACTIVE);
                let cx = (r.left + r.right) / 2;
                let uy = r.bottom - px(6.0);
                g.fill_round(rect(cx - px(9.0), uy, cx + px(9.0), uy + px(3.0)), px(2.0), ACCENT);
            } else if hover == win.hwnd {
                g.fill_round(r, px(11.0), HOVER);
            }
            let isz = px(22.0);
            let iy = mid - isz / 2;
            let ix = x + px(11.0);
            if win.icon != 0 {
                g.icon(win.icon, ix, iy, isz);
            } else {
                g.fill_round(rect(ix, iy, ix + isz, iy + isz), px(5.0), TRACK);
            }
            g.text(
                &win.title,
                rect(ix + isz + px(9.0), r.top, x + bw - px(10.0), r.bottom),
                font,
                if active { TEXT } else { DIM },
                DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX,
            );
            x += bw + bgap;
        }
        let shown = buttons.len();
        if shown < wins.len() {
            more_from = shown;
            let r = rect(x, mid - bh / 2, x + mw, mid - bh / 2 + bh);
            more_rect = r;
            if hover_more {
                g.fill_round(r, px(11.0), HOVER);
            } else {
                g.fill_round(r, px(11.0), SURFACE);
            }
            let label = format!("+{}", wins.len() - shown);
            g.text(
                &label,
                r,
                font,
                ACCENT,
                DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
            );
        }
    }

    end_buffer(buf);

    // Write back the hit areas for this bar.
    let b = &mut s.bars[bi];
    b.start_rect = start_rect;
    b.clock_rect = clock_rect;
    b.desktop_rect = desktop_rect;
    b.timer_rect = timer_rect;
    b.buttons = buttons;
    b.more_rect = more_rect;
    b.more_from = more_from;
    b.prev_rect = prev_rect;
    b.play_rect = play_rect;
    b.next_rect = next_rect;
    b.vol_rect = vol_rect;
    b.clip_rect = clip_rect;
}

// Popup list of app windows that do not fit on this bar.
fn open_more(hwnd: HWND, bi: usize) {
    unsafe {
        let s = state();
        if bi >= s.bars.len() {
            return;
        }
        let mon = s.bars[bi].monitor;
        let from = s.bars[bi].more_from;
        let wins: Vec<AppWindow> = s.windows.iter().filter(|w| w.monitor == mon).cloned().collect();
        if from >= wins.len() {
            return;
        }
        let hmenu = CreatePopupMenu();
        if hmenu == 0 {
            return;
        }
        let mut n: usize = 0;
        for win in wins.iter().skip(from) {
            if n >= 60 {
                break;
            }
            let t = w(&win.title);
            AppendMenuW(hmenu, MF_STRING, n + 1, t.as_ptr());
            n += 1;
        }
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
        if cmd > 0 {
            let idx = from + (cmd as usize - 1);
            if let Some(win) = wins.get(idx) {
                apps::activate(win.hwnd);
            }
        }
    }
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
        WM_DISPLAYCHANGE => {
            sync_bars(hwnd);
            0
        }
        WM_LBUTTONDOWN => {
            let (x, y) = mouse_pos(lp);
            let bi = match bar_index(hwnd) {
                Some(i) => i,
                None => return 0,
            };
            let s = state();
            let (hit_start, hit_clock, hit_more, hit_desktop, btn, tray_hit) = {
                let b = &s.bars[bi];
                let tray = if inside(&b.prev_rect, x, y) {
                    0
                } else if inside(&b.play_rect, x, y) {
                    1
                } else if inside(&b.next_rect, x, y) {
                    2
                } else if inside(&b.vol_rect, x, y) {
                    3
                } else if inside(&b.clip_rect, x, y) {
                    4
                } else {
                    -1
                };
                (
                    inside(&b.start_rect, x, y),
                    inside(&b.clock_rect, x, y) || (s.timer_end != 0 && inside(&b.timer_rect, x, y)),
                    inside(&b.more_rect, x, y),
                    inside(&b.desktop_rect, x, y),
                    b.button_at(x, y),
                    tray,
                )
            };
            set_anchor(s, bi);
            if hit_start {
                popups::toggle_start();
            } else if hit_clock {
                popups::toggle_clock();
            } else if tray_hit == 0 {
                audio::media_key(VK_MEDIA_PREV_TRACK);
            } else if tray_hit == 1 {
                audio::media_key(VK_MEDIA_PLAY_PAUSE);
            } else if tray_hit == 2 {
                audio::media_key(VK_MEDIA_NEXT_TRACK);
            } else if tray_hit == 3 {
                popups::toggle_volume();
            } else if tray_hit == 4 {
                popups::toggle_clips();
            } else if hit_more {
                open_more(hwnd, bi);
            } else if hit_desktop {
                apps::toggle_desktop(&s.windows);
                invalidate_all();
            } else if let Some(h) = btn {
                if GetForegroundWindow() == h {
                    ShowWindowAsync(h, SW_MINIMIZE);
                } else {
                    apps::activate(h);
                }
            }
            0
        }
        WM_RBUTTONUP => {
            let (x, y) = mouse_pos(lp);
            let bi = match bar_index(hwnd) {
                Some(i) => i,
                None => return 0,
            };
            let target = state().bars[bi].button_at(x, y);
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
            let bi = match bar_index(hwnd) {
                Some(i) => i,
                None => return 0,
            };
            let (target, over_more, tray) = {
                let b = &s.bars[bi];
                let tray = if inside(&b.prev_rect, x, y) {
                    0
                } else if inside(&b.play_rect, x, y) {
                    1
                } else if inside(&b.next_rect, x, y) {
                    2
                } else if inside(&b.vol_rect, x, y) {
                    3
                } else if inside(&b.clip_rect, x, y) {
                    4
                } else {
                    -1
                };
                (b.button_at(x, y).unwrap_or(0), inside(&b.more_rect, x, y), tray)
            };
            let b = &mut s.bars[bi];
            if b.hover != target || b.hover_more != over_more || b.hover_tray != tray {
                b.hover = target;
                b.hover_more = over_more;
                b.hover_tray = tray;
                InvalidateRect(hwnd, std::ptr::null(), 0);
            }
            0
        }
        WM_CLIPBOARDUPDATE => {
            let s = state();
            if s.clips_enabled {
                if let Some(t) = clips::read_text() {
                    if !t.trim().is_empty() {
                        clips::push(&mut s.clips, t);
                        clips::save(&s.clips);
                        if popups::popup_visible(s.popup_clips) {
                            popups::resize_clips();
                            InvalidateRect(s.popup_clips, std::ptr::null(), 0);
                        }
                    }
                }
            }
            0
        }
        WM_HOTKEY => {
            if wp == 1 {
                popups::toggle_clips();
            }
            0
        }
        WM_APPBAR => {
            if wp as u32 == ABN_POSCHANGED {
                if let Some(bi) = bar_index(hwnd) {
                    let s = state();
                    set_anchor(s, bi);
                    place_bar(s, bi);
                    InvalidateRect(hwnd, std::ptr::null(), 0);
                }
            }
            0
        }
        WM_CLOSE => {
            let s = state();
            for b in s.bars.iter() {
                if b.appbar {
                    let mut abd: APPBARDATA = zero();
                    abd.cbSize = std::mem::size_of::<APPBARDATA>() as u32;
                    abd.hWnd = b.hwnd;
                    SHAppBarMessage(ABM_REMOVE, &mut abd);
                }
            }
            for b in s.bars.iter() {
                DestroyWindow(b.hwnd);
            }
            s.bars.clear();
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
            if s.popup_clips != 0 {
                DestroyWindow(s.popup_clips);
                s.popup_clips = 0;
            }
            if s.popup_vol != 0 {
                DestroyWindow(s.popup_vol);
                s.popup_vol = 0;
            }
            if IsWindow(hwnd) != 0 {
                DestroyWindow(hwnd);
            }
            0
        }
        WM_DESTROY => {
            PostQuitMessage(0);
            0
        }
        _ => DefWindowProcW(hwnd, msg, wp, lp),
    }
}
