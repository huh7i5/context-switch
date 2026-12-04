"""Shared fast file reading helpers for large JSONL transcripts."""

from __future__ import annotations

import json
import os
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
