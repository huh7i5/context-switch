"""Read-only incremental watcher for OpenAI Codex CLI (~/.codex/sessions)."""

from __future__ import annotations

import os
import time
from pathlib import Path
from typing import Any

from ..models import (
    STATUS_IDLE,
    STATUS_RUNNING,
    STATUS_WAITING,
    SessionSnapshot,
    clean_one_line,
)
from .utils import parse_json_lines, read_head_and_tail_lines


def default_codex_root() -> Path:
    return Path.home() / ".codex" / "sessions"


def _extract_codex_msg_text(payload: dict[str, Any]) -> str:
    content = payload.get("content")
    if isinstance(content, str):
        return clean_one_line(content, max_len=100)
    if isinstance(content, list):
        parts: list[str] = []
        for item in content:
            if isinstance(item, dict) and item.get("text"):
                parts.append(str(item["text"]))
        return clean_one_line(" ".join(parts), max_len=100)
    return ""


class CodexWatcher:
    """Scans ~/.codex/sessions/**/*.jsonl using (mtime, size) cache."""

    def __init__(self, root: Path | str | None = None, max_scan: int = 25) -> None:
        self.root = Path(root) if root else default_codex_root()
        self.max_scan = max_scan
        self._cache: dict[str, tuple[float, int, SessionSnapshot]] = {}
        self._dir_mtimes: dict[Path, int] = {}
        self._known_files: list[Path] = []

    def _dirs_unchanged(self) -> bool:
        if not self._dir_mtimes or not self._known_files:
            return False
        for d, prev_ns in self._dir_mtimes.items():
            try:
                if os.stat(d).st_mtime_ns != prev_ns:
                    return False
            except OSError:
                return False
        return True

    def scan(
        self,
        pinned_ids: set[str] | None = None,
        now: float | None = None,
    ) -> list[SessionSnapshot]:
        if not self.root.is_dir():
            return []

        now = time.time() if now is None else now
        pinned_ids = pinned_ids or set()
        candidates: list[tuple[float, int, Path]] = []

        if self._dirs_unchanged():
            for fpath in self._known_files:
                try:
                    st = os.stat(fpath)
                except OSError:
                    continue
                candidates.append((st.st_mtime, st.st_size, fpath))
        else:
            dir_mtimes: dict[Path, int] = {}
            known: list[Path] = []
            try:
                for dirpath, _, filenames in os.walk(self.root):
                    dp = Path(dirpath)
                    try:
                        dir_mtimes[dp] = os.stat(dp).st_mtime_ns
                    except OSError:
                        pass
                    for fn in filenames:
                        if not fn.endswith(".jsonl"):
                            continue
                        fpath = dp / fn
                        try:
                            st = os.stat(fpath)
                        except OSError:
                            continue
                        known.append(fpath)
                        candidates.append((st.st_mtime, st.st_size, fpath))
            except OSError:
                return []
            self._dir_mtimes = dir_mtimes
            self._known_files = known

        candidates.sort(key=lambda x: x[0], reverse=True)
        selected: list[tuple[float, int, Path]] = []
        seen: set[str] = set()
        for item in candidates[: self.max_scan]:
            sid = f"codex:{item[2].stem}"
            selected.append(item)
            seen.add(sid)
        for item in candidates[self.max_scan :]:
            sid = f"codex:{item[2].stem}"
            if sid in pinned_ids and sid not in seen:
                selected.append(item)
                seen.add(sid)

        results: list[SessionSnapshot] = []
        for mtime, size, fpath in selected:
            sid = f"codex:{fpath.stem}"
            cached = self._cache.get(sid)
            if cached and cached[0] == mtime and cached[1] == size:
                snap = self._refresh_time_status(cached[2], now)
            else:
                snap = self._parse_session(sid, fpath, mtime, now)
                self._cache[sid] = (mtime, size, snap)
                snap = self._refresh_time_status(snap, now)
            results.append(snap)
        if len(self._cache) > self.max_scan * 2:
            active_sids = {f"codex:{item[2].stem}" for item in selected}
            self._cache = {k: v for k, v in self._cache.items() if k in active_sids}
        return results

    def _refresh_time_status(self, snap: SessionSnapshot, now: float) -> SessionSnapshot:
        age = max(0.0, now - snap.updated_at)
        status = snap.status
        if status == STATUS_RUNNING and age > 90:
            status = STATUS_WAITING if snap.meta.get("has_reply") else STATUS_IDLE
        elif status == STATUS_WAITING and age > 10800:
            status = STATUS_IDLE
        if status == snap.status:
            return snap
        return SessionSnapshot(
            id=snap.id,
            title=snap.title,
            source=snap.source,
            status=status,
            progress=snap.progress,
            updated_at=snap.updated_at,
            workspace_path=snap.workspace_path,
            meta=snap.meta,
            is_subagent=snap.is_subagent,
        )

    def _parse_session(
        self,
        sid: str,
        fpath: Path,
        mtime: float,
        now: float,
    ) -> SessionSnapshot:
        head_lines, tail_lines = read_head_and_tail_lines(fpath)
        head_entries = parse_json_lines(head_lines)
        tail_entries = parse_json_lines(tail_lines)

        cwd = ""
        first_user = ""
        for e in head_entries:
            payload = e.get("payload")
            if not isinstance(payload, dict):
                continue
            if not cwd and payload.get("cwd"):
                cwd = str(payload["cwd"])
            if not first_user:
                etype = str(e.get("type", ""))
                ptype = str(payload.get("type", ""))
                if etype == "event_msg" and ptype == "user_message" and payload.get("message"):
                    first_user = clean_one_line(str(payload["message"]), max_len=48)
                elif etype == "response_item" and ptype == "message" and payload.get("role") == "user":
                    first_user = clean_one_line(_extract_codex_msg_text(payload), max_len=48)

        last_user = ""
        last_reply = ""
        last_tool = ""
        last_event_kind = ""

        for e in tail_entries:
            etype = str(e.get("type", ""))
            payload = e.get("payload")
            if not isinstance(payload, dict):
                continue
            ptype = str(payload.get("type", ""))

            if etype == "event_msg":
                if ptype == "task_complete":
                    last_event_kind = "task_complete"
                    msg = clean_one_line(str(payload.get("last_agent_message", "")), max_len=100)
                    if msg:
                        last_reply = msg
                elif ptype == "user_message":
                    last_event_kind = "user"
                    msg = clean_one_line(str(payload.get("message", "")), max_len=90)
                    if msg:
                        last_user = msg
                        if not first_user:
                            first_user = clean_one_line(msg, max_len=48)
                elif ptype in ("item_completed", "agent_reasoning"):
                    if last_event_kind != "task_complete":
                        last_event_kind = "running_event"
            elif etype == "response_item":
                role = str(payload.get("role", ""))
                if ptype in ("custom_tool_call", "function_call", "reasoning"):
                    last_event_kind = "tool"
                    if payload.get("name"):
                        last_tool = str(payload["name"])
                elif ptype == "message" and role == "user":
                    last_event_kind = "user"
                    txt = _extract_codex_msg_text(payload)
                    if txt:
                        last_user = txt
                        if not first_user:
                            first_user = clean_one_line(txt, max_len=48)
                elif ptype == "message" and role == "assistant":
                    last_event_kind = "assistant"
                    txt = _extract_codex_msg_text(payload)
                    if txt:
                        last_reply = txt

        workspace_path = cwd if cwd and Path(cwd).is_dir() else None
        title = (Path(cwd).name if cwd else "") or first_user or f"codex-{fpath.stem[-8:]}"
        if not title:
            title = cwd or f"codex-{fpath.stem[-8:]}"

        age = max(0.0, now - mtime)
        has_reply = bool(last_reply)

        if last_event_kind in ("tool", "user", "running_event") and age < 60:
            status = STATUS_RUNNING
        elif last_event_kind in ("task_complete", "assistant") and age < 10800:
            status = STATUS_WAITING
        elif has_reply and age < 10800:
            status = STATUS_WAITING
        else:
            status = STATUS_IDLE

        if status == STATUS_RUNNING:
            if last_tool:
                progress = f"Running tool: {last_tool}"
            elif last_user:
                progress = f"Processing: {last_user}"
            else:
                progress = "Processing..."
        else:
            progress = last_reply or last_user or "Idle"

        return SessionSnapshot(
            id=sid,
            title=title,
            source="codex",
            status=status,
            progress=progress,
            updated_at=mtime,
            workspace_path=workspace_path,
            meta={"has_reply": has_reply, "tool": last_tool, "cwd": cwd},
            is_subagent=False,
        )
