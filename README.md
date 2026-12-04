# ContextSwitch

Minimalist local-first desktop HUD and real-time session monitor for parallel AI coding contexts.

Designed for developers juggling multiple AI agent threads and repositories at once. ContextSwitch monitors local session logs without external dependencies, highlights which conversations are actively running or waiting for your reply, and alerts you when background tasks finish or go stale.

English | [中文文档](README_ZH.md)

## Features

- **Zero-Dependency Local Stack**: Pure Python 3.10+ standard library backend (`ThreadingHTTPServer` + SSE) and native `tkinter` floating HUD bar. No Electron, no Rust build, no `pip install` required.
- **Automatic Multi-Agent Detection (Read-Only)**:
  - **Antigravity**: Incrementally tail-reads `~/.gemini/antigravity/brain/*/logs/transcript.jsonl` to track running tool steps (`update_focus`, commands) and completed replies awaiting review.
  - **Claude Code**: Tail-reads `~/.claude/projects/**/*.jsonl` for session titles, `tool_use` vs `end_turn` state, and session cost.
  - **Codex CLI**: Tail-reads `~/.codex/sessions/**/*.jsonl` for active tool calls and `task_complete` summaries.
  - **Local Git Repositories**: Watch any local folder for branch, dirty file count, and latest commit.
  - **Universal Webhook / CLI Notify**: Push live status from any custom script, CI hook, or agent via `POST /api/events` or `context-switch notify`.
- **Always-On-Top Floating HUD**: Compact `372 x 34` px frameless status bar showing live `RUN` / `WAIT` counts and the top session needing attention.
- **State Transition & Overdue Reminders**: Soft audio chime + OS toast notification when a `RUNNING` context turns `WAITING`, plus an overdue badge when a waiting item is unacknowledged past your configured timeout.
- **1-Line Parking Notes & Handoff**: Leave a quick `NEXT` note on any context or copy a structured handoff summary for starting a fresh chat.

## Quickstart

```bash
git clone https://github.com/huh7i5/context-switch.git
cd context-switch

# Launch Floating Desktop HUD + Web Cockpit (http://127.0.0.1:4789)
python -m context_switch --open
```

Other launch modes:

```bash
# Headless Web Cockpit only (no desktop HUD)
python -m context_switch --web-only --open

# Preview with sanitized mock data
python -m context_switch --demo --open
```

On Windows, double-click `start_context_switch.bat` to launch directly.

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

## Privacy & Architecture

- **100% Local**: Server binds strictly to `127.0.0.1`. No telemetry, no cloud sync, no LLM calls.
- **Read-Only Transcript Scanning**: Watchers read only head/tail byte slices cached by `(mtime, size)`.
- **User Metadata Isolation**: Pins, notes, custom titles, and acknowledgements are stored locally in `~/.context-switch/state.json`.

## License

MIT
