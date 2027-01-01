//! Home panel: opens from the centre pill. Greeting with the user name, then
//! tabs for to-do, calendar, timer and clipboard stash. Data stays in local files.

use crate::bar::{invalidate_all, state};
use crate::popups;
use rustbar_core::agenda;
use rustbar_core::clock::*;
use rustbar_core::config::MotionChoice;
use rustbar_core::events;
use rustbar_core::home;
use rustbar_core::timer;
use rustbar_core::todos;
use rustbar_motion::{Spring, CALM, QUICK};
use rustbar_platform::clipboard as clips;
use rustbar_platform::ffi::*;
use rustbar_platform::store;
use rustbar_platform::util::*;
use std::ffi::c_void;

const HOME_W: f32 = 420.0;
const HOME_H: f32 = 520.0;
// Grow animation timer: panel grows from the pill rect to the panel rect.
const HOME_TIMER: usize = 1;
const HOME_ANIM_MS: u32 = 15;
const TABS: [&str; 4] = ["To-do", "Calendar", "Timer", "Stash"];

pub fn create(hinst: HINSTANCE) {
    unsafe {
        let s = state();
        let cls = w("RustBarHomePopup");
        let mut wc: WNDCLASSEXW = zero();
        wc.cbSize = std::mem::size_of::<WNDCLASSEXW>() as u32;
        wc.style = CS_HREDRAW | CS_VREDRAW;
        wc.lpfnWndProc = home_proc as *const () as usize;
        wc.hInstance = hinst;
        wc.hCursor = LoadCursorW(0, IDC_ARROW as *const u16);
        wc.lpszClassName = cls.as_ptr();
        RegisterClassExW(&wc);
        let h = CreateWindowExW(
            WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_LAYERED,
            cls.as_ptr(),
            cls.as_ptr(),
            WS_POPUP,
            0,
            0,
            (HOME_W as f32 * s.scale) as i32,
            (HOME_H as f32 * s.scale) as i32,
            0,
            0,
            hinst,
            std::ptr::null_mut::<c_void>(),
        );
        set_round_corners(h, DWMWCP_ROUND);
        s.popup_home = h;
    }
}

pub fn visible() -> bool {
    popups::popup_visible(state().popup_home)
}

pub fn hide_home() {
    unsafe {
        let s = state();
        s.home_anim = None;
        if s.popup_home != 0 {
            KillTimer(s.popup_home, HOME_TIMER);
        }
        if popups::popup_visible(s.popup_home) {
            ShowWindow(s.popup_home, SW_HIDE);
        }
    }
}

fn geom() -> (i32, i32, i32, i32) {
    let s = state();
    let sc = s.scale;
    let w = (HOME_W * sc).round() as i32;
    let h = (HOME_H * sc).round() as i32;
    let margin = (12.0 * sc).round() as i32;
    let cx = (s.bar_rect.left + s.bar_rect.right) / 2;
    let mut x = cx - w / 2;
    if x + w > s.bar_rect.right - margin {
        x = s.bar_rect.right - margin - w;
    }
    if x < s.bar_rect.left + margin {
        x = s.bar_rect.left + margin;
    }
    let gap = (10.0 * sc).round() as i32;
    let y = if s.bar_rect.top >= h + gap {
        s.bar_rect.top - h - gap
    } else {
        (s.bar_rect.bottom + gap).min(0)
    };
    (x, y.max(0), w, h)
}

