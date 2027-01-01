# Smooth Recreation — Design Document

Status: decisions fixed (2026-12-31) · Evidence: `.craft/findings.md`, `.craft/evidence.md`

> **Decisions (user, 2026-12-31):**
> 1. The product name stays **Rust Bar** (`rustbar.exe`). Do not use the Smooth name or art.
> 2. **No network code at all.** Every feature that needs the internet is out of scope: web search, weather, GitHub activity, calendar `.ics` URLs, lyrics, AI-limit URLs, update check from GitHub, remote agent services. Local-only data (local files, local counters) stays.
> 3. Start with Phase 0 and Phase 1 of `PLAN.md`.

This document describes what to build to recreate two things:

1. **The website** `smoothapp.dev`: the landing page and its live product tour.
2. **The app** Smooth: a Windows 11 shell written in Rust (0.7.0 at the time of study).

It ends with a gap analysis against this project (`rustbar` 0.2.0) and the target design for the rebuild.

> **Clean-room rule.** Smooth's app is GPL-3.0. The site's words, pictures, icon set files and fonts belong to their makers. Use this document as a *behaviour and design spec only*. Write new code, new copy, new images and new fonts (or properly licensed ones). Do not copy files, text or assets from `fursonek/smooth` or `smoothapp.dev`. Pick our own product name and do not reuse the Smooth name, logo or wallpaper art.

---

## 1. Sources and confidence

| Area | Seen | Not seen |
|---|---|---|
| Website | HTML (27 KB), both CSS files, the one JS file, font names, image names and sizes, the 9 tour steps and their timing logic | The actual pictures, the film video, how it looks in a browser |
| App | README, `docs/DESIGN.md`, repo tree (238 files), crate sizes, CLI flags, privacy list, performance claims | Source code bodies, the exe, its runtime behaviour |
| Current project | README, Cargo.toml, site HTML, line counts per file | Running it |

Both parts of the recreation must be checked in a real browser (site) and on real Windows 11 (app). This plan adds checks for that.

---

## 2. What Smooth is (product summary)

One small native program (single `.exe`, 4.2 MB, unsigned, no installer, no account, no telemetry) that replaces the Windows 11 taskbar, Start menu, Alt+Tab and quick settings with one calm, floating glass bar plus a "pill" in the middle. The pill grows into a home panel. It is careful with the real taskbar: a tiny guard process puts the taskbar back if the app quits or crashes, and no system file is changed.

Positioning: "A smoother taskbar for Windows 11." Key themes: calm when idle, glass that takes colours from the wallpaper, spring motion handled by the compositor, works beside the normal taskbar with `--try`, safe to remove.

---

# Part A — Website design

## A1. Goal and audience

One long marketing page that makes a visitor trust an unsigned 4.2 MB exe enough to download and run it. It must answer, in order: what is it, what does it look like (by showing), can I go back, is it safe, how do I start, common questions.

## A2. Page structure (single page, top to bottom)

| Block | Content | Interaction |
|---|---|---|
| Header | small logo + name; links to sections and GitHub | anchor links |
| Hero | H1 (the promise), one-line summary, **Download** (primary) + **Watch the film** (opens a `<dialog>` with MP4), small line: version · size · "No installer, no account" | film dialog; download link |
| Tour stage | pinned fake Windows desktop (see A5) | scroll drives steps; replay/pause button; beat buttons; cursor and keycaps animate |
| 8 tour sections | each has an id, a short H2, 1–2 sentences, 3–4 small bullets or step chips | radio-like chips replay a beat; scrolling selects the step |
| Safe to try | one-file claim, no system change, guard, GitHub stars | stars filled from `release.json` |
| Start in a minute | 3 numbered cards: download the file → open it → install or quit | copy button on the command |
| Questions (FAQ) | ~7 `<details>` items: Windows warning + SHA-256 (with copy button), `--try`, removal, multi-screen, network use, languages, "is it finished?" | expand/collapse; copy SHA |
| Footer | GitHub, changelog, contributing, licence, Discord, credits (font, icon sets, music under CC BY) | links |

