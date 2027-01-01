// Hides and restores the Windows taskbar. No system file is changed.
// A tiny guard process brings the taskbar back if this process dies.

use crate::ffi::*;
use crate::util::{log, null, w, zero};
use std::ffi::c_void;

fn tray_windows() -> Vec<HWND> {
    let mut v = Vec::new();
    unsafe {
        let primary = w("Shell_TrayWnd");
        let h = FindWindowW(primary.as_ptr(), null());
        if h != 0 {
            v.push(h);
        }
        let secondary = w("Shell_SecondaryTrayWnd");
        let mut prev: HWND = 0;
        loop {
            let h = FindWindowExW(0, prev, secondary.as_ptr(), null());
            if h == 0 {
                break;
            }
            v.push(h);
            prev = h;
        }
    }
    v
}

pub fn hide() {
    for h in tray_windows() {
        unsafe {
            if IsWindowVisible(h) != 0 {
                ShowWindow(h, SW_HIDE);
            }
        }
    }
}

pub fn show() {
    for h in tray_windows() {
        unsafe {
            ShowWindow(h, SW_SHOW);
        }
    }
}

// Runs as `rustbar.exe --guard <pid>`. Waits for the main process, then restores the taskbar.
pub fn guard(main_pid: u32) {
    unsafe {
        let h = OpenProcess(SYNCHRONIZE, 0, main_pid);
        if h != 0 {
            WaitForSingleObject(h, INFINITE);
            CloseHandle(h);
        }
    }
    show();
    log("guard: taskbar restored");
}

// Start a detached copy of this exe that brings the taskbar back when we are gone.
pub fn spawn_guard() {
    let exe = match std::env::current_exe() {
        Ok(p) => p,
        Err(_) => return,
    };
    let cmd = format!("\"{}\" --guard {}", exe.display(), unsafe { GetCurrentProcessId() });
    let mut cmd_w = w(&cmd);
    let mut si: STARTUPINFOW = zero();
    si.cb = std::mem::size_of::<STARTUPINFOW>() as u32;
    let mut pi: PROCESS_INFORMATION = zero();
    let ok = unsafe {
        CreateProcessW(
            null(),
            cmd_w.as_mut_ptr(),
            std::ptr::null_mut::<c_void>(),
            std::ptr::null_mut::<c_void>(),
            0,
            DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP,
            std::ptr::null_mut::<c_void>(),
            null(),
            &mut si,
            &mut pi,
        )
    };
    if ok != 0 {
        unsafe {
            CloseHandle(pi.hProcess);
            CloseHandle(pi.hThread);
        }
    } else {
        log("guard: could not start");
    }
}

pub fn quit_running() {
    unsafe {
        let cls = w("RustBarWindow");
        let h = FindWindowW(cls.as_ptr(), null());
        if h != 0 {
            PostMessageW(h, WM_CLOSE, 0, 0);
        }
    }
}
