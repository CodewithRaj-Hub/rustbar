# Rust Bar

A local-only taskbar for Windows 11, written in Rust. One small `.exe`, no installer, no account, no network code.

Rust Bar takes the place of the Windows taskbar: a thin bar at the bottom of the screen with running apps, Start and search, a clock with calendar and a focus timer, CPU/RAM read-out and a show-desktop button.

![Rust Bar icon](assets/icon.png)

## Download

Get the ready-made exe from the Releases page:

<https://github.com/CodewithRaj-Hub/rustbar/releases/latest>

Each release has `rustbar.exe` as an attached file. End users click it and save the file.

## Private by design

- The program imports only local Windows DLLs: `USER32`, `GDI32`, `SHELL32`, `KERNEL32`, `dwmapi`, `ntdll`, `msvcrt`.
- No network library is linked at all (`winhttp`, `wininet`, `ws2_32` are absent). Nothing can leave the PC.
- No update check, no telemetry, no optional cloud services.
- Settings and log stay in `%LOCALAPPDATA%\Rust Bar`.

## Features

- Replaces the taskbar: hides `Shell_TrayWnd` and the secondary taskbar windows, registers as an AppBar so maximized windows stop above the bar.
- Works on every screen: one bar on each monitor, each with its own scale. A bar lists the windows on its own screen. Plug or unplug a screen and the bars follow.
- Every open window is reachable: app buttons fill the bar, and the rest go into a `+N` button at the end that opens a list of the remaining windows.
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

On Windows:

1. Install Rust: <https://rustup.rs>.
2. Install the Visual Studio C++ build tools (the "Desktop development with C++" workload). Rust needs them to link the exe.
3. Install Python and Pillow, then make the icon files (they are generated, not stored):

```
pip install pillow
cd assets
python make_icon.py
```

4. Build:

```
cargo build --release
```

The exe is in `target\release\rustbar.exe`. There are no dependencies.

To embed the icon and version info, compile `assets/icon.rc` to `assets/icon.o` with `windres` (from MinGW-w64), then build with the object file:

```
windres assets/icon.rc -O coff -o assets/icon.o
set RUSTFLAGS=-C link-arg=%CD%\assets\icon.o
cargo build --release
```

## Put a new exe online

End users download the exe from GitHub Releases:

1. Open <https://github.com/CodewithRaj-Hub/rustbar/releases>.
2. Click **Draft a new release**.
3. Set the tag (for example `v0.1.0`) and the title.
4. Attach your new `rustbar.exe` to the release.
5. Click **Publish release**.

The file is then at:

<https://github.com/CodewithRaj-Hub/rustbar/releases/latest/download/rustbar.exe>

Bump `version` in `Cargo.toml` and in `assets/icon.rc` before a new release.

## Sign the exe (optional)

Windows SmartScreen warns about unknown apps that have no digital signature. This is done by Windows, not by Rust Bar. A self-made certificate does not stop the warning. To sign the exe you need a code-signing certificate from a trusted certificate authority (or Azure Trusted Signing). Then run:

```
signtool sign /fd SHA256 /f cert.pfx /p PASSWORD rustbar.exe
```

`signtool` comes with the Windows SDK. With a valid signature, SmartScreen stops warning users.

## Code

| File | Part |
| --- | --- |
| `src/ffi.rs` | Win32 bindings (raw FFI, no crates) |
| `src/util.rs` | strings, colours, GDI drawing helpers, calendar maths |
| `src/bar.rs` | bar windows (one per screen), AppBar, painting, mouse, overflow list, 2 Hz refresh |
| `src/popups.rs` | Start/search popup, clock/calendar/focus-timer popup |
| `src/apps.rs` | window list, activation, show desktop, Start Menu launcher |
| `src/sysmon.rs` | CPU and RAM counters |
| `src/taskbar.rs` | hide/show the Windows taskbar, guard process |
| `src/main.rs` | command line, single instance, startup |
| `assets/` | icon, version resource, icon drawing script |

## Known limits (0.1.0)

- The Windows notification area (system tray icons) is not replaced. Windows 11 draws the tray inside its own XAML taskbar, not in classic Win32 windows, so its icons cannot be moved into Rust Bar. While Rust Bar hides the taskbar, tray icons are hidden too. For full tray access, run `rustbar.exe --try` beside the normal taskbar.
- Keyboard shortcuts of the Windows taskbar (Win+number, Win+A, Win+N) are not replaced.
- Run on Windows 11 only. This build was cross-compiled on Linux and has not been run on Windows yet. Use `--try` first.
- The exe is unsigned, so Windows SmartScreen may warn on first start. See "Sign the exe" above.
