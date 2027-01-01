# Rust Bar

A local-only taskbar for Windows 11, written from scratch in Rust. One small `.exe`, no installer, no account, no network code. MIT licence.

Rust Bar takes the place of the Windows taskbar: a floating island bar at the bottom of each screen with running apps, Start and search, media keys, volume, clipboard history, a clock with calendar and focus timer, CPU/RAM/battery read-out and a show-desktop button.

![Rust Bar icon](assets/icon.png)

## Download

Get the ready-made exe from the Releases page:

<https://github.com/CodewithRaj-Hub/rustbar/releases/latest>

Each release has `rustbar.exe` as an attached file.

## Private by design

- The program uses only Windows DLLs that are already on the PC: `USER32`, `GDI32`, `SHELL32`, `KERNEL32`, `dwmapi`, `winmm`.
- No network library is linked at all (`winhttp`, `wininet`, `ws2_32`, `urlmon` are absent). Nothing can leave the PC.
- No update check, no telemetry, no account, no cloud services.
- Settings, clipboard history and log stay in `%LOCALAPPDATA%\Rust Bar`.

## Features (0.5.0 work in progress)

Version 0.5.0 makes the bar cleaner and the settings wider, on top of the rebuild toward
`docs/smooth/DESIGN.md` and `docs/smooth/PLAN.md`. Name, no-network rule and data folder stay the
same: Rust Bar, no network code, `%LOCALAPPDATA%\Rust Bar`.

New in 0.5.0:

- **Icon-only app island**: each app shows only its icon (40 px). Windows of the same app
  share one icon, with a small count badge. Click goes to the next window of the app;
  right-click lists all its windows and has Minimize all / Close all.
- **Live pill always visible**: the app island now stops before the centre pill, so many
  open apps no longer cover the greeting. The stats island also steps aside when the pill
  is wide.
- **App name on the pill**: while you point at an app icon, the pill shows that app name.
- **Cleaner glass**: smooth top-to-bottom gradient on rounded islands, one light rim line,
  soft hover highlight, icon lift, and settings for tint, shadows, round corners and border.
- **More settings, 14 pages**: General, Appearance, Bar, Islands, Apps and windows, Home panel,
  Quick settings, Start and search, Notifications, Shortcuts, AI limits, Weather and accounts,
  Privacy, About. Long pages scroll with the mouse wheel. New worked options: background
  (Live/Wallpaper/Solid), tint, shadows, round corners, border, distance from the edge,
  keep space for the bar, open apps per screen, several windows of an app (Next one / Show all /
  An icon each), mouse wheel over an app (Off / Its windows / Volume), middle-click to close an
  app, show names while pointing, badges, grow home panel from the pill, start with Windows.
  Options that are saved for a later build say so on their row.
- **Bar options wired** (0.4.0 list follows).

New in 0.4.0:

- **Live pill**: the centre pill shows the timer, else the greeting with your name
  ("Good morning, Rajkumar") and an accent dot, else a dot. Click it for the home panel.
- **Smooth motion**: springs for hover (app buttons, Start, pill, clock, tray, show desktop),
  the active-app highlight and underline (app switch) and the pill width. The 15 ms timer runs
  only while something moves. `motion=full|calm|off`.
- **Home panel** grows out of the pill rect (spring + fade).
- **Settings window**: right-click an empty part of the bar → Settings... Pages: General
  (language, name, size, clock, first day of week), Appearance (theme, accent, motion), Bar
  (edge, hide by itself, full-width strip), Islands (stats, tray, seconds), Home panel, Start and
  search, Clipboard, Shortcuts, Privacy, About. Every change saves `settings.ini` at once.
- **Bar options wired**: `hide=never|always|reaching` auto-hide with edge reveal, `strip=1`
  full-width strip, `size=70..150`, `stats=0`, `tray=0`.
- The code is still only local crates. No Smooth code, text or images were copied.

New in 0.3.0 (behaviour of the 0.2 bar is unchanged):

- The code is split into local crates: `rustbar-motion` (springs), `rustbar-shapes` (colours, theme
  tokens, wallpaper palettes, rectangles), `rustbar-core` (settings, clock math, clipboard rules,
  bar layout), `rustbar-compose` (glass style, small PNG writer), `rustbar-platform` (Windows calls),
  `rustbar-shell` (the bar, popups, render check). No external crates were added.
