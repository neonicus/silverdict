//! Build script: embed the SilverDict window icon into the Windows executable.

#[cfg(target_os = "windows")]
fn main() {
    let mut res = winres::WindowsResource::new();
    res.set_icon("../../icons/silverdict.ico");
    if let Err(err) = res.compile() {
        println!("cargo:warning=winres failed to embed icon: {err}");
    }
}

#[cfg(not(target_os = "windows"))]
fn main() {}
