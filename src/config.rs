//! Settings, kept in `~/.config/lumaport/lumaport.toml` (Windows: `%LOCALAPPDATA%\LumaPort`,
//! or inside the app's own folder in the PortableApps.com version).

use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Resolution {
    #[serde(rename = "720p")]
    Hd,
    #[serde(rename = "1080p")]
    FullHd,
    #[serde(rename = "4k")]
    Uhd,
}

/// Which program part draws the picture's window.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Output {
    /// X11 video, on Windows Direct3D 11; switching to full screen works with it.
    Standard,
    /// OpenGL, on Windows Direct3D 12.
    OpenGl,
    /// GStreamer chooses.
    Automatic,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TextSize {
    Small,
    Medium,
    Large,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub name: String,
    pub sound: bool,
    pub pin: bool,
    pub fixed_ports: bool,
    pub resolution: Resolution,
    pub fps: u32,
    pub picture_fullscreen: bool,
    pub in_step: bool,
    pub software_decoding: bool,
    pub output: Output,
    pub text_size: TextSize,
    pub details_open: bool,
    pub window_fullscreen: bool,
}

impl Default for Config {
    fn default() -> Self {
        let host = gethostname::gethostname().to_string_lossy().into_owned();
        Self {
            name: clean_name(&format!("{host} LumaPort")).unwrap_or_else(|| "LumaPort".into()),
            sound: true,
            pin: false,
            fixed_ports: false,
            resolution: Resolution::FullHd,
            fps: 60,
            picture_fullscreen: false,
            in_step: true,
            software_decoding: false,
            output: Output::Standard,
            text_size: TextSize::Medium,
            details_open: false,
            window_fullscreen: false,
        }
    }
}

impl Config {
    /// Whether UxPlay has to start again for the change from `old`.
    pub fn needs_restart(&self, old: &Config) -> bool {
        let receiving = |c: &Config| Config {
            text_size: TextSize::Medium,
            details_open: false,
            window_fullscreen: false,
            ..c.clone()
        };
        receiving(self) != receiving(old)
    }

    pub fn load(path: &Path) -> Config {
        let mut cfg: Config = match std::fs::read_to_string(path) {
            Ok(text) => toml::from_str(&text).unwrap_or_else(|e| {
                eprintln!("{}: {e}; using the default settings", path.display());
                Config::default()
            }),
            Err(_) => Config::default(),
        };
        // The app was called LumaBeam until 2026-12-24.
        if let Some(host) = cfg.name.strip_suffix("LumaBeam") {
            cfg.name = format!("{host}LumaPort");
        }
        cfg.name = clean_name(&cfg.name).unwrap_or_else(|| Config::default().name);
        cfg
    }

    pub fn save(&self, path: &Path) -> Result<()> {
        std::fs::write(path, toml::to_string_pretty(self)?).with_context(|| path.display().to_string())
    }
}

/// Settings from when the app was called LumaBeam move along.
fn take_over(old: &Path, new: &Path) {
    if old.is_dir() && !new.exists() && std::fs::rename(old, new).is_ok() {
        let _ = std::fs::rename(new.join("lumabeam.toml"), new.join("lumaport.toml"));
    }
}

/// LumaPort's own folder, created if needed.
pub fn dir() -> Result<PathBuf> {
    let dir = place()?;
    take_over(&dir.with_file_name(if cfg!(windows) { "LumaBeam" } else { "lumabeam" }), &dir);
    std::fs::create_dir_all(&dir).with_context(|| dir.display().to_string())?;
    Ok(dir)
}

/// The `LumaPortPortable` folder, if this is the PortableApps.com version: nothing is kept outside it.
pub fn portable() -> Option<PathBuf> {
    portable_root(&std::env::current_exe().ok()?)
}

