//! Home panel text: greeting with the user name, today line and event labels.

use crate::clock::{days_from_civil, weekday_sun0, MONTHS, MONTHS_SHORT, WEEKDAYS};
use crate::events::Event;

/// Greeting for the hour of the day (0..23).
pub fn greeting(hour: u16) -> &'static str {
    match hour {
        5..=11 => "Good morning",
        12..=17 => "Good afternoon",
        _ => "Good evening",
    }
}

/// "Good afternoon, Alex". An empty name gives just the greeting.
pub fn greeting_line(name: &str, hour: u16) -> String {
    let n = name.trim();
    if n.is_empty() {
        greeting(hour).to_string()
    } else {
        format!("{}, {}", greeting(hour), n)
    }
}

/// "Thursday, 31 December 2026"
pub fn date_line(y: i32, m: u32, d: u32) -> String {
    let wd = WEEKDAYS[(weekday_sun0(y, m, d) as usize).min(6)];
    let mon = MONTHS[(m as usize).saturating_sub(1).min(11)];
    format!("{}, {} {} {}", wd, d, mon, y)
}

/// Short day for an event: "Today 15:00", "Tomorrow 09:00", "Mon 5 Jan 09:00".
pub fn event_when(ev: &Event, today: (i32, u32, u32)) -> String {
    let time = format!("{:02}:{:02}", ev.hour, ev.minute);
    let base = days_from_civil(today.0, today.1, today.2);
    let day = days_from_civil(ev.year, ev.month, ev.day);
    if day == base {
        format!("Today {}", time)
    } else if day == base + 1 {
        format!("Tomorrow {}", time)
    } else {
        let wd = WEEKDAYS[(weekday_sun0(ev.year, ev.month, ev.day) as usize).min(6)];
        let short: String = wd.chars().take(3).collect();
        let mon = MONTHS_SHORT[(ev.month as usize).saturating_sub(1).min(11)];
        format!("{} {} {} {}", short, ev.day, mon, time)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ev(y: i32, m: u32, d: u32, h: u32, min: u32, t: &str) -> Event {
        Event { year: y, month: m, day: d, hour: h, minute: min, title: t.to_string() }
    }

    #[test]
    fn greetings_cover_the_day_and_use_the_name() {
        assert_eq!(greeting(5), "Good morning");
        assert_eq!(greeting(11), "Good morning");
        assert_eq!(greeting(12), "Good afternoon");
        assert_eq!(greeting(17), "Good afternoon");
        assert_eq!(greeting(18), "Good evening");
        assert_eq!(greeting(2), "Good evening");
        assert_eq!(greeting_line("Alex", 14), "Good afternoon, Alex");
        assert_eq!(greeting_line("  Alex  ", 9), "Good morning, Alex");
        assert_eq!(greeting_line("   ", 20), "Good evening");
    }

    #[test]
    fn date_line_reads_naturally() {
        assert_eq!(date_line(2026, 12, 31), "Thursday, 31 December 2026");
        assert_eq!(date_line(2027, 1, 1), "Friday, 1 January 2027");
    }

    #[test]
    fn event_labels_say_today_tomorrow_or_the_date() {
        let today = (2026, 12, 31);
        assert_eq!(event_when(&ev(2026, 12, 31, 15, 0, "Dentist"), today), "Today 15:00");
        assert_eq!(event_when(&ev(2027, 1, 1, 9, 5, "Standup"), today), "Tomorrow 09:05");
        assert_eq!(event_when(&ev(2027, 1, 4, 8, 0, "Review"), today), "Mon 4 Jan 08:00");
    }
}