Copy rules from the original: short common words, second person, no marketing adjectives, every claim measurable ("4.2 MB", "11.5k stars", "changes no system files"), plain-language answers.

## A3. Visual system

**Layout.** One centred column, max width 1520 px, side padding `clamp(20px, 4vw, 56px)` (token `--pad`). Room-filling hero. Generous vertical rhythm between sections with the tour stage sticky during its sections.

**Colour tokens** (light / dark via `prefers-color-scheme`, plus `color-scheme: light dark`):

| Token | Light | Dark | Use |
|---|---|---|---|
| `--page` | `#ffffff` | `#141217` | page background |
| `--ink` | `#18161c` | `#f4f2f7` | headings, body |
| `--soft` | `#5c5866` | `#aba6b5` | secondary text |
| `--dim` | `#716d7b` | `#8b8695` | captions, footer |
| `--line` | `#e4e2e8` | `#2e2b34` | borders |
| `--quiet` | `#f3f2f5` | `#211f26` | subtle fills, code |
| `--press` | `#e8e6ec` | `#2c2932` | pressed state |
| `--dot` | `#cbc7d2` | `#4a4653` | dots, bullets |
| `--card` | `#ffffff` | `#2c2933` | cards on tinted pages |
| `--accent` | `#7a4fc4` | `#b796f2` | buttons, links, highlights |

**Wallpaper palettes** override `--accent` with CSS `light-dark()` and re-tint the page background tint:

| Palette | Light accent | Dark accent |
|---|---|---|
| Dusk (default) | `#7a4fc4` | `#b796f2` |
| Sea | `#1267c4` | `#7db8ff` |
| Mint | `#0b7a66` | `#5fd6bb` |
| Rose | `#b3304f` | `#ffa0b4` |

**Glass tokens** (for the mock bar images and cards that imitate it): two gradient stops `--g1` (≈62 % alpha dark tint) and `--g2` (≈70 % alpha), rim `--rim` (white at 70 %), radius scale.

**Type.** Two families: a display face for headings (wide, geometric) and a text face for body. The original uses Google Sans Flex loaded as two woff2 subsets; for the rebuild use a licensed open face (e.g. Inter/Manrope for text) and keep the two-file pattern. Body ≈ 16–18 px, line-height ≈ 1.6; H1 `clamp(2.4rem, 6vw, 4.5rem)`; H2 `clamp(1.8rem, 3.4vw, 2.6rem)`; captions 13–14 px. Text column limit ≈ 62 ch.

**Shape.** Pills for buttons and chips; cards radius ≈ 16–24 px; images of the bar are webp with transparent corners. Buttons: primary = accent fill, on-colour text; secondary = quiet fill; focus ring visible in accent.

## A4. Assets

| Asset | Count / size | Rebuild approach |
|---|---|---|
| Tour wallpapers | 4 webp, 1700×1060 | Generate 4 original wallpapers (own art or licensed) in the 4 palettes |
| Bar skin strips | 5 skins × 2 strips (`apps-*`, `status-*`) + `music-*`, 5 textures | Draw once as SVG/HTML from the bar component and render to webp, or use live HTML |
| Tour frames | ~30 webp (window previews, home panel, Start states 1–7, quick settings dark/light, clipboard, message/code/timer-0..7/shot, menu) | Render from the same HTML/CSS kit used in the app design, snapshot to webp |
| Film | `smooth-film.mp4` + poster JPG 1920×1080 | Optional: short screen recording of our build, poster frame first |
| Icons | one inline SVG sprite (~20 icons: download, play, pause, copy, check, Discord, arrow, close, …) | Use Lucide (ISC) or own SVG sprite, inline in the page |
| Fonts | 2 × woff2 preloaded with `crossorigin` | 2 licensed woff2 subsets |
| Misc | `favicon.svg`, `favicon-32.png`, `apple-touch-icon.png`, `site.webmanifest`, `preview.jpg` 1200×630 | Own logo |
| `release.json` | version, size, stars, sha | Our own endpoint or static file updated by release workflow |

