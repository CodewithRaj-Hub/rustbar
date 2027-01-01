# Smooth Recreation — Plan

Companion to `docs/smooth/DESIGN.md`. This plan turns the design into buildable phases for **this project** (`rustbar`, a zero-dependency Rust taskbar for Windows 11) and for the **website** in `docs/`.

Guiding rules:
- Ship a working exe at the end of every phase. `--try` always works.
- Clean-room: no code, text, images or fonts from `smoothapp.dev` / `fursonek/smooth`.
- **Name stays Rust Bar. No network code at all.** Every task that needs the internet is removed from this plan (web search, weather, GitHub activity, calendar URLs, lyrics, AI-limit URLs, update check, remote agent services). Do not add network DLLs to the import table.
- Every phase has a check. A phase is done only when its check passes.
- Feature order follows the P0 / P1 / P2 table in the design (B1).

---

## Milestone map

| Milestone | Phases | Result |
|---|---|---|
| M0 | 0–1 | Crates + design system + `--render`; looks like a modern glass bar (screen only) |
| M1 | 2–3 | New bar on every screen + pill + home panel basics + tasks/notes — daily usable |
| M2 | 4–6 | Start/search, Alt+Tab switcher, quick settings, clipboard with pictures |
| M3 | 7–8 | Settings UI, i18n, accessibility, keyboard shortcuts, extras (weather, AI limits, agents) |
| M4 | 9–10 | Install/uninstall, update, website recreation, release |

---

## Phase 0 — Baseline and guardrails

**Tasks**
- `cargo check` the current exe; confirm it builds for Windows (`cargo check --target x86_64-pc-windows-gnu` or on Windows).
- Write a short `docs/TESTING.md`: `--try` on Windows, what to look at each phase, how to verify taskbar restore (quit, task kill, kill process tree, reboot).
- Record baseline numbers: exe size, start-to-bar, idle CPU, private memory (one screen).
- Add `--render <view> out.png` stub in `src/main.rs` (even before views exist, render one bar frame) so later phases have picture checks.
- Freeze `config` file format v1 (Rust Bar `settings.ini` stays readable; new keys under `[bar]`, `[islands]`, `[apps]`, `[quick]`, `[notify]`, `[privacy]`).

**Check:** exe builds; `--render bar out.png` writes a PNG on Windows; tests pass: `cargo check --target x86_64-pc-windows-gnu` (Linux) or `cargo build` (Windows).

**Files:** `src/main.rs`, `docs/TESTING.md`.

---

## Phase 1 — Design foundation (crates + visual system)

**Tasks**
- Turn the root crate into a workspace: `crates/motion`, `crates/shapes`, `crates/compose`, `crates/core`, `crates/platform`, `crates/shell`, bin stays at root (`src/main.rs` re-export or move to `apps/rustbar/main.rs`).
- Move existing code without behaviour change: `ffi.rs` → `platform/src/raw.rs`; `util.rs` → `core` (strings, dates, calendar math) + `compose` (GDI paint helpers); `sysmon.rs` → `platform`; `settings.rs` → `core/src/config.rs`; etc. One move commit per crate.
- `motion`: damped spring `{pos, vel}` with `target, stiffness, damping`, `step(dt)`; interrupted by new target; tests: converges, no motion when target == current, velocity preserved.
- `shapes`: colour type, light/dark token set from DESIGN A3, wallpaper palette extraction (sample downscaled bitmap → 3 dominant colours → accent/tint), contrast check helper; tests on fixed images/sample colours.
- `compose`: `Glass { backdrop, tint, rim, shadow, radius }`; painter for rounded rect, text (DirectWrite or GDI+ for quality), shadow, image; `Ui` view recorder skeleton (hits + names + focus).
- Tokens in `core/src/theme.rs`: colours, radii, sizes; light and dark.
- `--render` paints the bar frame using `compose` + tokens.

