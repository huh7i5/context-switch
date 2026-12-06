//! Embedded zero-dependency local HTTP + Server-Sent Events (SSE) cockpit server.

use crate::engine::ContextEngine;
use crate::models::Status;
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::path::Path;
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread::{self, JoinHandle};
use std::time::Duration;

const INDEX_HTML: &str = include_str!("../context_switch/web/index.html");
const STYLE_CSS: &str = include_str!("../context_switch/web/style.css");
const APP_JS: &str = include_str!("../context_switch/web/app.js");

pub fn open_local_folder(path_str: &str) -> bool {
    let p = Path::new(path_str);
    if !p.is_dir() {
        return false;
    }
    #[cfg(windows)]
    let res = Command::new("explorer.exe").arg(p).spawn();
    #[cfg(target_os = "macos")]
    let res = Command::new("open").arg(p).spawn();
    #[cfg(all(unix, not(target_os = "macos")))]
    let res = Command::new("xdg-open").arg(p).spawn();
    res.is_ok()
}

pub fn open_url_in_browser(url: &str) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        let _ = Command::new("cmd")
            .args(["/C", "start", "", url])
            .creation_flags(0x0800_0000)
            .spawn();
    }
    #[cfg(target_os = "macos")]
    {
        let _ = Command::new("open").arg(url).spawn();
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        let _ = Command::new("xdg-open").arg(url).spawn();
    }
}

pub struct LocalHttpServer {
    pub addr: SocketAddr,
    stop_flag: Arc<AtomicBool>,
    handle: Option<JoinHandle<()>>,
}

impl LocalHttpServer {
    pub fn start(engine: ContextEngine, host: &str, port: u16) -> std::io::Result<Self> {
        let listener = TcpListener::bind((host, port))?;
        let addr = listener.local_addr()?;
        let stop_flag = Arc::new(AtomicBool::new(false));
        let stop_clone = stop_flag.clone();

        let handle = thread::Builder::new()
            .name("ContextHTTPServer".into())
            .spawn(move || {
                for stream in listener.incoming() {
                    if stop_clone.load(Ordering::SeqCst) {
                        break;
                    }
                    let Ok(stream) = stream else {
                        continue;
                    };
                    if stop_clone.load(Ordering::SeqCst) {
                        break;
                    }
                    let eng = engine.clone();
                    thread::spawn(move || handle_connection(stream, eng));
                }
            })?;

        Ok(Self {
            addr,
            stop_flag,
            handle: Some(handle),
        })
    }

    pub fn port(&self) -> u16 {
        self.addr.port()
    }

    pub fn stop(&mut self) {
        self.stop_flag.store(true, Ordering::SeqCst);
        let _ = TcpStream::connect_timeout(&self.addr, Duration::from_millis(200));
        if let Some(h) = self.handle.take() {
            let _ = h.join();
        }
    }
}

impl Drop for LocalHttpServer {
    fn drop(&mut self) {
        self.stop();
    }
}

fn percent_decode(raw: &str) -> String {
    let bytes = raw.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let Ok(hex) = std::str::from_utf8(&bytes[i + 1..i + 3]) {
                if let Ok(val) = u8::from_str_radix(hex, 16) {
                    out.push(val);
                    i += 3;
                    continue;
                }
            }
        } else if bytes[i] == b'+' {
            out.push(b' ');
            i += 1;
            continue;
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).to_string()
}

fn send_response(stream: &mut TcpStream, status: u16, reason: &str, ctype: &str, body: &[u8]) {
    let header = format!(
        "HTTP/1.1 {status} {reason}\r\nContent-Type: {ctype}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n",
        body.len()
    );
    let _ = stream.write_all(header.as_bytes());
    let _ = stream.write_all(body);
    let _ = stream.flush();
}

