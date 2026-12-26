//! What the window shows, without the window: screens, settings rows and keys.

use std::time::Duration;

use crate::config::{clean_name, Config, Output, Resolution, TextSize};
use crate::system::Checks;
use crate::uxplay::Event;

/// Whether to show Windows' texts. For screenshots of them on Linux: LUMAPORT_AS_WINDOWS.
fn on_windows() -> bool {
    cfg!(windows) || cfg!(feature = "screenshots") && std::env::var_os("LUMAPORT_AS_WINDOWS").is_some()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Screen {
    Ready = 0,
    Connecting = 1,
    Beaming = 2,
    Settings = 3,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Focus {
    Bar = 0,
    Name = 1,
    Panel = 2,
    Fix = 3,
    /// The line that opens LumaCast.
    Sister,
    Coffee,
    Download,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    Up,
    Down,
    Left,
    Right,
    Enter,
    Back,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Effect {
    Save,
    /// Start UxPlay again (also ends a beam).
    Restart,
    Install,
    /// Look at the PC again, then start.
    Check,
    FocusMain,
    SetFullscreen(bool),
    /// Open LumaCast.
    OpenSister,
    /// Open the web page where one can buy the maker a coffee.
    OpenCoffee,
    /// Open the web page's downloads.
    OpenDownload,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RowId {
    None,
    Pin,
    Sound,
    FixedPorts,
    Resolution,
    Fps,
    PictureFullscreen,
    InStep,
    Software,
    Output,
    TextSize,
}

pub struct Row {
    pub id: RowId,
    pub kind: &'static str,
    pub label: &'static str,
    pub hint: String,
    pub value: String,
    /// Choices, and which one is chosen.
    pub options: &'static [&'static str],
    pub chosen: usize,
    pub on: bool,
}

impl Row {
    fn new(id: RowId, kind: &'static str, label: &'static str) -> Row {
        Row { id, kind, label, hint: String::new(), value: String::new(), options: &[], chosen: 0, on: false }
    }
    fn heading(label: &'static str) -> Row {
        Row::new(RowId::None, "heading", label)
    }
    fn kv(label: &'static str, value: impl Into<String>) -> Row {
        Row { value: value.into(), ..Row::new(RowId::None, "kv", label) }
    }
    fn note(value: &str) -> Row {
        Row { value: value.into(), ..Row::new(RowId::None, "note", "") }
    }
    fn toggle(id: RowId, label: &'static str, on: bool, hint: &str) -> Row {
        Row { on, hint: hint.into(), ..Row::new(id, "toggle", label) }
    }
    fn choice(id: RowId, label: &'static str, options: &'static [&'static str], chosen: usize) -> Row {
        Row { options, chosen, value: options[chosen].into(), ..Row::new(id, "choice", label) }
    }
}

/// How far UxPlay is.
#[derive(Clone, Debug, PartialEq)]
pub enum Receiver {
    Checking,
    Installing,
    Missing,
    Starting,
    Ready,
    Failed(String),
}

pub struct UiState {
    pub cfg: Config,
    pub checks: Option<Checks>,
    pub receiver: Receiver,
    pub screen: Screen,
    pub focus: Focus,
    pub row: usize,
    pub editing: bool,
    pub about: bool,
    /// The page that asks before anything is downloaded is open.
    pub asking: bool,
    /// On that page the remote or keyboard is on "Agree".
    pub agree_focused: bool,
    /// It opened by itself already (once per start is enough).
    asked: bool,
    /// The PIN of the running UxPlay.
    pub pin: Option<String>,
    pub pin_wanted: bool,
    pub source: String,
    pub picture: bool,
    pub sound: bool,
    pub notice: String,
    /// The settings when the panel was opened.
    before: Option<Config>,
    /// Settings changed while a device connected: start again once it leaves.
    restart_due: bool,
}

impl UiState {
    pub fn new(cfg: Config) -> Self {
        Self {
            cfg,
            checks: None,
            receiver: Receiver::Checking,
            screen: Screen::Ready,
            focus: Focus::Panel,
            row: 0,
            editing: false,
            about: false,
            asking: false,
            agree_focused: false,
            asked: false,
            pin: None,
            pin_wanted: false,
            source: String::new(),
            picture: false,
            sound: false,
            notice: String::new(),
            before: None,
            restart_due: false,
        }
    }

    pub fn event(&mut self, event: Event) -> Vec<Effect> {
        match event {
            Event::Ready => {
                self.receiver = Receiver::Ready;
                self.end_beam("");
            }
            Event::PinWanted => {
                self.pin_wanted = true;
                self.source = "your device".into();
                return self.leave_page(Screen::Connecting);
            }
            Event::Connecting(name) => {
                self.pin_wanted = false;
                self.source = name;
                // A second request from the beaming device changes nothing on screen.
                if self.screen != Screen::Beaming {
                    return self.leave_page(Screen::Connecting);
                }
            }
            Event::Picture => {
                self.picture = true;
                return self.leave_page(Screen::Beaming);
            }
            Event::Sound => {
                self.sound = true;
                return self.leave_page(Screen::Beaming);
            }
            Event::PictureEnded => self.picture = false,
            Event::Disconnected => {
                self.end_beam("Disconnected");
                if std::mem::take(&mut self.restart_due) {
                    return vec![Effect::Restart];
                }
            }
            Event::Lost => self.end_beam("The connection to the device was lost"),
            Event::Exited(error, ran) => {
                self.end_beam("");
                // Closing the picture's window ends UxPlay; be ready for the next beam.
                if self.receiver == Receiver::Ready && ran > Duration::from_secs(5) {
                    return vec![Effect::Restart];
                }
                self.receiver = Receiver::Failed(error.unwrap_or_else(|| "UxPlay stopped unexpectedly".into()));
            }
        }
        vec![]
    }

    fn end_beam(&mut self, notice: &str) {
        if matches!(self.screen, Screen::Connecting | Screen::Beaming) {
            self.screen = Screen::Ready;
            self.notice = notice.into();
        }
        self.pin_wanted = false;
        self.picture = false;
        self.sound = false;
    }

    /// Goes from the page to a device's screen. Changed settings are kept, and used from the
    /// next start on: starting again now would end the beam.
    fn leave_page(&mut self, to: Screen) -> Vec<Effect> {
        let old = self.before.take();
        let changed = old.as_ref().is_some_and(|old| *old != self.cfg);
        self.restart_due |= old.is_some_and(|old| self.cfg.needs_restart(&old));
        self.editing = false;
        self.about = false;
        self.notice.clear();
        self.screen = to;
        if changed {
            vec![Effect::Save, Effect::FocusMain]
        } else {
            vec![Effect::FocusMain]
        }
    }

    pub fn disconnect(&mut self) -> Vec<Effect> {
        self.end_beam("");
        vec![Effect::Restart]
    }

    // ------------------------------------------------------------ the page

    pub fn status(&self) -> (String, bool) {
        let on = match self.checks.as_ref().and_then(|c| c.link.as_ref()) {
            Some((kind, ip)) => format!(" on {kind} · {ip}"),
            None => String::new(),
        };
        match &self.receiver {
            Receiver::Checking | Receiver::Starting => ("Starting…".into(), false),
            Receiver::Installing => ("Installing UxPlay…".into(), false),
            Receiver::Missing => ("UxPlay is needed to receive, and isn't installed yet".into(), true),
            Receiver::Ready if on.is_empty() => ("Not connected to a network".into(), true),
            Receiver::Ready => (format!("Ready to receive{on}"), false),
            Receiver::Failed(_) => ("Can't receive right now".into(), true),
        }
    }

    pub fn error(&self) -> String {
        match &self.receiver {
            Receiver::Failed(why) => why.clone(),
            Receiver::Missing if !self.can_install() && on_windows() => "LumaPort can't install UxPlay on this PC. It needs 64-bit Windows 10 (2018) or newer.".into(),
            Receiver::Missing if !self.can_install() => "Your Linux distribution doesn't offer UxPlay for automatic installation. Install UxPlay yourself (github.com/FDH2/UxPlay), then press Try again.".into(),
            _ => String::new(),
        }
    }

    fn can_install(&self) -> bool {
        self.checks.as_ref().is_some_and(|c| c.can_install)
    }

    pub fn fix_text(&self) -> &'static str {
        match self.receiver {
            Receiver::Missing if self.can_install() => "Install UxPlay",
            Receiver::Missing | Receiver::Failed(_) => "Try again",
            _ => "",
        }
    }

    pub fn fix(&mut self) -> Vec<Effect> {
        match self.fix_text() {
            "" => vec![],
            "Install UxPlay" => {
                self.ask();
                vec![]
            }
            _ => {
                self.receiver = Receiver::Checking;
                self.notice.clear();
                vec![Effect::Check]
            }
        }
    }

    /// UxPlay isn't on this PC: explain and ask, by itself only once.
    pub fn missing(&mut self) {
        self.receiver = Receiver::Missing;
        if self.can_install() && !self.asked {
            self.ask();
        }
    }

    fn ask(&mut self) {
        self.asked = true;
        self.asking = true;
        self.agree_focused = false;
    }

    /// The answer. Nothing is downloaded without a yes.
    pub fn answer(&mut self, agree: bool) -> Vec<Effect> {
        if !std::mem::take(&mut self.asking) || !agree {
            return vec![];
        }
        self.receiver = Receiver::Installing;
        self.notice.clear();
        vec![Effect::Install]
    }

    /// Shown once, before the first installation.
    pub fn terms(&self) -> Vec<Row> {
        let intro = if on_windows() {
            "LumaPort is only the window. These programs do the rest. They are not part of LumaPort; if you agree, it downloads them (about 80 MB)."
        } else {
            "LumaPort is only the window. These programs do the rest. They are not part of LumaPort; if you agree, your system installs them and asks for your password."
        };
        let mut rows = vec![Row::note(intro)];
        rows.extend(self.legal_rows());
        rows
    }

    /// The other programs, their licenses and what to know about them; also under Info.
    fn legal_rows(&self) -> Vec<Row> {
        let mut rows = if on_windows() {
            vec![
                Row::kv("UxPlay", "Receives. GPL 3 or later; parts LGPL 2.1 or later, MIT. Windows build by a third party: github.com/mbologna/uxplay-windows"),
                Row::kv("GStreamer", "Plays. LGPL 2 or later; some plugins GPL 2 or later, MIT, MPL 1.1."),
                Row::kv("FFmpeg", "Decodes. GPL 3 or later."),
                Row::kv("Libraries", "libplist: LGPL 2.1 or later. OpenSSL: Apache 2.0. Others under their own licenses."),
                Row::kv("Bonjour", "Finds this PC. By Apple, not open source; agreeing accepts Apple's license: apple.com/legal/sla"),
            ]
        } else {
            vec![
                Row::kv("UxPlay", "Receives. GPL 3 or later; parts LGPL 2.1 or later, MIT."),
                Row::kv("GStreamer", "Plays. LGPL 2 or later; some plugins GPL 2 or later, MIT, MPL 1.1."),
                Row::kv("FFmpeg", "Decodes. LGPL 2.1 or later; mostly built as GPL 2 or later."),
                Row::kv("Libraries", "libplist: LGPL 2.1 or later. Avahi: LGPL 2 or later. OpenSSL: Apache 2.0. Others under their own licenses."),
            ]
        };
        rows.push(Row::kv("Good to know", "UxPlay's FairPlay code was reverse engineered, without Apple's approval. In 2004 Apple had a different program, PlayFair, taken offline; that was about iTunes music. Video and sound formats may be patented in your country or region."));
        rows.push(Row::kv("Your responsibility", "Laws differ by country and region. Please check that you're allowed to use these programs where you live. They come without warranty, and the makers of LumaPort accept no liability for them."));
        rows
    }

    pub fn beam_detail(&self) -> &'static str {
        match (self.picture, self.sound) {
            (true, _) if on_windows() => "The picture is in its own window. Alt + Enter there switches full screen on or off.",
            (true, _) => "The picture is in its own window. F11 there switches full screen on or off.",
            (false, true) => "Playing sound.",
            (false, false) => "Waiting for the picture…",
        }
    }

    pub fn ticks(&self) -> Vec<(String, Option<bool>)> {
        let c = self.checks.as_ref();
        let link = c.and_then(|c| c.link.as_ref());
        vec![
            ("UxPlay".into(), c.map(|c| c.uxplay.is_some())),
            (link.map_or("Network".into(), |(kind, _)| kind.clone()), c.map(|_| link.is_some())),
            ("Can be found".into(), c.map(|c| c.avahi)),
            ("Video".into(), c.and_then(|c| c.video)),
            ("Sound".into(), c.and_then(|c| c.sound)),
        ]
    }

    pub fn details(&self) -> Vec<Row> {
        let Some(c) = &self.checks else { return vec![] };
        let decoder = |known, what: &str| match known {
            Some(true) => format!("{what} can be decoded"),
            Some(false) => "Missing: GStreamer's FFmpeg plugin (libav)".into(),
            None => "Can't tell (gst-inspect-1.0 isn't installed)".into(),
        };
        vec![
            Row::kv(
                "UxPlay",
                match c.uxplay.as_deref() {
                    Some("") => "Installed".into(),
                    Some(v) => format!("Version {v}, does the receiving"),
                    None => "Not installed".to_owned(),
                },
            ),
            Row::kv(
                "Network",
                match &c.link {
                    Some((kind, ip)) => format!("{kind} · {ip}. Your device must be on the same network"),
                    None => "Not connected".into(),
                },
            ),
            Row::kv(
                "Can be found",
                match (on_windows(), c.avahi) {
                    (true, true) => "Bonjour is installed and announces this PC",
                    (true, false) => "Bonjour isn't installed",
                    (false, true) => "Avahi is running and announces this PC",
                    (false, false) => "Avahi isn't running: start avahi-daemon",
                },
            ),
            Row::kv("Video", decoder(c.video, "H.264 video")),
            Row::kv("Sound", decoder(c.sound, "AAC sound")),
        ]
    }

    pub fn about_rows(&self) -> Vec<Row> {
        let mut rows = vec![
            Row::kv("What it is", "Shows the screen of an iPhone, iPad or Mac on this PC. The sister app of LumaCast."),
            Row::kv("Made with", "Slint, and the Inter font (SIL Open Font License)."),
            Row::kv(
                "License",
                if crate::config::portable().is_some() {
                    r"GNU GPL version 3 or later. No warranty. All license texts: Data\settings\licenses.txt in the LumaPortPortable folder"
                } else if on_windows() {
                    r"GNU GPL version 3 or later. No warranty. All license texts: %LOCALAPPDATA%\LumaPort\licenses.txt"
                } else {
                    "GNU GPL version 3 or later. No warranty."
                },
            ),
            Row::kv("Trademarks", "Compatible with AirPlay. AirPlay, iPhone, iPad and Mac are trademarks of Apple Inc. LumaPort is not affiliated with or endorsed by Apple."),
        ];
        rows.extend(self.legal_rows());
        rows
    }

    // ------------------------------------------------------------ settings

    pub fn rows(&self) -> Vec<Row> {
        let c = &self.cfg;
        let ports = if c.fixed_ports { "TCP 7000, 7001, 7100 · UDP 5353, 6000, 6001, 7011" } else { "For a firewall that needs known ports" };
        let resolution_hint = if c.resolution == Resolution::Uhd { "Uses H.265; needs a fast PC" } else { "" };
        vec![
            Row { on: c.pin, ..Row::new(RowId::Pin, "quick", "Ask for a PIN") },
            Row { on: c.sound, ..Row::new(RowId::Sound, "quick", "Sound") },
            Row::heading("PICTURE"),
            Row {
                hint: resolution_hint.into(),
                ..Row::choice(RowId::Resolution, "Resolution", &["720p", "1080p", "4K"], c.resolution as usize)
            },
            Row::choice(RowId::Fps, "Frame rate", &["30 fps", "60 fps"], (c.fps > 30) as usize),
            Row::toggle(RowId::PictureFullscreen, "Start in full screen", c.picture_fullscreen, if on_windows() { "Alt + Enter in the picture switches it" } else { "F11 in the picture switches it" }),
            Row::toggle(RowId::InStep, "Sound in step", c.in_step, "Off: less delay, sound may drift"),
            Row {
                hint: "Try another if no picture appears".into(),
                ..Row::choice(RowId::Output, "Picture window", if on_windows() { &["Direct3D 11", "Direct3D 12", "Automatic"] } else { &["Standard", "OpenGL", "Automatic"] }, c.output as usize)
            },
            Row::toggle(RowId::Software, "Software decoding", c.software_decoding, "If the picture is broken or green"),
            Row::heading("NETWORK"),
            Row::toggle(RowId::FixedPorts, "Fixed ports", c.fixed_ports, ports),
            Row::heading("DISPLAY"),
            Row { kind: "slider", ..Row::choice(RowId::TextSize, "Text size", &["Small", "Medium", "Large"], c.text_size as usize) },
        ]
    }

    pub fn overview(&self) -> Vec<String> {
        let c = &self.cfg;
        let pick = |id| self.rows().into_iter().find(|r| r.id == id).map(|r| r.value).unwrap_or_default();
        vec![
            pick(RowId::Resolution),
            pick(RowId::Fps),
            if c.picture_fullscreen { "Full screen" } else { "Window" }.into(),
            if c.fixed_ports { "Fixed ports" } else { "Any ports" }.into(),
        ]
    }

    pub fn open_settings(&mut self) -> Vec<Effect> {
        self.cancel_rename();
        self.before = Some(self.cfg.clone());
        self.row = 0;
        self.screen = Screen::Settings;
        vec![Effect::FocusMain]
    }

    /// Changed settings are saved, and UxPlay starts again if it needs to know them.
    pub fn close_settings(&mut self) -> Vec<Effect> {
        self.screen = Screen::Ready;
        self.focus = Focus::Panel;
        match self.before.take() {
            Some(old) if old != self.cfg => {
                let mut fx = vec![Effect::Save];
                if self.cfg.needs_restart(&old) {
                    fx.push(Effect::Restart);
                }
                fx
            }
            _ => vec![],
        }
    }

    pub fn click_row(&mut self, index: usize) {
        let Some(id) = self.rows().get(index).map(|r| r.id) else { return };
        let c = &mut self.cfg;
        match id {
            RowId::Pin => c.pin = !c.pin,
            RowId::Sound => c.sound = !c.sound,
            RowId::FixedPorts => c.fixed_ports = !c.fixed_ports,
            RowId::PictureFullscreen => c.picture_fullscreen = !c.picture_fullscreen,
            RowId::InStep => c.in_step = !c.in_step,
            RowId::Software => c.software_decoding = !c.software_decoding,
            _ => return,
        }
        self.row = index;
    }

    pub fn click_option(&mut self, index: usize, option: usize) {
        let Some(id) = self.rows().get(index).map(|r| r.id) else { return };
        let c = &mut self.cfg;
        match id {
            RowId::Resolution => c.resolution = [Resolution::Hd, Resolution::FullHd, Resolution::Uhd][option.min(2)],
            RowId::Fps => c.fps = [30, 60][option.min(1)],
            RowId::Output => c.output = [Output::Standard, Output::OpenGl, Output::Automatic][option.min(2)],
            RowId::TextSize => c.text_size = [TextSize::Small, TextSize::Medium, TextSize::Large][option.min(2)],
            _ => return,
        }
        self.row = index;
    }

    // ------------------------------------------------------------ name

    pub fn rename(&mut self) -> Vec<Effect> {
        self.focus = Focus::Name;
        self.editing = true;
        vec![]
    }

    pub fn cancel_rename(&mut self) {
        self.editing = false;
    }

    pub fn name_entered(&mut self, text: &str) -> Vec<Effect> {
        self.editing = false;
        match clean_name(text) {
            Some(name) if name != self.cfg.name => {
                self.cfg.name = name;
                // With the panel open, closing it saves and starts again.
                if self.before.is_some() {
                    return vec![Effect::FocusMain];
                }
                vec![Effect::FocusMain, Effect::Save, Effect::Restart]
            }
            _ => vec![Effect::FocusMain],
        }
    }

    pub fn toggle_details(&mut self) -> Vec<Effect> {
        self.cfg.details_open = !self.cfg.details_open;
        // While the panel is open its own copy must follow, or closing would look like a change.
        if let Some(before) = &mut self.before {
            before.details_open = self.cfg.details_open;
        }
        vec![Effect::Save]
    }

    // ------------------------------------------------------------ keys

    pub fn key(&mut self, key: Key) -> Vec<Effect> {
        if self.asking {
            match key {
                Key::Left | Key::Right => self.agree_focused = !self.agree_focused,
                Key::Enter => return self.answer(self.agree_focused),
                Key::Back => return self.answer(false),
                _ => {}
            }
            return vec![];
        }
        if self.about {
            self.about = false;
            return vec![];
        }
        if self.editing {
            if key == Key::Back {
                self.cancel_rename();
                return vec![Effect::FocusMain];
            }
            return vec![];
        }
        match self.screen {
            Screen::Connecting | Screen::Beaming if matches!(key, Key::Enter) => self.disconnect(),
            Screen::Connecting | Screen::Beaming => vec![],
            Screen::Ready => self.page_key(key),
            Screen::Settings => self.settings_key(key),
        }
    }

    fn page_key(&mut self, key: Key) -> Vec<Effect> {
        let fix = !self.fix_text().is_empty();
        match (key, self.focus) {
            (Key::Up, Focus::Download) => self.focus = Focus::Coffee,
            (Key::Up, Focus::Coffee) => self.focus = Focus::Sister,
            (Key::Up, Focus::Sister) if fix => self.focus = Focus::Fix,
            (Key::Up, Focus::Fix | Focus::Sister) => self.focus = Focus::Name,
            (Key::Up, _) => self.focus = if self.focus == Focus::Name { Focus::Bar } else { Focus::Name },
            (Key::Down, Focus::Bar) => self.focus = Focus::Name,
            (Key::Down, Focus::Name) if fix => self.focus = Focus::Fix,
            (Key::Down, Focus::Name | Focus::Fix) => self.focus = Focus::Sister,
            (Key::Down, Focus::Sister) => self.focus = Focus::Coffee,
            (Key::Down, Focus::Coffee) => self.focus = Focus::Download,
            (Key::Right, Focus::Panel) => return self.open_settings(),
            (Key::Right, _) => self.focus = Focus::Panel,
            (Key::Left, Focus::Panel) => self.focus = Focus::Name,
            (Key::Enter, Focus::Bar) => return self.toggle_details(),
            (Key::Enter, Focus::Name) => return self.rename(),
            (Key::Enter, Focus::Panel) => return self.open_settings(),
            (Key::Enter, Focus::Fix) => return self.fix(),
            (Key::Enter, Focus::Sister) => return vec![Effect::OpenSister],
            (Key::Enter, Focus::Coffee) => return vec![Effect::OpenCoffee],
            (Key::Enter, Focus::Download) => return vec![Effect::OpenDownload],
            (Key::Back, _) if self.cfg.window_fullscreen => {
                self.cfg.window_fullscreen = false;
                return vec![Effect::Save, Effect::SetFullscreen(false)];
            }
            _ => {}
        }
        vec![]
    }

    fn settings_key(&mut self, key: Key) -> Vec<Effect> {
        let rows = self.rows();
        let current = &rows[self.row];
        match key {
            Key::Back => return self.close_settings(),
            Key::Up => self.row = (0..self.row).rev().find(|&i| rows[i].id != RowId::None).unwrap_or(self.row),
            Key::Down => self.row = (self.row + 1..rows.len()).find(|&i| rows[i].id != RowId::None).unwrap_or(self.row),
            Key::Left | Key::Right if current.kind == "quick" => self.row = (key == Key::Right) as usize,
            Key::Enter if !current.options.is_empty() => self.click_option(self.row, (current.chosen + 1) % current.options.len()),
            Key::Left if !current.options.is_empty() => self.click_option(self.row, current.chosen.saturating_sub(1)),
            Key::Right if !current.options.is_empty() => {
                self.click_option(self.row, (current.chosen + 1).min(current.options.len() - 1))
            }
            _ => self.click_row(self.row),
        }
        vec![]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ready() -> UiState {
        let mut s = UiState::new(Config::default());
        s.event(Event::Ready);
        s
    }

    #[test]
    fn a_beam_from_start_to_end() {
        let mut s = ready();
        s.event(Event::Connecting("iPhone".into()));
        assert_eq!((s.screen, s.source.as_str()), (Screen::Connecting, "iPhone"));
        s.event(Event::Picture);
        assert_eq!(s.screen, Screen::Beaming);
        s.event(Event::Disconnected);
        assert_eq!((s.screen, s.notice.as_str()), (Screen::Ready, "Disconnected"));
    }

    #[test]
    fn closing_the_picture_starts_again_but_a_failure_does_not_loop() {
        let mut s = ready();
        assert_eq!(s.event(Event::Exited(None, Duration::from_secs(60))), [Effect::Restart]);
        let mut s = ready();
        assert!(s.event(Event::Exited(Some("no".into()), Duration::from_secs(1))).is_empty());
        assert_eq!(s.receiver, Receiver::Failed("no".into()));
        assert_eq!(s.fix_text(), "Try again");
    }

    #[test]
    fn nothing_is_installed_without_a_yes() {
        let mut s = UiState::new(Config::default());
        s.checks = Some(Checks { can_install: true, ..Checks::default() });
        s.missing();
        assert!(s.asking);
        assert!(s.key(Key::Enter).is_empty(), "Enter alone must not agree");
        assert!(!s.asking);
        s.missing();
        assert!(!s.asking, "asks by itself only once");
        assert!(s.fix().is_empty());
        assert!(s.asking);
        assert!(s.answer(false).is_empty());
        assert_eq!(s.receiver, Receiver::Missing);
        s.fix();
        s.key(Key::Right);
        assert_eq!(s.key(Key::Enter), [Effect::Install]);
        assert_eq!(s.receiver, Receiver::Installing);
        assert!(s.answer(true).is_empty(), "a second click does nothing");
    }

    #[test]
    fn settings_apply_when_the_panel_closes() {
        let mut s = ready();
        s.open_settings();
        s.key(Key::Enter); // PIN
        assert_eq!(s.key(Key::Back), [Effect::Save, Effect::Restart]);
        assert!(s.cfg.pin);
        s.open_settings();
        assert!(s.close_settings().is_empty());
    }

    #[test]
    fn a_beam_during_settings_saves_without_ending_it() {
        let mut s = ready();
        s.open_settings();
        s.click_row(1); // Sound
        assert!(!s.cfg.sound);
        let fx = s.event(Event::Connecting("Mac".into()));
        assert!(fx.contains(&Effect::Save) && !fx.contains(&Effect::Restart));
        assert_eq!(s.screen, Screen::Connecting);
        assert_eq!(s.event(Event::Disconnected), [Effect::Restart]);
        assert!(s.event(Event::Disconnected).is_empty());
    }

    #[test]
    fn every_setting_is_reachable_by_keyboard() {
        let mut s = ready();
        s.open_settings();
        let mut seen = vec![s.row];
        for _ in 0..20 {
            s.key(Key::Down);
            if !seen.contains(&s.row) {
                seen.push(s.row);
            }
        }
        assert_eq!(seen.len(), s.rows().iter().filter(|r| r.id != RowId::None).count());
        s.key(Key::Right); // text size, the last row
        assert_eq!(s.cfg.text_size, TextSize::Large);
    }

    #[test]
    fn the_keyboard_reaches_the_links_in_the_corner() {
        let mut s = UiState::new(Config::default());
        s.receiver = Receiver::Ready;
        s.focus = Focus::Sister;
        s.key(Key::Down);
        assert_eq!(s.key(Key::Enter), vec![Effect::OpenCoffee]);
        s.key(Key::Down);
        assert_eq!(s.key(Key::Enter), vec![Effect::OpenDownload]);
        s.key(Key::Up);
        assert_eq!(s.focus, Focus::Coffee);
        s.key(Key::Up);
        assert_eq!(s.focus, Focus::Sister);
    }

    #[test]
    fn the_keyboard_reaches_the_line_that_opens_lumacast() {
        let mut s = UiState::new(Config::default());
        s.receiver = Receiver::Ready;
        s.focus = Focus::Name;
        assert!(s.key(Key::Down).is_empty());
        assert_eq!(s.focus, Focus::Sister);
        assert_eq!(s.key(Key::Enter), vec![Effect::OpenSister]);
        s.key(Key::Up);
        assert_eq!(s.focus, Focus::Name);
        // With a button for a problem in between.
        s.receiver = Receiver::Failed("x".into());
        s.key(Key::Down);
        assert_eq!(s.focus, Focus::Fix);
        s.key(Key::Down);
        assert_eq!(s.focus, Focus::Sister);
        s.key(Key::Up);
        assert_eq!(s.focus, Focus::Fix);
    }
}
