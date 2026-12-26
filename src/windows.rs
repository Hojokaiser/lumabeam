//! What is different on Windows: where UxPlay comes from, and how its process is tied to ours.
//!
//! UxPlay's own project offers no Windows program. After a yes, LumaPort downloads a build of it
//! made by someone else, straight from their page, and checks that it is exactly the known file.

use std::os::windows::io::AsRawHandle;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};

use windows_sys::Win32::Foundation::{CloseHandle, HANDLE};
use windows_sys::Win32::NetworkManagement::IpHelper::{GetBestInterface, GetIfEntry2, MIB_IF_ROW2};
use windows_sys::Win32::Security::Cryptography::{BCryptGenRandom, BCryptHash, BCRYPT_SHA256_ALG_HANDLE, BCRYPT_USE_SYSTEM_PREFERRED_RNG};
use windows_sys::Win32::System::JobObjects::{
    AssignProcessToJobObject, CreateJobObjectW, JobObjectExtendedLimitInformation, SetInformationJobObject,
    JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
};

const URL: &str = "https://github.com/mbologna/uxplay-windows/releases/download/v1.0.3%2Bup1.73.7/uxplay-windows.zip";
const SHA256: &str = "4ad8d1d772687fcd0cbf0c5ebd0ee04fe7d9f09666545b185750413c440e3e55";
/// The folder it is unpacked to; a new version gets a new one. Also in packaging/windows/portable/installer.ini.
const FOLDER: &str = "uxplay-1.73.7";

const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// The license texts travel inside the .exe; Info names the file they are written to.
pub fn write_licenses(dir: &Path) -> std::io::Result<()> {
    let text = concat!(
        "LumaPort is free software under the GNU GPL, version 3 or later. No warranty.\n",
        "Its source code: https://github.com/Hojokaiser/lumaport\n\n",
        include_str!("../LICENSE"),
        "\n\n==============================================================================\n\n",
        include_str!("../packaging/windows/THIRD-PARTY.txt"),
        "\n\n==============================================================================\nThe Inter font\n\n",
        include_str!("../ui/fonts/LICENSE-Inter.txt"),
    );
    let file = dir.join("licenses.txt");
    if std::fs::metadata(&file).is_ok_and(|m| m.len() == text.len() as u64) {
        return Ok(());
    }
    std::fs::write(file, text)
}

/// A program that doesn't open a console window.
pub fn command(program: impl AsRef<std::ffi::OsStr>) -> Command {
    let mut cmd = Command::new(program);
    cmd.creation_flags(CREATE_NO_WINDOW);
    cmd
}

/// A program that comes with Windows, by its full path so no other one can take its place.
fn system32(name: &str) -> PathBuf {
    let root = std::env::var_os("SystemRoot").unwrap_or_else(|| r"C:\Windows".into());
    Path::new(&root).join("System32").join(name)
}

/// Where UxPlay's folder goes: LumaPort's own, or beside the program in the PortableApps.com
/// version, whose rules keep programs out of its Data folder.
fn programs() -> anyhow::Result<PathBuf> {
    match crate::config::portable() {
        Some(root) => Ok(root.join("App").join("LumaPort")),
        None => crate::config::dir(),
    }
}

pub fn uxplay(program: &str) -> Option<PathBuf> {
    let path = programs().ok()?.join(FOLDER).join("bin").join(format!("{program}.exe"));
    path.is_file().then_some(path)
}

/// Bonjour, Apple's service that lets devices find this PC. UxPlay needs it.
pub fn has_bonjour() -> bool {
    system32("dnssd.dll").is_file()
}

pub fn can_install() -> bool {
    cfg!(target_arch = "x86_64") && system32("curl.exe").is_file() && system32("tar.exe").is_file()
}

/// Downloads what is missing. Only called after a yes.
pub fn install() -> Result<(), String> {
    if uxplay("uxplay").is_none() {
        let dir = programs().map_err(|e| format!("{e:#}"))?;
        let zip = dir.join("uxplay-download.zip");
        let new = dir.join("uxplay-new");
        let done = download(&zip).and_then(|()| unpack(&zip, &new, &dir.join(FOLDER)));
        let _ = std::fs::remove_file(&zip);
        let _ = std::fs::remove_dir_all(&new);
        done?;
    }
    if !has_bonjour() {
        // Windows asks for permission itself.
        let status = command("winget")
            .args(["install", "--id", "Apple.Bonjour", "--exact", "--source", "winget"])
            .args(["--accept-package-agreements", "--accept-source-agreements", "--disable-interactivity"])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
        if !has_bonjour() {
            return Err(match status {
                Err(_) => "Windows' App Installer (winget) is missing, so Bonjour couldn't be installed".into(),
                Ok(_) => "Bonjour wasn't installed".into(),
            });
        }
    }
    Ok(())
}

