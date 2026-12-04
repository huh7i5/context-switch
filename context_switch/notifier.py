"""Cross-platform zero-dependency chime and desktop toast notifications (no emojis)."""

from __future__ import annotations

import platform
import shutil
import subprocess
import sys
import threading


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
                # Windows notifications are delivered in-browser via SSE alerts and
                # in-process winsound.MessageBeep to avoid spawning hidden PowerShell
                # processes that trigger antivirus/HIPS alerts.
                return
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
