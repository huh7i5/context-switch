//! Read-only watcher for user-registered local Git repositories.

use crate::models::{clean_one_line, unix_now, SessionSnapshot, Status};
use serde_json::{json, Map};
use sha1::{Digest, Sha1};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::Command;

#[cfg(windows)]
use std::os::windows::process::CommandExt;

fn run_git(repo: &Path, args: &[&str]) -> Option<String> {
    let mut cmd = Command::new("git");
    cmd.arg("-C").arg(repo).args(args);
    #[cfg(windows)]
    cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    let out = cmd.output().ok()?;
    if !out.status.success() {
        return None;
    }
    Some(String::from_utf8_lossy(&out.stdout).to_string())
}

pub struct GitRepoWatcher {
    refresh_seconds: f64,
    cache: HashMap<String, (f64, SessionSnapshot)>,
}

impl GitRepoWatcher {
    pub fn new(refresh_seconds: f64) -> Self {
        Self {
            refresh_seconds,
            cache: HashMap::new(),
        }
    }

    pub fn scan(&mut self, repo_paths: &[String], now: Option<f64>) -> Vec<SessionSnapshot> {
        let now = now.unwrap_or_else(unix_now);
        let mut out = Vec::new();
        for raw in repo_paths {
            let repo = PathBuf::from(raw);
            if !repo.is_dir() {
                continue;
            }
            let mut hasher = Sha1::new();
            hasher.update(repo.to_string_lossy().as_bytes());
            let digest = hasher.finalize();
            let mut hex = String::with_capacity(40);
            for b in digest {
                use std::fmt::Write;
                let _ = write!(hex, "{b:02x}");
            }
            let sid = format!("git:{}", &hex[..10]);
            if let Some((ts, cached)) = self.cache.get(&sid) {
                if (now - *ts) < self.refresh_seconds {
                    out.push(cached.clone());
                    continue;
                }
            }
            let snap = inspect_repo(&sid, &repo, now);
            self.cache.insert(sid, (now, snap.clone()));
            out.push(snap);
        }
        out
    }
}

fn inspect_repo(sid: &str, repo: &Path, now: f64) -> SessionSnapshot {
    let title = repo
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or(&repo.to_string_lossy())
        .to_string();

    let Some(status_out) = run_git(repo, &["status", "--porcelain", "-b"]) else {
        let mut meta = Map::new();
        meta.insert("dirty_count".into(), json!(0));
        return SessionSnapshot {
            id: sid.to_string(),
            title,
            source: "git".into(),
            status: Status::Idle,
            progress: "Not a git repository".into(),
            updated_at: now,
            workspace_path: Some(repo.to_string_lossy().to_string()),
            meta,
            is_subagent: false,
        };
    };

    let mut lines = status_out.lines();
    let mut branch = "HEAD".to_string();
    let mut dirty_count = 0usize;
    if let Some(first) = lines.next() {
        if let Some(header) = first.strip_prefix("## ") {
            branch = header.split("...").next().unwrap_or(header).trim().to_string();
        } else if !first.trim().is_empty() {
            dirty_count += 1;
        }
    }
    for ln in lines {
        if !ln.trim().is_empty() {
            dirty_count += 1;
        }
    }

    let mut commit_ts = now;
    let mut commit_msg = "No commits".to_string();
    if let Some(log_out) = run_git(repo, &["log", "-1", "--format=%ct|%s"]) {
        if let Some((ts_str, msg)) = log_out.trim().split_once('|') {
            commit_ts = ts_str.parse::<f64>().unwrap_or(now);
            let cleaned = clean_one_line(msg, 65);
            if !cleaned.is_empty() {
                commit_msg = cleaned;
            }
        }
    }

    let dirty_label = if dirty_count > 0 {
        format!("{dirty_count} modified")
    } else {
        "clean".to_string()
    };
    let progress = format!("{branch} | {dirty_label} | {commit_msg}");
    let updated_at = if dirty_count == 0 {
        commit_ts.max(now - 86400.0 * 30.0)
    } else {
        now
    };

    let mut meta = Map::new();
    meta.insert("branch".into(), json!(branch));
    meta.insert("dirty_count".into(), json!(dirty_count));

    SessionSnapshot {
        id: sid.to_string(),
        title,
        source: "git".into(),
        status: Status::Idle,
        progress,
        updated_at,
        workspace_path: Some(repo.to_string_lossy().to_string()),
        meta,
        is_subagent: false,
    }
}
