//! Start pinned grid: apps, folders, drag order and drop-on-app folders.
//! Pure model; the shell draws it and does the launch.

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Entry {
    /// App id (target path or appx id).
    App(String),
    Folder { name: String, apps: Vec<String> },
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Pins {
    pub items: Vec<Entry>,
}

fn dedupe(apps: Vec<String>) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for a in apps {
        if !a.is_empty() && !out.contains(&a) {
            out.push(a);
        }
    }
    out
}

impl Pins {
    pub fn new() -> Self {
        Pins::default()
    }

    /// True if the app is pinned, at top level or inside a folder.
    pub fn pinned(&self, app: &str) -> bool {
        self.items.iter().any(|e| match e {
            Entry::App(a) => a == app,
            Entry::Folder { apps, .. } => apps.iter().any(|a| a == app),
        })
    }

    /// Pin at the end. False if already pinned.
    pub fn pin(&mut self, app: &str) -> bool {
        if app.is_empty() || self.pinned(app) {
            return false;
        }
        self.items.push(Entry::App(app.to_string()));
        true
    }

    /// Unpin from anywhere. A folder left empty is removed. True if removed.
    pub fn unpin(&mut self, app: &str) -> bool {
        let mut found = false;
        for e in self.items.iter_mut() {
            match e {
                Entry::App(a) if a == app => {
                    *a = String::new();
                    found = true;
                }
                Entry::Folder { apps, .. } => {
                    let before = apps.len();
                    apps.retain(|a| a != app);
                    if apps.len() != before {
                        found = true;
                    }
                }
                _ => {}
            }
        }
        self.items.retain(|e| match e {
            Entry::App(a) => !a.is_empty(),
            Entry::Folder { apps, .. } => !apps.is_empty(),
        });
        found
    }

    /// Move a top-level item one place earlier (-1) or later (+1); clamps.
    pub fn move_by(&mut self, index: usize, delta: i32) -> Option<usize> {
        if index >= self.items.len() {
            return None;
        }
        let to = (index as i32 + delta).clamp(0, self.items.len() as i32 - 1) as usize;
        let e = self.items.remove(index);
        self.items.insert(to, e);
        Some(to)
    }

    /// Drop item `from` onto item `to`.
    /// - app onto app: a new folder named after the target app, holding
    ///   `[target, source]`, takes the target's place.
    /// - app or folder onto a folder: the apps join that folder.
    /// - folder onto app: a folder named after the target app holds the target
    ///   and the dropped folder's apps.
    /// Duplicate apps are kept once. Returns true if the grid changed.
    pub fn drop_on(&mut self, from: usize, to: usize) -> bool {
        if from == to || from >= self.items.len() || to >= self.items.len() {
            return false;
        }
        let src = self.items.remove(from);
        let t = if from < to { to - 1 } else { to };
        let src_apps: Vec<String> = match src {
            Entry::App(a) => vec![a],
            Entry::Folder { apps, .. } => apps,
        };
        if src_apps.is_empty() {
            return false;
        }
        match &mut self.items[t] {
            Entry::App(target) => {
                let name = target.clone();
                let mut apps = vec![name.clone()];
                apps.extend(src_apps);
                self.items[t] = Entry::Folder { name, apps: dedupe(apps) };
            }
            Entry::Folder { apps, .. } => {
                apps.extend(src_apps);
                *apps = dedupe(std::mem::take(apps));
            }
        }
        true
    }

    /// Take app `app_index` out of folder `folder` and put it at the end as a
    /// top-level app. An empty folder is removed. Returns the app name.
    pub fn pull_out(&mut self, folder: usize, app_index: usize) -> Option<String> {
        let apps = match self.items.get_mut(folder) {
            Some(Entry::Folder { apps, .. }) => apps,
            _ => return None,
        };
        if app_index >= apps.len() {
            return None;
        }
        let app = apps.remove(app_index);
        let empty = apps.is_empty();
        if empty {
            self.items.remove(folder);
        }
        self.items.push(Entry::App(app.clone()));
        Some(app)
    }

    /// Rename a folder. Empty or blank names are refused.
    pub fn rename_folder(&mut self, index: usize, name: &str) -> bool {
        let name = name.trim();
        if name.is_empty() {
            return false;
        }
        match self.items.get_mut(index) {
            Some(Entry::Folder { name: n, .. }) => {
                *n = name.to_string();
                true
            }
            _ => false,
        }
    }

    /// Settings line: one item per line, `app:<id>` or `folder:<name>|<a>;<b>`.
    pub fn render(&self) -> String {
        let mut out = String::new();
        for e in &self.items {
            match e {
                Entry::App(a) => {
                    out.push_str("app:");
                    out.push_str(a);
                }
                Entry::Folder { name, apps } => {
                    out.push_str("folder:");
                    out.push_str(name);
                    out.push('|');
                    out.push_str(&apps.join(";"));
                }
            }
            out.push('\n');
        }
        out
    }