pub fn toggle_home() {
    unsafe {
        let s = state();
        for h in [s.popup_start, s.popup_clock, s.popup_clips, s.popup_vol] {
            if h != 0 && IsWindowVisible(h) != 0 {
                ShowWindow(h, SW_HIDE);
            }
        }
        if popups::popup_visible(s.popup_home) {
            hide_home();
            return;
        }
        if s.popup_home == 0 {
            return;
        }
        if !s.home_data_loaded {
            s.home_todos = store::load_todos();
            s.home_events = store::load_events();
            s.home_data_loaded = true;
        }
        s.home_tab = 0;
        s.home_input.clear();
        s.home_hover = -1;
        let (x, y, w, h) = geom();
        let target = rect(x, y, x + w, y + h);
        // Start rect: the centre pill on the anchor bar, so the pill grows
        // into the panel.
        let from = {
            let b = s.bars.iter().find(|b| b.hwnd == s.hwnd).or_else(|| s.bars.first());
            match b {
                Some(b) if b.pill_rect.right > b.pill_rect.left => rect(
                    s.bar_rect.left + b.pill_rect.left,
                    s.bar_rect.top + b.pill_rect.top,
                    s.bar_rect.left + b.pill_rect.right,
                    s.bar_rect.top + b.pill_rect.bottom,
                ),
                _ => target,
            }
        };
        s.home_anim = None;
        if s.cfg.motion != MotionChoice::Off && s.cfg.panel_grow {
            let (k, c) = match s.cfg.motion {
                MotionChoice::Calm => (CALM.0, CALM.1),
                _ => (QUICK.0, QUICK.1),
            };
            let sp = Spring::with(0.0, 1.0, k, c);
            let fw = (from.right - from.left).max(8);
            let fh = (from.bottom - from.top).max(8);
            SetLayeredWindowAttributes(s.popup_home, crate::bar::KEY_COLOR, 0, LWA_ALPHA | LWA_COLORKEY);
            SetWindowPos(s.popup_home, HWND_TOPMOST, from.left, from.top, fw, fh, SWP_SHOWWINDOW);
            SetTimer(s.popup_home, HOME_TIMER, HOME_ANIM_MS, 0);
            s.home_anim = Some((sp, from, target));
        } else {
            SetLayeredWindowAttributes(s.popup_home, crate::bar::KEY_COLOR, 255, LWA_ALPHA | LWA_COLORKEY);
            SetWindowPos(s.popup_home, HWND_TOPMOST, x, y, w, h, SWP_SHOWWINDOW);
        }
        SetForegroundWindow(s.popup_home);
        InvalidateRect(s.popup_home, std::ptr::null(), 0);
    }
}

fn mouse_pos(lp: LPARAM) -> (i32, i32) {
    let x = ((lp as u32) & 0xFFFF) as u16 as i16 as i32;
    let y = (((lp as u32) >> 16) & 0xFFFF) as u16 as i16 as i32;
    (x, y)
}

fn stop_timer() {
    let s = state();
    s.timer_end = 0;
    s.timer_done_until = 0;
    invalidate_all();
}

fn submit() {
    let s = state();
    let raw = s.home_input.trim().to_string();
    if raw.is_empty() {
        return;
    }
    match s.home_tab {
        0 => {
            if todos::add(&mut s.home_todos, &raw) {
                store::save_todos(&s.home_todos);
            }
            s.home_input.clear();
        }
        1 => {
            let st = now_local();
            let today = (st.wYear as i32, st.wMonth as u32, st.wDay as u32);
            if let Some(d) = agenda::parse_quick_add(&raw, today) {
                if events::add(&mut s.home_events, events::from_draft(d)) {
                    store::save_events(&s.home_events);
                }
            }
            s.home_input.clear();
        }
        2 => {
            if let Some(ms) = timer::parse_duration(&raw) {
                popups::start_timer_ms(ms);
                s.home_input.clear();
                invalidate_all();
            }
        }
        _ => {}
    }
}

