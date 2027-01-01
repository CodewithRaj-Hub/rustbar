//! Clipboard history rules: what is kept, in which order, and the text form on disk.
//! Reading and writing the real clipboard is the platform layer's work.

/// How many clips are kept.
pub const MAX_CLIPS: usize = 30;
/// Longer text is not remembered.
pub const MAX_CLIP_LEN: usize = 50_000;

/// Keep the list newest first, with no duplicates.
/// Empty (or blank) text and text longer than `MAX_CLIP_LEN` are ignored.
pub fn push(list: &mut Vec<String>, text: String) {
    if text.trim().is_empty() || text.len() > MAX_CLIP_LEN {
        return;
    }
    list.retain(|c| c != &text);
    list.insert(0, text);
    list.truncate(MAX_CLIPS);
}

fn escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 4);
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => {}
            _ => out.push(c),
        }
    }
    out
}

fn unescape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut it = s.chars();
    while let Some(c) = it.next() {
        if c == '\\' {
            match it.next() {
                Some('n') => out.push('\n'),
                Some('\\') => out.push('\\'),
                Some(o) => {
                    out.push('\\');
                    out.push(o);
                }
                None => out.push('\\'),
            }
        } else {
            out.push(c);
        }
    }
    out
}

/// Write the list as one clip per line. Newlines inside a clip become `\n`,
/// backslashes become `\\`.
pub fn serialize(list: &[String]) -> String {
    let mut text = String::new();
    for c in list.iter().take(MAX_CLIPS) {
        text.push_str(&escape(c));
        text.push('\n');
    }
    text
}

/// Read the list back. At most `MAX_CLIPS` entries. Blank lines are skipped.
pub fn parse(text: &str) -> Vec<String> {
    let mut v = Vec::new();
    for line in text.lines() {
        if !line.is_empty() {
            v.push(unescape(line));
        }
        if v.len() >= MAX_CLIPS {
            break;
        }
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn newest_first_no_duplicates_and_capped() {
        let mut list = Vec::new();
        push(&mut list, "a".into());
        push(&mut list, "b".into());
        push(&mut list, "a".into());
        assert_eq!(list, vec!["a".to_string(), "b".to_string()]);
        for i in 0..100 {
            push(&mut list, format!("item {i}"));
        }
        assert_eq!(list.len(), MAX_CLIPS);
        assert_eq!(list[0], "item 99");
    }

    #[test]
    fn empty_and_oversized_are_ignored() {
        let mut list = vec!["keep".to_string()];
        push(&mut list, "   \n ".into());
        push(&mut list, "x".repeat(MAX_CLIP_LEN + 1));
        assert_eq!(list, vec!["keep".to_string()]);
    }

    #[test]
    fn line_format_round_trip() {
        let list = vec![
            "plain".to_string(),
            "two\nlines".to_string(),
            "back\\slash".to_string(),
            "crlf\nend".to_string(),
        ];
        let text = serialize(&list);
        assert_eq!(text.lines().count(), 4, "one clip per line");
        assert_eq!(parse(&text), list);
    }

    #[test]
    fn parse_skips_blank_lines_and_caps() {
        let text = "a\n\nb\nc";
        assert_eq!(parse(text), vec!["a".to_string(), "b".to_string(), "c".to_string()]);
        let many: String = (0..50).map(|i| format!("l{i}\n")).collect();
        assert_eq!(parse(&many).len(), MAX_CLIPS);
    }
}
