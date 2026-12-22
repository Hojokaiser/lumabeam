//! What receiving needs from this PC: UxPlay, the network, Avahi and a decoder.

use std::net::{Ipv4Addr, UdpSocket};
use std::path::Path;
use std::process::{Command, Stdio};

use crate::uxplay;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Checks {
    /// UxPlay's version; "" if it is there but doesn't say.
    pub uxplay: Option<String>,
    pub avahi: bool,
    /// `None`: can't tell (GStreamer's tools aren't installed).
    pub video: Option<bool>,
    pub sound: Option<bool>,
    /// "Wi-Fi" or "LAN", and the address.
    pub link: Option<(String, Ipv4Addr)>,
    /// Whether the Install button can work here (Debian, Ubuntu and relatives).
    pub can_install: bool,
}

pub fn check() -> Checks {
    Checks {
        uxplay: uxplay::find().map(|p| uxplay::version(&p).unwrap_or_default()),
        avahi: Path::new("/run/avahi-daemon/socket").exists(),
        video: has_element("avdec_h264"),
        sound: has_element("avdec_aac"),
        link: link(),
        can_install: uxplay::on_path("apt-get").is_some() && uxplay::on_path("pkexec").is_some(),
    }
}

fn has_element(name: &str) -> Option<bool> {
    let tool = uxplay::on_path("gst-inspect-1.0")?;
    let status = Command::new(tool).args(["--exists", name]).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status();
    Some(status.ok()?.success())
}

/// The connection that carries the default route.
fn link() -> Option<(String, Ipv4Addr)> {
    let routes = std::fs::read_to_string("/proc/net/route").ok()?;
    let interface = default_interface(&routes)?;
    let kind = if Path::new("/sys/class/net").join(&interface).join("wireless").exists() { "Wi-Fi" } else { "LAN" };
    // Connecting a UDP socket sends nothing; it only picks the local address.
    let socket = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0)).ok()?;
    socket.connect((Ipv4Addr::new(192, 0, 2, 1), 9)).ok()?;
    match socket.local_addr().ok()?.ip() {
        std::net::IpAddr::V4(ip) => Some((kind.into(), ip)),
        _ => None,
    }
}

/// The interface of the default route with the lowest metric.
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

/// Installs UxPlay from the distribution; the system asks for the password.
pub fn install_uxplay() -> Result<(), String> {
    let out = Command::new("pkexec")
        .args(["apt-get", "install", "-y", "uxplay", "gstreamer1.0-libav", "gstreamer1.0-plugins-bad"])
        .stdin(Stdio::null())
        .output()
        .map_err(|e| e.to_string())?;
    match out.status.code() {
        Some(0) => Ok(()),
        Some(126 | 127) => Err("no permission was given".into()),
        _ => {
            let text = String::from_utf8_lossy(&out.stderr).into_owned();
            Err(text.lines().rev().find(|l| !l.trim().is_empty()).unwrap_or("apt-get failed").to_owned())
        }
    }
}

#[cfg(test)]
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