Image loading rule: only the first step's images load eagerly; all others use `data-src` and are swapped in when the next step is selected.

## A5. Motion and tour design (the centrepiece)

**Model.** A fixed-coordinate "world" 1700×1060 px holds a fake desktop: wallpaper, two windows, the bar (islands + pill), pointer, keycaps. The stage shows a cut-out of this world. The JS keeps a small state object:

```
{ cam: [x, y, w, h],  // camera rectangle in world coords (second item = narrow-screen fallback)
  bar: 'on' | 'folded' | 'solo' | 'gone', bare: bool,
  pill: 'music' | 'message' | 'code' | 'timer' | 'shot' | ...,
  panel: '' | 'day' | 'start' | 'quick' | 'switch' | 'clips' | 'menu',
  find: 0..7, mark: [x,y,w,h,r] | null,  // highlight rectangle inside a panel
  pick: 1..5, front: window id, skin, wall: 'dusk'|'sea'|'mint'|'light', keys: 'Win! Shift! S!' }
```

**Steps.** 9 steps (index 0 = hero intro, 1–8 = the 8 tour sections). Each step has a `base` state, a settle delay, and a list of `beats` `[delayMs, action]`. Actions change the state, type keys, click, move the pointer, or wait. Animations are CSS transitions on the state elements; the camera change is a transform on the world.

- Step 1 **Pill**: bar folds in → appears; pill grows through music → message → code → timer (tick 0→3).
- Step 2 **Home panel**: click pill → panel opens; highlights move over player, timers, stash, calendar (rope rect + fade).
- Step 3 **Start**: `Win` → Start panel; find states 1→7 (typing "timer 10"); `Enter` → pill shows timer.
- Step 4 **Alt+Tab**: `Alt+Tab` switcher; pick 1 → 2 → 6 (type number); window comes to front.
- Step 5 **Quick settings**: click quick area → panel; click Dark tile → skin flips to light.
- Step 6 **Clipboard**: `Win+Shift+S` → screenshot flies to pill → drag it out → `Win+V` opens clips list.
- Step 7 **Colours**: cycle wall/skin dusk → sea → mint → light with circular `clip-path` reveal from the click point.
- Step 8 **Back**: right-click empty bar → menu → click Quit → bar disappears → Windows bar returns (`was` state).

**Scrolling.** `IntersectionObserver` with a narrow root margin (`-52% 0 -48%`, mobile `-72% 0 -28%`) picks the section at the viewport middle. Selecting a step instantly jumps to that step's end state (for instant scroll and reduced motion), then waits a debounce (≈140 ms) before replaying the step from its start. A "here" class marks the active section; the rail of dots sets `aria-current="step"`.

**Controls.** Replay/pause button toggles hold/play. Each beat has a small button (pill/radio style, `aria-pressed`) that restarts the step at that beat. The tour pauses while off-screen or the tab is hidden.

**Responsive camera.** Camera fits a 1700×1060 frame, clamped to the world; below 520 px wide a second (narrow) camera rectangle per step is used so panels stay legible. World scale is a CSS variable.

**Reduced motion.** `prefers-reduced-motion: reduce`: no timed beats, no pointer travel, no clip reveal — jump straight to each beat's state.

**Film.** `<dialog>` with `<video controls playsinline preload="none" poster=...>` inside the page, opened by the hero button; closes on `Escape`, backdrop click or a close button; pauses on close.

**Release data.** `fetch('./release.json')` fills every `[data-version]`, `[data-size]`, `[data-stars]`, `[data-sha]` element; failures are silent (HTML has fallback text).

## A6. SEO, metadata, performance