**Check:** `cargo test -p motion -p shapes -p core`; `--render bar out-light.png` and `out-dark.png` show a calm glass bar at 1× and 1.5× scale.

**Estimate:** 3–5 days.

**Files:** workspace `Cargo.toml`, `crates/*`, `src/main.rs`.

---

## Phase 2 — Bar shell v2 (P0)

**Tasks**
- Per monitor: replace the single bar window with the showing + input window pair (DESIGN B3): showing = layered, click-through, no redirection bitmap; input = invisible with `SetWindowRgn` cut to interactive areas.
- `core/src/layout.rs`: three rows of islands (left, centre, right), island ids (`apps`, `clock`, `status`, `media`, `show_desktop`, …), hit placement, drag-reorder targets, panel open direction (toward centre).
- Event loop per DESIGN B5: window procs push to queue → drain → dirty topics → repaint → sleep in `GetMessage`.
- Painting the bar with `Glass` (start with `solid` + `wallpaper` backdrop; `live` blur if simple, else defer to Phase 8).
- Bar behaviour: `bar.edge` bottom/top/left/right (left/right upright rows), `bar.hide` (never / always / reaching window), edge reveal spreading from the pointer, `bar.strip` single full-width strip, AppBar reserve + re-assert on work-area change + follow moved maximised windows.
- Islands: apps row (running buttons, active highlight, right-click menu, middle/shift click, overflow "+N"), clock (with seconds/date formats), status (CPU/RAM/battery — existing numbers), tray pill (media keys), show-desktop; drag to reorder islands and apps.
- Spring animation for bar appear, island hover, edge reveal; `reduced motion` and `energy saving` switches (jump / calm).
- `--render bar` with options `left=... set=... scale=...`.

**Check (Windows):** `--try`; bar shows on two screens, reorders by drag, hides/shows from edge, maximised window ends above bar; killing the process restores the taskbar; idle CPU ≤ 1 %; memory and exe size recorded in `docs/TESTING.md`.

**Estimate:** 6–8 days.

---

## Phase 3 — Pill, home panel, timers, to-do, calendar (P0/P1)

**Tasks**
- `shell/src/pill.rs`: pill state machine: `music | message | code | timer | event | volume | mic | camera | screenshot | download | update | idle`. One source at a time by priority + recency; auto-return to idle.
- Pill interactions: click → home panel (grow with spring from the pill rect to panel rect); drag text/files/pictures out (start with files/text, picture later); wheel → volume; hover on player → play/pause/next after 140 ms.
- `shell/src/views/home.rs`: player (title, art if available, seek, own volume), timers tab (timer, stopwatch, focus with break), stash tab (clipboard list, dropped files), to-do tab, notifications tab, calendar tab (month + agenda + quick add "Dentist 3pm tomorrow" parser in `core/src/dates.rs`).
- Store: `todos.json`, `events.json`, timer state persisted; atomic writer thread in `core/src/store.rs`; reminders → pill and toast; video-call link → join button.
- Media session metadata via Windows media transport controls (`platform/src/media.rs`); wave animation driven by audio peak (only while playing).

**Check:** timer 10 min set from panel survives restart; "tomorrow 3pm Dentist" creates an event and reminds; drag a file onto the pill and drag it out into Explorer; reduced motion shows no wave.

**Estimate:** 5–7 days.

---

## Phase 4 — Start, search and launcher (P0/P1)

