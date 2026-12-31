// Local clipboard history. Text only, stored in %LOCALAPPDATA%\Rust Bar\clips.txt
use crate::ffi::*;
use crate::util::data_dir;

pub const MAX_CLIPS: usize = 30;

// Read the text that is on the clipboard now.
pub fn read_text() -> Option<String> {
    unsafe {
        if IsClipboardFormatAvailable(CF_UNICODETEXT) == 0 {
            return None;
        }
        if OpenClipboard(0) == 0 {
            return None;
        }
        let h = GetClipboardData(CF_UNICODETEXT);
        let mut out = None;
        if h != 0 {
            let p = GlobalLock(h) as *const u16;
            if !p.is_null() {
                let mut n = 0usize;
                while n < 60_000 && *p.add(n) != 0 {
                    n += 1;
                }
                let slice = std::slice::from_raw_parts(p, n);
                out = Some(String::from_utf16_lossy(slice));
                GlobalUnlock(h);
            }
        }
        CloseClipboard();
        out
    }
}

// Put text on the clipboard.
pub fn write_text(text: &str) -> bool {
    unsafe {
        if OpenClipboard(0) == 0 {
            return false;
        }
        EmptyClipboard();
        let wide: Vec<u16> = text.encode_utf16().chain(std::iter::once(0)).collect();
        let bytes = wide.len() * 2;
        let h = GlobalAlloc(GMEM_MOVEABLE, bytes);
        if h == 0 {
            CloseClipboard();
            return false;
        }
        let p = GlobalLock(h) as *mut u16;
        if p.is_null() {
            GlobalFree(h);
            CloseClipboard();
            return false;
        }
        std::ptr::copy_nonoverlapping(wide.as_ptr(), p, wide.len());
        GlobalUnlock(h);
        let r = SetClipboardData(CF_UNICODETEXT, h);
        if r == 0 {
            GlobalFree(h);
        }
        CloseClipboard();
        r != 0
    }
}

// Keep the list newest first, with no duplicates.
pub fn push(list: &mut Vec<String>, text: String) {
    if text.trim().is_empty() || text.len() > 50_000 {
        return;
    }
    list.retain(|c| c != &text);
    list.insert(0, text);
    list.truncate(MAX_CLIPS);
}

fn escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 4);
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => {}
            _ => out.push(c),
        }
    }
    out
}

fn unescape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut it = s.chars();
    while let Some(c) = it.next() {
        if c == '\\' {
            match it.next() {
                Some('n') => out.push('\n'),
                Some('\\') => out.push('\\'),
                Some(o) => {
                    out.push('\\');
                    out.push(o);
                }
                None => out.push('\\'),
            }
        } else {
            out.push(c);
        }
    }
    out
}

pub fn load() -> Vec<String> {
    let path = data_dir().join("clips.txt");
    let mut v: Vec<String> = Vec::new();
    if let Ok(text) = std::fs::read_to_string(path) {
        for line in text.lines() {
            if !line.is_empty() {
                v.push(unescape(line));
            }
            if v.len() >= MAX_CLIPS {
                break;
            }
        }
    }
    v
}

pub fn save(list: &[String]) {
    let path = data_dir().join("clips.txt");
    let mut text = String::new();
    for c in list.iter().take(MAX_CLIPS) {
        text.push_str(&escape(c));
        text.push('\n');
    }
    let _ = std::fs::write(path, text);
}
