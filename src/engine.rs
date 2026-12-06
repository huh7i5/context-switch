//! Central polling loop, status transition alerts, snapshot versioning, and SSE pub/sub.

use crate::models::{
    clean_one_line, unix_now, Counts, EnrichedSession, SessionSnapshot, SnapshotPayload, Status,
};
use crate::notifier::Notifier;
use crate::store::StateStore;
use crate::watchers::demo::get_demo_sessions;
use crate::watchers::{AntigravityWatcher, ClaudeCodeWatcher, CodexWatcher, GitRepoWatcher};
use serde_json::{json, Map, Value};
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, SyncSender, TrySendError};
use std::sync::{Arc, Condvar, Mutex};
use std::thread::{self, JoinHandle};
use std::time::Duration;

#[derive(Debug, Clone)]
pub struct SseMessage {
    pub event: &'static str,
    pub data_json: String,
}

type VoidCallback = Arc<dyn Fn() + Send + Sync>;

struct EngineInner {
    antigravity: AntigravityWatcher,
    claude: ClaudeCodeWatcher,
    codex: CodexWatcher,
    git: GitRepoWatcher,
    webhooks: HashMap<String, SessionSnapshot>,
    prev_status: HashMap<String, Status>,
    overdue_notified: HashMap<String, f64>,
    demo_anchor_now: Option<f64>,
    seeded: bool,
    latest_payload: SnapshotPayload,
    subscribers: Vec<SyncSender<SseMessage>>,
    has_hud: bool,
    hud_wake_callbacks: Vec<VoidCallback>,
    repaint_callbacks: Vec<VoidCallback>,
    snapshot_version: u64,
    last_structural_sig: String,
}

#[derive(Clone)]
pub struct ContextEngine {
    pub store: StateStore,
    pub notifier: Notifier,
    pub demo_mode: bool,
    inner: Arc<Mutex<EngineInner>>,
    stop_flag: Arc<AtomicBool>,
    stop_signal: Arc<(Mutex<bool>, Condvar)>,
    worker: Arc<Mutex<Option<JoinHandle<()>>>>,
}

impl ContextEngine {
    pub fn new(store: StateStore, notifier: Notifier, demo_mode: bool) -> Self {
        Self::with_roots(store, notifier, demo_mode, None, None, None)
    }

    pub fn with_roots(
        store: StateStore,
        notifier: Notifier,
        demo_mode: bool,
        agy_root: Option<PathBuf>,
        claude_root: Option<PathBuf>,
        codex_root: Option<PathBuf>,
    ) -> Self {
        let init_state = store.snapshot();
        let initial_payload = SnapshotPayload {
            sessions: Vec::new(),
            counts: Counts::default(),
            settings: init_state.settings,
            watched_repos: init_state.watched_repos,
            server_time: unix_now(),
        };
        let inner = EngineInner {
            antigravity: AntigravityWatcher::new(agy_root, 35),
            claude: ClaudeCodeWatcher::new(claude_root, 25),
            codex: CodexWatcher::new(codex_root, 25),
            git: GitRepoWatcher::new(10.0),
            webhooks: HashMap::new(),
            prev_status: HashMap::new(),
            overdue_notified: HashMap::new(),
            demo_anchor_now: None,
            seeded: false,
            latest_payload: initial_payload,
            subscribers: Vec::new(),
            has_hud: false,
            hud_wake_callbacks: Vec::new(),
            repaint_callbacks: Vec::new(),
            snapshot_version: 0,
            last_structural_sig: String::new(),
        };
        Self {
            store,
            notifier,
            demo_mode,
            inner: Arc::new(Mutex::new(inner)),
            stop_flag: Arc::new(AtomicBool::new(false)),
            stop_signal: Arc::new((Mutex::new(false), Condvar::new())),
            worker: Arc::new(Mutex::new(None)),
        }
    }

