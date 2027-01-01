//! Launcher search: ranking of names, typo tolerance, wrong keyboard layout
//! letters, pinned/history order, and local "bang" words (timer, stopwatch, sum).

use crate::expr;
use crate::timer;

/// What kind of thing an entry is. (Only names are ranked here; opening one is
/// the shell's work.)
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EntryKind {
    App,
    Game,
    Tool,
    Setting,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    /// Stable id, also used in the history file (for example a shortcut path).
    pub id: String,
    pub name: String,
    pub kind: EntryKind,
}

/// Local commands typed into the search line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Bang {
    Timer(u64),
    Stopwatch,
    Sum(String),
}

/// Parse a "bang" word. Returns None for an ordinary search line.
pub fn bang(input: &str) -> Option<Bang> {
    let s = input.trim();
    let lower = s.to_ascii_lowercase();
    if lower == "stopwatch" {
        return Some(Bang::Stopwatch);
    }
    if let Some(rest) = lower.strip_prefix("timer") {
        if rest.is_empty() || rest.starts_with(char::is_whitespace) {
            if let Some(ms) = timer::parse_duration(rest) {
                return Some(Bang::Timer(ms));
            }
        }
    }
    if let Some(rest) = lower.strip_prefix("sum ") {
        let rest = rest.trim();
        if !rest.is_empty() {
            return Some(Bang::Sum(rest.to_string()));
        }
    }
    None
}

/// Answer a bang if it is a calculator sum. `today` is the current date.
pub fn bang_answer(b: &Bang, today: (i32, u32, u32)) -> Option<String> {
    match b {
        Bang::Sum(expr_text) => expr::evaluate(expr_text, today),
        Bang::Timer(_) => Some("Start timer".to_string()),
        Bang::Stopwatch => Some("Start stopwatch".to_string()),
    }
}

/// English and Russian keyboard rows, letter by letter.
const EN: &str = "`qwertyuiop[]asdfghjkl;'zxcvbnm,.";
const RU: &str = "ёйцукенгшщзхъфывапролджэячсмитьбю";

fn map_layout(s: &str, from: &str, to: &str) -> Option<String> {
    let src: Vec<char> = from.chars().collect();
    let dst: Vec<char> = to.chars().collect();
    let mut out = String::new();
    let mut changed = false;
    for c in s.chars() {
        let lc = c.to_lowercase().next().unwrap_or(c);
        if let Some(i) = src.iter().position(|&x| x == lc) {
            let m = dst[i];
            out.push(if c.is_uppercase() { m.to_uppercase().next().unwrap_or(m) } else { m });
            changed = true;
        } else {
            out.push(c);
        }
    }
    if changed {
        Some(out)
    } else {
        None
    }
}

/// The query as it would read if it was typed on the other keyboard layout.
pub fn layout_switch(q: &str) -> Option<String> {
    map_layout(q, EN, RU).or_else(|| map_layout(q, RU, EN))
}

/// Optimal string alignment distance (Levenshtein + adjacent swaps), capped:
/// returns `max + 1` as soon as it is clear the distance is above `max`.
pub fn osa(a: &str, b: &str, max: usize) -> usize {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    let (n, m) = (a.len(), b.len());
    if n.abs_diff(m) > max {
        return max + 1;
    }
    let mut d = vec![vec![0usize; m + 1]; n + 1];
    for i in 0..=n {
        d[i][0] = i;
    }
    for j in 0..=m {
        d[0][j] = j;
    }
    for i in 1..=n {
        for j in 1..=m {
            let cost = if a[i - 1] == b[j - 1] { 0 } else { 1 };
            let mut v = (d[i - 1][j] + 1).min(d[i][j - 1] + 1).min(d[i - 1][j - 1] + cost);
            if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] {
                v = v.min(d[i - 2][j - 2] + 1);
            }
            d[i][j] = v;
        }
    }
    d[n][m]
}

/// Score how well `query` matches `name`. Higher is better, None = no match.
/// One typo is accepted in names from 4 letters up; one keyboard-layout switch
/// is tried for every query.
pub fn score(query: &str, name: &str) -> Option<i32> {
    let q = query.trim().to_lowercase();
    if q.is_empty() {
        return None;
    }
    if let Some(s) = score_plain(&q, name) {
        return Some(s);
    }
    if let Some(alt) = layout_switch(&q) {
        if let Some(s) = score_plain(&alt.to_lowercase(), name) {
            // Slightly below a direct match of the same kind.
            return Some(s - 50);
        }
    }
    None
}

fn score_plain(q: &str, name: &str) -> Option<i32> {
    let n = name.to_lowercase();
    if n == q {
        return Some(1000);
    }
    if n.starts_with(q) {
        return Some(800 - (n.len() as i32 - q.len() as i32).min(150));
    }
    if n.split(|c: char| !c.is_alphanumeric()).any(|w| !w.is_empty() && w.starts_with(q)) {
        return Some(600 - (n.len() as i32 - q.len() as i32).min(150));
    }
    if n.contains(q) {
        return Some(400);
    }
    // Typo tolerance for short-ish queries: one wrong letter or swap, on the
    // whole name or the start of a word.
    if q.chars().count() >= 4 {
        let qn = q.chars().count();
        if osa(q, &n, 1) <= 1 {
            return Some(300);
        }
        for w in n.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()) {
            if w.chars().count() >= qn && osa(q, &w[..w.char_indices().nth(qn).map_or(w.len(), |(i, _)| i)], 1) <= 1 {
                return Some(280);
            }
        }
    }
    None
}

