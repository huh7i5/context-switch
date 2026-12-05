"""Apple Dynamic Island-inspired desktop floating widget using built-in tkinter (zero emojis)."""

from __future__ import annotations

import ctypes
import os
import platform
import subprocess
import sys
import tkinter as tk
from pathlib import Path
from tkinter import filedialog
from typing import Any
import webbrowser

from .engine import ContextEngine

SOURCE_LABELS: dict[str, str] = {
    "antigravity": "Antigravity",
    "claude": "Claude Code",
    "codex": "Codex",
    "git": "Git",
    "webhook": "Hook",
}

THEMES: dict[str, dict[str, str]] = {
    "light": {
        "border_calm": "#dcdce2",
        "border_overdue": "#d0d0d8",
        "border_err": "#ff3b30",
        "surface": "#ffffff",
        "panel": "#f5f5f7",
        "card": "#ffffff",
        "divider": "#e5e5ea",
        "control": "#f0f0f4",
        "control_hover": "#e4e4eb",
        "segment_bg": "#e8e8ee",
        "segment_active": "#ffffff",
        "input_bg": "#f2f2f7",
        "text": "#1d1d1f",
        "text_sec": "#48484a",
        "muted": "#6e6e73",
        "dim": "#8e8e93",
        "run": "#34c759",
        "run_halo": "#d1fae5",
        "run_fg": "#16803c",
        "run_bg": "#e6f8ec",
        "wait": "#ff9f0a",
        "wait_halo": "#fef3c7",
        "wait_fg": "#b45309",
        "wait_bg": "#fef3dc",
        "err": "#ff3b30",
        "err_halo": "#fee2e2",
        "err_fg": "#d70015",
        "err_bg": "#fde8e7",
        "accent": "#007aff",
        "accent_fg": "#0066cc",
        "accent_bg": "#e4f0ff",
        "dot_off": "#c7c7cc",
        "menu_bg": "#ffffff",
        "menu_active": "#007aff",
    },
    "dark": {
        "border_calm": "#2c2c2e",
        "border_overdue": "#3a3a42",
        "border_err": "#ff453a",
        "surface": "#161618",
        "panel": "#1c1c1f",
        "card": "#232328",
        "divider": "#303036",
        "control": "#2a2a30",
        "control_hover": "#36363e",
        "segment_bg": "#242429",
        "segment_active": "#34343b",
        "input_bg": "#121215",
        "text": "#f5f5f7",
        "text_sec": "#a1a1aa",
        "muted": "#8e8e93",
        "dim": "#636366",
        "run": "#30d158",
        "run_halo": "#153320",
        "run_fg": "#5be37d",
        "run_bg": "#142e1d",
        "wait": "#ff9f0a",
        "wait_halo": "#3b2a10",
        "wait_fg": "#ffc247",
        "wait_bg": "#33240f",
        "err": "#ff453a",
        "err_halo": "#3b1818",
        "err_fg": "#ff7a72",
        "err_bg": "#381818",
        "accent": "#0a84ff",
        "accent_fg": "#64b5ff",
        "accent_bg": "#15263b",
        "dot_off": "#3a3a3c",
        "menu_bg": "#1c1c1e",
        "menu_active": "#0a84ff",
    },
}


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


def _open_folder(path_str: str) -> None:
    p = Path(path_str)
    if not p.is_dir():
        return
    system = platform.system()
    try:
        if system == "Windows":
            os.startfile(str(p))  # type: ignore[attr-defined]
        elif system == "Darwin":
            subprocess.Popen(["open", str(p)])
        else:
            subprocess.Popen(["xdg-open", str(p)])
    except OSError:
        pass