fn paint_home(hwnd: HWND) {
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
    let center = DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX;
    let left = DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX;
    let plain = DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX;

    // Clear to the key colour so the rounded corners stay clear on screen.
    g.fill_round(rect(0, 0, ww, hh), 0, crate::bar::KEY_COLOR);
    g.card(rect(0, 0, ww, hh), px(20.0), PANEL, EDGE);

    // ---- Header: greeting with the user name, date, clock ----
    let now = now_local();
    let name = crate::bar::user_name(s);
    let hello = home::greeting_line(&name, now.wHour);
    g.text(
        &hello,
        rect(px(20.0), px(16.0), ww - px(86.0), px(46.0)),
        s.font_big,
        TEXT,
        left,
    );
    let date_s = home::date_line(now.wYear as i32, now.wMonth as u32, now.wDay as u32);
    g.text(
        &date_s,
        rect(px(20.0), px(46.0), ww - px(20.0), px(68.0)),
        s.font_small,
        DIM,
        left,
    );
    let clock_s = fmt_clock(now.wHour, now.wMinute, now.wSecond, s.clock24, false);
    g.text(
        &clock_s,
        rect(ww - px(106.0), px(18.0), ww - px(20.0), px(44.0)),
        s.font_pop,
        ACCENT,
        DT_RIGHT | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
    );

    // ---- Tabs ----
    let gap = px(6.0);
    let tw = (ww - px(32.0) - gap * 3) / 4;
    let ty = px(78.0);
    let th = px(32.0);
    for (i, label) in TABS.iter().enumerate() {
        let r = rect(
            px(16.0) + i as i32 * (tw + gap),
            ty,
            px(16.0) + i as i32 * (tw + gap) + tw,
            ty + th,
        );
        s.home_tabs[i] = r;
        let on = s.home_tab == i;
        g.fill_round(r, px(10.0), if on { ACTIVE } else { SURFACE });
        g.text(label, r, s.font_small, if on { ACCENT } else { DIM }, center);
    }
    g.fill_round(rect(px(18.0), px(122.0), ww - px(18.0), px(123.0)), px(1.0), EDGE);

    s.home_rows.clear();
    s.home_row_idx.clear();
    let top = px(134.0);
    let bottom = hh - px(64.0);

    match s.home_tab {
        0 => {
            let open = s.home_todos.iter().filter(|t| !t.done).count();
            let head = format!("{} open of {}", open, s.home_todos.len());
            g.text(
                &head,
                rect(px(20.0), top, ww - px(20.0), top + px(20.0)),
                s.font_small,
                DIM,
                plain,
            );
            let mut y = top + px(24.0);
            let rh = px(38.0);
            if s.home_todos.is_empty() {
                g.text(
                    "No to-dos yet. Type below and press Enter.",
                    rect(px(20.0), y, ww - px(20.0), y + px(40.0)),
                    s.font,
                    DIM,
                    left,
                );
            }
            for (i, t) in s.home_todos.iter().enumerate() {
                if y + rh > bottom {
                    break;
                }
                let r = rect(px(10.0), y, ww - px(10.0), y + rh);
                s.home_rows.push(r);
                s.home_row_idx.push(i);
                if i as i32 == s.home_hover {
                    g.fill_round(r, px(10.0), ACTIVE);
                }
                let tick = rect(r.left + px(12.0), y + (rh - px(18.0)) / 2, r.left + px(30.0), y + (rh - px(18.0)) / 2 + px(18.0));
                if t.done {
                    g.fill_round(tick, px(5.0), ACCENT);
                    g.text("x", tick, s.font_small, DOCK_BOT, center);
                } else {
                    g.fill_round(tick, px(5.0), SURFACE);
                }
                g.text(
                    &t.text,
                    rect(tick.right + px(10.0), y, r.right - px(10.0), y + rh),
                    s.font_pop,
                    if t.done { DIM } else { TEXT },
                    left,
                );
                y += rh;
            }
        }
        1 => {
            let now_key = days_from_civil(now.wYear as i32, now.wMonth as u32, now.wDay as u32) * 1440
                + now.wHour as i64 * 60
                + now.wMinute as i64;
            let today = (now.wYear as i32, now.wMonth as u32, now.wDay as u32);
            g.text(
                "Upcoming",
                rect(px(20.0), top, ww - px(20.0), top + px(20.0)),
                s.font_small,
                DIM,
                plain,
            );
            let mut y = top + px(24.0);
            let rh = px(44.0);
            let mut shown = 0;
            for (i, ev) in s.home_events.iter().enumerate() {
                if ev.sort_key() < now_key {
                    continue;
                }
                if y + rh > bottom {
                    break;
                }
                let r = rect(px(10.0), y, ww - px(10.0), y + rh);
                s.home_rows.push(r);
                s.home_row_idx.push(i);
                if i as i32 == s.home_hover {
                    g.fill_round(r, px(10.0), ACTIVE);
                }
                let when = home::event_when(ev, today);
                g.text(
                    &when,
                    rect(r.left + px(12.0), y, r.left + px(150.0), y + rh),
                    s.font_small,
                    ACCENT,
                    plain,
                );
                g.text(
                    &ev.title,
                    rect(r.left + px(160.0), y, r.right - px(10.0), y + rh),
                    s.font_pop,
                    TEXT,
                    left,
                );
                shown += 1;
                y += rh;
            }
            if shown == 0 {
                g.text(
                    "No events yet. Type below, e.g. Dentist tomorrow 3pm",
                    rect(px(20.0), y, ww - px(20.0), y + px(40.0)),
                    s.font,
                    DIM,
                    left,
                );
            }
        }
        2 => {
            let tick_now = unsafe { GetTickCount64() };
            let running = s.timer_end != 0;
            let big = if running {
                let ms = s.timer_end.saturating_sub(tick_now);
                crate::bar::fmt_mmss((ms + 999) / 1000)
            } else if tick_now < s.timer_done_until {
                "Done".to_string()
            } else {
                "Ready".to_string()
            };
            g.text(
                &big,
                rect(px(16.0), top + px(4.0), ww - px(16.0), top + px(54.0)),
                s.font_big,
                if running { TEXT } else { DIM },
                center,
            );
            let status = if running {
                "Timer is running"
            } else if tick_now < s.timer_done_until {
                "Timer finished"
            } else {
                "Pick a length or type one below"
            };
            g.text(
                &status,
                rect(px(16.0), top + px(54.0), ww - px(16.0), top + px(78.0)),
                s.font_small,
                if running { WARN } else { DIM },
                center,
            );
            let bgap = px(8.0);
            let bw = (ww - px(32.0) - bgap * 3) / 4;
            let by = top + px(92.0);
            let bh = px(36.0);
            let labels = ["15 min", "25 min", "50 min", "Stop"];
            for (i, label) in labels.iter().enumerate() {
                let x = px(16.0) + i as i32 * (bw + bgap);
                let r = rect(x, by, x + bw, by + bh);
                s.home_btns[i] = r;
                let is_stop = i == 3;
                g.fill_round(
                    r,
                    px(10.0),
                    if is_stop && running { RUST_SOFT } else { SURFACE },
                );
                let col = if is_stop {
                    if running { RUST } else { DIM }
                } else {
                    TEXT
                };
                g.text(label, r, s.font_small, col, center);
            }
        }
        _ => {
            g.text(
                "Clipboard stash",
                rect(px(20.0), top, ww - px(20.0), top + px(20.0)),
                s.font_small,
                DIM,
                plain,
            );
            let mut y = top + px(24.0);
            let rh = px(36.0);
            if s.clips.is_empty() {
                g.text(
                    "Copy text to see it here.",
                    rect(px(20.0), y, ww - px(20.0), y + px(40.0)),
                    s.font,
                    DIM,
                    left,
                );
            }
            for (i, c) in s.clips.iter().enumerate() {
                if y + rh > bottom {
                    break;
                }
                let r = rect(px(10.0), y, ww - px(10.0), y + rh);
                s.home_rows.push(r);
                s.home_row_idx.push(i);
                let inner = rect(r.left + px(8.0), r.top + px(2.0), r.right - px(8.0), r.bottom - px(2.0));
                if i as i32 == s.home_hover {
                    g.fill_round(inner, px(10.0), ACTIVE);
                }
                let one: String = c.replace('\r', " ").replace('\n', " ");
                g.text(
                    &one,
                    rect(inner.left + px(8.0), inner.top, inner.right - px(8.0), inner.bottom),
                    s.font,
                    if i as i32 == s.home_hover { TEXT } else { DIM },
                    left,
                );
                y += rh;
            }
        }
    }

    // ---- Input field at the bottom (not for Stash) ----
    if s.home_tab != 3 {
        let ir = rect(px(16.0), hh - px(52.0), ww - px(16.0), hh - px(16.0));
        g.fill_round(ir, px(14.0), FIELD);
        let hint = match s.home_tab {
            0 => "Add a to-do and press Enter",
            1 => "Dentist at 3pm tomorrow",
            _ => "Timer: 10, 2m or 1h30m",
        };
        let tr = rect(ir.left + px(14.0), ir.top, ir.right - px(14.0), ir.bottom);
        if s.home_input.is_empty() {
            g.text(hint, tr, s.font, DIM, left);
        } else {
            g.text(&s.home_input, tr, s.font, TEXT, plain);
        }
    }

    end_buffer(buf);
}

