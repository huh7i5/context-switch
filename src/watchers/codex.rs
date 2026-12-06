//! Read-only incremental watcher for OpenAI Codex CLI (~/.codex/sessions).

use crate::models::{clean_one_line, effective_home_dir, unix_now, SessionSnapshot, Status};
use crate::watchers::utils::{
    is_dir_cache_fresh, mtime_nanos, mtime_secs_and_size, parse_json_lines,
    read_head_and_tail_lines, refresh_time_status,
};
use serde_json::{json, Map, Value};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Instant;

pub fn default_codex_root() -> PathBuf {
    effective_home_dir()
        .join(".codex")
        .join("sessions")
}

fn extract_codex_msg_text(payload: &Map<String, Value>) -> String {
    match payload.get("content") {
        Some(Value::String(s)) => clean_one_line(s, 100),
        Some(Value::Array(items)) => {
            let parts: Vec<&str> = items
                .iter()
                .filter_map(|item| item.get("text").and_then(Value::as_str))
                .collect();
            clean_one_line(&parts.join(" "), 100)
        }
        _ => String::new(),
    }
}

fn walk_codex_jsonl(
    dir: &Path,
    dir_mtimes: &mut HashMap<PathBuf, i128>,
    known: &mut Vec<PathBuf>,
    candidates: &mut Vec<(f64, u64, PathBuf)>,
) {
    if let Ok(meta) = fs::metadata(dir) {
        if let Some(ns) = mtime_nanos(&meta) {
            dir_mtimes.insert(dir.to_path_buf(), ns);
        }
    }
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let Ok(ft) = entry.file_type() else { continue };
        if ft.is_dir() {
            walk_codex_jsonl(&path, dir_mtimes, known, candidates);
        } else if ft.is_file() && path.extension().and_then(|e| e.to_str()) == Some("jsonl") {
            if let Ok(meta) = entry.metadata() {
                let (mtime, size) = mtime_secs_and_size(&meta);
                known.push(path.clone());
                candidates.push((mtime, size, path));
            }
        }
    }
}

pub struct CodexWatcher {
    root: PathBuf,
    max_scan: usize,
    cache: HashMap<String, (f64, u64, SessionSnapshot)>,
    dir_mtimes: HashMap<PathBuf, i128>,
    known_files: Vec<PathBuf>,
    last_walk: Option<Instant>,
}

impl CodexWatcher {
    pub fn new(root: Option<PathBuf>, max_scan: usize) -> Self {
        Self {
            root: root.unwrap_or_else(default_codex_root),
            max_scan,
            cache: HashMap::new(),
            dir_mtimes: HashMap::new(),
            known_files: Vec::new(),
            last_walk: None,
        }
    }

    pub fn scan(&mut self, pinned_ids: &HashSet<String>, now: Option<f64>) -> Vec<SessionSnapshot> {
        if !self.root.is_dir() {
            return Vec::new();
        }
        let now = now.unwrap_or_else(unix_now);
        let wall_now = unix_now();
        let mut candidates: Vec<(f64, u64, PathBuf)> = Vec::new();

        if !self.known_files.is_empty()
            && is_dir_cache_fresh(&self.dir_mtimes, self.last_walk, 10.0, 5.0, wall_now)
        {
            for fpath in &self.known_files {
                if let Ok(meta) = fs::metadata(fpath) {
                    let (mtime, size) = mtime_secs_and_size(&meta);
                    candidates.push((mtime, size, fpath.clone()));
                }
            }
        } else {
            let mut dir_mtimes = HashMap::new();
            let mut known = Vec::new();
            walk_codex_jsonl(&self.root, &mut dir_mtimes, &mut known, &mut candidates);
            self.dir_mtimes = dir_mtimes;
            self.known_files = known;
            self.last_walk = Some(Instant::now());
        }

        candidates.sort_by(|a, b| b.0.total_cmp(&a.0));
        let mut selected = Vec::new();
        let mut seen = HashSet::new();

        for item in candidates.iter().take(self.max_scan) {
            let stem = item.2.file_stem().and_then(|s| s.to_str()).unwrap_or("");
            let sid = format!("codex:{stem}");
            seen.insert(sid);
            selected.push(item.clone());
        }
        for item in candidates.iter().skip(self.max_scan) {
            let stem = item.2.file_stem().and_then(|s| s.to_str()).unwrap_or("");
            let sid = format!("codex:{stem}");
            if pinned_ids.contains(&sid) && seen.insert(sid) {
                selected.push(item.clone());
            }
        }

        let mut results = Vec::with_capacity(selected.len());
        let mut active_sids = HashSet::with_capacity(selected.len());
        for (mtime, size, fpath) in selected {
            let stem = fpath.file_stem().and_then(|s| s.to_str()).unwrap_or("");
            let sid = format!("codex:{stem}");
            active_sids.insert(sid.clone());
            let snap = match self.cache.get(&sid) {
                Some((cm, cs, cached_snap)) if (*cm - mtime).abs() < 1e-6 && *cs == size => {
                    refresh_time_status(cached_snap.clone(), now)
                }
                _ => {
                    let parsed = parse_session(&sid, &fpath, mtime, now);
                    self.cache.insert(sid, (mtime, size, parsed.clone()));
                    refresh_time_status(parsed, now)
                }
            };
            results.push(snap);
        }

        if self.cache.len() > self.max_scan * 2 {
            self.cache.retain(|k, _| active_sids.contains(k));
        }
        results
    }
}

