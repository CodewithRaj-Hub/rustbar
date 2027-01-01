//! Timers and a stopwatch: pure countdown/count-up math.
//! A timer counts down to zero; a stopwatch counts up. Focus is an ordinary timer.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Timer,
    Stopwatch,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Clock {
    pub kind: Kind,
    /// Length for a timer (milliseconds). Ignored for a stopwatch.
    pub length_ms: u64,
    /// Value at the moment the clock was last started (remaining for a timer,
    /// elapsed for a stopwatch).
    pub base_ms: i64,
    /// Monotonic time when it was started; None while paused.
    pub started_at: Option<u64>,
}

impl Clock {
    /// A timer that waits `minutes` minutes.
    pub fn timer_minutes(minutes: u64) -> Self {
        let length_ms = minutes.saturating_mul(60_000);
        Clock { kind: Kind::Timer, length_ms, base_ms: length_ms as i64, started_at: None }
    }

    /// A timer from a duration in milliseconds (at least 1 second).
    pub fn timer_ms(ms: u64) -> Self {
        let length_ms = ms.max(1000);
        Clock { kind: Kind::Timer, length_ms, base_ms: length_ms as i64, started_at: None }
    }

    pub fn stopwatch() -> Self {
        Clock { kind: Kind::Stopwatch, length_ms: 0, base_ms: 0, started_at: None }
    }

    pub fn running(&self) -> bool {
        self.started_at.is_some()
    }

    /// Current value in milliseconds: remaining (timer, never below 0) or
    /// elapsed (stopwatch).
    pub fn value_ms(&self, now_ms: u64) -> i64 {
        let moved = self.started_at.map_or(0, |s| now_ms.saturating_sub(s) as i64);
        match self.kind {
            Kind::Timer => (self.base_ms - moved).max(0),
            Kind::Stopwatch => self.base_ms + moved,
        }
    }

    pub fn start(&mut self, now_ms: u64) {
        if self.started_at.is_none() {
            self.started_at = Some(now_ms);
        }
    }

    pub fn pause(&mut self, now_ms: u64) {
        if let Some(s) = self.started_at.take() {
            let moved = now_ms.saturating_sub(s) as i64;
            match self.kind {
                Kind::Timer => self.base_ms = (self.base_ms - moved).max(0),
                Kind::Stopwatch => self.base_ms += moved,
            }
        }
    }

    /// Back to the start, paused.
    pub fn reset(&mut self) {
        self.started_at = None;
        self.base_ms = match self.kind {
            Kind::Timer => self.length_ms as i64,
            Kind::Stopwatch => 0,
        };
    }

    /// True when a running timer has reached zero.
    pub fn is_done(&self, now_ms: u64) -> bool {
        self.kind == Kind::Timer && self.value_ms(now_ms) == 0
    }

    /// "MM:SS", or "H:MM:SS" from one hour up.
    pub fn label(&self, now_ms: u64) -> String {
        fmt_ms(self.value_ms(now_ms))
    }
}

/// "MM:SS", or "H:MM:SS" from one hour up. Rounds up to the next second for
/// countdowns? No: plain truncation of milliseconds to whole seconds.
pub fn fmt_ms(ms: i64) -> String {
    let secs = (ms.max(0) / 1000) as u64;
    let (h, m, s) = (secs / 3600, (secs % 3600) / 60, secs % 60);
    if h > 0 {
        format!("{}:{:02}:{:02}", h, m, s)
    } else {
        format!("{:02}:{:02}", m, s)
    }
}

