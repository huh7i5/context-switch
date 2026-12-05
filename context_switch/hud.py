"""Apple Dynamic Island-inspired desktop floating widget with rounded Canvas cards (zero emojis)."""

from __future__ import annotations

import ctypes
import gc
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
        "border_calm": "#dcdce3",
        "border_overdue": "#d0d0d8",
        "border_err": "#ff3b30",
        "surface": "#ffffff",
        "panel": "#f4f4f7",
        "card": "#ffffff",
        "card_border": "#e4e4ec",
        "divider": "#e6e6ee",
        "control": "#ececf1",
        "control_hover": "#e0e0e7",
        "segment_bg": "#e8e8ee",
        "segment_active": "#ffffff",
        "input_bg": "#f2f2f7",
        "text": "#1d1d1f",
        "text_sec": "#52525b",
        "muted": "#6e6e73",
        "dim": "#8e8e93",
        "run": "#34c759",
        "run_halo": "#d1fae5",
        "run_fg": "#15803d",
        "run_bg": "#e6f8ec",
        "wait": "#ff9f0a",
        "wait_halo": "#fef3c7",
        "wait_fg": "#b45309",
        "wait_bg": "#fef3dc",
        "wait_bg_hover": "#fde8c2",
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
        "border_calm": "#2c2c30",
        "border_overdue": "#3a3a42",
        "border_err": "#ff453a",
        "surface": "#161618",
        "panel": "#1b1b1e",
        "card": "#222227",
        "card_border": "#303037",
        "divider": "#2c2c32",
        "control": "#2a2a31",
        "control_hover": "#373740",
        "segment_bg": "#242429",
        "segment_active": "#34343c",
        "input_bg": "#131316",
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
        "wait_bg_hover": "#463115",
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


def _enable_dpi_awareness() -> None:
    if platform.system() != "Windows":
        return
    try:
        ctypes.windll.shcore.SetProcessDpiAwareness(2)
    except Exception:
        try:
            ctypes.windll.user32.SetProcessDPIAware()
        except Exception:
            pass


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


def _draw_rounded_box(
    canvas: tk.Canvas,
    x1: float,
    y1: float,
    x2: float,
    y2: float,
    radius: float,
    fill: str,
    border: str = "",
    tag: str = "",
) -> list[int]:
    """Draw a smooth rounded rectangle (plus optional 1px border) using oval corners."""
    items: list[int] = []
    kw = {"tags": (tag,)} if tag else {}

    def _filled(ax1: float, ay1: float, ax2: float, ay2: float, r: float, col: str) -> None:
        r = max(1.0, min(r, (ax2 - ax1) / 2.0, (ay2 - ay1) / 2.0))
        d = r * 2.0
        items.append(canvas.create_oval(ax1, ay1, ax1 + d, ay1 + d, fill=col, outline="", **kw))
        items.append(canvas.create_oval(ax2 - d, ay1, ax2, ay1 + d, fill=col, outline="", **kw))
        items.append(canvas.create_oval(ax1, ay2 - d, ax1 + d, ay2, fill=col, outline="", **kw))
        items.append(canvas.create_oval(ax2 - d, ay2 - d, ax2, ay2, fill=col, outline="", **kw))
        items.append(canvas.create_rectangle(ax1 + r, ay1, ax2 - r, ay2, fill=col, outline="", **kw))
        items.append(canvas.create_rectangle(ax1, ay1 + r, ax2, ay2 - r, fill=col, outline="", **kw))

    if border:
        _filled(x1, y1, x2, y2, radius, border)
        _filled(x1 + 1, y1 + 1, x2 - 1, y2 - 1, max(1.0, radius - 1.0), fill)
    else:
        _filled(x1, y1, x2, y2, radius, fill)
    return items


