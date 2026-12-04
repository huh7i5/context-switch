# Contributing to ContextSwitch

Thank you for helping improve ContextSwitch. This guide outlines the project architecture constraints, local workflow, and verification steps.

## Core Design Principles

1. **Zero External Runtime Dependencies**: `pyproject.toml` must keep `dependencies = []`. All server, watcher, storage, notification, and HUD code uses Python 3.10+ standard library modules only.
2. **100% Local & Privacy-First**: The HTTP/SSE server binds strictly to `127.0.0.1`. Watchers scan local session logs read-only without modifying agent workspaces or transmitting telemetry.
3. **Zero Emojis in UI & Docs**: `tests/test_engine_and_server.py` enforces `test_zero_emojis_in_ui_and_docs` across UI assets and README documentation. Keep all text, indicators, and docs clean and emoji-free.
4. **Cross-Platform Parity**: Support Windows, macOS, and Linux gracefully (for example, guarding `tkinter` or OS-specific notification APIs).

## Local Development Setup

```bash
git clone https://github.com/huh7i5/context-switch.git
cd context-switch

# Preview UI and state transitions safely using sanitized mock sessions
python -m context_switch --demo --open

# Optional editable install
pip install -e .
```

## Running Verification Checks

Before opening a pull request, run both bytecode compilation and the full unit test suite:

```bash
python -m compileall -q context_switch tests
python -m unittest discover -s tests -t . -v
```

## Adding a New Agent Watcher

1. Inspect `context_switch/models.py` (`SessionSnapshot`, `clean_one_line`, and status constants `STATUS_RUNNING`, `STATUS_WAITING`, `STATUS_IDLE`, `STATUS_ERROR`).
2. Create a watcher module under `context_switch/watchers/` that reads only the minimal head/tail slices needed and caches parsed state by `(mtime, size)`.
3. Wire the watcher into `ContextEngine` in `context_switch/engine.py` and add source labels/filter options in `context_switch/web/` if applicable.
4. Add deterministic temporary-directory unit tests in `tests/test_watchers.py` (never read real user home directories during tests).
5. Update both `README.md` and `README_ZH.md` to keep English and Chinese documentation in sync.

## Pull Request Checklist

- All tests pass (`python -m unittest discover -s tests -t . -v`)
- No third-party runtime dependencies added
- No private logs, absolute user paths, or credentials included in tests or screenshots
- Bilingual documentation updated when user-facing behavior changes
