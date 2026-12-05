"""Build standalone Windows portable bundle and Inno Setup installer."""

from __future__ import annotations

import os
import shutil
import subprocess
import sys
import tomllib
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DIST_DIR = ROOT / "dist"
BUILD_DIR = ROOT / "packaging" / "build"
SPEC_PATH = ROOT / "packaging" / "context_switch.spec"
ISS_PATH = ROOT / "packaging" / "installer.iss"
ICON_ICO = ROOT / "packaging" / "assets" / "context-switch.ico"


def _read_version() -> str:
    data = tomllib.loads((ROOT / "pyproject.toml").read_text(encoding="utf-8"))
    return str(data["project"]["version"])


def _find_iscc() -> Path | None:
    on_path = shutil.which("iscc") or shutil.which("ISCC")
    if on_path:
        return Path(on_path)
    local_app = Path(os.environ.get("LOCALAPPDATA", ""))
    candidates = [
        Path(r"C:\Program Files (x86)\Inno Setup 6\ISCC.exe"),
        Path(r"C:\Program Files\Inno Setup 6\ISCC.exe"),
        local_app / "Programs" / "Inno Setup 6" / "ISCC.exe",
    ]
    for cand in candidates:
        if cand.is_file():
            return cand
    return None


def _run(cmd: list[str]) -> None:
    print("+", " ".join(cmd))
    subprocess.run(cmd, cwd=str(ROOT), check=True)


def main() -> int:
    version = _read_version()
    if not ICON_ICO.is_file():
        _run([sys.executable, str(ROOT / "packaging" / "generate_icon.py")])

    DIST_DIR.mkdir(parents=True, exist_ok=True)
    BUILD_DIR.mkdir(parents=True, exist_ok=True)

    # 1. Build --onedir bundle (used by Inno Setup + portable zip)
    _run([
        sys.executable,
        "-m",
        "PyInstaller",
        "--noconfirm",
        "--clean",
        "--workpath",
        str(BUILD_DIR / "onedir"),
        "--distpath",
        str(DIST_DIR),
        str(SPEC_PATH),
    ])

    bundle_dir = DIST_DIR / "ContextSwitch"
    if not (bundle_dir / "ContextSwitch.exe").is_file():
        raise FileNotFoundError(f"Expected built executable at {bundle_dir / 'ContextSwitch.exe'}")

    # 2. Package portable ZIP archive
    portable_zip = DIST_DIR / f"ContextSwitch-{version}-win64-portable.zip"
    if portable_zip.exists():
        portable_zip.unlink()
    with zipfile.ZipFile(portable_zip, "w", compression=zipfile.ZIP_DEFLATED, compresslevel=6) as zf:
        for file_path in sorted(bundle_dir.rglob("*")):
            if file_path.is_file():
                arcname = Path("ContextSwitch") / file_path.relative_to(bundle_dir)
                zf.write(file_path, arcname=str(arcname))
    print(f"Built portable archive: {portable_zip} ({portable_zip.stat().st_size} bytes)")

    # 3. Compile Inno Setup GUI installer if ISCC.exe is installed
    iscc = _find_iscc()
    if iscc is not None:
        _run([str(iscc), f"/DMyAppVersion={version}", str(ISS_PATH)])
        setup_exe = DIST_DIR / f"ContextSwitch-Setup-{version}-win64.exe"
        print(f"Built Windows installer: {setup_exe} ({setup_exe.stat().st_size} bytes)")
    else:
        print("Inno Setup (ISCC.exe) not found; skipped .exe installer compilation.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
