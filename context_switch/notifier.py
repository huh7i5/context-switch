"""Cross-platform zero-dependency chime and desktop toast notifications (no emojis)."""

from __future__ import annotations

import platform
import shutil
import subprocess
import sys
import threading

_CREATE_NO_WINDOW = getattr(subprocess, "CREATE_NO_WINDOW", 0)


def _ps_escape(text: str) -> str:
    return text.replace("'", "''").replace("\r", " ").replace("\n", " ")


class Notifier:
    """Dispatches non-blocking audio chimes and OS notifications."""

    def __init__(self, enabled: bool = True) -> None:
        self.enabled = enabled
        self._system = platform.system()

    def notify(self, title: str, message: str, sound: bool = True, toast: bool = True) -> None:
        if not self.enabled:
            return
        if sound:
            threading.Thread(target=self._play_sound, daemon=True).start()
        if toast:
            threading.Thread(target=self._send_toast, args=(title, message), daemon=True).start()

    def _play_sound(self) -> None:
        try:
            if self._system == "Windows":
                import winsound

                winsound.MessageBeep(winsound.MB_ICONASTERISK)
            elif self._system == "Darwin":
                subprocess.run(["afplay", "/System/Library/Sounds/Ping.aiff"], check=False, timeout=3)
            else:
                sys.stdout.write("\a")
                sys.stdout.flush()
        except Exception:
            pass

    def _send_toast(self, title: str, message: str) -> None:
        clean_title = " ".join(title.split())[:80]
        clean_msg = " ".join(message.split())[:180]
        try:
            if self._system == "Windows":
                ps_script = (
                    "Add-Type -AssemblyName System.Windows.Forms; "
                    "$n = New-Object System.Windows.Forms.NotifyIcon; "
                    "$n.Icon = [System.Drawing.SystemIcons]::Information; "
                    f"$n.BalloonTipTitle = '{_ps_escape(clean_title)}'; "
                    f"$n.BalloonTipText = '{_ps_escape(clean_msg)}'; "
                    "$n.Visible = $true; "
                    "$n.ShowBalloonTip(4000); "
                    "Start-Sleep -Milliseconds 4200; "
                    "$n.Dispose()"
                )
                subprocess.run(
                    ["powershell", "-NoProfile", "-WindowStyle", "Hidden", "-Command", ps_script],
                    stdout=subprocess.DEVNULL,
                    stderr=subprocess.DEVNULL,
                    timeout=8,
                    creationflags=_CREATE_NO_WINDOW,
                )
            elif self._system == "Darwin":
                esc_t = clean_title.replace('"', '\\"')
                esc_m = clean_msg.replace('"', '\\"')
                subprocess.run(
                    ["osascript", "-e", f'display notification "{esc_m}" with title "{esc_t}"'],
                    stdout=subprocess.DEVNULL,
                    stderr=subprocess.DEVNULL,
                    timeout=4,
                )
            elif shutil.which("notify-send"):
                subprocess.run(
                    ["notify-send", clean_title, clean_msg],
                    stdout=subprocess.DEVNULL,
                    stderr=subprocess.DEVNULL,
                    timeout=4,
                )
        except Exception:
            pass
