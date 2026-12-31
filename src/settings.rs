// Small settings file: %LOCALAPPDATA%\Rust Bar\settings.ini
use crate::util::data_dir;

#[derive(Clone, Copy)]
pub struct Settings {
    pub clock24: bool,
    pub seconds: bool,
    pub clips: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Settings { clock24: true, seconds: false, clips: true }
    }
}

pub fn load() -> Settings {
    let mut s = Settings::default();
    let path = data_dir().join("settings.ini");
    if let Ok(text) = std::fs::read_to_string(path) {
        for line in text.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            if let Some((k, v)) = line.split_once('=') {
                let on = v.trim() == "1" || v.trim().eq_ignore_ascii_case("true");
                match k.trim() {
                    "clock24" => s.clock24 = on,
                    "seconds" => s.seconds = on,
                    "clips" => s.clips = on,
                    _ => {}
                }
            }
        }
    }
    s
}

pub fn save(s: &Settings) {
    let path = data_dir().join("settings.ini");
    let text = format!(
        "# Rust Bar settings\nclock24={}\nseconds={}\nclips={}\n",
        if s.clock24 { 1 } else { 0 },
        if s.seconds { 1 } else { 0 },
        if s.clips { 1 } else { 0 }
    );
    let _ = std::fs::write(path, text);
}
