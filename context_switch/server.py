"""Zero-dependency HTTP + Server-Sent Events (SSE) local cockpit server."""

from __future__ import annotations

import json
import os
import platform
import queue
import socketserver
import subprocess
import sys
from http import HTTPStatus
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from typing import Any
from urllib.parse import unquote, urlparse

from .engine import ContextEngine

def _resolve_web_dir() -> Path:
    local_dir = Path(__file__).resolve().parent / "web"
    if local_dir.is_dir():
        return local_dir
    meipass = getattr(sys, "_MEIPASS", None)
    if meipass:
        frozen_dir = Path(meipass) / "context_switch" / "web"
        if frozen_dir.is_dir():
            return frozen_dir
    return local_dir


WEB_DIR = _resolve_web_dir()

CONTENT_TYPES = {
    ".html": "text/html; charset=utf-8",
    ".css": "text/css; charset=utf-8",
    ".js": "application/javascript; charset=utf-8",
    ".json": "application/json; charset=utf-8",
}


def _open_local_folder(path_str: str) -> bool:
    p = Path(path_str)
    if not p.is_dir():
        return False
    system = platform.system()
    try:
        if system == "Windows":
            os.startfile(str(p))  # type: ignore[attr-defined]
        elif system == "Darwin":
            subprocess.Popen(["open", str(p)])
        else:
            subprocess.Popen(["xdg-open", str(p)])
        return True
    except OSError:
        return False


