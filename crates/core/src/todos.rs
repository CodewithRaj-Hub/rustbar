//! To-do list rules and its small text file (`todos.txt`, one item per line).

/// Most items kept; adding more is ignored.
pub const MAX_TODOS: usize = 500;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Todo {
    pub text: String,
    pub done: bool,
}

/// Read `todos.txt`: `[x] text` is done, `[ ] text` or a plain line is open.
/// Blank lines are skipped. Later duplicates of the same text are dropped.
pub fn parse(text: &str) -> Vec<Todo> {
    let mut out: Vec<Todo> = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let (done, rest) = if let Some(r) = line.strip_prefix("[x]").or_else(|| line.strip_prefix("[X]")) {
            (true, r)
        } else if let Some(r) = line.strip_prefix("[ ]") {
            (false, r)
        } else {
            (false, line)
        };
        let title = rest.trim();
        if title.is_empty() || out.iter().any(|t| t.text == title) {
            continue;
        }
        out.push(Todo { text: title.to_string(), done });
        if out.len() >= MAX_TODOS {
            break;
        }
    }
    out
}

/// One item per line, in order.
pub fn render(list: &[Todo]) -> String {
    let mut s = String::new();
    for t in list.iter().take(MAX_TODOS) {
        s.push_str(if t.done { "[x] " } else { "[ ] " });
        s.push_str(&t.text.replace('\n', " "));
        s.push('\n');
    }
    s
}

/// Add an open item. Empty text is ignored; an item already open with the same
/// text (any case) is not added twice. Returns true when it was added.
pub fn add(list: &mut Vec<Todo>, text: &str) -> bool {
    let title = text.trim();
    if title.is_empty() || title.len() > 500 || list.len() >= MAX_TODOS {
        return false;
    }
    if list.iter().any(|t| !t.done && t.text.eq_ignore_ascii_case(title)) {
        return false;
    }
    list.push(Todo { text: title.to_string(), done: false });
    true
}

pub fn toggle(list: &mut [Todo], index: usize) {
    if let Some(t) = list.get_mut(index) {
        t.done = !t.done;
    }
}

pub fn remove(list: &mut Vec<Todo>, index: usize) {
    if index < list.len() {
        list.remove(index);
    }
}

/// Open items in their order, then done ones (for the panel).
pub fn open_first(list: &[Todo]) -> Vec<Todo> {
    let mut v: Vec<Todo> = list.iter().filter(|t| !t.done).cloned().collect();
    v.extend(list.iter().filter(|t| t.done).cloned());
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_and_render_round_trip() {
        let list = vec![
            Todo { text: "Buy milk".into(), done: false },
            Todo { text: "Call the bank".into(), done: true },
        ];
        let text = render(&list);
        assert_eq!(text, "[ ] Buy milk\n[x] Call the bank\n");
        assert_eq!(parse(&text), list);
    }

    #[test]
    fn parse_accepts_plain_lines_and_skips_blank_and_duplicates() {
        let list = parse("  \nBuy milk\n\n[x] Buy milk\n[ ] Walk\nzzz\n");
        assert_eq!(
            list,
            vec![
                Todo { text: "Buy milk".into(), done: false },
                Todo { text: "Walk".into(), done: false },
                Todo { text: "zzz".into(), done: false },
            ]
        );
    }

    #[test]
    fn add_ignores_empty_and_open_duplicates_but_allows_after_done() {
        let mut list = Vec::new();
        assert!(add(&mut list, "Buy milk"));
        assert!(!add(&mut list, "   "));
        assert!(!add(&mut list, "buy milk"), "open duplicate in another case");
        toggle(&mut list, 0);
        assert!(add(&mut list, "Buy milk"), "allowed again after it is done");
        assert_eq!(list.len(), 2);
        assert!(list[0].done && !list[1].done);
    }

    #[test]
    fn toggle_and_remove_by_index() {
        let mut list = parse("a\nb\nc");
        toggle(&mut list, 1);
        toggle(&mut list, 99); // out of range does nothing
        assert!(list[1].done);
        remove(&mut list, 0);
        remove(&mut list, 99);
        assert_eq!(list.iter().map(|t| t.text.as_str()).collect::<Vec<_>>(), vec!["b", "c"]);
    }

    #[test]
    fn open_first_keeps_order_inside_groups() {
        let list = parse("[x] a\nb\n[x] c\nd");
        let v = open_first(&list);
        let names: Vec<&str> = v.iter().map(|t| t.text.as_str()).collect();
        assert_eq!(names, vec!["b", "d", "a", "c"]);
    }

    #[test]
    fn newline_in_text_cannot_break_the_file() {
        let mut list = Vec::new();
        add(&mut list, "line one\nline two");
        let back = parse(&render(&list));
        assert_eq!(back.len(), 1);
        assert_eq!(back[0].text, "line one line two");
    }
}
