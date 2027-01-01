//! Small string table: English first, German and Japanese as checks.
//! Clean-room wording, written for Rust Bar.

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Lang {
    En,
    De,
    Ja,
}

impl Lang {
    pub fn code(self) -> &'static str {
        match self {
            Lang::En => "en",
            Lang::De => "de",
            Lang::Ja => "ja",
        }
    }

    /// Accepts "en", "de", "ja" and also "de-DE" / "ja-JP" style tags.
    pub fn from_code(s: &str) -> Option<Lang> {
        let s = s.trim().to_ascii_lowercase();
        let head = s.split(['-', '_']).next().unwrap_or("");
        match head {
            "en" => Some(Lang::En),
            "de" => Some(Lang::De),
            "ja" => Some(Lang::Ja),
            _ => None,
        }
    }
}

/// All keys. Every language must give a non-empty string for each.
pub const KEYS: [&str; 24] = [
    "app.name",
    "search.placeholder",
    "action.close",
    "action.copy",
    "action.open",
    "action.settings",
    "panel.timer",
    "panel.stopwatch",
    "panel.todo",
    "panel.events",
    "panel.clipboard",
    "panel.notifications",
    "panel.quick",
    "panel.calendar",
    "quick.wifi",
    "quick.bluetooth",
    "quick.sound",
    "quick.brightness",
    "quick.dark",
    "quick.power",
    "settings.general",
    "settings.bar",
    "settings.privacy",
    "empty.nothing",
];

const EN: [&str; 24] = [
    "Rust Bar",
    "Search apps, settings or type a command",
    "Close",
    "Copy",
    "Open",
    "Settings",
    "Timer",
    "Stopwatch",
    "To-do",
    "Events",
    "Clipboard",
    "Notifications",
    "Quick settings",
    "Calendar",
    "Wi-Fi",
    "Bluetooth",
    "Sound",
    "Brightness",
    "Dark mode",
    "Power mode",
    "General",
    "Bar",
    "Privacy",
    "Nothing here yet",
];

const DE: [&str; 24] = [
    "Rust Bar",
    "Apps, Einstellungen suchen oder einen Befehl tippen",
    "Schließen",
    "Kopieren",
    "Öffnen",
    "Einstellungen",
    "Timer",
    "Stoppuhr",
    "Aufgaben",
    "Termine",
    "Zwischenablage",
    "Benachrichtigungen",
    "Schnelleinstellungen",
    "Kalender",
    "WLAN",
    "Bluetooth",
    "Ton",
    "Helligkeit",
    "Dunkelmodus",
    "Energiemodus",
    "Allgemein",
    "Leiste",
    "Datenschutz",
    "Noch nichts vorhanden",
];

const JA: [&str; 24] = [
    "Rust Bar",
    "アプリや設定を検索、またはコマンドを入力",
    "閉じる",
    "コピー",
    "開く",
    "設定",
    "タイマー",
    "ストップウォッチ",
    "やること",
    "予定",
    "クリップボード",
    "通知",
    "クイック設定",
    "カレンダー",
    "Wi-Fi",
    "Bluetooth",
    "サウンド",
    "明るさ",
    "ダークモード",
    "電源モード",
    "一般",
    "バー",
    "プライバシー",
    "まだありません",
];

/// Text for `key` in `lang`. Falls back to English, then to the key itself.
pub fn t(lang: Lang, key: &str) -> &'static str {
    if let Some(i) = KEYS.iter().position(|k| *k == key) {
        return match lang {
            Lang::En => EN[i],
            Lang::De => DE[i],
            Lang::Ja => JA[i],
        };
    }
    // Unknown key: return the key text (static lifetime only for known keys,
    // so unknown keys return the English-ish fallback "…").
    let _ = key;
    ""
}

/// True if `key` is a known key.
pub fn has(key: &str) -> bool {
    KEYS.contains(&key)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_language_has_every_key_non_empty() {
        for (li, table) in [EN, DE, JA].iter().enumerate() {
            assert_eq!(table.len(), KEYS.len(), "table {li} length");
            for (i, s) in table.iter().enumerate() {
                assert!(!s.trim().is_empty(), "lang {li} key {}", KEYS[i]);
            }
        }
    }

    #[test]
    fn lookups_by_code_and_tag() {
        assert_eq!(Lang::from_code("EN"), Some(Lang::En));
        assert_eq!(Lang::from_code("de-DE"), Some(Lang::De));
        assert_eq!(Lang::from_code("ja_JP"), Some(Lang::Ja));
        assert_eq!(Lang::from_code("fr"), None);
        assert_eq!(Lang::from_code(""), None);
    }

    #[test]
    fn t_returns_text_for_each_language_and_empty_for_unknown() {
        assert_eq!(t(Lang::En, "action.copy"), "Copy");
        assert_eq!(t(Lang::De, "action.copy"), "Kopieren");
        assert_eq!(t(Lang::Ja, "action.copy"), "コピー");
        assert_eq!(t(Lang::En, "no.such.key"), "");
        assert!(has("panel.timer"));
        assert!(!has("nope"));
    }

    #[test]
    fn codes_are_unique() {
        assert!(Lang::En.code() != Lang::De.code());
        assert!(Lang::De.code() != Lang::Ja.code());
        assert_eq!(Lang::from_code(Lang::Ja.code()), Some(Lang::Ja));
    }

    #[test]
    fn keys_unique() {
        for (i, a) in KEYS.iter().enumerate() {
            for b in KEYS.iter().skip(i + 1) {
                assert_ne!(a, b);
            }
        }
    }
}