- `<title>` "Product: a smoother taskbar for Windows 11" pattern; meta description ≤ 160 chars.
- `canonical`, `og:*` (title, description, url, image 1200×630, alt), `twitter:card=summary_large_image`.
- JSON-LD `SoftwareApplication`: name, description, url, image, category UtilitiesApplication, operatingSystem "Windows 11", softwareVersion, fileSize, downloadUrl, license, sameAs, offers price 0.
- `theme-color` for light `#ffffff` and dark `#141217`.
- No cookies, no analytics, no third-party scripts. Inline critical CSS (Astro does this by default); preload the two fonts; images lazy with `data-src`; total JS < 20 KB gzipped.
- `<noscript>`: the tour falls back to showing the step images without motion and all FAQ/content readable.

## A7. Accessibility

Keyboard: all buttons reachable; the tour is not the only way to read the feature text; skip link to main; visible focus rings; dialog traps focus and restores it; reduced-motion mode; images have empty alt when decorative and the section heading carries meaning; headings in order h1 → h2 → (h3); contrast ≥ 4.5:1 for text in both themes (tokens above pass: ink on page 16:1, soft on page 6.3:1 light / 7.5:1 dark, dim on page 4.8:1 light / 5.9:1 dark); controls ≥ 3:1; tap targets ≥ 44 px; `lang` set; `aria-current` on the rail.

## A8. Tech choice for the rebuild

Two options:

1. **Astro static site** (same shape as the original): components per section, one island script for the tour, `release.json` generated at build or served statically. Best for image optimisation and component reuse.
2. **Extend the current `docs/` folder** (plain HTML + CSS + JS served by the existing Cloudflare worker `worker.js`): no new toolchain, works today, more manual work for 30+ images and the tour script.

Recommendation: **option 2 for the first version** (this project already publishes `docs/`), written as `docs/index.html` + `docs/site.css` + `docs/tour.js` + `docs/img/…` + `docs/release.json`. Move to Astro only if the tour frames are generated in a build step (they can also be generated by a small Node/Python script into `docs/img/`).

Do not copy `smoothapp.dev` CSS class names or JS; write our own under the same design tokens.

## A9. Website acceptance criteria

- One page, loads with no errors, no layout shift beyond one image decode, total initial transfer < 300 KB (excluding the optional film).
- All 9 tour steps play in order on scroll and can be replayed by button; reduced-motion skips to end states; keyboard only reaches every control.
- Four palette switches change `--accent`, the tint and the bar skin, with the circular reveal.
- Version/size/stars/SHA update from `release.json`; SHA copy button works and reports success/failure.
- Light and dark match the token tables; contrast checks pass.
- FAQ opens/closes; film dialog opens, plays, closes and pauses; `Escape` works.

---

# Part B — App design

## B1. Product behaviours to recreate

Grouped as a feature map. P0 = must have for a first usable recreation, P1 = next, P2 = later / optional.

