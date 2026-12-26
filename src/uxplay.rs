//! Runs UxPlay in the background and follows what it reports.
//!
//! UxPlay (GPLv3) does the receiving and draws the picture in its own window. It has no
//! interface for other programs, so its log lines tell when a device connects and leaves.
//! They are the ones of UxPlay 1.73; an unknown line is ignored.

use std::collections::HashSet;
use std::io::{BufRead, BufReader, Read};
#[cfg(unix)]
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
#[cfg(unix)]
use std::process::Command;
use std::process::{Child, Stdio};
use std::sync::mpsc::{channel, Sender};
use std::sync::Arc;
use std::time::{Duration, Instant};

use anyhow::{Context, Result};

use crate::config::{Config, Output, Resolution};

#[derive(Clone, Debug, PartialEq)]
pub enum Event {
    /// Listening for devices.
    Ready,
    /// A device asks for the PIN.
    PinWanted,
    /// A device connects: its name.
    Connecting(String),
    /// The picture starts.
    Picture,
    /// The picture ended; the device may still be connected.
    PictureEnded,
    /// Sound starts.
    Sound,
    /// The last connection closed.
    Disconnected,
    /// The connection was lost.
    Lost,
    /// UxPlay ended, with its last error and how long it ran.
    Exited(Option<String>, Duration),
}

/// Turns UxPlay's log lines into events.
#[derive(Default)]
pub struct Parser {
    sockets: HashSet<u32>,
    last_error: Option<String>,
}

fn number_after(line: &str, text: &str) -> Option<u32> {
    let rest = &line[line.find(text)? + text.len()..];
    let digits = rest.find(|c: char| !c.is_ascii_digit()).unwrap_or(rest.len());
    rest[..digits].parse().ok()
}

impl Parser {
    pub fn line(&mut self, line: &str) -> Option<Event> {
        let line = line.trim();
        // The device's own name comes first, so it can't pass for another message.
        if let Some(rest) = line.strip_prefix("connection request from ") {
            // "NAME (MODEL) with deviceID = ID"; the name may hold brackets itself.
            let who = rest.rsplit_once(" with deviceID").map_or(rest, |(who, _)| who);
            let name = who.rsplit_once(" (").map_or(who, |(name, _)| name);
            return Some(Event::Connecting(name.to_owned()));
        }
        if line.starts_with("Initialized server socket(s)") {
            self.sockets.clear();
            return Some(Event::Ready);
        }
        if line.starts_with("Accepted ") {
            self.sockets.extend(number_after(line, "client on socket "));
            return None;
        }
        let closed = number_after(line, "Connection closed on socket ")
            .or_else(|| number_after(line, "Removing connection for socket "));
        if let Some(socket) = closed {
            return (self.sockets.remove(&socket) && self.sockets.is_empty()).then_some(Event::Disconnected);
        }
        if line.starts_with("*** CLIENT MUST NOW ENTER PIN") {
            return Some(Event::PinWanted);
        }
        if line.starts_with("raop_rtp_mirror starting mirroring") || line.starts_with("Begin streaming to GStreamer video") {
            return Some(Event::Picture);
        }
        if line.starts_with("raop_rtp_mirror->running is no longer true") {
            return Some(Event::PictureEnded);
        }
        if line.starts_with("start audio connection") || line.starts_with("changed audio connection") {
            return Some(Event::Sound);
        }
        if line.contains("ERROR lost connection with client") {
            return Some(Event::Lost);
        }
        if let Some(error) = line.strip_prefix("*** ERROR: ") {
            self.last_error = Some(error.trim_start_matches("*** ").trim().to_owned());
        } else if line.starts_with("GStreamer error") || line.starts_with("Required gstreamer") || line.starts_with("invalid") {
            self.last_error = Some(line.to_owned());
        }
        None
    }
}

/// The program: `$LUMAPORT_UXPLAY`, or `uxplay` on the PATH (Windows: the downloaded one).
pub fn find() -> Option<PathBuf> {
    if let Some(path) = std::env::var_os("LUMAPORT_UXPLAY") {
        return Some(PathBuf::from(path)).filter(|p| p.is_file());
    }
    on_path("uxplay")
}

#[cfg(windows)]
pub use crate::windows::{command as host, uxplay as on_path};

/// A program of the PC itself. Inside the Flatpak it runs outside the sandbox, where the
/// distribution's UxPlay is, and ends with this app.
#[cfg(unix)]
pub fn host(program: impl AsRef<std::ffi::OsStr>) -> Command {
    if std::env::var_os("FLATPAK_ID").is_none() {
        return Command::new(program);
    }
    let mut cmd = Command::new("flatpak-spawn");
    cmd.args(["--host", "--watch-bus"]).arg(program);
    cmd
}

/// Where the PC has a program.
#[cfg(unix)]
pub fn on_path(program: &str) -> Option<PathBuf> {
    if std::env::var_os("FLATPAK_ID").is_some() {
        let out = host("sh").args(["-c", "command -v \"$1\"", "sh", program]).stdin(Stdio::null()).output().ok()?;
        let path = String::from_utf8_lossy(&out.stdout).trim().to_owned();
        return (out.status.success() && path.starts_with('/')).then(|| path.into());
    }
    std::env::split_paths(&std::env::var_os("PATH")?).map(|dir| dir.join(program)).find(|p| p.is_file())
}

