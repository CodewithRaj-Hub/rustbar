//! Small answers for the launcher search line: arithmetic, percentages and
//! date sums ("today + 90"). No variables, no network.

use crate::clock::{add_days, civil_from_days, days_from_civil, MONTHS_SHORT};

/// Try to answer `input` like a calculator. Returns the text to show, or None
/// when the input is not a sum we understand.
pub fn evaluate(input: &str, today: (i32, u32, u32)) -> Option<String> {
    let text = input.trim().to_ascii_lowercase();
    if text.is_empty() {
        return None;
    }
    // "today + 90", "today-1", "+30 today"
    if let Some(ans) = date_sum(&text, today) {
        return Some(ans);
    }
    // "15% of 80"
    if let Some(ans) = percent_of(&text) {
        return Some(ans);
    }
    // Plain arithmetic: needs at least one operator so a bare word or number is not answered.
    let has_op = text.chars().any(|c| matches!(c, '+' | '-' | '*' | '/' | '%'));
    if !has_op {
        return None;
    }
    let value = Expr::new(&text).parse()?;
    Some(fmt_number(value))
}

fn fmt_number(v: f64) -> String {
    if (v - v.round()).abs() < 1e-9 {
        format!("{}", v.round() as i64)
    } else {
        let s = format!("{:.6}", v);
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    }
}

fn date_sum(text: &str, today: (i32, u32, u32)) -> Option<String> {
    let compact: String = text.chars().filter(|c| !c.is_whitespace()).collect();
    let (sign, rest) = if let Some(r) = compact.strip_prefix("today+") {
        (1i64, r)
    } else if let Some(r) = compact.strip_prefix("today-") {
        (-1i64, r)
    } else if let Some(r) = compact.strip_suffix("today") {
        // "90+today" / "90-today"
        if let Some(n) = r.strip_suffix('+') {
            let n: i64 = n.parse().ok()?;
            let (y, m, d) = add_days(today.0, today.1, today.2, n);
            return Some(fmt_date(y, m, d));
        }
        if let Some(n) = r.strip_suffix('-') {
            let n: i64 = n.parse().ok()?;
            let (y, m, d) = add_days(today.0, today.1, today.2, -n);
            return Some(fmt_date(y, m, d));
        }
        return None;
    } else {
        return None;
    };
    let n: i64 = rest.parse().ok()?;
    let delta = sign * n;
    let (y, m, d) = add_days(today.0, today.1, today.2, delta);
    Some(fmt_date(y, m, d))
}

fn fmt_date(y: i32, m: u32, d: u32) -> String {
    format!("{} {} {}", d, MONTHS_SHORT[(m as usize).saturating_sub(1).min(11)], y)
}

fn percent_of(text: &str) -> Option<String> {
    let (left, right) = text.split_once("%")?;
    let right = right.trim_start();
    let right = right.strip_prefix("of")?.trim();
    let pct: f64 = left.trim().parse().ok()?;
    let base: f64 = right.parse().ok()?;
    Some(fmt_number(pct / 100.0 * base))
}

/// Recursive descent over + - * / % and parentheses.
struct Expr<'a> {
    chars: Vec<char>,
    pos: usize,
    _src: &'a str,
}

impl<'a> Expr<'a> {
    fn new(s: &'a str) -> Self {
        Expr { chars: s.chars().filter(|c| !c.is_whitespace()).collect(), pos: 0, _src: s }
    }

    fn parse(&mut self) -> Option<f64> {
        let v = self.sum()?;
        if self.pos != self.chars.len() || !v.is_finite() {
            return None;
        }
        Some(v)
    }

    fn peek(&self) -> Option<char> {
        self.chars.get(self.pos).copied()
    }

    fn sum(&mut self) -> Option<f64> {
        let mut v = self.product()?;
        loop {
            match self.peek() {
                Some('+') => {
                    self.pos += 1;
                    v += self.product()?;
                }
                Some('-') => {
                    self.pos += 1;
                    v -= self.product()?;
                }
                _ => return Some(v),
            }
        }
    }