**Tasks**
- `core/src/search.rs`: index of Start Menu shortcuts (existing), desktop programs, Windows tools list, settings pages (URI shortcuts), Steam games (read `libraryfolders.vdf` + `appmanifest_*.acf`, local only), files (via Windows Search index or folder scan — start with a local folder scan), history (`habits.json`, last 400).
- Ranking: prefix > word-start > substring; typo tolerance (Damerau distance ≤ 1 for len ≥ 4); wrong-keyboard-layout mapping (En↔Ru); learned order.
- Bang words (local only): `timer 10`, `stopwatch`, `sum <expr>` (`core/src/expr.rs` for sums like `today + 90`, percentages). No web rows: no network code.
- Start view: search field, results list, selected-row buttons (`→` focuses), pinned grid (drag order, drop-on-app makes a folder, folder sheet grows from icon), all-apps grid/list with letter index.
- Right-click: pin/unpin, run as admin, open file location, uninstall (goes to Installed apps or app uninstaller).
- Open position: from pill, at button, or screen centre; floating panels option (panel opens without moving bar icons).
- Keys: `Win` / `Ctrl+Esc` open, `Win+1..9` apps with `Shift` new window; low-level hook thread in `platform/src/keys.rs` (state machine, testable) — start with only Start/launcher keys.

**Check:** type "timr 10" + Enter starts timer; wrong layout test with layout pairs (e.g. Russian "есл" → "Win"); pin two apps then drag one onto other → folder; `Win+1..9` switches apps; `sum 2+2` and `today + 90` give right answers.

**Estimate:** 6–8 days.

---

## Phase 5 — Switcher (Alt+Tab), notifications, tray icons (P1)

**Tasks**
- `platform/src/switcher.rs`: on `Alt` hold + `Tab`, overlay view with live window thumbnails (`compose/thumbs.rs` via DWM thumbnails, fallback: window icon + title), selection movement, type-to-filter, number jump, `Delete`/`Ctrl+W` close, release Alt commits; `Esc` cancels.
- Notifications: read notifications from Windows (WinRT `UserNotificationListener` with permission, or the notification database read-only as fallback), show in pill + home panel, optional hide Windows banners (move the banner window off-screen; restored when app exits), per-app on/off, "show new ones: off" mode.
- Tray icon host: window of class `Shell_TrayWnd` in front of Explorer's; relay `Shell_NotifyIcon` requests; parse tray icon protocol (documented by ManagedShell notes — use public protocol knowledge, implement independently, never panic on bad bytes, fuzz with random inputs); render icons; click/right-click; drag pin to bar; hide icons list; `Win+B` focus.
- GPU/disk/network islands (counters via `GetSystemTimes`, `GlobalMemoryStatusEx` already, GPU Engine counters via `D3DKMT`/PDH, `GetDiskFreeSpaceEx`, network via `GetIfEntry2`).

**Check:** `Alt+Tab` with 5 windows shows thumbnails, number key jumps, Delete closes; a new tray icon appears in quick settings and can be pinned to the bar; all bytes fuzz test does not panic.

**Estimate:** 6–8 days.

---

## Phase 6 — Quick settings, clipboard, screenshot (P1)

**Tasks**
- `shell/src/views/quick.rs` + `platform/src/quick.rs`: tiles (Wi-Fi, Bluetooth, sound output, brightness incl. external via DDC/CI, power mode, colour picker, night light, language, dark mode, airplane, hotspot, VPN, battery saver, mute mics); tile picker and ordering in settings; per-app volume via WASAPI session enumeration; device batteries via `GetPnpDeviceProperty` / Bluetooth battery property.
- Clipboard history: `Win+V` overlay list (`views/clips.rs`); watcher (`WM_CLIPBOARDUPDATE`) for text, links, colours, files, pictures; storage folder `stash/` with one sub-folder per picture and a friendly name; limits count/age; search, arrows, Enter pastes at previous focus (`SendInput` after restore); pin favourites; format tabs (`Ctrl+Tab`); secrets filter in `core/src/secrets.rs` (token/key patterns; unit tests with real-looking safe cases); skip password-manager clipboard exclusion formats; encrypt store (DPAPI per user) or mark sealed.
- Pictures: OCR via Windows OCR API (`platform/src/ocr.rs`), QR generation in `core/src/qr.rs` (pure Rust, ≤ ~850 bytes, low EC) + rendering; drag-out of pictures (staged as normal files first).
- Screenshot-in-pill: watch screenshots folder for new `Win+Shift+S` output, copy into pill, fly-in animation, drag-out, quick annotate view (pen strokes, save a copy), auto-dismiss timer; optional completed-download watch.

