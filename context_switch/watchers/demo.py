"""Sanitized mock sessions for --demo mode and README previews (no emojis)."""

from __future__ import annotations

import time

from ..models import STATUS_IDLE, STATUS_RUNNING, STATUS_WAITING, SessionSnapshot


def get_demo_sessions(now: float | None = None) -> list[SessionSnapshot]:
    now = time.time() if now is None else now
    return [
        SessionSnapshot(
            id="demo:auth-refactor",
            title="auth-service / token-refresh",
            source="claude",
            status=STATUS_WAITING,
            progress="Unit tests passed (18/18). Ready for PR review.",
            updated_at=now - 1140,  # 19 min ago -> triggers overdue indicator
            workspace_path=None,
            meta={"cost_usd": 0.42, "has_reply": True},
        ),
        SessionSnapshot(
            id="demo:checkout-api",
            title="payments-worker / idempotency",
            source="antigravity",
            status=STATUS_RUNNING,
            progress="Running integration suite against local mock server",
            updated_at=now - 6,
            workspace_path=None,
            meta={"tool": "run_command", "focus": "Running integration suite"},
        ),
        SessionSnapshot(
            id="demo:schema-migration",
            title="analytics-etl / partition-fix",
            source="codex",
            status=STATUS_WAITING,
            progress="Generated migration 0014_add_tenant_idx.sql; awaiting apply.",
            updated_at=now - 95,
            workspace_path=None,
            meta={"has_reply": True},
        ),
        SessionSnapshot(
            id="demo:frontend-ui",
            title="web-console",
            source="git",
            status=STATUS_IDLE,
            progress="feat/sidebar | 3 modified | polish table keyboard nav",
            updated_at=now - 3600,
            workspace_path=None,
            meta={"branch": "feat/sidebar", "dirty_count": 3},
        ),
    ]
