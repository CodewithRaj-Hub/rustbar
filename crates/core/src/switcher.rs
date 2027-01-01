//! Alt+Tab window switcher: pure list rules.
//! The list arrives newest-used first; the overlay just draws and keys change it.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Win {
    /// Window handle as a number (platform type is isize; kept as i64 here).
    pub id: i64,
    pub title: String,
    /// Monitor index the window is on (0 = main).
    pub monitor: i32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Switcher {
    pub wins: Vec<Win>,
    /// Letters typed while open narrow the list by title.
    pub filter: String,
    /// Index into `visible()` of the chosen window.
    pub sel: usize,
}

impl Switcher {
    /// Open with the windows in most-recently-used order. The most recent one
    /// is chosen first; `advance(true)` moves to the next.
    pub fn open(wins: Vec<Win>) -> Self {
        Switcher { wins, filter: String::new(), sel: 0 }
    }

    /// Indices into `wins` that pass the filter, in list order.
    pub fn visible(&self) -> Vec<usize> {
        let f = self.filter.trim().to_lowercase();
        let mut out: Vec<usize> = Vec::new();
        for (i, w) in self.wins.iter().enumerate() {
            if f.is_empty()
                || w.title.to_lowercase().contains(&f)
                // A number typed is not a title filter; it jumps.
                || f.chars().all(|c| c.is_ascii_digit())
            {
                out.push(i);
            }
        }
        out
    }

    /// Move the choice by one, wrapping around the visible list.
    pub fn advance(&mut self, forward: bool) {
        let n = self.visible().len();
        if n == 0 {
            self.sel = 0;
            return;
        }
        self.sel = if forward { (self.sel + 1) % n } else { (self.sel + n - 1) % n };
    }

    /// Set the filter. Keep the choice on the same window if it is still
    /// visible; else choose the first visible window.
    pub fn set_filter(&mut self, filter: &str) {
        let prev = self.selected().map(|w| w.id);
        self.filter = filter.to_string();
        let v = self.visible();
        if let Some(id) = prev {
            if let Some(pos) = v.iter().position(|&i| self.wins[i].id == id) {
                self.sel = pos;
                return;
            }
        }
        self.sel = 0;
    }

    /// Number keys 1..=9 jump straight to that visible window.
    pub fn jump_number(&mut self, n: usize) -> Option<i64> {
        let v = self.visible();
        if n == 0 || n > v.len() || n > 9 {
            return None;
        }
        self.sel = n - 1;
        Some(self.wins[v[self.sel]].id)
    }

    /// The chosen window, if the list is not empty.
    pub fn selected(&self) -> Option<&Win> {
        let v = self.visible();
        v.get(self.sel).and_then(|&i| self.wins.get(i))
    }

    /// Close the chosen window in the list (the shell sends WM_CLOSE) and keep
    /// the choice on the next one. Returns the removed window.
    pub fn close_selected(&mut self) -> Option<Win> {
        let v = self.visible();
        let &wi = v.get(self.sel)?;
        let removed = self.wins.remove(wi);
        let n = self.visible().len();
        if n == 0 {
            self.sel = 0;
        } else if self.sel >= n {
            self.sel = n - 1;
        }
        Some(removed)
    }

    pub fn is_empty(&self) -> bool {
        self.wins.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn win(id: i64, title: &str) -> Win {
        Win { id, title: title.to_string(), monitor: 0 }
    }

    fn sample() -> Switcher {
        Switcher::open(vec![win(1, "Editor"), win(2, "Browser"), win(3, "Terminal"), win(4, "Notes")])
    }

    #[test]
    fn most_recent_first_and_wraps_around() {
        let mut s = sample();
        assert_eq!(s.selected().unwrap().id, 1);
        s.advance(true);
        assert_eq!(s.selected().unwrap().id, 2);
        s.advance(true);
        s.advance(true);
        assert_eq!(s.selected().unwrap().id, 4);
        s.advance(true);
        assert_eq!(s.selected().unwrap().id, 1, "wraps to the start");
        s.advance(false);
        assert_eq!(s.selected().unwrap().id, 4, "wraps back");
    }

    #[test]
    fn filter_narrows_by_title_and_keeps_choice_valid() {
        let mut s = sample();
        s.advance(true);
        s.advance(true);
        assert_eq!(s.selected().unwrap().id, 3);
        s.set_filter("te");
        let v = s.visible();
        assert_eq!(v, vec![2, 3], "Terminal and Notes both contain 'te'");
        assert_eq!(s.sel, 0, "was on Terminal, still on Terminal");
        assert_eq!(s.selected().unwrap().id, 3);
        s.set_filter("no");
        assert_eq!(s.selected().unwrap().id, 4, "Terminal is filtered out, Notes is chosen");
        s.set_filter("zzz");
        assert!(s.selected().is_none());
        assert_eq!(s.sel, 0);
        s.advance(true);
        assert_eq!(s.sel, 0, "advancing an empty list does nothing");
        s.set_filter("");
        assert_eq!(s.visible().len(), 4);
    }

    #[test]
    fn number_jumps_and_ignores_zero_or_too_big() {
        let mut s = sample();
        assert_eq!(s.jump_number(3), Some(3));
        assert_eq!(s.selected().unwrap().id, 3);
        assert_eq!(s.jump_number(0), None);
        assert_eq!(s.jump_number(9), None);
        s.set_filter("er");
        // Visible: Browser ("brow-ser" has no "er"? it does: browsER) and Terminal.
        // Editor has "or", so it is not here.
        let v = s.visible();
        assert_eq!(v, vec![1, 2]);
        assert_eq!(s.jump_number(2), Some(3));
    }

    #[test]
    fn closing_the_choice_moves_to_the_next_and_keeps_range() {
        let mut s = sample();
        s.advance(true);
        s.advance(true);
        // On Terminal (index 2).
        let closed = s.close_selected().unwrap();
        assert_eq!(closed.id, 3);
        assert_eq!(s.selected().unwrap().id, 4, "lands on the window that followed");
        s.advance(true);
        assert_eq!(s.selected().unwrap().id, 1);
        // Close until empty.
        while !s.is_empty() {
            assert!(s.close_selected().is_some());
        }
        assert_eq!(s.selected(), None);
        assert_eq!(s.close_selected(), None);
    }

    #[test]
    fn close_on_last_item_steps_back_into_range() {
        let mut s = sample();
        s.jump_number(4);
        let closed = s.close_selected().unwrap();
        assert_eq!(closed.id, 4);
        assert_eq!(s.selected().unwrap().id, 3);
    }

    #[test]
    fn numeric_typing_does_not_hide_the_list() {
        let mut s = sample();
        s.set_filter("2");
        assert_eq!(s.visible().len(), 4);
        assert_eq!(s.jump_number(2), Some(2));
    }
}
