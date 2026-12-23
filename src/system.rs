//! What receiving needs from this PC: UxPlay, the network, Avahi (Windows: Bonjour) and a decoder.

use std::net::{Ipv4Addr, UdpSocket};
#[cfg(unix)]
use std::path::Path;
use std::process::Stdio;

use crate::uxplay;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Checks {
    /// UxPlay's version; "" if it is there but doesn't say.
    pub uxplay: Option<String>,
    /// Avahi runs, or on Windows: Bonjour is there.
    pub avahi: bool,
    /// `None`: can't tell (GStreamer's tools aren't installed).
    pub video: Option<bool>,
    pub sound: Option<bool>,
    /// "Wi-Fi" or "LAN", and the address.
    pub link: Option<(String, Ipv4Addr)>,
    /// Whether the Install button can work here (Debian, Ubuntu, Fedora and relatives).
    pub can_install: bool,
    /// UxPlay knows `-rc` (older versions don't).
    pub knows_rc: bool,
}

pub fn check() -> Checks {
    let program = uxplay::find();
    Checks {
        knows_rc: program.as_ref().is_some_and(|p| uxplay::knows(p, "-rc")),
        uxplay: program.map(|p| uxplay::version(&p).unwrap_or_default()),
        avahi: can_be_found(),
        video: has_element("avdec_h264"),
        sound: has_element("avdec_aac"),
        link: link(),
        can_install: can_install(),
    }
}

#[cfg(windows)]
use crate::windows::{can_install, has_bonjour as can_be_found};
/// Installs what is missing; only called after a yes.
#[cfg(windows)]
pub use crate::windows::install as install_uxplay;

#[cfg(unix)]
fn can_be_found() -> bool {
    uxplay::host("test").args(["-S", "/run/avahi-daemon/socket"]).status().is_ok_and(|s| s.success())
}

#[cfg(unix)]
fn can_install() -> bool {
    installer().is_some() && uxplay::on_path("pkexec").is_some()
}

/// Whether everything is there that the Install button would bring.
pub fn installed() -> bool {
    uxplay::find().is_some() && (cfg!(unix) || can_be_found())
}

fn has_element(name: &str) -> Option<bool> {
    let tool = uxplay::on_path("gst-inspect-1.0")?;
    let status = uxplay::host(tool).args(["--exists", name]).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status();
    Some(status.ok()?.success())
}

/// The connection that carries the default route.
fn link() -> Option<(String, Ipv4Addr)> {
    #[cfg(windows)]
    let kind = crate::windows::link_kind();
    #[cfg(unix)]
    let kind = {
        let routes = std::fs::read_to_string("/proc/net/route").ok()?;
        let interface = default_interface(&routes)?;
        if Path::new("/sys/class/net").join(&interface).join("wireless").exists() { "Wi-Fi" } else { "LAN" }
    };
    // Connecting a UDP socket sends nothing; it only picks the local address.
    let socket = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0)).ok()?;
    socket.connect((Ipv4Addr::new(192, 0, 2, 1), 9)).ok()?;
    match socket.local_addr().ok()?.ip() {
        std::net::IpAddr::V4(ip) => Some((kind.into(), ip)),
        _ => None,
    }
}

/// The interface of the default route with the lowest metric.
#[cfg(unix)]
fn default_interface(routes: &str) -> Option<String> {
    routes
        .lines()
        .skip(1)
        .filter_map(|line| {
            let f: Vec<&str> = line.split_whitespace().collect();
            (f.get(1) == Some(&"00000000") && f.get(7) == Some(&"00000000"))
                .then(|| (f[6].parse::<u32>().unwrap_or(u32::MAX), f[0].to_owned()))
        })
        .min()
        .map(|(_, name)| name)
}

/// The distribution's own installer, with the packages that have UxPlay and the decoders.
/// Only distributions that offer UxPlay themselves (Arch and openSUSE don't).
#[cfg(unix)]
const INSTALLERS: [&[&str]; 2] = [
    &["apt-get", "install", "-y", "uxplay", "gstreamer1.0-libav", "gstreamer1.0-plugins-bad"],
    &["dnf", "install", "-y", "uxplay", "gstreamer1-plugin-libav", "gstreamer1-plugins-bad-free"],
];

#[cfg(unix)]
fn installer() -> Option<&'static [&'static str]> {
    // Read-only systems (Silverblue, Bazzite, ...) have dnf, but it can't install there.
    if uxplay::on_path("rpm-ostree").is_some() {
        return None;
    }
    INSTALLERS.into_iter().find(|i| uxplay::on_path(i[0]).is_some())
}

/// Installs UxPlay from the distribution; the system asks for the password.
#[cfg(unix)]
pub fn install_uxplay() -> Result<(), String> {
    let command = installer().ok_or("no installer found")?;
    let out = uxplay::host("pkexec")
        .args(command)
        .stdin(Stdio::null())
        .output()
        .map_err(|e| e.to_string())?;
    match out.status.code() {
        Some(0) => Ok(()),
        Some(126 | 127) => Err("no permission was given".into()),
        _ => {
            let text = String::from_utf8_lossy(&out.stderr).into_owned();
            Err(text.lines().rev().find(|l| !l.trim().is_empty()).unwrap_or("the installer failed").to_owned())
        }
    }
}

#[cfg(all(test, unix))]
mod tests {
    #[test]
    fn picks_the_preferred_default_route() {
        let routes = "Iface Destination Gateway Flags RefCnt Use Metric Mask MTU Window IRTT\n\
            wlan0 00000000 0102A8C0 0003 0 0 600 00000000 0 0 0\n\
            eth0 00000000 0102A8C0 0003 0 0 100 00000000 0 0 0\n\
            eth0 0002A8C0 00000000 0001 0 0 100 00FFFFFF 0 0 0";
        assert_eq!(super::default_interface(routes).as_deref(), Some("eth0"));
    }
}
