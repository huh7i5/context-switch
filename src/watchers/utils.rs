//! Shared watcher utilities: bounded head/tail file reading and hot-directory cache checks.

use crate::models::SessionSnapshot;
use serde_json::Value;
use std::collections::HashMap;
use std::fs::{self, File};
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, UNIX_EPOCH};

pub fn mtime_secs_and_size(meta: &fs::Metadata) -> (f64, u64) {
    let mtime = meta
        .modified()
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_secs_f64())
        .unwrap_or(0.0);
    (mtime, meta.len())
}

pub fn mtime_nanos(meta: &fs::Metadata) -> Option<i128> {
    meta.modified()
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_nanos() as i128)
}

/// Read head and tail non-empty lines of a file without loading multi-MB logs into memory.
pub fn read_head_and_tail_lines(
    path: &Path,
    head_bytes: usize,
    tail_bytes: usize,
) -> (Vec<String>, Vec<String>) {
    let Ok(meta) = fs::metadata(path) else {
        return (Vec::new(), Vec::new());
    };
    let size = meta.len() as usize;
    if size == 0 {
        return (Vec::new(), Vec::new());
    }
    let Ok(mut fh) = File::open(path) else {
        return (Vec::new(), Vec::new());
    };

    if size <= head_bytes + tail_bytes {
        let mut buf = Vec::with_capacity(size);
        if fh.read_to_end(&mut buf).is_err() {
            return (Vec::new(), Vec::new());
        }
        let text = String::from_utf8_lossy(&buf);
        let lines: Vec<String> = text
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty())
            .map(ToOwned::to_owned)
            .collect();
        return (lines.clone(), lines);
    }

    let mut head_buf = vec![0u8; head_bytes];
    let n_head = fh.read(&mut head_buf).unwrap_or(0);
    head_buf.truncate(n_head);
    let head_str = String::from_utf8_lossy(&head_buf);
    let mut head_lines: Vec<String> = head_str
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(ToOwned::to_owned)
        .collect();
    if head_lines.len() > 1 {
        head_lines.pop();
    }

    let offset = size.saturating_sub(tail_bytes) as u64;
    if fh.seek(SeekFrom::Start(offset)).is_err() {
        return (head_lines, Vec::new());
    }
    let mut tail_buf = Vec::with_capacity(tail_bytes);
    if fh.read_to_end(&mut tail_buf).is_err() {
        return (head_lines, Vec::new());
    }
    let tail_str = String::from_utf8_lossy(&tail_buf);
    let mut tail_lines: Vec<String> = tail_str
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(ToOwned::to_owned)
        .collect();
    if tail_lines.len() > 1 {
        tail_lines.remove(0);
    }
    (head_lines, tail_lines)
}

pub fn parse_json_lines(lines: &[String]) -> Vec<Value> {
    lines
        .iter()
        .filter_map(|ln| serde_json::from_str::<Value>(ln).ok())
        .filter(|v| v.is_object())
        .collect()
}

/// Return true when cached directory mtimes still match and no directory was recently modified.
pub fn is_dir_cache_fresh(
    dir_mtimes: &HashMap<PathBuf, i128>,
    last_walk: Option<Instant>,
    ttl_seconds: f64,
    hot_seconds: f64,
    wall_now: f64,
) -> bool {
    if dir_mtimes.is_empty() {
        return false;
    }
    let Some(walked_at) = last_walk else {
        return false;
    };
    if walked_at.elapsed() >= Duration::from_secs_f64(ttl_seconds) {
        return false;
    }
    for (dir, prev_ns) in dir_mtimes {
        let prev_sec = (*prev_ns as f64) / 1_000_000_000.0;
        if (wall_now - prev_sec).abs() < hot_seconds {
            return false;
        }
        let Ok(meta) = fs::metadata(dir) else {
            return false;
        };
        let Some(cur_ns) = mtime_nanos(&meta) else {
            return false;
        };
        if cur_ns != *prev_ns {
            return false;
        }
    }
    true
}

pub fn refresh_time_status(mut snap: SessionSnapshot, now: f64) -> SessionSnapshot {
    let age = (now - snap.updated_at).max(0.0);
    let has_reply = snap
        .meta
        .get("has_reply")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    match snap.status {
        crate::models::Status::Running if age > 90.0 => {
            snap.status = if has_reply {
                crate::models::Status::Waiting
            } else {
                crate::models::Status::Idle
            };
        }
        crate::models::Status::Waiting if age > 10800.0 => {
            snap.status = crate::models::Status::Idle;
        }
        _ => {}
    }
    snap
}