**Check:** copy text → `Win+V` → Enter pastes; copy an image → visible thumbnail → drag into a chat; copy a fake token → not stored; `Win+Shift+S` result lands in pill and can be dragged out; QR of a link scans from a phone.

**Estimate:** 6–8 days.

---

## Phase 7 — Settings, accessibility, i18n, input extras (P1)

**Tasks**
- Settings UI (`views/settings.rs`): left nav + search; pages General, Bar, Islands, Apps and windows, Quick settings, Notifications, Privacy, AI limits, About; controls per DESIGN; per-monitor overrides under `bar.screens`; export/import settings file; config.toml re-read on save, wrong value falls back alone, unreadable kept as `config.broken.toml`.
- File pickers/dialogs: use Win32 `IFileOpenDialog` (no external crate) or a simple built-in picker if COM interop is too heavy for now (mark `ponytail:` ceiling).
- Accessibility: every hit carries name/role/state/editable; focus ring; keyboard navigation moves focus; live-region announcements for focus change; contrast theme support (solid glass, outlines); reduce motion follows Windows setting.
- i18n: `core/src/lang/` string tables, `t(key)` everywhere; English first; add 2–3 languages as validation (e.g. German, Japanese) — the original's language files are not copied.
- Input extras: `Win+A` quick, `Win+N` notifications, `Win+X` power menu list, `Win+Ctrl+V` per-app volume, wheel over bar (volume or virtual desktops), touch (tap/long press/fling scroll/OSK lift), RTL mirroring for bar layout (`core` layout flipped at one place).
- Text rendering: bidi and RTL via DirectWrite; Arabic/Hebrew strings read right-to-left.

**Check:** change a setting in UI → `config.toml` updates and hand edits apply on save; keyboard-only walkthrough of bar, Start, quick settings, settings; screen reader reads names on Windows; German UI shows no clipped labels; RTL screenshot mirrored correctly.

**Estimate:** 6–8 days.

---

## Phase 8 — Extras (P2, local only), AI limits, agents, install

No network code in this or any phase.

**Tasks**
- World clocks (pure date math), local `.ics` file import (file path the user picks; `core/src/ics.rs` parser), local calendar math (no remote calendars).
- AI plan limits from **local files only**: T3 Code `desktop-settings.json` / SQLite `statev2.sqlite` (read-only, one query), Claude app/Code files (`claude*.json`), Codex, Orca status line, custom JSON **file** path (no URL source); rings on bar; detail panel (left %, reset, pace); never store keys; no CLI launching for numbers.
- Agent session status from local files only (T3 Code SQLite, Copilot logs, OpenCode DB read-only) → pill events; off by default.
- No update check, no download. Manual update only: the user replaces the exe; `--handover` stays as a local helper for that (`rustbar.exe --handover` waits for the old copy to exit, starts the new one, watches it for 20 s, renames back on failure).
- Install/uninstall: `--install` copies exe to `%LOCALAPPDATA%\Programs\Rust Bar`, Start shortcut, Installed apps entry (HKCU); `--uninstall` removes all; `--render` views finished.

**Check:** `dumpbin /imports rustbar.exe` (or `objdump -p | grep "DLL Name"`) lists only local DLLs: no `winhttp`, `wininet`, `ws2_32`, `urlmon`, `dnsapi`; each local file feature works with the file in a temp folder; `--install`/`--uninstall` leave no registry/file residue; `--handover` rollback tested with a broken fake exe.

**Estimate:** 5–7 days.

---

## Phase 9 — Website recreation (parallel, 3–4 days)

Can start right after Phase 1 tokens exist, because the tour frames come from the app's own `--render` gallery. If app renders are not ready, use HTML mock frames first.

