"""Read-only incremental watcher for Claude Code (~/.claude/projects)."""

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


def default_claude_root() -> Path:
    return Path.home() / ".claude" / "projects"


def _decode_project_folder(encoded: str) -> tuple[str, str | None]:
    """Best-effort decode of Claude Code encoded cwd directory (e.g. D--paper)."""
    if "--" in encoded:
        drive, rest = encoded.split("--", 1)
        if len(drive) == 1 and drive.isalpha():
            candidate = Path(f"{drive}:/{rest.replace('-', '/')}")
            if candidate.exists():
                return candidate.name or str(candidate), str(candidate)
            return rest.replace("-", "/") or encoded, None
    return encoded, None


def _extract_message_text(msg: dict[str, Any]) -> tuple[str, list[str]]:
    content = msg.get("content")
    texts: list[str] = []
    tools: list[str] = []
    if isinstance(content, str):
        texts.append(content)
    elif isinstance(content, list):
        for block in content:
            if not isinstance(block, dict):
                continue
            btype = block.get("type")
            if btype == "text" and block.get("text"):
                texts.append(str(block["text"]))
            elif btype == "tool_use" and block.get("name"):
                tools.append(str(block["name"]))
    return clean_one_line(" ".join(texts), max_len=100), tools


class ClaudeCodeWatcher:
    """Scans ~/.claude/projects/**/*.jsonl using (mtime, size) cache."""

    def __init__(self, root: Path | str | None = None, max_scan: int = 25) -> None:
        self.root = Path(root) if root else default_claude_root()
        self.max_scan = max_scan
        self._cache: dict[str, tuple[float, int, SessionSnapshot]] = {}
        self._dir_mtimes: dict[Path, int] = {}
        self._known_files: list[tuple[str, Path]] = []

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
        candidates: list[tuple[float, int, str, Path]] = []

        if self._dirs_unchanged():
            for proj_dir, fpath in self._known_files:
                try:
                    st = os.stat(fpath)
                except OSError:
                    continue
                candidates.append((st.st_mtime, st.st_size, proj_dir, fpath))
        else:
            dir_mtimes: dict[Path, int] = {}
            known: list[tuple[str, Path]] = []
            try:
                for dirpath, _, filenames in os.walk(self.root):
                    dp = Path(dirpath)
                    try:
                        dir_mtimes[dp] = os.stat(dp).st_mtime_ns
                    except OSError:
                        pass
                    proj_dir = dp.name
                    for fn in filenames:
                        if not fn.endswith(".jsonl"):
                            continue
                        fpath = dp / fn
                        try:
                            st = os.stat(fpath)
                        except OSError:
                            continue
                        known.append((proj_dir, fpath))
                        candidates.append((st.st_mtime, st.st_size, proj_dir, fpath))
            except OSError:
                return []
            self._dir_mtimes = dir_mtimes
            self._known_files = known

        candidates.sort(key=lambda x: x[0], reverse=True)
        selected: list[tuple[float, int, str, Path]] = []
        seen: set[str] = set()
        for item in candidates[: self.max_scan]:
            sid = f"claude:{item[3].stem}"
            selected.append(item)
            seen.add(sid)
        for item in candidates[self.max_scan :]:
            sid = f"claude:{item[3].stem}"
            if sid in pinned_ids and sid not in seen:
                selected.append(item)
                seen.add(sid)

        results: list[SessionSnapshot] = []
        for mtime, size, proj_dir, fpath in selected:
            sid = f"claude:{fpath.stem}"
            cached = self._cache.get(sid)
            if cached and cached[0] == mtime and cached[1] == size:
                snap = self._refresh_time_status(cached[2], now)
            else:
                snap = self._parse_session(sid, proj_dir, fpath, mtime, now)
                self._cache[sid] = (mtime, size, snap)
                snap = self._refresh_time_status(snap, now)
            results.append(snap)
        if len(self._cache) > self.max_scan * 2:
            active_sids = {f"claude:{item[3].stem}" for item in selected}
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
        proj_dir: str,
        fpath: Path,
        mtime: float,
        now: float,
    ) -> SessionSnapshot:
        head_lines, tail_lines = read_head_and_tail_lines(fpath)
        head_entries = parse_json_lines(head_lines)
        tail_entries = parse_json_lines(tail_lines)

        proj_name, workspace_path = _decode_project_folder(proj_dir)
        custom_title = ""
        first_user = ""
        last_user = ""
        last_reply = ""
        last_stop_reason = ""
        last_tools: list[str] = []
        last_role = ""
        cost_usd: float | None = None
        cwd_seen = ""

        for e in head_entries + tail_entries:
            if e.get("customTitle"):
                custom_title = clean_one_line(str(e["customTitle"]), max_len=56)
            if e.get("cwd"):
                cwd_seen = str(e["cwd"])
            if e.get("type") == "cost-state" and e.get("totalCostUSD") is not None:
                try:
                    cost_usd = round(float(e["totalCostUSD"]), 3)
                except (TypeError, ValueError):
                    pass

            etype = e.get("type")
            msg = e.get("message")
            if not isinstance(msg, dict):
                continue
            role = str(msg.get("role") or etype or "")
            txt, tools = _extract_message_text(msg)
            if role == "user":
                if txt and not first_user:
                    first_user = txt
                if txt:
                    last_user = txt
                last_role = "user"
            elif role == "assistant":
                last_role = "assistant"
                last_stop_reason = str(msg.get("stop_reason") or "")
                if tools:
                    last_tools = tools
                if txt:
                    last_reply = txt

        if cwd_seen:
            p = Path(cwd_seen)
            proj_name = p.name or cwd_seen
            if p.is_dir():
                workspace_path = str(p)

        title = custom_title or proj_name or first_user or f"claude-{fpath.stem[:8]}"
        if len(title) > 56:
            title = title[:53].rstrip() + "..."

        age = max(0.0, now - mtime)
        has_reply = bool(last_reply)

        if age < 60 and (last_role == "user" or last_stop_reason == "tool_use"):
            status = STATUS_RUNNING
        elif last_role == "assistant" and last_stop_reason in ("end_turn", "stop_sequence") and age < 10800:
            status = STATUS_WAITING
        elif has_reply and age < 10800:
            status = STATUS_WAITING
        else:
            status = STATUS_IDLE

        if status == STATUS_RUNNING:
            if last_tools:
                progress = f"Running tool: {', '.join(last_tools[:2])}"
            elif last_user:
                progress = f"Processing: {last_user}"
            else:
                progress = "Processing..."
        else:
            progress = last_reply or last_user or "Idle"

        meta: dict[str, Any] = {"has_reply": has_reply, "project": proj_name}
        if cost_usd is not None:
            meta["cost_usd"] = cost_usd
        if last_tools:
            meta["tool"] = last_tools[-1]

        return SessionSnapshot(
            id=sid,
            title=title,
            source="claude",
            status=status,
            progress=progress,
            updated_at=mtime,
            workspace_path=workspace_path,
            meta=meta,
            is_subagent=False,
        )