    pub fn start(&self) {
        self.poll_once(None, true);
        let mut guard = self.worker.lock().unwrap();
        if guard.is_some() {
            return;
        }
        self.stop_flag.store(false, Ordering::SeqCst);
        *self.stop_signal.0.lock().unwrap() = false;

        let engine = self.clone();
        let handle = thread::Builder::new()
            .name("ContextEngineLoop".into())
            .spawn(move || engine.run_loop())
            .expect("spawn ContextEngineLoop");
        *guard = Some(handle);
    }

    pub fn stop(&self) {
        self.stop_flag.store(true, Ordering::SeqCst);
        {
            let (lock, cvar) = &*self.stop_signal;
            let mut stopped = lock.lock().unwrap();
            *stopped = true;
            cvar.notify_all();
        }
        if let Some(handle) = self.worker.lock().unwrap().take() {
            let _ = handle.join();
        }
    }

    fn run_loop(&self) {
        let (lock, cvar) = &*self.stop_signal;
        while !self.stop_flag.load(Ordering::SeqCst) {
            let poll_sec = self.store.snapshot().settings.poll_seconds.max(1.0);
            let wait_dur = Duration::from_secs_f64(poll_sec);
            let stopped = lock.lock().unwrap();
            let (guard, _) = cvar.wait_timeout_while(stopped, wait_dur, |s| !*s).unwrap();
            if *guard || self.stop_flag.load(Ordering::SeqCst) {
                break;
            }
            drop(guard);
            self.poll_once(None, true);
        }
    }

    pub fn subscribe(&self) -> mpsc::Receiver<SseMessage> {
        let (tx, rx) = mpsc::sync_channel(32);
        self.inner.lock().unwrap().subscribers.push(tx);
        rx
    }

    pub fn set_has_hud(&self, active: bool) {
        self.inner.lock().unwrap().has_hud = active;
    }

    pub fn has_hud(&self) -> bool {
        self.inner.lock().unwrap().has_hud
    }

    pub fn register_hud_wake(&self, cb: VoidCallback) {
        self.inner.lock().unwrap().hud_wake_callbacks.push(cb);
    }

    pub fn register_repaint(&self, cb: VoidCallback) {
        self.inner.lock().unwrap().repaint_callbacks.push(cb);
    }

    pub fn request_hud_show(&self) -> bool {
        let (active, cbs) = {
            let g = self.inner.lock().unwrap();
            (g.has_hud, g.hud_wake_callbacks.clone())
        };
        if !active {
            return false;
        }
        for cb in cbs {
            cb();
        }
        true
    }

    #[allow(dead_code)]
    pub fn get_snapshot_version(&self) -> u64 {
        self.inner.lock().unwrap().snapshot_version
    }

    pub fn get_snapshot(&self) -> SnapshotPayload {
        self.inner.lock().unwrap().latest_payload.clone()
    }

    fn broadcast(&self, event: &'static str, data_json: String) {
        let msg = SseMessage { event, data_json };
        let mut g = self.inner.lock().unwrap();
        g.subscribers.retain(|tx| match tx.try_send(msg.clone()) {
            Ok(()) => true,
            Err(TrySendError::Full(_)) => true,
            Err(TrySendError::Disconnected(_)) => false,
        });
    }

    pub fn ingest_webhook(&self, payload: &Value, now: Option<f64>) -> SnapshotPayload {
        let now = now.unwrap_or_else(unix_now);
        let raw_id = payload
            .get("id")
            .or_else(|| payload.get("session_id"))
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim()
            .to_string();
        let title_src = payload
            .get("title")
            .and_then(Value::as_str)
            .filter(|s| !s.trim().is_empty())
            .unwrap_or(if raw_id.is_empty() { "Webhook Session" } else { &raw_id });
        let title = clean_one_line(title_src, 56);
        let sid = if raw_id.starts_with("webhook:") {
            raw_id
        } else if !raw_id.is_empty() {
            format!("webhook:{raw_id}")
        } else {
            format!("webhook:{title}")
        };
        let status = Status::from_lossy(payload.get("status").and_then(Value::as_str).unwrap_or("idle"));
        let source = payload
            .get("source")
            .and_then(Value::as_str)
            .unwrap_or("webhook")
            .to_ascii_lowercase();
        let progress = clean_one_line(
            payload.get("progress").and_then(Value::as_str).unwrap_or(""),
            100,
        );
        let workspace_path = payload
            .get("workspace_path")
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty())
            .map(ToOwned::to_owned);
        let meta = payload
            .get("meta")
            .and_then(Value::as_object)
            .cloned()
            .unwrap_or_else(Map::new);

