fn main() {
    // Half a megabyte smaller; needs glibc 2.36, and the program needs a newer one anyway.
    println!("cargo:rustc-link-arg-bins=-Wl,-z,pack-relative-relocs");
    println!("cargo:rerun-if-changed=VERSION");
    slint_build::compile("ui/app.slint").expect("Slint UI failed to compile");
}
