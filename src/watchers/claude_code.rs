//! Read-only incremental watcher for Claude Code (~/.claude/projects).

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

pub fn default_claude_root() -> PathBuf {
    effective_home_dir()
        .join(".claude")
        .join("projects")
}

fn decode_project_folder(encoded: &str) -> (String, Option<String>) {
    if let Some((drive, rest)) = encoded.split_once("--") {
        if drive.len() == 1 && drive.chars().all(|c| c.is_ascii_alphabetic()) {
            let decoded = rest.replace('-', "/");
            let cand = PathBuf::from(format!("{drive}:/{decoded}"));
            if cand.exists() {
                let name = cand
                    .file_name()
                    .and_then(|n| n.to_str())
                    .map(ToOwned::to_owned)
                    .unwrap_or_else(|| cand.to_string_lossy().to_string());
                return (name, Some(cand.to_string_lossy().to_string()));
            }
            if !decoded.is_empty() {
                return (decoded, None);
            }
        }
    }
    (encoded.to_string(), None)
}

fn extract_message_text(msg: &Map<String, Value>) -> (String, Vec<String>) {
    let mut texts = Vec::new();
    let mut tools = Vec::new();
    match msg.get("content") {
        Some(Value::String(s)) => texts.push(s.clone()),
        Some(Value::Array(arr)) => {
            for block in arr {
                let Some(btype) = block.get("type").and_then(Value::as_str) else { continue };
                if btype == "text" {
                    if let Some(t) = block.get("text").and_then(Value::as_str) {
                        texts.push(t.to_string());
                    }
                } else if btype == "tool_use" {
                    if let Some(n) = block.get("name").and_then(Value::as_str) {
                        tools.push(n.to_string());
                    }
                }
            }
        }
        _ => {}
    }
    (clean_one_line(&texts.join(" "), 100), tools)
}

fn walk_claude_jsonl(
    dir: &Path,
    dir_mtimes: &mut HashMap<PathBuf, i128>,
    known: &mut Vec<(String, PathBuf)>,
    candidates: &mut Vec<(f64, u64, String, PathBuf)>,
) {
    if let Ok(meta) = fs::metadata(dir) {
        if let Some(ns) = mtime_nanos(&meta) {
            dir_mtimes.insert(dir.to_path_buf(), ns);
        }
    }
    let proj_dir = dir
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("")
        .to_string();
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let Ok(ft) = entry.file_type() else { continue };
        if ft.is_dir() {
            walk_claude_jsonl(&path, dir_mtimes, known, candidates);
        } else if ft.is_file() && path.extension().and_then(|e| e.to_str()) == Some("jsonl") {
            if let Ok(meta) = entry.metadata() {
                let (mtime, size) = mtime_secs_and_size(&meta);
                known.push((proj_dir.clone(), path.clone()));
                candidates.push((mtime, size, proj_dir.clone(), path));
            }
        }
    }
}

pub struct ClaudeCodeWatcher {
    root: PathBuf,
    max_scan: usize,
    cache: HashMap<String, (f64, u64, SessionSnapshot)>,
    dir_mtimes: HashMap<PathBuf, i128>,
    known_files: Vec<(String, PathBuf)>,
    last_walk: Option<Instant>,
}