    /// Read the settings line back. Bad lines are skipped; duplicates dropped.
    pub fn parse(text: &str) -> Self {
        let mut p = Pins::new();
        for line in text.lines() {
            let line = line.trim();
            if let Some(a) = line.strip_prefix("app:") {
                p.pin(a.trim());
            } else if let Some(rest) = line.strip_prefix("folder:") {
                let (name, apps) = rest.split_once('|').unwrap_or((rest, ""));
                let name = name.trim();
                if name.is_empty() {
                    continue;
                }
                let mut list: Vec<String> = Vec::new();
                for a in apps.split(';') {
                    let a = a.trim();
                    if !a.is_empty() && !p.pinned(a) && !list.iter().any(|x| x == a) {
                        list.push(a.to_string());
                    }
                }
                if !list.is_empty() {
                    p.items.push(Entry::Folder { name: name.to_string(), apps: list });
                }
            }
        }
        p
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pin_unpin_and_pinned() {
        let mut p = Pins::new();
        assert!(p.pin("notepad"));
        assert!(!p.pin("notepad"), "no duplicates");
        assert!(p.pin("calc"));
        assert!(!p.pin(""));
        assert!(p.pinned("calc"));
        assert!(p.unpin("notepad"));
        assert!(!p.unpin("notepad"));
        assert_eq!(p.items, vec![Entry::App("calc".into())]);
    }

    #[test]
    fn drop_app_on_app_makes_a_folder_in_place() {
        let mut p = Pins::new();
        p.pin("a");
        p.pin("b");
        p.pin("c");
        assert!(!p.drop_on(0, 0), "same index");
        assert!(!p.drop_on(0, 9), "out of range");
        // Drop a onto b (0 onto 1).
        assert!(p.drop_on(0, 1));
        assert_eq!(
            p.items,
            vec![
                Entry::Folder { name: "b".into(), apps: vec!["b".into(), "a".into()] },
                Entry::App("c".into()),
            ]
        );
        assert!(p.pinned("a") && p.pinned("b") && p.pinned("c"));
    }

    #[test]
    fn drop_app_or_folder_onto_folder_merges() {
        let mut p = Pins::new();
        p.pin("a");
        p.pin("b");
        p.pin("c");
        p.pin("d");
        p.drop_on(0, 1); // folder b [b, a]
        p.unpin("a"); // folder b [b]
        // Drop c (index 1) onto folder b (index 0).
        assert!(p.drop_on(1, 0));
        assert_eq!(p.items[0], Entry::Folder { name: "b".into(), apps: vec!["b".into(), "c".into()] });
        // Make another folder from d and something: add e, drop d onto e -> folder e [e,d]
        p.pin("e");
        let d = p.items.iter().position(|x| x == &Entry::App("d".into())).unwrap();
        let e = p.items.iter().position(|x| x == &Entry::App("e".into())).unwrap();
        assert!(p.drop_on(d, e));
        // Now drop folder e onto folder b.
        let fe = p.items.iter().position(|x| matches!(x, Entry::Folder { name, .. } if name == "e")).unwrap();
        let fb = p.items.iter().position(|x| matches!(x, Entry::Folder { name, .. } if name == "b")).unwrap();
        assert!(p.drop_on(fe, fb));
        let fb2 = p.items.iter().position(|x| matches!(x, Entry::Folder { name, .. } if name == "b")).unwrap();
        assert_eq!(p.items[fb2], Entry::Folder { name: "b".into(), apps: vec!["b".into(), "c".into(), "e".into(), "d".into()] });
    }

    #[test]
    fn pull_out_from_folder_and_empty_folder_disappears() {
        let mut p = Pins::new();
        p.pin("a");
        p.pin("b");
        p.drop_on(0, 1); // folder b [b, a]
        assert_eq!(p.pull_out(0, 0), Some("b".into()));
        assert_eq!(p.items[0], Entry::Folder { name: "b".into(), apps: vec!["a".into()] });
        assert_eq!(p.items[1], Entry::App("b".into()));
        assert_eq!(p.pull_out(0, 0), Some("a".into()));
        assert_eq!(p.items, vec![Entry::App("b".into()), Entry::App("a".into())], "empty folder removed");
        assert_eq!(p.pull_out(0, 0), None, "not a folder");
        assert_eq!(p.pull_out(5, 0), None);
    }

    #[test]
    fn unpin_from_folder_and_empty_folder_removed() {
        let mut p = Pins::new();
        p.pin("a");
        p.pin("b");
        p.drop_on(0, 1);
        assert!(p.unpin("a"));
        assert_eq!(p.items, vec![Entry::Folder { name: "b".into(), apps: vec!["b".into()] }]);
        assert!(p.unpin("b"));
        assert!(p.items.is_empty(), "the folder is empty and goes away");
    }

    #[test]
    fn move_by_clamps() {
        let mut p = Pins::new();
        p.pin("a");
        p.pin("b");
        assert_eq!(p.move_by(0, -1), Some(0));
        assert_eq!(p.move_by(1, 1), Some(1));
        assert_eq!(p.move_by(0, 1), Some(1));
        assert_eq!(p.items, vec![Entry::App("b".into()), Entry::App("a".into())]);
        assert_eq!(p.move_by(9, 1), None);
    }

    #[test]
    fn rename_folder_rules() {
        let mut p = Pins::new();
        p.pin("a");
        p.pin("b");
        p.drop_on(0, 1);
        assert!(p.rename_folder(0, " Tools "));
        assert_eq!(p.items[0], Entry::Folder { name: "Tools".into(), apps: vec!["b".into(), "a".into()] });
        assert!(!p.rename_folder(0, "   "));
        p.pin("c");
        assert!(!p.rename_folder(1, "nope"), "not a folder");
    }

    #[test]
    fn render_and_parse_round_trip_and_skip_bad_lines() {
        let mut p = Pins::new();
        p.pin("notepad");
        p.pin("calc");
        p.pin("paint");
        p.drop_on(1, 2); // folder paint [paint, calc]
        let text = p.render();
        assert_eq!(Pins::parse(&text), p);
        let q = Pins::parse("app:notepad\nfolder:|x\nfolder:Tools|a;b;a;notepad;c\nbogus\napp:\n");
        assert_eq!(
            q.items,
            vec![
                Entry::App("notepad".into()),
                Entry::Folder { name: "Tools".into(), apps: vec!["a".into(), "b".into(), "c".into()] },
            ]
        );
    }
}