- `rustbar.exe --render bar.png [scale=1.5]` saves a picture of the bar with made-up data (no window).
- Settings keep the same file and keys; an unreadable settings file is now kept aside as
  `settings.broken.ini`.

The 0.2.0 feature list is below and still applies to the running bar.

## Features (0.2.0)

- Replaces the taskbar: hides `Shell_TrayWnd` and the secondary taskbar windows, registers as an AppBar so maximized windows stop above the bar.
- Works on every screen: one bar on each monitor, each with its own scale. A bar lists the windows on its own screen. Plug or unplug a screen and the bars follow.
- Every open window is reachable: app buttons fill the bar, and the rest go into a `+N` button at the end that opens a list of the remaining windows.
- Running-app buttons with icons and titles, active-window highlight; click to switch, click again to minimize.
- Right-click an app: Bring to front, Minimize, Close window.
- Start and search popup: built-in Windows tools plus shortcuts from both Start Menu folders; type to filter; Enter opens the first match; `Run "..."` opens a command, file or address.
- Tray pill with media keys: previous, play/pause, next.
- Volume: shows the output volume in the bar; click opens a popup with a slider, `-10`, `Mute` and `+10`.
- Clipboard history: keeps the last 30 text clips on the PC. Click `CLIP` or press `Ctrl+Alt+V` to open the list; click a clip to copy it back. Stored in `%LOCALAPPDATA%\Rust Bar\clips.txt`.
- Clock popup: big time, full date, month calendar with previous/next month, focus timer (15, 25 or 50 minutes) and clock settings.
- Clock settings: 24-hour or 12-hour form, with or without seconds. Saved in `%LOCALAPPDATA%\Rust Bar\settings.ini`.
- Focus timer: countdown chip in the bar; beep and "Done" when finished.
- CPU, RAM and battery read-out in the bar. All numbers come from the local system.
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
rustbar.exe --render bar.png [scale=1.5]  save a picture of the bar
```

## Build

On Windows:

1. Install Rust: <https://rustup.rs>.
2. Install the Visual Studio C++ build tools (the "Desktop development with C++" workload). Rust needs them to link the exe.
3. Install Python and Pillow, then make the icon files:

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

Cross-compile from Linux with mingw-w64:

```
cargo build --release --target x86_64-pc-windows-gnu
```

## Sign the exe (optional)

Windows SmartScreen warns about unknown apps that have no digital signature. A self-made certificate does not stop the warning. To sign the exe you need a code-signing certificate from a trusted certificate authority (or Azure Trusted Signing). Then run:

```
signtool sign /fd SHA256 /f cert.pfx /p PASSWORD rustbar.exe
```

## Code

| File | Part |
| --- | --- |
| `src/main.rs` | command line, single instance, startup |
| `crates/motion/` | spring solver (position, speed, target; interruptible) |
| `crates/shapes/` | colours, theme tokens (light/dark), named wallpaper accents, palette from samples, rectangles |
| `crates/core/` | settings text and fallback, clock and calendar math, clipboard rules, bar layout |
| `crates/compose/` | glass style from theme tokens, small PNG writer |
| `crates/platform/` | Win32 bindings, taskbar hide/guard, sound volume and media keys, window list and launcher, clipboard, CPU/RAM/battery, GDI drawing helpers |
| `crates/shell/` | bar windows and painting, popups (Start, clock, volume, clipboard), `--render` |
| `docs/smooth/` | design and plan for the 0.3 rebuild |
| `assets/` | icon, version resource, icon drawing script |

## Known limits

- The Windows notification area (system tray icons) is not replaced. Windows 11 draws the tray inside its own XAML taskbar, not in classic Win32 windows, so its icons cannot be moved into Rust Bar. While Rust Bar hides the taskbar, tray icons are hidden too. For full tray access, run `rustbar.exe --try` beside the normal taskbar.
- Keyboard shortcuts of the Windows taskbar (Win+number, Win+A, Win+N) are not replaced.
- Run on Windows 11 only. This build was cross-compiled on Linux and has not been run on Windows yet. Use `--try` first.
- The exe is unsigned, so Windows SmartScreen may warn on first start. See "Sign the exe" above.

## Licence

MIT. See `LICENSE`.