/// `<root>/App/LumaPort/lumaport.exe` with `<root>/App/AppInfo/appinfo.ini` gives `<root>`.
fn portable_root(exe: &Path) -> Option<PathBuf> {
    let app = exe.parent()?.parent()?;
    (app.file_name()? == "App" && app.join("AppInfo").join("appinfo.ini").is_file()).then(|| app.parent().map(Path::to_owned))?
}

#[cfg(windows)]
fn place() -> Result<PathBuf> {
    if let Some(root) = portable() {
        return Ok(root.join("Data").join("settings"));
    }
    Ok(PathBuf::from(std::env::var_os("LOCALAPPDATA").context("LOCALAPPDATA is not set")?).join("LumaPort"))
}

#[cfg(unix)]
fn place() -> Result<PathBuf> {
    let base = match std::env::var_os("XDG_CONFIG_HOME") {
        Some(d) => PathBuf::from(d),
        None => PathBuf::from(std::env::var_os("HOME").context("HOME is not set")?).join(".config"),
    };
    Ok(base.join("lumaport"))
}

/// A name that can be announced: no control characters, no leading "-" (UxPlay would take it for
/// an option), and short enough for the network name, which holds 63 bytes including UxPlay's
/// "AABBCCDDEEFF@" in front. `None` if nothing is left.
pub fn clean_name(name: &str) -> Option<String> {
    let text: String = name.chars().filter(|c| !c.is_control()).collect();
    let text = text.trim().trim_start_matches('-').trim_start();
    let mut end = text.len().min(50);
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    let text = text[..end].trim_end();
    (!text.is_empty()).then(|| text.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lumabeams_settings_move_along() {
        let base = std::env::temp_dir().join(format!("lumaport-move-{}", std::process::id()));
        let (old, new) = (base.join("lumabeam"), base.join("lumaport"));
        std::fs::create_dir_all(&old).unwrap();
        std::fs::write(old.join("lumabeam.toml"), "name = \"Kitchen LumaBeam\"\nsound = false\n").unwrap();
        take_over(&old, &new);
        let cfg = Config::load(&new.join("lumaport.toml"));
        let gone = !old.exists();
        std::fs::remove_dir_all(&base).unwrap();
        assert!(gone);
        assert_eq!(cfg.name, "Kitchen LumaPort");
        assert!(!cfg.sound);
    }

    #[test]
    fn only_the_portable_folder_counts_as_portable() {
        let root = std::env::temp_dir().join(format!("lumaport-portable-{}", std::process::id()));
        let exe = root.join("App").join("LumaPort").join("lumaport.exe");
        std::fs::create_dir_all(root.join("App").join("AppInfo")).unwrap();
        let without = portable_root(&exe);
        std::fs::write(root.join("App").join("AppInfo").join("appinfo.ini"), "").unwrap();
        let with = portable_root(&exe);
        std::fs::remove_dir_all(&root).unwrap();
        assert_eq!(without, None);
        assert_eq!(with, Some(root));
        assert_eq!(portable_root(Path::new("lumaport.exe")), None);
    }

    #[test]
    fn names_are_safe_to_announce() {
        assert_eq!(clean_name("  -nh Den\n").as_deref(), Some("nh Den"));
        assert_eq!(clean_name(" -- "), None);
        let long = clean_name(&"ü".repeat(60)).unwrap();
        assert_eq!(long.len(), 50);
    }

    #[test]
    fn settings_survive_a_round_trip() {
        let cfg = Config { resolution: Resolution::Uhd, pin: true, ..Config::default() };
        let back: Config = toml::from_str(&toml::to_string_pretty(&cfg).unwrap()).unwrap();
        assert_eq!(cfg, back);
        // Missing settings take their defaults.
        assert!(toml::from_str::<Config>("name = \"Den\"").unwrap().sound);
    }

    #[test]
    fn only_receiving_settings_restart() {
        let old = Config::default();
        assert!(!Config { text_size: TextSize::Large, ..old.clone() }.needs_restart(&old));
        assert!(Config { fps: 30, ..old.clone() }.needs_restart(&old));
    }
}
