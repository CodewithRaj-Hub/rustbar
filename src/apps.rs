use crate::ffi::*;
use crate::util::*;

#[derive(Clone)]
pub struct AppWindow {
    pub hwnd: HWND,
    pub title: String,
    pub icon: HICON,
    pub monitor: HMONITOR,
}

pub struct Launcher {
    pub name: String,
    pub target: String,
    pub lower: String,
    pub icon: HICON,
}

struct EnumCtx {
    list: Vec<AppWindow>,
    my_pid: u32,
}

const SKIP_CLASSES: [&str; 8] = [
    "Progman",
    "WorkerW",
    "Shell_TrayWnd",
    "Shell_SecondaryTrayWnd",
    "Windows.UI.Core.CoreWindow",
    "ApplicationManager_ImmersiveShellWindow",
    "MultitaskingViewFrame",
    "ForegroundStaging",
];

unsafe extern "system" fn enum_cb(hwnd: HWND, lp: LPARAM) -> BOOL {
    let ctx = &mut *(lp as *mut EnumCtx);
    if IsWindowVisible(hwnd) == 0 {
        return 1;
    }
    if GetWindow(hwnd, GW_OWNER) != 0 {
        return 1;
    }
    let ex = GetWindowLongPtrW(hwnd, GWL_EXSTYLE) as u32;
    if ex & WS_EX_TOOLWINDOW != 0 || ex & WS_EX_NOACTIVATE != 0 {
        return 1;
    }
    let mut cloaked: u32 = 0;
    if DwmGetWindowAttribute(
        hwnd,
        DWMWA_CLOAKED,
        &mut cloaked as *mut u32 as *mut std::ffi::c_void,
        4,
    ) == 0
        && cloaked != 0
    {
        return 1;
    }
    let mut pid: u32 = 0;
    GetWindowThreadProcessId(hwnd, &mut pid);
    if pid == ctx.my_pid {
        return 1;
    }
    let mut cbuf = [0u16; 64];
    let clen = GetClassNameW(hwnd, cbuf.as_mut_ptr(), cbuf.len() as i32);
    if clen > 0 {
        let cls = String::from_utf16_lossy(&cbuf[..clen as usize]);
        if SKIP_CLASSES.contains(&cls.as_str()) {
            return 1;
        }
    }
    let tlen = GetWindowTextLengthW(hwnd);
    if tlen <= 0 {
        return 1;
    }
    let mut tbuf = vec![0u16; tlen as usize + 1];
    let copied = GetWindowTextW(hwnd, tbuf.as_mut_ptr(), tbuf.len() as i32);
    if copied <= 0 {
        return 1;
    }
    let title = String::from_utf16_lossy(&tbuf[..copied as usize]);

    let mut icon: HICON = 0;
    let mut res: usize = 0;
    if SendMessageTimeoutW(hwnd, WM_GETICON, ICON_BIG, 0, SMTO_ABORTIFHUNG, 80, &mut res) != 0 {
        icon = res as HICON;
    }
    if icon == 0 {
        icon = GetClassLongPtrW(hwnd, GCLP_HICON);
    }
    if icon == 0 {
        icon = GetClassLongPtrW(hwnd, GCLP_HICONSM);
    }
    let monitor = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST);
    ctx.list.push(AppWindow { hwnd, title, icon, monitor });
    1
}

pub fn list_windows(my_pid: u32) -> Vec<AppWindow> {
    let mut ctx = EnumCtx { list: Vec::new(), my_pid };
    unsafe {
        EnumWindows(enum_cb, &mut ctx as *mut EnumCtx as LPARAM);
    }
    ctx.list
}

pub fn activate(hwnd: HWND) {
    unsafe {
        if IsIconic(hwnd) != 0 {
            ShowWindow(hwnd, SW_RESTORE);
        }
        let fg = GetForegroundWindow();
        let fg_tid = if fg != 0 {
            GetWindowThreadProcessId(fg, std::ptr::null_mut())
        } else {
            0
        };
        let cur = GetCurrentThreadId();
        if fg_tid != 0 {
            AttachThreadInput(cur, fg_tid, 1);
        }
        SetForegroundWindow(hwnd);
        if GetForegroundWindow() != hwnd {
            SwitchToThisWindow(hwnd, 1);
        }
        if fg_tid != 0 {
            AttachThreadInput(cur, fg_tid, 0);
        }
    }
}

