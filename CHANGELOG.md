# Changelog

All notable changes to ContextSwitch will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.4.4] - 2026-12-07

### Fixed
- Fixed missing Windows application icon and version metadata on `ContextSwitch.exe`, Desktop/Start Menu shortcuts, and Uninstall entry (`build.rs`): MinGW `windres` failed silently (`let _ = res.compile()`) because `winresource` passed unquoted `-ID:\Context Switch` with a space; `build.rs` now stages resources in `OUT_DIR` with strictly relative paths (`--use-temp-file`) and fails fast on any resource compiler error.
- Updated `packaging/generate_icon.py` to emit standard 32bpp Windows DIB bitmaps (`BITMAPINFOHEADER` + BGRA + 1bpp AND mask) for `16px`–`128px` icon slots (keeping PNG for `256px`), updated status dot accents to Apple Blue + Apple Green, and added `ExtractIconExW` verification in `packaging/build_rust_windows.py`.

## [0.4.3] - 2026-12-06

### Fixed
- Prevented multi-line CJK and long English card summaries from slicing across a clipped 3rd line in the Windows GDI+ HUD (`src/hud_win32.rs`) by enabling `StringFormatFlagsLineLimit`, computing exact 2-line DPI metrics (`fit_wrapped_summary`), raising `truncate_chars` title bounds to prevent double-dot (`..`) artifacts, and increasing expanded panel height (`478 px`) with a visible unclipped scrollbar thumb in the right gutter.
- Removed the static bottom-left `Dynamic Island` / `灵动岛` watermark from the expanded desktop panel footer (`src/hud_win32.rs`, `src/hud.rs`, `src/i18n.rs`), keeping the left footer clean when no toast banner is active.

## [0.4.2] - 2026-12-06

### Added
- Custom **Glass Opacity** slider (`45%` to `100%`, default `100%`) in `Prefs` across Desktop Dynamic Island (Win32 + GDI+ layered surfaces & `SourceConstantAlpha` floor keeping foreground text and logos razor-sharp), Unix `eframe` HUD, and Web Cockpit (`--glass-opacity` CSS backdrop glass).
- One-click **English / Simplified Chinese (`EN | 简体中文`)** language switcher in `Prefs`, persisted in `~/.context-switch/state.json` and synchronized live over `/api/settings` & SSE across Desktop HUD and Web Cockpit while keeping brand tags (`Antigravity`, `Codex`, `Claude Code`, `Git`, `Hook`) intact.

## [0.4.1] - 2026-12-06

### Added
- Authentic scalable vector source brand logos (`src/source_icons.rs`, inline `<svg>` in `context_switch/web/app.js`) for **Antigravity** (gradient sweeping arch), **Codex** (OpenAI 6-petal hexagonal blossom), **Claude Code** (`#D97757` radial starburst), **Git** (branch diamond), and **Hook** (zap glyph) across Desktop cards, collapsed Dynamic Island dot hover tooltips, and the Web Cockpit.

### Changed
- Upgraded Desktop Bento layout proportions (`812 x 456` px) so full titles and `NEXT` strips display without ellipsis, tightened Light (`#EEF1F6` cool mist canvas behind `#FFFFFF` cards with subtle elevation shadows) and Dark (`#15171C -> #1B1E25 -> #242832` obsidian ladder with 1px specular top rims) palettes, and added hover pills on card footer actions.
- Upgraded the Web Cockpit (`context_switch/web/style.css`, `app.js`) to a responsive two-column Bento card grid matching the Desktop HUD with brand-tinted source badges and inline `NEXT` strips.

## [0.4.0] - 2026-12-06

### Added
- Native Rust (`edition = "2024"`) single-binary desktop HUD, core engine, read-only transcript/Git watchers, local HTTP/SSE server, and embedded Web Cockpit (`src/`, `Cargo.toml`, `build.rs`, `packaging/build_rust_windows.py`), plus `--render-preview <dir>` headless rendering.
- Native Windows Win32 + GDI+ layered Dynamic Island (`src/hud_win32.rs`) with per-pixel alpha soft shadows, hover dot pill tooltips, inline native `Edit` controls for `NEXT` notes and stale thresholds, and zero OpenGL/GPU driver DLL dependencies (`~801 KB` single binary, `~2.55 MB` Private / `~13.7 MB` Working Set collapsed, `~7.44 MB` Private / `~35.6 MB` Working Set expanded).

### Changed
- Redesigned the Desktop Dynamic Island into a collapsed `320 x 40` px white capsule and a two-column Bento expanded panel (`788 x 444` px) with `All | Wait | Run | Pin` segmented tabs, `Ack All` / `+Repo` / `Prefs`, inline `NEXT` strips, and clean bottom card actions.
- Unified status semantics across Desktop HUD and Web Cockpit (`context_switch/web/style.css`) onto a zero-yellow four-color scheme: **Apple Green** (`Running`), **Apple Blue** (`Waiting`, `Ack`, and `WAIT`), **Apple Red / Coral-Rose** (`Error` and `15m+` overdue), and neutral gray (`Idle`).

## [0.3.3] - 2026-12-05

### Fixed
- Overrode `server_bind()` in `ReusableServer` (`context_switch/server.py`) to skip `HTTPServer`'s blocking `socket.getfqdn()` reverse DNS lookup, eliminating ~35s macOS startup stalls and flaky CI smoke-check timeouts.
- Fixed watcher directory-mtime fast-skip (`is_dir_cache_fresh` in `context_switch/watchers/utils.py`) to bypass caching on recently modified directories (<5s), refresh periodically every 10s, and promote pending Antigravity conversation directories as soon as `transcript.jsonl` appears, preventing same-tick NTFS/VM cache misses.

## [0.3.2] - 2026-12-05

