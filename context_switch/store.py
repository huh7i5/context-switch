"""Thread-safe local JSON state store (~/.context-switch/state.json)."""

from __future__ import annotations

import copy
import json
import os
import threading
from pathlib import Path
from typing import Any

DEFAULT_SETTINGS: dict[str, Any] = {
    "sound": True,
    "toast": True,
    "stale_minutes": 15,
    "show_subagents": False,
    "poll_seconds": 2.0,
    "opacity": 100,
    "language": "en",
}


def _normalize_language(raw: Any) -> str:
    norm = str(raw or "").strip().lower().replace("_", "-")
    if norm == "zh" or norm.startswith("zh-cn") or norm.startswith("zh-hans"):
        return "zh-CN"
    return "en"


def _clamp_settings_inplace(s: dict[str, Any]) -> None:
    try:
        s["stale_minutes"] = max(1, min(240, int(s.get("stale_minutes", 15))))
    except (TypeError, ValueError):
        s["stale_minutes"] = 15
    try:
        s["poll_seconds"] = max(1.0, min(30.0, float(s.get("poll_seconds", 2.0))))
    except (TypeError, ValueError):
        s["poll_seconds"] = 2.0
    try:
        s["opacity"] = max(45, min(100, int(s.get("opacity", 100))))
    except (TypeError, ValueError):
        s["opacity"] = 100
    s["language"] = _normalize_language(s.get("language", "en"))

DEFAULT_HUD: dict[str, Any] = {
    "expanded": False,
    "theme": "light",
    "x": None,
    "y": None,
}


def default_state_path() -> Path:
    return Path.home() / ".context-switch" / "state.json"


