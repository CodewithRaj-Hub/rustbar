# Rust Bar — phase status (2026-12-31)

Short, honest state of every phase in `PLAN.md`. "Logic" means pure Rust in
`crates/core` (or `motion`/`shapes`/`compose`) with Linux unit tests. "UI"
means Windows shell code in `crates/shell` and `crates/platform`.

No Windows machine or linker was available here. So the exe was **not built or
run**, except one `cargo check --workspace --target x86_64-pc-windows-gnu`
(the whole Windows code compiles with no warnings). UI rows below are
type-checked only, unless marked "not started".

| Phase | Logic | UI / platform | Check |
|---|---|---|---|
| 0 Baseline, guardrails, `--render` | done | `--render bar` code written | not linked or run |
| 1 Crates + design system | done | done (moved code) | 167 unit tests pass; Windows check pass |
| 2 Bar shell v2 | done: settings keys `edge`/`hide`/`strip`/`theme`/`accent`, layout, drag reorder, reveal model | partly: `edge=top` + theme colours; bar paints separate floating glass islands (left apps, centre pill, right stats/tray/clock/desktop) with a glossy top sheen, bright rim and a little window transparency, plus a union window region; **not wired**: auto-hide (`reveal`), drag reorder in the bar, `strip`, two-window pair, OS dark-mode for `auto` | not run on Windows; layout match checked in `preview/bar.png` |
| 3 Pill, home panel, timers, to-do, calendar | done: `pill`, `todos`, `events`, `timer`, `agenda`, `clock` date math, `home` text; `platform::store` files | partly: clicking the centre pill opens the home panel (greeting + user name, date, clock, To-do/Calendar/Timer/Stash tabs, quick add, tick/remove, saves to local files); **not started**: pill state machine drawing for media/message/screenshot, player, stopwatch/focus in clock popup, reminders | not run on Windows; layout match checked in `preview/home.png` |
| 4 Start, search, launcher | done: `search`, `expr`, `pins` (grid/folders), `keys` mapping, bangs | partly: Start popup uses ranked search + history (`habits.txt`) + `timer N` and `sum …` rows; **not started**: pins grid/folders UI, settings-pages/Settings/Steam/file index, `Win+1..9` hook | not run on Windows |
| 5 Switcher, notifications, tray | done: `switcher` list rules, `notify` list rules | **not started**: Alt+Tab overlay + thumbnails, Windows notification reader, tray icon host, GPU/disk/net islands | — |
| 6 Quick settings, clipboard, screenshot | done: `quick` tiles model, `secrets` filter, `clipstore` | partly: clipboard history skips secrets; **not started**: quick-settings panel, tile picker, clipboard pictures/files, `Win+V` overlay, OCR/QR, screenshot-in-pill | not run on Windows |
| 7 Settings UI, a11y, i18n, input extras | done: `lang` table (En/De/Ja, 24 keys), `keys` | **not started**: settings window, focus/keyboard a11y, touch, RTL | — |
| 8 Extras (local only), install | done: `ics` import, `ai` local limit JSON, `store::load_ai_limit` | **not started**: AI limit rings/panel, agent status, `--install`/`--uninstall` | — |
| 9 Website | not started (plain `docs/` stays; new site copy pending) | — | — |
| 10 Polish, release | docs updated (`README`, `TESTING.md`, this file); release not done | — | — |

## v0.5 additions (2027-01-01)

- **Icon-only app island + grouping** (`crates/core/src/appgroup.rs`, `crates/platform/src/apps.rs`):
  each window gets an `app_key` (full .exe path, lower case; hosted/store apps by class).
  One 40 px icon per app, count badge, click = next window of the app (or minimize when it
  is the only window), right-click = window list + Minimize all / Close all. App order is
  first-seen (z-order).
- **Live pill fix**: the left island now stops at `pill.left - gap`, the pill rect is found
  before the right islands, and the stats island hides when it would touch the pill. The
  pill could be covered by the app island when many windows were open; that is gone.
- **Pill shows the app name** while an icon is hovered (`shownames`).
- **Glass repaint**: rounded islands use a clipped top-to-bottom gradient
  (`Gfx::fill_round_grad`), a 1 px rim, one light top line; no hard sheen band. New settings
  `backdrop=live|wallpaper|solid` (window alpha 204/228/255), `tint`, `shadows`, `corners`,
  `border=off|normal|clearer`, `bargap=0..20`.
- **Settings window v2**: 14 pages (General, Appearance, Bar, Islands, Apps and windows, Home
  panel, Quick settings, Start and search, Notifications, Shortcuts, AI limits, Weather and
  accounts, Privacy, About), mouse-wheel scrolling, six sliders, all new keys wired where
  noted; `keep_space=0` floats the bar over the work area; `start_windows=1` writes the HKCU
  Run key; `middle_close=1` closes all windows of the app; `multiwin=next|all|each`;
  `openapps=every|main|own`; `scrollover=off|windows|volume`; `badges`; `panelgrow`.
- Stored only for a later build (named on the row): `savepower`, `albumcolor`, `recent`,
  `recyclebin`, `appmenu`, `previews`, Install to Start. Quick-settings tiles, notification
  reader, AI limits and weather pages are info rows: those features are not built and would
  need network for AI/weather, which Rust Bar does not use.
- Not checked on Windows: all shell code is type-checked only (178 pure tests pass,
  `cargo check --workspace --target x86_64-pc-windows-gnu` passes with no warnings).

## v0.4 additions (2026-12-31)

- **Motion**: bar values are springs (`rustbar-motion`). A 15 ms timer runs only while
  a spring moves. Animated: hover on app buttons, Start, pill, clock, desktop, tray
  buttons and the "+N" button; the active-app background and underline (fluid app
  switch); the live pill width. `motion=full|calm|off` in settings.
- **Live pill**: centre pill shows the timer, else "Good morning/afternoon/evening,
  <name>" with an accent dot, else a dot. `name=` overrides the Windows user name;
  `greeting=0` turns the text off.
- **Home panel**: grows from the pill rect to the panel rect (spring + fade); `motion=off`
  shows it at once.
- **Settings window** (`crates/shell/src/settings_ui.rs`): right-click empty bar →
  Settings... 10 pages (General, Appearance, Bar, Islands, Home panel, Start and
  search, Clipboard, Shortcuts, Privacy, About) with toggles, segmented choices,
  size slider and name text box. Each change saves `settings.ini` and applies at once.
- **Bar options wired**: `edge=top`, `hide=never|always|reaching` (120 ms check timer,
  reveal at the screen edge, reaching follows the foreground window rect),
  `strip=1` (one full-width glass strip), `size=70..150` (strip height + font size),
  `stats=0`, `tray=0` island switches.
- Still not built: drag reorder in the bar, two-window showing/input pair, OS
  dark-mode query for `theme=auto`, pill sources for media/message/screenshot,
  quick settings panel, Alt+Tab switcher, tray host, i18n in the UI, AI rings.
- Not checked on Windows: all UI above is type-checked only (170 pure tests pass,
  `cargo check --workspace --target x86_64-pc-windows-gnu` passes with no warnings).

## Tests

`cargo test -p rustbar-motion -p rustbar-shapes -p rustbar-core -p rustbar-compose`
→ motion 6, shapes 16, core 148 (incl. 4 group tests, 3 settings tests), compose 7, doctest 1:
**178 pass**, 0 fail, no warnings.

`cargo check --workspace --target x86_64-pc-windows-gnu` → passes, no warnings.
