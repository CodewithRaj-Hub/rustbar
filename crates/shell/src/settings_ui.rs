//! Settings window: a left list of pages and rows of controls that edit
//! `settings.ini` at once. Opened from the bar menu (right-click the bar).
//! All text and layout are our own.

use crate::bar::{on_settings_changed, state};
use rustbar_core::config::{AccentChoice, ClockMode, Edge, FirstDay, HideMode, MotionChoice, ThemeChoice};
use rustbar_platform::ffi::*;
use rustbar_platform::util::*;
use std::ffi::c_void;

pub const SET_W: f32 = 920.0;
pub const SET_H: f32 = 610.0;

/// One setting edited by a row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Field {
    Language,
    Name,
    Size,
    Clock,
    FirstDay,
    Theme,
    Accent,
    Motion,
    Edge,
    Hide,
    Strip,
    Stats,
    Tray,
    Greeting,
    Seconds,
    Clips,
}

#[derive(Clone, Copy, Debug)]
pub enum Hit {
    Nav(usize),
    Toggle(Field),
    Seg(Field, usize),
    Slider(Field, i32, i32),
    Text(Field),
}

#[derive(Clone, Copy)]
pub struct HitRect {
    pub rect: RECT,
    pub hit: Hit,
}

#[derive(Clone, Copy)]
pub struct RowDef {
    pub title: &'static str,
    pub sub: &'static str,
    pub field: Option<Field>,
    pub value: &'static str,
}

const fn row(title: &'static str, sub: &'static str, field: Field) -> RowDef {
    RowDef { title, sub, field: Some(field), value: "" }
}

const fn info(title: &'static str, value: &'static str) -> RowDef {
    RowDef { title, sub: "", field: None, value }
}

const PAGES: [(&str, &[RowDef]); 10] = [
    (
        "General",
        &[
            row("Language", "Interface language", Field::Language),
            row("What to call you", "Shown in the greeting on the pill", Field::Name),
            row("Size", "Bar size, 70% to 150%", Field::Size),
            row("Clock", "Clock format", Field::Clock),
            row("First day of the week", "For calendars", Field::FirstDay),
        ],
    ),
    (
        "Appearance",
        &[
            row("Theme", "Auto, dark or light", Field::Theme),
            row("Accent colour", "Colour of the highlights", Field::Accent),
            row("Motion", "Full has a small bounce. Calm has no bounce. Off skips animation.", Field::Motion),
        ],
    ),
    (
        "Bar",
        &[
            row("Edge", "Where the bar sits on the screen", Field::Edge),
            row("Hide by itself", "Never, always, or only when a window reaches the bar", Field::Hide),
            row("Full-width strip", "One glass strip behind the islands", Field::Strip),
        ],
    ),
    (
        "Islands",
        &[
            row("Stats island", "CPU, RAM and battery on the right", Field::Stats),
            row("Tray island", "Media keys, volume and clipboard buttons", Field::Tray),
            row("Clock seconds", "Show seconds in the clock", Field::Seconds),
        ],
    ),
    (
        "Home panel",
        &[
            row("Live pill greeting", "Show \"Good morning, name\" on the centre pill when nothing else is active", Field::Greeting),
            info("Open", "Click the centre pill"),
            info("Tabs", "To-do, Calendar, Timer, Stash"),
            info("Saved in", "LOCALAPPDATA\\Rust Bar"),
        ],
    ),
    (
        "Start and search",
        &[
            info("Open", "Click the four dots on the left island"),
            info("Commands", "timer 10, sum 2+2, today + 90"),
            info("History", "habits.txt, kept on this PC"),
        ],
    ),
    (
        "Clipboard",
        &[
            row("Clipboard history", "Keep copied text for the CLIP button", Field::Clips),
            info("Secrets", "Keys, tokens and private keys are skipped"),
            info("Stay local", "Nothing is sent anywhere"),
        ],
    ),
    (
        "Shortcuts",
        &[
            info("Clipboard history", "Ctrl+Alt+V"),
            info("Home panel", "Click the centre pill"),
            info("Bar menu", "Right-click the bar, then Settings or Quit"),
            info("Window buttons", "Left click opens, right click for more"),
        ],
    ),
    (
        "Privacy",
        &[
            info("Network", "No network code at all"),
            info("Account", "None. No telemetry"),
            info("Data", "Only in LOCALAPPDATA\\Rust Bar"),
        ],
    ),
    (
        "About",
        &[
            info("Version", env!("CARGO_PKG_VERSION")),
            info("Licence", "MIT"),
            info("Style", "Local-only taskbar for Windows 11"),
        ],
    ),
];

