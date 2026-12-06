//! Thread-safe persistent JSON store (~/.context-switch/state.json).

use crate::models::{effective_home_dir, normalize_language, AppSettings, HudState};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PersistedState {
    #[serde(default)]
    pub pinned: Vec<String>,
    #[serde(default)]
    pub hidden: Vec<String>,
    #[serde(default)]
    pub acked_at: HashMap<String, f64>,
    #[serde(default)]
    pub notes: HashMap<String, String>,
    #[serde(default)]
    pub custom_titles: HashMap<String, String>,
    #[serde(default)]
    pub watched_repos: Vec<String>,
    #[serde(default)]
    pub settings: AppSettings,
    #[serde(default)]
    pub hud: HudState,
}

#[derive(Debug, Clone, Default)]
pub struct HudPatch {
    pub expanded: Option<bool>,
    pub theme: Option<String>,
    pub x: Option<Option<i32>>,
    pub y: Option<Option<i32>>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct SettingsPatch {
    pub sound: Option<bool>,
    pub toast: Option<bool>,
    pub show_subagents: Option<bool>,
    pub stale_minutes: Option<i64>,
    pub poll_seconds: Option<f64>,
    pub opacity: Option<u8>,
    pub language: Option<String>,
}

pub fn default_state_path() -> PathBuf {
    effective_home_dir()
        .join(".context-switch")
        .join("state.json")
}

#[derive(Clone)]
pub struct StateStore {
    path: PathBuf,
    data: Arc<Mutex<PersistedState>>,
}

impl StateStore {
    pub fn new(path: Option<PathBuf>) -> Self {
        let target = path.unwrap_or_else(default_state_path);
        let loaded = Self::load_from(&target);
        Self {
            path: target,
            data: Arc::new(Mutex::new(loaded)),
        }
    }

    fn load_from(path: &Path) -> PersistedState {
        let Ok(raw) = fs::read_to_string(path) else {
            return PersistedState::default();
        };
        let mut parsed: PersistedState = serde_json::from_str(&raw).unwrap_or_default();
        if parsed.hud.theme != "dark" && parsed.hud.theme != "light" {
            parsed.hud.theme = "light".to_string();
        }
        parsed.settings.stale_minutes = parsed.settings.stale_minutes.clamp(1, 240);
        parsed.settings.poll_seconds = parsed.settings.poll_seconds.clamp(1.0, 30.0);
        parsed.settings.opacity = parsed.settings.opacity.clamp(45, 100);
        parsed.settings.language = normalize_language(&parsed.settings.language);
        parsed
    }

    fn save_locked(path: &Path, state: &PersistedState) {
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let tmp = path.with_extension("json.tmp");
        if let Ok(json) = serde_json::to_string_pretty(state) {
            if fs::write(&tmp, json).is_ok() {
                let _ = fs::rename(&tmp, path);
            }
        }
    }

    pub fn snapshot(&self) -> PersistedState {
        self.data.lock().unwrap().clone()
    }

    pub fn toggle_pin(&self, session_id: &str, force: Option<bool>) -> bool {
        let mut guard = self.data.lock().unwrap();
        let currently = guard.pinned.iter().any(|x| x == session_id);
        let target = force.unwrap_or(!currently);
        if target && !currently {
            guard.pinned.push(session_id.to_string());
        } else if !target && currently {
            guard.pinned.retain(|x| x != session_id);
        }
        Self::save_locked(&self.path, &guard);
        target
    }

    pub fn toggle_hide(&self, session_id: &str, force: Option<bool>) -> bool {
        let mut guard = self.data.lock().unwrap();
        let currently = guard.hidden.iter().any(|x| x == session_id);
        let target = force.unwrap_or(!currently);
        if target && !currently {
            guard.hidden.push(session_id.to_string());
        } else if !target && currently {
            guard.hidden.retain(|x| x != session_id);
        }
        Self::save_locked(&self.path, &guard);
        target
    }

    pub fn ack(&self, session_id: &str, timestamp: f64) {
        let mut guard = self.data.lock().unwrap();
        let prev = guard.acked_at.get(session_id).copied().unwrap_or(0.0);
        guard.acked_at.insert(session_id.to_string(), prev.max(timestamp));
        Self::save_locked(&self.path, &guard);
    }

    pub fn ack_many(&self, pairs: &[(String, f64)]) {
        if pairs.is_empty() {
            return;
        }
        let mut guard = self.data.lock().unwrap();
        for (sid, ts) in pairs {
            let prev = guard.acked_at.get(sid).copied().unwrap_or(0.0);
            guard.acked_at.insert(sid.clone(), prev.max(*ts));
        }
        Self::save_locked(&self.path, &guard);
    }

    pub fn set_note(&self, session_id: &str, note: &str) -> String {
        let joined: String = note
            .trim()
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty())
            .collect::<Vec<_>>()
            .join(" ");
        let clean: String = joined.chars().take(160).collect();

        let mut guard = self.data.lock().unwrap();
        if clean.is_empty() {
            guard.notes.remove(session_id);
        } else {
            guard.notes.insert(session_id.to_string(), clean.clone());
        }
        Self::save_locked(&self.path, &guard);
        clean
    }

