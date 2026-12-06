//! Core data models, status definitions, and text sanitization helpers.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

/// Return the active user home directory, honoring USERPROFILE/HOME overrides in tests and portable setups.
pub fn effective_home_dir() -> PathBuf {
    #[cfg(windows)]
    if let Some(p) = std::env::var_os("USERPROFILE").filter(|v| !v.is_empty()) {
        return PathBuf::from(p);
    }
    if let Some(p) = std::env::var_os("HOME").filter(|v| !v.is_empty()) {
        return PathBuf::from(p);
    }
    dirs::home_dir().unwrap_or_else(|| PathBuf::from("."))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    Running,
    Waiting,
    Idle,
    Error,
}

impl Status {
    pub fn from_lossy(raw: &str) -> Self {
        match raw.trim().to_ascii_lowercase().as_str() {
            "running" => Status::Running,
            "waiting" => Status::Waiting,
            "error" => Status::Error,
            _ => Status::Idle,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Status::Running => "running",
            Status::Waiting => "waiting",
            Status::Idle => "idle",
            Status::Error => "error",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionSnapshot {
    pub id: String,
    pub title: String,
    pub source: String,
    pub status: Status,
    pub progress: String,
    pub updated_at: f64,
    pub workspace_path: Option<String>,
    pub meta: Map<String, Value>,
    pub is_subagent: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EnrichedSession {
    pub id: String,
    pub title: String,
    pub source: String,
    pub status: Status,
    pub raw_status: Status,
    pub progress: String,
    pub updated_at: f64,
    pub workspace_path: Option<String>,
    pub meta: Map<String, Value>,
    pub is_subagent: bool,
    pub pinned: bool,
    pub hidden: bool,
    pub acked: bool,
    pub overdue: bool,
    pub note: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Counts {
    pub running: usize,
    pub waiting: usize,
    pub idle: usize,
    pub error: usize,
    pub overdue: usize,
    pub total: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppSettings {
    #[serde(default = "default_true")]
    pub sound: bool,
    #[serde(default = "default_true")]
    pub toast: bool,
    #[serde(default = "default_stale_minutes")]
    pub stale_minutes: i64,
    #[serde(default)]
    pub show_subagents: bool,
    #[serde(default = "default_poll_seconds")]
    pub poll_seconds: f64,
    #[serde(default = "default_opacity")]
    pub opacity: u8,
    #[serde(default = "default_language")]
    pub language: String,
}

fn default_true() -> bool {
    true
}

fn default_stale_minutes() -> i64 {
    15
}

fn default_poll_seconds() -> f64 {
    2.0
}

fn default_opacity() -> u8 {
    100
}

fn default_language() -> String {
    "en".to_string()
}

pub fn normalize_language(raw: &str) -> String {
    let lower = raw.trim().to_ascii_lowercase().replace('_', "-");
    if lower == "zh" || lower.starts_with("zh-cn") || lower.starts_with("zh-hans") {
        "zh-CN".to_string()
    } else {
        "en".to_string()
    }
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            sound: true,
            toast: true,
            stale_minutes: 15,
            show_subagents: false,
            poll_seconds: 2.0,
            opacity: 100,
            language: default_language(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HudState {
    #[serde(default)]
    pub expanded: bool,
    #[serde(default = "default_theme")]
    pub theme: String,
    #[serde(default)]
    pub x: Option<i32>,
    #[serde(default)]
    pub y: Option<i32>,
}

fn default_theme() -> String {
    "light".to_string()
}

impl Default for HudState {
    fn default() -> Self {
        Self {
            expanded: false,
            theme: default_theme(),
            x: None,
            y: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SnapshotPayload {
    pub sessions: Vec<EnrichedSession>,
    pub counts: Counts,
    pub settings: AppSettings,
    pub watched_repos: Vec<String>,
    pub server_time: f64,
}

pub fn unix_now() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs_f64())
        .unwrap_or(0.0)
}

fn strip_tag_block(input: &str, open_tag: &str, close_tag: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut rest = input;
    while let Some(start) = rest.find(open_tag) {
        out.push_str(&rest[..start]);
        let after_open = &rest[start + open_tag.len()..];
        if let Some(end) = after_open.find(close_tag) {
            rest = &after_open[end + close_tag.len()..];
        } else {
            rest = "";
            break;
        }
    }
    out.push_str(rest);
    out
}

fn strip_xml_tags(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let bytes = input.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'<' {
            let next = bytes.get(i + 1).copied();
            let looks_like_tag = matches!(next, Some(b'A'..=b'Z' | b'a'..=b'z' | b'/' | b'_' | b'!'));
            if looks_like_tag {
                if let Some(rel_close) = input[i + 1..].find('>') {
                    if rel_close <= 120 && !input[i + 1..i + 1 + rel_close].contains('\n') {
                        out.push(' ');
                        i = i + 1 + rel_close + 1;
                        continue;
                    }
                }
            }
        }
        let ch = input[i..].chars().next().unwrap();
        out.push(ch);
        i += ch.len_utf8();
    }
    out
}

fn unwrap_markdown_links(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut rest = input;
    while let Some(lb) = rest.find('[') {
        out.push_str(&rest[..lb]);
        let after_lb = &rest[lb + 1..];
        if let Some(rb) = after_lb.find("](") {
            let label = &after_lb[..rb];
            let after_mid = &after_lb[rb + 2..];
            if let Some(rp) = after_mid.find(')') {
                let target = &after_mid[..rp];
                if !label.contains('\n') && !target.contains('\n') {
                    out.push_str(label);
                    rest = &after_mid[rp + 1..];
                    continue;
                }
            }
        }
        out.push('[');
        rest = after_lb;
    }
    out.push_str(rest);
    out
}

fn strip_file_urls(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut rest = input;
    while let Some(pos) = rest.find("file:///") {
        out.push_str(&rest[..pos]);
        let after = &rest[pos + 8..];
        let end = after
            .find(|c: char| c.is_whitespace() || matches!(c, ')' | ']' | '"' | '\''))
            .unwrap_or(after.len());
        rest = &after[end..];
    }
    out.push_str(rest);
    out
}

/// Sanitize agent logs/markdown into a crisp single-line summary without losing UTF-8 safety.
pub fn clean_one_line(raw: &str, max_len: usize) -> String {
    if raw.is_empty() || max_len == 0 {
        return String::new();
    }
    let s = strip_tag_block(raw, "<CONTEXT_SUMMARY>", "</CONTEXT_SUMMARY>");
    let s = strip_tag_block(&s, "<SYSTEM_MESSAGE>", "</SYSTEM_MESSAGE>");
    let s = strip_tag_block(&s, "<ADDITIONAL_METADATA>", "</ADDITIONAL_METADATA>");
    let s = strip_xml_tags(&s);
    let s = unwrap_markdown_links(&s);
    let s = strip_file_urls(&s);
    let s = s.replace("**", "").replace("__", "").replace('`', "");

    let mut collapsed = String::with_capacity(s.len());
    let mut prev_space = true;
    for raw_line in s.lines() {
        let trimmed = raw_line.trim().trim_start_matches('#').trim();
        if trimmed.is_empty() {
            continue;
        }
        if !collapsed.is_empty() && !prev_space {
            collapsed.push(' ');
            prev_space = true;
        }
        for word in trimmed.split_whitespace() {
            if !prev_space {
                collapsed.push(' ');
            }
            collapsed.push_str(word);
            prev_space = false;
        }
    }

    let char_count = collapsed.chars().count();
    if char_count <= max_len {
        return collapsed;
    }
    if max_len <= 3 {
        return collapsed.chars().take(max_len).collect();
    }
    let mut cut: String = collapsed.chars().take(max_len - 3).collect();
    while cut.ends_with(' ') {
        cut.pop();
    }
    cut.push_str("...");
    cut
}

pub fn truncate_chars(text: &str, max_chars: usize) -> String {
    let count = text.chars().count();
    if count <= max_chars || max_chars <= 2 {
        return text.to_string();
    }
    let mut s: String = text.chars().take(max_chars - 2).collect();
    while s.ends_with(' ') {
        s.pop();
    }
    s.push_str("..");
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clean_one_line_strips_xml_links_and_cjk_safely() {
        let raw = "<CONTEXT_SUMMARY>internal summary\nignore</CONTEXT_SUMMARY><USER_REQUEST>\n# Fix bug\nPlease check `auth.py`\n</USER_REQUEST>";
        assert_eq!(clean_one_line(raw, 80), "Fix bug Please check auth.py");

        let md_raw = "Updated [release.yml](file:///D:/Context%20Switch/.github/workflows/release.yml) and see [Actions](https://github.com/huh7i5/context-switch/actions)";
        assert_eq!(clean_one_line(md_raw, 100), "Updated release.yml and see Actions");

        let cjk = "已完成双列卡片重排与纯白灵动岛优化并验证通过";
        let truncated = clean_one_line(cjk, 12);
        assert_eq!(truncated.chars().count(), 12);
        assert!(truncated.ends_with("..."));
    }
}