fn send_json(stream: &mut TcpStream, status: u16, reason: &str, val: &Value) {
    let raw = serde_json::to_vec(val).unwrap_or_else(|_| b"{}".to_vec());
    send_response(stream, status, reason, "application/json; charset=utf-8", &raw);
}

fn handle_connection(stream: TcpStream, engine: ContextEngine) {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
    let Ok(mut writer) = stream.try_clone() else { return };
    let mut reader = BufReader::new(stream);

    let mut req_line = String::new();
    if reader.read_line(&mut req_line).unwrap_or(0) == 0 {
        return;
    }
    let mut parts = req_line.split_whitespace();
    let method = parts.next().unwrap_or("");
    let target = parts.next().unwrap_or("/");
    let path = target.split('?').next().unwrap_or("/");

    let mut content_length: usize = 0;
    loop {
        let mut line = String::new();
        if reader.read_line(&mut line).unwrap_or(0) == 0 {
            break;
        }
        let trimmed = line.trim();
        if trimmed.is_empty() {
            break;
        }
        if let Some((k, v)) = trimmed.split_once(':') {
            if k.eq_ignore_ascii_case("Content-Length") {
                content_length = v.trim().parse::<usize>().unwrap_or(0);
            }
        }
    }

    let mut body_json = Value::Object(serde_json::Map::new());
    if content_length > 0 {
        let cap = content_length.min(1024 * 1024);
        let mut buf = vec![0u8; cap];
        if reader.read_exact(&mut buf).is_ok() {
            if let Ok(parsed) = serde_json::from_slice::<Value>(&buf) {
                if parsed.is_object() {
                    body_json = parsed;
                }
            }
        }
    }

    match method {
        "GET" => match path {
            "/" | "/index.html" => {
                send_response(&mut writer, 200, "OK", "text/html; charset=utf-8", INDEX_HTML.as_bytes());
            }
            "/style.css" => {
                send_response(&mut writer, 200, "OK", "text/css; charset=utf-8", STYLE_CSS.as_bytes());
            }
            "/app.js" => {
                send_response(&mut writer, 200, "OK", "application/javascript; charset=utf-8", APP_JS.as_bytes());
            }
            "/api/health" => {
                send_json(&mut writer, 200, "OK", &json!({"ok": true, "has_hud": engine.has_hud()}));
            }
            "/api/sessions" => {
                let snap = serde_json::to_value(engine.get_snapshot()).unwrap_or_else(|_| json!({}));
                send_json(&mut writer, 200, "OK", &snap);
            }
            "/api/stream" => handle_sse(&mut writer, &engine),
            _ => send_json(&mut writer, 404, "Not Found", &json!({"error": "Not found"})),
        },
        "POST" => handle_post(&mut writer, path, &body_json, &engine),
        _ => send_json(&mut writer, 405, "Method Not Allowed", &json!({"error": "Method not allowed"})),
    }
}

