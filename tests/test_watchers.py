import json
import os
import tempfile
import time
import unittest
from pathlib import Path

from context_switch.models import STATUS_IDLE, STATUS_RUNNING, STATUS_WAITING, clean_one_line
from context_switch.watchers.antigravity import AntigravityWatcher
from context_switch.watchers.claude_code import ClaudeCodeWatcher
from context_switch.watchers.codex import CodexWatcher
from context_switch.watchers.utils import is_dir_cache_fresh


class WatcherTests(unittest.TestCase):
    def test_clean_one_line_strips_xml_and_boilerplate(self) -> None:
        raw = "<CONTEXT_SUMMARY>internal summary\nignore</CONTEXT_SUMMARY><USER_REQUEST>\n# Fix bug\nPlease check `auth.py`\n</USER_REQUEST>"
        cleaned = clean_one_line(raw, max_len=80)
        self.assertEqual(cleaned, "Fix bug Please check auth.py")

        md_raw = "Updated [release.yml](file:///D:/Context%20Switch/.github/workflows/release.yml) and see [Actions](https://github.com/huh7i5/context-switch/actions)"
        self.assertEqual(clean_one_line(md_raw, max_len=100), "Updated release.yml and see Actions")

    def test_antigravity_running_waiting_and_subagent(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            now = time.time()

            # 1. Running main session
            c1 = root / "11111111-aaaa-bbbb-cccc-111111111111"
            (c1 / ".system_generated" / "logs").mkdir(parents=True)
            (c1 / "implementation_plan.md").write_text("# Payment API Refactor\nDetails...", encoding="utf-8")
            log1 = c1 / ".system_generated" / "logs" / "transcript.jsonl"
            entries1 = [
                {"step_index": 0, "source": "USER_EXPLICIT", "type": "USER_INPUT", "content": "Refactor payment API"},
                {
                    "step_index": 1,
                    "source": "MODEL",
                    "type": "PLANNER_RESPONSE",
                    "status": "DONE",
                    "tool_calls": [
                        {"name": "update_focus", "arguments": {"focus": "Running payment integration tests"}},
                        {"name": "run_command", "arguments": {"CommandLine": "pytest"}},
                    ],
                },
            ]
            log1.write_text("\n".join(json.dumps(x) for x in entries1), encoding="utf-8")
            os.utime(log1, (now - 5, now - 5))

            # 2. Waiting main session
            c2 = root / "22222222-aaaa-bbbb-cccc-222222222222"
            (c2 / ".system_generated" / "logs").mkdir(parents=True)
            log2 = c2 / ".system_generated" / "logs" / "transcript.jsonl"
            entries2 = [
                {"step_index": 0, "source": "USER_EXPLICIT", "type": "USER_INPUT", "content": "Draft schema migration"},
                {
                    "step_index": 1,
                    "source": "MODEL",
                    "type": "PLANNER_RESPONSE",
                    "status": "DONE",
                    "tool_calls": [],
                    "content": "Migration 004 generated and verified. Ready for review.",
                },
            ]
            log2.write_text("\n".join(json.dumps(x) for x in entries2), encoding="utf-8")
            os.utime(log2, (now - 120, now - 120))

            # 3. Subagent session (no USER_EXPLICIT)
            c3 = root / "33333333-aaaa-bbbb-cccc-333333333333"
            (c3 / ".system_generated" / "logs").mkdir(parents=True)
            log3 = c3 / ".system_generated" / "logs" / "transcript.jsonl"
            entries3 = [
                {"step_index": 0, "source": "SYSTEM", "type": "GENERIC", "content": "Subagent task"},
                {"step_index": 1, "source": "MODEL", "type": "PLANNER_RESPONSE", "status": "DONE", "content": "Done"},
            ]
            log3.write_text("\n".join(json.dumps(x) for x in entries3), encoding="utf-8")
            os.utime(log3, (now - 10, now - 10))

            watcher = AntigravityWatcher(root=root)
            res = {s.id: s for s in watcher.scan(now=now)}

            s1 = res["antigravity:11111111-aaaa-bbbb-cccc-111111111111"]
            self.assertEqual(s1.title, "Payment API Refactor")
            self.assertEqual(s1.status, STATUS_RUNNING)
            self.assertEqual(s1.progress, "Running payment integration tests")
            self.assertFalse(s1.is_subagent)

            s2 = res["antigravity:22222222-aaaa-bbbb-cccc-222222222222"]
            self.assertEqual(s2.title, "Draft schema migration")
            self.assertEqual(s2.status, STATUS_WAITING)
            self.assertIn("Migration 004", s2.progress)
            self.assertFalse(s2.is_subagent)

            s3 = res["antigravity:33333333-aaaa-bbbb-cccc-333333333333"]
            self.assertTrue(s3.is_subagent)

    def test_claude_code_watcher(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp) / "D--my-app"
            root.mkdir(parents=True)
            now = time.time()

            f1 = root / "sess-abc.jsonl"
            rows = [
                {"type": "custom-title", "customTitle": "Fix OAuth Refresh"},
                {"type": "user", "message": {"role": "user", "content": "Fix token refresh bug"}},
                {
                    "type": "assistant",
                    "message": {
                        "role": "assistant",
                        "stop_reason": "end_turn",
                        "content": [{"type": "text", "text": "Fixed refresh lock and ran pytest."}],
                    },
                },
                {"type": "cost-state", "totalCostUSD": 0.345},
            ]
            f1.write_text("\n".join(json.dumps(r) for r in rows), encoding="utf-8")
            os.utime(f1, (now - 200, now - 200))

            watcher = ClaudeCodeWatcher(root=Path(tmp))
            items = watcher.scan(now=now)
            self.assertEqual(len(items), 1)
            self.assertEqual(items[0].title, "Fix OAuth Refresh")
            self.assertEqual(items[0].status, STATUS_WAITING)
            self.assertEqual(items[0].meta["cost_usd"], 0.345)

    def test_codex_watcher(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp) / "2026" / "12" / "04"
            root.mkdir(parents=True)
            now = time.time()

            f1 = root / "rollout-2026-12-04-xyz.jsonl"
            rows = [
                {"type": "session_meta", "payload": {"session_id": "xyz", "cwd": str(Path(tmp))}},
                {"type": "event_msg", "payload": {"type": "task_complete", "last_agent_message": "All 12 checks green."}},
            ]
            f1.write_text("\n".join(json.dumps(r) for r in rows), encoding="utf-8")
            os.utime(f1, (now - 30, now - 30))

            watcher = CodexWatcher(root=Path(tmp))
            items = watcher.scan(now=now)
            self.assertEqual(len(items), 1)
            self.assertEqual(items[0].status, STATUS_WAITING)
            self.assertEqual(items[0].progress, "All 12 checks green.")

            # Recent tool call should mark running
            rows2 = [
                {"type": "session_meta", "payload": {"session_id": "xyz2", "cwd": str(Path(tmp))}},
                {"type": "response_item", "payload": {"type": "custom_tool_call", "name": "shell"}},
            ]
            f2 = root / "rollout-2026-12-04-run.jsonl"
            f2.write_text("\n".join(json.dumps(r) for r in rows2), encoding="utf-8")
            os.utime(f2, (now - 5, now - 5))

            items2 = {s.id: s for s in watcher.scan(now=now)}
            self.assertEqual(items2["codex:rollout-2026-12-04-run"].status, STATUS_RUNNING)
            self.assertEqual(items2["codex:rollout-2026-12-04-run"].progress, "Running tool: shell")

            # Missing cwd should fall back to first user message instead of codex-<hash>
            rows3 = [
                {"type": "event_msg", "payload": {"type": "user_message", "message": "Audit authentication middleware"}},
                {"type": "event_msg", "payload": {"type": "task_complete", "last_agent_message": "Audit complete."}},
            ]
            f3 = root / "rollout-2026-12-04-nocwd.jsonl"
            f3.write_text("\n".join(json.dumps(r) for r in rows3), encoding="utf-8")
            os.utime(f3, (now - 10, now - 10))

            items3 = {s.id: s for s in watcher.scan(now=now)}
            self.assertEqual(items3["codex:rollout-2026-12-04-nocwd"].title, "Audit authentication middleware")

    def test_dir_cache_hot_dir_and_antigravity_pending_transcript(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            dp = Path(tmp) / "hotdir"
            dp.mkdir()
            wall_now = time.time()
            # Recently modified directory must never fast-skip even if st_mtime_ns matches
            hot_ns = os.stat(dp).st_mtime_ns
            self.assertFalse(
                is_dir_cache_fresh({dp: hot_ns}, time.monotonic(), ttl_seconds=10.0, hot_seconds=5.0, wall_now=wall_now)
            )

            # Old unchanged directory fast-skips until TTL expires
            old_ts = wall_now - 3600.0
            os.utime(dp, (old_ts, old_ts))
            old_ns = os.stat(dp).st_mtime_ns
            mono_now = time.monotonic()
            self.assertTrue(
                is_dir_cache_fresh({dp: old_ns}, mono_now, ttl_seconds=10.0, hot_seconds=5.0, wall_now=wall_now)
            )
            self.assertFalse(
                is_dir_cache_fresh({dp: old_ns}, mono_now - 11.0, ttl_seconds=10.0, hot_seconds=5.0, wall_now=wall_now)
            )

            # AntigravityWatcher promotes pending directory once transcript.jsonl appears
            root = Path(tmp) / "agy"
            conv = root / "44444444-aaaa-bbbb-cccc-444444444444"
            log_dir = conv / ".system_generated" / "logs"
            log_dir.mkdir(parents=True)
            watcher = AntigravityWatcher(root=root)
            self.assertEqual(watcher.scan(now=wall_now), [])
            # Simulate aged root so fast-path pending check is exercised directly
            watcher._dir_mtimes = {root: os.stat(root).st_mtime_ns}
            watcher._last_walk_mono = time.monotonic()

            log_file = log_dir / "transcript.jsonl"
            log_file.write_text(
                json.dumps({"step_index": 0, "source": "USER_EXPLICIT", "type": "USER_INPUT", "content": "Late transcript"}),
                encoding="utf-8",
            )
            found = watcher.scan(now=time.time())
            self.assertEqual(len(found), 1)
            self.assertEqual(found[0].id, "antigravity:44444444-aaaa-bbbb-cccc-444444444444")


if __name__ == "__main__":
    unittest.main()
