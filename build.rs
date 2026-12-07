//! Embed Windows application icon and version metadata into ContextSwitch.exe.
//! Handles workspace paths containing spaces safely under both MinGW windres and MSVC.

fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }

    println!("cargo:rerun-if-changed=packaging/assets/context-switch.ico");
    println!("cargo:rerun-if-env-changed=WINDRES");

    let manifest_dir = std::path::PathBuf::from(
        std::env::var_os("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR missing"),
    );
    let ico_src = manifest_dir.join("packaging").join("assets").join("context-switch.ico");
    if !ico_src.is_file() {
        panic!("Missing Windows icon asset at {}", ico_src.display());
    }

    let out_dir = std::path::PathBuf::from(
        std::env::var_os("OUT_DIR").expect("OUT_DIR missing"),
    );
    let ico_out = out_dir.join("app_icon.ico");
    std::fs::copy(&ico_src, &ico_out).expect("Failed to copy app_icon.ico to OUT_DIR");

    let target_env = std::env::var("CARGO_CFG_TARGET_ENV").unwrap_or_default();
    if target_env == "gnu" {
        compile_gnu_resource(&out_dir);
    } else {
        let mut res = winresource::WindowsResource::new();
        res.set_icon(ico_out.to_str().expect("Non-UTF8 OUT_DIR icon path"));
        res.set("ProductName", "ContextSwitch");
        res.set("FileDescription", "ContextSwitch");
        res.set("CompanyName", "huh7i5");
        res.set("InternalName", "ContextSwitch");
        res.set("OriginalFilename", "ContextSwitch.exe");
        res.compile().expect("Failed to compile Windows resources with winresource");
    }
}

fn find_windres() -> Option<(String, bool)> {
    let arch = std::env::var("CARGO_CFG_TARGET_ARCH").unwrap_or_default();
    let mut candidates = Vec::new();
    if let Ok(explicit) = std::env::var("WINDRES") {
        let trimmed = explicit.trim().to_string();
        if !trimmed.is_empty() {
            candidates.push(trimmed);
        }
    }
    if arch == "x86_64" {
        candidates.push("x86_64-w64-mingw32-windres".to_string());
    } else if arch == "x86" {
        candidates.push("i686-w64-mingw32-windres".to_string());
    }
    candidates.push("windres".to_string());
    candidates.push("llvm-windres".to_string());

    for cand in candidates {
        if let Ok(out) = std::process::Command::new(&cand).arg("--version").output() {
            if out.status.success() {
                let txt = String::from_utf8_lossy(&out.stdout);
                let is_gnu = txt.contains("GNU windres");
                return Some((cand, is_gnu));
            }
        }
    }
    None
}

fn compile_gnu_resource(out_dir: &std::path::Path) {
    let major = std::env::var("CARGO_PKG_VERSION_MAJOR").unwrap_or_else(|_| "0".to_string());
    let minor = std::env::var("CARGO_PKG_VERSION_MINOR").unwrap_or_else(|_| "0".to_string());
    let patch = std::env::var("CARGO_PKG_VERSION_PATCH").unwrap_or_else(|_| "0".to_string());
    let ver = std::env::var("CARGO_PKG_VERSION").unwrap_or_else(|_| "0.0.0".to_string());

    // Keep RC resource filenames strictly relative inside OUT_DIR so GNU windres / cc1 never
    // splits spaces inside CARGO_MANIFEST_DIR (e.g. "D:\Context Switch").
    let rc_content = format!(
        "#pragma code_page(65001)\n\
1 VERSIONINFO\n\
FILEVERSION {major}, {minor}, {patch}, 0\n\
PRODUCTVERSION {major}, {minor}, {patch}, 0\n\
FILEOS 0x40004\n\
FILETYPE 0x1\n\
FILESUBTYPE 0x0\n\
FILEFLAGSMASK 0x3f\n\
FILEFLAGS 0x0\n\
{{\n\
BLOCK \"StringFileInfo\"\n\
{{\n\
BLOCK \"040904b0\"\n\
{{\n\
VALUE \"CompanyName\", \"huh7i5\"\n\
VALUE \"FileDescription\", \"ContextSwitch\"\n\
VALUE \"FileVersion\", \"{ver}\"\n\
VALUE \"InternalName\", \"ContextSwitch\"\n\
VALUE \"OriginalFilename\", \"ContextSwitch.exe\"\n\
VALUE \"ProductName\", \"ContextSwitch\"\n\
VALUE \"ProductVersion\", \"{ver}\"\n\
}}\n\
}}\n\
BLOCK \"VarFileInfo\" {{\n\
VALUE \"Translation\", 0x0409, 0x04b0\n\
}}\n\
}}\n\
1 ICON \"app_icon.ico\"\n"
    );

    let rc_path = out_dir.join("app_res.rc");
    std::fs::write(&rc_path, rc_content).expect("Failed to write app_res.rc");

    let (windres, is_gnu) = find_windres()
        .expect("GNU target requires windres.exe (or WINDRES env) in PATH to embed ContextSwitch.exe icon");

    let mut cmd = std::process::Command::new(&windres);
    cmd.current_dir(out_dir);
    if is_gnu {
        cmd.arg("--use-temp-file");
    }
    match std::env::var("CARGO_CFG_TARGET_ARCH").as_deref() {
        Ok("x86_64") => {
            cmd.args(["--target", "pe-x86-64"]);
        }
        Ok("x86") => {
            cmd.args(["--target", "pe-i386"]);
        }
        _ => {}
    }
    cmd.args(["-i", "app_res.rc", "-o", "app_res.o", "--output-format=coff"]);

    let output = cmd.output().expect("Failed to invoke windres");
    if !output.status.success() {
        panic!(
            "windres failed compiling app_res.rc (status {:?}): stdout={} stderr={}",
            output.status.code(),
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
    }

    let obj_path = out_dir.join("app_res.o");
    println!("cargo:rustc-link-arg-bin=ContextSwitch={}", obj_path.display());
}