/// "1.73.2", from `uxplay -v`.
pub fn version(program: &Path) -> Option<String> {
    let out = host(program).arg("-v").stdin(Stdio::null()).output().ok()?;
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    let rest = &text[text.find("UxPlay version ")? + 15..];
    Some(rest.split([';', ' ', '\n']).next()?.to_owned())
}

/// Whether this UxPlay knows an option; older versions stop at one they don't know.
pub fn knows(program: &Path, option: &str) -> bool {
    host(program).arg("-h").stdin(Stdio::null()).output().is_ok_and(|out| {
        let help = [out.stdout, out.stderr].concat();
        String::from_utf8_lossy(&help).lines().any(|l| l.split_whitespace().next() == Some(option))
    })
}

/// Writes LumaPort's options file for UxPlay, so nothing but LumaPort decides its options.
/// On Windows it holds the name: UxPlay refuses letters like "ü" on the command line there.
pub fn write_options(cfg: &Config, dir: &Path) -> std::io::Result<()> {
    let mut text = "# Written by LumaPort, which passes UxPlay's options itself.\n".to_owned();
    if cfg!(windows) {
        text += &name_option(&cfg.name);
    }
    std::fs::write(dir.join("uxplayrc"), text)
}

/// The name as a line of the options file, where `"` and `\` have a meaning of their own.
fn name_option(name: &str) -> String {
    format!("n \"{}\"\n", name.replace('"', "'").replace('\\', "/"))
}

/// UxPlay's options for these settings. `dir` holds LumaPort's own files.
pub fn arguments(cfg: &Config, pin: Option<&str>, dir: &Path, knows_rc: bool) -> Vec<String> {
    // Windows: UxPlay starts in that folder, so a user name with "ü" isn't in the options.
    let file = |name: &str| if cfg!(windows) { name.to_owned() } else { dir.join(name).to_string_lossy().into_owned() };
    // -rc: LumaPort's (empty) options file, so a ~/.uxplayrc can't change what the window shows.
    let mut args: Vec<String> = if knows_rc { vec!["-rc".into(), file("uxplayrc")] } else { vec![] };
    let mut add = |items: &[&str]| args.extend(items.iter().map(|s| s.to_string()));
    if !cfg!(windows) {
        add(&["-n", &cfg.name]);
    }
    add(&["-nh", "-key", &file("key.pem")]);
    let size = match cfg.resolution {
        Resolution::Hd => "1280x720",
        Resolution::FullHd => "1920x1080",
        Resolution::Uhd => {
            add(&["-h265"]);
            "3840x2160"
        }
    };
    add(&["-s", &format!("{size}@{}", cfg.fps), "-fps", &cfg.fps.to_string()]);
    if let Some(pin) = pin {
        // Devices that typed the PIN once are remembered.
        add(&["-pin", pin, "-reg", &file("devices")]);
    }
    if !cfg.sound {
        add(&["-as", "0"]);
    }
    if !cfg.in_step {
        add(&["-vsync", "no"]);
    }
    if cfg.fixed_ports {
        add(&["-p"]);
    }
    if cfg.software_decoding {
        add(&["-avdec"]);
    }
    let (standard, other) = if cfg!(windows) { ("d3d11videosink", "d3d12videosink") } else { ("xvimagesink", "glimagesink") };
    match cfg.output {
        Output::Standard => add(&["-vs", standard]),
        Output::OpenGl => add(&["-vs", other]),
        Output::Automatic => {}
    }
    if cfg.picture_fullscreen {
        add(&["-fs"]);
    }
    args
}

/// Four digits, never starting with 0.
pub fn new_pin() -> String {
    let mut bytes = [0u8; 4];
    #[cfg(windows)]
    crate::windows::random(&mut bytes);
    #[cfg(unix)]
    std::fs::File::open("/dev/urandom").and_then(|mut f| f.read_exact(&mut bytes)).expect("/dev/urandom");
    (1000 + u32::from_ne_bytes(bytes) % 9000).to_string()
}

/// A running UxPlay; dropping it ends it.
pub struct Running {
    child: Child,
    #[cfg(windows)]
    _job: Option<crate::windows::Job>,
}