// Show the desktop: minimize every app window. Call again to restore them.
pub fn toggle_desktop(windows: &[AppWindow]) {
    unsafe {
        let any_normal = windows.iter().any(|w| IsIconic(w.hwnd) == 0);
        if any_normal {
            for w in windows {
                if IsIconic(w.hwnd) == 0 {
                    ShowWindowAsync(w.hwnd, SW_MINIMIZE);
                }
            }
        } else {
            for w in windows {
                if IsIconic(w.hwnd) != 0 {
                    ShowWindowAsync(w.hwnd, SW_RESTORE);
                }
            }
        }
    }
}

pub fn launch(target: &str) {
    let op = w("open");
    let file = w(target);
    let r = unsafe {
        ShellExecuteW(0, op.as_ptr(), file.as_ptr(), null(), null(), SW_SHOWNORMAL)
    };
    if r <= 32 {
        log(&format!("launch failed: {} (code {})", target, r));
    }
}

fn icon_of(path: &str) -> HICON {
    let p = w(path);
    let mut sfi: SHFILEINFOW = zero();
    let r = unsafe {
        SHGetFileInfoW(
            p.as_ptr(),
            0,
            &mut sfi,
            std::mem::size_of::<SHFILEINFOW>() as u32,
            SHGFI_ICON | SHGFI_LARGEICON,
        )
    };
    if r != 0 {
        sfi.hIcon
    } else {
        0
    }
}

fn walk_lnk(dir: &std::path::Path, depth: u32, out: &mut Vec<(String, String)>) {
    if depth > 3 {
        return;
    }
    let rd = match std::fs::read_dir(dir) {
        Ok(r) => r,
        Err(_) => return,
    };
    for e in rd.flatten() {
        let p = e.path();
        if p.is_dir() {
            walk_lnk(&p, depth + 1, out);
        } else if p
            .extension()
            .map(|x| x.eq_ignore_ascii_case("lnk"))
            .unwrap_or(false)
        {
            if let Some(stem) = p.file_stem() {
                let name = stem.to_string_lossy().to_string();
                if name.trim().is_empty() {
                    continue;
                }
                out.push((name, p.to_string_lossy().to_string()));
            }
        }
    }
}

// Everything local: built-in Windows tools plus shortcuts in both Start menus.
pub fn load_launcher() -> Vec<Launcher> {
    let mut v: Vec<Launcher> = Vec::new();
    let windir = std::env::var("WINDIR").unwrap_or_else(|_| "C:\\Windows".to_string());
    let builtins: [(&str, &str); 9] = [
        ("Notepad", "notepad.exe"),
        ("Calculator", "calc.exe"),
        ("Paint", "mspaint.exe"),
        ("Terminal", "wt.exe"),
        ("Command Prompt", "cmd.exe"),
        ("Task Manager", "taskmgr.exe"),
        ("Control Panel", "control.exe"),
        ("File Explorer", "explorer.exe"),
        ("Settings", "ms-settings:"),
    ];
    for (name, target) in builtins {
        let icon = if target.ends_with(".exe") {
            icon_of(&format!("{}\\System32\\{}", windir, target))
        } else {
            icon_of(&format!("{}\\System32\\shell32.dll", windir))
        };
        v.push(Launcher {
            name: name.to_string(),
            target: target.to_string(),
            lower: name.to_lowercase(),
            icon,
        });
    }

    let mut lnks: Vec<(String, String)> = Vec::new();
    for var in ["ProgramData", "APPDATA"] {
        if let Ok(base) = std::env::var(var) {
            let dir = std::path::Path::new(&base)
                .join("Microsoft")
                .join("Windows")
                .join("Start Menu")
                .join("Programs");
            walk_lnk(&dir, 0, &mut lnks);
        }
    }
    lnks.sort_by(|a, b| a.0.to_lowercase().cmp(&b.0.to_lowercase()));
    lnks.dedup_by(|a, b| a.0.eq_ignore_ascii_case(&b.0));
    for (name, path) in lnks.into_iter().take(600) {
        let icon = icon_of(&path);
        v.push(Launcher {
            lower: name.to_lowercase(),
            name,
            target: path,
            icon,
        });
    }
    log(&format!("launcher: {} entries", v.len()));
    v
}
