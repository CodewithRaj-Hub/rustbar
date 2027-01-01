//! Rust Bar views and input: the bar, its popups, and the headless render check.

pub mod bar;
pub mod home;
pub mod paint;
pub mod popups;
pub mod render;
pub mod settings_ui;

/// Run the taskbar (or, with `try_mode`, the bar beside the normal taskbar).
pub fn run(try_mode: bool) {
    bar::run(try_mode)
}
