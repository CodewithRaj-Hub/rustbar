//! Calendar events: text file `events.txt` (one per line) and the reminder rules.
//! Format: `YYYY-MM-DD HH:MM title`, sorted by time when shown.

use crate::agenda::EventDraft;
use crate::clock::{days_from_civil, is_valid_date, minutes_since_midnight};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Event {
    pub year: i32,
    pub month: u32,
    pub day: u32,
    pub hour: u32,
    pub minute: u32,
    pub title: String,
}

impl Event {
    /// Minutes since 1970-01-01 00:00 for sorting and "next event".
    pub fn sort_key(&self) -> i64 {
        days_from_civil(self.year, self.month, self.day) * 1440
            + self.hour as i64 * 60
            + self.minute as i64
    }

    pub fn is_valid(&self) -> bool {
        is_valid_date(self.year, self.month, self.day)
            && minutes_since_midnight(self.hour, self.minute).is_some()
            && !self.title.trim().is_empty()
    }

    /// One file line.
    pub fn line(&self) -> String {
        format!(
            "{:04}-{:02}-{:02} {:02}:{:02} {}",
            self.year,
            self.month,
            self.day,
            self.hour,
            self.minute,
            self.title.replace('\n', " ")
        )
    }

    /// True when the event is within `lead_min` minutes from `now_key` and still ahead.
    pub fn due_in(&self, now_key: i64, lead_min: i64) -> bool {
        let d = self.sort_key() - now_key;
        d > 0 && d <= lead_min
    }
}

pub fn from_draft(d: EventDraft) -> Event {
    Event { year: d.year, month: d.month, day: d.day, hour: d.hour, minute: d.minute, title: d.title }
}

/// Read `events.txt`. Lines that do not parse or are not valid dates are skipped.
pub fn parse(text: &str) -> Vec<Event> {
    let mut out: Vec<Event> = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let mut parts = line.splitn(3, ' ');
        let (Some(date), Some(time), Some(title)) = (parts.next(), parts.next(), parts.next()) else {
            continue;
        };
        let mut d = date.splitn(3, '-');
        let (Some(y), Some(m), Some(day)) = (d.next(), d.next(), d.next()) else {
            continue;
        };
        let mut t = time.splitn(2, ':');
        let (Some(h), Some(min)) = (t.next(), t.next()) else {
            continue;
        };
        let (Ok(year), Ok(month), Ok(day), Ok(hour), Ok(minute)) = (
            y.parse::<i32>(),
            m.parse::<u32>(),
            day.parse::<u32>(),
            h.parse::<u32>(),
            min.parse::<u32>(),
        ) else {
            continue;
        };
        let ev = Event { year, month, day, hour, minute, title: title.trim().to_string() };
        if ev.is_valid() {
            out.push(ev);
        }
    }
    sort(&mut out);
    out
}

pub fn render(list: &[Event]) -> String {
    let mut s = String::new();
    for e in list {
        if e.is_valid() {
            s.push_str(&e.line());
            s.push('\n');
        }
    }
    s
}

pub fn sort(list: &mut [Event]) {
    list.sort_by_key(|e| (e.sort_key(), e.title.clone()));
}

/// Add an event (ignored when invalid or the same time and title is already there).
/// Keeps the list sorted. Returns true when it was added.
pub fn add(list: &mut Vec<Event>, ev: Event) -> bool {
    if !ev.is_valid() {
        return false;
    }
    if list.iter().any(|e| e.sort_key() == ev.sort_key() && e.title.eq_ignore_ascii_case(ev.title.trim())) {
        return false;
    }
    list.push(ev);
    sort(list);
    true
}

pub fn remove(list: &mut Vec<Event>, index: usize) {
    if index < list.len() {
        list.remove(index);
    }
}

/// The next event at or after `now_key`.
pub fn next(list: &[Event], now_key: i64) -> Option<&Event> {
    list.iter().filter(|e| e.sort_key() >= now_key).min_by_key(|e| e.sort_key())
}

