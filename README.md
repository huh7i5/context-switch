# ContextSwitch

Minimalist local-first desktop HUD and real-time session monitor for parallel AI coding contexts.

[![CI](https://github.com/huh7i5/context-switch/actions/workflows/ci.yml/badge.svg)](https://github.com/huh7i5/context-switch/actions/workflows/ci.yml)
![Python 3.10+](https://img.shields.io/badge/python-3.10%2B-3b82f6?style=flat-square)
![Dependencies: Zero](https://img.shields.io/badge/dependencies-zero-10b981?style=flat-square)
[![License: MIT](https://img.shields.io/badge/license-MIT-f59e0b?style=flat-square)](LICENSE)

English | [中文文档](README_ZH.md)

Designed for developers juggling multiple AI agent threads and repositories at once. ContextSwitch monitors local session logs without external dependencies, surfaces which threads are `RUNNING` or `WAITING` for your review, alerts you when background runs finish or go overdue, and keeps lightweight handoff notes in one place.

![ContextSwitch Desktop Floating Widget](docs/assets/hud-demo.png)

![ContextSwitch Web Cockpit](docs/assets/cockpit-demo.png)

## Why ContextSwitch?

When running several AI coding agents in parallel across repositories, it is easy to lose track of which thread is still executing, which finished and needs a decision, or what your next check was before context-switching away.

- **At-a-Glance Priority**: `ERROR`, pinned `WAITING`, `WAITING`, and `RUNNING` sessions rise to the top automatically.
- **Zero Lock-In & Zero Dependencies**: Pure Python 3.10+ standard library (`ThreadingHTTPServer`, SSE, and `tkinter`) with `dependencies = []`.
- **Safe Demo Mode**: Preview the full interface with sanitized mock data via `--demo` before pointing at real workspaces.

## Features

- **Automatic Multi-Agent Detection (Read-Only)**:
  - **Antigravity**: Incrementally tail-reads `~/.gemini/antigravity/brain/*/logs/transcript.jsonl` to track running tool steps (`update_focus`, commands) and completed replies awaiting review.
  - **Claude Code**: Tail-reads `~/.claude/projects/**/*.jsonl` for session titles, `tool_use` vs `end_turn` state, and session cost.
  - **Codex CLI**: Tail-reads `~/.codex/sessions/**/*.jsonl` for active tool calls and `task_complete` summaries.
  - **Local Git Repositories**: Watch any local folder for branch, dirty file count, and latest commit.
  - **Universal Webhook / CLI Notify**: Push live status from any custom script, CI hook, or agent via `POST /api/events` or `context-switch notify`.
- **Always-On-Top Apple White Dynamic Island (Native Win32 GDI+ in Rust)**: Launches quietly at the top of your screen as a compact `320 x 40` px white capsule (`light` by default, `dark` toggleable) showing luminous per-task status dots (**Green** = `Running`, **Blue** = `Waiting`, **Red** = `Error`) with brand-aware hover pill preview. Click anywhere on the island to expand into the `812 x 456` px two-column Bento panel (`All | Wait | Run | Pin`, `Ack` / `Ack All`, `Pin`, inline `NEXT` notes, vector brand logos for Antigravity / Codex / Claude Code / Git / Hook, custom `45-100%` glass opacity slider, `EN | 简体中文` language switcher, clipboard handoff copy, native `+Repo` folder picker, and persisted position), using just `~2.6 MB` Private / `~14 MB` Working Set memory in its collapsed state with a `~800 KB` single executable.
- **Dual Dark & Light Appearance**: Obsidian frosted dark theme by default with one-click Light appearance switching persisted in the browser.
- **State Transition & Overdue Reminders**: Soft audio chime + desktop/browser notification when a `RUNNING` context turns `WAITING` (without spawning background Windows notification subprocesses), plus an overdue badge when a waiting item remains unacknowledged past your configured timeout (default `15` minutes).
- **1-Line Parking Notes & Handoff**: Leave a quick `NEXT` note on any context or copy a structured handoff summary for starting a fresh chat.

### Live Workflow & Light Appearance

![ContextSwitch Live Workflow Demo](docs/assets/demo-cockpit.gif)

![ContextSwitch Light Appearance](docs/assets/cockpit-light-demo.png)

## Supported Sources

| Source | UI Tag | Detection Mechanism |
| --- | --- | --- |
| Antigravity | `AGY` | Read-only tail scan of `~/.gemini/antigravity/brain/*/logs/transcript.jsonl` |
| Claude Code | `CLAUDE` | Read-only tail scan of `~/.claude/projects/**/*.jsonl` |
| Codex CLI | `CODEX` | Read-only tail scan of `~/.codex/sessions/**/*.jsonl` |
| Local Git Repo | `GIT` | Watched local folder branch, dirty file count, and latest commit |
| Custom Hook / CLI | `HOOK` | `POST /api/events` or `python -m context_switch notify` |

## Installation & Quickstart

### Windows Installer & Prebuilt Releases (No Python Required)

Download `ContextSwitch-Setup-0.4.2-win64.exe` (Windows installer with optional auto-start; standalone native Rust binary, zero Python or GPU runtime required) or `ContextSwitch-0.4.2-win64-portable.zip` from [GitHub Releases](https://github.com/huh7i5/context-switch/releases).

Double-clicking `ContextSwitch.exe` launches the always-on-top Desktop Floating Widget directly (no browser window pops up unless you click `Web` or pass `--open`); launching it a second time wakes and focuses the floating widget cleanly.

### Run Directly from Source

```bash
git clone https://github.com/huh7i5/context-switch.git
cd context-switch

# Launch Desktop Floating Widget directly
python -m context_switch
```

### Install as a Local CLI Command

```bash
pip install git+https://github.com/huh7i5/context-switch.git
context-switch
```

### Launch Modes

```bash
# Desktop Floating Widget + also open Web Cockpit in browser
python -m context_switch --open

# Headless Web Cockpit only (no desktop widget)
python -m context_switch --web-only --open

# Preview with sanitized mock data
python -m context_switch --demo

# Bind a custom local port (default: 4789)
python -m context_switch --port 4890
```

On Windows, you can also double-click `start_context_switch.bat` to launch directly from source.

## Pushing Custom Events (Hooks / Scripts)

Send a status update from any script or agent hook:

```bash
python -m context_switch notify \
  --id "build-worker" \
  --title "API Integration Suite" \
  --status waiting \
  --progress "All 42 tests passed, awaiting merge"
```

Or `POST http://127.0.0.1:4789/api/events`:

```json
{
  "id": "build-worker",
  "title": "API Integration Suite",
  "source": "webhook",
  "status": "waiting",
  "progress": "All 42 tests passed, awaiting merge",
  "workspace_path": "/path/to/repo"
}
```

Valid status values: `running`, `waiting`, `idle`, `error`.

## Privacy, Architecture & Configuration

- **100% Local**: Server binds strictly to `127.0.0.1`. No telemetry, no cloud sync, no LLM calls.
- **Read-Only Transcript Scanning**: Watchers read only head/tail byte slices cached by `(mtime, size)`.
- **User Metadata Isolation**: Pins, notes, custom titles, watched repositories, and acknowledgements are stored locally in `~/.context-switch/state.json`.
- **Configurable Settings** (via the Web Cockpit `Prefs` panel or `~/.context-switch/state.json`):
  - `sound` (default `true`): Audio chime on transitions.
  - `toast` (default `true`): Native OS desktop notifications.
  - `stale_minutes` (default `15`, range `1-240`): Overdue badge and reminder threshold.
  - `show_subagents` (default `false`): Show or hide detected subagent threads.
  - `poll_seconds` (default `2.0`, range `1.0-30.0`): Watcher polling interval.

## Contributing & Changelog

Contributions, new watcher proposals, and bug reports are welcome. See [CONTRIBUTING.md](CONTRIBUTING.md) for development setup, test commands, and watcher conventions, and [CHANGELOG.md](CHANGELOG.md) for release history.

## License

[MIT](LICENSE)
