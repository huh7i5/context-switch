//! Cross-platform non-blocking audio chime and desktop alert notifications.

use std::thread;

#[derive(Clone)]
pub struct Notifier {
    pub enabled: bool,
}

impl Notifier {
    pub fn new(enabled: bool) -> Self {
        Self { enabled }
    }

    pub fn notify(&self, title: &str, message: &str, sound: bool, toast: bool) {
        if !self.enabled {
            return;
        }
        if sound {
            thread::spawn(play_sound);
        }
        if toast {
            let t = title.to_string();
            let m = message.to_string();
            thread::spawn(move || send_toast(&t, &m));
        }
    }
}

fn play_sound() {
    #[cfg(windows)]
    unsafe {
        windows_sys::Win32::System::Diagnostics::Debug::MessageBeep(0x0000_0040);
    }
    #[cfg(target_os = "macos")]
    {
        let _ = std::process::Command::new("afplay")
            .arg("/System/Library/Sounds/Ping.aiff")
            .output();
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        use std::io::Write;
        let _ = std::io::stdout().write_all(b"\x07");
        let _ = std::io::stdout().flush();
    }
}

fn send_toast(title: &str, message: &str) {
    let clean_title: String = title.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(80).collect();
    let clean_msg: String = message.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(180).collect();

    #[cfg(windows)]
    {
        let _ = (clean_title, clean_msg);
        // Windows desktop alerts are surfaced via the floating Dynamic Island & SSE web notifications
        // without spawning hidden PowerShell toast subprocesses.
    }
    #[cfg(target_os = "macos")]
    {
        let esc_t = clean_title.replace('"', "\\\"");
        let esc_m = clean_msg.replace('"', "\\\"");
        let script = format!("display notification \"{esc_m}\" with title \"{esc_t}\"");
        let _ = std::process::Command::new("osascript")
            .args(["-e", &script])
            .output();
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        let _ = std::process::Command::new("notify-send")
            .args([&clean_title, &clean_msg])
            .output();
    }
}
