# Changelog

All notable changes to ContextSwitch will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added
- Cross-platform GitHub Actions CI workflow (`.github/workflows/ci.yml`) testing Python 3.10 through 3.13 across Ubuntu, Windows, and macOS, including zero-dependency enforcement and `--demo` HTTP smoke checks.
- Structured GitHub Issue forms (`.github/ISSUE_TEMPLATE/bug_report.yml`, `feature_request.yml`, `config.yml`) and Pull Request checklist (`.github/PULL_REQUEST_TEMPLATE.md`).
- Visual `--demo` preview assets (`docs/assets/cockpit-demo.png`, `docs/assets/cockpit-light-demo.png`, `docs/assets/hud-demo.png`, `docs/assets/demo-cockpit.gif`).
- Contributor guide (`CONTRIBUTING.md`) and project changelog (`CHANGELOG.md`).
- Apple-inspired Dark / Light appearance toggle persisted in `localStorage` and minimalist inline SVG controls across the Web Cockpit.

### Changed
- Redesigned the Web Cockpit (`index.html`, `style.css`, `app.js`) with a macOS-inspired translucent glass aesthetic, segmented filter bar, Apple CSS toggle switches, and progressive row action disclosure.
- Upgraded `FloatingHud` (`396 x 36` px) with an Obsidian capsule palette, pill-shaped `Open` control, and native Windows 11 DWM rounded corners.
- Delivered Windows desktop alerts via in-browser Web Notifications (`Notification` API) and in-process `winsound.MessageBeep` instead of spawning hidden PowerShell processes.
- Expanded `README.md` and `README_ZH.md` with CI/license badges, visual previews, supported agent log paths, configuration reference, and installation instructions.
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
