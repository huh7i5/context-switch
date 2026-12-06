//! Sanitized mock sessions for --demo mode and UI previews.

use crate::models::{SessionSnapshot, Status};
use serde_json::{json, Map, Value};

fn map_from(pairs: Vec<(&str, Value)>) -> Map<String, Value> {
    let mut m = Map::new();
    for (k, v) in pairs {
        m.insert(k.to_string(), v);
    }
    m
}

pub fn get_demo_sessions(now: f64) -> Vec<SessionSnapshot> {
    vec![
        SessionSnapshot {
            id: "demo:auth-refactor".into(),
            title: "auth-service / token-refresh".into(),
            source: "claude".into(),
            status: Status::Waiting,
            progress: "Unit tests passed (18/18). Ready for PR review.".into(),
            updated_at: now - 1140.0,
            workspace_path: None,
            meta: map_from(vec![("cost_usd", json!(0.42)), ("has_reply", json!(true))]),
            is_subagent: false,
        },
        SessionSnapshot {
            id: "demo:checkout-api".into(),
            title: "payments-worker / idempotency".into(),
            source: "antigravity".into(),
            status: Status::Running,
            progress: "Running integration suite against local mock server".into(),
            updated_at: now - 6.0,
            workspace_path: None,
            meta: map_from(vec![
                ("tool", json!("run_command")),
                ("focus", json!("Running integration suite")),
            ]),
            is_subagent: false,
        },
        SessionSnapshot {
            id: "demo:schema-migration".into(),
            title: "analytics-etl / partition-fix".into(),
            source: "codex".into(),
            status: Status::Waiting,
            progress: "Generated migration 0014_add_tenant_idx.sql; awaiting apply.".into(),
            updated_at: now - 95.0,
            workspace_path: None,
            meta: map_from(vec![("has_reply", json!(true))]),
            is_subagent: false,
        },
        SessionSnapshot {
            id: "demo:frontend-ui".into(),
            title: "web-console".into(),
            source: "git".into(),
            status: Status::Idle,
            progress: "feat/sidebar | 3 modified | polish table keyboard nav".into(),
            updated_at: now - 3600.0,
            workspace_path: None,
            meta: map_from(vec![
                ("branch", json!("feat/sidebar")),
                ("dirty_count", json!(3)),
            ]),
            is_subagent: false,
        },
    ]
}