/// Events on one day, in time order.
pub fn on_day(list: &[Event], year: i32, month: u32, day: u32) -> Vec<&Event> {
    let start = days_from_civil(year, month, day) * 1440;
    let mut v: Vec<&Event> = list.iter().filter(|e| e.sort_key() >= start && e.sort_key() < start + 1440).collect();
    v.sort_by_key(|e| e.sort_key());
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOW: i64 = 2026 * 0 + days_from_civil(2026, 12, 31) * 1440 + 14 * 60; // 2026-12-31 14:00

    fn ev(y: i32, m: u32, d: u32, h: u32, min: u32, t: &str) -> Event {
        Event { year: y, month: m, day: d, hour: h, minute: min, title: t.to_string() }
    }

    #[test]
    fn line_and_parse_round_trip() {
        let list = vec![ev(2026, 12, 31, 9, 5, "Standup"), ev(2027, 1, 1, 15, 0, "Dentist at 3pm")];
        let text = render(&list);
        assert!(text.starts_with("2026-12-31 09:05 Standup\n"));
        let back = parse(&text);
        assert_eq!(back.len(), 2);
        assert_eq!(back, list, "render then parse gives the same sorted list");
    }

    #[test]
    fn bad_lines_are_skipped() {
        let text = "# comment\n\nnot a line\n2026-13-40 10:00 Bad date\n2026-12-31 25:00 Bad time\n2026-12-31 10:00 \n2026-12-31 10:00 Ok\n";
        let v = parse(text);
        assert_eq!(v, vec![ev(2026, 12, 31, 10, 0, "Ok")]);
    }

    #[test]
    fn add_rejects_invalid_and_duplicates_and_sorts() {
        let mut list = Vec::new();
        assert!(add(&mut list, ev(2027, 1, 2, 9, 0, "B")));
        assert!(add(&mut list, ev(2027, 1, 1, 9, 0, "A")));
        assert!(!add(&mut list, ev(2027, 1, 1, 9, 0, "a")), "same time and title");
        assert!(!add(&mut list, ev(2026, 2, 30, 9, 0, "Bad")));
        assert!(!add(&mut list, ev(2027, 1, 3, 9, 0, "  ")));
        let titles: Vec<&str> = list.iter().map(|e| e.title.as_str()).collect();
        assert_eq!(titles, vec!["A", "B"]);
    }

    #[test]
    fn next_and_on_day() {
        let list = vec![
            ev(2026, 12, 31, 9, 0, "Past"),
            ev(2026, 12, 31, 15, 0, "Dentist"),
            ev(2027, 1, 1, 10, 0, "Standup"),
        ];
        assert_eq!(next(&list, NOW).unwrap().title, "Dentist");
        assert_eq!(next(&list, NOW + 120).unwrap().title, "Standup", "two hours later, the next day's event");
        assert_eq!(next(&list, NOW + 10_000_000), None);
        let today = on_day(&list, 2026, 12, 31);
        assert_eq!(today.iter().map(|e| e.title.as_str()).collect::<Vec<_>>(), vec!["Past", "Dentist"]);
        let jan1 = on_day(&list, 2027, 1, 1);
        assert_eq!(jan1.len(), 1);
    }

    #[test]
    fn reminder_window() {
        let e = ev(2026, 12, 31, 15, 0, "Dentist");
        assert!(!e.due_in(NOW, 5), "60 min before is outside a 5 min lead");
        assert!(!e.due_in(NOW + 54, 5), "6 min before is outside a 5 min lead");
        assert!(e.due_in(NOW + 55, 5), "5 min before");
        assert!(e.due_in(NOW + 59, 5), "1 min before");
        assert!(!e.due_in(NOW + 60, 5), "at the time is not 'ahead'");
        assert!(!e.due_in(NOW + 61, 5), "after the time");
    }

    #[test]
    fn draft_becomes_an_event_and_removes_by_index() {
        let d = crate::agenda::parse_quick_add("Dentist at 3pm tomorrow", (2026, 12, 31)).unwrap();
        let list_ev = from_draft(d);
        assert_eq!(list_ev.year, 2027);
        assert_eq!(list_ev.title, "Dentist");
        let mut list = vec![list_ev.clone(), ev(2027, 2, 1, 8, 0, "Later")];
        remove(&mut list, 0);
        remove(&mut list, 5);
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].title, "Later");
    }
}