/// Parse a short duration like the launcher's "timer 10":
/// a bare number is minutes; `90s`, `2m`, `1h`, `1h30m`, `1h 30m` also work.
pub fn parse_duration(input: &str) -> Option<u64> {
    let s = input.trim().to_ascii_lowercase();
    if s.is_empty() {
        return None;
    }
    if let Ok(n) = s.parse::<u64>() {
        return if n > 0 && n <= 24 * 60 { Some(n * 60_000) } else { None };
    }
    let mut total_secs: u64 = 0;
    let mut num: Option<u64> = None;
    let mut any = false;
    for ch in s.chars() {
        if ch.is_ascii_digit() {
            num = Some(num.unwrap_or(0) * 10 + ch.to_digit(10)? as u64);
        } else if ch.is_whitespace() {
            continue;
        } else {
            let n = num.take()?;
            let mult = match ch {
                's' => 1,
                'm' => 60,
                'h' => 3600,
                _ => return None,
            };
            total_secs = total_secs.checked_add(n.checked_mul(mult)?)?;
            any = true;
        }
    }
    if num.is_some() {
        return None; // trailing digits without a unit
    }
    if !any || total_secs == 0 || total_secs > 24 * 3600 {
        return None;
    }
    Some(total_secs * 1000)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn timer_counts_down_pauses_and_resets() {
        let mut c = Clock::timer_minutes(10);
        assert!(!c.running());
        assert_eq!(c.value_ms(0), 600_000);
        c.start(1000);
        assert_eq!(c.value_ms(1000), 600_000);
        assert_eq!(c.value_ms(1000 + 61_500), 600_000 - 61_500);
        c.pause(1000 + 61_500);
        assert_eq!(c.value_ms(999_999), 600_000 - 61_500, "paused keeps value");
        c.start(200_000);
        assert_eq!(c.value_ms(200_000 + 500), 600_000 - 62_000);
        c.reset();
        assert!(!c.running());
        assert_eq!(c.value_ms(0), 600_000);
    }

    #[test]
    fn timer_stops_at_zero_and_reports_done() {
        let mut c = Clock::timer_ms(3000);
        c.start(0);
        assert!(!c.is_done(2999));
        assert_eq!(c.value_ms(4000), 0, "never negative");
        assert!(c.is_done(3000));
        assert_eq!(c.label(1000), "00:02");
        assert_eq!(c.label(3000), "00:00");
        c.pause(10_000);
        assert!(c.is_done(20_000), "paused at zero stays done");
    }

    #[test]
    fn stopwatch_counts_up_and_keeps_time_across_pauses() {
        let mut c = Clock::stopwatch();
        assert_eq!(c.value_ms(0), 0);
        c.start(1000);
        c.pause(4000);
        assert_eq!(c.value_ms(9999), 3000);
        c.start(10_000);
        assert_eq!(c.value_ms(12_500), 5500);
        assert!(!c.is_done(12_500), "a stopwatch is never done");
        c.reset();
        assert_eq!(c.value_ms(99_999), 0);
    }

    #[test]
    fn labels_switch_to_hours() {
        assert_eq!(fmt_ms(0), "00:00");
        assert_eq!(fmt_ms(59_999), "00:59");
        assert_eq!(fmt_ms(60_000), "01:00");
        assert_eq!(fmt_ms(3_599_000), "59:59");
        assert_eq!(fmt_ms(3_600_000), "1:00:00");
        assert_eq!(fmt_ms(-5), "00:00");
    }

    #[test]
    fn duration_parsing() {
        assert_eq!(parse_duration("10"), Some(600_000), "bare number is minutes");
        assert_eq!(parse_duration("1"), Some(60_000));
        assert_eq!(parse_duration("90s"), Some(90_000));
        assert_eq!(parse_duration("2m"), Some(120_000));
        assert_eq!(parse_duration("1h"), Some(3_600_000));
        assert_eq!(parse_duration("1h30m"), Some(5_400_000));
        assert_eq!(parse_duration("1h 30m"), Some(5_400_000));
        assert_eq!(parse_duration("2m30s"), Some(150_000));
        assert_eq!(parse_duration(""), None);
        assert_eq!(parse_duration("0"), None);
        assert_eq!(parse_duration("0s"), None);
        assert_eq!(parse_duration("10x"), None);
        assert_eq!(parse_duration("1h30"), None, "trailing number without unit");
        assert_eq!(parse_duration("99h"), None, "too long");
        assert_eq!(parse_duration("abc"), None);
    }
}