| # | Area | Behaviours (ours to rebuild) | Prio |
|---|---|---|---|
| 1 | Bar | Floating glass bar per monitor at bottom/top/left/right; three rows of islands (left, centre, right); drag islands and apps to reorder; optional single full-width strip; hide by itself (always / never / only when a window reaches it); AppBar reserve so maximised windows end above it; drag window previews to move windows | P0 |
| 2 | Pill | Centre element that shows one thing at a time: now playing (with wave), timer, next event, notification, volume change, mic/camera in use, login code; click opens the home panel; drag files/text/pictures out; wheel = volume | P0 |
| 3 | Home panel | Player (seek, own volume, optional lyrics); timer, stopwatch, focus; stash (copied items + dropped files); to-do list; notifications; calendar/agenda with quick-add ("Dentist 3pm tomorrow"); reminder and join link | P1 |
| 4 | Start & search | `Win` or `Ctrl+Esc`; apps, Steam games, desktop programs, Windows tools, settings pages, files, sums ("today + 90"), bang words ("timer 10", "gh rust"), web; fuzzy + wrong-keyboard-layout tolerance; learned order; pinned grid with folders; all-apps list; `→` reaches result buttons; right-click actions (pin, run as admin, open location, uninstall) | P0 app list/search, P1 extras |
| 5 | Switcher | `Alt+Tab` live thumbnails, type to filter, number to jump, `Delete`/`Ctrl+W` to close, holds while Alt pressed | P1 |
| 6 | Quick settings | Tiles: Wi-Fi, Bluetooth (+device batteries), sound output, per-app volume, brightness (incl. external), power mode, colour picker, night light, tray icons, keyboard language, clock extras; tile picker/order in settings; more tiles (dark mode, airplane, hotspot, VPN, battery saver, mute mics) | P1 |
| 7 | Clipboard | `Win+V` list of copied texts, links, colours, files, pictures; type to search, arrows, `Enter` pastes at the old focus point; pin favourites; limits on count/age; OCR text from pictures; link → QR; never store secrets (key/token patterns); leave out password-manager clipboard marks | P1 |
| 8 | Screenshot in pill | `Win+Shift+S` result flies to pill, can be dragged out or annotated; download-complete files can wait in pill (optional) | P1 |
| 9 | AI limits & agents (local only) | Rings on the bar for accounts read from local files (T3 Code, Claude app/Code, Codex, Orca, custom JSON file); click opens detail panel (left, reset time, pace); agent session status in pill from local files (T3 Code, Copilot, OpenCode/OpenChamber); off by default. No URL sources and no calling CLIs over the network | P2 |
| 10 | Looks | Colours from wallpaper; light/dark; contrast-theme support; reduced motion; energy saving mode; calm vs bouncy style and 3 speeds | P0 tokens, P1 full |
| 11 | Input | Keyboard shortcuts (`Win+1..9`, `Win+A`, `Win+N`, `Win+X`, `Win+Ctrl+V`, `Win+B`, `Win+V`, Alt+Tab, wheel on bar, middle click, Shift+click, drag-drop); low-level keyboard hook on its own thread; touch (tap, long press, fling scroll, on-screen keyboard lift); RTL mirroring | P1 |
| 12 | System care | Taskbar state saved before hiding; guard process restores it (kill/crash/logoff); restart after crash with back-off limits; `--restore`; no system file change; no admin needed; `--try` beside normal taskbar | P0 |
| 13 | Settings | Searchable pages (General, Bar, Islands, Apps and windows, Quick settings, Notifications, Privacy, AI limits, About); per-monitor overrides; floating panels toggle; export/import settings file | P1 |
| 14 | Install (no update) | `--install` copy + Start entry + Installed apps entry; `--uninstall`; `--handover` for a manual update only (user replaces the exe by hand); **no update check, no download** | P2 |
| 15 | Languages & a11y | Follow Windows display language; screen-reader names/values; keyboard only; no motion when Windows says so; English first, more later | P1 en, P2 more |
| 16 | Data | `%LOCALAPPDATA%\<App>`: `config.toml`, `todos.json`, `events.json`, `stash.json` (sealed), `habits.json`, pictures folder, `taskbar.txt` while hidden, `timer.json` during update, `update.json`, `crash.txt`; atomic write-then-swap; hand-editable config re-read at once | P0 atomic store, P1 rest |
| 17 | Privacy | No account, no telemetry, **no network code at all** (user decision); secrets never in notes/files; local-only features only | P0 |

## B2. Architecture (our design, based on the observed rules)

Keep the layer separation that the original chose, because it is what makes a 4+ MB, idle-sleeping shell testable:

