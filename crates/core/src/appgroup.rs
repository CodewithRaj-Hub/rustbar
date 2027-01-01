//! Group open windows by app so one icon stands for all windows of that app.
//! Pure logic, unit-tested: the bar turns the index groups into buttons.

/// Group window indices by their app key. Groups keep the order of the first
/// window of each app; windows inside a group keep their order too. Keys are
/// compared without case or spaces. An empty key never groups with another
/// window. With `separate`, every window gets its own group.
///
/// # Examples
///
/// ```
/// use rustbar_core::appgroup::group_indices;
/// let keys = vec!["a.exe".to_string(), "b.exe".to_string(), "A.EXE".to_string()];
/// assert_eq!(group_indices(&keys, false), vec![vec![0, 2], vec![1]]);
/// assert_eq!(group_indices(&keys, true), vec![vec![0], vec![1], vec![2]]);
/// ```
pub fn group_indices(keys: &[String], separate: bool) -> Vec<Vec<usize>> {
    if separate {
        return (0..keys.len()).map(|i| vec![i]).collect();
    }
    let mut seen: Vec<String> = Vec::new();
    let mut out: Vec<Vec<usize>> = Vec::new();
    for (i, k) in keys.iter().enumerate() {
        let key = k.trim().to_ascii_lowercase();
        // An empty key gets a unique sentinel, so it stays alone.
        let key = if key.is_empty() {
            format!("\u{0}{}", i)
        } else {
            key
        };
        match seen.iter().position(|x| *x == key) {
            Some(pos) => out[pos].push(i),
            None => {
                seen.push(key);
                out.push(vec![i]);
            }
        }
    }
    out
}

/// The next window in a group after the one in front. `front` is the index of
/// the window in front inside the group, or `None` when no window of the group
/// is in front. Wraps around; with no front window it returns the first.
pub fn next_window(len: usize, front: Option<usize>) -> usize {
    if len == 0 {
        return 0;
    }
    match front {
        Some(i) => (i + 1) % len,
        None => 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn k(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn same_app_windows_share_one_group_in_first_seen_order() {
        let keys = k(&["code.exe", "chrome.exe", "CODE.EXE", "notepad.exe", "chrome.exe"]);
        assert_eq!(group_indices(&keys, false).len(), 3);
        let g = group_indices(&keys, false);
        assert_eq!(g[0], vec![0, 2]);
        assert_eq!(g[1], vec![1, 4]);
        assert_eq!(g[2], vec![3]);
        // Every window is in exactly one group.
        let mut all: Vec<usize> = g.iter().flatten().copied().collect();
        all.sort();
        assert_eq!(all, vec![0, 1, 2, 3, 4]);
    }

    #[test]
    fn empty_keys_never_group_and_spaces_are_trimmed() {
        let keys = k(&["", "", "code.exe ", " code.exe"]);
        let g = group_indices(&keys, false);
        assert_eq!(g.len(), 3, "two empty keys stay alone, the exe pair joins");
        assert_eq!(g[0], vec![0]);
        assert_eq!(g[1], vec![1]);
        assert_eq!(g[2], vec![2, 3]);
    }

    #[test]
    fn separate_mode_puts_every_window_on_its_own() {
        let keys = k(&["a.exe", "a.exe", "a.exe"]);
        assert_eq!(group_indices(&keys, true), vec![vec![0], vec![1], vec![2]]);
        assert!(group_indices(&[], false).is_empty());
    }

    #[test]
    fn next_window_cycles_and_starts_at_first_without_front() {
        assert_eq!(next_window(3, Some(0)), 1);
        assert_eq!(next_window(3, Some(1)), 2);
        assert_eq!(next_window(3, Some(2)), 0);
        assert_eq!(next_window(3, None), 0);
        assert_eq!(next_window(1, Some(0)), 0);
        assert_eq!(next_window(0, None), 0);
    }
}
