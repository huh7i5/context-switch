"""CLI entrypoint for ContextSwitch (server + floating HUD or headless/notify)."""

from __future__ import annotations

import argparse
import json
import sys
import threading
import urllib.error
import urllib.request
import webbrowser

from .engine import ContextEngine
from .server import create_server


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
    try:
        with urllib.request.urlopen(req, timeout=3) as resp:
            print(resp.read().decode("utf-8"))
        return 0
    except urllib.error.URLError as exc:
        print(f"ContextSwitch server unreachable on {url}: {exc}", file=sys.stderr)
        return 1


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(
        prog="context-switch",
        description="Real-time multi-context monitor and desktop HUD for AI coding agents.",
    )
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

    args = parser.parse_args(argv)
    if args.command == "notify":
        return _run_notify(args)

    engine = ContextEngine(demo_mode=args.demo)
    engine.start()

    server = create_server(engine, host="127.0.0.1", port=args.port)
    url = f"http://127.0.0.1:{args.port}"
    print(f"ContextSwitch listening on {url} (demo={args.demo})")

    if args.open:
        threading.Timer(0.4, lambda: webbrowser.open(url)).start()

    if args.web_only:
        try:
            server.serve_forever()
        except KeyboardInterrupt:
            pass
        finally:
            server.shutdown()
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
        engine.stop()
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