class FloatingHud:
    """Apple White Dynamic Island capsule + rounded Canvas floating cards (low-RAM, zero flicker)."""

    MAX_CARDS_DEFAULT = 20

    def __init__(self, engine: ContextEngine, url: str) -> None:
        _enable_dpi_awareness()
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
        self._show_all_cards = False

        self._open_notes: set[str] = set()
        self._note_widgets: set[tk.Widget] = set()
        self._age_items: dict[str, tuple[tk.Canvas, int]] = {}
        self._hovered_sid: str | None = None
        self._hover_title: str | None = None
        self._hover_status: str | None = None
        self._dot_hitboxes: list[tuple[int, int, str, str, str]] = []
        self._toolbar_regions: list[tuple[float, float, float, float, Any]] = []

        self._last_root_bg: str | None = None
        self._last_snapshot_version: int = -1
        self._last_header_sig: Any = None
        self._last_dots_sig: Any = None
        self._last_cards_sig: Any = None
        self._last_minute_bucket: int = -1

        self._banner_job: str | None = None
        self._refresh_job: str | None = None

        self.compact_width = 296
        self.compact_height = 38
        self.panel_width = 468
        self.panel_height = 554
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

        self.frame = tk.Frame(self.root, bg=pal["surface"], bd=0)
        self.frame.pack(fill="both", expand=True, padx=1, pady=1)

        # --- Compact Dynamic Island Bar ---
        self.island_bar = tk.Frame(self.frame, bg=pal["surface"], height=36)
        self.island_canvas = tk.Canvas(
            self.island_bar,
            width=116,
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

        # --- Expanded Header Bar ---
        self.header = tk.Frame(self.frame, bg=pal["surface"], height=40)
        self.run_dot = tk.Canvas(self.header, width=10, height=10, bg=pal["surface"], highlightthickness=0)
        self.run_dot_oval = self.run_dot.create_oval(1, 1, 9, 9, fill=pal["run"], outline="")
        self.run_dot.pack(side="left", padx=(14, 4), pady=15)

        self.run_lbl = tk.Label(self.header, text="RUN 0", fg=pal["run_fg"], bg=pal["surface"], font=_ui_font(9, "bold"))
        self.run_lbl.pack(side="left", padx=(0, 10))

        self.wait_dot = tk.Canvas(self.header, width=10, height=10, bg=pal["surface"], highlightthickness=0)
        self.wait_dot_oval = self.wait_dot.create_oval(1, 1, 9, 9, fill=pal["dot_off"], outline="")
        self.wait_dot.pack(side="left", padx=(0, 4), pady=15)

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
        self.toggle_btn.pack(side="right", padx=(2, 12), pady=9)
        self.toggle_btn.bind("<Button-1>", lambda _e: self.toggle_expanded(False))
        self.toggle_btn.bind("<Enter>", lambda _e: self.toggle_btn.itemconfig(self._toggle_bg, fill=self._pal()["control_hover"]))
        self.toggle_btn.bind("<Leave>", lambda _e: self.toggle_btn.itemconfig(self._toggle_bg, fill=self._pal()["control"]))

        for w in (self.header, self.run_dot, self.run_lbl, self.wait_dot, self.wait_lbl, self.sep, self.focus_lbl):
            self._bind_drag_or_click(w, on_click=None, on_double_click=lambda: self.toggle_expanded(False))

        # --- Expandable Body ---
        self.body = tk.Frame(self.frame, bg=pal["panel"], bd=0)
        self._build_body_chrome()
        for w in (self.toolbar_canvas, self.footer, self.footer_lbl):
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

        # Pure Canvas toolbar with true pill segmented control & rounded buttons
        self.toolbar_canvas = tk.Canvas(
            self.body,
            width=466,
            height=42,
            bg=pal["panel"],
            highlightthickness=0,
            cursor="hand2",
        )
        self.toolbar_canvas.pack(fill="x")
        self.toolbar_canvas.bind("<Button-1>", self._on_toolbar_click)
        self._draw_toolbar()

        # Collapsible Prefs drawer
        self.prefs_panel = tk.Frame(self.body, bg=pal["card"], padx=12, pady=8)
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
        self.list_container.pack(fill="both", expand=True, padx=12, pady=(0, 6))

        self.canvas = tk.Canvas(self.list_container, bg=pal["panel"], highlightthickness=0, bd=0)
        self.canvas.pack(fill="both", expand=True)

        self.cards_frame = tk.Frame(self.canvas, bg=pal["panel"])
        self._canvas_win = self.canvas.create_window((0, 0), window=self.cards_frame, anchor="nw")
        self.cards_frame.bind("<Configure>", lambda _e: self.canvas.configure(scrollregion=self.canvas.bbox("all")))
        self.canvas.bind("<Configure>", lambda e: self.canvas.itemconfigure(self._canvas_win, width=e.width))

        self.footer = tk.Frame(self.body, bg=pal["surface"], height=28, padx=14)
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

    def _draw_toolbar(self) -> None:
        pal = self._pal()
        c = self.toolbar_canvas
        c.delete("all")
        self._toolbar_regions.clear()

        # Segmented pill container on left
        sx, sy, sh = 12, 8, 26
        tabs = [("all", "All", 40), ("waiting", "Wait", 44), ("running", "Run", 42), ("pinned", "Pin", 40)]
        total_sw = sum(w for _, _, w in tabs) + 6
        _draw_rounded_box(c, sx, sy, sx + total_sw, sy + sh, 13, pal["segment_bg"])

        cx = sx + 3
        for key, title, tw in tabs:
            active = key == self.status_filter
            if active:
                _draw_rounded_box(c, cx, sy + 3, cx + tw, sy + sh - 3, 10, pal["segment_active"])
            c.create_text(
                cx + tw / 2,
                sy + sh / 2,
                text=title,
                fill=pal["text"] if active else pal["muted"],
                font=_ui_font(8, "bold" if active else "normal"),
            )
            self._toolbar_regions.append((cx, sy, cx + tw, sy + sh, lambda k=key: self._set_filter(k)))
            cx += tw

        # Right-side action pills: Ack All, +Repo, Prefs
        rx = 454
        right_pills = [
            ("Prefs", 48, self._toggle_prefs, self.show_prefs),
            ("+Repo", 52, self._pick_and_watch_repo, False),
            ("Ack All", 56, self._ack_all, False),
        ]
        for label, pw, cb, active in right_pills:
            x1 = rx - pw
            bg = pal["accent_bg"] if active else pal["control"]
            fg = pal["accent_fg"] if active else pal["text_sec"]
            _draw_rounded_box(c, x1, sy, rx, sy + sh, 13, bg)
            c.create_text((x1 + rx) / 2, sy + sh / 2, text=label, fill=fg, font=_ui_font(8, "bold"))
            self._toolbar_regions.append((x1, sy, rx, sy + sh, cb))
            rx = x1 - 6

    def _on_toolbar_click(self, event: tk.Event[Any]) -> None:
        for x1, y1, x2, y2, cb in self._toolbar_regions:
            if x1 <= event.x <= x2 and y1 <= event.y <= y2:
                cb()
                return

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

        self.island_bar.config(bg=pal["surface"])
        self.island_canvas.config(bg=pal["surface"])
        self.island_lbl.config(bg=pal["surface"])
        self.island_chevron.config(bg=pal["surface"])
        self.island_chevron.itemconfig(self._island_chev_bg, fill=pal["control"])
        self.island_chevron.itemconfig(self._island_chev_line, fill=pal["muted"])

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

        self.body.config(bg=pal["panel"])
        self.top_divider.config(bg=pal["divider"])
        self.toolbar_canvas.config(bg=pal["panel"])
        self._draw_toolbar()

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
                self._update_island_label(self.engine.get_snapshot(copy_data=False))
        elif self._hovered_sid is not None:
            self._hovered_sid = None
            self._hover_title = None
            self._hover_status = None
            self._update_island_label(self.engine.get_snapshot(copy_data=False))

    def _on_island_leave(self, _event: tk.Event[Any]) -> None:
        if self._hovered_sid is not None:
            self._hovered_sid = None
            self._hover_title = None
            self._hover_status = None
            self._update_island_label(self.engine.get_snapshot(copy_data=False))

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
        self._show_all_cards = False
        self._draw_toolbar()
        self._last_cards_sig = None
        self._refresh(schedule_next=False, force=True)

    def _cycle_source_filter(self) -> None:
        order = ["all", "antigravity", "claude", "codex", "git", "webhook"]
        idx = (order.index(self.source_filter) + 1) % len(order) if self.source_filter in order else 0
        self.source_filter = order[idx]
        self._show_all_cards = False
        label = "All" if self.source_filter == "all" else SOURCE_LABELS.get(self.source_filter, self.source_filter)
        self.source_lbl.config(text=f"Source: {label}")
        self._last_cards_sig = None
        self._refresh(schedule_next=False, force=True)

    def _toggle_prefs(self) -> None:
        self.show_prefs = not self.show_prefs
        self._draw_toolbar()
        if self.show_prefs:
            self.prefs_panel.pack(fill="x", padx=12, pady=(0, 8), before=self.list_container)
            self._sync_prefs_controls()
        else:
            self.prefs_panel.pack_forget()

    def _sync_prefs_controls(self) -> None:
        snap = self.engine.get_snapshot(copy_data=False)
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
            tk.Label(self.repos_wrap, text="Repos:", fg=pal["dim"], bg=pal["card"], font=_ui_font(8)).pack(side="left", padx=(0, 4))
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
        self._refresh(schedule_next=False, force=True)

    def _save_toggles(self) -> None:
        self.engine.store.update_settings({
            "sound": bool(self.sound_var.get()),
            "toast": bool(self.toast_var.get()),
            "show_subagents": bool(self.sub_var.get()),
        })
        self.engine.poll_once(allow_alerts=False)
        self._refresh(schedule_next=False, force=True)

    def _toggle_show_hidden(self) -> None:
        self.show_hidden = bool(self.hidden_var.get())
        self._last_cards_sig = None
        self._refresh(schedule_next=False, force=True)

    def _pick_and_watch_repo(self) -> None:
        chosen = filedialog.askdirectory(title="Select Git repository folder to watch", parent=self.root)
        if not chosen:
            return
        self.engine.store.add_repo(chosen)
        self.engine.poll_once(allow_alerts=False)
        if self.show_prefs:
            self._sync_prefs_controls()
        self._refresh(schedule_next=False, force=True)
        self._set_footer_status(f"Watching: {Path(chosen).name}")

    def _remove_repo(self, path: str) -> None:
        self.engine.store.remove_repo(path)
        self.engine.poll_once(allow_alerts=False)
        if self.show_prefs:
            self._sync_prefs_controls()
        self._refresh(schedule_next=False, force=True)

    def toggle_theme(self) -> None:
        self.theme = "dark" if self.theme == "light" else "light"
        self.engine.store.update_hud({"theme": self.theme})
        self._last_root_bg = None
        self._last_header_sig = None
        self._last_dots_sig = None
        self._last_cards_sig = None
        self._apply_theme_colors()
        self._refresh(schedule_next=False, force=True)

    def _free_cards(self) -> None:
        self._note_widgets.clear()
        self._age_items.clear()
        self._last_cards_sig = None
        for child in self.cards_frame.winfo_children():
            child.destroy()
        gc.collect()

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
            self._free_cards()
            self.island_bar.pack(fill="both", expand=True)
            self.island_bar.pack_propagate(False)
            self.width = self.compact_width
            self.height = self.compact_height

        new_x = max(8, min(center_x - self.width // 2, max(8, screen_w - self.width - 8)))
        new_y = max(8, min(cur_y, max(8, screen_h - self.height - 40)))
        self.root.geometry(f"{self.width}x{self.height}+{new_x}+{new_y}")
        self._persist_position()
        self._last_header_sig = None
        self._last_dots_sig = None
        self._last_cards_sig = None
        self._apply_theme_colors()
        self._apply_native_round_corners()
        self._refresh(schedule_next=False, force=True)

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
                self._refresh(schedule_next=False, force=True)
            self.root.focus_force()
        except Exception:
            pass

    def _open_dashboard(self) -> None:
        webbrowser.open(self.url)

    def _ack_all(self) -> None:
        snap = self.engine.get_snapshot(copy_data=False)
        pairs = [
            (s["id"], float(s["updated_at"]))
            for s in snap["sessions"]
            if s["status"] == "waiting" and not s["hidden"]
        ]
        self.engine.store.ack_many(pairs)
        self.engine.poll_once(allow_alerts=False)
        self._refresh(schedule_next=False, force=True)

    def _ack_one(self, sid: str, updated_at: float) -> None:
        self.engine.store.ack(sid, updated_at)
        self.engine.poll_once(allow_alerts=False)
        self._refresh(schedule_next=False, force=True)

    def _toggle_pin(self, sid: str) -> None:
        self.engine.store.toggle_pin(sid)
        self.engine.poll_once(allow_alerts=False)
        self._refresh(schedule_next=False, force=True)

    def _toggle_hide(self, sid: str) -> None:
        self.engine.store.toggle_hide(sid)
        self.engine.poll_once(allow_alerts=False)
        self._refresh(schedule_next=False, force=True)

    def _open_note_editor(self, sid: str) -> None:
        if sid in self._open_notes:
            self._open_notes.remove(sid)
        else:
            self._open_notes.add(sid)
        self._last_cards_sig = None
        self._refresh(schedule_next=False, force=True)

    def _save_note(self, sid: str, value: str) -> None:
        cleaned = value.strip()
        if not cleaned:
            self._open_notes.discard(sid)
        self.engine.store.set_note(sid, cleaned)
        self.engine.poll_once(allow_alerts=False)
        self._refresh(schedule_next=False, force=True)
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
            self.island_lbl.config(text=f"{short}  \u00b7  {st_lbl}", fg=col)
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
            txt = "  \u00b7  ".join(parts)
            fg = pal["text"]
        else:
            txt = "All clear"
            fg = pal["muted"]
        if self.island_lbl.cget("text") != txt or self.island_lbl.cget("fg") != fg:
            self.island_lbl.config(text=txt, fg=fg)

    def _build_rounded_card(self, s: dict[str, Any], server_time: float, stale_min: int) -> tk.Canvas:
        """Render a complete Apple-style rounded card onto a single Canvas widget (low RAM, zero flicker)."""
        pal = self._pal()
        sid = s["id"]
        st = s["status"]
        note_val = str(s.get("note") or "")
        show_note = bool(note_val) or (sid in self._open_notes)

        prog_txt = str(s.get("progress") or "-")
        # Estimate summary line count for clean 1-2 line card height
        is_two_line = len(prog_txt) > 62
        summary_h = 34 if is_two_line else 22
        note_h = 32 if show_note else 0
        card_w = 442
        card_h = 68 + summary_h + note_h

        c = tk.Canvas(
            self.cards_frame,
            width=card_w,
            height=card_h,
            bg=pal["panel"],
            highlightthickness=0,
            bd=0,
        )
        _draw_rounded_box(c, 0, 0, card_w, card_h, 12, pal["card"], border=pal["card_border"])

        # Row 1: Status dot + Bold Primary Title + Age + Ack Pill
        dot_core, dot_halo = pal["dot_off"], ""
        if st == "running":
            dot_core, dot_halo = pal["run"], pal["run_halo"]
        elif st == "waiting":
            dot_core, dot_halo = pal["wait"], pal["wait_halo"]
        elif st == "error":
            dot_core, dot_halo = pal["err"], pal["err_halo"]

        if dot_halo:
            c.create_oval(13, 13, 27, 27, fill=dot_halo, outline="")
        c.create_oval(16, 16, 24, 24, fill=dot_core, outline="")

        title_txt = str(s["title"])
        max_title_chars = 30 if st == "waiting" else 38
        if len(title_txt) > max_title_chars:
            title_txt = title_txt[: max_title_chars - 2] + ".."

        c.create_text(
            34,
            20,
            text=title_txt,
            fill=pal["text"] if st != "idle" else pal["text_sec"],
            font=_ui_font(10, "bold" if st != "idle" else "normal"),
            anchor="w",
        )

        # Right side of Row 1: Ack pill (for waiting) + quiet age
        right_edge = card_w - 14
        hitboxes: list[tuple[float, float, float, float, Any]] = []

        if st == "waiting":
            aw = 44
            ax1 = right_edge - aw
            ack_items = _draw_rounded_box(c, ax1, 10, right_edge, 30, 10, pal["wait_bg"], tag="ack_btn")
            c.create_text((ax1 + right_edge) / 2, 20, text="Ack", fill=pal["wait_fg"], font=_ui_font(8, "bold"))
            ts = float(s["updated_at"])
            hitboxes.append((ax1, 8, right_edge, 32, lambda i=sid, t=ts: self._ack_one(i, t)))
            c.tag_bind("ack_btn", "<Enter>", lambda _e, items=ack_items, col=pal["wait_bg_hover"]: [c.itemconfig(it, fill=col) for it in items])
            c.tag_bind("ack_btn", "<Leave>", lambda _e, items=ack_items, col=pal["wait_bg"]: [c.itemconfig(it, fill=col) for it in items])
            right_edge = ax1 - 8

        age_txt = self._format_age(float(s.get("updated_at", 0.0)), server_time)
        age_id = c.create_text(right_edge, 20, text=age_txt, fill=pal["dim"], font=_ui_font(8), anchor="e")
        self._age_items[sid] = (c, age_id)

        # Row 2: Clean Summary (2-line wrap)
        c.create_text(
            34,
            37,
            text=prog_txt,
            fill=pal["text_sec"] if st != "idle" else pal["muted"],
            font=_ui_font(8),
            anchor="nw",
            width=card_w - 48,
        )

        # Optional Row 3: Inline NEXT Note
        meta_y = 37 + summary_h + 12
        if show_note:
            ny = 37 + summary_h + 2
            _draw_rounded_box(c, 34, ny, card_w - 14, ny + 24, 7, pal["input_bg"])
            c.create_text(44, ny + 12, text="NEXT", fill=pal["accent_fg"], font=_ui_font(7, "bold"), anchor="w")
            if sid in self._open_notes:
                var = tk.StringVar(value=note_val)
                entry = tk.Entry(
                    c,
                    textvariable=var,
                    bg=pal["input_bg"],
                    fg=pal["text"],
                    insertbackground=pal["text"],
                    relief="flat",
                    bd=0,
                    font=_ui_font(8),
                )
                self._note_widgets.add(entry)
                c.create_window(76, ny + 12, window=entry, anchor="w", width=card_w - 100, height=18)
                entry.bind("<Return>", lambda _e, i=sid, v=var: self._save_note(i, v.get()))
                entry.bind("<FocusOut>", lambda _e, i=sid, v=var: self._save_note(i, v.get()))
                entry.focus_set()
            else:
                disp_note = note_val if len(note_val) <= 48 else note_val[:46] + ".."
                c.create_text(76, ny + 12, text=disp_note, fill=pal["text"], font=_ui_font(8), anchor="w")
                hitboxes.append((34, ny, card_w - 14, ny + 24, lambda i=sid: self._open_note_editor(i)))
            meta_y = ny + 38

        # Bottom Meta Pills (left) & Compact Actions (right)
        mx = 34
        src_name = SOURCE_LABELS.get(str(s.get("source", "")), str(s.get("source", "")))
        src_w = max(36, len(src_name) * 6 + 14)
        _draw_rounded_box(c, mx, meta_y - 9, mx + src_w, meta_y + 9, 9, pal["control"])
        c.create_text(mx + src_w / 2, meta_y, text=src_name, fill=pal["muted"], font=_ui_font(7, "bold"))
        mx += src_w + 6

        if s.get("overdue"):
            ov_txt = f"{stale_min}m+"
            ov_w = max(34, len(ov_txt) * 6 + 12)
            _draw_rounded_box(c, mx, meta_y - 9, mx + ov_w, meta_y + 9, 9, pal["wait_bg"])
            c.create_text(mx + ov_w / 2, meta_y, text=ov_txt, fill=pal["wait_fg"], font=_ui_font(7, "bold"))
            mx += ov_w + 6

        if s.get("pinned"):
            _draw_rounded_box(c, mx, meta_y - 9, mx + 36, meta_y + 9, 9, pal["accent_bg"])
            c.create_text(mx + 18, meta_y, text="Pinned", fill=pal["accent_fg"], font=_ui_font(7, "bold"))
            mx += 42

        meta = s.get("meta") or {}
        if meta.get("cost_usd") is not None:
            cost_txt = f"${float(meta['cost_usd']):.2f}"
            cw = max(36, len(cost_txt) * 6 + 12)
            _draw_rounded_box(c, mx, meta_y - 9, mx + cw, meta_y + 9, 9, pal["control"])
            c.create_text(mx + cw / 2, meta_y, text=cost_txt, fill=pal["muted"], font=_ui_font(7))

        # Subtle right-aligned action links
        actions: list[tuple[str, Any]] = [
            ("Show" if s.get("hidden") else "Hide", lambda i=sid: self._toggle_hide(i)),
        ]
        if s.get("workspace_path"):
            actions.append(("Open", lambda wp=str(s["workspace_path"]): _open_folder(wp)))
        actions.append(("Copy", lambda i=sid, t=str(s["title"]): self._copy_handoff(i, t)))
        actions.append(("Note", lambda i=sid: self._open_note_editor(i)))
        actions.append(("Unpin" if s.get("pinned") else "Pin", lambda i=sid: self._toggle_pin(i)))

        ax = card_w - 14
        for idx, (alabel, acb) in enumerate(actions):
            aw = len(alabel) * 6 + 10
            ax1 = ax - aw
            tag = f"act_{idx}"
            txt_id = c.create_text((ax1 + ax) / 2, meta_y, text=alabel, fill=pal["dim"], font=_ui_font(8), tags=(tag,))
            hitboxes.append((ax1, meta_y - 10, ax, meta_y + 10, acb))
            c.tag_bind(tag, "<Enter>", lambda _e, tid=txt_id: c.itemconfig(tid, fill=self._pal()["text"]))
            c.tag_bind(tag, "<Leave>", lambda _e, tid=txt_id: c.itemconfig(tid, fill=self._pal()["dim"]))
            ax = ax1 - 4

        def _on_card_click(ev: tk.Event[Any]) -> None:
            for hx1, hy1, hx2, hy2, hcb in hitboxes:
                if hx1 <= ev.x <= hx2 and hy1 <= ev.y <= hy2:
                    hcb()
                    return

        def _on_card_motion(ev: tk.Event[Any]) -> None:
            over = any(hx1 <= ev.x <= hx2 and hy1 <= ev.y <= hy2 for hx1, hy1, hx2, hy2, _ in hitboxes)
            c.config(cursor="hand2" if over else "")

        c.bind("<Button-1>", _on_card_click)
        c.bind("<Motion>", _on_card_motion)
        c.bind("<Button-3>", self._show_menu)
        return c

    def _render_cards(self, snap: dict[str, Any]) -> None:
        try:
            focus_w = self.root.focus_get()
            if focus_w is not None and focus_w in self._note_widgets:
                return
        except Exception:
            pass

        all_filtered = self._filtered_sessions(snap.get("sessions", []))
        cap = len(all_filtered) if self._show_all_cards else self.MAX_CARDS_DEFAULT
        sessions = all_filtered[:cap]
        hidden_overflow = max(0, len(all_filtered) - len(sessions))
        server_time = float(snap.get("server_time", 0.0))
        stale_min = int(snap.get("settings", {}).get("stale_minutes", 15))

        sig = (
            self.theme,
            self.status_filter,
            self.source_filter,
            self.show_hidden,
            self._show_all_cards,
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
            hidden_overflow,
        )
        if sig == self._last_cards_sig:
            for s in sessions:
                pair = self._age_items.get(s["id"])
                if pair is not None:
                    canvas_ref, item_id = pair
                    new_age = self._format_age(float(s.get("updated_at", 0.0)), server_time)
                    if canvas_ref.itemcget(item_id, "text") != new_age:
                        canvas_ref.itemconfig(item_id, text=new_age)
            return
        self._last_cards_sig = sig

        self._note_widgets.clear()
        self._age_items.clear()
        for child in self.cards_frame.winfo_children():
            child.destroy()

        pal = self._pal()
        if not sessions:
            tk.Label(
                self.cards_frame,
                text="All clear. No matching active contexts.",
                fg=pal["muted"],
                bg=pal["panel"],
                font=_ui_font(9),
                pady=44,
            ).pack(fill="x")
            return

        for s in sessions:
            card = self._build_rounded_card(s, server_time, stale_min)
            card.pack(pady=(0, 8))

        if hidden_overflow > 0:
            more = tk.Canvas(self.cards_frame, width=180, height=30, bg=pal["panel"], highlightthickness=0, cursor="hand2")
            _draw_rounded_box(more, 10, 2, 170, 28, 13, pal["control"])
            more.create_text(90, 15, text=f"Show {hidden_overflow} more", fill=pal["text_sec"], font=_ui_font(8, "bold"))
            more.bind("<Button-1>", lambda _e: self._expand_card_cap())
            more.pack(pady=(2, 8))

    def _expand_card_cap(self) -> None:
        self._show_all_cards = True
        self._last_cards_sig = None
        self._refresh(schedule_next=False, force=True)

    def _refresh(self, schedule_next: bool = True, force: bool = False) -> None:
        ver = self.engine.get_snapshot_version()
        minute_bucket = int(self.engine.get_snapshot(copy_data=False).get("server_time", 0.0) // 60)

        # Ultra-fast path: nothing changed since last 1s tick -> skip all UI work (<0.01ms)
        if not force and ver == self._last_snapshot_version and minute_bucket == self._last_minute_bucket:
            if schedule_next:
                self._refresh_job = self.root.after(1000, self._refresh)
            return

        self._last_snapshot_version = ver
        self._last_minute_bucket = minute_bucket
        snap = self.engine.get_snapshot(copy_data=False)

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