**Tasks**
- Decide open question 2 (plain `docs/` recommended) and 3 (pre-rendered webp frames recommended).
- Write own copy following DESIGN A2 (new wording; do not translate the original).
- Build `docs/index.html` + `docs/site.css` + `docs/tour.js` + `docs/img/tour/*.webp` + `docs/release.json` + own favicon/OG image.
- Tokens from A3 in both schemes; four palettes (dusk, sea, mint, rose) that override accent/tint and switch bar skins.
- Tour: 9 steps, camera (two per step), beats, scroll observer, rail dots, chips, replay/pause, reduced motion, lazy `data-src` preload of next step.
- Film dialog (optional): short recording of our build + poster; keep `preload="none"`.
- `release.json` generated on release (version, size, stars, sha) and fetched by the page.
- Accessibility pass per A7; contrast check.
- Add a `scripts/` render helper: `rustbar --render <view>` → PNG → webp for tour frames.

**Check:** site opens from `docs/` with a static server; `node --check docs/tour.js`; manual browser pass: scroll through all 9 steps, palette switch, FAQ, film dialog, copy SHA, reduced motion; Lighthouse ≥ 95 performance/accessibility (manual run on user's side); no console errors.

**Estimate:** 3–4 days (with frames ready).

---

## Phase 10 — Polish, docs, release (M4)

**Tasks**
- README rewritten around new features with honest limits (B8); update `docs/TESTING.md`; screenshots from `--render`.
- Performance pass: measure idle CPU, memory, start time, exe size; fix hot spots; ensure sleep-when-idle.
- Crash safety: fuzz tray parser, config parser; taskbar guard soak (100 kill/restore cycles); watch `crash.txt`.
- Cross-compile and run on Windows 11; tag v0.3.0 (or new name) with exe attached and SHA in release notes.
- Announce: Discord link optional, changelog file.

**Check:** release checklist signed in PR; the exe on a clean Windows 11 VM starts with `--try`, installs, updates from previous version, uninstalls cleanly; website `release.json` points to the new version.

**Estimate:** 2–3 days.

---

## Order of work and dependencies

```
0 baseline
  └─1 crates + design system + render
      ├─2 bar shell v2
      │   ├─3 pill + home panel + store
      │   ├─4 start/search
      │   │   └─5 switcher + notifications + tray
      │   ├─6 quick settings + clipboard
      │   └─7 settings + a11y + i18n + keyboard/touch
      ├─8 extras + update + install     (after 3/4/6)
      └─9 website                        (after 1; frames after 2/3)
           └─10 polish + release         (after all P0/P1)
```

## Test matrix (re-run at each milestone)

| Area | Test |
|---|---|
| core unit tests | springs, palette, layout, search ranking, dates, secrets, config parse fallback, ics, qr, expr |
| view checks | `--render` every view × light/dark × 1×/1.5× scale × 2 languages, stored in `docs/renders/` |
| taskbar safety | quit, kill main, kill tree, `--restore` after both dead, crash-loop back-off, Explorer restart, work-area re-assert |
| multi-monitor | 2 screens different scale, unplug/replug, per-screen overrides |
| input | shortcuts (`Win+…`), weak-layout search, touch emulation if hardware, keyboard-only walkthrough |
| privacy | `dumpbin /imports` check per build (no network DLLs until a module is enabled; then documented) |
| website | browser scroll tour, palettes, dialog, copy SHA, reduced motion, no console errors |

## First week (concrete) — started 2026-12-31

1. Phase 0 checklist + `docs/TESTING.md`.
2. Create the workspace: move `ffi.rs` to `platform`, `util.rs` to `core`/`compose`, add `motion`/`shapes`/`compose` crates.
3. `motion` spring + tests; `shapes` colour/token/palette + tests; `core` pure modules (config, layout, clock/date math, clipboard store) + tests.
4. `--render bar` with a rounded glass bar drawn from tokens.
5. Decisions fixed: name Rust Bar; no network code; website stays plain `docs/`.
