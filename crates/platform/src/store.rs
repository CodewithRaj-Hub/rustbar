//! Local data files in `%LOCALAPPDATA%\Rust Bar`: history, to-dos, events.
//! File formats and rules live in `rustbar_core`; this module only reads and
//! writes them atomically (temp file + rename).

use crate::util::data_dir;
use rustbar_core::events::{self, Event};
use rustbar_core::pins::Pins;
use rustbar_core::todos::{self, Todo};

pub const HISTORY_FILE: &str = "habits.txt";

fn read_file(name: &str) -> String {
    std::fs::read_to_string(data_dir().join(name)).unwrap_or_default()
}

fn write_file(name: &str, text: &str) {
    let dir = data_dir();
    let tmp = dir.join(format!("{name}.tmp"));
    if std::fs::write(&tmp, text).is_ok() {
        let _ = std::fs::rename(&tmp, dir.join(name));
    }
}

/// Search history: one chosen id per line, newest first, at most 400, no empties.
pub fn load_history() -> Vec<String> {
    let mut v: Vec<String> = Vec::new();
    for line in read_file(HISTORY_FILE).lines() {
        let line = line.trim();
        if line.is_empty() || v.iter().any(|x| x == line) {
            continue;
        }
        v.push(line.to_string());
        if v.len() >= 400 {
            break;
        }
    }
    v
}

pub fn save_history(h: &[String]) {
    let mut text = String::new();
    for id in h.iter().take(400) {
        let clean = id.replace(['\r', '\n'], " ");
        if !clean.trim().is_empty() {
            text.push_str(&clean);
            text.push('\n');
        }
    }
    write_file(HISTORY_FILE, &text);
}

pub fn load_todos() -> Vec<Todo> {
    todos::parse(&read_file("todos.txt"))
}

pub fn save_todos(list: &[Todo]) {
    write_file("todos.txt", &todos::render(list));
}

pub fn load_events() -> Vec<Event> {
    events::parse(&read_file("events.txt"))
}

pub fn save_events(list: &[Event]) {
    write_file("events.txt", &events::render(list));
}

/// Start pinned grid (apps and folders), `pins.txt`.
pub fn load_pins() -> Pins {
    Pins::parse(&read_file("pins.txt"))
}

pub fn save_pins(p: &Pins) {
    write_file("pins.txt", &p.render());
}

/// A local AI limit file chosen by the user; None if absent or unreadable.
pub fn load_ai_limit(path: &str, now_unix_s: i64) -> Option<rustbar_core::ai::Limit> {
    let text = std::fs::read_to_string(path).ok()?;
    rustbar_core::ai::parse_limit_json(&text, now_unix_s)
}