/// Rank entry indices for a query. History ids that match come first (the most
/// recent one first), then by score, then by name. Entries that do not match
/// are left out.
pub fn rank(query: &str, entries: &[Entry], history: &[String]) -> Vec<usize> {
    let q = query.trim();
    if q.is_empty() {
        return Vec::new();
    }
    let mut hits: Vec<(usize, i32)> = Vec::new();
    for (i, e) in entries.iter().enumerate() {
        if let Some(mut s) = score(q, &e.name) {
            if let Some(pos) = history.iter().position(|h| h == &e.id) {
                // Chosen before for these letters: push towards the top, keep earlier picks higher.
                s += 200 - (pos as i32).min(150);
            }
            hits.push((i, s));
        }
    }
    hits.sort_by(|a, b| {
        b.1.cmp(&a.1)
            .then_with(|| entries[a.0].name.to_lowercase().cmp(&entries[b.0].name.to_lowercase()))
    });
    hits.into_iter().map(|(i, _)| i).collect()
}

/// Remember a chosen entry in the history (most recent first, capped, no duplicates).
pub fn remember(history: &mut Vec<String>, id: &str) {
    const MAX: usize = 400;
    history.retain(|h| h != id);
    history.insert(0, id.to_string());
    history.truncate(MAX);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(id: &str, name: &str) -> Entry {
        Entry { id: id.to_string(), name: name.to_string(), kind: EntryKind::App }
    }

    #[test]
    fn match_quality_order() {
        let exact = score("notepad", "Notepad").unwrap();
        let prefix = score("note", "Notepad").unwrap();
        let word = score("calc", "Windows Calculator").unwrap();
        let sub = score("pad", "Notepad").unwrap();
        assert!(exact > prefix && prefix > word && word > sub, "{exact} {prefix} {word} {sub}");
        assert_eq!(score("xyz", "Notepad"), None);
        assert_eq!(score("", "Notepad"), None);
    }

    #[test]
    fn typo_and_transposition_score_but_below_prefix() {
        let typo = score("notpad", "Notepad").unwrap();
        let swap = score("notepda", "Notepad");
        assert!(typo < score("not", "Notepad").unwrap());
        assert!(typo > 0);
        assert!(swap.is_some(), "adjacent swap accepted");
        // Short queries (< 4) do not accept typos.
        assert_eq!(score("nte", "Note"), None);
        // Two wrong letters are too far.
        assert_eq!(score("nptxad", "Notepad"), None);
    }

    #[test]
    fn wrong_keyboard_layout_still_matches() {
        // "кгые" is "rust" typed with the Russian layout (r=к, u=г, s=ы, t=е).
        assert_eq!(layout_switch("кгые").as_deref(), Some("rust"));
        assert!(score("кгые", "Rust").is_some());
        assert!(score("кгые", "Rust").unwrap() < score("rust", "Rust").unwrap());
    }

    #[test]
    fn rank_uses_history_and_name_order() {
        let entries = vec![entry("a", "Notepad"), entry("b", "Notes"), entry("c", "Calculator")];
        let mut history = Vec::new();
        remember(&mut history, "b");
        let r = rank("not", &entries, &history);
        assert_eq!(r, vec![1, 0], "previous pick first, then the other match");
        let r = rank("calc", &entries, &history);
        assert_eq!(r, vec![2]);
        assert!(rank("zzz", &entries, &history).is_empty());
        assert!(rank("", &entries, &history).is_empty());
    }

    #[test]
    fn remember_keeps_newest_first_capped() {
        let mut h = Vec::new();
        remember(&mut h, "a");
        remember(&mut h, "b");
        remember(&mut h, "a");
        assert_eq!(h, vec!["a".to_string(), "b".to_string()]);
        for i in 0..500 {
            remember(&mut h, &format!("x{i}"));
        }
        assert_eq!(h.len(), 400);
        assert_eq!(h[0], "x499");
    }

    #[test]
    fn bang_words() {
        assert_eq!(bang("timer 10"), Some(Bang::Timer(600_000)));
        assert_eq!(bang("Timer 1h30m"), Some(Bang::Timer(5_400_000)));
        assert_eq!(bang("stopwatch"), Some(Bang::Stopwatch));
        assert_eq!(bang("sum 2+2"), Some(Bang::Sum("2+2".into())));
        assert_eq!(bang("timer"), None);
        assert_eq!(bang("timer xyz"), None);
        assert_eq!(bang("time 10"), None);
        assert_eq!(bang("sum"), None);
        assert_eq!(bang("stopwatch app"), None);
    }

    #[test]
    fn bang_answers() {
        let today = (2026, 12, 31);
        let sum = bang("sum today + 90").unwrap();
        assert_eq!(bang_answer(&sum, today).as_deref(), Some("31 Mar 2027"));
        let sum = bang("sum 15% of 80").unwrap();
        assert_eq!(bang_answer(&sum, today).as_deref(), Some("12"));
        assert_eq!(bang_answer(&bang("timer 10").unwrap(), today).as_deref(), Some("Start timer"));
        let bad = Bang::Sum("hello".into());
        assert_eq!(bang_answer(&bad, today), None);
    }
}