fn seg_opts(f: Field) -> &'static [&'static str] {
    match f {
        Field::Language => &["Auto", "English", "Deutsch", "日本語"],
        Field::Clock => &["Auto", "24 h", "12 h"],
        Field::FirstDay => &["Auto", "Mon", "Sat", "Sun"],
        Field::Theme => &["Auto", "Dark", "Light"],
        Field::Accent => &["Dusk", "Sea", "Mint", "Rose"],
        Field::Motion => &["Full", "Calm", "Off"],
        Field::Edge => &["Bottom", "Top"],
        Field::Hide => &["Never", "Always", "Reaching"],
        _ => &[],
    }
}

fn is_toggle(f: Field) -> bool {
    matches!(
        f,
        Field::Strip | Field::Stats | Field::Tray | Field::Greeting | Field::Seconds | Field::Clips
    )
}

fn toggle_get(s: &rustbar_core::config::Settings, f: Field) -> bool {
    match f {
        Field::Strip => s.strip,
        Field::Stats => s.stats,
        Field::Tray => s.tray,
        Field::Greeting => s.greeting,
        Field::Seconds => s.seconds,
        Field::Clips => s.clips,
        _ => false,
    }
}

fn toggle_set(s: &mut rustbar_core::config::Settings, f: Field) {
    match f {
        Field::Strip => s.strip = !s.strip,
        Field::Stats => s.stats = !s.stats,
        Field::Tray => s.tray = !s.tray,
        Field::Greeting => s.greeting = !s.greeting,
        Field::Seconds => s.seconds = !s.seconds,
        Field::Clips => s.clips = !s.clips,
        _ => {}
    }
}

fn seg_index(s: &rustbar_core::config::Settings, f: Field) -> usize {
    match f {
        Field::Language => match s.language.as_str() {
            "en" => 1,
            "de" => 2,
            "ja" => 3,
            _ => 0,
        },
        Field::Clock => match s.clock_mode {
            ClockMode::Auto => 0,
            ClockMode::H24 => 1,
            ClockMode::H12 => 2,
        },
        Field::FirstDay => match s.first_day {
            FirstDay::Auto => 0,
            FirstDay::Monday => 1,
            FirstDay::Saturday => 2,
            FirstDay::Sunday => 3,
        },
        Field::Theme => match s.theme {
            ThemeChoice::Auto => 0,
            ThemeChoice::Dark => 1,
            ThemeChoice::Light => 2,
        },
        Field::Accent => match s.accent {
            AccentChoice::Dusk => 0,
            AccentChoice::Sea => 1,
            AccentChoice::Mint => 2,
            AccentChoice::Rose => 3,
        },
        Field::Motion => match s.motion {
            MotionChoice::Full => 0,
            MotionChoice::Calm => 1,
            MotionChoice::Off => 2,
        },
        Field::Edge => match s.edge {
            Edge::Bottom => 0,
            Edge::Top => 1,
        },
        Field::Hide => match s.hide {
            HideMode::Never => 0,
            HideMode::Always => 1,
            HideMode::Reaching => 2,
        },
        _ => 0,
    }
}