```
motion    spring solver (damped, interruptible, carries position+velocity)        pure Rust, no OS
shapes    colour, wallpaper palette extraction, rectangles, rounding              pure Rust
compose   glass (backdrop+tint+rim+shadow), shapes/text painter, thumbnails       Win32 drawing only
core      settings schema, dates, search index, parsers, layout, stash rules,    pure Rust, unit-tested
          clipboard secrets filter, usage JSON parser, release parser
platform  windows, keyboard hook, sound/media, network, notifications, taskbar,
          tray icon host, clipboard read, wallpaper, OCR                 Win32, draws nothing
shell     App state, views, input map, event loop, overlay/pill/panel logic, settings UI
```

Dependency direction is one-way (shell → platform → compose → shapes/motion; core depends on none of them). `core` holds everything that can be tested without Windows. The current `rustbar` has a flatter design (`src/bar.rs` 1170 lines mixes window, paint, input and state); the first half of the plan pulls the reusable parts out.

**Rules to keep (functional requirements):**

1. The taskbar is always restorable. Write state before hiding; guard process outside the main process tree; back-off on crash loops.
2. Nothing runs when nothing happens. Sleep in `GetMessage`; no frame loop; poll only what is visible; composites move motion at screen refresh.
3. Motion is decided by the app, drawn by the compositor (or, for a first step, by a 60 fps timer only while an animation is active).
4. Decide without Windows in `core`; test it.
5. No injection into other programs, no hooks inside them, no system file changes.

## B3. Per-monitor surface model

Each monitor gets two layered popup windows (never in Alt+Tab, never in "show desktop"):

- **Showing window**: transparent, click-through (`WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_NOACTIVATE`), no redirection bitmap (`WS_EX_NOREDIRECTIONBITMAP`); draws glass, bars, panels, pill. Sized to the bar strip when idle, to the whole monitor while a panel/animation is open (so panels can grow from the pill without resizing).
- **Input window**: invisible, `WS_EX_NOACTIVATE`; its hit region (`SetWindowRgn`) is cut to the islands and panels currently visible so clicks elsewhere go to the app below.

This pair is the key that makes the pill grow into a panel cleanly. `rustbar` currently uses one window per screen; moving to this pair is Phase 2.

## B4. Glass, palette and motion

- **Palette from wallpaper**: sample the wallpaper (downscaled to ~32×18), pick 2–3 dominant colours, derive `page`, `ink`, `accent`, glass tint for light and dark. Keep pure in `shapes`.
- **Glass**: one `Glass` value = backdrop type (`live` blur-behind, `wallpaper` blurred image, `solid`), tint colour+alpha, rim, shadow, radius; all tied to the same 5 animatable numbers `x, y, w, h, radius` so parts cannot drift apart. Fallback to `solid` when transparency is off or in contrast themes.
- **Springs**: `motion` solves `x'' = -k(x - target) - c x'`, interruptible: a new target reads current position and velocity. No start when target equals current. Reduced motion → jump + short fade.
- **First-step simplification**: instead of the compositor/DWM visual-spring path, animate with a 60 Hz timer only while a spring is active, painting the whole strip per tick. Mark as a known ceiling; upgrade path is DWM/`DirectComposition` as in the original design.

## B5. Views, state, loop

- A view is a function `draw(&mut Ui)` that both paints and records `Hit` entries (`rect`, `action`, `name`, `state`, `focusable`) in one pass. Hit-testing, focus, hover and the accessibility name come from that record, so picture and interaction cannot disagree.
- One mutable `App` (no locks). Window procedures only push events into a queue; the loop drains events, updates state, marks dirty topics, repaints only views that care, publishes names for screen readers, then sleeps.
- Slow work (icons, files, network, media art, OCR) runs on worker threads and answers by posted message.
- One writer thread stores data files in order (write temp → swap; backup on parse failure: `config.broken.toml`).

## B6. Taskbar safety