class StateStore:
    """Persists pins, inline notes, ack timestamps, custom titles, and settings."""

    def __init__(self, path: Path | str | None = None) -> None:
        self.path = Path(path) if path else default_state_path()
        self._lock = threading.Lock()
        self._data = self._load()

    def _empty(self) -> dict[str, Any]:
        return {
            "pinned": [],
            "hidden": [],
            "acked_at": {},
            "notes": {},
            "custom_titles": {},
            "watched_repos": [],
            "settings": dict(DEFAULT_SETTINGS),
            "hud": dict(DEFAULT_HUD),
        }

    def _load(self) -> dict[str, Any]:
        base = self._empty()
        if not self.path.exists():
            return base
        try:
            raw = json.loads(self.path.read_text(encoding="utf-8"))
        except (OSError, json.JSONDecodeError):
            return base
        if not isinstance(raw, dict):
            return base
        for key in ("pinned", "hidden", "watched_repos"):
            if isinstance(raw.get(key), list):
                base[key] = [str(x) for x in raw[key]]
        for key in ("acked_at", "notes", "custom_titles"):
            if isinstance(raw.get(key), dict):
                base[key] = dict(raw[key])
        if isinstance(raw.get("settings"), dict):
            base["settings"].update(raw["settings"])
        _clamp_settings_inplace(base["settings"])
        if isinstance(raw.get("hud"), dict):
            hud_in = raw["hud"]
            if "expanded" in hud_in:
                base["hud"]["expanded"] = bool(hud_in["expanded"])
            if hud_in.get("theme") in ("dark", "light"):
                base["hud"]["theme"] = str(hud_in["theme"])
            for axis in ("x", "y"):
                val = hud_in.get(axis)
                if isinstance(val, int) and not isinstance(val, bool):
                    base["hud"][axis] = val
        return base

    def _save_locked(self) -> None:
        self.path.parent.mkdir(parents=True, exist_ok=True)
        tmp = self.path.with_suffix(".json.tmp")
        tmp.write_text(json.dumps(self._data, ensure_ascii=False, indent=2), encoding="utf-8")
        os.replace(tmp, self.path)

    def snapshot(self) -> dict[str, Any]:
        with self._lock:
            return copy.deepcopy(self._data)

    def toggle_pin(self, session_id: str, pinned: bool | None = None) -> bool:
        with self._lock:
            items: list[str] = self._data["pinned"]
            currently = session_id in items
            target = (not currently) if pinned is None else bool(pinned)
            if target and not currently:
                items.append(session_id)
            elif not target and currently:
                items.remove(session_id)
            self._save_locked()
            return target

    def toggle_hide(self, session_id: str, hidden: bool | None = None) -> bool:
        with self._lock:
            items: list[str] = self._data["hidden"]
            currently = session_id in items
            target = (not currently) if hidden is None else bool(hidden)
            if target and not currently:
                items.append(session_id)
            elif not target and currently:
                items.remove(session_id)
            self._save_locked()
            return target

    def ack(self, session_id: str, timestamp: float) -> None:
        with self._lock:
            prev = float(self._data["acked_at"].get(session_id, 0.0))
            self._data["acked_at"][session_id] = max(prev, float(timestamp))
            self._save_locked()

    def ack_many(self, pairs: list[tuple[str, float]]) -> None:
        if not pairs:
            return
        with self._lock:
            for sid, ts in pairs:
                prev = float(self._data["acked_at"].get(sid, 0.0))
                self._data["acked_at"][sid] = max(prev, float(ts))
            self._save_locked()

    def set_note(self, session_id: str, note: str) -> str:
        clean = " ".join(note.strip().splitlines())[:160]
        with self._lock:
            if clean:
                self._data["notes"][session_id] = clean
            else:
                self._data["notes"].pop(session_id, None)
            self._save_locked()
            return clean

    def set_custom_title(self, session_id: str, title: str) -> str:
        clean = " ".join(title.strip().splitlines())[:80]
        with self._lock:
            if clean:
                self._data["custom_titles"][session_id] = clean
            else:
                self._data["custom_titles"].pop(session_id, None)
            self._save_locked()
            return clean

    def add_repo(self, repo_path: str) -> list[str]:
        norm = str(Path(repo_path).expanduser().resolve())
        with self._lock:
            repos: list[str] = self._data["watched_repos"]
            if norm not in repos:
                repos.append(norm)
                self._save_locked()
            return list(repos)

    def remove_repo(self, repo_path: str) -> list[str]:
        norm = str(Path(repo_path).expanduser().resolve())
        with self._lock:
            repos: list[str] = self._data["watched_repos"]
            self._data["watched_repos"] = [r for r in repos if r != repo_path and r != norm]
            self._save_locked()
            return list(self._data["watched_repos"])

    def update_settings(self, patch: dict[str, Any]) -> dict[str, Any]:
        with self._lock:
            s = self._data["settings"]
            if "sound" in patch:
                s["sound"] = bool(patch["sound"])
            if "toast" in patch:
                s["toast"] = bool(patch["toast"])
            if "show_subagents" in patch:
                s["show_subagents"] = bool(patch["show_subagents"])
            if "stale_minutes" in patch:
                try:
                    s["stale_minutes"] = max(1, min(240, int(patch["stale_minutes"])))
                except (TypeError, ValueError):
                    pass
            if "poll_seconds" in patch:
                try:
                    s["poll_seconds"] = max(1.0, min(30.0, float(patch["poll_seconds"])))
                except (TypeError, ValueError):
                    pass
            if "opacity" in patch:
                try:
                    s["opacity"] = max(45, min(100, int(patch["opacity"])))
                except (TypeError, ValueError):
                    pass
            if "language" in patch:
                s["language"] = _normalize_language(patch["language"])
            self._save_locked()
            return dict(s)

    def update_hud(self, patch: dict[str, Any]) -> dict[str, Any]:
        with self._lock:
            hud = self._data.setdefault("hud", dict(DEFAULT_HUD))
            if "expanded" in patch:
                hud["expanded"] = bool(patch["expanded"])
            if patch.get("theme") in ("dark", "light"):
                hud["theme"] = str(patch["theme"])
            for axis in ("x", "y"):
                if axis in patch:
                    val = patch[axis]
                    if val is None:
                        hud[axis] = None
                    elif isinstance(val, int) and not isinstance(val, bool):
                        hud[axis] = val
            self._save_locked()
            return dict(hud)