fn handle_post(writer: &mut TcpStream, path: &str, body: &Value, engine: &ContextEngine) {
    match path {
        "/api/events" => {
            let snap = engine.ingest_webhook(body, None);
            send_json(writer, 200, "OK", &json!({"ok": true, "counts": snap.counts}));
        }
        "/api/refresh" => {
            let snap = engine.poll_once(None, true);
            send_json(writer, 200, "OK", &serde_json::to_value(snap).unwrap_or_default());
        }
        "/api/ack-all" => {
            let snap = engine.get_snapshot();
            let pairs: Vec<(String, f64)> = snap
                .sessions
                .iter()
                .filter(|s| s.status == Status::Waiting && !s.hidden)
                .map(|s| (s.id.clone(), s.updated_at))
                .collect();
            engine.store.ack_many(&pairs);
            let updated = engine.poll_once(None, false);
            send_json(writer, 200, "OK", &serde_json::to_value(updated).unwrap_or_default());
        }
        "/api/repos" => {
            let repo_path = body.get("path").and_then(Value::as_str).unwrap_or("").trim();
            let action = body.get("action").and_then(Value::as_str).unwrap_or("add");
            if repo_path.is_empty() {
                send_json(writer, 400, "Bad Request", &json!({"error": "Missing path"}));
                return;
            }
            let repos = if action == "remove" {
                engine.store.remove_repo(repo_path)
            } else {
                let p = expand_home(repo_path);
                if !p.is_dir() {
                    send_json(writer, 400, "Bad Request", &json!({"error": "Directory does not exist"}));
                    return;
                }
                engine.store.add_repo(repo_path)
            };
            let snap = engine.poll_once(None, false);
            send_json(writer, 200, "OK", &json!({"watched_repos": repos, "snapshot": snap}));
        }
        "/api/settings" => {
            let settings = engine.store.update_settings_json(body);
            let snap = engine.poll_once(None, false);
            send_json(writer, 200, "OK", &json!({"settings": settings, "snapshot": snap}));
        }
        "/api/hud/show" => {
            if engine.request_hud_show() {
                send_json(writer, 200, "OK", &json!({"ok": true, "woken": true}));
            } else {
                send_json(writer, 404, "Not Found", &json!({"ok": false, "woken": false, "error": "No active desktop HUD"}));
            }
        }
        _ if path.starts_with("/api/sessions/") => {
            let rest = &path["/api/sessions/".len()..];
            let Some((raw_sid, action)) = rest.rsplit_once('/') else {
                send_json(writer, 404, "Not Found", &json!({"error": "Invalid session action"}));
                return;
            };
            let sid = percent_decode(raw_sid);
            handle_session_action(writer, &sid, action, body, engine);
        }
        _ => send_json(writer, 404, "Not Found", &json!({"error": "Not found"})),
    }
}

fn handle_session_action(
    writer: &mut TcpStream,
    sid: &str,
    action: &str,
    body: &Value,
    engine: &ContextEngine,
) {
    match action {
        "ack" => {
            let snap = engine.get_snapshot();
            let target_ts = snap
                .sessions
                .iter()
                .find(|s| s.id == sid)
                .map(|s| s.updated_at)
                .unwrap_or(0.0);
            let ts = body
                .get("timestamp")
                .and_then(Value::as_f64)
                .unwrap_or(target_ts);
            engine.store.ack(sid, ts);
            let updated = engine.poll_once(None, false);
            send_json(writer, 200, "OK", &serde_json::to_value(updated).unwrap_or_default());
        }
        "pin" => {
            let pinned = body.get("pinned").and_then(Value::as_bool);
            let res = engine.store.toggle_pin(sid, pinned);
            let updated = engine.poll_once(None, false);
            send_json(writer, 200, "OK", &json!({"pinned": res, "snapshot": updated}));
        }
        "hide" => {
            let hidden = body.get("hidden").and_then(Value::as_bool);
            let res = engine.store.toggle_hide(sid, hidden);
            let updated = engine.poll_once(None, false);
            send_json(writer, 200, "OK", &json!({"hidden": res, "snapshot": updated}));
        }
        "note" => {
            let raw = body.get("note").and_then(Value::as_str).unwrap_or("");
            let note = engine.store.set_note(sid, raw);
            let updated = engine.poll_once(None, false);
            send_json(writer, 200, "OK", &json!({"note": note, "snapshot": updated}));
        }
        "rename" => {
            let raw = body.get("title").and_then(Value::as_str).unwrap_or("");
            let title = engine.store.set_custom_title(sid, raw);
            let updated = engine.poll_once(None, false);
            send_json(writer, 200, "OK", &json!({"title": title, "snapshot": updated}));
        }
        "handoff" => match engine.build_handoff_text(sid) {
            Some(txt) => send_json(writer, 200, "OK", &json!({"handoff": txt})),
            None => send_json(writer, 404, "Not Found", &json!({"error": "Session not found"})),
        },
        "open" => {
            let snap = engine.get_snapshot();
            let wp = snap
                .sessions
                .iter()
                .find(|s| s.id == sid)
                .and_then(|s| s.workspace_path.clone());
            match wp {
                Some(path) if open_local_folder(&path) => send_json(writer, 200, "OK", &json!({"ok": true})),
                _ => send_json(writer, 400, "Bad Request", &json!({"error": "No valid local workspace folder"})),
            }
        }
        _ => send_json(writer, 404, "Not Found", &json!({"error": "Unknown action"})),
    }
}

