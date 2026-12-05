"""Frozen executable entrypoint for PyInstaller (avoids relative-import issues)."""

from context_switch.__main__ import main

if __name__ == "__main__":
    raise SystemExit(main())