unsafe extern "system" fn home_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_PAINT => {
            paint_home(hwnd);
            0
        }
        WM_ERASEBKGND => 1,
        WM_TIMER => {
            let s = state();
            if wp == HOME_TIMER {
                if let Some((mut sp, from, to)) = s.home_anim {
                    sp.step(1.0 / 60.0);
                    let t = sp.pos.clamp(0.0, 1.0);
                    let lerp = |a: i32, b: i32| -> i32 { a + ((b - a) as f32 * t).round() as i32 };
                    let r = rect(
                        lerp(from.left, to.left),
                        lerp(from.top, to.top),
                        lerp(from.right, to.right),
                        lerp(from.bottom, to.bottom),
                    );
                    let done = sp.is_rest() || (t >= 0.999 && sp.vel.abs() < 5.0);
                    unsafe {
                        if done {
                            SetWindowPos(
                                hwnd,
                                HWND_TOPMOST,
                                to.left,
                                to.top,
                                to.right - to.left,
                                to.bottom - to.top,
                                SWP_NOACTIVATE,
                            );
                            SetLayeredWindowAttributes(hwnd, crate::bar::KEY_COLOR, 255, LWA_ALPHA | LWA_COLORKEY);
                            KillTimer(hwnd, HOME_TIMER);
                        } else {
                            SetWindowPos(
                                hwnd,
                                HWND_TOPMOST,
                                r.left,
                                r.top,
                                (r.right - r.left).max(8),
                                (r.bottom - r.top).max(8),
                                SWP_NOACTIVATE,
                            );
                            SetLayeredWindowAttributes(hwnd, crate::bar::KEY_COLOR, (t * 255.0).round() as u8, LWA_ALPHA | LWA_COLORKEY);
                        }
                    }
                    s.home_anim = if done { None } else { Some((sp, from, to)) };
                    InvalidateRect(hwnd, std::ptr::null(), 0);
                }
            }
            0
        }
        WM_ACTIVATE => {
            if (wp as u32 & 0xFFFF) == WA_INACTIVE {
                hide_home();
            }
            0
        }
        WM_KEYDOWN => {
            if wp as u32 == VK_ESCAPE {
                hide_home();
            }
            0
        }
        WM_CHAR => {
            let ch = wp as u32;
            let s = state();
            if ch == 0x08 {
                if s.home_input.pop().is_some() {
                    InvalidateRect(hwnd, std::ptr::null(), 0);
                }
            } else if ch == 0x0D {
                submit();
                InvalidateRect(hwnd, std::ptr::null(), 0);
            } else if ch >= 0x20 && ch != 0x7F && s.home_tab != 3 {
                if let Some(c) = char::from_u32(ch) {
                    if s.home_input.chars().count() < 160 {
                        s.home_input.push(c);
                        InvalidateRect(hwnd, std::ptr::null(), 0);
                    }
                }
            }
            0
        }
        WM_MOUSEMOVE => {
            let (x, y) = mouse_pos(lp);
            let s = state();
            let mut idx: i32 = -1;
            for (i, r) in s.home_rows.iter().enumerate() {
                if inside(r, x, y) {
                    idx = i as i32;
                    break;
                }
            }
            if idx != s.home_hover {
                s.home_hover = idx;
                InvalidateRect(hwnd, std::ptr::null(), 0);
            }
            0
        }
        WM_LBUTTONDOWN => {
            let (x, y) = mouse_pos(lp);
            let s = state();
            let mut switched = false;
            for (i, r) in s.home_tabs.iter().enumerate() {
                if inside(r, x, y) && s.home_tab != i {
                    s.home_tab = i;
                    s.home_input.clear();
                    s.home_hover = -1;
                    switched = true;
                    break;
                }
            }
            if switched {
                InvalidateRect(hwnd, std::ptr::null(), 0);
                return 0;
            }
            match s.home_tab {
                0 => {
                    let hit = s
                        .home_rows
                        .iter()
                        .position(|r| inside(r, x, y))
                        .and_then(|k| s.home_row_idx.get(k).copied());
                    if let Some(i) = hit {
                        todos::toggle(&mut s.home_todos, i);
                        store::save_todos(&s.home_todos);
                        InvalidateRect(hwnd, std::ptr::null(), 0);
                    }
                }
                1 => {}
                2 => {
                    let mut action: i32 = -1;
                    for (i, r) in s.home_btns.iter().enumerate() {
                        if inside(r, x, y) {
                            action = i as i32;
                            break;
                        }
                    }
                    match action {
                        0 => popups::start_timer(15),
                        1 => popups::start_timer(25),
                        2 => popups::start_timer(50),
                        3 => stop_timer(),
                        _ => {}
                    }
                    InvalidateRect(hwnd, std::ptr::null(), 0);
                }
                _ => {
                    let hit = s
                        .home_rows
                        .iter()
                        .position(|r| inside(r, x, y))
                        .and_then(|k| s.home_row_idx.get(k).copied());
                    if let Some(i) = hit {
                        if let Some(c) = s.clips.get(i).cloned() {
                            if clips::write_text(&c) {
                                clips::push(&mut s.clips, c);
                                clips::save(&s.clips);
                            }
                        }
                        ShowWindow(hwnd, SW_HIDE);
                    }
                }
            }
            0
        }
        WM_RBUTTONUP => {
            let (x, y) = mouse_pos(lp);
            let s = state();
            let hit = s
                .home_rows
                .iter()
                .position(|r| inside(r, x, y))
                .and_then(|k| s.home_row_idx.get(k).copied());
            if let Some(i) = hit {
                if s.home_tab == 0 {
                    todos::remove(&mut s.home_todos, i);
                    store::save_todos(&s.home_todos);
                    s.home_hover = -1;
                    InvalidateRect(hwnd, std::ptr::null(), 0);
                } else if s.home_tab == 1 {
                    events::remove(&mut s.home_events, i);
                    store::save_events(&s.home_events);
                    s.home_hover = -1;
                    InvalidateRect(hwnd, std::ptr::null(), 0);
                }
            }
            0
        }
        _ => DefWindowProcW(hwnd, msg, wp, lp),
    }
}
