"""Read-only incremental watcher for Google Antigravity local sessions."""

from __future__ import annotations

import json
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
from .utils import is_dir_cache_fresh, parse_json_lines, read_head_and_tail_lines

ACTIVE_TOOL_STATUSES = {"RUNNING", "IN_PROGRESS", "PENDING", "STREAMING"}
ASK_TOOLS = {"ask_question", "exit_plan_mode"}


def default_antigravity_root() -> Path:
    return Path.home() / ".gemini" / "antigravity" / "brain"


def _parse_tool_args(raw_args: Any) -> dict[str, Any]:
    if isinstance(raw_args, dict):
        return raw_args
    if isinstance(raw_args, str):
        try:
            parsed = json.loads(raw_args)
            if isinstance(parsed, dict):
                return parsed
        except json.JSONDecodeError:
            pass
    return {}


def _extract_plan_title(conv_dir: Path) -> str:
    plan_file = conv_dir / "implementation_plan.md"
    if not plan_file.is_file():
        return ""
    try:
        with open(plan_file, "r", encoding="utf-8", errors="replace") as fh:
            for _ in range(15):
                line = fh.readline()
                if not line:
                    break
                stripped = line.strip()
                if stripped.startswith("#"):
                    title = clean_one_line(stripped.lstrip("# "), max_len=64)
                    if title:
                        return title
    except OSError:
        pass
    return ""