impl ClaudeCodeWatcher {
    pub fn new(root: Option<PathBuf>, max_scan: usize) -> Self {
        Self {
            root: root.unwrap_or_else(default_claude_root),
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
        let mut candidates: Vec<(f64, u64, String, PathBuf)> = Vec::new();

        if !self.known_files.is_empty()
            && is_dir_cache_fresh(&self.dir_mtimes, self.last_walk, 10.0, 5.0, wall_now)
        {
            for (proj_dir, fpath) in &self.known_files {
                if let Ok(meta) = fs::metadata(fpath) {
                    let (mtime, size) = mtime_secs_and_size(&meta);
                    candidates.push((mtime, size, proj_dir.clone(), fpath.clone()));
                }
            }
        } else {
            let mut dir_mtimes = HashMap::new();
            let mut known = Vec::new();
            walk_claude_jsonl(&self.root, &mut dir_mtimes, &mut known, &mut candidates);
            self.dir_mtimes = dir_mtimes;
            self.known_files = known;
            self.last_walk = Some(Instant::now());
        }

        candidates.sort_by(|a, b| b.0.total_cmp(&a.0));
        let mut selected = Vec::new();
        let mut seen = HashSet::new();

        for item in candidates.iter().take(self.max_scan) {
            let stem = item.3.file_stem().and_then(|s| s.to_str()).unwrap_or("");
            let sid = format!("claude:{stem}");
            seen.insert(sid);
            selected.push(item.clone());
        }
        for item in candidates.iter().skip(self.max_scan) {
            let stem = item.3.file_stem().and_then(|s| s.to_str()).unwrap_or("");
            let sid = format!("claude:{stem}");
            if pinned_ids.contains(&sid) && seen.insert(sid) {
                selected.push(item.clone());
            }
        }

        let mut results = Vec::with_capacity(selected.len());
        let mut active_sids = HashSet::with_capacity(selected.len());
        for (mtime, size, proj_dir, fpath) in selected {
            let stem = fpath.file_stem().and_then(|s| s.to_str()).unwrap_or("");
            let sid = format!("claude:{stem}");
            active_sids.insert(sid.clone());
            let snap = match self.cache.get(&sid) {
                Some((cm, cs, cached_snap)) if (*cm - mtime).abs() < 1e-6 && *cs == size => {
                    refresh_time_status(cached_snap.clone(), now)
                }
                _ => {
                    let parsed = parse_session(&sid, &proj_dir, &fpath, mtime, now);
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

fn parse_session(
    sid: &str,
    proj_dir: &str,
    fpath: &Path,
    mtime: f64,
    now: f64,
) -> SessionSnapshot {
    let (head_lines, tail_lines) = read_head_and_tail_lines(fpath, 16384, 65536);
    let head_entries = parse_json_lines(&head_lines);
    let tail_entries = parse_json_lines(&tail_lines);

    let (mut proj_name, mut workspace_path) = decode_project_folder(proj_dir);
    let mut custom_title = String::new();
    let mut first_user = String::new();
    let mut last_user = String::new();
    let mut last_reply = String::new();
    let mut last_stop_reason = String::new();
    let mut last_tools: Vec<String> = Vec::new();
    let mut last_role = String::new();
    let mut cost_usd: Option<f64> = None;
    let mut cwd_seen = String::new();

    for e in head_entries.iter().chain(tail_entries.iter()) {
        if let Some(ct) = e.get("customTitle").and_then(Value::as_str) {
            custom_title = clean_one_line(ct, 56);
        }
        if let Some(c) = e.get("cwd").and_then(Value::as_str) {
            cwd_seen = c.to_string();
        }
        if e.get("type").and_then(Value::as_str) == Some("cost-state") {
            if let Some(v) = e.get("totalCostUSD").and_then(Value::as_f64) {
                cost_usd = Some((v * 1000.0).round() / 1000.0);
            }
        }
        let etype = e.get("type").and_then(Value::as_str).unwrap_or("");
        let Some(msg) = e.get("message").and_then(Value::as_object) else { continue };
        let role = msg.get("role").and_then(Value::as_str).unwrap_or(etype);
        let (txt, tools) = extract_message_text(msg);

        if role == "user" {
            if !txt.is_empty() && first_user.is_empty() {
                first_user = txt.clone();
            }
            if !txt.is_empty() {
                last_user = txt;
            }
            last_role = "user".to_string();
        } else if role == "assistant" {
            last_role = "assistant".to_string();
            last_stop_reason = msg
                .get("stop_reason")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string();
            if !tools.is_empty() {
                last_tools = tools;
            }
            if !txt.is_empty() {
                last_reply = txt;
            }
        }
    }

    if !cwd_seen.is_empty() {
        let p = PathBuf::from(&cwd_seen);
        proj_name = p
            .file_name()
            .and_then(|n| n.to_str())
            .map(ToOwned::to_owned)
            .unwrap_or_else(|| cwd_seen.clone());
        if p.is_dir() {
            workspace_path = Some(cwd_seen);
        }
    }

    let stem_short: String = fpath
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("sess")
        .chars()
        .take(8)
        .collect();
    let mut title = if !custom_title.is_empty() {
        custom_title
    } else if !proj_name.is_empty() {
        proj_name.clone()
    } else if !first_user.is_empty() {
        first_user
    } else {
        format!("claude-{stem_short}")
    };
    if title.chars().count() > 56 {
        let mut s: String = title.chars().take(53).collect();
        while s.ends_with(' ') {
            s.pop();
        }
        s.push_str("...");
        title = s;
    }

    let age = (now - mtime).max(0.0);
    let has_reply = !last_reply.is_empty();
    let status = if age < 60.0 && (last_role == "user" || last_stop_reason == "tool_use") {
        Status::Running
    } else if last_role == "assistant"
        && matches!(last_stop_reason.as_str(), "end_turn" | "stop_sequence")
        && age < 10800.0
    {
        Status::Waiting
    } else if has_reply && age < 10800.0 {
        Status::Waiting
    } else {
        Status::Idle
    };

    let progress = if status == Status::Running {
        if !last_tools.is_empty() {
            format!("Running tool: {}", last_tools.iter().take(2).cloned().collect::<Vec<_>>().join(", "))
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
    meta.insert("project".into(), json!(proj_name));
    if let Some(c) = cost_usd {
        meta.insert("cost_usd".into(), json!(c));
    }
    if let Some(t) = last_tools.last() {
        meta.insert("tool".into(), json!(t));
    }

    SessionSnapshot {
        id: sid.to_string(),
        title,
        source: "claude".into(),
        status,
        progress,
        updated_at: mtime,
        workspace_path,
        meta,
        is_subagent: false,
    }
}
