"""CLI entrypoint for ContextSwitch (server + floating HUD or headless/notify)."""

from __future__ import annotations

import argparse
import json
import os
import sys
import threading
import urllib.error
import urllib.request
import webbrowser
from pathlib import Path

from . import __version__
from .engine import ContextEngine
from .server import create_server


def _ensure_stdio(log_path: Path | None = None) -> None:
    """Redirect None stdout/stderr streams under windowed frozen executables."""
    if sys.stdout is not None and sys.stderr is not None:
        return
    stream = None
    target = log_path or (Path.home() / ".context-switch" / "context-switch.log")
    try:
        target.parent.mkdir(parents=True, exist_ok=True)
        stream = open(target, "a", encoding="utf-8", buffering=1)
    except OSError:
        try:
            stream = open(os.devnull, "w", encoding="utf-8")
        except OSError:
            stream = None
    if stream is not None:
        if sys.stdout is None:
            sys.stdout = stream
        if sys.stderr is None:
            sys.stderr = stream


def _is_context_switch_running(port: int, timeout: float = 0.8) -> bool:
    """Probe localhost without system proxy to detect an existing ContextSwitch server."""
    if port <= 0:
        return False
    url = f"http://127.0.0.1:{port}/api/health"
    opener = urllib.request.build_opener(urllib.request.ProxyHandler({}))
    try:
        with opener.open(url, timeout=timeout) as resp:
            if resp.status != 200:
                return False
            data = json.loads(resp.read().decode("utf-8"))
            return bool(isinstance(data, dict) and data.get("ok"))
    except Exception:
        return False


def _show_port_error(port: int, exc: OSError) -> None:
    msg = f"ContextSwitch could not bind 127.0.0.1:{port} ({exc}). Use --port to pick another port."
    print(msg, file=sys.stderr)
    if getattr(sys, "frozen", False):
        try:
            import tkinter as tk
            from tkinter import messagebox

            root = tk.Tk()
            root.withdraw()
            messagebox.showerror("ContextSwitch", msg)
            root.destroy()
        except Exception:
            pass


def _run_notify(args: argparse.Namespace) -> int:
    url = f"http://127.0.0.1:{args.port}/api/events"
    payload = {
        "id": args.id,
        "title": args.title or args.id,
        "source": args.source,
        "status": args.status,
        "progress": args.progress,
        "workspace_path": args.workspace,
    }
    data = json.dumps(payload, ensure_ascii=False).encode("utf-8")
    req = urllib.request.Request(
        url,
        data=data,
        headers={"Content-Type": "application/json"},
        method="POST",
    )
    opener = urllib.request.build_opener(urllib.request.ProxyHandler({}))
    try:
        with opener.open(req, timeout=3) as resp:
            print(resp.read().decode("utf-8"))
        return 0
    except urllib.error.URLError as exc:
        print(f"ContextSwitch server unreachable on {url}: {exc}", file=sys.stderr)
        return 1


def main(argv: list[str] | None = None) -> int:
    _ensure_stdio()
    parser = argparse.ArgumentParser(
        prog="context-switch",
        description="Real-time multi-context monitor and desktop HUD for AI coding agents.",
    )
    parser.add_argument("--version", action="version", version=f"%(prog)s {__version__}")
    subparsers = parser.add_subparsers(dest="command")

    notify_p = subparsers.add_parser("notify", help="Push a session event to running ContextSwitch")
    notify_p.add_argument("--id", required=True, help="Unique session/task ID")
    notify_p.add_argument("--title", default="", help="Display title")
    notify_p.add_argument("--source", default="webhook", help="Source label")
    notify_p.add_argument("--status", default="waiting", choices=["running", "waiting", "idle", "error"])
    notify_p.add_argument("--progress", default="", help="Short 1-line progress summary")
    notify_p.add_argument("--workspace", default="", help="Optional local folder path")
    notify_p.add_argument("--port", type=int, default=4789, help="Server port (default: 4789)")

    parser.add_argument("--port", type=int, default=4789, help="Local HTTP port (default: 4789)")
    parser.add_argument("--web-only", action="store_true", help="Run without desktop floating HUD")
    parser.add_argument("--demo", action="store_true", help="Use sanitized mock sessions for demo")
    parser.add_argument("--open", action="store_true", help="Open web dashboard in browser on start")
    parser.add_argument("--no-open", action="store_true", help="Do not open web dashboard automatically")

    args = parser.parse_args(argv)
    if args.command == "notify":
        return _run_notify(args)

    should_open = (args.open or getattr(sys, "frozen", False)) and not args.no_open

    if _is_context_switch_running(args.port):
        url = f"http://127.0.0.1:{args.port}"
        print(f"ContextSwitch already running on {url}")
        if should_open:
            webbrowser.open(url)
        return 0

    engine = ContextEngine(demo_mode=args.demo)
    try:
        server = create_server(engine, host="127.0.0.1", port=args.port)
    except OSError as exc:
        _show_port_error(args.port, exc)
        return 1

    engine.start()
    actual_port = int(server.server_address[1])
    url = f"http://127.0.0.1:{actual_port}"
    print(f"ContextSwitch listening on {url} (demo={args.demo})")

    if should_open:
        threading.Timer(0.4, lambda: webbrowser.open(url)).start()

    if args.web_only:
        try:
            server.serve_forever()
        except KeyboardInterrupt:
            pass
        finally:
            server.shutdown()
            server.server_close()
            engine.stop()
        return 0

    srv_thread = threading.Thread(target=server.serve_forever, name="ContextHTTPServer", daemon=True)
    srv_thread.start()

    try:
        from .hud import FloatingHud

        hud = FloatingHud(engine, url=url)
        hud.run()
    except KeyboardInterrupt:
        pass
    finally:
        server.shutdown()
        server.server_close()
        engine.stop()
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
