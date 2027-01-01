use crate::popups;
use rustbar_compose::glass::GlassStyle;
use rustbar_core::clock::*;
use rustbar_core::config::{
    AccentChoice, BackdropChoice, BorderChoice, Edge, MotionChoice, MultiWindow, OpenApps,
    ScrollOver, ThemeChoice,
};
use rustbar_core::home as home_text;
use rustbar_motion::{Spring, CALM, QUICK};
use rustbar_platform::apps::{self, AppWindow};
use rustbar_platform::ffi::*;
use rustbar_platform::util::*;
use rustbar_platform::{audio, clipboard as clips, configio as settings, sysmon, taskbar};
use rustbar_shapes::theme::{self, Mode};
use rustbar_shapes::Theme;

/// Theme from settings. `Auto` follows the system look once that query exists; for
/// now it resolves to dark, which is what the bar has always looked like.
fn resolve_theme(cfg: &settings::Settings) -> Theme {
    let mode = match cfg.theme {
        ThemeChoice::Light => Mode::Light,
        _ => Mode::Dark,
    };
    let accent = match cfg.accent {
        AccentChoice::Dusk => theme::DUSK,
        AccentChoice::Sea => theme::SEA,
        AccentChoice::Mint => theme::MINT,
        AccentChoice::Rose => theme::ROSE,
    };
    theme::themed(mode, accent)
}

/// Window alpha for the glass backdrop choice. Lower is more see-through.
fn glass_alpha(cfg: &settings::Settings, mode: Mode) -> u8 {
    let base: u8 = match cfg.backdrop {
        BackdropChoice::Live => 204,
        BackdropChoice::Wallpaper => 228,
        BackdropChoice::Solid => 255,
    };
    if mode == Mode::Light {
        base.saturating_add(8).min(255)
    } else {
        base
    }
}
use std::ffi::c_void;

pub const WM_APPBAR: u32 = WM_APP + 1;
// Never drawn on an island: pixels of this colour stay fully clear.
pub const KEY_COLOR: u32 = rgb(255, 0, 255);
// Total space the bar reserves. The visible dock is inside it, with a small gap.
pub const BAR_H: i32 = 58;
const TIMER_ID: usize = 1;
// Animation timer: runs at about 60 Hz only while a spring is moving.
const TIMER_ANIM: usize = 2;
const ANIM_MS: u32 = 15;
// Auto-hide check timer: only runs when hide is not "never".
const TIMER_HIDE: usize = 3;
const HIDE_MS: u32 = 120;

/// Animated values of one bar. Each value is a spring, so a new target keeps
/// the current position and speed (fluid hover, app switch, pill growth).
pub struct BarAnims {
    pub hover_btn: Vec<Spring>,
    pub hover_more: Spring,
    pub hover_tray: [Spring; 5],
    pub hover_start: Spring,
    pub hover_pill: Spring,
    pub hover_clock: Spring,
    pub hover_desktop: Spring,
    pub pill_w: Spring,
    /// Per window: 0 = not in front, 1 = in front (animated app switch).
    pub active: Vec<(HWND, Spring)>,
    pub pill_ready: bool,
}

impl BarAnims {
    fn new() -> Self {
        BarAnims {
            hover_btn: Vec::new(),
            hover_more: Spring::new(0.0, 0.0),
            hover_tray: [Spring::new(0.0, 0.0); 5],
            hover_start: Spring::new(0.0, 0.0),
            hover_pill: Spring::new(0.0, 0.0),
            hover_clock: Spring::new(0.0, 0.0),
            hover_desktop: Spring::new(0.0, 0.0),
            pill_w: Spring::new(0.0, 0.0),
            active: Vec::new(),
            pill_ready: false,
        }
    }
}

/// Mix two COLORREF values: 0 gives `a`, 1 gives `b`.
fn mixref(a: u32, b: u32, t: f32) -> u32 {
    let t = t.clamp(0.0, 1.0);
    let ch = |sh: u32| -> u32 {
        let x = ((a >> sh) & 0xFF) as f32;
        let y = ((b >> sh) & 0xFF) as f32;
        (x + (y - x) * t).round().clamp(0.0, 255.0) as u32
    };
    rgb(ch(0), ch(8), ch(16))
}

/// The name the greeting uses: chosen name, else the Windows user name.
pub fn user_name(s: &AppState) -> String {
    let env = std::env::var("USERNAME").unwrap_or_default();
    s.cfg.user_name(&env)
}

