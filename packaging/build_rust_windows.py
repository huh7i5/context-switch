"""Build native Rust single-binary Windows release bundle and Inno Setup installer."""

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
ISS_PATH = ROOT / "packaging" / "installer.iss"
ICON_ICO = ROOT / "packaging" / "assets" / "context-switch.ico"
TARGET_EXE = ROOT / "target" / "release" / "ContextSwitch.exe"


def _read_version() -> str:
    py_ver = str(tomllib.loads((ROOT / "pyproject.toml").read_text(encoding="utf-8"))["project"]["version"])
    cargo_ver = str(tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))["package"]["version"])
    if py_ver != cargo_ver:
        raise RuntimeError(f"Version mismatch: pyproject.toml={py_ver} != Cargo.toml={cargo_ver}")
    return cargo_ver


def _cargo_env() -> dict[str, str]:
    env = os.environ.copy()
    cargo_home = Path(env.get("CARGO_HOME") or r"D:\DevTools\cargo")
    rustup_home = Path(env.get("RUSTUP_HOME") or r"D:\DevTools\rustup")
    if cargo_home.is_dir():
        env["CARGO_HOME"] = str(cargo_home)
        cargo_bin = cargo_home / "bin"
        if cargo_bin.is_dir():
            env["PATH"] = f"{cargo_bin};{env.get('PATH', '')}"
    if rustup_home.is_dir():
        env["RUSTUP_HOME"] = str(rustup_home)
    return env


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


def _assert_has_icon(exe_path: Path) -> None:
    if os.name != "nt":
        return
    import ctypes
    cnt = ctypes.windll.shell32.ExtractIconExW(str(exe_path), -1, None, None, 0)
    if cnt < 1:
        raise RuntimeError(f"Expected embedded icon resource in {exe_path}, found {cnt}")


def _run(cmd: list[str], env: dict[str, str] | None = None) -> None:
    print("+", " ".join(cmd))
    subprocess.run(cmd, cwd=str(ROOT), env=env, check=True)


def main() -> int:
    version = _read_version()
    if not ICON_ICO.is_file():
        _run([sys.executable, str(ROOT / "packaging" / "generate_icon.py")])

    env = _cargo_env()
    cargo = shutil.which("cargo", path=env.get("PATH"))
    if not cargo:
        raise FileNotFoundError("cargo executable not found in PATH or CARGO_HOME/bin")

    _run([cargo, "build", "--release"], env=env)
    if not TARGET_EXE.is_file():
        raise FileNotFoundError(f"Expected compiled Rust binary at {TARGET_EXE}")

    bundle_dir = DIST_DIR / "ContextSwitch"
    if bundle_dir.exists():
        shutil.rmtree(bundle_dir)
    bundle_dir.mkdir(parents=True, exist_ok=True)
    staged_exe = bundle_dir / "ContextSwitch.exe"
    shutil.copy2(TARGET_EXE, staged_exe)
    _assert_has_icon(staged_exe)
    print(f"Staged single-file release executable: {staged_exe} ({staged_exe.stat().st_size} bytes)")

    portable_zip = DIST_DIR / f"ContextSwitch-{version}-win64-portable.zip"
    if portable_zip.exists():
        portable_zip.unlink()
    with zipfile.ZipFile(portable_zip, "w", compression=zipfile.ZIP_DEFLATED, compresslevel=9) as zf:
        zf.write(staged_exe, arcname="ContextSwitch/ContextSwitch.exe")
    print(f"Built portable archive: {portable_zip} ({portable_zip.stat().st_size} bytes)")

    iscc = _find_iscc()
    if iscc is not None:
        _run([str(iscc), f"/DMyAppVersion={version}", str(ISS_PATH)], env=env)
        setup_exe = DIST_DIR / f"ContextSwitch-Setup-{version}-win64.exe"
        _assert_has_icon(setup_exe)
        print(f"Built Windows installer: {setup_exe} ({setup_exe.stat().st_size} bytes)")
    else:
        print("Inno Setup (ISCC.exe) not found; skipped .exe installer compilation.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
