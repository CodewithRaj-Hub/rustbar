# Rust Bar

A local-only taskbar for Windows 11, written in Rust. One small `.exe`, no installer, no account, no network code.

Rust Bar takes the place of the Windows taskbar: a thin bar at the bottom of the screen with running apps, Start and search, a clock with calendar and a focus timer, CPU/RAM read-out and a show-desktop button.

Download page: see `docs/index.html`. Page live at https://rustbar-lb7ain-preview.freebuff.site

## Private by design

- The program imports only local Windows DLLs: `USER32`, `GDI32`, `SHELL32`, `KERNEL32`, `dwmapi`, `ntdll`, `msvcrt`.
- No network library is linked at all (`winhttp`, `wininet`, `ws2_32` are absent). Nothing can leave the PC.
- No update check, no telemetry, no optional cloud services.
- Settings and log stay in `%LOCALAPPDATA%\Rust Bar`.

## Features

- Replaces the taskbar: hides `Shell_TrayWnd` and the secondary taskbar windows, registers as an AppBar so maximized windows stop above the bar.
- Running-app buttons with icons and titles, active-window highlight; click to switch, click again to minimize.
- Right-click an app: Bring to front, Minimize, Close window.
- Start and search popup: built-in Windows tools plus shortcuts from both Start Menu folders; type to filter; Enter opens the first match; `Run "…"` opens a command, file or address.
- Clock popup: big time, full date, month calendar with previous/next month.
- Focus timer: 15, 25 or 50 minutes; countdown chip in the bar; beep and "Done" when finished.
- CPU and RAM usage in the bar. All numbers are read from the local system.
- Show desktop button at the far right (minimize all; click again to bring windows back).
- `--try` mode: runs beside the normal taskbar and changes nothing.
- Crash guard: a tiny second process brings the Windows taskbar back if Rust Bar is killed or crashes.
- App icon and version info are inside the exe.
- No administrator rights. No system file is changed.

## Run

```
rustbar.exe            replace the Windows taskbar
rustbar.exe --try      run beside the normal taskbar, change nothing
rustbar.exe --restore  bring the Windows taskbar back now
rustbar.exe --quit     stop a running Rust Bar
rustbar.exe --version
rustbar.exe --help
```

## Build

On Windows with Rust and the Visual Studio C++ build tools:

```
cargo build --release
```

The exe is in `target\release\rustbar.exe`. There are no dependencies.

The icon and version info are in `assets/icon.rc`. The icon pictures (`assets/icon.ico`, `assets/icon.png`) and the compiled object (`assets/icon.o`) are build files, not stored here. Make them first:

```
python assets/make_icon.py                      (needs Pillow)
windres assets/icon.rc -O coff -o assets/icon.o (GNU tools)
set RUSTFLAGS=-C link-arg=%CD%\assets\icon.o
cargo build --release
```

Without the icon step the program still builds, but the exe has no icon and no version info.

## Code

| File | Part |
| --- | --- |
| `src/ffi.rs` | Win32 bindings (raw FFI, no crates) |
| `src/util.rs` | strings, colours, GDI drawing helpers, calendar maths |
| `src/bar.rs` | bar window, AppBar, painting, mouse, 2 Hz refresh |
| `src/popups.rs` | Start/search popup, clock/calendar/focus-timer popup |
| `src/apps.rs` | window list, activation, show desktop, Start Menu launcher |
| `src/sysmon.rs` | CPU and RAM counters |
| `src/taskbar.rs` | hide/show the Windows taskbar, guard process |
| `src/main.rs` | command line, single instance, startup |
| `assets/` | icon script and version resource |
| `docs/` | download page (add `rustbar.exe`, `icon.png` and `favicon.ico` before GitHub Pages) |

## Known limits (0.1.0)

- The Windows notification area (system tray icons) is not replaced. While Rust Bar hides the taskbar, tray icons are hidden too.
- Primary screen only. Secondary screens keep the normal taskbar (hidden) and no Rust Bar.
- Keyboard shortcuts of the Windows taskbar (Win+number, Win+A, Win+N) are not replaced.
- The bar shows only as many app buttons as fit; there is no overflow list.
- Run on Windows 11 only. This build was cross-compiled on Linux and has not been run on Windows yet. Use `--try` first.
- The exe is unsigned, so Windows SmartScreen may warn on first start.