class FloatingHud:
    """Apple White Dynamic Island capsule + expandable zero-flicker desktop floating widget."""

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
            self.root.attributes("-alpha", 0.98)
        except tk.TclError:
            pass

        hud_cfg = self.engine.store.snapshot().get("hud", {})
        self.theme: str = hud_cfg.get("theme", "light")
        if self.theme not in THEMES:
            self.theme = "light"
        self.expanded: bool = bool(hud_cfg.get("expanded", False))
        self.status_filter = "all"
        self.source_filter = "all"
        self.show_hidden = False
        self.show_prefs = False

        self._open_notes: set[str] = set()
        self._note_widgets: set[tk.Widget] = set()
        self._age_labels: dict[str, tk.Label] = {}
        self._hovered_sid: str | None = None
        self._hover_title: str | None = None
        self._hover_status: str | None = None
        self._dot_hitboxes: list[tuple[int, int, str, str, str]] = []

        # Cached render signatures prevent redundant tkinter repaints / flickering
        self._last_root_bg: str | None = None
        self._last_header_sig: Any = None
        self._last_dots_sig: Any = None
        self._last_cards_sig: Any = None

        self._banner_job: str | None = None
        self._refresh_job: str | None = None

        self.compact_width = 296
        self.compact_height = 38
        self.panel_width = 468
        self.panel_height = 520
        self.width = self.panel_width if self.expanded else self.compact_width
        self.height = self.panel_height if self.expanded else self.compact_height

        screen_w = self.root.winfo_screenwidth()
        screen_h = self.root.winfo_screenheight()
        saved_x = hud_cfg.get("x")
        saved_y = hud_cfg.get("y")
        if (
            isinstance(saved_x, int)
            and isinstance(saved_y, int)
            and 0 <= saved_x <= max(0, screen_w - 140)
            and 0 <= saved_y <= max(0, screen_h - 80)
        ):
            init_x, init_y = saved_x, saved_y
        else:
            init_x = max(16, (screen_w - self.width) // 2)
            init_y = 14

        self.root.geometry(f"{self.width}x{self.height}+{init_x}+{init_y}")

        self._press_x = 0
        self._press_y = 0
        self._drag_off_x = 0
        self._drag_off_y = 0
        self._moved = False

        pal = self._pal()
        self.root.configure(bg=pal["border_calm"])
        self._last_root_bg = pal["border_calm"]

        # 1px hairline outer border container
        self.frame = tk.Frame(self.root, bg=pal["surface"], bd=0)
        self.frame.pack(fill="both", expand=True, padx=1, pady=1)

        # --- Compact Dynamic Island Header (shown when collapsed) ---
        self.island_bar = tk.Frame(self.frame, bg=pal["surface"], height=36)
        self.island_canvas = tk.Canvas(
            self.island_bar,
            width=124,
            height=36,
            bg=pal["surface"],
            highlightthickness=0,
            cursor="hand2",
        )
        self.island_canvas.pack(side="left", padx=(10, 4))
        self.island_canvas.bind("<Motion>", self._on_island_motion)
        self.island_canvas.bind("<Leave>", self._on_island_leave)

        self.island_lbl = tk.Label(
            self.island_bar,
            text="All clear",
            fg=pal["muted"],
            bg=pal["surface"],
            font=_ui_font(9, "bold"),
            anchor="w",
            cursor="hand2",
        )
        self.island_lbl.pack(side="left", fill="x", expand=True, padx=(0, 4))

        self.island_chevron = tk.Canvas(
            self.island_bar,
            width=26,
            height=22,
            bg=pal["surface"],
            highlightthickness=0,
            cursor="hand2",
        )
        self._island_chev_bg = self.island_chevron.create_oval(2, 0, 24, 22, fill=pal["control"], outline="")
        self._island_chev_line = self.island_chevron.create_line(
            9, 9, 13, 13, 17, 9, fill=pal["muted"], width=1.6, capstyle="round", joinstyle="round"
        )
        self.island_chevron.pack(side="right", padx=(2, 8), pady=7)
        self.island_chevron.bind("<Button-1>", lambda _e: self.toggle_expanded(True))

        for w in (self.island_bar, self.island_canvas, self.island_lbl):
            self._bind_drag_or_click(w, on_click=lambda: self.toggle_expanded(True))

        # --- Expanded Header Bar (shown when expanded) ---
        self.header = tk.Frame(self.frame, bg=pal["surface"], height=38)
        self.run_dot = tk.Canvas(self.header, width=10, height=10, bg=pal["surface"], highlightthickness=0)
        self.run_dot_oval = self.run_dot.create_oval(2, 2, 8, 8, fill=pal["run"], outline="")
        self.run_dot.pack(side="left", padx=(12, 4), pady=14)

        self.run_lbl = tk.Label(self.header, text="RUN 0", fg=pal["run_fg"], bg=pal["surface"], font=_ui_font(9, "bold"))
        self.run_lbl.pack(side="left", padx=(0, 9))

        self.wait_dot = tk.Canvas(self.header, width=10, height=10, bg=pal["surface"], highlightthickness=0)
        self.wait_dot_oval = self.wait_dot.create_oval(2, 2, 8, 8, fill=pal["dot_off"], outline="")
        self.wait_dot.pack(side="left", padx=(0, 4), pady=14)

        self.wait_lbl = tk.Label(self.header, text="WAIT 0", fg=pal["dim"], bg=pal["surface"], font=_ui_font(9, "bold"))
        self.wait_lbl.pack(side="left", padx=(0, 8))

        self.sep = tk.Label(self.header, text="\u00b7", fg=pal["dim"], bg=pal["surface"], font=_ui_font(10, "bold"))
        self.sep.pack(side="left", padx=(0, 8))

        self.focus_lbl = tk.Label(
            self.header,
            text="All clear",
            fg=pal["muted"],
            bg=pal["surface"],
            anchor="w",
            font=_ui_font(9),
        )
        self.focus_lbl.pack(side="left", fill="x", expand=True, padx=(0, 6))

        self.toggle_btn = tk.Canvas(
            self.header,
            width=26,
            height=22,
            bg=pal["surface"],
            highlightthickness=0,
            cursor="hand2",
        )
        self._toggle_bg = self.toggle_btn.create_oval(2, 0, 24, 22, fill=pal["control"], outline="")
        self._toggle_line = self.toggle_btn.create_line(
            9, 13, 13, 9, 17, 13, fill=pal["muted"], width=1.6, capstyle="round", joinstyle="round"
        )
        self.toggle_btn.pack(side="right", padx=(2, 10), pady=8)
        self.toggle_btn.bind("<Button-1>", lambda _e: self.toggle_expanded(False))
        self.toggle_btn.bind("<Enter>", lambda _e: self.toggle_btn.itemconfig(self._toggle_bg, fill=self._pal()["control_hover"]))
        self.toggle_btn.bind("<Leave>", lambda _e: self.toggle_btn.itemconfig(self._toggle_bg, fill=self._pal()["control"]))

        for w in (self.header, self.run_dot, self.run_lbl, self.wait_dot, self.wait_lbl, self.sep, self.focus_lbl):
            self._bind_drag_or_click(w, on_click=None, on_double_click=lambda: self.toggle_expanded(False))

        # --- Expandable Body ---
        self.body = tk.Frame(self.frame, bg=pal["panel"], bd=0)
        self._build_body_chrome()
        for w in (self.toolbar, self.footer, self.footer_lbl):
            w.bind("<Button-3>", self._show_menu)

        self.menu = tk.Menu(self.root, tearoff=0, bd=0)
        self._rebuild_menu()

        if self.expanded:
            self.header.pack(fill="x", side="top")
            self.header.pack_propagate(False)
            self.body.pack(fill="both", expand=True)
        else:
            self.island_bar.pack(fill="both", expand=True)
            self.island_bar.pack_propagate(False)

        self.root.bind_all("<MouseWheel>", self._on_mousewheel)
        self.root.bind_all("<Button-4>", lambda _e: self._scroll_units(-2))
        self.root.bind_all("<Button-5>", lambda _e: self._scroll_units(2))

        self._apply_theme_colors()
        self._apply_native_round_corners()

    def _pal(self) -> dict[str, str]:
        return THEMES[self.theme]

    def _bind_drag_or_click(
        self,
        widget: tk.Widget,
        on_click: Any = None,
        on_double_click: Any = None,
    ) -> None:
        widget.bind("<Button-1>", self._start_drag)
        widget.bind("<B1-Motion>", self._on_drag)
        widget.bind("<ButtonRelease-1>", lambda e, cb=on_click: self._end_drag(e, cb))
        if on_double_click is not None:
            widget.bind("<Double-Button-1>", lambda _e, cb=on_double_click: cb())
        widget.bind("<Button-3>", self._show_menu)

    def _build_body_chrome(self) -> None:
        pal = self._pal()
        self.top_divider = tk.Frame(self.body, bg=pal["divider"], height=1)
        self.top_divider.pack(fill="x")

        self.toolbar = tk.Frame(self.body, bg=pal["panel"], padx=10, pady=8)
        self.toolbar.pack(fill="x")

        self.seg_frame = tk.Frame(self.toolbar, bg=pal["segment_bg"], padx=2, pady=2)
        self.seg_frame.pack(side="left")

        self._tab_buttons: dict[str, tk.Label] = {}
        for key, label in (("all", "All"), ("waiting", "Wait"), ("running", "Run"), ("pinned", "Pin")):
            lbl = tk.Label(
                self.seg_frame,
                text=label,
                fg=pal["muted"],
                bg=pal["segment_bg"],
                font=_ui_font(8, "bold"),
                padx=8,
                pady=3,
                cursor="hand2",
            )
            lbl.pack(side="left", padx=1)
            lbl.bind("<Button-1>", lambda _e, k=key: self._set_filter(k))
            self._tab_buttons[key] = lbl

        self.prefs_btn = self._make_chip_btn(self.toolbar, "Prefs", self._toggle_prefs)
        self.prefs_btn.pack(side="right", padx=(4, 0))

        self.repo_btn = self._make_chip_btn(self.toolbar, "+Repo", self._pick_and_watch_repo)
        self.repo_btn.pack(side="right", padx=(4, 0))

        self.ack_all_btn = self._make_chip_btn(self.toolbar, "Ack All", self._ack_all)
        self.ack_all_btn.pack(side="right", padx=(4, 0))

        # Collapsible Prefs drawer
        self.prefs_panel = tk.Frame(self.body, bg=pal["card"], padx=10, pady=8)
        self.prefs_row1 = tk.Frame(self.prefs_panel, bg=pal["card"])
        self.prefs_row1.pack(fill="x")

        self.stale_lbl = tk.Label(self.prefs_row1, text="Stale (min):", fg=pal["text_sec"], bg=pal["card"], font=_ui_font(8))
        self.stale_lbl.pack(side="left")

        self.stale_var = tk.StringVar(value="15")
        self.stale_entry = tk.Entry(
            self.prefs_row1,
            textvariable=self.stale_var,
            width=4,
            relief="flat",
            bd=4,
            font=_ui_font(8),
            justify="center",
        )
        self.stale_entry.pack(side="left", padx=(4, 10))
        self.stale_entry.bind("<Return>", lambda _e: self._save_stale_minutes())
        self.stale_entry.bind("<FocusOut>", lambda _e: self._save_stale_minutes())

        self.sound_var = tk.BooleanVar(value=True)
        self.toast_var = tk.BooleanVar(value=True)
        self.sub_var = tk.BooleanVar(value=False)
        self.hidden_var = tk.BooleanVar(value=False)

        self.chk_sound = tk.Checkbutton(self.prefs_row1, text="Sound", variable=self.sound_var, command=self._save_toggles, font=_ui_font(8))
        self.chk_sound.pack(side="left", padx=4)
        self.chk_toast = tk.Checkbutton(self.prefs_row1, text="Alerts", variable=self.toast_var, command=self._save_toggles, font=_ui_font(8))
        self.chk_toast.pack(side="left", padx=4)
        self.chk_sub = tk.Checkbutton(self.prefs_row1, text="Subagents", variable=self.sub_var, command=self._save_toggles, font=_ui_font(8))
        self.chk_sub.pack(side="left", padx=4)
        self.chk_hidden = tk.Checkbutton(self.prefs_row1, text="Hidden", variable=self.hidden_var, command=self._toggle_show_hidden, font=_ui_font(8))
        self.chk_hidden.pack(side="left", padx=4)

        self.repos_wrap = tk.Frame(self.prefs_panel, bg=pal["card"])
        self.repos_wrap.pack(fill="x", pady=(6, 0))

        self.list_container = tk.Frame(self.body, bg=pal["panel"])
        self.list_container.pack(fill="both", expand=True, padx=10, pady=(0, 6))

        self.canvas = tk.Canvas(self.list_container, bg=pal["panel"], highlightthickness=0, bd=0)
        self.canvas.pack(fill="both", expand=True)

        self.cards_frame = tk.Frame(self.canvas, bg=pal["panel"])
        self._canvas_win = self.canvas.create_window((0, 0), window=self.cards_frame, anchor="nw")
        self.cards_frame.bind("<Configure>", lambda _e: self.canvas.configure(scrollregion=self.canvas.bbox("all")))
        self.canvas.bind("<Configure>", lambda e: self.canvas.itemconfigure(self._canvas_win, width=e.width))

        self.footer = tk.Frame(self.body, bg=pal["surface"], height=28, padx=12)
        self.footer.pack(fill="x", side="bottom")
        self.footer.pack_propagate(False)
        self.footer_lbl = tk.Label(
            self.footer,
            text="Dynamic Island",
            fg=pal["dim"],
            bg=pal["surface"],
            font=_ui_font(8),
            anchor="w",
        )
        self.footer_lbl.pack(side="left", fill="x", expand=True)

        self.quit_btn = tk.Label(self.footer, text="Quit", fg=pal["muted"], bg=pal["surface"], font=_ui_font(8), padx=5, cursor="hand2")
        self.quit_btn.pack(side="right", padx=(6, 0))
        self.quit_btn.bind("<Button-1>", lambda _e: self.close())

        self.web_btn = tk.Label(self.footer, text="Web", fg=pal["muted"], bg=pal["surface"], font=_ui_font(8), padx=5, cursor="hand2")
        self.web_btn.pack(side="right", padx=(6, 0))
        self.web_btn.bind("<Button-1>", lambda _e: self._open_dashboard())

        self.theme_btn = tk.Label(
            self.footer,
            text="Dark" if self.theme == "light" else "Light",
            fg=pal["muted"],
            bg=pal["surface"],
            font=_ui_font(8),
            padx=5,
            cursor="hand2",
        )
        self.theme_btn.pack(side="right", padx=(6, 0))
        self.theme_btn.bind("<Button-1>", lambda _e: self.toggle_theme())

        self.source_lbl = tk.Label(
            self.footer,
            text="Source: All",
            fg=pal["muted"],
            bg=pal["surface"],
            font=_ui_font(8, "bold"),
            padx=5,
            cursor="hand2",
        )
        self.source_lbl.pack(side="right", padx=(4, 0))
        self.source_lbl.bind("<Button-1>", lambda _e: self._cycle_source_filter())

    def _make_chip_btn(self, parent: tk.Widget, text: str, command: Any) -> tk.Label:
        pal = self._pal()
        btn = tk.Label(
            parent,
            text=text,
            fg=pal["text_sec"],
            bg=pal["control"],
            font=_ui_font(8, "bold"),
            padx=7,
            pady=3,
            cursor="hand2",
        )
        btn.bind("<Button-1>", lambda _e: command())
        btn.bind("<Enter>", lambda _e, b=btn: b.config(bg=self._pal()["control_hover"], fg=self._pal()["text"]))
        btn.bind("<Leave>", lambda _e, b=btn: b.config(bg=self._pal()["control"], fg=self._pal()["text_sec"]))
        return btn

    def _rebuild_menu(self) -> None:
        pal = self._pal()
        self.menu.delete(0, "end")
        self.menu.configure(
            bg=pal["menu_bg"],
            fg=pal["text"],
            activebackground=pal["menu_active"],
            activeforeground="#ffffff",
        )
        self.menu.add_command(
            label="Collapse to Dynamic Island" if self.expanded else "Expand Desktop Panel",
            command=lambda: self.toggle_expanded(),
        )
        self.menu.add_command(label="Acknowledge All Waiting", command=self._ack_all)
        self.menu.add_command(
            label="Switch to Dark Mode" if self.theme == "light" else "Switch to White Mode",
            command=self.toggle_theme,
        )
        self.menu.add_command(label="Toggle Sound", command=self._toggle_sound)
        self.menu.add_command(label="Toggle Always on Top", command=self._toggle_topmost)
        self.menu.add_separator()
        self.menu.add_command(label="Open Web View (Browser)", command=self._open_dashboard)
        self.menu.add_separator()
        self.menu.add_command(label="Quit", command=self.close)

    def _apply_theme_colors(self) -> None:
        pal = self._pal()
        self.frame.config(bg=pal["surface"])

        # Dynamic Island compact bar
        self.island_bar.config(bg=pal["surface"])
        self.island_canvas.config(bg=pal["surface"])
        self.island_lbl.config(bg=pal["surface"])
        self.island_chevron.config(bg=pal["surface"])
        self.island_chevron.itemconfig(self._island_chev_bg, fill=pal["control"])
        self.island_chevron.itemconfig(self._island_chev_line, fill=pal["muted"])

        # Expanded header
        self.header.config(bg=pal["surface"])
        self.run_dot.config(bg=pal["surface"])
        self.run_lbl.config(bg=pal["surface"])
        self.wait_dot.config(bg=pal["surface"])
        self.wait_lbl.config(bg=pal["surface"])
        self.sep.config(bg=pal["surface"], fg=pal["dim"])
        self.focus_lbl.config(bg=pal["surface"])
        self.toggle_btn.config(bg=pal["surface"])
        self.toggle_btn.itemconfig(self._toggle_bg, fill=pal["control"])
        self.toggle_btn.itemconfig(self._toggle_line, fill=pal["muted"])

        # Expanded body
        self.body.config(bg=pal["panel"])
        self.top_divider.config(bg=pal["divider"])
        self.toolbar.config(bg=pal["panel"])
        self.seg_frame.config(bg=pal["segment_bg"])
        for key, lbl in self._tab_buttons.items():
            active = key == self.status_filter
            lbl.config(
                bg=pal["segment_active"] if active else pal["segment_bg"],
                fg=pal["text"] if active else pal["muted"],
            )

        for btn in (self.prefs_btn, self.repo_btn, self.ack_all_btn):
            btn.config(bg=pal["control"], fg=pal["text_sec"])

        self.prefs_panel.config(bg=pal["card"])
        self.prefs_row1.config(bg=pal["card"])
        self.stale_lbl.config(bg=pal["card"], fg=pal["text_sec"])
        self.stale_entry.config(bg=pal["input_bg"], fg=pal["text"], insertbackground=pal["text"])
        self.repos_wrap.config(bg=pal["card"])
        for chk in (self.chk_sound, self.chk_toast, self.chk_sub, self.chk_hidden):
            chk.config(
                bg=pal["card"],
                fg=pal["text_sec"],
                activebackground=pal["card"],
                activeforeground=pal["text"],
                selectcolor=pal["input_bg"],
            )

        self.list_container.config(bg=pal["panel"])
        self.canvas.config(bg=pal["panel"])
        self.cards_frame.config(bg=pal["panel"])
        self.footer.config(bg=pal["surface"])
        self.footer_lbl.config(bg=pal["surface"], fg=pal["dim"])
        for link in (self.quit_btn, self.web_btn, self.theme_btn, self.source_lbl):
            link.config(bg=pal["surface"], fg=pal["muted"])
        self.theme_btn.config(text="Dark" if self.theme == "light" else "Light")
        self._rebuild_menu()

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

    def _persist_position(self) -> None:
        try:
            x = int(self.root.winfo_x())
            y = int(self.root.winfo_y())
            self.engine.store.update_hud({"x": x, "y": y})
        except Exception:
            pass

    def _start_drag(self, event: tk.Event[Any]) -> None:
        self._press_x = event.x_root
        self._press_y = event.y_root
        self._drag_off_x = event.x_root - self.root.winfo_x()
        self._drag_off_y = event.y_root - self.root.winfo_y()
        self._moved = False

    def _on_drag(self, event: tk.Event[Any]) -> None:
        if not self._moved and abs(event.x_root - self._press_x) < 4 and abs(event.y_root - self._press_y) < 4:
            return
        self._moved = True
        nx = event.x_root - self._drag_off_x
        ny = event.y_root - self._drag_off_y
        self.root.geometry(f"+{nx}+{ny}")

    def _end_drag(self, _event: tk.Event[Any], on_click: Any = None) -> None:
        if self._moved:
            self._moved = False
            self._persist_position()
        elif on_click is not None:
            on_click()

    def _on_island_motion(self, event: tk.Event[Any]) -> None:
        hit = None
        for x0, x1, sid, title, st in self._dot_hitboxes:
            if x0 <= event.x <= x1:
                hit = (sid, title, st)
                break
        if hit:
            sid, title, st = hit
            if self._hovered_sid != sid:
                self._hovered_sid = sid
                self._hover_title = title
                self._hover_status = st
                self._update_island_label(self.engine.get_snapshot())
        elif self._hovered_sid is not None:
            self._hovered_sid = None
            self._hover_title = None
            self._hover_status = None
            self._update_island_label(self.engine.get_snapshot())

    def _on_island_leave(self, _event: tk.Event[Any]) -> None:
        if self._hovered_sid is not None:
            self._hovered_sid = None
            self._hover_title = None
            self._hover_status = None
            self._update_island_label(self.engine.get_snapshot())

    def _on_mousewheel(self, event: tk.Event[Any]) -> None:
        if not self.expanded:
            return
        delta = -1 if event.delta > 0 else 1
        self._scroll_units(delta * 2)

    def _scroll_units(self, units: int) -> None:
        if not self.expanded:
            return
        try:
            self.canvas.yview_scroll(units, "units")
        except tk.TclError:
            pass

    def _show_menu(self, event: tk.Event[Any]) -> None:
        try:
            self.menu.tk_popup(event.x_root, event.y_root)
        finally:
            self.menu.grab_release()

    def _set_footer_status(self, message: str) -> None:
        pal = self._pal()
        if self._banner_job is not None:
            try:
                self.root.after_cancel(self._banner_job)
            except tk.TclError:
                pass
            self._banner_job = None
        self.footer_lbl.config(text=message, fg=pal["accent_fg"])
        self._banner_job = self.root.after(
            2600,
            lambda: self.footer_lbl.config(text="Dynamic Island", fg=self._pal()["dim"]),
        )

    def _set_filter(self, key: str) -> None:
        self.status_filter = key
        self._apply_theme_colors()
        self._last_cards_sig = None
        self._refresh(schedule_next=False)

    def _cycle_source_filter(self) -> None:
        order = ["all", "antigravity", "claude", "codex", "git", "webhook"]
        idx = (order.index(self.source_filter) + 1) % len(order) if self.source_filter in order else 0
        self.source_filter = order[idx]
        label = "All" if self.source_filter == "all" else SOURCE_LABELS.get(self.source_filter, self.source_filter)
        self.source_lbl.config(text=f"Source: {label}")
        self._last_cards_sig = None
        self._refresh(schedule_next=False)

    def _toggle_prefs(self) -> None:
        self.show_prefs = not self.show_prefs
        if self.show_prefs:
            self.prefs_panel.pack(fill="x", padx=10, pady=(0, 8), before=self.list_container)
            self._sync_prefs_controls()
        else:
            self.prefs_panel.pack_forget()

    def _sync_prefs_controls(self) -> None:
        snap = self.engine.get_snapshot()
        settings = snap.get("settings", {})
        self.stale_var.set(str(settings.get("stale_minutes", 15)))
        self.sound_var.set(bool(settings.get("sound", True)))
        self.toast_var.set(bool(settings.get("toast", True)))
        self.sub_var.set(bool(settings.get("show_subagents", False)))
        self.hidden_var.set(self.show_hidden)

        for child in self.repos_wrap.winfo_children():
            child.destroy()
        pal = self._pal()
        repos = snap.get("watched_repos", [])
        if repos:
            lbl = tk.Label(self.repos_wrap, text="Repos:", fg=pal["dim"], bg=pal["card"], font=_ui_font(8))
            lbl.pack(side="left", padx=(0, 4))
        for rp in repos:
            short = Path(rp).name or rp
            chip = tk.Frame(self.repos_wrap, bg=pal["control"], padx=5, pady=1)
            chip.pack(side="left", padx=2)
            tk.Label(chip, text=short, fg=pal["text_sec"], bg=pal["control"], font=_ui_font(8)).pack(side="left")
            rm = tk.Label(chip, text=" x", fg=pal["muted"], bg=pal["control"], font=_ui_font(8, "bold"), cursor="hand2")
            rm.pack(side="left")
            rm.bind("<Button-1>", lambda _e, path=rp: self._remove_repo(path))

    def _save_stale_minutes(self) -> None:
        try:
            mins = int(self.stale_var.get().strip())
        except ValueError:
            return
        self.engine.store.update_settings({"stale_minutes": mins})
        self.engine.poll_once(allow_alerts=False)
        self._last_cards_sig = None
        self._refresh(schedule_next=False)

    def _save_toggles(self) -> None:
        self.engine.store.update_settings({
            "sound": bool(self.sound_var.get()),
            "toast": bool(self.toast_var.get()),
            "show_subagents": bool(self.sub_var.get()),
        })
        self.engine.poll_once(allow_alerts=False)
        self._last_cards_sig = None
        self._refresh(schedule_next=False)

    def _toggle_show_hidden(self) -> None:
        self.show_hidden = bool(self.hidden_var.get())
        self._last_cards_sig = None
        self._refresh(schedule_next=False)

    def _pick_and_watch_repo(self) -> None:
        chosen = filedialog.askdirectory(title="Select Git repository folder to watch", parent=self.root)
        if not chosen:
            return
        self.engine.store.add_repo(chosen)
        self.engine.poll_once(allow_alerts=False)
        if self.show_prefs:
            self._sync_prefs_controls()
        self._last_cards_sig = None
        self._refresh(schedule_next=False)
        self._set_footer_status(f"Watching: {Path(chosen).name}")

    def _remove_repo(self, path: str) -> None:
        self.engine.store.remove_repo(path)
        self.engine.poll_once(allow_alerts=False)
        if self.show_prefs:
            self._sync_prefs_controls()
        self._last_cards_sig = None
        self._refresh(schedule_next=False)

    def toggle_theme(self) -> None:
        self.theme = "dark" if self.theme == "light" else "light"
        self.engine.store.update_hud({"theme": self.theme})
        self._last_root_bg = None
        self._last_header_sig = None
        self._last_dots_sig = None
        self._last_cards_sig = None
        self._apply_theme_colors()
        self._refresh(schedule_next=False)

    def toggle_expanded(self, force: bool | None = None) -> None:
        target = (not self.expanded) if force is None else bool(force)
        if target == self.expanded:
            return
        old_w = self.width
        cur_x = self.root.winfo_x()
        cur_y = self.root.winfo_y()
        center_x = cur_x + old_w // 2

        self.expanded = target
        self.engine.store.update_hud({"expanded": self.expanded})

        screen_w = self.root.winfo_screenwidth()
        screen_h = self.root.winfo_screenheight()

        if self.expanded:
            self.island_bar.pack_forget()
            self.header.pack(fill="x", side="top")
            self.header.pack_propagate(False)
            self.body.pack(fill="both", expand=True)
            self.width = self.panel_width
            self.height = self.panel_height
        else:
            self.body.pack_forget()
            self.header.pack_forget()
            self.island_bar.pack(fill="both", expand=True)
            self.island_bar.pack_propagate(False)
            self.width = self.compact_width
            self.height = self.compact_height

        # Bloom/collapse symmetrically from horizontal center
        new_x = max(8, min(center_x - self.width // 2, max(8, screen_w - self.width - 8)))
        new_y = max(8, min(cur_y, max(8, screen_h - self.height - 40)))
        self.root.geometry(f"{self.width}x{self.height}+{new_x}+{new_y}")
        self._persist_position()
        self._last_header_sig = None
        self._last_dots_sig = None
        self._last_cards_sig = None
        self._apply_theme_colors()
        self._apply_native_round_corners()
        self._refresh(schedule_next=False)

    def request_wake(self) -> None:
        """Thread-safe callback invoked by HTTP server to surface and expand the widget."""
        try:
            self.root.after(0, self.wake_and_expand)
        except Exception:
            pass

    def wake_and_expand(self) -> None:
        try:
            self.root.deiconify()
            self.root.lift()
            self.root.attributes("-topmost", True)
            self.topmost = True
            if not self.expanded:
                self.toggle_expanded(force=True)
            else:
                self._refresh(schedule_next=False)
            self.root.focus_force()
        except Exception:
            pass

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
        self._last_cards_sig = None
        self._refresh(schedule_next=False)

    def _ack_one(self, sid: str, updated_at: float) -> None:
        self.engine.store.ack(sid, updated_at)
        self.engine.poll_once(allow_alerts=False)
        self._last_cards_sig = None
        self._refresh(schedule_next=False)

    def _toggle_pin(self, sid: str) -> None:
        self.engine.store.toggle_pin(sid)
        self.engine.poll_once(allow_alerts=False)
        self._last_cards_sig = None
        self._refresh(schedule_next=False)

    def _toggle_hide(self, sid: str) -> None:
        self.engine.store.toggle_hide(sid)
        self.engine.poll_once(allow_alerts=False)
        self._last_cards_sig = None
        self._refresh(schedule_next=False)

    def _open_note_editor(self, sid: str) -> None:
        if sid in self._open_notes:
            self._open_notes.remove(sid)
        else:
            self._open_notes.add(sid)
        self._last_cards_sig = None
        self._refresh(schedule_next=False)

    def _save_note(self, sid: str, value: str) -> None:
        cleaned = value.strip()
        if not cleaned:
            self._open_notes.discard(sid)
        self.engine.store.set_note(sid, cleaned)
        self.engine.poll_once(allow_alerts=False)
        self._last_cards_sig = None
        self._refresh(schedule_next=False)
        if cleaned:
            self._set_footer_status("Saved NEXT parking note")

    def _copy_handoff(self, sid: str, title: str) -> None:
        txt = self.engine.build_handoff_text(sid)
        if not txt:
            return
        try:
            self.root.clipboard_clear()
            self.root.clipboard_append(txt)
            self.root.update_idletasks()
            self._set_footer_status(f"Copied handoff: {title[:26]}")
        except tk.TclError:
            pass

    def _toggle_sound(self) -> None:
        cur = bool(self.engine.store.snapshot()["settings"].get("sound", True))
        self.engine.store.update_settings({"sound": not cur})
        self.engine.poll_once(allow_alerts=False)
        if self.show_prefs:
            self._sync_prefs_controls()

    def _toggle_topmost(self) -> None:
        self.topmost = not self.topmost
        self.root.attributes("-topmost", self.topmost)

    def close(self) -> None:
        self._persist_position()
        for job in (self._refresh_job, self._banner_job):
            if job is not None:
                try:
                    self.root.after_cancel(job)
                except tk.TclError:
                    pass
        self.root.quit()
        self.root.destroy()

    @staticmethod
    def _format_age(updated_at: float, server_time: float) -> str:
        diff = max(0, int(server_time - updated_at))
        if diff < 60:
            return "<1m"
        if diff < 3600:
            return f"{diff // 60}m"
        if diff < 86400:
            return f"{diff // 3600}h"
        return f"{diff // 86400}d"

    def _filtered_sessions(self, sessions: list[dict[str, Any]]) -> list[dict[str, Any]]:
        out = []
        for s in sessions:
            if not self.show_hidden and s.get("hidden"):
                continue
            if self.source_filter != "all" and s.get("source") != self.source_filter:
                continue
            st = s.get("status")
            if self.status_filter == "waiting" and st not in ("waiting", "error"):
                continue
            if self.status_filter == "running" and st != "running":
                continue
            if self.status_filter == "pinned" and not s.get("pinned"):
                continue
            out.append(s)
        return out

    def _update_island_dots(self, snap: dict[str, Any]) -> None:
        active = [
            s
            for s in snap.get("sessions", [])
            if not s.get("hidden") and s.get("status") in ("running", "waiting", "error")
        ]
        # Order running green dots first, then waiting amber, then error red
        priority = {"running": 0, "waiting": 1, "error": 2}
        active.sort(key=lambda r: (priority.get(r["status"], 9), -float(r.get("updated_at", 0.0))))

        sig = (self.theme, tuple((s["id"], s["status"], s["title"]) for s in active[:12]), len(active))
        if sig == self._last_dots_sig:
            return
        self._last_dots_sig = sig

        pal = self._pal()
        self.island_canvas.delete("all")
        self._dot_hitboxes.clear()

        if not active:
            # Single calm neutral dot when all clear
            self.island_canvas.create_oval(4, 13, 14, 23, fill=pal["dot_off"], outline="")
            self.island_canvas.configure(width=22)
            return

        max_dots = 7
        shown = active[:max_dots]
        overflow = len(active) - len(shown)

        x = 4
        cy = 18
        for s in shown:
            st = s["status"]
            if st == "running":
                core, halo = pal["run"], pal["run_halo"]
            elif st == "waiting":
                core, halo = pal["wait"], pal["wait_halo"]
            else:
                core, halo = pal["err"], pal["err_halo"]

            # Soft outer halo + crisp inner status circle
            self.island_canvas.create_oval(x, cy - 7, x + 14, cy + 7, fill=halo, outline="")
            self.island_canvas.create_oval(x + 2, cy - 5, x + 12, cy + 5, fill=core, outline="")
            self._dot_hitboxes.append((x, x + 14, str(s["id"]), str(s["title"]), str(st)))
            x += 17

        if overflow > 0:
            self.island_canvas.create_text(x + 6, cy, text=f"+{overflow}", fill=pal["muted"], font=_ui_font(8, "bold"))
            x += 18

        self.island_canvas.configure(width=max(24, x + 2))

    def _update_island_label(self, snap: dict[str, Any]) -> None:
        pal = self._pal()
        if self._hover_title is not None:
            short = self._hover_title if len(self._hover_title) <= 18 else self._hover_title[:16] + ".."
            st_lbl = "Run" if self._hover_status == "running" else ("Wait" if self._hover_status == "waiting" else "Err")
            col = pal["run_fg"] if self._hover_status == "running" else (pal["wait_fg"] if self._hover_status == "waiting" else pal["err_fg"])
            self.island_lbl.config(text=f"{short}  ·  {st_lbl}", fg=col)
            return

        counts = snap.get("counts", {})
        run_n = int(counts.get("running", 0))
        wait_n = int(counts.get("waiting", 0))
        err_n = int(counts.get("error", 0))

        parts: list[str] = []
        if run_n > 0:
            parts.append(f"{run_n} running")
        if wait_n > 0:
            parts.append(f"{wait_n} waiting")
        if err_n > 0:
            parts.append(f"{err_n} error")

        if parts:
            txt = "  ·  ".join(parts)
            fg = pal["text"]
        else:
            txt = "All clear"
            fg = pal["muted"]
        if self.island_lbl.cget("text") != txt or self.island_lbl.cget("fg") != fg:
            self.island_lbl.config(text=txt, fg=fg)

    def _render_cards(self, snap: dict[str, Any]) -> None:
        try:
            focus_w = self.root.focus_get()
            if focus_w is not None and focus_w in self._note_widgets:
                return
        except Exception:
            pass

        sessions = self._filtered_sessions(snap.get("sessions", []))
        server_time = float(snap.get("server_time", 0.0))
        stale_min = int(snap.get("settings", {}).get("stale_minutes", 15))

        # Structure signature intentionally excludes volatile age strings to avoid rebuilding cards every second
        sig = (
            self.theme,
            self.status_filter,
            self.source_filter,
            self.show_hidden,
            tuple(sorted(self._open_notes)),
            tuple(
                (
                    s["id"],
                    s["status"],
                    s["title"],
                    s.get("progress", ""),
                    s.get("note", ""),
                    bool(s.get("pinned")),
                    bool(s.get("hidden")),
                    bool(s.get("overdue")),
                )
                for s in sessions
            ),
        )
        if sig == self._last_cards_sig:
            # In-place update for age labels only (zero flicker!)
            for s in sessions:
                lbl = self._age_labels.get(s["id"])
                if lbl is not None:
                    new_age = self._format_age(float(s.get("updated_at", 0.0)), server_time)
                    if lbl.cget("text") != new_age:
                        lbl.config(text=new_age)
            return
        self._last_cards_sig = sig

        self._note_widgets.clear()
        self._age_labels.clear()
        for child in self.cards_frame.winfo_children():
            child.destroy()

        pal = self._pal()
        if not sessions:
            empty = tk.Label(
                self.cards_frame,
                text="All clear. No matching active contexts.",
                fg=pal["muted"],
                bg=pal["panel"],
                font=_ui_font(9),
                pady=36,
            )
            empty.pack(fill="x")
            return

        for s in sessions:
            sid = s["id"]
            st = s["status"]
            card = tk.Frame(
                self.cards_frame,
                bg=pal["card"],
                highlightbackground=pal["divider"],
                highlightthickness=1,
                padx=10,
                pady=8,
            )
            card.pack(fill="x", pady=(0, 6))

            top = tk.Frame(card, bg=pal["card"])
            top.pack(fill="x")

            dot_col = pal["dot_off"]
            if st == "running":
                dot_col = pal["run"]
            elif st == "waiting":
                dot_col = pal["wait"]
            elif st == "error":
                dot_col = pal["err"]

            dot = tk.Canvas(top, width=10, height=10, bg=pal["card"], highlightthickness=0)
            dot.create_oval(1, 1, 9, 9, fill=dot_col, outline="")
            dot.pack(side="left", padx=(0, 6), pady=4)

            title_txt = str(s["title"])
            if len(title_txt) > 32:
                title_txt = title_txt[:30] + ".."
            tk.Label(
                top,
                text=title_txt,
                fg=pal["text"] if st != "idle" else pal["text_sec"],
                bg=pal["card"],
                font=_ui_font(9, "bold" if st != "idle" else "normal"),
                anchor="w",
            ).pack(side="left")

            src_name = SOURCE_LABELS.get(str(s.get("source", "")), str(s.get("source", "")))
            tk.Label(
                top,
                text=src_name,
                fg=pal["muted"],
                bg=pal["control"],
                font=_ui_font(7, "bold"),
                padx=5,
                pady=1,
            ).pack(side="left", padx=(6, 0))

            if s.get("overdue"):
                tk.Label(
                    top,
                    text=f"{stale_min}m+",
                    fg=pal["wait_fg"],
                    bg=pal["wait_bg"],
                    font=_ui_font(7, "bold"),
                    padx=5,
                    pady=1,
                ).pack(side="left", padx=(4, 0))

            if s.get("pinned"):
                tk.Label(
                    top,
                    text="PIN",
                    fg=pal["accent_fg"],
                    bg=pal["accent_bg"],
                    font=_ui_font(7, "bold"),
                    padx=5,
                    pady=1,
                ).pack(side="left", padx=(4, 0))

            if st == "waiting":
                ack_btn = tk.Label(
                    top,
                    text="Ack",
                    fg=pal["wait_fg"],
                    bg=pal["wait_bg"],
                    font=_ui_font(8, "bold"),
                    padx=8,
                    pady=1,
                    cursor="hand2",
                )
                ack_btn.pack(side="right", padx=(4, 0))
                ack_btn.bind("<Button-1>", lambda _e, i=sid, ts=float(s["updated_at"]): self._ack_one(i, ts))

            age_txt = self._format_age(float(s.get("updated_at", 0.0)), server_time)
            age_lbl = tk.Label(top, text=age_txt, fg=pal["dim"], bg=pal["card"], font=_ui_font(8))
            age_lbl.pack(side="right", padx=(4, 2))
            self._age_labels[sid] = age_lbl

            prog_txt = str(s.get("progress") or "-")
            tk.Label(
                card,
                text=prog_txt,
                fg=pal["muted"],
                bg=pal["card"],
                font=_ui_font(8),
                anchor="w",
                justify="left",
                wraplength=396,
            ).pack(fill="x", padx=(16, 0), pady=(3, 0))

            note_val = str(s.get("note") or "")
            if note_val or sid in self._open_notes:
                note_row = tk.Frame(card, bg=pal["card"])
                note_row.pack(fill="x", padx=(16, 0), pady=(5, 0))
                tk.Label(note_row, text="NEXT", fg=pal["accent_fg"], bg=pal["card"], font=_ui_font(7, "bold")).pack(side="left", padx=(0, 6))
                var = tk.StringVar(value=note_val)
                entry = tk.Entry(
                    note_row,
                    textvariable=var,
                    bg=pal["input_bg"],
                    fg=pal["text"],
                    insertbackground=pal["text"],
                    relief="flat",
                    bd=4,
                    font=_ui_font(8),
                )
                entry.pack(side="left", fill="x", expand=True)
                self._note_widgets.add(entry)
                entry.bind("<Return>", lambda _e, i=sid, v=var: self._save_note(i, v.get()))
                entry.bind("<FocusOut>", lambda _e, i=sid, v=var: self._save_note(i, v.get()))
                if sid in self._open_notes and not note_val:
                    entry.focus_set()

            acts = tk.Frame(card, bg=pal["card"])
            acts.pack(fill="x", padx=(14, 0), pady=(5, 0))

            def _add_act(txt: str, cb: Any) -> None:
                lbl = tk.Label(
                    acts,
                    text=txt,
                    fg=pal["dim"],
                    bg=pal["card"],
                    font=_ui_font(8),
                    padx=5,
                    pady=1,
                    cursor="hand2",
                )
                lbl.pack(side="left", padx=(0, 4))
                lbl.bind("<Button-1>", lambda _e, fn=cb: fn())
                lbl.bind("<Enter>", lambda _e, w=lbl: w.config(fg=self._pal()["text"], bg=self._pal()["control"]))
                lbl.bind("<Leave>", lambda _e, w=lbl: w.config(fg=self._pal()["dim"], bg=self._pal()["card"]))

            _add_act("Unpin" if s.get("pinned") else "Pin", lambda i=sid: self._toggle_pin(i))
            _add_act("Note", lambda i=sid: self._open_note_editor(i))
            _add_act("Copy", lambda i=sid, t=str(s["title"]): self._copy_handoff(i, t))
            if s.get("workspace_path"):
                _add_act("Open", lambda wp=str(s["workspace_path"]): _open_folder(wp))
            _add_act("Show" if s.get("hidden") else "Hide", lambda i=sid: self._toggle_hide(i))

    def _refresh(self, schedule_next: bool = True) -> None:
        snap = self.engine.get_snapshot()
        counts = snap.get("counts", {})
        run_n = int(counts.get("running", 0))
        wait_n = int(counts.get("waiting", 0))
        err_n = int(counts.get("error", 0))
        overdue_n = int(counts.get("overdue", 0))
        pal = self._pal()

        target_border = pal["border_calm"]
        if err_n > 0:
            target_border = pal["border_err"]
        elif overdue_n > 0:
            target_border = pal["border_overdue"]

        if target_border != self._last_root_bg:
            self._last_root_bg = target_border
            self.root.configure(bg=target_border)

        active = [
            s
            for s in snap.get("sessions", [])
            if not s.get("hidden") and s.get("status") in ("waiting", "running", "error")
        ]
        top_txt = "All clear"
        if active:
            t = str(active[0]["title"])
            top_txt = t if len(t) <= 22 else t[:20] + ".."

        header_sig = (self.theme, run_n, wait_n, top_txt)
        if header_sig != self._last_header_sig:
            self._last_header_sig = header_sig
            self.run_lbl.config(text=f"RUN {run_n}", fg=pal["run_fg"] if run_n > 0 else pal["dim"])
            self.run_dot.itemconfig(self.run_dot_oval, fill=pal["run"] if run_n > 0 else pal["dot_off"])
            self.wait_lbl.config(text=f"WAIT {wait_n}", fg=pal["wait_fg"] if wait_n > 0 else pal["dim"])
            self.wait_dot.itemconfig(self.wait_dot_oval, fill=pal["wait"] if wait_n > 0 else pal["dot_off"])
            self.focus_lbl.config(text=top_txt, fg=pal["text"] if active else pal["muted"])

        if self.expanded:
            self._render_cards(snap)
        else:
            self._update_island_dots(snap)
            self._update_island_label(snap)

        if schedule_next:
            self._refresh_job = self.root.after(1000, self._refresh)

    def run(self) -> None:
        self.root.after(120, self._refresh)
        self.root.mainloop()
