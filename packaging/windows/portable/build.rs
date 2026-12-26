//! LumaPort's icon and version for LumaPortPortable.exe.

fn main() {
    println!("cargo:rerun-if-changed=../../../VERSION");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let version = std::fs::read_to_string("../../../VERSION").expect("VERSION is missing");
    let mut res = winresource::WindowsResource::new();
    res.set_icon("../lumaport.ico")
        .set("ProductName", "LumaPort Portable")
        .set("FileDescription", "LumaPort Portable")
        .set("FileVersion", version.trim())
        .set("ProductVersion", version.trim())
        .set("LegalCopyright", "GPL-3.0-or-later");
    res.compile().expect("Windows resources failed to compile");
}
