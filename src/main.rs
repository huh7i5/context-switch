//! CLI & desktop entrypoint for ContextSwitch (Rust native Dynamic Island + local cockpit).
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod engine;
#[cfg(not(windows))]
mod hud;
#[cfg(windows)]
mod hud_win32;
mod i18n;
mod models;
mod notifier;
mod server;
mod source_icons;
mod store;
mod watchers;

use engine::ContextEngine;
use notifier::Notifier;
use serde_json::{json, Value};
use server::{open_url_in_browser, LocalHttpServer};
use std::io::{Read, Write};
use std::net::TcpStream;
use std::path::PathBuf;
use std::process::ExitCode;
use std::time::Duration;
use store::StateStore;

const VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Debug, PartialEq, Eq)]
enum InstanceKind {
    Hud,
    Headless,
    None,
}

fn attach_parent_console_if_cli() {
    #[cfg(windows)]
    unsafe {
        let _ = windows_sys::Win32::System::Console::AttachConsole(u32::MAX);
    }
}

fn loopback_http(port: u16, method: &str, path: &str, body: &str, timeout: Duration) -> Option<(u16, String)> {
    let addr = format!("127.0.0.1:{port}").parse().ok()?;
    let mut stream = TcpStream::connect_timeout(&addr, timeout).ok()?;
    let _ = stream.set_read_timeout(Some(timeout));
    let req = if body.is_empty() {
        format!("{method} {path} HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n")
    } else {
        format!(
            "{method} {path} HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
            body.len(),
            body
        )
    };
    stream.write_all(req.as_bytes()).ok()?;
    let mut raw = String::new();
    let _ = stream.read_to_string(&mut raw);
    let (head, resp_body) = raw.split_once("\r\n\r\n").unwrap_or((&raw, ""));
    let code = head
        .lines()
        .next()
        .and_then(|l| l.split_whitespace().nth(1))
        .and_then(|s| s.parse::<u16>().ok())
        .unwrap_or(0);
    Some((code, resp_body.to_string()))
}

fn probe_existing_instance(port: u16) -> InstanceKind {
    if port == 0 {
        return InstanceKind::None;
    }
    let Some((200, body)) = loopback_http(port, "GET", "/api/health", "", Duration::from_millis(800)) else {
        return InstanceKind::None;
    };
    let Ok(val) = serde_json::from_str::<Value>(&body) else {
        return InstanceKind::None;
    };
    if val.get("ok").and_then(Value::as_bool) != Some(true) {
        return InstanceKind::None;
    }
    if val.get("has_hud").and_then(Value::as_bool) == Some(true) {
        InstanceKind::Hud
    } else {
        InstanceKind::Headless
    }
}

fn wake_existing_hud(port: u16) -> bool {
    let Some((200, body)) = loopback_http(port, "POST", "/api/hud/show", "{}", Duration::from_millis(1200)) else {
        return false;
    };
    serde_json::from_str::<Value>(&body)
        .ok()
        .and_then(|v| v.get("woken").and_then(Value::as_bool))
        .unwrap_or(false)
}

fn print_help() {
    attach_parent_console_if_cli();
    println!(
        "ContextSwitch {VERSION}\nMinimalist local-first desktop Dynamic Island HUD & session monitor.\n\nUSAGE:\n  ContextSwitch [OPTIONS] [COMMAND]\n\nOPTIONS:\n  --port <PORT>   Local HTTP port (default: 4789)\n  --web-only      Run without desktop floating widget\n  --demo          Use sanitized mock sessions for demo\n  --open          Also open web dashboard in browser\n  --no-open       Do not open web dashboard automatically\n  --version       Print version\n  -h, --help      Print help\n\nCOMMANDS:\n  notify          Push a session event to running ContextSwitch"
    );
}

fn run_notify(args: &[String]) -> i32 {
    attach_parent_console_if_cli();
    let mut id = String::new();
    let mut title = String::new();
    let mut source = "webhook".to_string();
    let mut status = "waiting".to_string();
    let mut progress = String::new();
    let mut workspace = String::new();
    let mut port: u16 = 4789;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "-h" | "--help" => {
                println!("Usage: ContextSwitch notify --id <ID> [--title <T>] [--source <S>] [--status running|waiting|idle|error] [--progress <P>] [--workspace <W>] [--port 4789]");
                return 0;
            }
            "--id" if i + 1 < args.len() => { id = args[i + 1].clone(); i += 2; }
            "--title" if i + 1 < args.len() => { title = args[i + 1].clone(); i += 2; }
            "--source" if i + 1 < args.len() => { source = args[i + 1].clone(); i += 2; }
            "--status" if i + 1 < args.len() => { status = args[i + 1].clone(); i += 2; }
            "--progress" if i + 1 < args.len() => { progress = args[i + 1].clone(); i += 2; }
            "--workspace" if i + 1 < args.len() => { workspace = args[i + 1].clone(); i += 2; }
            "--port" if i + 1 < args.len() => {
                port = args[i + 1].parse().unwrap_or(4789);
                i += 2;
            }
            other => {
                eprintln!("Unknown notify argument: {other}");
                return 2;
            }
        }
    }
    if id.is_empty() {
        eprintln!("Missing required --id");
        return 2;
    }
    let payload = json!({
        "id": id,
        "title": if title.is_empty() { id.clone() } else { title },
        "source": source,
        "status": status,
        "progress": progress,
        "workspace_path": workspace,
    })
    .to_string();

    match loopback_http(port, "POST", "/api/events", &payload, Duration::from_secs(3)) {
        Some((200, body)) => {
            println!("{body}");
            0
        }
        _ => {
            eprintln!("ContextSwitch server unreachable on http://127.0.0.1:{port}/api/events");
            1
        }
    }
}

