//! Build script: compiles the Slint interface into Rust and embeds the Windows icon.

fn main() {
    slint_build::compile("../../ui/main.slint").expect("failed to compile ui/main.slint");
    #[cfg(windows)]
    embed_windows_icon();
}

/// Embed the Tawadu mark as the executable icon (Windows only).
/// `winres` locates the Windows SDK's `rc.exe` and links the compiled resource
/// into the .exe so Explorer/taskbar show the Tawadu mark. No-op on other OSes.
#[cfg(windows)]
fn embed_windows_icon() {
    let mut res = winres::WindowsResource::new();
    res.set_icon("icon.ico");
    res.compile()
        .expect("failed to compile the Windows icon resource");
}