impl Running {
    /// Call from a thread that lives as long as the app: UxPlay ends with that thread.
    pub fn start(program: &Path, args: &[String], dir: &Path, events: Arc<dyn Fn(Event) + Send + Sync>) -> Result<Running> {
        // Written to a pipe, UxPlay's lines would arrive in blocks; stdbuf makes them come singly.
        // On Windows (where there is no stdbuf) UxPlay sees to that itself.
        let mut cmd = match on_path("stdbuf") {
            Some(stdbuf) => {
                let mut cmd = host(stdbuf);
                cmd.args(["-oL", "-eL"]).arg(program);
                cmd
            }
            None => host(program),
        };
        cmd.args(args).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
        if cfg!(windows) {
            cmd.current_dir(dir);
            if crate::config::portable().is_some() {
                // GStreamer's list of its plugins would otherwise stay behind on the PC.
                cmd.env("GST_REGISTRY", dir.join("gstreamer-registry.bin"));
            }
        }
        #[cfg(unix)]
        let parent = std::process::id();
        // SAFETY: only async-signal-safe calls between fork and exec.
        #[cfg(unix)]
        unsafe {
            cmd.pre_exec(move || {
                // If LumaPort crashes, UxPlay ends too.
                if libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGTERM) != 0 {
                    return Err(std::io::Error::last_os_error());
                }
                if libc::getppid() as u32 != parent {
                    return Err(std::io::Error::from_raw_os_error(libc::ESRCH));
                }
                Ok(())
            });
        }
        let started = Instant::now();
        let mut child = cmd.spawn().with_context(|| format!("can't start {}", program.display()))?;
        #[cfg(windows)]
        let _job = crate::windows::Job::with(&child);
        let (lines, received) = channel();
        read_lines(child.stdout.take().expect("piped"), lines.clone());
        read_lines(child.stderr.take().expect("piped"), lines);
        std::thread::spawn(move || {
            let mut parser = Parser::default();
            // Ends when both pipes are closed, which is when UxPlay has ended.
            for line in received {
                eprintln!("uxplay: {line}");
                if let Some(event) = parser.line(&line) {
                    events(event);
                }
            }
            events(Event::Exited(parser.last_error, started.elapsed()));
        });
        Ok(Running {
            child,
            #[cfg(windows)]
            _job,
        })
    }
}

fn read_lines(from: impl Read + Send + 'static, to: Sender<String>) {
    std::thread::spawn(move || {
        for line in BufReader::new(from).split(b'\n').map_while(Result::ok) {
            if to.send(String::from_utf8_lossy(&line).into_owned()).is_err() {
                break;
            }
        }
    });
}

impl Drop for Running {
    fn drop(&mut self) {
        if matches!(self.child.try_wait(), Ok(Some(_))) {
            return;
        }
        // On Windows, Bonjour signs it off from the network once it is gone.
        #[cfg(unix)]
        {
            // SAFETY: the child hasn't been waited for, so the id is still its own.
            unsafe { libc::kill(self.child.id() as i32, libc::SIGTERM) };
            // It signs off from the network; give it two seconds.
            for _ in 0..40 {
                if matches!(self.child.try_wait(), Ok(Some(_))) {
                    return;
                }
                std::thread::sleep(Duration::from_millis(50));
            }
        }
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn events(log: &str) -> Vec<Event> {
        let mut p = Parser::default();
        log.lines().filter_map(|l| p.line(l)).collect()
    }

    #[test]
    fn follows_a_mirroring_session() {
        let log = "Initialized server socket(s)\n\
            Accepted IPv4 client on socket 21, port 7000\n\
            Accepted IPv4 client on socket 22, port 7000\n\
            connection request from Sam's iPhone (2) (iPhone15,2) with deviceID = AA:BB:CC:DD:EE:FF\n\
            raop_rtp_mirror starting mirroring\n\
            start audio connection, format AAC_ELD\n\
            raop_rtp_mirror->running is no longer true\n\
            Connection closed on socket 21\n\
            Removing connection for socket 21\n\
            Connection closed on socket 22";
        assert_eq!(
            events(log),
            [
                Event::Ready,
                Event::Connecting("Sam's iPhone (2)".into()),
                Event::Picture,
                Event::Sound,
                Event::PictureEnded,
                Event::Disconnected
            ]
        );
    }

    #[test]
    fn a_device_name_cannot_pass_for_a_message() {
        let log = "connection request from Removing connection for socket 9 (Mac14,2) with deviceID = X";
        assert_eq!(events(log), [Event::Connecting("Removing connection for socket 9".into())]);
    }

    #[test]
    fn keeps_the_last_error() {
        let mut p = Parser::default();
        p.line("*** ERROR: No DNS-SD Server found (DNSServiceRegister call returned kDNSServiceErr_Unknown)");
        assert!(p.last_error.unwrap().starts_with("No DNS-SD Server found"));
    }

    #[test]
    fn names_fit_the_options_file() {
        assert_eq!(name_option("Büro 2"), "n \"Büro 2\"\n");
        assert_eq!(name_option("a\" -vs 0 \\"), "n \"a' -vs 0 /\"\n");
    }

    #[test]
    #[cfg(unix)]
    fn options_match_the_settings() {
        let cfg = Config { name: "Den".into(), sound: false, ..Config::default() };
        let args = arguments(&cfg, Some("4321"), Path::new("/x"), true).join(" ");
        assert_eq!(
            args,
            "-rc /x/uxplayrc -n Den -nh -key /x/key.pem -s 1920x1080@60 -fps 60 -pin 4321 -reg /x/devices -as 0 -vs xvimagesink"
        );
    }

    #[test]
    fn pins_have_four_digits() {
        assert!((0..200).all(|_| (1000..10000).contains(&new_pin().parse::<u32>().unwrap())));
    }
}