fn handle_sse(writer: &mut TcpStream, engine: &ContextEngine) {
    let header = "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream; charset=utf-8\r\nCache-Control: no-cache\r\nConnection: close\r\n\r\n";
    if writer.write_all(header.as_bytes()).is_err() {
        return;
    }
    let rx = engine.subscribe();
    let init_json = serde_json::to_string(&engine.get_snapshot()).unwrap_or_else(|_| "{}".into());
    if writer
        .write_all(format!("event: snapshot\ndata: {init_json}\n\n").as_bytes())
        .is_err()
        || writer.flush().is_err()
    {
        return;
    }

    loop {
        match rx.recv_timeout(Duration::from_secs(15)) {
            Ok(msg) => {
                let frame = format!("event: {}\ndata: {}\n\n", msg.event, msg.data_json);
                if writer.write_all(frame.as_bytes()).is_err() || writer.flush().is_err() {
                    break;
                }
            }
            Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {
                if writer.write_all(b": keepalive\n\n").is_err() || writer.flush().is_err() {
                    break;
                }
            }
            Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => break,
        }
    }
}

fn expand_home(raw: &str) -> std::path::PathBuf {
    if let Some(rest) = raw.strip_prefix("~/").or_else(|| raw.strip_prefix("~\\")) {
        return crate::models::effective_home_dir().join(rest);
    }
    std::path::PathBuf::from(raw)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::notifier::Notifier;
    use crate::store::StateStore;
    use std::fs;

    #[test]
    fn http_api_roundtrip_and_wake_works() {
        let tmp = std::env::temp_dir().join(format!("cs_srv_test_{}", std::process::id()));
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(&tmp).unwrap();

        let store = StateStore::new(Some(tmp.join("state.json")));
        let engine = ContextEngine::with_roots(
            store,
            Notifier::new(false),
            false,
            Some(tmp.join("agy")),
            Some(tmp.join("claude")),
            Some(tmp.join("codex")),
        );
        engine.poll_once(None, false);
        engine.set_has_hud(true);

        let mut srv = LocalHttpServer::start(engine, "127.0.0.1", 0).unwrap();
        let port = srv.port();

        let resp = http_request(port, "GET", "/api/health", "");
        assert!(resp.contains("200 OK"));
        assert!(resp.contains("\"has_hud\":true"));

        let post_ev = http_request(
            port,
            "POST",
            "/api/events",
            r#"{"id":"t1","title":"Task One","status":"waiting","progress":"Done"}"#,
        );
        assert!(post_ev.contains("200 OK"));

        let note_resp = http_request(
            port,
            "POST",
            "/api/sessions/webhook%3At1/note",
            r#"{"note":"Check edge cases"}"#,
        );
        assert!(note_resp.contains("Check edge cases"));

        let html_resp = http_request(port, "GET", "/", "");
        assert!(html_resp.contains("ContextSwitch"));

        srv.stop();
        let _ = fs::remove_dir_all(&tmp);
    }

    fn http_request(port: u16, method: &str, path: &str, body: &str) -> String {
        let mut s = TcpStream::connect(("127.0.0.1", port)).unwrap();
        let req = if body.is_empty() {
            format!("{method} {path} HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n")
        } else {
            format!(
                "{method} {path} HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                body.len(),
                body
            )
        };
        s.write_all(req.as_bytes()).unwrap();
        let mut out = String::new();
        let _ = s.read_to_string(&mut out);
        out
    }
}
