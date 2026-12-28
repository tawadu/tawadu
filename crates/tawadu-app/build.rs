//! Build script: compiles the Slint interface into Rust, and embeds the
//! brand icon into the Windows executable (taskbar + shortcut icon).

fn main() {
    slint_build::compile("../../ui/main.slint").expect("failed to compile ui/main.slint");

    // Windows: embed the Tawadu niche mark so the taskbar, shortcut and
    // file association use the brand icon instead of the default exe icon.
    // The ICO is generated from the brand mark (assets/icons/build_ico.py).
    #[cfg(target_os = "windows")]
    {
        let mut res = winres::WindowsResource::new();
        res.set_icon("../../assets/icons/tawadu.ico");
        if let Err(error) = res.compile() {
            eprintln!(
                "warning: could not embed the brand icon ({error}); the exe keeps its default icon"
            );
        }
    }
}
