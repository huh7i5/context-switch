import io
import json
import re
import struct
import sys
import tempfile
import threading
import time
import unittest
import urllib.request
from pathlib import Path
from unittest import mock

from context_switch import __main__ as cli_main
from context_switch import server as server_mod
from context_switch.engine import ContextEngine
from context_switch.models import STATUS_IDLE, STATUS_RUNNING, STATUS_WAITING
from context_switch.notifier import Notifier
from context_switch.server import create_server
from context_switch.store import StateStore
from context_switch.watchers.antigravity import AntigravityWatcher
from context_switch.watchers.claude_code import ClaudeCodeWatcher
from context_switch.watchers.codex import CodexWatcher

EMOJI_RE = re.compile(r"[\U0001F300-\U0001FAFF\u2600-\u27BF]")


class RecordingNotifier:
    def __init__(self) -> None:
        self.calls: list[tuple[str, str, bool, bool]] = []

    def notify(self, title: str, message: str, sound: bool = True, toast: bool = True) -> None:
        self.calls.append((title, message, sound, toast))


class EngineAndServerTests(unittest.TestCase):
    def _build_empty_engine(self, tmpdir: Path) -> tuple[ContextEngine, RecordingNotifier]:
        store = StateStore(tmpdir / "state.json")
        notifier = RecordingNotifier()
        engine = ContextEngine(
            store=store,
            notifier=notifier,
            antigravity_watcher=AntigravityWatcher(root=tmpdir / "agy_empty"),
            claude_watcher=ClaudeCodeWatcher(root=tmpdir / "claude_empty"),
            codex_watcher=CodexWatcher(root=tmpdir / "codex_empty"),
        )
        return engine, notifier

    def test_transition_ack_and_overdue_logic(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            engine, notifier = self._build_empty_engine(Path(tmp))
            t0 = 10000.0
            engine.poll_once(now=t0, allow_alerts=False)

            # Webhook enters RUNNING (version increments on real change, stays steady on identical poll)
            v0 = engine.get_snapshot_version()
            engine.ingest_webhook(
                {"id": "job1", "title": "Build API", "status": STATUS_RUNNING, "progress": "Compiling"},
                now=t0 + 1,
            )
            v1 = engine.get_snapshot_version()
            self.assertGreater(v1, v0)
            engine.poll_once(now=t0 + 2, allow_alerts=False)
            self.assertEqual(engine.get_snapshot_version(), v1)
            self.assertEqual(len(notifier.calls), 0)

            # Webhook transitions RUNNING -> WAITING: triggers 1 alert
            snap = engine.ingest_webhook(
                {"id": "job1", "title": "Build API", "status": STATUS_WAITING, "progress": "Ready"},
                now=t0 + 10,
            )
            self.assertEqual(len(notifier.calls), 1)
            self.assertEqual(snap["counts"]["waiting"], 1)

            # Acknowledge downgrades waiting -> idle
            engine.store.ack("webhook:job1", t0 + 10)
            snap_acked = engine.poll_once(now=t0 + 11, allow_alerts=False)
            self.assertEqual(snap_acked["counts"]["waiting"], 0)
            self.assertEqual(snap_acked["sessions"][0]["status"], STATUS_IDLE)

            # New waiting event after ack becomes waiting again and triggers overdue after 15m
            engine.ingest_webhook(
                {"id": "job1", "title": "Build API", "status": STATUS_WAITING, "progress": "Second prompt"},
                now=t0 + 20,
            )
            snap_overdue = engine.poll_once(now=t0 + 20 + 16 * 60, allow_alerts=True)
            self.assertTrue(snap_overdue["sessions"][0]["overdue"])
            self.assertEqual(snap_overdue["counts"]["overdue"], 1)

    def test_http_api_and_note_pin_handoff(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            engine, _ = self._build_empty_engine(Path(tmp))
            engine.poll_once(now=time.time(), allow_alerts=False)
            srv = create_server(engine, host="127.0.0.1", port=0)
            port = srv.server_address[1]
            t = threading.Thread(target=srv.serve_forever, daemon=True)
            t.start()

            try:
                base = f"http://127.0.0.1:{port}"
                # Push webhook
                req = urllib.request.Request(
                    f"{base}/api/events",
                    data=json.dumps({"id": "t1", "title": "Task One", "status": "waiting", "progress": "Done"}).encode(),
                    headers={"Content-Type": "application/json"},
                    method="POST",
                )
                with urllib.request.urlopen(req, timeout=3) as r:
                    self.assertEqual(r.status, 200)

                # Set note
                req_note = urllib.request.Request(
                    f"{base}/api/sessions/webhook%3At1/note",
                    data=json.dumps({"note": "Check edge cases next"}).encode(),
                    headers={"Content-Type": "application/json"},
                    method="POST",
                )
                with urllib.request.urlopen(req_note, timeout=3) as r:
                    data = json.loads(r.read().decode())
                    self.assertEqual(data["note"], "Check edge cases next")

                # Handoff summary
                req_ho = urllib.request.Request(
                    f"{base}/api/sessions/webhook%3At1/handoff",
                    data=b"{}",
                    headers={"Content-Type": "application/json"},
                    method="POST",
                )
                with urllib.request.urlopen(req_ho, timeout=3) as r:
                    ho = json.loads(r.read().decode())
                    self.assertIn("Check edge cases next", ho["handoff"])

                # Index HTML renders cleanly
                with urllib.request.urlopen(f"{base}/", timeout=3) as r:
                    html = r.read().decode("utf-8")
                    self.assertIn("ContextSwitch", html)
            finally:
                srv.shutdown()
                srv.server_close()

    def test_demo_ack_persists_across_polls(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            store = StateStore(Path(tmp) / "state.json")
            notifier = RecordingNotifier()
            engine = ContextEngine(store=store, notifier=notifier, demo_mode=True)
            t0 = 10000.0
            snap1 = engine.poll_once(now=t0, allow_alerts=False)
            self.assertEqual(snap1["counts"]["waiting"], 2)

            pairs = [
                (s["id"], float(s["updated_at"]))
                for s in snap1["sessions"]
                if s["status"] == STATUS_WAITING
            ]
            store.ack_many(pairs)

            snap2 = engine.poll_once(now=t0 + 10.0, allow_alerts=False)
            self.assertEqual(snap2["counts"]["waiting"], 0)
            self.assertEqual(snap2["counts"]["overdue"], 0)

    def test_windows_toast_does_not_spawn_subprocess(self) -> None:
        n = Notifier(enabled=True)
        n._system = "Windows"
        with mock.patch("context_switch.notifier.subprocess.run") as mock_run:
            n._send_toast("Test Title", "Test Body")
        mock_run.assert_not_called()

    def test_single_instance_probe_and_frozen_web_dir(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            tmp_path = Path(tmp)
            # 1. Existing HUD server wakes desktop widget without popping open a browser
            engine, _ = self._build_empty_engine(tmp_path)
            woken_calls: list[bool] = []
            engine.register_hud_wake(lambda: woken_calls.append(True))
            engine.set_has_hud(True)

            srv = create_server(engine, host="127.0.0.1", port=0)
            port = srv.server_address[1]
            t = threading.Thread(target=srv.serve_forever, daemon=True)
            t.start()
            try:
                self.assertEqual(cli_main._probe_existing_instance(port), "hud")
                with mock.patch("context_switch.__main__.webbrowser.open") as mock_open:
                    rc = cli_main.main(["--port", str(port)])
                    self.assertEqual(rc, 0)
                    self.assertEqual(woken_calls, [True])
                    mock_open.assert_not_called()

                # Explicit --open still opens browser when requested
                with mock.patch("context_switch.__main__.webbrowser.open") as mock_open:
                    rc = cli_main.main(["--port", str(port), "--open"])
                    self.assertEqual(rc, 0)
                    mock_open.assert_called_once_with(f"http://127.0.0.1:{port}")

                # Headless server (has_hud=False) allows HUD launch on fallback ephemeral port
                engine.set_has_hud(False)
                self.assertEqual(cli_main._probe_existing_instance(port), "headless")
            finally:
                srv.shutdown()
                srv.server_close()

            # 2. StateStore persists desktop HUD coordinates, expanded state, and theme
            store_path = tmp_path / "hud_state.json"
            s1 = StateStore(store_path)
            self.assertEqual(s1.snapshot()["hud"], {"expanded": False, "theme": "light", "x": None, "y": None})
            s1.update_hud({"expanded": True, "theme": "dark", "x": 240, "y": 32})
            s2 = StateStore(store_path)
            hud_cfg = s2.snapshot()["hud"]
            self.assertEqual(hud_cfg, {"expanded": True, "theme": "dark", "x": 240, "y": 32})

            # 3. _ensure_stdio recovers gracefully when stdout/stderr are None
            orig_out, orig_err = sys.stdout, sys.stderr
            try:
                sys.stdout = None  # type: ignore[assignment]
                sys.stderr = None  # type: ignore[assignment]
                log_file = tmp_path / "logs" / "app.log"
                cli_main._ensure_stdio(log_path=log_file)
                self.assertIsNotNone(sys.stdout)
                self.assertIsNotNone(sys.stderr)
                sys.stdout.write("ok\n")
                sys.stdout.flush()
            finally:
                created = sys.stdout
                sys.stdout, sys.stderr = orig_out, orig_err
                if created is not None and isinstance(created, io.TextIOWrapper):
                    created.close()

            # 4. _resolve_web_dir falls back to _MEIPASS bundle path when local web dir absent
            fake_meipass = tmp_path / "bundle"
            (fake_meipass / "context_switch" / "web").mkdir(parents=True)
            with mock.patch.object(server_mod, "__file__", str(tmp_path / "missing" / "server.py")):
                with mock.patch.object(sys, "_MEIPASS", str(fake_meipass), create=True):
                    resolved = server_mod._resolve_web_dir()
                    self.assertEqual(resolved, fake_meipass / "context_switch" / "web")

    def test_zero_emojis_in_ui_and_docs(self) -> None:
        root = Path(__file__).resolve().parent.parent
        files = [
            root / "context_switch" / "hud.py",
            root / "context_switch" / "notifier.py",
            root / "context_switch" / "web" / "index.html",
            root / "context_switch" / "web" / "style.css",
            root / "context_switch" / "web" / "app.js",
            root / "README.md",
            root / "README_ZH.md",
        ]
        for f in files:
            content = f.read_text(encoding="utf-8")
            match = EMOJI_RE.search(content)
            if match is not None:
                self.fail(f"Unexpected emoji {match.group(0)!r} found in {f.name}")

    def test_create_server_skips_reverse_dns_getfqdn(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            engine, _ = self._build_empty_engine(Path(tmp))
            with mock.patch("socket.getfqdn", side_effect=AssertionError("getfqdn should not be called")):
                srv = create_server(engine, host="127.0.0.1", port=0)
                try:
                    self.assertEqual(srv.server_name, "127.0.0.1")
                    self.assertGreater(srv.server_port, 0)
                finally:
                    srv.server_close()

    def test_opacity_and_language_settings_persist_and_validate(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            tmp_path = Path(tmp)
            state_file = tmp_path / "state.json"
            s1 = StateStore(state_file)
            defaults = s1.snapshot()["settings"]
            self.assertEqual(defaults["opacity"], 100)
            self.assertEqual(defaults["language"], "en")

            updated = s1.update_settings({"opacity": 20, "language": "zh-Hans"})
            self.assertEqual(updated["opacity"], 45)
            self.assertEqual(updated["language"], "zh-CN")

            s1.update_settings({"opacity": 140, "language": "fr-FR"})
            reloaded = StateStore(state_file).snapshot()["settings"]
            self.assertEqual(reloaded["opacity"], 100)
            self.assertEqual(reloaded["language"], "en")

            engine, _ = self._build_empty_engine(tmp_path)
            srv = create_server(engine, host="127.0.0.1", port=0)
            base = f"http://127.0.0.1:{srv.server_port}"
            t = threading.Thread(target=srv.serve_forever, daemon=True)
            t.start()
            try:
                req = urllib.request.Request(
                    f"{base}/api/settings",
                    data=json.dumps({"opacity": 75, "language": "zh-cn"}).encode(),
                    headers={"Content-Type": "application/json"},
                    method="POST",
                )
                with urllib.request.urlopen(req, timeout=3) as r:
                    res = json.loads(r.read().decode())
                    self.assertEqual(res["settings"]["opacity"], 75)
                    self.assertEqual(res["settings"]["language"], "zh-CN")
                    self.assertEqual(res["snapshot"]["settings"]["opacity"], 75)
                    self.assertEqual(res["snapshot"]["settings"]["language"], "zh-CN")

                with urllib.request.urlopen(f"{base}/", timeout=3) as r:
                    html = r.read().decode("utf-8")
                    self.assertIn("pref-opacity", html)
                    self.assertIn("lang-switch", html)
                with urllib.request.urlopen(f"{base}/style.css", timeout=3) as r:
                    css = r.read().decode("utf-8")
                    self.assertIn("--glass-opacity", css)
            finally:
                srv.shutdown()
                srv.server_close()

    def test_windows_ico_contains_standard_dib_and_png_slots(self) -> None:
        root = Path(__file__).resolve().parent.parent
        ico_path = root / "packaging" / "assets" / "context-switch.ico"
        data = ico_path.read_bytes()
        reserved, kind, count = struct.unpack_from("<HHH", data, 0)
        self.assertEqual((reserved, kind), (0, 1))
        self.assertGreaterEqual(count, 6)
        for idx in range(count):
            w_b, h_b, _, _, planes, bpp, sz, off = struct.unpack_from("<BBBBHHII", data, 6 + idx * 16)
            dim = 256 if w_b == 0 else w_b
            self.assertEqual(dim, 256 if h_b == 0 else h_b)
            self.assertEqual((planes, bpp), (1, 32))
            slot = data[off : off + sz]
            if dim >= 256:
                self.assertTrue(slot.startswith(b"\x89PNG\r\n\x1a\n"))
            else:
                bi_size, bi_w, bi_h = struct.unpack_from("<III", slot, 0)
                self.assertEqual((bi_size, bi_w, bi_h), (40, dim, dim * 2))


if __name__ == "__main__":
    unittest.main()
