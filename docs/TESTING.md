# How Rust Bar is checked

Checks run in two places: this Linux machine (pure crates only) and a real Windows 11 machine (the exe).
Record what ran and what did not. A check that did not run is not a pass.

## On Linux (no Windows needed)

```shell
cargo test -p rustbar-motion -p rustbar-shapes -p rustbar-core -p rustbar-compose
cargo check --workspace --target x86_64-pc-windows-gnu   # type-check of the Windows crates
```

The pure crates hold everything that can be decided without Windows:

| Crate | What the tests cover |
|---|---|
| `rustbar-motion` | spring reaches target and rests, retarget keeps position and speed, calm vs quick overshoot, big time steps stay finite |
| `rustbar-shapes` | colour hex/COLORREF, mix, contrast, readable text, WCAG AA on theme tokens, accent palettes, wallpaper colour pick, rectangles |
| `rustbar-core` | settings parse/render/fallback/broken-file keep (old 3-key files and new keys: edge, hide, strip, theme, accent), clock text, date math (`add_days`, civil round trip), clipboard rules and line format, bar layout (rows, island placement, scaling, drag reorder), auto-hide model (never/always/reaching, top/bottom edge, spring motion), pill state machine (priority, expiry, refresh), quick-add event parser, to-do file, event file + next event + reminder window, timer/stopwatch + duration parsing, calculator (arithmetic, `today + 90`, `% of`), launcher search (match quality, typo, wrong keyboard layout, history, bangs), secret filter, window switcher (cycle, filter, number jump, close), quick-settings tiles (defaults, toggle, order, settings line), `.ics` import (folding, escapes, all-day, bad lines), notifications list (mute, quiet, trim, unread), shortcut mapping (`Win+…`, `Alt+Tab`, `Win+Ctrl+V`), pinned grid + folders + parse/render, local AI limit JSON (percent, pace), language table (En/De/Ja), home panel text (greeting by hour with user name, date line, event when-label) |
| `rustbar-compose` | glass styles per theme, PNG writer round trip (tiny, multi-block, empty) |

## On Windows 11 (manual, per phase)

Start with `--try` first: it runs beside the normal taskbar and changes nothing.

Baseline to write down for each phase (Task Manager and a stopwatch):
- exe size, start-to-bar time, idle CPU with nothing touched, private memory for one 1080p screen.

Phase 1 checks:
- `rustbar.exe --render bar.png` writes a picture: a dark page with separate floating glass islands: a left island with Start and two app buttons, a centre lavender pill that says "24:10", and right islands for stats, media keys, clock and show desktop, with the page colour in the gaps.
- `rustbar.exe --render bar.png scale=1.5` writes the same picture at 1.5x (1800 x 165 px).
- `rustbar.exe --try` behaves as before: bar on every screen, app buttons, Start/search, clock, timer, clipboard, volume, media keys, show desktop.
- `rustbar.exe` hides the Windows taskbar; `--quit` brings it back; killing the process (also the tree) brings it back through the guard; `--restore` works after both are gone.

## Taskbar restore drill (run at each milestone)

1. Start normally, then `--quit` → taskbar back.
2. Start normally, kill the process in Task Manager → taskbar back (guard).
3. Start normally, "End task tree" → taskbar back (guard is outside the tree).
4. Kill both Rust Bar and the guard, then `rustbar.exe --restore` → taskbar back.
5. Start with `--try` → Windows taskbar never hides.

## Network check (each release)

`dumpbin /imports rustbar.exe` (or `objdump -p rustbar.exe | grep "DLL Name"`) must show only local
DLLs: `USER32`, `GDI32`, `SHELL32`, `KERNEL32`, `dwmapi`, `winmm`, `ntdll`, `msvcrt` and the CRT.
No `winhttp`, `wininet`, `ws2_32`, `urlmon`, `dnsapi`.

## Phase 2 manual checks on Windows (to do)

- Bar colours come from the theme. Default theme (`auto` → dark) and `accent=dusk` look like the old dark bar; `theme=light` gives a light bar with dark text; `accent=sea|mint|rose` changes the accent colour (Start grid, active tab, play glyph, timer chip).
- `edge=top` in `settings.ini`: the bar sits at the top of each screen, reserves the top strip as an AppBar (maximised windows end below it), and `--try` sits below the normal top taskbar.
- New keys in `settings.ini` are kept when the clock settings popup saves its two switches (the file must still have `edge`, `hide`, `strip`, `theme`, `accent`).
- Old `settings.ini` with only `clock24`, `seconds`, `clips` loads without errors.

