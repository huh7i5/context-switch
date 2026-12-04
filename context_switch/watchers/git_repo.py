"""Read-only watcher for user-registered local Git repositories."""

from __future__ import annotations

import hashlib
import subprocess
import time
from pathlib import Path

from ..models import STATUS_IDLE, SessionSnapshot, clean_one_line

_CREATE_NO_WINDOW = getattr(subprocess, "CREATE_NO_WINDOW", 0)


def _run_git(repo: Path, args: list[str]) -> str | None:
    try:
        proc = subprocess.run(
            ["git", "-C", str(repo), *args],
            capture_output=True,
            text=True,
            encoding="utf-8",
            errors="replace",
            timeout=3,
            creationflags=_CREATE_NO_WINDOW,
        )
        if proc.returncode != 0:
            return None
        return proc.stdout
    except (OSError, subprocess.SubprocessError):
        return None


class GitRepoWatcher:
    """Monitors watched local Git repositories with a 10-second refresh throttle."""

    def __init__(self, refresh_seconds: float = 10.0) -> None:
        self.refresh_seconds = refresh_seconds
        self._cache: dict[str, tuple[float, SessionSnapshot]] = {}

    def scan(self, repo_paths: list[str], now: float | None = None) -> list[SessionSnapshot]:
        now = time.time() if now is None else now
        out: list[SessionSnapshot] = []
        for raw in repo_paths:
            repo = Path(raw)
            if not repo.is_dir():
                continue
            digest = hashlib.sha1(str(repo).encode("utf-8")).hexdigest()[:10]
            sid = f"git:{digest}"
            cached = self._cache.get(sid)
            if cached and (now - cached[0]) < self.refresh_seconds:
                out.append(cached[1])
                continue
            snap = self._inspect_repo(sid, repo, now)
            self._cache[sid] = (now, snap)
            out.append(snap)
        return out

    def _inspect_repo(self, sid: str, repo: Path, now: float) -> SessionSnapshot:
        status_out = _run_git(repo, ["status", "--porcelain", "-b"])
        if status_out is None:
            return SessionSnapshot(
                id=sid,
                title=repo.name or str(repo),
                source="git",
                status=STATUS_IDLE,
                progress="Not a git repository",
                updated_at=now,
                workspace_path=str(repo),
                meta={"dirty_count": 0},
            )

        lines = status_out.splitlines()
        branch = "HEAD"
        if lines and lines[0].startswith("## "):
            header = lines[0][3:]
            branch = header.split("...")[0].strip()
            dirty_lines = lines[1:]
        else:
            dirty_lines = lines
        dirty_count = len([ln for ln in dirty_lines if ln.strip()])

        log_out = _run_git(repo, ["log", "-1", "--format=%ct|%s"])
        commit_ts = now
        commit_msg = "No commits"
        if log_out and "|" in log_out:
            ts_str, msg = log_out.strip().split("|", 1)
            try:
                commit_ts = float(ts_str)
            except ValueError:
                commit_ts = now
            commit_msg = clean_one_line(msg, max_len=65) or "Commit"

        dirty_label = f"{dirty_count} modified" if dirty_count > 0 else "clean"
        progress = f"{branch} | {dirty_label} | {commit_msg}"

        return SessionSnapshot(
            id=sid,
            title=repo.name or str(repo),
            source="git",
            status=STATUS_IDLE,
            progress=progress,
            updated_at=max(commit_ts, now - 86400 * 30) if dirty_count == 0 else now,
            workspace_path=str(repo),
            meta={"branch": branch, "dirty_count": dirty_count},
        )