fn seg_set(s: &mut rustbar_core::config::Settings, f: Field, i: usize) {
    match f {
        Field::Language => {
            s.language = match i {
                1 => "en",
                2 => "de",
                3 => "ja",
                _ => "auto",
            }
            .to_string()
        }
        Field::Clock => {
            s.clock_mode = match i {
                1 => ClockMode::H24,
                2 => ClockMode::H12,
                _ => ClockMode::Auto,
            };
            if i != 2 {
                s.clock24 = true;
            } else {
                s.clock24 = false;
            }
        }
        Field::FirstDay => {
            s.first_day = match i {
                1 => FirstDay::Monday,
                2 => FirstDay::Saturday,
                3 => FirstDay::Sunday,
                _ => FirstDay::Auto,
            }
        }
        Field::Theme => {
            s.theme = match i {
                1 => ThemeChoice::Dark,
                2 => ThemeChoice::Light,
                _ => ThemeChoice::Auto,
            }
        }
        Field::Accent => {
            s.accent = match i {
                1 => AccentChoice::Sea,
                2 => AccentChoice::Mint,
                3 => AccentChoice::Rose,
                _ => AccentChoice::Dusk,
            }
        }
        Field::Motion => {
            s.motion = match i {
                1 => MotionChoice::Calm,
                2 => MotionChoice::Off,
                _ => MotionChoice::Full,
            }
        }
        Field::Edge => {
            s.edge = if i == 1 { Edge::Top } else { Edge::Bottom };
        }
        Field::Hide => {
            s.hide = match i {
                1 => HideMode::Always,
                2 => HideMode::Reaching,
                _ => HideMode::Never,
            }
        }
        _ => {}
    }
}

pub fn create(hinst: HINSTANCE) {
    unsafe {
        let s = state();
        let cls = w("RustBarSettings");
        let mut wc: WNDCLASSEXW = zero();
        wc.cbSize = std::mem::size_of::<WNDCLASSEXW>() as u32;
        wc.style = CS_HREDRAW | CS_VREDRAW;
        wc.lpfnWndProc = settings_proc as *const () as usize;
        wc.hInstance = hinst;
        wc.hCursor = LoadCursorW(0, IDC_ARROW as *const u16);
        wc.lpszClassName = cls.as_ptr();
        RegisterClassExW(&wc);
        let h = CreateWindowExW(
            WS_EX_TOPMOST | WS_EX_TOOLWINDOW,
            cls.as_ptr(),
            cls.as_ptr(),
            WS_POPUP,
            0,
            0,
            (SET_W as f32 * s.scale) as i32,
            (SET_H as f32 * s.scale) as i32,
            0,
            0,
            hinst,
            std::ptr::null_mut::<c_void>(),
        );
        set_round_corners(h, DWMWCP_ROUND);
        s.popup_settings = h;
    }
}

pub fn open() {
    unsafe {
        let s = state();
        for h in [s.popup_start, s.popup_clock, s.popup_clips, s.popup_vol, s.popup_home] {
            if h != 0 && IsWindowVisible(h) != 0 {
                ShowWindow(h, SW_HIDE);
            }
        }
        if s.popup_settings == 0 {
            return;
        }
        let sc = s.scale;
        let ww = (SET_W * sc).round() as i32;
        let hh = (SET_H * sc).round() as i32;
        let margin = (12.0 * sc).round() as i32;
        let cx = (s.bar_rect.left + s.bar_rect.right) / 2;
        let mut x = cx - ww / 2;
        if x + ww > s.bar_rect.right - margin {
            x = s.bar_rect.right - margin - ww;
        }
        if x < s.bar_rect.left + margin {
            x = s.bar_rect.left + margin;
        }
        let y = (s.bar_rect.top - hh - margin).max(0);
        s.set_hover = -1;
        SetWindowPos(s.popup_settings, HWND_TOPMOST, x, y, ww, hh, SWP_SHOWWINDOW);
        SetForegroundWindow(s.popup_settings);
        InvalidateRect(s.popup_settings, std::ptr::null(), 0);
    }
}

fn mouse_pos(lp: LPARAM) -> (i32, i32) {
    let x = ((lp as u32) & 0xFFFF) as u16 as i16 as i32;
    let y = (((lp as u32) >> 16) & 0xFFFF) as u16 as i16 as i32;
    (x, y)
}

