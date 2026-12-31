// Rust Bar - a local-only taskbar for Windows 11.
// No network code, no telemetry, no account.

#![windows_subsystem = "windows"]

mod apps;
mod audio;
mod bar;
mod clips;
mod ffi;
mod popups;
mod settings;
mod sysmon;
mod taskbar;
mod util;

use ffi::*;
use util::*;

const VERSION: &str = "0.2.0";

fn info_box(title: &str, text: &str) {
    let t = w(text);
    let c = w(title);
    unsafe {
        MessageBoxW(0, t.as_ptr(), c.as_ptr(), MB_OK | MB_ICONINFORMATION);
    }
}

fn main() {
    std::panic::set_hook(Box::new(|info| {
        log(&format!("panic: {}", info));
    }));

    let args: Vec<String> = std::env::args().skip(1).collect();
    let has = |flag: &str| args.iter().any(|a| a == flag);

    if has("--help") || has("-h") {
        info_box(
            "Rust Bar",
            "Rust Bar - a local taskbar for Windows 11. No network access.\n\n\
             rustbar.exe            replace the Windows taskbar\n\
             rustbar.exe --try      run beside the normal taskbar, change nothing\n\
             rustbar.exe --restore  bring the Windows taskbar back now\n\
             rustbar.exe --quit     stop a running Rust Bar\n\
             rustbar.exe --version  show the version\n\n\
             Bar: click an app to switch, again to minimize. Right-click an app for \
             a menu. Click the grid for Start and search. Click the clock for the \
             calendar, focus timer and clock settings. The tray pill has media keys, \
             volume and clipboard history. Ctrl+Alt+V opens clipboard history. \
             The box at the far right shows the desktop.\n\n\
             Data and log: %LOCALAPPDATA%\\Rust Bar\\rustbar.log\n\
             If Rust Bar crashes, a small guard process brings the taskbar back.",
        );
        return;
    }
    if has("--version") || has("-V") {
        info_box("Rust Bar", &format!("Rust Bar {}", VERSION));
        return;
    }
    if let Some(i) = args.iter().position(|a| a == "--guard") {
        if let Some(pid) = args.get(i + 1).and_then(|p| p.parse::<u32>().ok()) {
            taskbar::guard(pid);
        }
        return;
    }
    if has("--restore") {
        taskbar::show();
        return;
    }
    if has("--quit") {
        taskbar::quit_running();
        return;
    }
    let try_mode = has("--try");

    unsafe {
        // Per-monitor DPI awareness v2 (Windows 10 1703+).
        SetProcessDpiAwarenessContext(-4isize);
    }

    // One Rust Bar at a time.
    let mutex_name = w("Local\\RustBarSingleInstance");
    let mutex = unsafe { CreateMutexW(std::ptr::null_mut(), 0, mutex_name.as_ptr()) };
    let err = unsafe { GetLastError() };
    if err == ERROR_ALREADY_EXISTS {
        info_box("Rust Bar", "Rust Bar is already running.\nUse \"rustbar.exe --quit\" to stop it.");
        if mutex != 0 {
            unsafe {
                CloseHandle(mutex);
            }
        }
        return;
    }

    log(&format!(
        "rustbar {} starting (try_mode={})",
        VERSION, try_mode
    ));

    if !try_mode {
        taskbar::hide();
        taskbar::spawn_guard();
    }

    bar::run(try_mode);

    if !try_mode {
        taskbar::show();
    }
    log("rustbar exited");

    if mutex != 0 {
        unsafe {
            CloseHandle(mutex);
        }
    }
}
