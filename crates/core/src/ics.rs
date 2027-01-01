//! Local `.ics` calendar file import (pure): VEVENT blocks with SUMMARY and
//! DTSTART. No network, no alarms, no recurrence.

use crate::clock::is_valid_date;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IcsEvent {
    pub year: i32,
    pub month: u32,
    pub day: u32,
    /// 0 when `all_day` is true.
    pub hour: u32,
    pub minute: u32,
    pub all_day: bool,
    pub title: String,
}

/// RFC 5545 line folding: a line starting with a space or tab continues the
/// line before it.
pub fn unfold(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for raw in text.lines() {
        let raw = raw.trim_end_matches('\r');
        if raw.starts_with(' ') || raw.starts_with('\t') {
            if let Some(last) = out.last_mut() {
                last.push_str(&raw[1..]);
            }
        } else {
            out.push(raw.to_string());
        }
    }
    out
}

/// Undo ICS text escapes: `\n`, `\,`, `\;`, `\\`.
pub fn unescape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut it = s.chars();
    while let Some(c) = it.next() {
        if c == '\\' {
            match it.next() {
                Some('n') | Some('N') => out.push(' '),
                Some('\\') => out.push('\\'),
                Some(',') => out.push(','),
                Some(';') => out.push(';'),
                Some(other) => {
                    out.push('\\');
                    out.push(other);
                }
                None => out.push('\\'),
            }
        } else {
            out.push(c);
        }
    }
    out
}

fn digits(s: &str) -> Option<u32> {
    if s.is_empty() || !s.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    s.parse().ok()
}

/// `YYYYMMDD` or `YYYYMMDDTHHMMSS` (a trailing `Z` is ignored: the local
/// wall-clock time in the file is kept, not converted).
fn parse_dt(v: &str) -> Option<(i32, u32, u32, u32, u32, bool)> {
    let v = v.trim().trim_end_matches('Z');
    let (d, t) = match v.split_once('T') {
        Some((a, b)) => (a, b),
        None => (v, ""),
    };
    if d.len() != 8 {
        return None;
    }
    let y = digits(&d[0..4])? as i32;
    let m = digits(&d[4..6])?;
    let day = digits(&d[6..8])?;
    if !is_valid_date(y, m, day) {
        return None;
    }
    if t.is_empty() {
        return Some((y, m, day, 0, 0, true));
    }
    if t.len() < 4 {
        return None;
    }
    let hour = digits(&t[0..2])?;
    let minute = digits(&t[2..4])?;
    if hour > 23 || minute > 59 {
        return None;
    }
    Some((y, m, day, hour, minute, false))
}

/// All valid events in the text, in file order. A VEVENT without DTSTART or
/// SUMMARY is skipped.
pub fn parse(text: &str) -> Vec<IcsEvent> {
    let mut out: Vec<IcsEvent> = Vec::new();
    let mut inside = false;
    let mut start: Option<(i32, u32, u32, u32, u32, bool)> = None;
    let mut title: Option<String> = None;
    for line in unfold(text) {
        let line = line.trim();
        if line.eq_ignore_ascii_case("BEGIN:VEVENT") {
            inside = true;
            start = None;
            title = None;
            continue;
        }
        if line.eq_ignore_ascii_case("END:VEVENT") {
            if inside {
                if let (Some(s), Some(t)) = (start, title.take()) {
                    let t = t.trim().to_string();
                    if !t.is_empty() {
                        out.push(IcsEvent {
                            year: s.0,
                            month: s.1,
                            day: s.2,
                            hour: s.3,
                            minute: s.4,
                            all_day: s.5,
                            title: t,
                        });
                    }
                }
            }
            inside = false;
            start = None;
            title = None;
            continue;
        }
        if !inside {
            continue;
        }
        let (name, value) = match line.split_once(':') {
            Some(p) => p,
            None => continue,
        };
        // Property names may carry parameters: DTSTART;VALUE=DATE:20261231
        let name = name.split(';').next().unwrap_or("").trim().to_ascii_uppercase();
        if name == "DTSTART" {
            start = parse_dt(value);
        } else if name == "SUMMARY" {
            title = Some(unescape(value));
        }
    }
    out
}

/// Sort key in minutes since 1970-01-01 (like `events::Event::sort_key`).
impl IcsEvent {
    pub fn sort_key(&self) -> i64 {
        crate::clock::days_from_civil(self.year, self.month, self.day) * 1440
            + self.hour as i64 * 60
            + self.minute as i64
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "BEGIN:VCALENDAR\r\nBEGIN:VEVENT\r\nSUMMARY:Standup\\, team\r\nDTSTART:20261231T090500\r\nEND:VEVENT\r\nBEGIN:VEVENT\r\nSUMMARY:All day event\r\nDTSTART;VALUE=DATE:20270101\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n";

    #[test]
    fn parses_timed_and_all_day_events() {
        let ev = parse(SAMPLE);
        assert_eq!(ev.len(), 2);
        assert_eq!(ev[0].title, "Standup, team");
        assert_eq!((ev[0].year, ev[0].month, ev[0].day, ev[0].hour, ev[0].minute), (2026, 12, 31, 9, 5));
        assert!(!ev[0].all_day);
        assert!(ev[1].all_day);
        assert_eq!((ev[1].year, ev[1].month, ev[1].day), (2027, 1, 1));
        assert_eq!(ev[1].hour, 0);
    }

    #[test]
    fn folded_lines_join_before_parsing() {
        let text = "BEGIN:VEVENT\nSUMMARY:Long\n  title\nDTSTART:20261231T100000\nEND:VEVENT\n";
        let ev = parse(text);
        assert_eq!(ev.len(), 1);
        assert_eq!(ev[0].title, "Long title");
    }

    #[test]
    fn utc_suffix_keeps_wall_clock_time() {
        let ev = parse("BEGIN:VEVENT\nDTSTART:20261231T235900Z\nSUMMARY:Late\nEND:VEVENT\n");
        assert_eq!(ev[0].hour, 23);
        assert_eq!(ev[0].minute, 59);
    }

    #[test]
    fn bad_events_are_skipped() {
        let text = "BEGIN:VEVENT\nSUMMARY:No start\nEND:VEVENT\nBEGIN:VEVENT\nDTSTART:20261332T1000\nSUMMARY:Bad date\nEND:VEVENT\nBEGIN:VEVENT\nDTSTART:20261231\nEND:VEVENT\nBEGIN:VEVENT\nDTSTART:20261231T2500\nSUMMARY:Bad hour\nEND:VEVENT\nBEGIN:VEVENT\nDTSTART:20261231T1200\nSUMMARY:   \nEND:VEVENT\n";
        assert!(parse(text).is_empty());
    }

    #[test]
    fn events_outside_a_vevent_are_ignored() {
        let ev = parse("SUMMARY:Outside\nDTSTART:20261231T1200\n");
        assert!(ev.is_empty());
    }

    #[test]
    fn unescape_handles_all_escapes() {
        assert_eq!(unescape("a\\nb\\,c\\;d\\\\e"), "a b,c;d\\e");
        assert_eq!(unescape("tail\\"), "tail\\");
        assert_eq!(unescape("odd\\q"), "odd\\q");
    }

    #[test]
    fn sort_key_orders_by_time() {
        let ev = parse(SAMPLE);
        assert!(ev[0].sort_key() < ev[1].sort_key());
        assert_eq!(ev[0].sort_key() % 1440, 9 * 60 + 5);
    }
}