fn paint_settings(hwnd: HWND) {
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
    let thm = s.theme;
    let c_bg = thm.card.to_colorref();
    let c_edge = thm.line.to_colorref();
    let c_surface = thm.quiet.to_colorref();
    let c_hover = thm.press.to_colorref();
    let c_active = thm.accent.mix(thm.card, 0.78).to_colorref();
    let c_field = thm.quiet.mix(thm.line, 0.4).to_colorref();
    let c_text = thm.ink.to_colorref();
    let c_dim = thm.dim.to_colorref();
    let c_accent = thm.accent.to_colorref();
    let c_on_accent = thm.on_accent.to_colorref();
    let c_track = thm.dot.to_colorref();
    let left = DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX;
    let plain = DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX;
    let center = DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX;
    let right_al = DT_RIGHT | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX;
    let (mx, my) = (s.set_mx, s.set_my);

    g.card(rect(0, 0, ww, hh), px(20.0), c_bg, c_edge);

    // ---- Header: four dots and the product name ----
    let q = px(6.0);
    let qs = px(3.0);
    for i in 0..4 {
        let qx = px(28.0) + (i % 2) * (q + qs);
        let qy = px(28.0) + (i / 2) * (q + qs);
        g.fill_round(rect(qx, qy, qx + q, qy + q), px(2.0), c_accent);
    }
    g.text(
        "Rust Bar",
        rect(px(62.0), px(22.0), px(240.0), px(48.0)),
        s.font_big,
        c_text,
        left,
    );

    // ---- Left navigation ----
    let nav_x0 = px(16.0);
    let nav_x1 = px(250.0);
    let mut ny = px(74.0);
    let nh = px(36.0);
    let ngap = px(4.0);
    s.set_hits.clear();
    for (i, (name, _)) in PAGES.iter().enumerate() {
        let r = rect(nav_x0, ny, nav_x1, ny + nh);
        let on = s.set_page == i;
        if on {
            g.fill_round(r, px(11.0), c_accent);
            g.fill_round(rect(r.left + 1, r.top + 1, r.right - 1, r.bottom - 1), px(10.0), c_active);
        } else if inside(&r, mx, my) {
            g.fill_round(r, px(11.0), c_surface);
        }
        s.set_hits.push(HitRect { rect: r, hit: Hit::Nav(i) });
        g.text(
            name,
            rect(r.left + px(16.0), r.top, r.right - px(10.0), r.bottom),
            s.font_pop,
            if on { c_text } else { c_dim },
            left,
        );
        ny += nh + ngap;
    }
    g.fill_round(rect(px(262.0), px(24.0), px(263.0), hh - px(24.0)), 1, c_edge);

    // ---- Right content: page title and rows ----
    let (title, rows) = &PAGES[s.set_page.min(PAGES.len() - 1)];
    g.text(
        title,
        rect(px(286.0), px(22.0), ww - px(28.0), px(56.0)),
        s.font_big,
        c_text,
        left,
    );
    let x0 = px(286.0);
    let x1 = ww - px(28.0);
    let mut y = px(76.0);
    let rh = px(62.0);
    let rgap = px(8.0);
    let name_focus = s.set_focus_name;

    for rdef in rows.iter() {
        if y + rh > hh - px(20.0) {
            break;
        }
        let r = rect(x0, y, x1, y + rh);
        let row_hover = inside(&r, mx, my);
        g.fill_round(r, px(14.0), if row_hover { c_hover } else { c_surface });
        g.text(
            rdef.title,
            rect(r.left + px(18.0), r.top + px(8.0), r.left + px(360.0), r.bottom - px(8.0)),
            s.font_pop,
            c_text,
            left,
        );
        if !rdef.sub.is_empty() {
            g.text(
                rdef.sub,
                rect(r.left + px(18.0), r.bottom - px(26.0), r.right - px(300.0), r.bottom - px(8.0)),
                s.font_small,
                c_dim,
                left,
            );
        }

        match rdef.field {
            None => {
                g.text(
                    rdef.value,
                    rect(r.left + px(220.0), r.top, r.right - px(18.0), r.bottom),
                    s.font_pop,
                    c_dim,
                    right_al,
                );
            }
            Some(f) => {
                if is_toggle(f) {
                    let on = toggle_get(&s.cfg, f);
                    let tw = px(44.0);
                    let th = px(24.0);
                    let tr = rect(r.right - px(18.0) - tw, (r.top + r.bottom - th) / 2, r.right - px(18.0), (r.top + r.bottom - th) / 2 + th);
                    g.fill_round(tr, th / 2, if on { c_accent } else { c_track });
                    let kd = th - px(6.0);
                    let kx = if on { tr.right - px(3.0) - kd } else { tr.left + px(3.0) };
                    g.fill_round(
                        rect(kx, tr.top + px(3.0), kx + kd, tr.top + px(3.0) + kd),
                        kd / 2,
                        if on { c_on_accent } else { c_text },
                    );
                    s.set_hits.push(HitRect { rect: r, hit: Hit::Toggle(f) });
                } else if f == Field::Size {
                    let val = s.cfg.size;
                    let tr_w = px(170.0);
                    let vw = px(48.0);
                    let track_r = rect(r.right - px(18.0) - vw - tr_w, (r.top + r.bottom) / 2 - px(3.0), r.right - px(18.0) - vw, (r.top + r.bottom) / 2 + px(3.0));
                    g.fill_round(track_r, px(3.0), c_track);
                    let t = ((val.saturating_sub(70)) as f32 / 80.0).clamp(0.0, 1.0);
                    let kx = track_r.left + (t * (track_r.right - track_r.left) as f32).round() as i32;
                    g.fill_round(rect(track_r.left, track_r.top, kx.max(track_r.left + px(4.0)), track_r.bottom), px(3.0), c_accent);
                    let kd = px(14.0);
                    g.fill_round(rect(kx - kd / 2, (r.top + r.bottom) / 2 - kd / 2, kx + kd / 2, (r.top + r.bottom) / 2 + kd / 2), kd / 2, c_text);
                    g.text(
                        &format!("{}%", val),
                        rect(r.right - px(18.0) - vw, r.top, r.right - px(18.0), r.bottom),
                        s.font_pop,
                        c_dim,
                        right_al,
                    );
                    s.set_hits.push(HitRect { rect: rect(track_r.left, r.top, track_r.right, r.bottom), hit: Hit::Slider(f, track_r.left, track_r.right) });
                } else if f == Field::Name {
                    let fw = px(230.0);
                    let fh = px(34.0);
                    let fr = rect(r.right - px(18.0) - fw, (r.top + r.bottom - fh) / 2, r.right - px(18.0), (r.top + r.bottom - fh) / 2 + fh);
                    g.fill_round(fr, px(10.0), c_field);
                    if name_focus {
                        g.fill_round(rect(fr.left - 1, fr.top - 1, fr.right + 1, fr.bottom + 1), px(11.0), c_accent);
                        g.fill_round(fr, px(10.0), c_field);
                    }
                    let shown = if s.cfg.name.trim().is_empty() {
                        "Windows user name".to_string()
                    } else if name_focus {
                        format!("{}|", s.cfg.name)
                    } else {
                        s.cfg.name.clone()
                    };
                    g.text(
                        &shown,
                        rect(fr.left + px(12.0), fr.top, fr.right - px(12.0), fr.bottom),
                        s.font_pop,
                        if s.cfg.name.trim().is_empty() && !name_focus { c_dim } else { c_text },
                        plain,
                    );
                    s.set_hits.push(HitRect { rect: r, hit: Hit::Text(f) });
                } else {
                    // Segmented choices.
                    let opts = seg_opts(f);
                    let cur = seg_index(&s.cfg, f);
                    let mut widths: Vec<i32> = Vec::new();
                    for o in opts.iter() {
                        widths.push(g.text_width(o, s.font_small) + px(22.0));
                    }
                    let total: i32 = widths.iter().sum::<i32>() + px(8.0);
                    let sh = px(34.0);
                    let sy = (r.top + r.bottom - sh) / 2;
                    let mut sx = (r.right - px(18.0) - total).max(r.left + px(180.0));
                    let seg_r = rect(sx, sy, sx + total, sy + sh);
                    g.fill_round(seg_r, px(11.0), c_field);
                    sx += px(4.0);
                    for (oi, o) in opts.iter().enumerate() {
                        let ow = widths[oi];
                        let or = rect(sx, sy + px(4.0), sx + ow, sy + sh - px(4.0));
                        if oi == cur {
                            g.fill_round(or, px(8.0), c_active);
                        }
                        g.text(o, or, s.font_small, if oi == cur { c_text } else { c_dim }, center);
                        s.set_hits.push(HitRect { rect: or, hit: Hit::Seg(f, oi) });
                        sx += ow;
                    }
                }
            }
        }
        y += rh + rgap;
    }

    end_buffer(buf);
}

