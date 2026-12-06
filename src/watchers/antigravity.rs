//! Read-only incremental watcher for Google Antigravity local sessions.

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

fn is_active_tool_status(raw: &str) -> bool {
    matches!(raw, "RUNNING" | "IN_PROGRESS" | "PENDING" | "STREAMING")
}

fn is_ask_tool(name: &str) -> bool {
    matches!(name, "ask_question" | "exit_plan_mode")
}

pub fn default_antigravity_root() -> PathBuf {
    effective_home_dir()
        .join(".gemini")
        .join("antigravity")
        .join("brain")
}

fn parse_tool_args(raw_args: Option<&Value>) -> Map<String, Value> {
    match raw_args {
        Some(Value::Object(map)) => map.clone(),
        Some(Value::String(s)) => serde_json::from_str::<Map<String, Value>>(s).unwrap_or_default(),
        _ => Map::new(),
    }
}

fn extract_plan_title(conv_dir: &Path) -> String {
    let plan_file = conv_dir.join("implementation_plan.md");
    let Ok(content) = fs::read_to_string(&plan_file) else {
        return String::new();
    };
    for line in content.lines().take(15) {
        let trimmed = line.trim();
        if trimmed.starts_with('#') {
            let cleaned = clean_one_line(trimmed.trim_start_matches('#').trim(), 64);
            if !cleaned.is_empty() {
                return cleaned;
            }
        }
    }
    String::new()
}

pub struct AntigravityWatcher {
    root: PathBuf,
    max_scan: usize,
    cache: HashMap<String, (f64, u64, SessionSnapshot)>,
    dir_mtimes: HashMap<PathBuf, i128>,
    known_paths: Vec<(String, PathBuf, PathBuf)>,
    pending_paths: Vec<(String, PathBuf, PathBuf)>,
    last_walk: Option<Instant>,
}

impl AntigravityWatcher {
    pub fn new(root: Option<PathBuf>, max_scan: usize) -> Self {
        Self {
            root: root.unwrap_or_else(default_antigravity_root),
            max_scan,
            cache: HashMap::new(),
            dir_mtimes: HashMap::new(),
            known_paths: Vec::new(),
            pending_paths: Vec::new(),
            last_walk: None,
        }
    }

