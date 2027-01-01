//! AI plan limits read from a local file (flat JSON object). No network.
//! Expected keys: `used`, `total` (or `limit`), optional `reset` (unix
//! seconds) or `reset_in` (minutes from now). Unknown keys are ignored.

#[derive(Clone, Debug, PartialEq)]
pub struct Limit {
    pub used: f64,
    pub total: f64,
    /// Minutes until reset, already clamped to >= 0.
    pub reset_min: Option<i64>,
}

impl Limit {
    /// Used share in percent, clamped 0..100. Total <= 0 gives 0.
    pub fn pct(&self) -> f64 {
        if self.total <= 0.0 {
            return 0.0;
        }
        ((self.used / self.total) * 100.0).clamp(0.0, 100.0)
    }

    /// Compare use with the share of the period already gone (0..1).
    /// +1 = more than 5 points ahead of a steady pace, -1 = more than 5 behind, 0 = on pace.
    pub fn pace(&self, elapsed_frac: f64) -> i8 {
        let expected = elapsed_frac.clamp(0.0, 1.0) * 100.0;
        let diff = self.pct() - expected;
        if diff > 5.0 {
            1
        } else if diff < -5.0 {
            -1
        } else {
            0
        }
    }
}

/// Find the number that follows `"key"` in a flat JSON object. Strings and
/// whitespace between the key, the colon and the number are allowed.
fn number_after(text: &str, key: &str) -> Option<f64> {
    let pat = format!("\"{}\"", key);
    let mut from = 0usize;
    while let Some(pos) = text[from..].find(&pat) {
        let mut i = from + pos + pat.len();
        let rest = &text[i..];
        let after = rest.trim_start();
        i += rest.len() - after.len();
        if let Some(r) = after.strip_prefix(':') {
            let num = r.trim_start();
            let end = num
                .char_indices()
                .find(|(idx, c)| {
                    !(c.is_ascii_digit() || *c == '.' || *c == '-' || (*c == '+' && *idx == 0) || (*c == 'e' || *c == 'E'))
                })
                .map(|(idx, _)| idx)
                .unwrap_or(num.len());
            if end > 0 {
                if let Ok(v) = num[..end].parse::<f64>() {
                    if v.is_finite() {
                        return Some(v);
                    }
                }
            }
        }
        from = i;
        if from >= text.len() {
            break;
        }
    }
    None
}

/// Read a limit from a flat JSON file's text. `now_unix_s` is the current time
/// in seconds. Returns None if `used` or a positive `total` is missing.
pub fn parse_limit_json(text: &str, now_unix_s: i64) -> Option<Limit> {
    let used = number_after(text, "used")?;
    let total = number_after(text, "total").or_else(|| number_after(text, "limit"))?;
    if !(total > 0.0) || used < 0.0 {
        return None;
    }
    let reset_min = if let Some(at) = number_after(text, "reset") {
        Some(((at as i64 - now_unix_s) / 60).max(0))
    } else {
        number_after(text, "reset_in").map(|m| (m as i64).max(0))
    };
    Some(Limit { used, total, reset_min })
}

/// Text for the bar ring or pill: "43%".
pub fn pct_label(l: &Limit) -> String {
    format!("{}%", l.pct().round() as i64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_used_total_and_reset() {
        let text = r#"{"used": 43, "total": 100, "reset": 1800003600}"#;
        let l = parse_limit_json(text, 1_800_000_000).unwrap();
        assert_eq!(l.used, 43.0);
        assert_eq!(l.total, 100.0);
        assert_eq!(l.reset_min, Some(60));
        assert_eq!(pct_label(&l), "43%");
    }

    #[test]
    fn limit_alias_and_reset_in_minutes() {
        let l = parse_limit_json("{\n  \"used\": 12.5,\n  \"limit\": 50,\n  \"reset_in\": 90\n}", 0).unwrap();
        assert_eq!(l.total, 50.0);
        assert_eq!(l.reset_min, Some(90));
        assert_eq!(l.pct(), 25.0);
    }

    #[test]
    fn past_reset_is_zero_and_missing_reset_is_none() {
        let l = parse_limit_json(r#"{"used": 1, "total": 2, "reset": 50}"#, 1000).unwrap();
        assert_eq!(l.reset_min, Some(0));
        let l = parse_limit_json(r#"{"used": 1, "total": 2}"#, 1000).unwrap();
        assert_eq!(l.reset_min, None);
    }

    #[test]
    fn bad_or_missing_values_give_none() {
        assert!(parse_limit_json("{}", 0).is_none());
        assert!(parse_limit_json(r#"{"used": 5}"#, 0).is_none());
        assert!(parse_limit_json(r#"{"total": 10}"#, 0).is_none());
        assert!(parse_limit_json(r#"{"used": 5, "total": 0}"#, 0).is_none());
        assert!(parse_limit_json(r#"{"used": -1, "total": 10}"#, 0).is_none());
        assert!(parse_limit_json("not json", 0).is_none());
        assert!(parse_limit_json("", 0).is_none());
    }

    #[test]
    fn pct_is_clamped() {
        let over = Limit { used: 150.0, total: 100.0, reset_min: None };
        assert_eq!(over.pct(), 100.0);
        let zero = Limit { used: 5.0, total: 0.0, reset_min: None };
        assert_eq!(zero.pct(), 0.0);
    }

    #[test]
    fn pace_compares_use_with_elapsed_time() {
        let l = Limit { used: 80.0, total: 100.0, reset_min: None };
        assert_eq!(l.pace(0.5), 1, "80% used at half time is ahead");
        assert_eq!(l.pace(0.8), 0, "on pace");
        assert_eq!(l.pace(0.9), -1, "behind");
        assert_eq!(l.pace(2.0), -1, "elapsed clamped to 1");
        assert_eq!(l.pace(-1.0), 1, "elapsed clamped to 0");
    }

    #[test]
    fn key_match_needs_exact_quotes() {
        // "unused" must not count as "used".
        let l = parse_limit_json(r#"{"unused": 9, "used": 3, "total": 10}"#, 0).unwrap();
        assert_eq!(l.used, 3.0);
        assert!(parse_limit_json(r#"{"xused": 9, "total": 10}"#, 0).is_none());
    }
}
