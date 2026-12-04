"""Minimalist always-on-top desktop floating HUD bar using built-in tkinter (zero emojis)."""

from __future__ import annotations

import tkinter as tk
import webbrowser
from typing import Any

from .engine import ContextEngine


class FloatingHud:
    """Compact frameless always-on-top status bar that mirrors ContextEngine live state."""

    def __init__(self, engine: ContextEngine, url: str) -> None:
        self.engine = engine
        self.url = url
        self.root = tk.Tk()
        self.root.overrideredirect(True)
        self.topmost = True
        self.root.attributes("-topmost", True)
        try:
            self.root.attributes("-alpha", 0.94)
        except tk.TclError:
            pass

        self.width = 372
        self.height = 34
        screen_w = self.root.winfo_screenwidth()
        x = max(0, (screen_w - self.width) // 2)
        self.root.geometry(f"{self.width}x{self.height}+{x}+12")
        self.root.configure(bg="#1e2430")

        self._drag_x = 0
        self._drag_y = 0

        # 1px outer border container
        self.frame = tk.Frame(self.root, bg="#0d1017", bd=0)
        self.frame.pack(fill="both", expand=True, padx=1, pady=1)

        # Geometric dot indicators via small Canvas circles (no emoji characters)
        self.run_dot = tk.Canvas(self.frame, width=10, height=10, bg="#0d1017", highlightthickness=0)
        self.run_dot_oval = self.run_dot.create_oval(2, 2, 8, 8, fill="#3b82f6", outline="")
        self.run_dot.pack(side="left", padx=(10, 3), pady=11)

        self.run_lbl = tk.Label(
            self.frame,
            text="RUN 0",
            fg="#93c5fd",
            bg="#0d1017",
            font=("Segoe UI", 9, "bold"),
        )
        self.run_lbl.pack(side="left", padx=(0, 8))

        self.wait_dot = tk.Canvas(self.frame, width=10, height=10, bg="#0d1017", highlightthickness=0)
        self.wait_dot_oval = self.wait_dot.create_oval(2, 2, 8, 8, fill="#525b70", outline="")
        self.wait_dot.pack(side="left", padx=(2, 3), pady=11)

        self.wait_lbl = tk.Label(
            self.frame,
            text="WAIT 0",
            fg="#7b8599",
            bg="#0d1017",
            font=("Segoe UI", 9, "bold"),
        )
        self.wait_lbl.pack(side="left", padx=(0, 8))

        self.sep = tk.Label(self.frame, text="|", fg="#2a3140", bg="#0d1017", font=("Segoe UI", 9))
        self.sep.pack(side="left", padx=(0, 8))

        self.focus_lbl = tk.Label(
            self.frame,
            text="All clear",
            fg="#d4dbe8",
            bg="#0d1017",
            anchor="w",
            font=("Segoe UI", 9),
        )
        self.focus_lbl.pack(side="left", fill="x", expand=True, padx=(0, 6))

        self.open_btn = tk.Label(
            self.frame,
            text="Open",
            fg="#9aa5b8",
            bg="#171c26",
            padx=8,
            pady=2,
            cursor="hand2",
            font=("Segoe UI", 8, "bold"),
        )
        self.open_btn.pack(side="right", padx=(2, 6), pady=6)
        self.open_btn.bind("<Button-1>", lambda _e: self._open_dashboard())

        for widget in (self.frame, self.run_dot, self.run_lbl, self.wait_dot, self.wait_lbl, self.sep, self.focus_lbl):
            widget.bind("<Button-1>", self._start_drag)
            widget.bind("<B1-Motion>", self._on_drag)
            widget.bind("<Double-Button-1>", lambda _e: self._open_dashboard())
            widget.bind("<Button-3>", self._show_menu)

        self.menu = tk.Menu(self.root, tearoff=0, bg="#141821", fg="#e6ebf5", activebackground="#263044")
        self.menu.add_command(label="Open Dashboard", command=self._open_dashboard)
        self.menu.add_command(label="Acknowledge All Waiting", command=self._ack_all)
        self.menu.add_command(label="Toggle Sound", command=self._toggle_sound)
        self.menu.add_command(label="Toggle Always on Top", command=self._toggle_topmost)
        self.menu.add_separator()
        self.menu.add_command(label="Quit", command=self.close)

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

        self.run_lbl.config(text=f"RUN {run_n}", fg="#60a5fa" if run_n > 0 else "#6b7487")
        self.run_dot.itemconfig(self.run_dot_oval, fill="#3b82f6" if run_n > 0 else "#3c4354")

        self.wait_lbl.config(text=f"WAIT {wait_n}", fg="#fbbf24" if wait_n > 0 else "#6b7487")
        self.wait_dot.itemconfig(self.wait_dot_oval, fill="#f59e0b" if wait_n > 0 else "#3c4354")

        # Highlight border in subtle amber if any session awaits input
        self.root.configure(bg="#b45309" if wait_n > 0 else "#1e2430")

        active = [
            s
            for s in snap.get("sessions", [])
            if not s.get("hidden") and s.get("status") in ("waiting", "running", "error")
        ]
        if active:
            top = active[0]
            txt = f"{top['title']}"
            if len(txt) > 24:
                txt = txt[:22] + ".."
            self.focus_lbl.config(text=txt, fg="#eef2fa")
        else:
            self.focus_lbl.config(text="All clear", fg="#7b8599")

        self.root.after(1000, self._refresh)

    def run(self) -> None:
        self.root.after(200, self._refresh)
        self.root.mainloop()
