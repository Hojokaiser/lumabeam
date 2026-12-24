fn main() {
    println!("cargo:rerun-if-changed=VERSION");
    match std::env::var("CARGO_CFG_TARGET_OS").as_deref() {
        // Half a megabyte smaller; needs glibc 2.36, and the program needs a newer one anyway.
        Ok("linux") => println!("cargo:rustc-link-arg-bins=-Wl,-z,pack-relative-relocs"),
        // Icon and version info in the .exe.
        Ok("windows") => {
            println!("cargo:rerun-if-changed=packaging/windows/lumaport.ico");
            let version = std::fs::read_to_string("VERSION").expect("VERSION is missing");
            let mut res = winresource::WindowsResource::new();
            res.set_icon("packaging/windows/lumaport.ico")
                .set("ProductName", "LumaPort")
                .set("FileDescription", "LumaPort")
                .set("FileVersion", version.trim())
                .set("ProductVersion", version.trim())
                .set("LegalCopyright", "GPL-3.0-or-later");
            res.compile().expect("Windows resources failed to compile");
        }
        _ => {}
    }
    slint_build::compile("ui/app.slint").expect("Slint UI failed to compile");
}
