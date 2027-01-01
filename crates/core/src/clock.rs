//! Clock text and calendar math that does not need Windows.

pub const MONTHS: [&str; 12] = [
    "January", "February", "March", "April", "May", "June", "July", "August", "September",
    "October", "November", "December",
];
pub const MONTHS_SHORT: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];
pub const WEEKDAYS: [&str; 7] = [
    "Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday",
];

/// Clock text in 24-hour or 12-hour form, with or without seconds.
pub fn fmt_clock(h: u16, m: u16, s: u16, clock24: bool, secs: bool) -> String {
    if clock24 {
        if secs {
            format!("{:02}:{:02}:{:02}", h, m, s)
        } else {
            format!("{:02}:{:02}", h, m)
        }
    } else {
        let h12 = if h % 12 == 0 { 12 } else { h % 12 };
        let ampm = if h < 12 { "AM" } else { "PM" };
        if secs {
            format!("{}:{:02}:{:02} {}", h12, m, s, ampm)
        } else {
            format!("{}:{:02} {}", h12, m, ampm)
        }
    }
}

/// Days since 1970-01-01 for a civil date (Howard Hinnant's algorithm).
pub const fn days_from_civil(y: i32, m: u32, d: u32) -> i64 {
    let y = if m <= 2 { y - 1 } else { y } as i64;
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = (m as i64 + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d as i64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}

/// Civil date `(year, month, day)` for days since 1970-01-01.
pub fn civil_from_days(days: i64) -> (i32, u32, u32) {
    let z = days + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    ((if m <= 2 { y + 1 } else { y }) as i32, m as u32, d as u32)
}

/// Add (or subtract) whole days to a date.
pub fn add_days(y: i32, m: u32, d: u32, delta: i64) -> (i32, u32, u32) {
    civil_from_days(days_from_civil(y, m, d) + delta)
}

/// Minutes since midnight, or None when the time does not exist.
pub fn minutes_since_midnight(hour: u32, minute: u32) -> Option<u32> {
    if hour < 24 && minute < 60 {
        Some(hour * 60 + minute)
    } else {
        None
    }
}

/// True when the date is a real calendar date (month 1..12, day 1..days_in_month).
pub fn is_valid_date(y: i32, m: u32, d: u32) -> bool {
    (1..=12).contains(&m) && d >= 1 && d <= days_in_month(y, m)
}

/// 0 = Monday .. 6 = Sunday
pub fn weekday_mon0(y: i32, m: u32, d: u32) -> u32 {
    let days = days_from_civil(y, m, d);
    let sun0 = (days + 4).rem_euclid(7); // 1970-01-01 was Thursday
    ((sun0 + 6) % 7) as u32
}

/// 0 = Sunday .. 6 = Saturday
pub fn weekday_sun0(y: i32, m: u32, d: u32) -> u32 {
    let days = days_from_civil(y, m, d);
    ((days + 4).rem_euclid(7)) as u32
}

pub fn is_leap(y: i32) -> bool {
    (y % 4 == 0 && y % 100 != 0) || y % 400 == 0
}

pub fn days_in_month(y: i32, m: u32) -> u32 {
    match m {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if is_leap(y) {
                29
            } else {
                28
            }
        }
        _ => 30,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clock_formats() {
        assert_eq!(fmt_clock(9, 5, 7, true, false), "09:05");
        assert_eq!(fmt_clock(9, 5, 7, true, true), "09:05:07");
        assert_eq!(fmt_clock(0, 0, 0, false, false), "12:00 AM");
        assert_eq!(fmt_clock(12, 30, 0, false, false), "12:30 PM");
        assert_eq!(fmt_clock(23, 59, 59, false, true), "11:59:59 PM");
    }

    #[test]
    fn known_dates() {
        assert_eq!(days_from_civil(1970, 1, 1), 0);
        // 2026-12-31 is a Thursday.
        assert_eq!(weekday_mon0(2026, 12, 31), 3);
        assert_eq!(weekday_sun0(2026, 12, 31), 4);
        // 2024-02-29 (leap) is a Thursday.
        assert_eq!(weekday_mon0(2024, 2, 29), 3);
        // 2025-01-01 is a Wednesday.
        assert_eq!(weekday_mon0(2025, 1, 1), 2);
    }

    #[test]
    fn month_lengths_and_leap_years() {
        assert_eq!(days_in_month(2024, 2), 29);
        assert_eq!(days_in_month(2025, 2), 28);
        assert_eq!(days_in_month(2000, 2), 29);
        assert_eq!(days_in_month(1900, 2), 28);
        assert_eq!(days_in_month(2026, 4), 30);
        assert_eq!(days_in_month(2026, 12), 31);
        assert!(is_leap(2024) && !is_leap(2026));
    }

    #[test]
    fn civil_round_trip() {
        for &(y, m, d) in &[(1970, 1, 1), (2000, 2, 29), (2024, 2, 29), (2026, 12, 31), (2027, 1, 1), (1999, 12, 31)] {
            assert_eq!(civil_from_days(days_from_civil(y, m, d)), (y, m, d));
        }
    }

    #[test]
    fn adding_days_crosses_months_years_and_leap_days() {
        assert_eq!(add_days(2026, 12, 31, 1), (2027, 1, 1));
        assert_eq!(add_days(2026, 2, 28, 1), (2026, 3, 1));
        assert_eq!(add_days(2024, 2, 28, 1), (2024, 2, 29));
        assert_eq!(add_days(2024, 3, 1, -1), (2024, 2, 29));
        assert_eq!(add_days(2026, 1, 1, 364), (2026, 12, 31));
    }

    #[test]
    fn dates_and_times_are_validated() {
        assert!(is_valid_date(2026, 12, 31));
        assert!(!is_valid_date(2026, 2, 29));
        assert!(is_valid_date(2024, 2, 29));
        assert!(!is_valid_date(2026, 13, 1));
        assert_eq!(minutes_since_midnight(9, 30), Some(570));
        assert_eq!(minutes_since_midnight(24, 0), None);
        assert_eq!(minutes_since_midnight(12, 60), None);
    }

    #[test]
    fn names_are_complete() {
        assert_eq!(MONTHS.len(), 12);
        assert_eq!(MONTHS_SHORT.len(), 12);
        assert_eq!(WEEKDAYS.len(), 7);
        assert_eq!(WEEKDAYS[0], "Sunday");
    }
}
