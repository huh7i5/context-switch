# -*- mode: python ; coding: utf-8 -*-
"""PyInstaller spec for ContextSwitch Windows/macOS/Linux bundle."""

from pathlib import Path

ROOT = Path(SPECPATH).resolve().parent
ICON_ICO = ROOT / "packaging" / "assets" / "context-switch.ico"

a = Analysis(
    [str(ROOT / "packaging" / "entry.py")],
    pathex=[str(ROOT)],
    binaries=[],
    datas=[
        (str(ROOT / "context_switch" / "web"), "context_switch/web"),
        (str(ICON_ICO), "packaging/assets"),
    ],
    hiddenimports=[
        "context_switch.hud",
        "tkinter",
        "tkinter.filedialog",
        "tkinter.messagebox",
    ],
    hookspath=[],
    hooksconfig={},
    runtime_hooks=[],
    excludes=[
        "unittest",
        "doctest",
        "pydoc",
        "sqlite3",
        "xmlrpc",
        "ftplib",
        "imaplib",
        "poplib",
        "smtplib",
        "telnetlib",
        "turtle",
        "turtledemo",
        "test",
    ],
    noarchive=False,
)

pyz = PYZ(a.pure)

exe = EXE(
    pyz,
    a.scripts,
    [],
    exclude_binaries=True,
    name="ContextSwitch",
    debug=False,
    bootloader_ignore_signals=False,
    strip=False,
    upx=True,
    console=False,
    icon=str(ICON_ICO) if ICON_ICO.is_file() else None,
)

coll = COLLECT(
    exe,
    a.binaries,
    a.datas,
    strip=False,
    upx=True,
    upx_exclude=[],
    name="ContextSwitch",
)