1. Before hiding, write `taskbar.txt` (visibility state of `Shell_TrayWnd` and secondary bars); mark each window with a property holding its prior state; hide + make fully transparent (still "shown" to Windows so keyboard layout changes keep working).
2. Spawn guard via an intermediate process that exits at once (so "End process tree" does not reach it). Guard waits for the main process end, restores the taskbar; retries 10 min if Explorer is down; restarts the shell after a crash unless it ran < 1 min or crashed 3 times within an hour.
3. On next start or `--restore`, find `taskbar.txt` and restore.
4. Register an AppBar for the reserved strip; re-apply if Explorer drops it (check work-area every 2 s); move maximised windows that failed to follow.

`rustbar` already has a basic version of this (taskbar.rs 104 lines) — extend, do not rewrite.

## B7. Data and CLI

`--try`, `--install`, `--uninstall`, `--restore`, `--quit`, `--version`, `--handover`, plus a test hook `--render <view> out.png [light] [lang] [scale] [set=k=v] [wall=file]` that paints one view with fake data and no window. `--render` is the cheapest way to check every view on Windows CI-less machines and should be built early. Data folder `%LOCALAPPDATA%\<OurName>` with the file list in B1 #16; `SMOOTH_HOME`-style override env var for tests; `--try` uses the same store.

## B8. Non-goals and known limits to state honestly

- Virtual desktops and `Win+Tab` stay with Windows (shortcut presses only).
- Night light / casting have no public API; tile presses the shortcut or opens the settings page.
- Elevated windows in front block keys; Windows Start may flash before ours.
- Touch/IME/full-screen games untested in the original; say the same.
- No AI chat assistant before 1.0.
- Unsigned exe triggers SmartScreen until a code-signing certificate exists.

## B9. Gap analysis: current `rustbar` 0.2.0 → target

| Capability | rustbar today | Delta to reach |
|---|---|---|
| Taskbar hide/AppBar/guard/`--try`/`--restore` | yes (basic) | keep; add state validation, crash back-off, work-area checks, AppBar re-assert |
| Per-screen bars, app buttons, overflow, right-click menu | yes | restyle as glass islands; add drag reorder, previews, middle/shift click, drop-on-app, window preview drag |
| Start & search | Start Menu shortcuts + Run | add apps, Windows tools, settings, files, sums, bang words, web (opt-in), fuzzy/typo/kbd-layout, learned order, pins/folders, result actions |
| Pill / home panel | no (static tray pill with media keys) | full pill state machine + home panel (player, timers, stash, to-do, notifications, calendar) |
| Volume / media | default output volume + media keys | per-app volume, device switch, media session metadata, seek |
| Quick settings | no | tiles, brightness, Wi-Fi/BT status/actions, night light, tray icons, keyboard language |
| Clipboard | 30 text clips | add pictures, files, OCR, QR, pin, search, paste-at-focus, secrets filter, count/age settings |
| Screenshot in pill | no | `Win+Shift+S` detection (file/folder watch) + pill + drag-out |
| Alt+Tab switcher | no | hook + live thumbnail overlay |
| Keyboard shortcuts | `Ctrl+Alt+V` only | hook thread for Win+…, Win+V, Win+A, Win+N, Win+X, Win+Ctrl+V, wheel, middle click |
| System monitor | CPU/RAM/battery text | add islands: GPU, disks, network, weather (opt-in), GitHub activity (opt-in) |
| Clock/calendar/timer | yes (15/25/50 timer) | stopwatch, focus/break, events, reminders, calendar month + agenda, persistence |
| AI limits / agents | no | parsers + rings + panel + agent events (P2) |
| Visual system | GDI flat colours | `motion` + `shapes` + `compose` (glass, palette, springs), themes, contrast, reduced motion |
| Settings | `settings.ini` 49 lines | searchable settings UI, per-monitor overrides, export/import, config file with fallback |
| Install / update | none (manual exe) | `--install` / `--uninstall`, update check + verified swap + rollback |
| Languages | English | i18n extracted strings; English first |
| Accessibility | basic | accessible names, keyboard focus, reduced motion, contrast theme |
| Network | none, by design | **stays none.** No network DLLs, no network module, no update check, no web search. Features that need the internet are out of scope |
| Code layout | 11 flat files, 4 070 lines | split into `motion`, `shapes`, `compose`, `core`, `platform`, `shell` crates (workspace) |
| Licence | MIT | keep MIT for our code. Our code is independent; do not copy GPL code |