## Phase 3 manual checks on Windows (to do)

- Click the centre pill (accent dot at rest) → the home panel opens above the bar and says "Good morning/afternoon/evening, <Windows user name>" with today's date and the clock.
- To-do tab: type an item, press Enter → it appears in the list and is saved to `%LOCALAPPDATA%\Rust Bar\todos.txt`. Click a row to tick it off (turns back on another click). Right-click a row to remove it. Restart Rust Bar → the list is still there.
- Calendar tab: type `Dentist tomorrow 3pm`, press Enter → the event appears under Upcoming with "Tomorrow 15:00". Right-click a row to remove it. Saved in `events.txt`.
- Timer tab: click 15/25/50 min, or type `10` / `1h30m` and press Enter → the countdown shows in the panel and in the centre pill. Stop clears it.
- Stash tab: click a clipboard row → the text is copied again and the panel closes.
- Esc closes the panel; clicking outside it closes it; opening Start, clock, clipboard or volume closes it and the other way round.

## v0.4 manual checks on Windows (to do)

- Live pill: with no timer, the centre pill shows "Good morning/afternoon/evening, <name>" and an accent dot. Click it → home panel grows out of the pill and fades in. Start a timer → pill becomes the timer capsule, then returns to the greeting after Done. `name=Rajkumar` in `settings.ini` changes the name; `greeting=0` shows only the dot.
- Motion: hover over an app button, Start, clock, tray buttons and the pill → the highlight fades in and out, not a hard cut. Click between two apps → the active background and the accent underline slide to the new app. `motion=calm` is slower with no bounce; `motion=off` changes at once with no timer.
- Settings: right-click an empty part of the bar → menu → Settings... → window opens above the bar. Pages on the left switch. Change Theme, Accent, Motion, Edge, Hide, Full-width strip, Stats island, Tray island, Clock seconds, Greeting, Size slider, Clock, First day, Language, name, Clipboard history → the bar updates at once and `%LOCALAPPDATA%\Rust Bar\settings.ini` keeps every key after a restart. Typing in "What to call you" works (Backspace, Enter to leave). Esc or clicking outside closes it.
- Auto-hide: `hide=always` → the bar hides; move the pointer to the screen edge → it shows; move away → it hides again. `hide=reaching` → the bar shows when the front window reaches the bar strip. `hide=never` → normal.
- Strip: `strip=1` → one full-width glass strip behind the islands (gaps are glass, not desktop).
- Size: slider 70%..150% → strip height and fonts scale, the bar still sits at the edge and reserved area matches.

## What was checked so far (2026-12-31, see `docs/smooth/STATUS.md` for each phase)

- Linux: pure crate tests pass. Counts: motion 6, shapes 16, core 148, compose 7, doctest 1 (178 tests).
- Linux: `cargo check --workspace --target x86_64-pc-windows-gnu` passes with no warnings.
- NOT checked: the exe was not linked or run (no Windows, no linker here). `--render` output has not been seen yet. No Windows UI change of Phase 2, 3 or the v0.4 settings/motion work has been seen.
- v0.4: the preview pictures were not re-taken (the preview host asked for sign-in), so `preview/bar.png` and `preview/home.png` still show the older look; `preview/bar.html` has the new live pill and settings mock.
- Wired: clipboard history skips secrets; Start popup uses ranked search + history (`habits.txt`) and local commands `timer 10` / `sum …`; `platform::store` reads/writes history, todos and events files; clicking the centre pill opens the home panel (greeting + user name, To-do, Calendar, Timer, Stash) with local file save.
- NOT wired yet: pill state machine for media/message/screenshot sources, player in the home panel, stopwatch/focus module in the clock popup, reminders; switcher and quick-settings panels; pins grid; auto-hide and drag reorder in the bar.
- Bar look: the bar now paints separate floating glass islands (Start + apps, centre pill, stats, tray, clock, show desktop) with a glossy sheen over the top part, a brighter top edge line, a slight accent tint, and a layered glass window (alpha 230 dark / 244 light, key colour magenta cleared before painting) so the desktop shows faintly through the glass. The window region is the union of those rounded islands, and the key colour makes the gaps clear too, so gaps are transparent and click-through even if the region call fails. This is type-checked only; the browser previews `preview/bar.png` (bar) and `preview/home.png` (home panel) show the same layout and colours. On Windows, check that text stays readable and clicks still work with the layered window.
