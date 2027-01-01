//! Quick-add event text: "Dentist at 3pm tomorrow" becomes a dated event.
//! Deliberately small: today, tomorrow, weekday names, and times with `:mm` or am/pm.

use crate::clock::{add_days, is_valid_date, minutes_since_midnight, weekday_mon0};

/// A date and time the user typed, before the reminder or calendar part uses it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EventDraft {
    pub title: String,
    pub year: i32,
    pub month: u32,
    pub day: u32,
    pub hour: u32,
    pub minute: u32,
}

fn ampm_of(token: &str) -> Option<bool> {
    match token {
        "am" | "a.m." => Some(false),
        "pm" | "p.m." => Some(true),
        _ => None,
    }
}

/// Hour for a 12-hour clock value with an optional am/pm. 24-hour when `pm` is None.
fn parse_hour(hour: u32, pm: Option<bool>) -> Option<u32> {
    match pm {
        None => {
            if hour < 24 {
                Some(hour)
            } else {
                None
            }
        }
        Some(false) => {
            if (1..=12).contains(&hour) {
                Some(hour % 12)
            } else {
                None
            }
        }
        Some(true) => {
            if (1..=12).contains(&hour) {
                Some(hour % 12 + 12)
            } else {
                None
            }
        }
    }
}

/// Parse a quick-add line. `today` is (year, month, day).
/// Returns `None` when there is no usable time or the title would be empty.
pub fn parse_quick_add(input: &str, today: (i32, u32, u32)) -> Option<EventDraft> {
    let lower = input.trim().to_lowercase();
    if lower.is_empty() {
        return None;
    }
    let raw_words: Vec<&str> = input.split_whitespace().collect();
    let words: Vec<String> = raw_words
        .iter()
        .map(|w| w.trim_matches(|c: char| matches!(c, ',' | '.' | '!' | '?')).to_lowercase())
        .collect();

    // ---- date ----
    let mut day_shift: Option<i64> = None;
    let mut date_words: Vec<usize> = Vec::new();
    for (i, w) in words.iter().enumerate() {
        if w == "today" {
            day_shift = Some(0);
            date_words.push(i);
            break;
        }
        if w == "tomorrow" || w == "tmrw" || w == "tomorow" {
            day_shift = Some(1);
            date_words.push(i);
            break;
        }
        if let Some(target) = weekday_of(w) {
            let cur = weekday_mon0(today.0, today.1, today.2) as i64;
            let delta = (target as i64 - cur).rem_euclid(7);
            day_shift = Some(delta);
            date_words.push(i);
            break;
        }
    }
    let (y, m, d) = add_days(today.0, today.1, today.2, day_shift.unwrap_or(0));
    if !is_valid_date(y, m, d) {
        return None;
    }

    // ---- time ----
    let mut found: Option<(u32, u32, Vec<usize>)> = None;
    for i in 0..words.len() {
        let w = &words[i];
        if date_words.contains(&i) {
            continue;
        }
        // An am/pm suffix may be attached to the number ("3pm", "9:30am").
        let (core, attached) = if let Some(h) = w.strip_suffix("am") {
            (h, Some(false))
        } else if let Some(h) = w.strip_suffix("pm") {
            (h, Some(true))
        } else {
            (w.as_str(), None)
        };
        if let Some((h, min)) = hhmm(core) {
            let mut used = vec![i];
            let pm = match attached {
                Some(p) => Some(p),
                None => words.get(i + 1).and_then(|t| ampm_of(t)).map(|p| {
                    used.push(i + 1);
                    p
                }),
            };
            if let Some(hour) = parse_hour(h, pm) {
                if minutes_since_midnight(hour, min).is_some() {
                    found = Some((hour, min, used));
                    break;
                }
            }
            continue;
        }
        // "3pm" / "3am"
        if attached.is_some() {
            if let Ok(h) = core.parse::<u32>() {
                if let Some(hour) = parse_hour(h, attached) {
                    found = Some((hour, 0, vec![i]));
                    break;
                }
            }
        }
        // "3 pm": a number, then am/pm as the next word.
        if let Ok(h) = w.parse::<u32>() {
            if let Some(ap) = words.get(i + 1).and_then(|t| ampm_of(t)) {
                if let Some(hour) = parse_hour(h, Some(ap)) {
                    found = Some((hour, 0, vec![i, i + 1]));
                    break;
                }
            }
        }
    }
    let (hour, minute, time_words) = found?;

    // ---- title: every word except the date, the time, and "at" before a time ----
    let mut title_parts: Vec<&str> = Vec::new();
    for (i, w) in words.iter().enumerate() {
        if date_words.contains(&i) || time_words.contains(&i) || w.is_empty() {
            continue;
        }
        if w == "at" && time_words.contains(&(i + 1)) {
            continue;
        }
        title_parts.push(raw_words[i].trim_matches(|c: char| matches!(c, ',' | '.' | '!' | '?')));
    }
    let title = title_parts.join(" ").trim().to_string();
    if title.is_empty() {
        return None;
    }
    Some(EventDraft { title, year: y, month: m, day: d, hour, minute })
}