fn parse_session(sid: &str, fpath: &Path, mtime: f64, now: f64) -> SessionSnapshot {
    let (head_lines, tail_lines) = read_head_and_tail_lines(fpath, 16384, 65536);
    let head_entries = parse_json_lines(&head_lines);
    let tail_entries = parse_json_lines(&tail_lines);

    let mut cwd = String::new();
    let mut first_user = String::new();

    for e in &head_entries {
        let Some(payload) = e.get("payload").and_then(Value::as_object) else { continue };
        if cwd.is_empty() {
            if let Some(c) = payload.get("cwd").and_then(Value::as_str) {
                cwd = c.to_string();
            }
        }
        if first_user.is_empty() {
            let etype = e.get("type").and_then(Value::as_str).unwrap_or("");
            let ptype = payload.get("type").and_then(Value::as_str).unwrap_or("");
            if etype == "event_msg" && ptype == "user_message" {
                if let Some(m) = payload.get("message").and_then(Value::as_str) {
                    first_user = clean_one_line(m, 48);
                }
            } else if etype == "response_item"
                && ptype == "message"
                && payload.get("role").and_then(Value::as_str) == Some("user")
            {
                first_user = clean_one_line(&extract_codex_msg_text(payload), 48);
            }
        }
    }

    let mut last_user = String::new();
    let mut last_reply = String::new();
    let mut last_tool = String::new();
    let mut last_event_kind = String::new();

    for e in &tail_entries {
        let etype = e.get("type").and_then(Value::as_str).unwrap_or("");
        let Some(payload) = e.get("payload").and_then(Value::as_object) else { continue };
        let ptype = payload.get("type").and_then(Value::as_str).unwrap_or("");

        if etype == "event_msg" {
            if ptype == "task_complete" {
                last_event_kind = "task_complete".to_string();
                if let Some(m) = payload.get("last_agent_message").and_then(Value::as_str) {
                    let msg = clean_one_line(m, 100);
                    if !msg.is_empty() {
                        last_reply = msg;
                    }
                }
            } else if ptype == "user_message" {
                last_event_kind = "user".to_string();
                if let Some(m) = payload.get("message").and_then(Value::as_str) {
                    let msg = clean_one_line(m, 90);
                    if !msg.is_empty() {
                        last_user = msg.clone();
                        if first_user.is_empty() {
                            first_user = clean_one_line(&msg, 48);
                        }
                    }
                }
            } else if matches!(ptype, "item_completed" | "agent_reasoning") && last_event_kind != "task_complete" {
                last_event_kind = "running_event".to_string();
            }
        } else if etype == "response_item" {
            let role = payload.get("role").and_then(Value::as_str).unwrap_or("");
            if matches!(ptype, "custom_tool_call" | "function_call" | "reasoning") {
                last_event_kind = "tool".to_string();
                if let Some(n) = payload.get("name").and_then(Value::as_str) {
                    last_tool = n.to_string();
                }
            } else if ptype == "message" && role == "user" {
                let txt = extract_codex_msg_text(payload);
                last_event_kind = "user".to_string();
                if !txt.is_empty() {
                    last_user = txt.clone();
                    if first_user.is_empty() {
                        first_user = clean_one_line(&txt, 48);
                    }
                }
            } else if ptype == "message" && role == "assistant" {
                let txt = extract_codex_msg_text(payload);
                last_event_kind = "assistant".to_string();
                if !txt.is_empty() {
                    last_reply = txt;
                }
            }
        }
    }

    let workspace_path = if !cwd.is_empty() && Path::new(&cwd).is_dir() {
        Some(cwd.clone())
    } else {
        None
    };

    let cwd_name = if !cwd.is_empty() {
        Path::new(&cwd)
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or(&cwd)
            .to_string()
    } else {
        String::new()
    };

    let stem = fpath.file_stem().and_then(|s| s.to_str()).unwrap_or("session");
    let stem_tail: String = stem
        .chars()
        .rev()
        .take(8)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect();

    let title = if !cwd_name.is_empty() {
        cwd_name
    } else if !first_user.is_empty() {
        first_user
    } else {
        format!("codex-{stem_tail}")
    };

    let age = (now - mtime).max(0.0);
    let has_reply = !last_reply.is_empty();
    let status = if matches!(last_event_kind.as_str(), "tool" | "user" | "running_event") && age < 60.0 {
        Status::Running
    } else if matches!(last_event_kind.as_str(), "task_complete" | "assistant") && age < 10800.0 {
        Status::Waiting
    } else if has_reply && age < 10800.0 {
        Status::Waiting
    } else {
        Status::Idle
    };

    let progress = if status == Status::Running {
        if !last_tool.is_empty() {
            format!("Running tool: {last_tool}")
        } else if !last_user.is_empty() {
            format!("Processing: {last_user}")
        } else {
            "Processing...".to_string()
        }
    } else if !last_reply.is_empty() {
        last_reply
    } else if !last_user.is_empty() {
        last_user
    } else {
        "Idle".to_string()
    };

    let mut meta = Map::new();
    meta.insert("has_reply".into(), json!(has_reply));
    meta.insert("tool".into(), json!(last_tool));
    meta.insert("cwd".into(), json!(cwd));

    SessionSnapshot {
        id: sid.to_string(),
        title,
        source: "codex".into(),
        status,
        progress,
        updated_at: mtime,
        workspace_path,
        meta,
        is_subagent: false,
    }
}