### Changed
- Redesigned expanded desktop widget cards onto single `Canvas` rounded containers (`12px` radius cards, true pill badges/buttons, cleaner Title -> Summary -> Meta/Actions hierarchy) and enabled per-monitor Windows DPI awareness in `FloatingHud`.
- Upgraded `clean_one_line` to unwrap Markdown links `[label](url)` and strip `file:///` URLs for cleaner summaries; `CodexWatcher` now falls back to the first user message when `cwd` is absent.
- Optimized memory and CPU usage: added `ContextEngine.snapshot_version` + zero-copy `get_snapshot(copy_data=False)` fast path, directory-mtime fast-skip and bounded caches in watchers, default 20-card render cap with `Show more`, card teardown + `gc.collect()` on collapse, and PyInstaller stdlib module excludes.

## [0.3.1] - 2026-12-05

### Changed
- Redesigned collapsed desktop widget into a clean Apple White Dynamic Island capsule (`296 x 38` px by default) showing per-task status dots (Apple Green = Running, Amber = Waiting, Red = Error) with hover task preview and symmetric center-bloom expansion.
- Unified `Running` status color to Apple Green across both the Desktop Dynamic Island widget and the Web Cockpit.

### Fixed
- Eliminated Windows `tkinter` window flashing by separating volatile age-label text updates from card list rebuilds, showing `<1m` for sub-minute timestamps, and guarding redundant `.configure()` calls when state is unchanged.

## [0.3.0] - 2026-12-05

### Added
- Native Apple-style expandable Desktop Floating Widget in `FloatingHud` (`468 x 520` px expanded popover card and `424 x 38` px compact capsule), supporting direct in-widget `Ack`, `Ack All`, `Pin`, inline `NEXT` notes, handoff clipboard copy, local folder open, native folder picker (`+Repo`), `Prefs` controls, and Light/Dark theme switching without opening a browser.
- Persisted `hud` state (`expanded`, `theme`, `x`, `y`) in `~/.context-switch/state.json`.
- `POST /api/hud/show` endpoint and `has_hud` reporting in `GET /api/health` for true desktop widget wake-on-relaunch.

### Changed
- Desktop-first launch: running `ContextSwitch.exe`, `python -m context_switch`, or `start_context_switch.bat` launches the always-on-top Desktop Floating Widget directly without forcing a browser tab open (`--open` remains available for users who want the browser cockpit).
- When an older or `--web-only` server occupies the default port (`has_hud: false`), desktop mode automatically binds an ephemeral port so the Desktop Floating Widget still launches reliably.

## [0.2.0] - 2026-12-05

### Added
- Cross-platform GitHub Actions CI workflow (`.github/workflows/ci.yml`) and tag-driven GitHub Release packaging workflow (`.github/workflows/release.yml`).
- Windows standalone packaging suite under `packaging/` (`generate_icon.py`, `context_switch.spec`, `build_windows.py`, `installer.iss`) producing `ContextSwitch-Setup-0.2.0-win64.exe` and `ContextSwitch-0.2.0-win64-portable.zip`.
- Single-instance localhost health probe (`_is_context_switch_running`), `--no-open` / `--version` CLI flags, and windowed stdio log redirection for frozen executables.
- Structured GitHub Issue forms (`.github/ISSUE_TEMPLATE/bug_report.yml`, `feature_request.yml`, `config.yml`) and Pull Request checklist (`.github/PULL_REQUEST_TEMPLATE.md`).
- Visual `--demo` preview assets (`docs/assets/cockpit-demo.png`, `docs/assets/cockpit-light-demo.png`, `docs/assets/hud-demo.png`, `docs/assets/demo-cockpit.gif`).
- Contributor guide (`CONTRIBUTING.md`) and project changelog (`CHANGELOG.md`).
- Apple-inspired Dark / Light appearance toggle persisted in `localStorage` and minimalist inline SVG controls across the Web Cockpit.

### Changed
- Redesigned the Web Cockpit (`index.html`, `style.css`, `app.js`) with a macOS-inspired translucent glass aesthetic, segmented filter bar, Apple CSS toggle switches, and progressive row action disclosure.
- Upgraded `FloatingHud` (`396 x 36` px) with an Obsidian capsule palette, pill-shaped `Open` control, custom app icon, and native Windows 11 DWM rounded corners.
- Delivered Windows desktop alerts via in-browser Web Notifications (`Notification` API) and in-process `winsound.MessageBeep` instead of spawning hidden PowerShell processes.
- Bypassed system HTTP proxies in `notify` and health probes when contacting `127.0.0.1`, and resolved bundled web assets via `sys._MEIPASS` in frozen mode.
- Expanded `README.md` and `README_ZH.md` with prebuilt installer download instructions, CI/license badges, visual previews, supported agent log paths, and configuration reference.
- Enriched `pyproject.toml` with author metadata, keywords, trove classifiers, and `[project.urls]`.

### Fixed
- Anchored `--demo` session timestamps on initial poll in `ContextEngine` so `Ack` and `Ack All` persist across subsequent background polls.

## [0.1.0]

### Added
- Zero-dependency Python 3.10+ backend (`ThreadingHTTPServer` + SSE) and `tkinter` always-on-top Floating HUD (`372 x 34` px).
- Read-only incremental watchers for Antigravity, Claude Code, Codex CLI, local Git repositories, and custom Webhook / CLI `notify` events.
- `RUNNING` to `WAITING` transition chimes, OS desktop notifications, and configurable stale/overdue waiting alerts.
- Single-line `NEXT` parking notes, pin/hide controls, custom renaming, and structured handoff summary generation persisted in `~/.context-switch/state.json`.
- `--demo`, `--web-only`, `--open`, `--port` CLI options and Windows `start_context_switch.bat` launcher.
