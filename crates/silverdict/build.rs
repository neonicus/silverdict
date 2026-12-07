//! Build script: embed the SilverDict icon and version info in the Windows exe.

#[cfg(target_os = "windows")]
fn main() {
    println!("cargo:rerun-if-changed=../../icons/silverdict.ico");

    let mut res = winres::WindowsResource::new();
    res.set_icon("../../icons/silverdict.ico");
    res.set("ProductName", "SilverDict");
    res.set("FileDescription", "SilverDict dictionary lookup program");
    res.set("LegalCopyright", "GPL-3.0-or-later");
    if let Err(err) = res.compile() {
        println!("cargo:warning=winres failed to embed resources: {err}");
        return;
    }

    // winres packs the compiled .rsrc object into `libresource.a`, and GNU ld
    // discards archive members that define no symbols. That silently drops
    // RT_ICON / RT_GROUP_ICON, leaving the exe and the tray icon blank, so the
    // object file is linked directly as well.
    if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("gnu") {
        if let Ok(out_dir) = std::env::var("OUT_DIR") {
            let obj = std::path::Path::new(&out_dir).join("resource.o");
            println!("cargo:rustc-link-arg={}", obj.display());
        }
    }
}

#[cfg(not(target_os = "windows"))]
fn main() {}
