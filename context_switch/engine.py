"""Central polling, status transition detection, reminder dispatch, and SSE pub/sub."""

from __future__ import annotations

import copy
import queue
import threading
import time
from typing import Any, Callable

from .models import (
    STATUS_ERROR,
    STATUS_IDLE,
    STATUS_RUNNING,
    STATUS_WAITING,
    VALID_STATUSES,
    SessionSnapshot,
    clean_one_line,
)
from .notifier import Notifier
from .store import StateStore
from .watchers.antigravity import AntigravityWatcher
from .watchers.claude_code import ClaudeCodeWatcher
from .watchers.codex import CodexWatcher
from .watchers.demo import get_demo_sessions
from .watchers.git_repo import GitRepoWatcher


class ContextEngine:
    """Aggregates watchers + webhooks, overlays user notes/pins/acks, and emits alerts."""

    def __init__(
        self,
        store: StateStore | None = None,
        notifier: Notifier | None = None,
        demo_mode: bool = False,
        antigravity_watcher: AntigravityWatcher | None = None,
        claude_watcher: ClaudeCodeWatcher | None = None,
        codex_watcher: CodexWatcher | None = None,
        git_watcher: GitRepoWatcher | None = None,
    ) -> None:
        self.store = store or StateStore()
        self.notifier = notifier or Notifier(enabled=True)
        self.demo_mode = demo_mode

        self.antigravity = antigravity_watcher or AntigravityWatcher()
        self.claude = claude_watcher or ClaudeCodeWatcher()
        self.codex = codex_watcher or CodexWatcher()
        self.git = git_watcher or GitRepoWatcher()

        self._lock = threading.Lock()
        self._webhooks: dict[str, SessionSnapshot] = {}
        self._prev_status: dict[str, str] = {}
        self._overdue_notified: dict[str, float] = {}
        self._demo_anchor_now: float | None = None
        self._seeded = False
        self._latest_payload: dict[str, Any] = {
            "sessions": [],
            "counts": {"running": 0, "waiting": 0, "idle": 0, "error": 0, "overdue": 0, "total": 0},
            "settings": self.store.snapshot()["settings"],
            "watched_repos": self.store.snapshot()["watched_repos"],
            "server_time": time.time(),
        }
        self._subscribers: list[queue.Queue[dict[str, Any]]] = []
        self._has_hud = False
        self._hud_wake_callbacks: list[Callable[[], None]] = []
        self._snapshot_version: int = 0
        self._last_structural_sig: Any = None
        self._stop_event = threading.Event()
        self._thread: threading.Thread | None = None

    def start(self) -> None:
        self.poll_once()
        if self._thread and self._thread.is_alive():
            return
        self._stop_event.clear()
        self._thread = threading.Thread(target=self._run_loop, name="ContextEngineLoop", daemon=True)
        self._thread.start()

    def stop(self) -> None:
        self._stop_event.set()
        if self._thread and self._thread.is_alive():
            self._thread.join(timeout=2.0)

    def _run_loop(self) -> None:
        while not self._stop_event.is_set():
            poll_sec = float(self.store.snapshot()["settings"].get("poll_seconds", 2.0))
            if self._stop_event.wait(max(1.0, poll_sec)):
                break
            try:
                self.poll_once()
            except Exception:
                continue

    def subscribe(self) -> queue.Queue[dict[str, Any]]:
        q: queue.Queue[dict[str, Any]] = queue.Queue(maxsize=32)
        with self._lock:
            self._subscribers.append(q)
        return q

    def unsubscribe(self, q: queue.Queue[dict[str, Any]]) -> None:
        with self._lock:
            self._subscribers = [sub for sub in self._subscribers if sub is not q]

    def set_has_hud(self, active: bool) -> None:
        with self._lock:
            self._has_hud = bool(active)

    def has_hud(self) -> bool:
        with self._lock:
            return self._has_hud

    def register_hud_wake(self, callback: Callable[[], None]) -> None:
        with self._lock:
            if callback not in self._hud_wake_callbacks:
                self._hud_wake_callbacks.append(callback)

    def request_hud_show(self) -> bool:
        with self._lock:
            active = self._has_hud
            callbacks = list(self._hud_wake_callbacks)
        if not active:
            return False
        for cb in callbacks:
            try:
                cb()
            except Exception:
                continue
        return True

    def _broadcast(self, event_type: str, data: dict[str, Any]) -> None:
        msg = {"event": event_type, "data": data}
        with self._lock:
            subs = list(self._subscribers)
        for q in subs:
            try:
                q.put_nowait(msg)
            except queue.Full:
                try:
                    q.get_nowait()
                    q.put_nowait(msg)
                except queue.Empty:
                    pass

    def get_snapshot_version(self) -> int:
        with self._lock:
            return self._snapshot_version

    def get_snapshot(self, copy_data: bool = True) -> dict[str, Any]:
        with self._lock:
            return copy.deepcopy(self._latest_payload) if copy_data else self._latest_payload

    def ingest_webhook(self, payload: dict[str, Any], now: float | None = None) -> dict[str, Any]:
        now = time.time() if now is None else now
        raw_id = str(payload.get("id") or payload.get("session_id") or "").strip()
        title = clean_one_line(str(payload.get("title") or raw_id or "Webhook Session"), max_len=56)
        sid = raw_id if raw_id.startswith("webhook:") else f"webhook:{raw_id or title}"
        status = str(payload.get("status") or STATUS_IDLE).lower()
        if status not in VALID_STATUSES:
            status = STATUS_IDLE
        source = str(payload.get("source") or "webhook").lower()
        progress = clean_one_line(str(payload.get("progress") or ""), max_len=100)
        ws = payload.get("workspace_path")
        meta = payload.get("meta") if isinstance(payload.get("meta"), dict) else {}

        snap = SessionSnapshot(
            id=sid,
            title=title,
            source=source,
            status=status,
            progress=progress,
            updated_at=now,
            workspace_path=str(ws) if ws else None,
            meta=meta,
            is_subagent=False,
        )
        with self._lock:
            self._webhooks[sid] = snap
        return self.poll_once(now=now, allow_alerts=True)

    def build_handoff_text(self, session_id: str) -> str | None:
        snap = self.get_snapshot()
        target = next((s for s in snap["sessions"] if s["id"] == session_id), None)
        if not target:
            return None
        lines = [
            "[ContextSwitch Handoff]",
            f"Project: {target['title']}",
            f"Source: {target['source']} | Status: {target['status'].upper()}",
            f"Workspace: {target.get('workspace_path') or 'N/A'}",
            f"Latest Progress: {target.get('progress') or 'N/A'}",
            f"Next Action Note: {target.get('note') or 'None'}",
        ]
        return "\n".join(lines)

    def poll_once(self, now: float | None = None, allow_alerts: bool = True) -> dict[str, Any]:
        now = time.time() if now is None else now
        state = self.store.snapshot()
        pinned_set = set(state["pinned"])
        hidden_set = set(state["hidden"])
        acked_at = state["acked_at"]
        notes = state["notes"]
        custom_titles = state["custom_titles"]
        settings = state["settings"]
        show_subagents = bool(settings.get("show_subagents", False))
        stale_sec = max(60, int(settings.get("stale_minutes", 15)) * 60)

        if self.demo_mode:
            if self._demo_anchor_now is None:
                self._demo_anchor_now = now
            raw_list = get_demo_sessions(now=self._demo_anchor_now)
        else:
            raw_list = []
            raw_list.extend(self.antigravity.scan(pinned_ids=pinned_set, now=now))
            raw_list.extend(self.claude.scan(pinned_ids=pinned_set, now=now))
            raw_list.extend(self.codex.scan(pinned_ids=pinned_set, now=now))
            raw_list.extend(self.git.scan(repo_paths=state["watched_repos"], now=now))

        with self._lock:
            for wh in self._webhooks.values():
                raw_list.append(wh)

        merged: dict[str, SessionSnapshot] = {}
        for item in raw_list:
            merged[item.id] = item

        enriched: list[dict[str, Any]] = []
        alerts_to_emit: list[dict[str, Any]] = []
        counts = {"running": 0, "waiting": 0, "idle": 0, "error": 0, "overdue": 0, "total": 0}

        for sid, snap in merged.items():
            is_pinned = sid in pinned_set
            is_hidden = sid in hidden_set
            if snap.is_subagent and not show_subagents and not is_pinned:
                continue

            eff_status = snap.status
            ack_ts = float(acked_at.get(sid, 0.0))
            is_acked = False
            if eff_status == STATUS_WAITING and snap.updated_at <= ack_ts:
                eff_status = STATUS_IDLE
                is_acked = True

            overdue = eff_status == STATUS_WAITING and (now - snap.updated_at) >= stale_sec
            title = custom_titles.get(sid) or snap.title
            note = notes.get(sid, "")

            if not is_hidden:
                counts["total"] += 1
                counts[eff_status] = counts.get(eff_status, 0) + 1
                if overdue:
                    counts["overdue"] += 1

            prev = self._prev_status.get(sid)
            if self._seeded and allow_alerts and not is_hidden:
                if prev == STATUS_RUNNING and eff_status in (STATUS_WAITING, STATUS_ERROR):
                    alerts_to_emit.append(
                        {
                            "type": "state_change",
                            "id": sid,
                            "title": title,
                            "status": eff_status,
                            "progress": snap.progress,
                            "timestamp": now,
                        }
                    )
                elif overdue and self._overdue_notified.get(sid) != snap.updated_at:
                    self._overdue_notified[sid] = snap.updated_at
                    alerts_to_emit.append(
                        {
                            "type": "overdue",
                            "id": sid,
                            "title": title,
                            "status": eff_status,
                            "progress": snap.progress,
                            "timestamp": now,
                        }
                    )
            elif overdue:
                # Seed existing overdue sessions so startup does not spam notifications
                self._overdue_notified[sid] = snap.updated_at

            self._prev_status[sid] = eff_status

            row = snap.to_dict()
            row["title"] = title
            row["raw_status"] = snap.status
            row["status"] = eff_status
            row["pinned"] = is_pinned
            row["hidden"] = is_hidden
            row["acked"] = is_acked
            row["overdue"] = overdue
            row["note"] = note
            enriched.append(row)

        def sort_key(r: dict[str, Any]) -> tuple[int, int, float]:
            hid = 1 if r["hidden"] else 0
            st = r["status"]
            pin = r["pinned"]
            if st == STATUS_ERROR:
                bucket = 0
            elif pin and st == STATUS_WAITING:
                bucket = 1
            elif st == STATUS_WAITING:
                bucket = 2
            elif st == STATUS_RUNNING:
                bucket = 3
            elif pin:
                bucket = 4
            else:
                bucket = 5
            return (hid, bucket, -float(r["updated_at"]))

        enriched.sort(key=sort_key)

        structural_sig = (
            tuple(
                (
                    r["id"],
                    r["title"],
                    r["status"],
                    r["progress"],
                    r["updated_at"],
                    r["pinned"],
                    r["hidden"],
                    r["acked"],
                    r["overdue"],
                    r["note"],
                )
                for r in enriched
            ),
            tuple(sorted(counts.items())),
            tuple(sorted((str(k), str(v)) for k, v in settings.items())),
            tuple(state["watched_repos"]),
        )

        payload = {
            "sessions": enriched,
            "counts": counts,
            "settings": settings,
            "watched_repos": state["watched_repos"],
            "server_time": now,
        }
        with self._lock:
            changed = (not self._seeded) or (structural_sig != self._last_structural_sig)
            self._latest_payload = payload
            self._seeded = True
            if changed:
                self._last_structural_sig = structural_sig
                self._snapshot_version += 1

        if changed:
            self._broadcast("snapshot", payload)

        for al in alerts_to_emit:
            label = "Needs attention" if al["status"] == STATUS_WAITING else "Attention / Error"
            if al["type"] == "overdue":
                label = "Overdue waiting"
            body = f"{al['title']} - {al['progress'] or label}"
            self.notifier.notify(
                title=f"ContextSwitch: {label}",
                message=body,
                sound=bool(settings.get("sound", True)),
                toast=bool(settings.get("toast", True)),
            )
            self._broadcast("alert", al)

        return payload
