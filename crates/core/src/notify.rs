//! Notifications list: what the pill and the notifications tab show.
//! Pure rules: keep newest last, per-app mute, quiet mode, unread count.

/// One notification.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Note {
    pub id: u64,
    pub app: String,
    pub title: String,
    pub body: String,
    /// When it arrived, milliseconds since start (monotonic).
    pub at_ms: u64,
    pub read: bool,
}

/// What `push` did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Added {
    /// Stored and may show a banner.
    Stored(u64),
    /// Stored, but quiet mode is on: no banner.
    Silently(u64),
    /// Dropped: the app is muted.
    Muted,
    /// Dropped: empty title and body.
    Empty,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Notify {
    pub notes: Vec<Note>,
    /// App names (lower case) whose notifications are dropped.
    pub muted: Vec<String>,
    /// Show pop-up banners for new notes.
    pub banner: bool,
    /// Do not disturb: notes are kept, but no banner and no pill.
    pub quiet: bool,
    pub max: usize,
    next_id: u64,
}

impl Default for Notify {
    fn default() -> Self {
        Notify::new()
    }
}

impl Notify {
    pub fn new() -> Self {
        Notify {
            notes: Vec::new(),
            muted: Vec::new(),
            banner: true,
            quiet: false,
            max: 200,
            next_id: 1,
        }
    }

    pub fn is_muted(&self, app: &str) -> bool {
        let a = app.trim().to_lowercase();
        self.muted.iter().any(|m| m == &a)
    }

    pub fn mute(&mut self, app: &str) {
        let a = app.trim().to_lowercase();
        if !a.is_empty() && !self.muted.contains(&a) {
            self.muted.push(a);
        }
    }

    pub fn unmute(&mut self, app: &str) {
        let a = app.trim().to_lowercase();
        self.muted.retain(|m| m != &a);
    }

    /// Add a note. Oldest notes are dropped above `max`.
    pub fn push(&mut self, app: &str, title: &str, body: &str, at_ms: u64) -> Added {
        if self.is_muted(app) {
            return Added::Muted;
        }
        if title.trim().is_empty() && body.trim().is_empty() {
            return Added::Empty;
        }
        let id = self.next_id;
        self.next_id += 1;
        self.notes.push(Note {
            id,
            app: app.to_string(),
            title: title.to_string(),
            body: body.to_string(),
            at_ms,
            read: false,
        });
        if self.max > 0 {
            while self.notes.len() > self.max {
                self.notes.remove(0);
            }
        }
        if self.quiet {
            Added::Silently(id)
        } else {
            Added::Stored(id)
        }
    }

    /// Newest first, for drawing the list.
    pub fn recent(&self) -> Vec<&Note> {
        self.notes.iter().rev().collect()
    }

    pub fn unread(&self) -> usize {
        self.notes.iter().filter(|n| !n.read).count()
    }

    pub fn mark_all_read(&mut self) {
        for n in self.notes.iter_mut() {
            n.read = true;
        }
    }

    pub fn dismiss(&mut self, id: u64) -> bool {
        let before = self.notes.len();
        self.notes.retain(|n| n.id != id);
        self.notes.len() != before
    }

    pub fn clear(&mut self) {
        self.notes.clear();
    }

    /// Notes grouped by app, newest app first (by the newest note of each app).
    /// Each entry is `(app, count, unread count)`.
    pub fn by_app(&self) -> Vec<(String, usize, usize)> {
        let mut out: Vec<(String, usize, usize)> = Vec::new();
        for n in self.notes.iter().rev() {
            match out.iter_mut().find(|x| x.0 == n.app) {
                Some(e) => {
                    e.1 += 1;
                    if !n.read {
                        e.2 += 1;
                    }
                }
                None => out.push((n.app.clone(), 1, if n.read { 0 } else { 1 })),
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn push_stores_with_increasing_ids_and_newest_first() {
        let mut n = Notify::new();
        assert_eq!(n.push("Mail", "Hello", "Body", 10), Added::Stored(1));
        assert_eq!(n.push("Chat", "Ping", "", 20), Added::Stored(2));
        let r = n.recent();
        assert_eq!(r.len(), 2);
        assert_eq!(r[0].id, 2);
        assert_eq!(r[0].app, "Chat");
        assert_eq!(n.unread(), 2);
    }

    #[test]
    fn empty_notes_are_dropped() {
        let mut n = Notify::new();
        assert_eq!(n.push("Mail", "  ", "", 1), Added::Empty);
        assert!(n.notes.is_empty());
    }

    #[test]
    fn muted_apps_are_dropped_case_insensitively() {
        let mut n = Notify::new();
        n.mute(" Mail ");
        assert!(n.is_muted("MAIL"));
        assert_eq!(n.push("mail", "Hi", "", 1), Added::Muted);
        n.unmute("mail");
        assert!(!n.is_muted("Mail"));
        assert_eq!(n.push("Mail", "Hi", "", 2), Added::Stored(1));
    }

    #[test]
    fn quiet_mode_keeps_notes_but_marks_them_silent() {
        let mut n = Notify::new();
        n.quiet = true;
        assert_eq!(n.push("Chat", "Hi", "", 5), Added::Silently(1));
        assert_eq!(n.notes.len(), 1);
        assert_eq!(n.unread(), 1);
        n.quiet = false;
        assert_eq!(n.push("Chat", "Again", "", 6), Added::Stored(2));
    }

    #[test]
    fn old_notes_are_trimmed_to_max() {
        let mut n = Notify::new();
        n.max = 2;
        n.push("A", "one", "", 1);
        n.push("A", "two", "", 2);
        n.push("A", "three", "", 3);
        assert_eq!(n.notes.len(), 2);
        assert_eq!(n.notes[0].title, "two");
        assert_eq!(n.notes[1].title, "three");
    }

    #[test]
    fn read_dismiss_clear() {
        let mut n = Notify::new();
        n.push("A", "one", "", 1);
        n.push("B", "two", "", 2);
        assert!(n.dismiss(1));
        assert!(!n.dismiss(1));
        assert_eq!(n.notes.len(), 1);
        assert_eq!(n.unread(), 1);
        n.mark_all_read();
        assert_eq!(n.unread(), 0);
        n.clear();
        assert!(n.notes.is_empty());
        assert_eq!(n.unread(), 0);
    }

    #[test]
    fn by_app_groups_newest_app_first() {
        let mut n = Notify::new();
        n.push("Mail", "a", "", 1);
        n.push("Chat", "b", "", 2);
        n.push("Mail", "c", "", 3);
        n.notes[0].read = true;
        let g = n.by_app();
        assert_eq!(g.len(), 2);
        assert_eq!(g[0], ("Mail".to_string(), 2, 1));
        assert_eq!(g[1], ("Chat".to_string(), 1, 1));
    }
}
