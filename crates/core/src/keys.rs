//! Keyboard shortcuts: which key with which modifiers does what.
//! Pure mapping; the shell hook only reads the modifiers and the key.

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Mods {
    pub win: bool,
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
}

impl Mods {
    pub fn win() -> Self {
        Mods { win: true, ..Mods::default() }
    }
    pub fn win_shift() -> Self {
        Mods { win: true, shift: true, ..Mods::default() }
    }
    pub fn win_ctrl() -> Self {
        Mods { win: true, ctrl: true, ..Mods::default() }
    }
    pub fn ctrl() -> Self {
        Mods { ctrl: true, ..Mods::default() }
    }
    pub fn alt() -> Self {
        Mods { alt: true, ..Mods::default() }
    }
    pub fn alt_shift() -> Self {
        Mods { alt: true, shift: true, ..Mods::default() }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Action {
    /// `Win` or `Ctrl+Esc`: open or close Start.
    OpenStart,
    /// `Win+A`: quick settings.
    OpenQuick,
    /// `Win+N`: notifications.
    OpenNotify,
    /// `Win+V`: clipboard history.
    OpenClips,
    /// `Win+Ctrl+V`: per-app volume.
    PerAppVolume,
    /// `Win+X`: power menu list.
    PowerMenu,
    /// `Win+1..9` (true = with Shift: new window).
    App(u8, bool),
    /// `Alt+Tab` (true = backwards: `Alt+Shift+Tab`).
    CycleApps(bool),
}

/// Map one key to an action. `key` is the upper-case character (`'A'`, `'1'`,
/// `'\u{1B}'` for Esc, `'\t'` for Tab) as reported by the keyboard hook.
pub fn map(mods: Mods, key: char) -> Option<Action> {
    let k = key.to_ascii_uppercase();
    if mods.alt && k == '\t' && !mods.win && !mods.ctrl {
        return Some(Action::CycleApps(mods.shift));
    }
    if mods.ctrl && k == '\u{1B}' && !mods.win && !mods.alt {
        return Some(Action::OpenStart);
    }
    if !mods.win {
        return None;
    }
    // Win + Ctrl + V is per-app volume; plain Win + V is clipboard history.
    if mods.ctrl && !mods.alt && k == 'V' {
        return Some(Action::PerAppVolume);
    }
    if mods.ctrl || mods.alt {
        return None;
    }
    if let Some(d) = k.to_digit(10) {
        return if (1..=9).contains(&d) { Some(Action::App(d as u8, mods.shift)) } else { None };
    }
    match (k, mods.shift) {
        ('A', false) => Some(Action::OpenQuick),
        ('N', false) => Some(Action::OpenNotify),
        ('V', false) => Some(Action::OpenClips),
        ('X', false) => Some(Action::PowerMenu),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn win_digit_opens_app_and_shift_makes_new_window() {
        assert_eq!(map(Mods::win(), '1'), Some(Action::App(1, false)));
        assert_eq!(map(Mods::win(), '9'), Some(Action::App(9, false)));
        assert_eq!(map(Mods::win_shift(), '3'), Some(Action::App(3, true)));
        assert_eq!(map(Mods::win(), '0'), None);
    }

    #[test]
    fn win_letters_open_panels() {
        assert_eq!(map(Mods::win(), 'a'), Some(Action::OpenQuick));
        assert_eq!(map(Mods::win(), 'A'), Some(Action::OpenQuick));
        assert_eq!(map(Mods::win(), 'n'), Some(Action::OpenNotify));
        assert_eq!(map(Mods::win(), 'v'), Some(Action::OpenClips));
        assert_eq!(map(Mods::win(), 'x'), Some(Action::PowerMenu));
        assert_eq!(map(Mods::win_shift(), 'a'), None, "Win+Shift+A is not mapped");
    }

    #[test]
    fn per_app_volume_wins_over_clipboard() {
        assert_eq!(map(Mods::win_ctrl(), 'v'), Some(Action::PerAppVolume));
    }

    #[test]
    fn start_and_switcher_keys() {
        assert_eq!(map(Mods::ctrl(), '\u{1B}'), Some(Action::OpenStart));
        assert_eq!(map(Mods::alt(), '\t'), Some(Action::CycleApps(false)));
        assert_eq!(map(Mods::alt_shift(), '\t'), Some(Action::CycleApps(true)));
        assert_eq!(map(Mods::win(), '\u{1B}'), None);
    }

    #[test]
    fn plain_keys_and_other_modifiers_do_nothing() {
        assert_eq!(map(Mods::default(), 'a'), None);
        assert_eq!(map(Mods::ctrl(), 'a'), None);
        assert_eq!(map(Mods::win(), 'q'), None);
        // Win+Alt+Tab is not the switcher here.
        assert_eq!(map(Mods { win: true, alt: true, ..Mods::default() }, '\t'), None);
        assert_eq!(map(Mods::win_ctrl(), '1'), None);
    }
}
