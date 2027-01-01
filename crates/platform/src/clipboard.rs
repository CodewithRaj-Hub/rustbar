//! Clipboard history file and real clipboard access.
//! Rules (what is kept, how it is written) live in `rustbar_core::clipstore`.

use crate::ffi::*;
use crate::util::data_dir;
use rustbar_core::clipstore;

pub use rustbar_core::clipstore::{push, MAX_CLIPS};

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

pub fn load() -> Vec<String> {
    let path = data_dir().join("clips.txt");
    match std::fs::read_to_string(path) {
        Ok(text) => clipstore::parse(&text),
        Err(_) => Vec::new(),
    }
}

pub fn save(list: &[String]) {
    let path = data_dir().join("clips.txt");
    let tmp = data_dir().join("clips.txt.tmp");
    let _ = std::fs::write(&tmp, clipstore::serialize(list));
    let _ = std::fs::rename(&tmp, &path);
}