    pub fn scan(&mut self, pinned_ids: &HashSet<String>, now: Option<f64>) -> Vec<SessionSnapshot> {
        if !self.root.is_dir() {
            return Vec::new();
        }
        let now = now.unwrap_or_else(unix_now);
        let wall_now = unix_now();
        let mut candidates: Vec<(f64, u64, String, PathBuf, PathBuf)> = Vec::new();

        if !self.known_paths.is_empty()
            && is_dir_cache_fresh(&self.dir_mtimes, self.last_walk, 10.0, 5.0, wall_now)
        {
            for (conv_id, conv_dir, log_path) in &self.known_paths {
                if let Ok(meta) = fs::metadata(log_path) {
                    let (mtime, size) = mtime_secs_and_size(&meta);
                    candidates.push((mtime, size, conv_id.clone(), conv_dir.clone(), log_path.clone()));
                }
            }
            if !self.pending_paths.is_empty() {
                let mut still_pending = Vec::new();
                for (conv_id, conv_dir, log_path) in std::mem::take(&mut self.pending_paths) {
                    if let Ok(meta) = fs::metadata(&log_path) {
                        let (mtime, size) = mtime_secs_and_size(&meta);
                        self.known_paths.push((conv_id.clone(), conv_dir.clone(), log_path.clone()));
                        candidates.push((mtime, size, conv_id, conv_dir, log_path));
                    } else {
                        still_pending.push((conv_id, conv_dir, log_path));
                    }
                }
                self.pending_paths = still_pending;
            }
        } else {
            let Ok(root_meta) = fs::metadata(&self.root) else {
                return Vec::new();
            };
            let root_ns = mtime_nanos(&root_meta).unwrap_or(0);
            let Ok(entries) = fs::read_dir(&self.root) else {
                return Vec::new();
            };
            let mut known = Vec::new();
            let mut pending = Vec::new();

            for entry in entries.flatten() {
                let Ok(ft) = entry.file_type() else { continue };
                if !ft.is_dir() {
                    continue;
                }
                let conv_id = entry.file_name().to_string_lossy().to_string();
                let conv_dir = entry.path();
                let log_path = conv_dir.join(".system_generated").join("logs").join("transcript.jsonl");
                match fs::metadata(&log_path) {
                    Ok(meta) => {
                        let (mtime, size) = mtime_secs_and_size(&meta);
                        known.push((conv_id.clone(), conv_dir.clone(), log_path.clone()));
                        candidates.push((mtime, size, conv_id, conv_dir, log_path));
                    }
                    Err(_) => pending.push((conv_id, conv_dir, log_path)),
                }
            }
            self.known_paths = known;
            self.pending_paths = pending;
            self.dir_mtimes.clear();
            self.dir_mtimes.insert(self.root.clone(), root_ns);
            self.last_walk = Some(Instant::now());
        }

        candidates.sort_by(|a, b| b.0.total_cmp(&a.0));
        let mut selected = Vec::new();
        let mut seen = HashSet::new();

        for item in candidates.iter().take(self.max_scan) {
            seen.insert(item.2.clone());
            selected.push(item.clone());
        }
        for item in candidates.iter().skip(self.max_scan) {
            let sid = format!("antigravity:{}", item.2);
            if (pinned_ids.contains(&sid) || pinned_ids.contains(&item.2)) && seen.insert(item.2.clone()) {
                selected.push(item.clone());
            }
        }

        let mut results = Vec::with_capacity(selected.len());
        let mut active_sids = HashSet::with_capacity(selected.len());
        for (mtime, size, conv_id, conv_dir, log_path) in selected {
            let sid = format!("antigravity:{conv_id}");
            active_sids.insert(sid.clone());
            let snap = match self.cache.get(&sid) {
                Some((cm, cs, cached_snap)) if (*cm - mtime).abs() < 1e-6 && *cs == size => {
                    refresh_time_status(cached_snap.clone(), now)
                }
                _ => {
                    let parsed = parse_session(&sid, &conv_id, &conv_dir, &log_path, mtime, now);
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
    conv_id: &str,
    conv_dir: &Path,
    log_path: &Path,
    mtime: f64,
    now: f64,
) -> SessionSnapshot {
    let (head_lines, tail_lines) = read_head_and_tail_lines(log_path, 20480, 65536);
    let head_entries = parse_json_lines(&head_lines);
    let tail_entries = parse_json_lines(&tail_lines);

    let has_user_explicit = head_entries
        .iter()
        .chain(tail_entries.iter())
        .any(|e| e.get("source").and_then(Value::as_str) == Some("USER_EXPLICIT"));
    let is_subagent = !has_user_explicit;

    let mut first_user_text = String::new();
    for e in &head_entries {
        if e.get("type").and_then(Value::as_str) == Some("USER_INPUT") {
            if let Some(c) = e.get("content").and_then(Value::as_str) {
                let cand = clean_one_line(c, 64);
                if !cand.is_empty() {
                    first_user_text = cand;
                    break;
                }
            }
        }
    }

    let mut last_user_text = String::new();
    let mut last_reply_text = String::new();
    let mut last_focus = String::new();
    let mut last_tool = String::new();
    let mut last_model = String::new();
    let mut latest_status_raw = String::new();
    let mut latest_is_tool_call = false;
    let mut latest_is_user = false;
    let mut latest_asks_user = false;

    for e in &tail_entries {
        let etype = e.get("type").and_then(Value::as_str).unwrap_or("");
        let src = e.get("source").and_then(Value::as_str).unwrap_or("");
        if let Some(st) = e.get("status").and_then(Value::as_str) {
            latest_status_raw = st.to_string();
        }
        if let Some(m) = e.get("model").and_then(Value::as_str) {
            if !m.is_empty() {
                last_model = m.to_string();
            }
        }

        if etype == "USER_INPUT" || src == "USER_EXPLICIT" {
            if let Some(c) = e.get("content").and_then(Value::as_str) {
                let txt = clean_one_line(c, 90);
                if !txt.is_empty() {
                    last_user_text = txt;
                }
            }
            latest_is_user = true;
            latest_is_tool_call = false;
            latest_asks_user = false;
            continue;
        }

        if etype == "PLANNER_RESPONSE" {
            latest_is_user = false;
            if let Some(tcalls) = e.get("tool_calls").and_then(Value::as_array) {
                if !tcalls.is_empty() {
                    latest_is_tool_call = true;
                    latest_asks_user = false;
                    for tc in tcalls {
                        let tname = tc.get("name").and_then(Value::as_str).unwrap_or("");
                        if !tname.is_empty() {
                            last_tool = tname.to_string();
                        }
                        if tname == "update_focus" {
                            let args = parse_tool_args(tc.get("arguments"));
                            if let Some(focus) = args.get("focus").and_then(Value::as_str) {
                                let cleaned = clean_one_line(focus, 90);
                                if !cleaned.is_empty() {
                                    last_focus = cleaned;
                                }
                            }
                        }
                        if is_ask_tool(tname) {
                            latest_asks_user = true;
                        }
                    }
                } else {
                    latest_is_tool_call = false;
                    latest_asks_user = false;
                }
            } else {
                latest_is_tool_call = false;
                latest_asks_user = false;
            }
            if let Some(c) = e.get("content").and_then(Value::as_str) {
                let content = clean_one_line(c, 100);
                if !content.is_empty() {
                    last_reply_text = content;
                }
            }
        } else if etype == "GENERIC" && src == "MODEL" {
            if let Some(c) = e.get("content").and_then(Value::as_str) {
                let content = clean_one_line(c, 100);
                if !content.is_empty() {
                    last_reply_text = content;
                }
            }
        }
    }

    let mut title = extract_plan_title(conv_dir);
    if title.is_empty() {
        title = first_user_text;
    }
    if title.is_empty() {
        title = last_user_text.clone();
    }
    if title.is_empty() {
        let short_id: String = conv_id.chars().take(8).collect();
        title = format!("agy-{short_id}");
    }
    if title.chars().count() > 56 {
        let mut s: String = title.chars().take(53).collect();
        while s.ends_with(' ') {
            s.pop();
        }
        s.push_str("...");
        title = s;
    }

    let age = (now - mtime).max(0.0);
    let has_reply = !last_reply_text.is_empty() || latest_asks_user;

    let status = if is_active_tool_status(&latest_status_raw) {
        Status::Running
    } else if age < 45.0 && (latest_is_user || (latest_is_tool_call && !latest_asks_user)) {
        Status::Running
    } else if latest_asks_user || (has_reply && age < 10800.0) {
        Status::Waiting
    } else {
        Status::Idle
    };

    let progress = if status == Status::Running {
        if !last_focus.is_empty() {
            last_focus.clone()
        } else if !last_tool.is_empty() {
            format!("Running tool: {last_tool}")
        } else if !last_user_text.is_empty() {
            format!("Processing: {last_user_text}")
        } else {
            "Processing...".to_string()
        }
    } else if latest_asks_user {
        if !last_reply_text.is_empty() {
            last_reply_text
        } else {
            let t = if last_tool.is_empty() { "input" } else { &last_tool };
            format!("Waiting on {t}")
        }
    } else if !last_reply_text.is_empty() {
        last_reply_text
    } else if !last_user_text.is_empty() {
        last_user_text
    } else {
        "No summary".to_string()
    };

    let mut meta = Map::new();
    meta.insert("conv_id".into(), json!(conv_id));
    meta.insert("model".into(), json!(last_model));
    meta.insert("tool".into(), json!(last_tool));
    meta.insert("has_reply".into(), json!(has_reply));
    meta.insert("focus".into(), json!(last_focus));

    SessionSnapshot {
        id: sid.to_string(),
        title,
        source: "antigravity".into(),
        status,
        progress,
        updated_at: mtime,
        workspace_path: None,
        meta,
        is_subagent,
    }
}