/// 0 = Monday .. 6 = Sunday from a short or long weekday name.
fn weekday_of(w: &str) -> Option<u32> {
    match w {
        "mon" | "monday" => Some(0),
        "tue" | "tues" | "tuesday" => Some(1),
        "wed" | "wednesday" => Some(2),
        "thu" | "thur" | "thurs" | "thursday" => Some(3),
        "fri" | "friday" => Some(4),
        "sat" | "saturday" => Some(5),
        "sun" | "sunday" => Some(6),
        _ => None,
    }
}

/// "h:mm" or "hh:mm" -> (hour, minute).
fn hhmm(w: &str) -> Option<(u32, u32)> {
    let (h, m) = w.split_once(':')?;
    if h.is_empty() || h.len() > 2 || m.len() != 2 {
        return None;
    }
    let h: u32 = h.parse().ok()?;
    let m: u32 = m.parse().ok()?;
    if h < 24 && m < 60 {
        Some((h, m))
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Thursday 2026-12-31.
    const TODAY: (i32, u32, u32) = (2026, 12, 31);

    fn at(h: u32, m: u32) -> Option<(u32, u32)> {
        Some((h, m))
    }

    #[test]
    fn tomorrow_with_a_suffix_time() {
        let e = parse_quick_add("Dentist at 3pm tomorrow", TODAY).unwrap();
        assert_eq!(e.title, "Dentist");
        assert_eq!((e.year, e.month, e.day), (2027, 1, 1));
        assert_eq!((e.hour, e.minute), at(15, 0).unwrap());
    }

    #[test]
    fn today_with_colon_time_and_am() {
        let e = parse_quick_add("Standup 9:30 am", TODAY).unwrap();
        assert_eq!(e.title, "Standup");
        assert_eq!((e.year, e.month, e.day), TODAY);
        assert_eq!((e.hour, e.minute), at(9, 30).unwrap());
    }

    #[test]
    fn colon_time_without_ampm_is_24_hour() {
        let e = parse_quick_add("Call 18:45", TODAY).unwrap();
        assert_eq!(e.title, "Call");
        assert_eq!((e.hour, e.minute), at(18, 45).unwrap());
        let e = parse_quick_add("Lunch at 12:30", TODAY).unwrap();
        assert_eq!(e.title, "Lunch");
        assert_eq!((e.hour, e.minute), at(12, 30).unwrap());
    }

    #[test]
    fn attached_and_spaced_pm() {
        for line in ["Party 8pm", "Party 8 pm", "Party at 8pm", "Party at 8 pm"] {
            let e = parse_quick_add(line, TODAY).unwrap();
            assert_eq!(e.title, "Party", "{line}");
            assert_eq!((e.hour, e.minute), at(20, 0).unwrap(), "{line}");
        }
    }

    #[test]
    fn noon_and_midnight_edge_cases() {
        let e = parse_quick_add("Night 12am", TODAY).unwrap();
        assert_eq!((e.hour, e.minute), at(0, 0).unwrap());
        let e = parse_quick_add("Noon 12pm", TODAY).unwrap();
        assert_eq!((e.hour, e.minute), at(12, 0).unwrap());
    }

    #[test]
    fn weekday_means_the_next_one() {
        // Today is Thursday. Friday is tomorrow (2027-01-01).
        let e = parse_quick_add("Review 10:00 fri", TODAY).unwrap();
        assert_eq!(e.title, "Review");
        assert_eq!((e.year, e.month, e.day), (2027, 1, 1));
        assert_eq!((e.hour, e.minute), at(10, 0).unwrap());
        // Monday is 4 days later: 2027-01-04.
        let e = parse_quick_add("Sync 9:15 monday", TODAY).unwrap();
        assert_eq!((e.title.as_str(), e.year, e.month, e.day), ("Sync", 2027, 1, 4));
        // Thursday (today) stays today.
        let e = parse_quick_add("Standup 9:00 thursday", TODAY).unwrap();
        assert_eq!((e.year, e.month, e.day), TODAY);
    }

    #[test]
    fn line_without_a_time_is_not_an_event() {
        assert_eq!(parse_quick_add("Meeting tomorrow", TODAY), None);
        assert_eq!(parse_quick_add("Dentist at 3 tomorrow", TODAY), None, "a bare hour needs am/pm");
        assert_eq!(parse_quick_add("", TODAY), None);
        assert_eq!(parse_quick_add("3pm", TODAY), None, "no title");
        assert_eq!(parse_quick_add("Party 25:00", TODAY), None, "bad hour");
        assert_eq!(parse_quick_add("Party 10:99", TODAY), None, "bad minute");
    }

    #[test]
    fn title_keeps_the_users_words_and_drops_filler() {
        let e = parse_quick_add("Call mom about the car, at 5:30pm tomorrow!", TODAY).unwrap();
        assert_eq!(e.title, "Call mom about the car");
        assert_eq!((e.hour, e.minute, e.day), (17, 30, 1));
    }

    #[test]
    fn month_end_rolls_over() {
        // Tomorrow from Jan 31 is Feb 1.
        let e = parse_quick_add("Dentist 3pm tomorrow", (2027, 1, 31)).unwrap();
        assert_eq!((e.year, e.month, e.day), (2027, 2, 1));
    }
}