    fn product(&mut self) -> Option<f64> {
        let mut v = self.atom()?;
        loop {
            match self.peek() {
                Some('*') => {
                    self.pos += 1;
                    v *= self.atom()?;
                }
                Some('/') => {
                    self.pos += 1;
                    let d = self.atom()?;
                    if d == 0.0 {
                        return None;
                    }
                    v /= d;
                }
                Some('%') => {
                    self.pos += 1;
                    let d = self.atom()?;
                    if d == 0.0 {
                        return None;
                    }
                    v %= d;
                }
                _ => return Some(v),
            }
        }
    }

    fn atom(&mut self) -> Option<f64> {
        match self.peek()? {
            '(' => {
                self.pos += 1;
                let v = self.sum()?;
                if self.peek()? != ')' {
                    return None;
                }
                self.pos += 1;
                Some(v)
            }
            '-' => {
                self.pos += 1;
                Some(-self.atom()?)
            }
            '+' => {
                self.pos += 1;
                self.atom()
            }
            _ => {
                let start = self.pos;
                while let Some(c) = self.peek() {
                    if c.is_ascii_digit() || c == '.' {
                        self.pos += 1;
                    } else {
                        break;
                    }
                }
                if start == self.pos {
                    return None;
                }
                let s: String = self.chars[start..self.pos].iter().collect();
                s.parse::<f64>().ok()
            }
        }
    }
}

// Keep civil_from_days/days_from_civil linked through this module's imports.
#[allow(dead_code)]
fn _date_helpers(y: i32, m: u32, d: u32) -> (i32, u32, u32) {
    let n = days_from_civil(y, m, d);
    civil_from_days(n)
}

#[cfg(test)]
mod tests {
    use super::*;

    const TODAY: (i32, u32, u32) = (2026, 12, 31);

    fn ev(s: &str) -> Option<String> {
        evaluate(s, TODAY)
    }

    #[test]
    fn basic_arithmetic_with_precedence() {
        assert_eq!(ev("2+2").as_deref(), Some("4"));
        assert_eq!(ev("10 * 3 - 4").as_deref(), Some("26"));
        assert_eq!(ev("(1+2)*3").as_deref(), Some("9"));
        assert_eq!(ev("7/2").as_deref(), Some("3.5"));
        assert_eq!(ev("10 % 3").as_deref(), Some("1"));
        assert_eq!(ev("-5 + 8").as_deref(), Some("3"));
        assert_eq!(ev("1.5*2").as_deref(), Some("3"));
        assert_eq!(ev("2/3").as_deref(), Some("0.666667"));
    }

    #[test]
    fn nonsense_is_not_answered() {
        assert_eq!(ev(""), None);
        assert_eq!(ev("42"), None, "a bare number is not a sum");
        assert_eq!(ev("Dentist"), None);
        assert_eq!(ev("2+"), None);
        assert_eq!(ev("2/0"), None);
        assert_eq!(ev("(1+2"), None);
        assert_eq!(ev("2++)"), None);
    }

    #[test]
    fn date_sums() {
        assert_eq!(ev("today + 90").as_deref(), Some("31 Mar 2027"));
        assert_eq!(ev("today+90").as_deref(), Some("31 Mar 2027"));
        assert_eq!(ev("today - 1").as_deref(), Some("30 Dec 2026"));
        assert_eq!(ev("today + 0").as_deref(), Some("31 Dec 2026"));
        assert_eq!(ev("90 + today").as_deref(), Some("31 Mar 2027"));
        assert_eq!(ev("today + tomorrow"), None);
        assert_eq!(ev("today +"), None);
    }

    #[test]
    fn percentages() {
        assert_eq!(ev("15% of 80").as_deref(), Some("12"));
        assert_eq!(ev("50% of 25").as_deref(), Some("12.5"));
        assert_eq!(ev("100%of 7").as_deref(), Some("7"));
        assert_eq!(ev("15% of").as_deref(), None);
        assert_eq!(ev("x% of 8").as_deref(), None);
    }
}