        let snap = SessionSnapshot {
            id: sid.clone(),
            title,
            source,
            status,
            progress,
            updated_at: now,
            workspace_path,
            meta,
            is_subagent: false,
        };
        self.inner.lock().unwrap().webhooks.insert(sid, snap);
        self.poll_once(Some(now), true)
    }

    pub fn build_handoff_text(&self, session_id: &str) -> Option<String> {
        let snap = self.get_snapshot();
        let target = snap.sessions.into_iter().find(|s| s.id == session_id)?;
        let ws = target.workspace_path.as_deref().unwrap_or("N/A");
        let prog = if target.progress.is_empty() { "N/A" } else { &target.progress };
        let note = if target.note.is_empty() { "None" } else { &target.note };
        Some(format!(
            "[ContextSwitch Handoff]\nProject: {}\nSource: {} | Status: {}\nWorkspace: {}\nLatest Progress: {}\nNext Action Note: {}",
            target.title,
            target.source,
            target.status.as_str().to_ascii_uppercase(),
            ws,
            prog,
            note
        ))
    }

    pub fn poll_once(&self, now: Option<f64>, allow_alerts: bool) -> SnapshotPayload {
        let now = now.unwrap_or_else(unix_now);
        let state = self.store.snapshot();
        let pinned_set: HashSet<String> = state.pinned.iter().cloned().collect();
        let hidden_set: HashSet<String> = state.hidden.iter().cloned().collect();
        let stale_sec = (state.settings.stale_minutes.max(1) as f64) * 60.0;
        let show_subagents = state.settings.show_subagents;

        let mut raw_list: Vec<SessionSnapshot> = Vec::new();
        let mut alerts_to_emit: Vec<(String, String, Status, String, f64, &'static str)> = Vec::new();
        let mut repaint_cbs: Vec<VoidCallback> = Vec::new();

        let (payload, changed) = {
            let mut g = self.inner.lock().unwrap();
            if self.demo_mode {
                let anchor = *g.demo_anchor_now.get_or_insert(now);
                raw_list.extend(get_demo_sessions(anchor));
            } else {
                raw_list.extend(g.antigravity.scan(&pinned_set, Some(now)));
                raw_list.extend(g.claude.scan(&pinned_set, Some(now)));
                raw_list.extend(g.codex.scan(&pinned_set, Some(now)));
                raw_list.extend(g.git.scan(&state.watched_repos, Some(now)));
            }
            for wh in g.webhooks.values() {
                raw_list.push(wh.clone());
            }

            let mut merged: HashMap<String, SessionSnapshot> = HashMap::new();
            for item in raw_list {
                merged.insert(item.id.clone(), item);
            }

            let mut counts = Counts::default();
            let mut enriched: Vec<EnrichedSession> = Vec::new();
            let seeded = g.seeded;

            for (sid, snap) in merged {
                let is_pinned = pinned_set.contains(&sid);
                let is_hidden = hidden_set.contains(&sid);
                if snap.is_subagent && !show_subagents && !is_pinned {
                    continue;
                }

                let mut eff_status = snap.status;
                let ack_ts = state.acked_at.get(&sid).copied().unwrap_or(0.0);
                let mut is_acked = false;
                if eff_status == Status::Waiting && snap.updated_at <= ack_ts {
                    eff_status = Status::Idle;
                    is_acked = true;
                }

                let overdue = eff_status == Status::Waiting && (now - snap.updated_at) >= stale_sec;
                let title = state
                    .custom_titles
                    .get(&sid)
                    .filter(|s| !s.is_empty())
                    .cloned()
                    .unwrap_or_else(|| snap.title.clone());
                let note = state.notes.get(&sid).cloned().unwrap_or_default();

                if !is_hidden {
                    counts.total += 1;
                    match eff_status {
                        Status::Running => counts.running += 1,
                        Status::Waiting => counts.waiting += 1,
                        Status::Idle => counts.idle += 1,
                        Status::Error => counts.error += 1,
                    }
                    if overdue {
                        counts.overdue += 1;
                    }
                }

                let prev = g.prev_status.get(&sid).copied();
                if seeded && allow_alerts && !is_hidden {
                    if prev == Some(Status::Running)
                        && matches!(eff_status, Status::Waiting | Status::Error)
                    {
                        alerts_to_emit.push((
                            sid.clone(),
                            title.clone(),
                            eff_status,
                            snap.progress.clone(),
                            now,
                            "state_change",
                        ));
                    } else if overdue && g.overdue_notified.get(&sid).copied() != Some(snap.updated_at) {
                        g.overdue_notified.insert(sid.clone(), snap.updated_at);
                        alerts_to_emit.push((
                            sid.clone(),
                            title.clone(),
                            eff_status,
                            snap.progress.clone(),
                            now,
                            "overdue",
                        ));
                    }
                } else if overdue {
                    g.overdue_notified.insert(sid.clone(), snap.updated_at);
                }

                g.prev_status.insert(sid.clone(), eff_status);

                enriched.push(EnrichedSession {
                    id: sid,
                    title,
                    source: snap.source,
                    status: eff_status,
                    raw_status: snap.status,
                    progress: snap.progress,
                    updated_at: snap.updated_at,
                    workspace_path: snap.workspace_path,
                    meta: snap.meta,
                    is_subagent: snap.is_subagent,
                    pinned: is_pinned,
                    hidden: is_hidden,
                    acked: is_acked,
                    overdue,
                    note,
                });
            }

            enriched.sort_by(|a, b| {
                let key = |r: &EnrichedSession| -> (u8, u8, i64) {
                    let hid = u8::from(r.hidden);
                    let bucket = match r.status {
                        Status::Error => 0,
                        Status::Waiting if r.pinned => 1,
                        Status::Waiting => 2,
                        Status::Running => 3,
                        _ if r.pinned => 4,
                        _ => 5,
                    };
                    let neg_ts = -(r.updated_at * 1000.0) as i64;
                    (hid, bucket, neg_ts)
                };
                key(a).cmp(&key(b))
            });

            let mut sig = String::new();
            for r in &enriched {
                sig.push_str(&format!(
                    "{}|{}|{}|{}|{:.3}|{}|{}|{}|{}|{};",
                    r.id,
                    r.title,
                    r.status.as_str(),
                    r.progress,
                    r.updated_at,
                    r.pinned,
                    r.hidden,
                    r.acked,
                    r.overdue,
                    r.note
                ));
            }
            sig.push_str(&format!(
                "#c:{},{},{},{},{}#s:{},{},{},{},{:.2},{},{}#r:{:?}",
                counts.running,
                counts.waiting,
                counts.idle,
                counts.error,
                counts.overdue,
                state.settings.sound,
                state.settings.toast,
                state.settings.stale_minutes,
                state.settings.show_subagents,
                state.settings.poll_seconds,
                state.settings.opacity,
                state.settings.language,
                state.watched_repos
            ));

            let changed = (!g.seeded) || (sig != g.last_structural_sig);
            let payload = SnapshotPayload {
                sessions: enriched,
                counts,
                settings: state.settings,
                watched_repos: state.watched_repos,
                server_time: now,
            };
            g.latest_payload = payload.clone();
            g.seeded = true;
            if changed {
                g.last_structural_sig = sig;
                g.snapshot_version += 1;
                repaint_cbs = g.repaint_callbacks.clone();
            }
            (payload, changed)
        };

        if changed {
            if let Ok(json) = serde_json::to_string(&payload) {
                self.broadcast("snapshot", json);
            }
            for cb in repaint_cbs {
                cb();
            }
        }

        for (sid, title, status, progress, ts, kind) in alerts_to_emit {
            let label = if kind == "overdue" {
                "Overdue waiting"
            } else if status == Status::Waiting {
                "Needs attention"
            } else {
                "Attention / Error"
            };
            let body = if progress.is_empty() {
                format!("{title} - {label}")
            } else {
                format!("{title} - {progress}")
            };
            self.notifier.notify(
                &format!("ContextSwitch: {label}"),
                &body,
                payload.settings.sound,
                payload.settings.toast,
            );
            let alert_json = json!({
                "type": kind,
                "id": sid,
                "title": title,
                "status": status.as_str(),
                "progress": progress,
                "timestamp": ts,
            })
            .to_string();
            self.broadcast("alert", alert_json);
        }

        payload
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn transition_ack_overdue_and_demo_ack_persist() {
        let tmp = std::env::temp_dir().join(format!("cs_eng_test_{}", std::process::id()));
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(&tmp).unwrap();

        let store = StateStore::new(Some(tmp.join("state.json")));
        let engine = ContextEngine::with_roots(
            store.clone(),
            Notifier::new(false),
            false,
            Some(tmp.join("agy")),
            Some(tmp.join("claude")),
            Some(tmp.join("codex")),
        );

        let t0 = 10000.0;
        engine.poll_once(Some(t0), false);
        let v0 = engine.get_snapshot_version();
        engine.ingest_webhook(
            &json!({"id": "job1", "title": "Build API", "status": "running", "progress": "Compiling"}),
            Some(t0 + 1.0),
        );
        let v1 = engine.get_snapshot_version();
        assert!(v1 > v0);
        engine.poll_once(Some(t0 + 2.0), false);
        assert_eq!(engine.get_snapshot_version(), v1);

        let snap = engine.ingest_webhook(
            &json!({"id": "job1", "title": "Build API", "status": "waiting", "progress": "Ready"}),
            Some(t0 + 10.0),
        );
        assert_eq!(snap.counts.waiting, 1);

        store.ack("webhook:job1", t0 + 10.0);
        let snap_acked = engine.poll_once(Some(t0 + 11.0), false);
        assert_eq!(snap_acked.counts.waiting, 0);
        assert_eq!(snap_acked.sessions[0].status, Status::Idle);

        engine.ingest_webhook(
            &json!({"id": "job1", "title": "Build API", "status": "waiting", "progress": "Next"}),
            Some(t0 + 20.0),
        );
        let overdue = engine.poll_once(Some(t0 + 20.0 + 16.0 * 60.0), true);
        assert_eq!(overdue.counts.overdue, 1);
        assert!(overdue.sessions[0].overdue);

        // Demo ack persists across subsequent polls
        let demo_store = StateStore::new(Some(tmp.join("demo_state.json")));
        let demo_eng = ContextEngine::new(demo_store.clone(), Notifier::new(false), true);
        let d1 = demo_eng.poll_once(Some(t0), false);
        assert_eq!(d1.counts.waiting, 2);
        let pairs: Vec<_> = d1
            .sessions
            .iter()
            .filter(|s| s.status == Status::Waiting)
            .map(|s| (s.id.clone(), s.updated_at))
            .collect();
        demo_store.ack_many(&pairs);
        let d2 = demo_eng.poll_once(Some(t0 + 10.0), false);
        assert_eq!(d2.counts.waiting, 0);

        let _ = fs::remove_dir_all(&tmp);
    }
}