    pub fn set_custom_title(&self, session_id: &str, title: &str) -> String {
        let joined: String = title
            .trim()
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty())
            .collect::<Vec<_>>()
            .join(" ");
        let clean: String = joined.chars().take(80).collect();

        let mut guard = self.data.lock().unwrap();
        if clean.is_empty() {
            guard.custom_titles.remove(session_id);
        } else {
            guard.custom_titles.insert(session_id.to_string(), clean.clone());
        }
        Self::save_locked(&self.path, &guard);
        clean
    }

    pub fn add_repo(&self, repo_path: &str) -> Vec<String> {
        let expanded = expand_tilde(repo_path);
        let norm = fs::canonicalize(&expanded)
            .map(|p| clean_win_verbatim(p))
            .unwrap_or_else(|_| expanded.to_string_lossy().to_string());
        let mut guard = self.data.lock().unwrap();
        if !guard.watched_repos.iter().any(|r| r == &norm) {
            guard.watched_repos.push(norm);
            Self::save_locked(&self.path, &guard);
        }
        guard.watched_repos.clone()
    }

    pub fn remove_repo(&self, repo_path: &str) -> Vec<String> {
        let expanded = expand_tilde(repo_path);
        let norm = fs::canonicalize(&expanded)
            .map(|p| clean_win_verbatim(p))
            .unwrap_or_else(|_| expanded.to_string_lossy().to_string());
        let mut guard = self.data.lock().unwrap();
        guard
            .watched_repos
            .retain(|r| r != repo_path && r != &norm);
        Self::save_locked(&self.path, &guard);
        guard.watched_repos.clone()
    }

    pub fn update_settings(&self, patch: &SettingsPatch) -> AppSettings {
        let mut guard = self.data.lock().unwrap();
        if let Some(v) = patch.sound {
            guard.settings.sound = v;
        }
        if let Some(v) = patch.toast {
            guard.settings.toast = v;
        }
        if let Some(v) = patch.show_subagents {
            guard.settings.show_subagents = v;
        }
        if let Some(v) = patch.stale_minutes {
            guard.settings.stale_minutes = v.clamp(1, 240);
        }
        if let Some(v) = patch.poll_seconds {
            guard.settings.poll_seconds = v.clamp(1.0, 30.0);
        }
        if let Some(v) = patch.opacity {
            guard.settings.opacity = v.clamp(45, 100);
        }
        if let Some(ref lang) = patch.language {
            guard.settings.language = normalize_language(lang);
        }
        Self::save_locked(&self.path, &guard);
        guard.settings.clone()
    }

    pub fn update_settings_json(&self, patch: &Value) -> AppSettings {
        let parsed: SettingsPatch = serde_json::from_value(patch.clone()).unwrap_or_default();
        self.update_settings(&parsed)
    }

    pub fn update_hud(&self, patch: HudPatch) -> HudState {
        let mut guard = self.data.lock().unwrap();
        if let Some(exp) = patch.expanded {
            guard.hud.expanded = exp;
        }
        if let Some(theme) = patch.theme {
            if theme == "dark" || theme == "light" {
                guard.hud.theme = theme;
            }
        }
        if let Some(x) = patch.x {
            guard.hud.x = x;
        }
        if let Some(y) = patch.y {
            guard.hud.y = y;
        }
        Self::save_locked(&self.path, &guard);
        guard.hud.clone()
    }
}

fn expand_tilde(raw: &str) -> PathBuf {
    if raw == "~" {
        return effective_home_dir();
    }
    if let Some(rest) = raw.strip_prefix("~/").or_else(|| raw.strip_prefix("~\\")) {
        return effective_home_dir().join(rest);
    }
    PathBuf::from(raw)
}

fn clean_win_verbatim(path: PathBuf) -> String {
    let s = path.to_string_lossy().to_string();
    #[cfg(windows)]
    if let Some(stripped) = s.strip_prefix(r"\\?\") {
        return stripped.to_string();
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hud_defaults_and_persistence_work() {
        let tmp = std::env::temp_dir().join(format!("cs_store_test_{}", std::process::id()));
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(&tmp).unwrap();
        let file = tmp.join("state.json");

        let s1 = StateStore::new(Some(file.clone()));
        assert!(!s1.snapshot().hud.expanded);
        assert_eq!(s1.snapshot().hud.theme, "light");

        s1.update_hud(HudPatch {
            expanded: Some(true),
            theme: Some("dark".into()),
            x: Some(Some(240)),
            y: Some(Some(32)),
        });
        s1.set_note("demo:1", "Test next note");
        s1.update_settings(&SettingsPatch {
            opacity: Some(20),
            language: Some("zh-hans".into()),
            ..Default::default()
        });

        let s2 = StateStore::new(Some(file));
        let snap = s2.snapshot();
        assert!(snap.hud.expanded);
        assert_eq!(snap.hud.theme, "dark");
        assert_eq!(snap.hud.x, Some(240));
        assert_eq!(snap.notes.get("demo:1").map(String::as_str), Some("Test next note"));
        assert_eq!(snap.settings.opacity, 45);
        assert_eq!(snap.settings.language, "zh-CN");
        let _ = fs::remove_dir_all(&tmp);
    }
}
