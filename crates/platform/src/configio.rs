//! Settings on disk: `%LOCALAPPDATA%\Rust Bar\settings.ini`.
//! The text format and fallback rules live in `rustbar_core::config`.

use crate::util::{data_dir, log};
use rustbar_core::config;
pub use rustbar_core::config::Settings;

pub fn load() -> Settings {
    config::load_from_dir(&data_dir())
}

pub fn save(s: &Settings) {
    if let Err(e) = config::save_to_dir(&data_dir(), s) {
        log(&format!("settings: could not save: {e}"));
    }
}