fn apply_hit(hr: HitRect, x: i32) -> bool {
    let s = state();
    let changed = match hr.hit {
        Hit::Nav(p) => {
            s.set_page = p.min(PAGES.len() - 1);
            s.set_focus_name = false;
            s.set_hover = -1;
            false
        }
        Hit::Toggle(f) => {
            toggle_set(&mut s.cfg, f);
            true
        }
        Hit::Seg(f, i) => {
            seg_set(&mut s.cfg, f, i);
            true
        }
        Hit::Slider(_f, l, r) => {
            let span = (r - l).max(1);
            let t = ((x - l) as f32 / span as f32).clamp(0.0, 1.0);
            let val = 70.0 + t * 80.0;
            s.cfg.size = ((val / 5.0).round() * 5.0).clamp(70.0, 150.0) as u8;
            true
        }
        Hit::Text(_f) => {
            s.set_focus_name = true;
            false
        }
    };
    if changed {
        on_settings_changed();
    }
    let _ = x;
    changed
}

unsafe extern "system" fn settings_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_PAINT => {
            paint_settings(hwnd);
            0
        }
        WM_ERASEBKGND => 1,
        WM_ACTIVATE => {
            if (wp as u32 & 0xFFFF) == WA_INACTIVE {
                state().set_focus_name = false;
                ShowWindow(hwnd, SW_HIDE);
            }
            0
        }
        WM_KEYDOWN => {
            if wp as u32 == VK_ESCAPE {
                state().set_focus_name = false;
                ShowWindow(hwnd, SW_HIDE);
            }
            0
        }
        WM_CHAR => {
            let ch = wp as u32;
            let s = state();
            if s.set_focus_name {
                if ch == 0x08 {
                    s.cfg.name.pop();
                    on_settings_changed();
                } else if ch == 0x0D {
                    s.set_focus_name = false;
                    InvalidateRect(hwnd, std::ptr::null(), 0);
                } else if ch >= 0x20 && ch != 0x7F {
                    if let Some(c) = char::from_u32(ch) {
                        if s.cfg.name.chars().count() < 24 {
                            s.cfg.name.push(c);
                            on_settings_changed();
                        }
                    }
                }
            }
            0
        }
        WM_MOUSEMOVE => {
            let (x, y) = mouse_pos(lp);
            let s = state();
            s.set_mx = x;
            s.set_my = y;
            let mut idx: i32 = -1;
            for (i, hr) in s.set_hits.iter().enumerate() {
                if inside(&hr.rect, x, y) {
                    idx = i as i32;
                }
            }
            if idx != s.set_hover {
                s.set_hover = idx;
                InvalidateRect(hwnd, std::ptr::null(), 0);
            }
            0
        }
        WM_LBUTTONDOWN => {
            let (x, y) = mouse_pos(lp);
            let s = state();
            let mut found: Option<HitRect> = None;
            for hr in s.set_hits.iter() {
                if inside(&hr.rect, x, y) {
                    found = Some(*hr);
                }
            }
            if let Some(hr) = found {
                if !matches!(hr.hit, Hit::Text(_)) {
                    s.set_focus_name = false;
                }
                apply_hit(hr, x);
                InvalidateRect(hwnd, std::ptr::null(), 0);
            } else {
                s.set_focus_name = false;
                InvalidateRect(hwnd, std::ptr::null(), 0);
            }
            0
        }
        _ => DefWindowProcW(hwnd, msg, wp, lp),
    }
}