fn main() -> ExitCode {
    let raw_args: Vec<String> = std::env::args().skip(1).collect();
    if raw_args.first().map(String::as_str) == Some("notify") {
        return ExitCode::from(run_notify(&raw_args[1..]) as u8);
    }

    let mut port: u16 = 4789;
    let mut web_only = false;
    let mut demo = false;
    let mut open_flag = false;
    let mut no_open_flag = false;
    let mut render_preview_dir: Option<PathBuf> = None;

    let mut i = 0;
    while i < raw_args.len() {
        match raw_args[i].as_str() {
            "-h" | "--help" => {
                print_help();
                return ExitCode::SUCCESS;
            }
            "-V" | "--version" => {
                attach_parent_console_if_cli();
                println!("context-switch {VERSION}");
                return ExitCode::SUCCESS;
            }
            "--port" if i + 1 < raw_args.len() => {
                port = raw_args[i + 1].parse().unwrap_or(4789);
                i += 2;
            }
            "--render-preview" if i + 1 < raw_args.len() => {
                render_preview_dir = Some(PathBuf::from(&raw_args[i + 1]));
                i += 2;
            }
            "--web-only" => { web_only = true; i += 1; }
            "--demo" => { demo = true; i += 1; }
            "--open" => { open_flag = true; i += 1; }
            "--no-open" => { no_open_flag = true; i += 1; }
            other => {
                attach_parent_console_if_cli();
                eprintln!("Unknown option: {other}");
                return ExitCode::from(2);
            }
        }
    }

    if let Some(out_dir) = render_preview_dir {
        let store = StateStore::new(Some(out_dir.join("preview_state.json")));
        store.set_note("demo:schema-migration", "Run dry-run against staging replica before applying");
        let engine = ContextEngine::new(store, Notifier::new(false), true);
        let anchor = 1764860000.0;
        engine.poll_once(Some(anchor), false);
        engine.ingest_webhook(
            &json!({
                "id": "build-tests",
                "title": "core-tests",
                "source": "webhook",
                "status": "running",
                "progress": "Executing unit suite",
            }),
            Some(anchor - 4.0),
        );
        #[cfg(windows)]
        {
            if let Err(err) = hud_win32::render_demo_previews(&engine, &out_dir) {
                eprintln!("Preview render failed: {err}");
                return ExitCode::from(1);
            }
            return ExitCode::SUCCESS;
        }
        #[cfg(not(windows))]
        {
            let _ = engine;
            return ExitCode::SUCCESS;
        }
    }

    let should_open = open_flag && !no_open_flag;
    let mut bind_port = port;

    match probe_existing_instance(port) {
        InstanceKind::Hud => {
            let url = format!("http://127.0.0.1:{port}");
            if web_only {
                if should_open {
                    open_url_in_browser(&url);
                }
                return ExitCode::SUCCESS;
            }
            if wake_existing_hud(port) {
                if should_open {
                    open_url_in_browser(&url);
                }
                return ExitCode::SUCCESS;
            }
        }
        InstanceKind::Headless => {
            if web_only {
                let url = format!("http://127.0.0.1:{port}");
                if should_open {
                    open_url_in_browser(&url);
                }
                return ExitCode::SUCCESS;
            }
            bind_port = 0;
        }
        InstanceKind::None => {}
    }

    let store = StateStore::new(None);
    let engine = ContextEngine::new(store, Notifier::new(true), demo);

    let mut http_server = match LocalHttpServer::start(engine.clone(), "127.0.0.1", bind_port) {
        Ok(srv) => srv,
        Err(err) => {
            attach_parent_console_if_cli();
            eprintln!("ContextSwitch could not bind 127.0.0.1:{bind_port} ({err}). Use --port.");
            return ExitCode::from(1);
        }
    };

    engine.start();
    let url = format!("http://127.0.0.1:{}", http_server.port());
    if should_open {
        let u = url.clone();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(350));
            open_url_in_browser(&u);
        });
    }

    let rc = if web_only {
        loop {
            std::thread::sleep(Duration::from_secs(60));
        }
    } else {
        #[cfg(windows)]
        let res = hud_win32::run_hud(engine.clone(), url);
        #[cfg(not(windows))]
        let res = hud::run_hud(engine.clone(), url);
        match res {
            Ok(()) => 0,
            Err(err) => {
                attach_parent_console_if_cli();
                eprintln!("ContextSwitch HUD error: {err}");
                1
            }
        }
    };

    engine.set_has_hud(false);
    http_server.stop();
    engine.stop();
    ExitCode::from(rc as u8)
}