class AntigravityWatcher:
    """Scans ~/.gemini/antigravity/brain/*/logs/transcript.jsonl using (mtime, size) cache."""

    def __init__(self, root: Path | str | None = None, max_scan: int = 35) -> None:
        self.root = Path(root) if root else default_antigravity_root()
        self.max_scan = max_scan
        self._cache: dict[str, tuple[float, int, SessionSnapshot]] = {}
        self._dir_mtimes: dict[Path, int] = {}
        self._known_paths: list[tuple[str, Path, Path]] = []
        self._pending_paths: list[tuple[str, Path, Path]] = []
        self._last_walk_mono: float = 0.0

    def scan(
        self,
        pinned_ids: set[str] | None = None,
        now: float | None = None,
    ) -> list[SessionSnapshot]:
        if not self.root.is_dir():
            return []

        now = time.time() if now is None else now
        pinned_ids = pinned_ids or set()
        candidates: list[tuple[float, int, str, Path, Path]] = []

        if self._known_paths and is_dir_cache_fresh(self._dir_mtimes, self._last_walk_mono):
            for conv_id, conv_dir, log_path in self._known_paths:
                try:
                    st = os.stat(log_path)
                except OSError:
                    continue
                candidates.append((st.st_mtime, st.st_size, conv_id, conv_dir, log_path))
            if self._pending_paths:
                still_pending: list[tuple[str, Path, Path]] = []
                for conv_id, conv_dir, log_path in self._pending_paths:
                    try:
                        st = os.stat(log_path)
                    except OSError:
                        still_pending.append((conv_id, conv_dir, log_path))
                        continue
                    self._known_paths.append((conv_id, conv_dir, log_path))
                    candidates.append((st.st_mtime, st.st_size, conv_id, conv_dir, log_path))
                self._pending_paths = still_pending
        else:
            known: list[tuple[str, Path, Path]] = []
            pending: list[tuple[str, Path, Path]] = []
            try:
                root_mtime_ns = os.stat(self.root).st_mtime_ns
                with os.scandir(self.root) as it:
                    for entry in it:
                        if not entry.is_dir(follow_symlinks=False):
                            continue
                        conv_id = entry.name
                        conv_dir = Path(entry.path)
                        log_path = conv_dir / ".system_generated" / "logs" / "transcript.jsonl"
                        try:
                            st = os.stat(log_path)
                        except OSError:
                            pending.append((conv_id, conv_dir, log_path))
                            continue
                        known.append((conv_id, conv_dir, log_path))
                        candidates.append((st.st_mtime, st.st_size, conv_id, conv_dir, log_path))
            except OSError:
                return []
            self._known_paths = known
            self._pending_paths = pending
            self._dir_mtimes = {self.root: root_mtime_ns}
            self._last_walk_mono = time.monotonic()

        candidates.sort(key=lambda x: x[0], reverse=True)
        selected: list[tuple[float, int, str, Path, Path]] = []
        seen: set[str] = set()
        for item in candidates[: self.max_scan]:
            selected.append(item)
            seen.add(item[2])
        for item in candidates[self.max_scan :]:
            sid = f"antigravity:{item[2]}"
            if sid in pinned_ids or item[2] in pinned_ids:
                if item[2] not in seen:
                    selected.append(item)
                    seen.add(item[2])

        results: list[SessionSnapshot] = []
        for mtime, size, conv_id, conv_dir, log_path in selected:
            sid = f"antigravity:{conv_id}"
            cached = self._cache.get(sid)
            if cached and cached[0] == mtime and cached[1] == size:
                snap = self._refresh_time_status(cached[2], now)
            else:
                snap = self._parse_session(sid, conv_id, conv_dir, log_path, mtime, now)
                self._cache[sid] = (mtime, size, snap)
                snap = self._refresh_time_status(snap, now)
            results.append(snap)
        if len(self._cache) > self.max_scan * 2:
            active_sids = {f"antigravity:{item[2]}" for item in selected}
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
        conv_id: str,
        conv_dir: Path,
        log_path: Path,
        mtime: float,
        now: float,
    ) -> SessionSnapshot:
        head_lines, tail_lines = read_head_and_tail_lines(log_path, head_bytes=20480, tail_bytes=65536)
        head_entries = parse_json_lines(head_lines)
        tail_entries = parse_json_lines(tail_lines)

        has_user_explicit = any(
            e.get("source") == "USER_EXPLICIT" for e in head_entries
        ) or any(e.get("source") == "USER_EXPLICIT" for e in tail_entries)
        is_subagent = not has_user_explicit

        first_user_text = ""
        for e in head_entries:
            if e.get("type") == "USER_INPUT" and e.get("content"):
                candidate = clean_one_line(str(e.get("content", "")), max_len=64)
                if candidate:
                    first_user_text = candidate
                    break

        last_user_text = ""
        last_reply_text = ""
        last_focus = ""
        last_tool = ""
        last_model = ""
        latest_status_raw = ""
        latest_is_tool_call = False
        latest_is_user = False
        latest_asks_user = False

        for e in tail_entries:
            etype = str(e.get("type", ""))
            src = str(e.get("source", ""))
            latest_status_raw = str(e.get("status", ""))
            if e.get("model"):
                last_model = str(e.get("model"))

            if etype == "USER_INPUT" or src == "USER_EXPLICIT":
                txt = clean_one_line(str(e.get("content", "")), max_len=90)
                if txt:
                    last_user_text = txt
                latest_is_user = True
                latest_is_tool_call = False
                latest_asks_user = False
                continue

            if etype == "PLANNER_RESPONSE":
                latest_is_user = False
                tcalls = e.get("tool_calls") or []
                if isinstance(tcalls, list) and tcalls:
                    latest_is_tool_call = True
                    latest_asks_user = False
                    for tc in tcalls:
                        if not isinstance(tc, dict):
                            continue
                        tname = str(tc.get("name", ""))
                        if tname:
                            last_tool = tname
                        if tname == "update_focus":
                            args = _parse_tool_args(tc.get("arguments"))
                            if args.get("focus"):
                                last_focus = clean_one_line(str(args["focus"]), max_len=90)
                        if tname in ASK_TOOLS:
                            latest_asks_user = True
                else:
                    latest_is_tool_call = False
                    latest_asks_user = False

                content = clean_one_line(str(e.get("content", "")), max_len=100)
                if content:
                    last_reply_text = content
            elif etype == "GENERIC" and src == "MODEL":
                content = clean_one_line(str(e.get("content", "")), max_len=100)
                if content:
                    last_reply_text = content

        title = _extract_plan_title(conv_dir) or first_user_text or last_user_text or f"agy-{conv_id[:8]}"
        if len(title) > 56:
            title = title[:53].rstrip() + "..."

        age = max(0.0, now - mtime)
        has_reply = bool(last_reply_text) or latest_asks_user

        if latest_status_raw in ACTIVE_TOOL_STATUSES:
            status = STATUS_RUNNING
        elif age < 45 and (latest_is_user or (latest_is_tool_call and not latest_asks_user)):
            status = STATUS_RUNNING
        elif latest_asks_user or (has_reply and age < 10800):
            status = STATUS_WAITING
        else:
            status = STATUS_IDLE

        if status == STATUS_RUNNING:
            if last_focus:
                progress = last_focus
            elif last_tool:
                progress = f"Running tool: {last_tool}"
            elif last_user_text:
                progress = f"Processing: {last_user_text}"
            else:
                progress = "Processing..."
        elif latest_asks_user:
            progress = last_reply_text or f"Waiting on {last_tool or 'input'}"
        else:
            progress = last_reply_text or last_user_text or "No summary"

        return SessionSnapshot(
            id=sid,
            title=title,
            source="antigravity",
            status=status,
            progress=progress,
            updated_at=mtime,
            workspace_path=None,
            meta={
                "conv_id": conv_id,
                "model": last_model,
                "tool": last_tool,
                "has_reply": has_reply,
                "focus": last_focus,
            },
            is_subagent=is_subagent,
        )