/// One app button on the bar: one icon per app, with all windows of that app.
pub struct Btn {
    pub rect: RECT,
    pub hwnds: Vec<HWND>,
    pub title: String,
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
    /// 0 = none, 1 = Start, 2 = pill, 3 = clock, 4 = show desktop.
    pub hover_id: i32,
    pub anims: BarAnims,
    pub start_rect: RECT,
    pub clock_rect: RECT,
    pub desktop_rect: RECT,
    pub timer_rect: RECT,
    pub pill_rect: RECT,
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
    fn button_at(&self, x: i32, y: i32) -> Option<usize> {
        self.buttons.iter().position(|b| b.hit(x, y))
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
    // v0.3: theme tokens from settings, bar edge, full settings copy for saving.
    pub theme: Theme,
    pub edge: Edge,
    pub cfg: settings::Settings,
    /// Apps chosen in the Start search before (newest first), for search order.
    pub search_history: Vec<String>,
    // v0.3: home panel from the centre pill (greeting, to-do, calendar, timer, stash).
    pub popup_home: HWND,
    pub home_tab: usize,
    pub home_input: String,
    pub home_todos: Vec<rustbar_core::todos::Todo>,
    pub home_events: Vec<rustbar_core::events::Event>,
    pub home_data_loaded: bool,
    pub home_tabs: [RECT; 4],
    pub home_rows: Vec<RECT>,
    pub home_row_idx: Vec<usize>,
    pub home_hover: i32,
    pub home_btns: [RECT; 4],
    /// Home panel grow animation: (0..1 spring, start rect, end rect).
    pub home_anim: Option<(Spring, RECT, RECT)>,
    // v0.4: animated bar, settings window.
    pub size: u8,
    pub motion: MotionChoice,
    pub anim_on: bool,
    pub last_anim: u64,
    pub popup_settings: HWND,
    pub set_hits: Vec<crate::settings_ui::HitRect>,
    pub set_hover: i32,
    pub set_mx: i32,
    pub set_my: i32,
    pub set_page: usize,
    pub set_scroll: usize,
    pub set_focus_name: bool,
    pub hide_timer_on: bool,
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
            theme: resolve_theme(&cfg),
            edge: cfg.edge,
            search_history: rustbar_platform::store::load_history(),
            popup_home: 0,
            home_tab: 0,
            home_input: String::new(),
            home_todos: Vec::new(),
            home_events: Vec::new(),
            home_data_loaded: false,
            home_tabs: [rect(0, 0, 0, 0); 4],
            home_rows: Vec::new(),
            home_row_idx: Vec::new(),
            home_hover: -1,
            home_btns: [rect(0, 0, 0, 0); 4],
            home_anim: None,
            size: cfg.size,
            motion: cfg.motion,
            anim_on: false,
            last_anim: 0,
            popup_settings: 0,
            set_hits: Vec::new(),
            set_hover: -1,
            set_mx: 0,
            set_my: 0,
            set_page: 0,
            set_scroll: 0,
            set_focus_name: false,
            hide_timer_on: false,
            cfg,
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
        crate::home::create(hinst);
        crate::settings_ui::create(hinst);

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
            ensure_hide_timer(s);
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
        let ex = WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_LAYERED;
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
        let sz = s.cfg.size as f32 / 100.0;
        // Slightly see-through glass islands (the desktop shows through a little).
        // The key colour marks the gaps between islands as fully clear.
        set_window_glass(hwnd, KEY_COLOR, glass_alpha(&s.cfg, s.theme.mode));
        let mut b = Bar {
            hwnd,
            monitor: m.hmon,
            scale,
            bar_rect: rect(0, 0, 0, 0),
            font: make_font(13.0 * scale * sz, FW_SEMIBOLD, "Segoe UI"),
            font_small: make_font(11.0 * scale * sz, FW_NORMAL, "Segoe UI"),
            font_big: make_font(17.0 * scale * sz, FW_BOLD, "Segoe UI"),
            font_pop: make_font(15.0 * scale * sz, FW_NORMAL, "Segoe UI"),
            appbar: false,
            buttons: Vec::new(),
            hover: 0,
            hover_more: false,
            hover_id: 0,
            anims: BarAnims::new(),
            start_rect: rect(0, 0, 0, 0),
            clock_rect: rect(0, 0, 0, 0),
            desktop_rect: rect(0, 0, 0, 0),
            timer_rect: rect(0, 0, 0, 0),
            pill_rect: rect(0, 0, 0, 0),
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
        // "Keep space for the bar" off: float over the work area instead.
        let appbar = s.bars[bi].appbar && s.cfg.keep_space;

        let mut mi: MONITORINFO = zero();
        mi.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
        if GetMonitorInfoW(hmon, &mut mi) == 0 {
            return;
        }
        let sz = s.cfg.size as f32 / 100.0;
        let bar_h = (BAR_H as f32 * sz * sc).round() as i32;
        let mon = mi.rcMonitor;
        let top_edge = s.edge == Edge::Top;

        if appbar {
            let mut abd: APPBARDATA = zero();
            abd.cbSize = std::mem::size_of::<APPBARDATA>() as u32;
            abd.hWnd = hwnd;
            abd.uCallbackMessage = WM_APPBAR;
            abd.uEdge = if top_edge { ABE_TOP } else { ABE_BOTTOM };
            abd.rc = if top_edge {
                rect(mon.left, mon.top, mon.right, mon.top + bar_h)
            } else {
                rect(mon.left, mon.bottom - bar_h, mon.right, mon.bottom)
            };
            SHAppBarMessage(ABM_QUERYPOS, &mut abd);
            abd.rc.left = mon.left;
            abd.rc.right = mon.right;
            if top_edge {
                abd.rc.bottom = abd.rc.top + bar_h;
            } else {
                abd.rc.top = abd.rc.bottom - bar_h;
            }
            SHAppBarMessage(ABM_SETPOS, &mut abd);
            let ww = abd.rc.right - abd.rc.left;
            let hh = abd.rc.bottom - abd.rc.top;
            if ww > 0 && hh > 0 {
                MoveWindow(hwnd, abd.rc.left, abd.rc.top, ww, hh, 1);
                s.bars[bi].bar_rect = abd.rc;
            }
        } else {
            // --try mode: sit next to the normal taskbar (above it, or below a top bar).
            let ww = mon.right - mon.left;
            let hh = bar_h;
            let (top, bottom) = if top_edge {
                let top = if mi.rcWork.top > mon.top && mi.rcWork.top < mon.bottom {
                    mi.rcWork.top
                } else {
                    mon.top
                };
                (top, top + bar_h)
            } else {
                let bottom = if mi.rcWork.bottom > mon.top && mi.rcWork.bottom < mon.bottom {
                    mi.rcWork.bottom
                } else {
                    mon.bottom
                };
                (bottom - bar_h, bottom)
            };
            MoveWindow(hwnd, mon.left, top, ww, hh, 1);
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
        if crate::home::visible() {
            InvalidateRect(s.popup_home, std::ptr::null(), 0);
        }
        if s.cfg.motion != MotionChoice::Off {
            sync_targets(s);
            if any_running(s) {
                kick_anim(s);
            }
        }
    }
}

/// Start or stop the auto-hide check timer to match the setting.
fn ensure_hide_timer(s: &mut AppState) {
    unsafe {
        let want = s.cfg.hide != rustbar_core::config::HideMode::Never && s.hwnd != 0;
        if want && !s.hide_timer_on {
            if SetTimer(s.hwnd, TIMER_HIDE, HIDE_MS, 0) != 0 {
                s.hide_timer_on = true;
            }
        } else if !want && s.hide_timer_on {
            KillTimer(s.hwnd, TIMER_HIDE);
            s.hide_timer_on = false;
            for b in s.bars.iter() {
                if IsWindowVisible(b.hwnd) == 0 {
                    ShowWindow(b.hwnd, SW_SHOWNOACTIVATE);
                }
            }
        }
    }
}

fn popup_open(s: &AppState) -> bool {
    unsafe {
        for h in [
            s.popup_start,
            s.popup_clock,
            s.popup_clips,
            s.popup_vol,
            s.popup_home,
            s.popup_settings,
        ] {
            if h != 0 && IsWindowVisible(h) != 0 {
                return true;
            }
        }
        false
    }
}

/// Show or hide each bar for the "hide" setting: reveal at the screen edge,
/// or only while a window reaches the bar strip.
fn hide_tick() {
    unsafe {
        let s = state();
        let mut pt: POINT = zero();
        GetCursorPos(&mut pt);
        let fg = GetForegroundWindow();
        let mut wr: RECT = zero();
        let has_fg = fg != 0 && GetWindowRect(fg, &mut wr) != 0 && fg != s.hwnd;
        let open = popup_open(s);
        for bi in 0..s.bars.len() {
            let hwnd = s.bars[bi].hwnd;
            let br = s.bars[bi].bar_rect;
            let over = inside(&rect(br.left, br.top - 2, br.right, br.bottom + 2), pt.x, pt.y);
            let touch = has_fg && wr.right > br.left && wr.left < br.right && wr.bottom >= br.top && wr.top <= br.bottom;
            let anchor_open = open && hwnd == s.hwnd;
            let show = match s.cfg.hide {
                rustbar_core::config::HideMode::Never => true,
                rustbar_core::config::HideMode::Always => over || anchor_open,
                rustbar_core::config::HideMode::Reaching => over || touch || anchor_open,
            };
            let vis = IsWindowVisible(hwnd) != 0;
            if show && !vis {
                ShowWindow(hwnd, SW_SHOWNOACTIVATE);
                UpdateWindow(hwnd);
            } else if !show && vis {
                ShowWindow(hwnd, SW_HIDE);
            }
        }
    }
}

/// Save settings and apply them to every bar at once.
pub fn on_settings_changed() {
    unsafe {
        let s = state();
        settings::save(&s.cfg);
        s.clock24 = s.cfg.use_24h();
        s.show_seconds = s.cfg.seconds;
        s.clips_enabled = s.cfg.clips;
        s.theme = resolve_theme(&s.cfg);
        s.edge = s.cfg.edge;
        s.size = s.cfg.size;
        s.motion = s.cfg.motion;
        ensure_hide_timer(s);
        let sz = s.cfg.size as f32 / 100.0;
        let alpha = glass_alpha(&s.cfg, s.theme.mode);
        for b in s.bars.iter_mut() {
            let sc = b.scale;
            for f in [b.font, b.font_small, b.font_big, b.font_pop] {
                if f != 0 {
                    DeleteObject(f);
                }
            }
            b.font = make_font(13.0 * sc * sz, FW_SEMIBOLD, "Segoe UI");
            b.font_small = make_font(11.0 * sc * sz, FW_NORMAL, "Segoe UI");
            b.font_big = make_font(17.0 * sc * sz, FW_BOLD, "Segoe UI");
            b.font_pop = make_font(15.0 * sc * sz, FW_NORMAL, "Segoe UI");
            set_window_glass(b.hwnd, KEY_COLOR, alpha);
        }
        for i in 0..s.bars.len() {
            place_bar(s, i);
        }
        invalidate_all();
        if s.popup_settings != 0 {
            InvalidateRect(s.popup_settings, std::ptr::null(), 0);
        }
    }
}

fn preset(cfg: &settings::Settings) -> (f32, f32) {
    match cfg.motion {
        MotionChoice::Calm => (CALM.0, CALM.1),
        _ => (QUICK.0, QUICK.1),
    }
}

/// Point every spring at its current goal (hover, active app, pill).
/// With motion off, every value jumps to its goal at once.
fn sync_targets(s: &mut AppState) {
    unsafe {
        let fg = GetForegroundWindow();
        let wins: Vec<HWND> = s.windows.iter().map(|w| w.hwnd).collect();
        let off = s.cfg.motion == MotionChoice::Off;
        for bi in 0..s.bars.len() {
            let hover = s.bars[bi].hover;
            let hover_id = s.bars[bi].hover_id;
            let hover_more = s.bars[bi].hover_more;
            let hover_tray = s.bars[bi].hover_tray;
            let btn_hwnds: Vec<HWND> = s
                .bars[bi]
                .buttons
                .iter()
                .map(|b| b.hwnds.first().copied().unwrap_or(0))
                .collect();
            let anims = &mut s.bars[bi].anims;
            if anims.hover_btn.len() < btn_hwnds.len() {
                anims.hover_btn.resize(btn_hwnds.len(), Spring::new(0.0, 0.0));
            }
            anims.hover_btn.truncate(btn_hwnds.len());
            for (i, h) in btn_hwnds.iter().enumerate() {
                anims.hover_btn[i].retarget(if *h == hover { 1.0 } else { 0.0 });
            }
            anims.hover_more.retarget(if hover_more { 1.0 } else { 0.0 });
            for j in 0..5 {
                anims.hover_tray[j].retarget(if hover_tray == j as i32 { 1.0 } else { 0.0 });
            }
            anims.hover_start.retarget(if hover_id == 1 { 1.0 } else { 0.0 });
            anims.hover_pill.retarget(if hover_id == 2 { 1.0 } else { 0.0 });
            anims.hover_clock.retarget(if hover_id == 3 { 1.0 } else { 0.0 });
            anims.hover_desktop.retarget(if hover_id == 4 { 1.0 } else { 0.0 });
            for w in wins.iter() {
                if let Some(e) = anims.active.iter_mut().find(|(h, _)| h == w) {
                    e.1.retarget(if *w == fg { 1.0 } else { 0.0 });
                } else {
                    anims.active.push((*w, Spring::new(0.0, if *w == fg { 1.0 } else { 0.0 })));
                }
            }
            for (h, sp) in anims.active.iter_mut() {
                if !wins.contains(h) {
                    sp.retarget(0.0);
                }
            }
            anims.active.retain(|(h, sp)| wins.contains(h) || !sp.is_rest());
            if off {
                for sp in anims.hover_btn.iter_mut() {
                    sp.settle();
                }
                anims.hover_more.settle();
                for sp in anims.hover_tray.iter_mut() {
                    sp.settle();
                }
                anims.hover_start.settle();
                anims.hover_pill.settle();
                anims.hover_clock.settle();
                anims.hover_desktop.settle();
                anims.pill_w.settle();
                for (_, sp) in anims.active.iter_mut() {
                    sp.settle();
                }
            }
        }
    }
}

fn any_running(s: &AppState) -> bool {
    s.bars.iter().any(|b| {
        let a = &b.anims;
        a.hover_btn.iter().any(|q| !q.is_rest())
            || !a.hover_more.is_rest()
            || a.hover_tray.iter().any(|q| !q.is_rest())
            || !a.hover_start.is_rest()
            || !a.hover_pill.is_rest()
            || !a.hover_clock.is_rest()
            || !a.hover_desktop.is_rest()
            || !a.pill_w.is_rest()
            || a.active.iter().any(|(_, q)| !q.is_rest())
    })
}

fn kick_anim(s: &mut AppState) {
    if s.cfg.motion == MotionChoice::Off || s.hwnd == 0 || s.anim_on {
        return;
    }
    unsafe {
        s.last_anim = GetTickCount64();
        if SetTimer(s.hwnd, TIMER_ANIM, ANIM_MS, 0) != 0 {
            s.anim_on = true;
        }
    }
}

/// One frame of the bar animation timer. Stops itself when all springs rest.
fn step_anim(hwnd: HWND) {
    unsafe {
        let s = state();
        let now = GetTickCount64();
        let dt = ((now.saturating_sub(s.last_anim)) as f32 / 1000.0).clamp(0.001, 0.05);
        s.last_anim = now;
        sync_targets(s);
        let (k, c) = preset(&s.cfg);
        let mut any = false;
        for b in s.bars.iter_mut() {
            let a = &mut b.anims;
            let mut go = |sp: &mut Spring| {
                sp.stiffness = k;
                sp.damping = c;
                sp.step(dt);
                if !sp.is_rest() {
                    any = true;
                }
            };
            for sp in a.hover_btn.iter_mut() {
                go(sp);
            }
            go(&mut a.hover_more);
            for sp in a.hover_tray.iter_mut() {
                go(sp);
            }
            go(&mut a.hover_start);
            go(&mut a.hover_pill);
            go(&mut a.hover_clock);
            go(&mut a.hover_desktop);
            go(&mut a.pill_w);
            for (_, sp) in a.active.iter_mut() {
                go(sp);
            }
        }
        invalidate_all();
        if !any {
            KillTimer(hwnd, TIMER_ANIM);
            let s = state();
            s.anim_on = false;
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
    // Clear the gaps to the key colour first, so nothing full-width is painted.
    g.fill_round(rect(0, 0, ww, hh), 0, KEY_COLOR);
    let sc = s.bars[bi].scale;
    let font = s.bars[bi].font;
    let font_small = s.bars[bi].font_small;
    let font_big = s.bars[bi].font_big;
    let font_pop = s.bars[bi].font_pop;
    let px = |v: f32| -> i32 { (v * sc).round() as i32 };
    // Copy the animated levels for this frame (0..1 each).
    let hover_start = s.bars[bi].anims.hover_start.pos.clamp(0.0, 1.0);
    let hover_pill = s.bars[bi].anims.hover_pill.pos.clamp(0.0, 1.0);
    let hover_clock = s.bars[bi].anims.hover_clock.pos.clamp(0.0, 1.1);
    let hover_desktop = s.bars[bi].anims.hover_desktop.pos.clamp(0.0, 1.0);
    let hover_more_v = s.bars[bi].anims.hover_more.pos.clamp(0.0, 1.0);
    let mut hover_tray_v = [0.0f32; 5];
    for j in 0..5 {
        hover_tray_v[j] = s.bars[bi].anims.hover_tray[j].pos.clamp(0.0, 1.0);
    }
    let hover_btn_v: Vec<f32> = s.bars[bi].anims.hover_btn.iter().map(|q| q.pos.clamp(0.0, 1.0)).collect();
    let active_v: Vec<(HWND, f32)> = s.bars[bi]
        .anims
        .active
        .iter()
        .map(|(h, q)| (*h, q.pos.clamp(0.0, 1.0)))
        .collect();
    let lev = |h: HWND| -> f32 {
        active_v.iter().find(|(x, _)| *x == h).map(|(_, v)| *v).unwrap_or(0.0)
    };
    let uname = user_name(s);
    let motion_off = s.cfg.motion == MotionChoice::Off;

    // Glass colours for this frame, from the theme tokens and the glass settings.
    let thm = s.theme;
    let glass = GlassStyle::from_theme(&thm);
    let border_off = s.cfg.border == BorderChoice::Off;
    let tint = s.cfg.tint.min(100) as f32 / 100.0;
    let edge_k = s.cfg.shadows.min(100) as f32 / 100.0;
    // Body gradient: a light glass top that deepens towards the bottom.
    let c_body_top = glass.fill.mix(thm.rim, 0.085).mix(thm.accent, 0.20 * tint).to_colorref();
    let c_body_bot = glass.fill.mix(thm.page, 0.40).mix(thm.accent, 0.15 * tint).to_colorref();
    let c_fill = c_body_top;
    let c_edge = glass.fill.mix(thm.line, 0.70 * edge_k).mix(thm.rim, 0.10 * edge_k).to_colorref();
    let c_rim_hi = match s.cfg.border {
        BorderChoice::Off => c_body_top,
        BorderChoice::Clearer => thm.rim.mix(thm.accent, 0.40).mix(thm.ink, 0.15).to_colorref(),
        BorderChoice::Normal => thm.rim.mix(thm.accent, 0.22).to_colorref(),
    };
    let c_surface = thm.quiet.to_colorref();
    let c_accent = thm.accent.to_colorref();
    let c_line = thm.line.to_colorref();
    let c_text = thm.ink.to_colorref();
    let c_dim = thm.dim.to_colorref();
    let c_active = thm.press.to_colorref();
    let c_hover = thm.quiet.mix(thm.ink, 0.08).to_colorref();
    let c_warn = thm.accent.to_colorref();
    let c_track = thm.dot.to_colorref();
    let c_soft_accent = thm.accent.mix(thm.card, 0.72).to_colorref();
    let center = DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX;

    // Floating glass islands: one capsule per group, with the desktop showing
    // between them (the window region is the union of these rounded rects).
    let edge_gap = s.cfg.bar_gap.min(14) as f32;
    let top = px(edge_gap);
    let bot = hh - px(edge_gap);
    let ih = (bot - top).max(px(24.0));
    let mid = (top + bot) / 2;
    let gap = px(8.0);
    let margin = px(12.0);
    let corner = s.cfg.corners.min(100) as f32 / 100.0;
    let isl_rad = ((px(16.0) as f32 * corner).round() as i32).max(px(4.0));
    let desk_rad = ((px(14.0) as f32 * corner).round() as i32).max(px(4.0));
    let mut regions: Vec<(RECT, i32)> = Vec::new();
    let island = |r: RECT, rad: i32| {
        let rad = rad.max(px(4.0));
        // 1px rim, then a rounded body with a smooth top-to-bottom gradient, then
        // a thin light line on top: clean glass without a hard band.
        if !border_off {
            g.fill_round(r, rad, c_edge);
        }
        let inset = if border_off { 0 } else { 1 };
        let inner = rect(r.left + inset, r.top + inset, r.right - inset, r.bottom - inset);
        let ir = (rad - inset).max(1);
        g.fill_round_grad(inner, ir, c_body_top, c_body_bot);
        if !border_off && inner.right - inner.left > px(20.0) && inner.bottom - inner.top > px(10.0) {
            let ins = (ir * 60 / 100).max(2);
            g.fill_round(
                rect(inner.left + ins, inner.top, inner.right - ins, inner.top + 1),
                1,
                c_rim_hi,
            );
        }
    };
    // Soft highlight that fades in when the pointer is over an island.
    let hover_fill = |r: RECT, rad: i32, lvl: f32| {
        if lvl > 0.01 {
            let inset = if border_off { 1 } else { 2 };
            g.fill_round(
                rect(r.left + inset, r.top + inset, r.right - inset, r.bottom - inset),
                (rad - 2 * inset).max(1),
                mixref(c_body_top, c_body_bot, 0.35 + 0.35 * lvl),
            );
            g.fill_round(
                rect(r.left + inset, r.top + inset, r.right - inset, r.bottom - inset),
                (rad - 2 * inset).max(1),
                mixref(c_body_top, c_hover, 0.55 * lvl),
            );
        }
    };
    // Full-width strip option: one glass capsule behind everything.
    if s.cfg.strip {
        let full = rect(margin, top, ww - margin, bot);
        island(full, isl_rad);
        regions.push((full, isl_rad));
    }

    // ---- Centre live pill: timer, else greeting or app name, else an accent dot.
    // Find its rect first, so the islands on both sides never cover it.
    let tick_now = unsafe { GetTickCount64() };
    let timer_on = s.timer_end != 0 || tick_now < s.timer_done_until;
    let done = s.timer_end == 0;
    let hello = home_text::greeting_line(&uname, now_local().wHour);
    // While the pointer is on an app icon, the pill shows that app name.
    let hovered_name: Option<String> = if s.cfg.show_names && s.bars[bi].hover != 0 {
        s.bars[bi]
            .buttons
            .iter()
            .find(|b| b.hwnds.first().copied() == Some(s.bars[bi].hover))
            .map(|b| b.title.clone())
    } else {
        None
    };
    let show_hello = !timer_on && s.cfg.greeting;
    let show_text = !timer_on && (show_hello || hovered_name.is_some());
    let pill_text = match &hovered_name {
        Some(t) if !timer_on => t.clone(),
        _ => hello.clone(),
    };
    let hello_w = if show_text { g.text_width(&pill_text, font_pop) } else { 0 };
    let target_w = if timer_on {
        px(92.0)
    } else if show_text {
        (px(18.0) + px(10.0) + hello_w + px(20.0)).max(px(46.0))
    } else {
        px(46.0)
    };
    let anims = &mut s.bars[bi].anims;
    anims.pill_w.retarget(target_w as f32);
    if !anims.pill_ready || motion_off {
        anims.pill_w.settle();
        anims.pill_ready = true;
    }
    let pill_w = anims.pill_w.pos.round() as i32;
    let pill_h = px(34.0).min(ih - px(2.0)).max(px(20.0));
    let cx = ww / 2;
    let pill = rect(cx - pill_w / 2, mid - pill_h / 2, cx + pill_w / 2, mid + pill_h / 2);
    let pill_rad = pill_h / 2;
    let mut timer_rect = rect(0, 0, 0, 0);

    // ---- Right islands, right to left: show desktop, clock, tray, stats ----
    let dw = ih.max(px(42.0));
    let desktop_rect = rect(ww - margin - dw, mid - dw / 2, ww - margin, mid + dw / 2);
    island(desktop_rect, desk_rad);
    hover_fill(desktop_rect, desk_rad, hover_desktop);
    let gs = px(13.0);
    let gx = desktop_rect.left + (dw - gs) / 2;
    let gy = mid - gs / 2;
    let t = (2.0 * sc).round().max(1.0) as i32;
    g.fill_round(rect(gx, gy, gx + gs, gy + t), px(1.0), c_accent);
    g.fill_round(rect(gx, gy + gs - t, gx + gs, gy + gs), px(1.0), c_accent);
    g.fill_round(rect(gx, gy, gx + t, gy + gs), px(1.0), c_accent);
    g.fill_round(rect(gx + gs - t, gy, gx + gs, gy + gs), px(1.0), c_accent);
    regions.push((desktop_rect, desk_rad));

    let now = now_local();
    let time_s = fmt_clock(now.wHour, now.wMinute, now.wSecond, s.clock24, s.show_seconds);
    let cw = px(if s.show_seconds {
        150.0
    } else if s.clock24 {
        104.0
    } else {
        118.0
    });
    let clock_rect = rect(desktop_rect.left - gap - cw, top, desktop_rect.left - gap, bot);
    island(clock_rect, isl_rad);
    hover_fill(clock_rect, isl_rad, hover_clock);
    let date_s = format!(
        "{} {} {}",
        now.wDay,
        MONTHS_SHORT[(now.wMonth as usize).saturating_sub(1).min(11)],
        now.wYear
    );
    g.text(
        &time_s,
        rect(clock_rect.left, mid - px(19.0), clock_rect.right, mid + px(1.0)),
        font_big,
        c_text,
        center,
    );
    g.text(
        &date_s,
        rect(clock_rect.left, mid + px(1.0), clock_rect.right, mid + px(17.0)),
        font_small,
        c_dim,
        center,
    );
    regions.push((clock_rect, isl_rad));

    // ---- Tray island: media keys, volume, clipboard ----
    let sw = px(26.0);
    let vol_w = px(72.0);
    let clip_w = px(42.0);
    let mut prev_rect = rect(0, 0, 0, 0);
    let mut play_rect = rect(0, 0, 0, 0);
    let mut next_rect = rect(0, 0, 0, 0);
    let mut vol_rect = rect(0, 0, 0, 0);
    let mut clip_rect = rect(0, 0, 0, 0);
    let mut right_x = clock_rect.left - gap;
    if s.cfg.tray {
        let tray_w = sw * 3 + vol_w + clip_w + px(10.0);
        let tray_rect = rect(right_x - tray_w, top, right_x, bot);
        island(tray_rect, isl_rad);
        let mut tx = tray_rect.left + px(5.0);
        prev_rect = rect(tx, tray_rect.top, tx + sw, tray_rect.bottom);
        tx += sw;
        play_rect = rect(tx, tray_rect.top, tx + sw, tray_rect.bottom);
        tx += sw;
        next_rect = rect(tx, tray_rect.top, tx + sw, tray_rect.bottom);
        tx += sw;
        vol_rect = rect(tx, tray_rect.top, tx + sw.max(vol_w), tray_rect.bottom);
        tx += vol_w;
        clip_rect = rect(tx, tray_rect.top, tx + clip_w, tray_rect.bottom);
        for (i, r) in [
            (0, prev_rect),
            (1, play_rect),
            (2, next_rect),
            (3, vol_rect),
            (4, clip_rect),
        ] {
            if hover_tray_v[i] > 0.01 {
                g.fill_round(r, px(9.0), mixref(c_fill, c_active, hover_tray_v[i]));
            }
        }
        g.text("|<", prev_rect, font_small, c_accent, center);
        g.text(">", play_rect, font_small, c_accent, center);
        g.text(">|", next_rect, font_small, c_accent, center);
        let vol_label = if s.muted {
            "VOL OFF".to_string()
        } else {
            format!("VOL {}%", s.volume)
        };
        g.text(
            &vol_label,
            vol_rect,
            font_small,
            if s.muted { c_warn } else { c_text },
            center,
        );
        g.text("CLIP", clip_rect, font_small, c_accent, center);
        regions.push((tray_rect, isl_rad));
        right_x = tray_rect.left - gap;
    }

    // ---- Stats island: CPU / RAM / battery ----
    let has_bat = s.battery.is_some();
    let stats_w = px(if has_bat { 214.0 } else { 132.0 });
    let stats_rect = rect(right_x - stats_w, top, right_x, bot);
    let show_stats = s.cfg.stats
        && stats_rect.left - gap > margin + px(170.0)
        && stats_rect.left >= pill.right + gap;
    if show_stats {
        island(stats_rect, isl_rad);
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
        g.text(&stats, stats_rect, font_small, c_dim, center);
        regions.push((stats_rect, isl_rad));
        right_x = stats_rect.left;
    }
    let right_limit = right_x;

    // ---- Centre live pill: draw it on top of the islands ----
    if timer_on {
        g.fill_round(pill, pill_rad, if done { c_accent } else { c_soft_accent });
        if hover_pill > 0.01 && !done {
            g.fill_round(
                rect(pill.left + 1, pill.top + 1, pill.right - 1, pill.bottom - 1),
                (pill_rad - 2).max(1),
                mixref(c_soft_accent, c_accent, 0.22 * hover_pill),
            );
        }
        let label = if !done {
            let ms = s.timer_end.saturating_sub(tick_now);
            fmt_mmss((ms + 999) / 1000)
        } else {
            "Done".to_string()
        };
        g.text(
            &label,
            pill,
            font,
            if done { thm.on_accent.to_colorref() } else { c_accent },
            center,
        );
        timer_rect = pill;
    } else {
        island(pill, pill_rad);
        hover_fill(pill, pill_rad, hover_pill);
        if show_text && pill_w > px(60.0) {
            let dot = px(4.0);
            let dx = pill.left + px(18.0);
            g.fill_round(rect(dx - dot, mid - dot, dx + dot, mid + dot), dot, c_accent);
            let tr = rect(dx + px(10.0), pill.top, pill.right - px(12.0), pill.bottom);
            g.text(
                &pill_text,
                tr,
                font_pop,
                c_text,
                DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX,
            );
        } else {
            g.fill_round(
                rect(cx - px(3.0), mid - px(3.0), cx + px(3.0), mid + px(3.0)),
                px(3.0),
                c_accent,
            );
        }
    }
    regions.push((pill, pill_rad));

    // ---- Left island: Start and one icon per open app ----
    let start_sz = px(34.0).min(ih - px(2.0)).max(px(20.0));
    let start_rect = rect(
        margin + px(6.0),
        mid - start_sz / 2,
        margin + px(6.0) + start_sz,
        mid - start_sz / 2 + start_sz,
    );
    let dvx = start_rect.right + px(8.0);
    let x0 = dvx + px(1.0) + px(8.0);
    // Stop before the centre pill: app icons never cover the live pill.
    let max_right = (right_limit - gap).min(pill.left - gap) - px(6.0);
    let bgap = px(4.0);
    let bw = px(40.0);
    let bh = px(34.0).min(ih - px(2.0)).max(px(20.0));
    let mw = px(40.0);

    let groups = bar_groups(s, bi);
    let mut buttons: Vec<Btn> = Vec::new();
    let mut more_rect = rect(0, 0, 0, 0);
    let mut more_from = groups.len();
    let mut shown = 0usize;
    let mut has_more = false;
    let mut empty_text = "";
    let mut text_w = 0;
    if groups.is_empty() {
        empty_text = "No open windows";
        text_w = g.text_width(empty_text, font_small);
    } else {
        let all_need = groups.len() as i32 * bw + (groups.len() as i32 - 1).max(0) * bgap;
        let avail = max_right - x0;
        if all_need <= avail {
            shown = groups.len();
        } else {
            has_more = true;
            let mut x = x0;
            while shown < groups.len() && x + bw + bgap + mw <= max_right {
                shown += 1;
                x += bw + bgap;
            }
        }
    }
    let content_right = if !groups.is_empty() {
        let base = x0 + shown as i32 * (bw + bgap);
        if has_more {
            base + mw
        } else if shown > 0 {
            base - bgap
        } else {
            x0 + mw
        }
    } else {
        x0 + text_w + px(4.0)
    };
    let left_island = rect(margin, top, content_right + px(6.0), bot);
    island(left_island, isl_rad);
    regions.push((left_island, isl_rad));

    // Start glyph.
    g.fill_round(start_rect, px(10.0), mixref(c_surface, c_hover, hover_start));
    let q = px(7.0);
    let sgap = px(3.0);
    let total = q * 2 + sgap;
    let ox = start_rect.left + (start_sz - total) / 2;
    let oy = start_rect.top + (start_sz - total) / 2;
    for i in 0..4 {
        let qx = ox + (i % 2) * (q + sgap);
        let qy = oy + (i / 2) * (q + sgap);
        g.fill_round(rect(qx, qy, qx + q, qy + q), px(2.0), c_accent);
    }
    g.fill_round(rect(dvx, mid - px(10.0), dvx + px(1.0), mid + px(10.0)), px(1.0), c_line);

    if groups.is_empty() {
        g.text(
            empty_text,
            rect(x0, top, x0 + text_w + px(4.0), bot),
            font_small,
            c_dim,
            DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
        );
    } else {
        let mut x = x0;
        let fg = unsafe { GetForegroundWindow() };
        for i in 0..shown {
            let grp = &groups[i];
            let r = rect(x, mid - bh / 2, x + bw, mid - bh / 2 + bh);
            buttons.push(Btn {
                rect: r,
                hwnds: grp.iter().map(|w| w.hwnd).collect(),
                title: grp[0].title.clone(),
            });
            let hov = hover_btn_v.get(i).copied().unwrap_or(0.0).clamp(0.0, 1.0);
            // Active level springs to 1 while any window of the group is in front.
            let mut act = 0.0f32;
            for w in grp.iter() {
                let l = if fg == w.hwnd && lev(w.hwnd) < 0.01 { 1.0 } else { lev(w.hwnd) };
                if l > act {
                    act = l;
                }
            }
            let act = act.clamp(0.0, 1.0);
            if hov > 0.01 || act > 0.01 {
                let base = mixref(c_body_top, c_hover, hov);
                g.fill_round(r, px(11.0), mixref(base, c_active, act * 0.85));
            }
            // Active underline grows from the centre (spring driven).
            if act > 0.02 {
                let bcx = (r.left + r.right) / 2;
                let uy = r.bottom - px(3.0);
                let half = (px(8.0) as f32 * act).round() as i32;
                if half > 0 {
                    g.fill_round(rect(bcx - half, uy, bcx + half, uy + px(3.0)), px(2.0), c_accent);
                }
            }
            // Icon: grows 2 px while pointed at. The button shows the icon only.
            let isz = px(22.0) + (px(2.0) as f32 * hov).round() as i32;
            let lift = (px(1.0) as f32 * act).round() as i32 - (px(1.0) as f32 * hov).round() as i32;
            let iy = mid - px(1.0) - isz / 2 + lift;
            let ix = r.left + (bw - isz) / 2;
            if grp[0].icon != 0 {
                g.icon(grp[0].icon, ix, iy, isz);
            } else {
                let dol = px(8.0);
                let dy = mid - px(1.0);
                g.fill_round(
                    rect(r.left + (bw - dol) / 2, dy - dol / 2, r.left + (bw + dol) / 2, dy + dol / 2),
                    px(3.0),
                    c_track,
                );
            }
            // Count badge when one icon stands for several windows.
            if grp.len() > 1 && s.cfg.badges {
                let bd = px(14.0);
                let br = rect(r.right - bd - px(1.0), r.bottom - bd - px(6.0), r.right - px(1.0), r.bottom - px(6.0));
                g.fill_round(br, bd / 2, c_accent);
                g.text(
                    &format!("{}", grp.len()),
                    br,
                    font_small,
                    thm.on_accent.to_colorref(),
                    center,
                );
            }
            x += bw + bgap;
        }
        if has_more {
            more_from = shown;
            let r = rect(x, mid - bh / 2, x + mw, mid - bh / 2 + bh);
            more_rect = r;
            g.fill_round(r, px(11.0), mixref(c_body_top, c_hover, hover_more_v));
            let label = format!("+{}", groups.len() - shown);
            g.text(&label, r, font_small, c_accent, center);
        }
    }

    end_buffer(buf);
    set_window_round_regions(hwnd, &regions);

    // Let the animation timer run while anything still moves.
    if !motion_off {
        let s2 = state();
        sync_targets(s2);
        if any_running(s2) {
            kick_anim(s2);
        }
    }
    let s = state();

    // Write back the hit areas for this bar.
    let b = &mut s.bars[bi];
    b.start_rect = start_rect;
    b.clock_rect = clock_rect;
    b.desktop_rect = desktop_rect;
    b.timer_rect = timer_rect;
    b.pill_rect = pill;
    b.buttons = buttons;
    b.more_rect = more_rect;
    b.more_from = more_from;
    b.prev_rect = prev_rect;
    b.play_rect = play_rect;
    b.next_rect = next_rect;
    b.vol_rect = vol_rect;
    b.clip_rect = clip_rect;
}

/// The app groups a bar shows, in order: one group per app (or per window
/// with the "an icon each" choice), filtered by the open-apps setting.
fn bar_groups(s: &AppState, bi: usize) -> Vec<Vec<AppWindow>> {
    if bi >= s.bars.len() {
        return Vec::new();
    }
    let mon = s.bars[bi].monitor;
    let is_main = bi == 0;
    let main_mon = s.bars.first().map(|b| b.monitor).unwrap_or(mon);
    let mode = s.cfg.open_apps;
    let all: Vec<AppWindow> = s
        .windows
        .iter()
        .filter(|w| match mode {
            OpenApps::EveryApp => true,
            OpenApps::OnlyOwn => w.monitor == mon,
            OpenApps::AllOnMain => is_main && w.monitor == main_mon,
        })
        .cloned()
        .collect();
    let keys: Vec<String> = all.iter().map(|w| w.app_key.clone()).collect();
    let separate = s.cfg.multi_window == MultiWindow::IconEach;
    let idx = rustbar_core::appgroup::group_indices(&keys, separate);
    idx.iter()
        .map(|g| g.iter().map(|&i| all[i].clone()).collect())
        .collect()
}

/// Click on an app button. One window: open it, or minimize it when it is in
/// front. Several windows: go to the next window after the one in front.
fn activate_group(grp: &[AppWindow]) {
    unsafe {
        if grp.is_empty() {
            return;
        }
        if grp.len() == 1 {
            let h = grp[0].hwnd;
            if GetForegroundWindow() == h {
                ShowWindowAsync(h, SW_MINIMIZE);
            } else {
                apps::activate(h);
            }
            return;
        }
        let fg = GetForegroundWindow();
        let front = grp.iter().position(|w| w.hwnd == fg);
        let next = rustbar_core::appgroup::next_window(grp.len(), front);
        apps::activate(grp[next].hwnd);
    }
}

/// Popup list of the windows of one app (the "show all" choice).
fn open_group_menu(hwnd: HWND, grp: &[AppWindow]) {
    unsafe {
        if grp.is_empty() {
            return;
        }
        let hmenu = CreatePopupMenu();
        if hmenu == 0 {
            return;
        }
        for (i, win) in grp.iter().enumerate().take(60) {
            let t = w(&win.title);
            AppendMenuW(hmenu, MF_STRING, i + 1, t.as_ptr());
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
            if let Some(win) = grp.get(cmd as usize - 1) {
                apps::activate(win.hwnd);
            }
        }
    }
}

// Popup list of the app groups that do not fit on this bar.
fn open_more(hwnd: HWND, bi: usize) {
    unsafe {
        let s = state();
        if bi >= s.bars.len() {
            return;
        }
        let from = s.bars[bi].more_from;
        let groups = bar_groups(s, bi);
        if from >= groups.len() {
            return;
        }
        let hmenu = CreatePopupMenu();
        if hmenu == 0 {
            return;
        }
        let mut n: usize = 0;
        for grp in groups.iter().skip(from) {
            if n >= 60 {
                break;
            }
            let label = if grp.len() > 1 {
                format!("{} (+{})", grp[0].title, grp.len() - 1)
            } else {
                grp[0].title.clone()
            };
            let t = w(&label);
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
            if let Some(grp) = groups.get(idx) {
                activate_group(grp);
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
            if wp == TIMER_ANIM {
                step_anim(hwnd);
            } else if wp == TIMER_HIDE {
                hide_tick();
            } else {
                tick(hwnd);
            }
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
            let (hit_start, hit_pill, hit_clock, hit_more, hit_desktop, btn, tray_hit) = {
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
                    inside(&b.pill_rect, x, y),
                    inside(&b.clock_rect, x, y),
                    inside(&b.more_rect, x, y),
                    inside(&b.desktop_rect, x, y),
                    b.button_at(x, y),
                    tray,
                )
            };
            set_anchor(s, bi);
            if hit_start {
                popups::toggle_start();
            } else if hit_pill {
                crate::home::toggle_home();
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
            } else if let Some(idx) = btn {
                let hwnds: Vec<HWND> = state().bars[bi]
                    .buttons
                    .get(idx)
                    .map(|q| q.hwnds.clone())
                    .unwrap_or_default();
                let wins: Vec<AppWindow> = hwnds
                    .iter()
                    .filter_map(|h| state().windows.iter().find(|w| w.hwnd == *h).cloned())
                    .collect();
                if wins.len() > 1 && state().cfg.multi_window == MultiWindow::ShowAll {
                    open_group_menu(hwnd, &wins);
                } else {
                    activate_group(&wins);
                }
            }
            0
        }
        WM_MBUTTONDOWN => {
            let (x, y) = mouse_pos(lp);
            let s = state();
            if s.cfg.middle_close {
                if let Some(bi) = bar_index(hwnd) {
                    if let Some(idx) = s.bars[bi].button_at(x, y) {
                        let hwnds = s.bars[bi].buttons[idx].hwnds.clone();
                        for h in hwnds {
                            PostMessageW(h, WM_CLOSE, 0, 0);
                        }
                    }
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
            if let Some(idx) = target {
                let hwnds: Vec<HWND> = state().bars[bi]
                    .buttons
                    .get(idx)
                    .map(|q| q.hwnds.clone())
                    .unwrap_or_default();
                let wins: Vec<AppWindow> = state()
                    .windows
                    .iter()
                    .filter(|w| hwnds.contains(&w.hwnd))
                    .cloned()
                    .collect();
                let hmenu = CreatePopupMenu();
                if hmenu != 0 && !wins.is_empty() {
                    if wins.len() == 1 {
                        let a = w("Bring to front");
                        let b = w("Minimize");
                        let c = w("Close window");
                        AppendMenuW(hmenu, MF_STRING, 1, a.as_ptr());
                        AppendMenuW(hmenu, MF_STRING, 2, b.as_ptr());
                        AppendMenuW(hmenu, MF_STRING, 3, c.as_ptr());
                    } else {
                        for (i, win) in wins.iter().enumerate().take(30) {
                            let t = w(&win.title);
                            AppendMenuW(hmenu, MF_STRING, i + 1, t.as_ptr());
                        }
                        AppendMenuW(hmenu, MF_SEPARATOR, 0, std::ptr::null());
                        let m = w("Minimize all windows");
                        let c = w("Close all windows");
                        AppendMenuW(hmenu, MF_STRING, 100, m.as_ptr());
                        AppendMenuW(hmenu, MF_STRING, 101, c.as_ptr());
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
                    if wins.len() == 1 {
                        match cmd {
                            1 => apps::activate(wins[0].hwnd),
                            2 => {
                                ShowWindowAsync(wins[0].hwnd, SW_MINIMIZE);
                            }
                            3 => {
                                PostMessageW(wins[0].hwnd, WM_CLOSE, 0, 0);
                            }
                            _ => {}
                        }
                    } else {
                        match cmd {
                            1..=99 => {
                                if let Some(win) = wins.get(cmd as usize - 1) {
                                    apps::activate(win.hwnd);
                                }
                            }
                            100 => {
                                for win in wins.iter() {
                                    ShowWindowAsync(win.hwnd, SW_MINIMIZE);
                                }
                            }
                            101 => {
                                for win in wins.iter() {
                                    PostMessageW(win.hwnd, WM_CLOSE, 0, 0);
                                }
                            }
                            _ => {}
                        }
                    }
                }
            } else {
                // Right-click on empty bar: settings and quit.
                let hmenu = CreatePopupMenu();
                if hmenu != 0 {
                    let a = w("Settings...");
                    let b = w("Quit Rust Bar");
                    AppendMenuW(hmenu, MF_STRING, 1, a.as_ptr());
                    AppendMenuW(hmenu, MF_STRING, 2, b.as_ptr());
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
                    if cmd == 1 {
                        crate::settings_ui::open();
                    } else if cmd == 2 {
                        PostMessageW(hwnd, WM_CLOSE, 0, 0);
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
            let (target, over_more, tray, hid) = {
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
                let hid = if inside(&b.start_rect, x, y) {
                    1
                } else if inside(&b.pill_rect, x, y) {
                    2
                } else if inside(&b.clock_rect, x, y) {
                    3
                } else if inside(&b.desktop_rect, x, y) {
                    4
                } else {
                    0
                };
                let target = b
                    .button_at(x, y)
                    .and_then(|i| b.buttons.get(i))
                    .and_then(|q| q.hwnds.first().copied())
                    .unwrap_or(0);
                (target, inside(&b.more_rect, x, y), tray, hid)
            };
            let changed = {
                let b = &mut s.bars[bi];
                let c = b.hover != target
                    || b.hover_more != over_more
                    || b.hover_tray != tray
                    || b.hover_id != hid;
                b.hover = target;
                b.hover_more = over_more;
                b.hover_tray = tray;
                b.hover_id = hid;
                c
            };
            if changed {
                sync_targets(s);
                kick_anim(s);
                InvalidateRect(hwnd, std::ptr::null(), 0);
            }
            0
        }
        WM_MOUSEWHEEL => {
            let s = state();
            let delta = ((wp >> 16) & 0xFFFF) as u16 as i16;
            if delta == 0 {
                return 0;
            }
            let step = if delta > 0 { 1 } else { -1 };
            match s.cfg.scroll_over {
                ScrollOver::Windows => {
                    // The app icon under the pointer: go to its next or previous window.
                    let mut target: Option<Vec<HWND>> = None;
                    for b in s.bars.iter() {
                        if b.hover != 0 {
                            if let Some(q) = b
                                .buttons
                                .iter()
                                .find(|q| q.hwnds.first().copied() == Some(b.hover))
                            {
                                target = Some(q.hwnds.clone());
                            }
                        }
                    }
                    if let Some(hs) = target {
                        let wins: Vec<AppWindow> = s
                            .windows
                            .iter()
                            .filter(|w| hs.contains(&w.hwnd))
                            .cloned()
                            .collect();
                        if wins.len() > 1 {
                            let fg = GetForegroundWindow();
                            let front = wins.iter().position(|w| w.hwnd == fg);
                            let n = wins.len() as i32;
                            let idx = match front {
                                Some(i) => (((i as i32 + step) % n + n) % n) as usize,
                                None => {
                                    if step > 0 {
                                        0
                                    } else {
                                        wins.len() - 1
                                    }
                                }
                            };
                            apps::activate(wins[idx].hwnd);
                        } else if let Some(win) = wins.first() {
                            apps::activate(win.hwnd);
                        }
                    }
                }
                ScrollOver::Volume => {
                    let cur = s.volume as i32;
                    let v = (cur + step * 2).clamp(0, 100) as u32;
                    audio::set_volume(v);
                    s.volume = v;
                    if v > 0 {
                        s.muted = false;
                    }
                    invalidate_all();
                }
                ScrollOver::Off => {}
            }
            0
        }
        WM_CLIPBOARDUPDATE => {
            let s = state();
            if s.clips_enabled {
                if let Some(t) = clips::read_text() {
                    // Keep keys, tokens and private keys out of the history.
                    if !t.trim().is_empty() && !rustbar_core::secrets::looks_secret(&t) {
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
            if s.popup_home != 0 {
                DestroyWindow(s.popup_home);
                s.popup_home = 0;
            }
            if s.popup_settings != 0 {
                DestroyWindow(s.popup_settings);
                s.popup_settings = 0;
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