def create_server(engine: ContextEngine, host: str = "127.0.0.1", port: int = 4789) -> ThreadingHTTPServer:
    """Create a local-only HTTP + SSE server bound strictly to 127.0.0.1."""

    class Handler(BaseHTTPRequestHandler):
        protocol_version = "HTTP/1.1"

        def address_string(self) -> str:
            return str(self.client_address[0])

        def log_message(self, format: str, *args: Any) -> None:
            return

        def _send_json(self, code: int, payload: Any) -> None:
            raw = json.dumps(payload, ensure_ascii=False).encode("utf-8")
            self.send_response(code)
            self.send_header("Content-Type", "application/json; charset=utf-8")
            self.send_header("Content-Length", str(len(raw)))
            self.send_header("Cache-Control", "no-store")
            self.end_headers()
            self.wfile.write(raw)

        def _read_json(self) -> dict[str, Any]:
            length = int(self.headers.get("Content-Length", "0") or 0)
            if length <= 0:
                return {}
            raw = self.rfile.read(min(length, 1024 * 1024))
            try:
                parsed = json.loads(raw.decode("utf-8"))
                return parsed if isinstance(parsed, dict) else {}
            except (UnicodeDecodeError, json.JSONDecodeError):
                return {}

        def _serve_static(self, rel_path: str) -> None:
            target = (WEB_DIR / rel_path).resolve()
            if not str(target).startswith(str(WEB_DIR.resolve())) or not target.is_file():
                self._send_json(HTTPStatus.NOT_FOUND, {"error": "Not found"})
                return
            data = target.read_bytes()
            ctype = CONTENT_TYPES.get(target.suffix, "application/octet-stream")
            self.send_response(HTTPStatus.OK)
            self.send_header("Content-Type", ctype)
            self.send_header("Content-Length", str(len(data)))
            self.send_header("Cache-Control", "no-store")
            self.end_headers()
            self.wfile.write(data)

        def do_GET(self) -> None:
            parsed = urlparse(self.path)
            path = parsed.path

            if path == "/" or path == "/index.html":
                self._serve_static("index.html")
                return
            if path in ("/style.css", "/app.js"):
                self._serve_static(path.lstrip("/"))
                return
            if path == "/api/health":
                self._send_json(HTTPStatus.OK, {"ok": True, "has_hud": engine.has_hud()})
                return
            if path == "/api/sessions":
                self._send_json(HTTPStatus.OK, engine.get_snapshot())
                return
            if path == "/api/stream":
                self._handle_sse()
                return

            self._send_json(HTTPStatus.NOT_FOUND, {"error": "Not found"})

        def do_POST(self) -> None:
            parsed = urlparse(self.path)
            path = parsed.path
            body = self._read_json()

            if path == "/api/events":
                snap = engine.ingest_webhook(body)
                self._send_json(HTTPStatus.OK, {"ok": True, "counts": snap["counts"]})
                return

            if path == "/api/refresh":
                snap = engine.poll_once()
                self._send_json(HTTPStatus.OK, snap)
                return

            if path == "/api/ack-all":
                snap = engine.get_snapshot()
                pairs = [
                    (s["id"], float(s["updated_at"]))
                    for s in snap["sessions"]
                    if s["status"] == "waiting" and not s["hidden"]
                ]
                engine.store.ack_many(pairs)
                updated = engine.poll_once(allow_alerts=False)
                self._send_json(HTTPStatus.OK, updated)
                return

            if path == "/api/repos":
                repo_path = str(body.get("path") or "").strip()
                action = str(body.get("action") or "add")
                if not repo_path:
                    self._send_json(HTTPStatus.BAD_REQUEST, {"error": "Missing path"})
                    return
                if action == "remove":
                    repos = engine.store.remove_repo(repo_path)
                else:
                    if not Path(repo_path).expanduser().is_dir():
                        self._send_json(HTTPStatus.BAD_REQUEST, {"error": "Directory does not exist"})
                        return
                    repos = engine.store.add_repo(repo_path)
                snap = engine.poll_once(allow_alerts=False)
                self._send_json(HTTPStatus.OK, {"watched_repos": repos, "snapshot": snap})
                return

            if path == "/api/settings":
                settings = engine.store.update_settings(body)
                snap = engine.poll_once(allow_alerts=False)
                self._send_json(HTTPStatus.OK, {"settings": settings, "snapshot": snap})
                return

            if path == "/api/hud/show":
                woken = engine.request_hud_show()
                if not woken:
                    self._send_json(HTTPStatus.NOT_FOUND, {"ok": False, "woken": False, "error": "No active desktop HUD"})
                    return
                self._send_json(HTTPStatus.OK, {"ok": True, "woken": True})
                return

            if path.startswith("/api/sessions/"):
                rest = path[len("/api/sessions/") :]
                if "/" not in rest:
                    self._send_json(HTTPStatus.NOT_FOUND, {"error": "Invalid session action"})
                    return
                raw_sid, action = rest.rsplit("/", 1)
                sid = unquote(raw_sid)
                self._handle_session_action(sid, action, body)
                return

            self._send_json(HTTPStatus.NOT_FOUND, {"error": "Not found"})

        def _handle_session_action(self, sid: str, action: str, body: dict[str, Any]) -> None:
            if action == "ack":
                snap = engine.get_snapshot()
                target = next((s for s in snap["sessions"] if s["id"] == sid), None)
                ts = float(body.get("timestamp") or (target["updated_at"] if target else 0.0))
                engine.store.ack(sid, ts)
                updated = engine.poll_once(allow_alerts=False)
                self._send_json(HTTPStatus.OK, updated)
                return

            if action == "pin":
                pinned = body.get("pinned")
                res = engine.store.toggle_pin(sid, pinned if isinstance(pinned, bool) else None)
                updated = engine.poll_once(allow_alerts=False)
                self._send_json(HTTPStatus.OK, {"pinned": res, "snapshot": updated})
                return

            if action == "hide":
                hidden = body.get("hidden")
                res = engine.store.toggle_hide(sid, hidden if isinstance(hidden, bool) else None)
                updated = engine.poll_once(allow_alerts=False)
                self._send_json(HTTPStatus.OK, {"hidden": res, "snapshot": updated})
                return

            if action == "note":
                note = engine.store.set_note(sid, str(body.get("note") or ""))
                updated = engine.poll_once(allow_alerts=False)
                self._send_json(HTTPStatus.OK, {"note": note, "snapshot": updated})
                return

            if action == "rename":
                title = engine.store.set_custom_title(sid, str(body.get("title") or ""))
                updated = engine.poll_once(allow_alerts=False)
                self._send_json(HTTPStatus.OK, {"title": title, "snapshot": updated})
                return

            if action == "handoff":
                txt = engine.build_handoff_text(sid)
                if txt is None:
                    self._send_json(HTTPStatus.NOT_FOUND, {"error": "Session not found"})
                    return
                self._send_json(HTTPStatus.OK, {"handoff": txt})
                return

            if action == "open":
                snap = engine.get_snapshot()
                target = next((s for s in snap["sessions"] if s["id"] == sid), None)
                wp = target.get("workspace_path") if target else None
                if not wp or not _open_local_folder(str(wp)):
                    self._send_json(HTTPStatus.BAD_REQUEST, {"error": "No valid local workspace folder"})
                    return
                self._send_json(HTTPStatus.OK, {"ok": True})
                return

            self._send_json(HTTPStatus.NOT_FOUND, {"error": "Unknown action"})

        def _handle_sse(self) -> None:
            self.send_response(HTTPStatus.OK)
            self.send_header("Content-Type", "text/event-stream; charset=utf-8")
            self.send_header("Cache-Control", "no-cache")
            self.send_header("Connection", "keep-alive")
            self.end_headers()

            q = engine.subscribe()
            try:
                init_payload = json.dumps(engine.get_snapshot(), ensure_ascii=False)
                self.wfile.write(f"event: snapshot\ndata: {init_payload}\n\n".encode("utf-8"))
                self.wfile.flush()

                while True:
                    try:
                        msg = q.get(timeout=15.0)
                        ev = msg["event"]
                        data = json.dumps(msg["data"], ensure_ascii=False)
                        self.wfile.write(f"event: {ev}\ndata: {data}\n\n".encode("utf-8"))
                        self.wfile.flush()
                    except queue.Empty:
                        self.wfile.write(b": keepalive\n\n")
                        self.wfile.flush()
            except (BrokenPipeError, ConnectionResetError, ConnectionAbortedError, OSError):
                pass
            finally:
                engine.unsubscribe(q)

    class ReusableServer(ThreadingHTTPServer):
        allow_reuse_address = True
        daemon_threads = True

        def server_bind(self) -> None:
            # Skip HTTPServer's socket.getfqdn(host), which can block ~30s on macOS runners.
            socketserver.TCPServer.server_bind(self)
            server_host, server_port = self.server_address[:2]
            self.server_name = str(server_host or host or "127.0.0.1")
            self.server_port = server_port

    return ReusableServer((host, port), Handler)
