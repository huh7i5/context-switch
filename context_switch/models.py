"""Core session models and text sanitization utilities."""

from __future__ import annotations

import re
from dataclasses import dataclass, field
from typing import Any

STATUS_RUNNING = "running"
STATUS_WAITING = "waiting"
STATUS_IDLE = "idle"
STATUS_ERROR = "error"

VALID_STATUSES = {STATUS_RUNNING, STATUS_WAITING, STATUS_IDLE, STATUS_ERROR}

_BOILERPLATE_BLOCKS = re.compile(
    r"<(?:CONTEXT_SUMMARY|SYSTEM_MESSAGE|ADDITIONAL_METADATA|USER_SETTINGS_CHANGE)>.*?"
    r"</(?:CONTEXT_SUMMARY|SYSTEM_MESSAGE|ADDITIONAL_METADATA|USER_SETTINGS_CHANGE)>",
    re.DOTALL | re.IGNORECASE,
)
_XML_TAG_RE = re.compile(r"</?[A-Za-z_][A-Za-z0-9_:-]*[^>]*>")
_MD_LINK_RE = re.compile(r"\[([^\]]+)\]\((?:https?|file)://[^)]+\)")
_FILE_URL_RE = re.compile(r"file:///[^\s<>)\]]+", re.IGNORECASE)
_MD_PREFIX_RE = re.compile(r"^\s*(?:#{1,6}\s+|[-*+]\s+|\d+\.\s+|>\s+)")


def clean_one_line(text: str | None, max_len: int = 100) -> str:
    """Normalize arbitrary agent/markdown text into a single concise line."""
    if not text:
        return ""
    cleaned = _BOILERPLATE_BLOCKS.sub(" ", text)
    cleaned = _MD_LINK_RE.sub(r"\1", cleaned)
    cleaned = _FILE_URL_RE.sub(" ", cleaned)
    cleaned = _XML_TAG_RE.sub(" ", cleaned)
    lines: list[str] = []
    for raw in cleaned.splitlines():
        stripped = _MD_PREFIX_RE.sub("", raw).strip()
        stripped = stripped.replace("`", "").replace("**", "").replace("__", "")
        if stripped:
            lines.append(stripped)
            if sum(len(x) for x in lines) > max_len * 2:
                break
    joined = " ".join(lines)
    joined = re.sub(r"\s+", " ", joined).strip()
    if len(joined) > max_len:
        return joined[: max(1, max_len - 3)].rstrip() + "..."
    return joined


@dataclass
class SessionSnapshot:
    """Normalized state of a single monitored context or workspace."""

    id: str
    title: str
    source: str  # antigravity | claude | codex | git | webhook
    status: str = STATUS_IDLE
    progress: str = ""
    updated_at: float = 0.0
    workspace_path: str | None = None
    meta: dict[str, Any] = field(default_factory=dict)
    is_subagent: bool = False

    def to_dict(self) -> dict[str, Any]:
        return {
            "id": self.id,
            "title": self.title,
            "source": self.source,
            "status": self.status,
            "progress": self.progress,
            "updated_at": self.updated_at,
            "workspace_path": self.workspace_path,
            "meta": self.meta,
            "is_subagent": self.is_subagent,
        }