fn download(zip: &Path) -> Result<(), String> {
    let status = command(system32("curl.exe"))
        .args(["--fail", "--silent", "--location", "--proto", "=https", "--proto-redir", "=https", "--retry", "2", "--connect-timeout", "20", "--output"])
        .arg(zip)
        .arg(URL)
        .stdin(Stdio::null())
        .status()
        .map_err(|e| e.to_string())?;
    if !status.success() {
        return Err("the download failed; is the PC online?".into());
    }
    let data = std::fs::read(zip).map_err(|e| e.to_string())?;
    if sha256(&data).as_deref() != Some(SHA256) {
        return Err("the downloaded file isn't the expected one, so it was deleted".into());
    }
    Ok(())
}

/// Unpacks beside the final place, so a half unpacked UxPlay is never used.
fn unpack(zip: &Path, new: &Path, to: &Path) -> Result<(), String> {
    let _ = std::fs::remove_dir_all(new);
    std::fs::create_dir_all(new).map_err(|e| e.to_string())?;
    let status = command(system32("tar.exe")).arg("-xf").arg(zip).arg("-C").arg(new).stdin(Stdio::null()).status().map_err(|e| e.to_string())?;
    if !status.success() || !new.join("bin").join("uxplay.exe").is_file() {
        return Err("the download couldn't be unpacked".into());
    }
    let _ = std::fs::remove_dir_all(to);
    std::fs::rename(new, to).map_err(|e| e.to_string())
}

fn sha256(data: &[u8]) -> Option<String> {
    let mut hash = [0u8; 32];
    // SAFETY: the pointers and lengths are those of the two slices.
    let status = unsafe {
        BCryptHash(BCRYPT_SHA256_ALG_HANDLE, std::ptr::null(), 0, data.as_ptr(), data.len().try_into().ok()?, hash.as_mut_ptr(), 32)
    };
    (status == 0).then(|| hash.iter().map(|b| format!("{b:02x}")).collect())
}

pub fn random(bytes: &mut [u8]) {
    // SAFETY: the pointer and length are those of the slice.
    let status = unsafe { BCryptGenRandom(std::ptr::null_mut(), bytes.as_mut_ptr(), bytes.len() as u32, BCRYPT_USE_SYSTEM_PREFERRED_RNG) };
    assert!(status == 0, "Windows has no random numbers");
}

/// "Wi-Fi" or "LAN": the kind of the connection that leads out.
pub fn link_kind() -> &'static str {
    let mut index = 0;
    // 192.0.2.1, an address for documentation; nothing is sent.
    let to = u32::from_ne_bytes([192, 0, 2, 1]);
    // SAFETY: a plain structure that Windows fills in; zero is valid for all its fields.
    let wireless = unsafe {
        let mut row: MIB_IF_ROW2 = std::mem::zeroed();
        GetBestInterface(to, &mut index) == 0 && {
            row.InterfaceIndex = index;
            GetIfEntry2(&mut row) == 0 && row.Type == 71 // IF_TYPE_IEEE80211
        }
    };
    if wireless { "Wi-Fi" } else { "LAN" }
}

/// Ends its program when it is dropped, or when LumaPort ends in any way.
pub struct Job(HANDLE);

impl Job {
    pub fn with(child: &Child) -> Option<Job> {
        // SAFETY: documented use; the handle is owned by `Job` from the start.
        unsafe {
            let job = Job(CreateJobObjectW(std::ptr::null(), std::ptr::null()));
            let mut info: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = std::mem::zeroed();
            info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
            let size = std::mem::size_of_val(&info) as u32;
            (!job.0.is_null()
                && SetInformationJobObject(job.0, JobObjectExtendedLimitInformation, (&raw const info).cast(), size) != 0
                && AssignProcessToJobObject(job.0, child.as_raw_handle() as HANDLE) != 0)
                .then_some(job)
        }
    }
}

impl Drop for Job {
    fn drop(&mut self) {
        if !self.0.is_null() {
            // SAFETY: our own handle, closed once.
            unsafe { CloseHandle(self.0) };
        }
    }
}
