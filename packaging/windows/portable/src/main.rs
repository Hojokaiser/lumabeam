//! Starts App\LumaPort\lumaport.exe and stays until it closes, so the PortableApps.com menu knows
//! that LumaPort is running. LumaPort itself keeps its files inside this folder (src/config.rs).
#![windows_subsystem = "windows"]

fn main() {
    let started = std::env::current_exe().and_then(|me| {
        let program = me.with_file_name("App").join("LumaPort").join("lumaport.exe");
        std::process::Command::new(program).args(std::env::args_os().skip(1)).status()
    });
    match started {
        Ok(status) => std::process::exit(status.code().unwrap_or(1)),
        Err(e) => {
            message(&format!("LumaPort couldn't be started from App\\LumaPort: {e}"));
            std::process::exit(1);
        }
    }
}

#[cfg(windows)]
fn message(text: &str) {
    #[link(name = "user32")]
    extern "system" {
        fn MessageBoxW(window: *mut std::ffi::c_void, text: *const u16, title: *const u16, kind: u32) -> i32;
    }
    let wide = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<u16>>();
    // SAFETY: both texts end with 0 and outlive the call; 0x10 is the error icon.
    unsafe { MessageBoxW(std::ptr::null_mut(), wide(text).as_ptr(), wide("LumaPort Portable").as_ptr(), 0x10) };
}

#[cfg(not(windows))]
fn message(text: &str) {
    eprintln!("{text}");
}
