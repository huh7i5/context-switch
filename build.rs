//! Embed Windows application icon into the native ContextSwitch executable.

fn main() {
    #[cfg(windows)]
    {
        println!("cargo:rerun-if-changed=packaging/assets/context-switch.ico");
        if std::path::Path::new("packaging/assets/context-switch.ico").is_file() {
            let mut res = winresource::WindowsResource::new();
            res.set_icon("packaging/assets/context-switch.ico");
            let _ = res.compile();
        }
    }
}
