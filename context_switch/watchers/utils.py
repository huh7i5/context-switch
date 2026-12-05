"""Shared fast file reading helpers for large JSONL transcripts."""

from __future__ import annotations

import json
import os
import time
from pathlib import Path
from typing import Any


def read_head_and_tail_lines(
    path: Path,
    head_bytes: int = 16384,
    tail_bytes: int = 65536,
) -> tuple[list[str], list[str]]:
    """Read head and tail lines of a UTF-8 file without loading whole multi-MB logs."""
    try:
        size = os.path.getsize(path)
    except OSError:
        return [], []

    if size == 0:
        return [], []

    try:
        with open(path, "rb") as fh:
            if size <= head_bytes + tail_bytes:
                raw = fh.read().decode("utf-8", errors="replace")
                lines = [ln for ln in raw.splitlines() if ln.strip()]
                return lines, lines

            head_raw = fh.read(head_bytes).decode("utf-8", errors="replace")
            head_lines = head_raw.splitlines()
            if len(head_lines) > 1:
                head_lines = head_lines[:-1]

            fh.seek(max(0, size - tail_bytes))
            tail_raw = fh.read().decode("utf-8", errors="replace")
            tail_lines = tail_raw.splitlines()
            if len(tail_lines) > 1:
                tail_lines = tail_lines[1:]

            return (
                [ln for ln in head_lines if ln.strip()],
                [ln for ln in tail_lines if ln.strip()],
            )
    except OSError:
        return [], []


def parse_json_lines(lines: list[str]) -> list[dict[str, Any]]:
    """Parse JSONL lines safely, skipping malformed or partial entries."""
    out: list[dict[str, Any]] = []
    for ln in lines:
        try:
            obj = json.loads(ln)
            if isinstance(obj, dict):
                out.append(obj)
        except json.JSONDecodeError:
            continue
    return out


def is_dir_cache_fresh(
    dir_mtimes: dict[Path, int],
    last_walk_mono: float,
    ttl_seconds: float = 10.0,
    hot_seconds: float = 5.0,
    wall_now: float | None = None,
) -> bool:
    """Return True when cached directory mtimes match and no hot or expired dir needs a rewalk."""
    if not dir_mtimes:
        return False
    if (time.monotonic() - last_walk_mono) >= ttl_seconds:
        return False
    current_wall = time.time() if wall_now is None else wall_now
    for directory, prev_ns in dir_mtimes.items():
        # Do not skip recently modified directories so same-tick file writes are never missed.
        if abs(current_wall - (prev_ns / 1_000_000_000.0)) < hot_seconds:
            return False
        try:
            if os.stat(directory).st_mtime_ns != prev_ns:
                return False
        except OSError:
            return False
    return True
