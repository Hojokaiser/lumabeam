//! LumaCast, the sister app for Android, Windows and Linux devices.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

const PAGE: &str = "https://github.com/Hojokaiser/lumacast/releases/latest";

/// Opens LumaCast: the installed Flatpak, or an AppImage beside this one. Without either, its
/// download page. Takes a moment, so not for the UI thread.
#[cfg(unix)]
pub fn open() {
    let there = host("flatpak").args(["info", "io.github.lumacast.Lumacast"]).stdout(Stdio::null()).stderr(Stdio::null()).status();
    let mut cmd = if there.is_ok_and(|s| s.success()) {
        let mut cmd = host("flatpak");
        cmd.args(["run", "io.github.lumacast.Lumacast"]);
        cmd
    } else if let Some(file) = std::env::var_os("APPIMAGE").and_then(|me| beside(Path::new(&me), ".AppImage")) {
        host(file)
    } else {
        let mut cmd = host("xdg-open");
        cmd.arg(PAGE);
        cmd
    };
    // Waiting for it keeps no zombie; it goes on when this app closes.
    if let Err(e) = cmd.stdin(Stdio::null()).status() {
        eprintln!("couldn't open LumaCast: {e}");
    }
}

/// A program of the PC itself, outside the Flatpak's sandbox and without the AppImage's settings.
#[cfg(unix)]
fn host(program: impl AsRef<std::ffi::OsStr>) -> Command {
    let mut cmd = if std::env::var_os("FLATPAK_ID").is_some() {
        let mut cmd = Command::new("flatpak-spawn");
        cmd.arg("--host").arg(program);
        cmd
    } else {
        Command::new(program)
    };
    for name in ["APPDIR", "APPIMAGE", "ARGV0", "SLINT_BACKEND", "XKB_CONFIG_ROOT", "XLOCALEDIR", "FONTCONFIG_FILE", "GIO_USE_VFS", "GIO_MODULE_DIR"] {
        cmd.env_remove(name);
    }
    cmd
}

/// Opens the installed LumaCast, or the portable one in the same folder. Without either, its download page.
#[cfg(windows)]
pub fn open() {
    let installed = std::env::var_os("LOCALAPPDATA").map(|dir| Path::new(&dir).join(r"Programs\LumaCast\lumacast.exe"));
    let file = installed
        .filter(|exe| exe.is_file())
        .or_else(|| std::env::current_exe().ok().and_then(|me| beside(&me, ".exe")));
    let result = match file {
        Some(file) => Command::new(file).stdin(Stdio::null()).spawn(),
        None => {
            let root = std::env::var_os("SystemRoot").unwrap_or_else(|| r"C:\Windows".into());
            Command::new(Path::new(&root).join("explorer.exe")).arg(PAGE).spawn()
        }
    };
    if let Err(e) = result {
        eprintln!("couldn't open LumaCast: {e}");
    }
}

/// The newest "lumacast-<version>...<ending>" in the folder of `me`, but never its installer.
fn beside(me: &Path, ending: &str) -> Option<PathBuf> {
    let names = std::fs::read_dir(me.parent()?).ok()?.filter_map(|e| e.ok()?.file_name().into_string().ok());
    let newest = names.filter(|n| n.starts_with("lumacast-") && n.ends_with(ending) && !n.contains("setup")).max()?;
    Some(me.with_file_name(newest))
}

#[cfg(test)]
mod tests {
    #[test]
    fn finds_the_newest_one_beside_this_program() {
        let dir = std::env::temp_dir().join(format!("lumabeam-sister-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let me = dir.join("lumabeam-2.AppImage");
        assert_eq!(super::beside(&me, ".AppImage"), None);
        for name in ["lumacast-1.AppImage", "lumacast-2.AppImage", "lumacast-3-windows-portable.exe", "lumacast-3-windows-setup.exe", "lumabeam-9.AppImage"] {
            std::fs::write(dir.join(name), "").unwrap();
        }
        let found = super::beside(&me, ".AppImage");
        let windows = super::beside(&me, ".exe");
        std::fs::remove_dir_all(&dir).unwrap();
        assert_eq!(found, Some(dir.join("lumacast-2.AppImage")));
        assert_eq!(windows, Some(dir.join("lumacast-3-windows-portable.exe")));
    }
}
