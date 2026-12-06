//! Read-only multi-source local watchers for Antigravity, Claude Code, Codex, and Git.

pub mod antigravity;
pub mod claude_code;
pub mod codex;
pub mod demo;
pub mod git_repo;
pub mod utils;

pub use antigravity::AntigravityWatcher;
pub use claude_code::ClaudeCodeWatcher;
pub use codex::CodexWatcher;
pub use git_repo::GitRepoWatcher;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{unix_now, Status};
    use crate::watchers::utils::{is_dir_cache_fresh, mtime_nanos};
    use std::collections::{HashMap, HashSet};
    use std::fs;
    use std::time::Instant;

    #[test]
    fn watchers_and_hot_dir_cache_work_reliably() {
        let tmp = std::env::temp_dir().join(format!("cs_watch_test_{}", std::process::id()));
        let _ = fs::remove_dir_all(&tmp);

        let now = unix_now();
        let empty = HashSet::new();

        // 1. Codex watcher: missing cwd falls back to first user message; rapid 2nd file is discovered
        let codex_dir = tmp.join("codex").join("2026").join("12").join("06");
        fs::create_dir_all(&codex_dir).unwrap();
        fs::write(
            codex_dir.join("rollout-1.jsonl"),
            "{\"type\":\"event_msg\",\"payload\":{\"type\":\"user_message\",\"message\":\"Audit auth middleware\"}}\n{\"type\":\"event_msg\",\"payload\":{\"type\":\"task_complete\",\"last_agent_message\":\"Done\"}}\n",
        )
        .unwrap();

        let mut codex = CodexWatcher::new(Some(tmp.join("codex")), 25);
        let c1 = codex.scan(&empty, Some(now));
        assert_eq!(c1.len(), 1);
        assert_eq!(c1[0].title, "Audit auth middleware");
        assert_eq!(c1[0].status, Status::Waiting);

        fs::write(
            codex_dir.join("rollout-2.jsonl"),
            "{\"type\":\"response_item\",\"payload\":{\"type\":\"custom_tool_call\",\"name\":\"shell\"}}\n",
        )
        .unwrap();
        let c2 = codex.scan(&empty, Some(now));
        assert_eq!(c2.len(), 2);

        // 2. Claude Code watcher extracts customTitle and cost_usd
        let claude_dir = tmp.join("claude").join("D--app");
        fs::create_dir_all(&claude_dir).unwrap();
        fs::write(
            claude_dir.join("sess-a.jsonl"),
            "{\"type\":\"custom-title\",\"customTitle\":\"Fix OAuth\"}\n{\"type\":\"assistant\",\"message\":{\"role\":\"assistant\",\"stop_reason\":\"end_turn\",\"content\":[{\"type\":\"text\",\"text\":\"Ready\"}]}}\n{\"type\":\"cost-state\",\"totalCostUSD\":0.42}\n",
        )
        .unwrap();
        let mut claude = ClaudeCodeWatcher::new(Some(tmp.join("claude")), 25);
        let cl = claude.scan(&empty, Some(now));
        assert_eq!(cl.len(), 1);
        assert_eq!(cl[0].title, "Fix OAuth");
        assert_eq!(cl[0].meta.get("cost_usd").and_then(|v| v.as_f64()), Some(0.42));

        // 3. Antigravity pending directory promotion + hot dir check
        let agy_root = tmp.join("agy");
        let log_dir = agy_root.join("1111-conv").join(".system_generated").join("logs");
        fs::create_dir_all(&log_dir).unwrap();
        let mut agy = AntigravityWatcher::new(Some(agy_root.clone()), 35);
        assert!(agy.scan(&empty, Some(now)).is_empty());

        fs::write(
            log_dir.join("transcript.jsonl"),
            "{\"step_index\":0,\"source\":\"USER_EXPLICIT\",\"type\":\"USER_INPUT\",\"content\":\"Late log\"}\n",
        )
        .unwrap();
        let found = agy.scan(&empty, Some(now));
        assert_eq!(found.len(), 1);

        let mut dir_map = HashMap::new();
        let meta = fs::metadata(&codex_dir).unwrap();
        dir_map.insert(codex_dir, mtime_nanos(&meta).unwrap());
        assert!(!is_dir_cache_fresh(&dir_map, Some(Instant::now()), 10.0, 5.0, unix_now()));

        let _ = fs::remove_dir_all(&tmp);
    }
}

