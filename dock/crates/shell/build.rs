// Lưu Ly Desktop 3.6.4 · modified 2027-01-01. See LUULY.md.
// Lưu Ly Desktop 3.6.3 · modified 2027-01-01. See LUULY.md.
// Lưu Ly Desktop 3.6.3 · modified 2026-12-31. See LUULY.md.
// Lưu Ly Desktop 3.6.1 · modified 2026-12-31. See LUULY.md.
// Lưu Ly Desktop 3.6.0 · modified 2026-12-31. See LUULY.md.
// Lưu Ly Desktop 3.5.0 · modified 2026-12-30. See LUULY.md.
// Lưu Ly Desktop 3.4.3 · modified 2026-12-30. See LUULY.md.
// Lưu Ly Desktop 3.4.2 · modified 2026-12-30. See LUULY.md.
// Lưu Ly Desktop 3.4.1 · modified 2026-12-30. See LUULY.md.
// Lưu Ly Desktop 3.4 · modified 2026-12-30. See LUULY.md.
// Lưu Ly Desktop 3.3 · modified 2026-12-29. See LUULY.md.
// Modified by the Luu Ly Desktop project on 2026-12-29. See LUULY.md.
//! Gives the program its icon, its manifest and what Explorer says about it.
fn main() {
    println!("cargo:rerun-if-changed=res");
    let mut r = winresource::WindowsResource::new();
    r.set_icon("res/smooth.ico")
        .set_manifest_file("res/smooth.manifest")
        .set("ProductName", "Luu Ly Dock 3.6.4 / Smooth")
        .set("FileDescription", "Luu Ly Dock - modified Smooth 0.6.0")
        .set("CompanyName", "Smooth contributors")
        .set("OriginalFilename", "smooth.exe")
        .set("InternalName", "smooth")
        .set("LegalCopyright", "Smooth contributors, GPL-3.0");
    if let Err(e) = r.compile() {
        // The program works without it, for those who build without the resource compiler.
        println!("cargo:warning=no icon: {e}");
    }
}
