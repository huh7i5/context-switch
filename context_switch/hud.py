"""Minimalist always-on-top desktop floating HUD bar using built-in tkinter (zero emojis)."""

from __future__ import annotations

import ctypes
import platform
import sys
import tkinter as tk
import webbrowser
from pathlib import Path
from typing import Any

from .engine import ContextEngine


def _ui_font(size: int, weight: str = "normal") -> tuple[str, int, str] | tuple[str, int]:
    system = platform.system()
    family = "Segoe UI" if system == "Windows" else ("SF Pro Text" if system == "Darwin" else "DejaVu Sans")
    return (family, size, weight) if weight != "normal" else (family, size)


def _resolve_icon_path() -> Path | None:
    candidates = [
        Path(__file__).resolve().parent.parent / "packaging" / "assets" / "context-switch.ico",
    ]
    meipass = getattr(sys, "_MEIPASS", None)
    if meipass:
        base = Path(meipass)
        candidates.extend([base / "packaging" / "assets" / "context-switch.ico", base / "context-switch.ico"])
    for cand in candidates:
        if cand.is_file():
            return cand
    return None


class FloatingHud:
    """Compact frameless always-on-top capsule status bar mirroring ContextEngine live state."""

    def __init__(self, engine: ContextEngine, url: str) -> None:
        self.engine = engine
        self.url = url
        self.root = tk.Tk()
        self.root.title("ContextSwitch")
        if platform.system() == "Windows":
            icon_path = _resolve_icon_path()
            if icon_path is not None:
                try:
                    self.root.iconbitmap(default=str(icon_path))
                except Exception:
                    pass
        self.root.overrideredirect(True)
        self.topmost = True
        self.root.attributes("-topmost", True)
        try:
            self.root.attributes("-alpha", 0.94)
        except tk.TclError:
            pass

        self.width = 396
        self.height = 36
        screen_w = self.root.winfo_screenwidth()
        x = max(0, (screen_w - self.width) // 2)
        self.root.geometry(f"{self.width}x{self.height}+{x}+14")

        self._border_calm = "#2c2c2e"
        self._border_wait = "#d97706"
        self._border_err = "#ff453a"
        self._surface = "#161618"
        self._btn_bg = "#262629"
        self._btn_hover = "#343438"

        self.root.configure(bg=self._border_calm)

        self._drag_x = 0
        self._drag_y = 0

        # 1px outer hairline border container
        self.frame = tk.Frame(self.root, bg=self._surface, bd=0)
        self.frame.pack(fill="both", expand=True, padx=1, pady=1)

        # Geometric dot indicators via Canvas circles (no emoji characters)
        self.run_dot = tk.Canvas(self.frame, width=10, height=10, bg=self._surface, highlightthickness=0)
        self.run_dot_oval = self.run_dot.create_oval(2, 2, 8, 8, fill="#0a84ff", outline="")
        self.run_dot.pack(side="left", padx=(12, 4), pady=12)

        self.run_lbl = tk.Label(
            self.frame,
            text="RUN 0",
            fg="#64b5ff",
            bg=self._surface,
            font=_ui_font(9, "bold"),
        )
        self.run_lbl.pack(side="left", padx=(0, 10))

        self.wait_dot = tk.Canvas(self.frame, width=10, height=10, bg=self._surface, highlightthickness=0)
        self.wait_dot_oval = self.wait_dot.create_oval(2, 2, 8, 8, fill="#3a3a3c", outline="")
        self.wait_dot.pack(side="left", padx=(0, 4), pady=12)

        self.wait_lbl = tk.Label(
            self.frame,
            text="WAIT 0",
            fg="#636366",
            bg=self._surface,
            font=_ui_font(9, "bold"),
        )
        self.wait_lbl.pack(side="left", padx=(0, 8))

        self.sep = tk.Label(self.frame, text="\u00b7", fg="#48484a", bg=self._surface, font=_ui_font(10, "bold"))
        self.sep.pack(side="left", padx=(0, 8))

        self.focus_lbl = tk.Label(
            self.frame,
            text="All clear",
            fg="#8e8e93",
            bg=self._surface,
            anchor="w",
            font=_ui_font(9),
        )
        self.focus_lbl.pack(side="left", fill="x", expand=True, padx=(0, 8))

        # Pill-shaped Open action rendered on Canvas for crisp geometry
        self.open_btn = tk.Canvas(
            self.frame,
            width=50,
            height=22,
            bg=self._surface,
            highlightthickness=0,
            cursor="hand2",
        )
        self._pill_parts = self._draw_open_pill(self._btn_bg)
        self._open_text = self.open_btn.create_text(25, 11, text="Open", fill="#f5f5f7", font=_ui_font(8, "bold"))
        self.open_btn.pack(side="right", padx=(2, 8), pady=6)
        self.open_btn.bind("<Button-1>", lambda _e: self._open_dashboard())
        self.open_btn.bind("<Enter>", lambda _e: self._set_open_pill_fill(self._btn_hover))
        self.open_btn.bind("<Leave>", lambda _e: self._set_open_pill_fill(self._btn_bg))

        for widget in (self.frame, self.run_dot, self.run_lbl, self.wait_dot, self.wait_lbl, self.sep, self.focus_lbl):
            widget.bind("<Button-1>", self._start_drag)
            widget.bind("<B1-Motion>", self._on_drag)
            widget.bind("<Double-Button-1>", lambda _e: self._open_dashboard())
            widget.bind("<Button-3>", self._show_menu)

        self.menu = tk.Menu(
            self.root,
            tearoff=0,
            bg="#1c1c1e",
            fg="#f5f5f7",
            activebackground="#0a84ff",
            activeforeground="#ffffff",
            bd=0,
        )
        self.menu.add_command(label="Open Cockpit", command=self._open_dashboard)
        self.menu.add_command(label="Acknowledge All Waiting", command=self._ack_all)
        self.menu.add_command(label="Toggle Sound", command=self._toggle_sound)
        self.menu.add_command(label="Toggle Always on Top", command=self._toggle_topmost)
        self.menu.add_separator()
        self.menu.add_command(label="Quit", command=self.close)

        self._apply_native_round_corners()

    def _draw_open_pill(self, fill: str) -> tuple[int, int, int]:
        r = 10
        w = 49
        h = 21
        c_left = self.open_btn.create_oval(1, 1, 1 + r * 2, h, fill=fill, outline="")
        c_right = self.open_btn.create_oval(w - r * 2, 1, w, h, fill=fill, outline="")
        rect = self.open_btn.create_rectangle(1 + r, 1, w - r, h, fill=fill, outline="")
        return (c_left, c_right, rect)

    def _set_open_pill_fill(self, fill: str) -> None:
        for item in self._pill_parts:
            self.open_btn.itemconfig(item, fill=fill)

    def _apply_native_round_corners(self) -> None:
        if platform.system() != "Windows":
            return
        try:
            self.root.update_idletasks()
            hwnd = ctypes.windll.user32.GetParent(self.root.winfo_id()) or self.root.winfo_id()
            pref = ctypes.c_int(2)  # DWMWCP_ROUND
            ctypes.windll.dwmapi.DwmSetWindowAttribute(hwnd, 33, ctypes.byref(pref), ctypes.sizeof(pref))
        except Exception:
            pass

    def _start_drag(self, event: tk.Event[Any]) -> None:
        self._drag_x = event.x_root - self.root.winfo_x()
        self._drag_y = event.y_root - self.root.winfo_y()

    def _on_drag(self, event: tk.Event[Any]) -> None:
        nx = event.x_root - self._drag_x
        ny = event.y_root - self._drag_y
        self.root.geometry(f"+{nx}+{ny}")

    def _show_menu(self, event: tk.Event[Any]) -> None:
        try:
            self.menu.tk_popup(event.x_root, event.y_root)
        finally:
            self.menu.grab_release()

    def _open_dashboard(self) -> None:
        webbrowser.open(self.url)

    def _ack_all(self) -> None:
        snap = self.engine.get_snapshot()
        pairs = [
            (s["id"], float(s["updated_at"]))
            for s in snap["sessions"]
            if s["status"] == "waiting" and not s["hidden"]
        ]
        self.engine.store.ack_many(pairs)
        self.engine.poll_once(allow_alerts=False)
        self._refresh()

    def _toggle_sound(self) -> None:
        cur = bool(self.engine.store.snapshot()["settings"].get("sound", True))
        self.engine.store.update_settings({"sound": not cur})
        self.engine.poll_once(allow_alerts=False)

    def _toggle_topmost(self) -> None:
        self.topmost = not self.topmost
        self.root.attributes("-topmost", self.topmost)

    def close(self) -> None:
        self.root.quit()
        self.root.destroy()

    def _refresh(self) -> None:
        snap = self.engine.get_snapshot()
        counts = snap.get("counts", {})
        run_n = int(counts.get("running", 0))
        wait_n = int(counts.get("waiting", 0))
        err_n = int(counts.get("error", 0))

        self.run_lbl.config(text=f"RUN {run_n}", fg="#64b5ff" if run_n > 0 else "#636366")
        self.run_dot.itemconfig(self.run_dot_oval, fill="#0a84ff" if run_n > 0 else "#3a3a3c")

        self.wait_lbl.config(text=f"WAIT {wait_n}", fg="#ffc247" if wait_n > 0 else "#636366")
        self.wait_dot.itemconfig(self.wait_dot_oval, fill="#ff9f0a" if wait_n > 0 else "#3a3a3c")

        if err_n > 0:
            self.root.configure(bg=self._border_err)
        elif wait_n > 0:
            self.root.configure(bg=self._border_wait)
        else:
            self.root.configure(bg=self._border_calm)

        active = [
            s
            for s in snap.get("sessions", [])
            if not s.get("hidden") and s.get("status") in ("waiting", "running", "error")
        ]
        if active:
            top = active[0]
            txt = f"{top['title']}"
            if len(txt) > 25:
                txt = txt[:23] + ".."
            self.focus_lbl.config(text=txt, fg="#f5f5f7")
        else:
            self.focus_lbl.config(text="All clear", fg="#8e8e93")

        self.root.after(1000, self._refresh)

    def run(self) -> None:
        self.root.after(200, self._refresh)
        self.root.mainloop()