## B10. Target repo layout for the rebuild

```
Cargo.toml (workspace)
crates/
  motion/     spring solver + tests
  shapes/     colour, palette, geom
  compose/    glass, painter, parts, thumbnails
  core/       config, layout, search, dates, stash rules, parsers, secrets filter, release parser
  platform/   win, keys, audio, media, notify, taskbar, tray, net, wallpaper, clipboard, files
  shell/      app, state, views/{bar,home,start,quick,switcher,clips,settings,menu,widgets}, input, render
apps/
  smoothbar/  (or keep the bin at workspace root) main.rs, CLI, guard
docs/         site (recreated page) + design/plan docs
```

Start by extracting code from `src/` into crates without changing behaviour (move PRs), then add features per phase.

## B11. App acceptance criteria

- `--try` beside the normal taskbar on Windows 11 leaves the taskbar untouched; quitting or killing the process (and its tree) restores it in all cases; `--restore` works after both die.
- Bar: islands render with glass in light/dark/contrast, reorder by drag, hide/show on edge, AppBar reserve leaves maximised windows above the bar, one bar per monitor with per-monitor overrides.
- Pill: grows/shrinks with spring motion, shows each source state, click opens home panel; reduced motion jumps.
- Start: opens with `Win`, finds apps with typos, runs bangs, `Enter` acts, pinned grid and folders, right-click actions, `Win+1..9` work.
- Clipboard: text/picture/file entries, search, `Enter` pastes, pin, secret patterns skipped, data stored only locally.
- Switcher: hold `Alt`, `Tab` through windows with live previews, number jumps, `Delete` closes.
- Settings: every setting persists in `config.toml`, re-read on external edit, broken file kept as backup.
- `--render` produces reference images for every view in light/dark.
- Idle CPU ≤ 1 % of one core on a 16-thread machine with default islands; start-to-bar < 300 ms; private memory < 60 MB for one 1080p screen (targets from the original: 120–150 ms, 25 MB, 0.4–0.9 %).
- Strings are translatable; English ships first; no hard-coded text in views.

## B12. Risks

| Risk | Mitigation |
|---|---|
| Scope is ~10× rustbar 0.2.0 | Strict P0/P1/P2 order; each phase ships a usable exe; P2 features are separate crates/modules |
| Undocumented Win32 behaviour (tray icons, live glass, virtual desktops) | Isolate in `platform` with fallbacks; test with `--try` and `--render`; state limits in README |
| GPL contamination | No reading/copying of Smooth code; behaviour specs only (this doc). Keep MIT |
| Copying site content | New copy, new images, new name; only tokens/layout ideas (facts) reused |
| No Windows in this VM | Cross-compile check with `cargo check --target x86_64-pc-windows-gnu`; a manual Windows test script per phase |
| Two processes and one store can race | One writer per data dir; `--try` uses a separate folder (`<data>\try`) |
| Unsigned exe warnings | Document SHA check like the original; add signing notes |

## B13. Open questions (decide before Phase 2)

1. Product name and brand for the rebuilt site and app.
2. Website technique: plain `docs/` (recommended) vs Astro.
3. Tour frames: pre-rendered webp from our own HTML kit (recommended) vs live DOM.
4. ~~Network policy~~ **decided: no network code at all.**
5. Minimum Windows build to support (original tested one build: 26300).
6. Window chrome approach for animation: 60 Hz timer first (recommended for rustbar's size) vs full compositor path.
7. ~~Name~~ **decided: Rust Bar.**
8. ~~Website technique~~ **decided: plain `docs/` folder**, matching the current site and its Cloudflare worker.
