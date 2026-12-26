//! LumaPort: shows an iPhone, iPad or Mac screen on this PC.
//!
//! LumaCast's window on top of UxPlay, which does the receiving as a separate program.
#![cfg_attr(windows, windows_subsystem = "windows")]

mod config;
mod sister;
mod state;
mod system;
mod uxplay;
#[cfg(windows)]
mod windows;

use std::cell::{Cell, RefCell};
use std::path::PathBuf;
use std::rc::{Rc, Weak};
use std::sync::Arc;

use anyhow::Result;
use slint::{ComponentHandle, Model, ModelRc, SharedString, VecModel};

use config::{Config, TextSize};
use state::{Effect, Key, Receiver, Row, Screen, UiState};
use uxplay::{Event, Running};

slint::include_modules!();

const VERSION: &str = include_str!("../VERSION");

thread_local! {
    static CONTROLLER: RefCell<Weak<Controller>> = const { RefCell::new(Weak::new()) };
}

/// Runs `f` on the UI thread, from any thread.
fn on_ui(f: impl FnOnce(&Rc<Controller>) + Send + 'static) {
    let _ = slint::invoke_from_event_loop(move || {
        if let Some(c) = CONTROLLER.with(|c| c.borrow().upgrade()) {
            f(&c);
        }
    });
}

struct Controller {
    window: AppWindow,
    dir: PathBuf,
    state: RefCell<UiState>,
    running: RefCell<Option<Running>>,
    /// Counts UxPlay's starts, so late messages of an ended one are ignored.
    run: Cell<u64>,
    chips: Rc<VecModel<SharedString>>,
    steps: Rc<VecModel<StepItem>>,
    rows: Rc<VecModel<SettingRow>>,
    overview: Rc<VecModel<SharedString>>,
    ticks: Rc<VecModel<StepItem>>,
    details: Rc<VecModel<SettingRow>>,
    about: Rc<VecModel<SettingRow>>,
    terms: Rc<VecModel<SettingRow>>,
}

impl Controller {
    fn apply(self: &Rc<Self>, f: impl FnOnce(&mut UiState) -> Vec<Effect>) {
        let effects = f(&mut self.state.borrow_mut());
        for effect in effects {
            match effect {
                Effect::Save => {
                    if let Err(e) = self.state.borrow().cfg.save(&self.dir.join("lumaport.toml")) {
                        eprintln!("couldn't save the settings: {e:#}");
                    }
                }
                Effect::Restart => self.start_uxplay(),
                Effect::Check => self.check(),
                Effect::Install => self.install(),
                Effect::FocusMain => self.window.invoke_focus_main(),
                Effect::SetFullscreen(on) => self.window.window().set_fullscreen(on),
                Effect::OpenSister => drop(std::thread::spawn(sister::open)),
                Effect::OpenCoffee => drop(std::thread::spawn(|| sister::browse(sister::COFFEE))),
                Effect::OpenDownload => drop(std::thread::spawn(|| sister::browse(sister::DOWNLOAD))),
            }
        }
        self.render();
    }

    /// Looks at the PC on a thread of its own, then starts UxPlay.
    fn check(self: &Rc<Self>) {
        std::thread::spawn(|| {
            let checks = system::check();
            on_ui(move |c| {
                c.state.borrow_mut().checks = Some(checks);
                c.start_uxplay();
                c.render();
            });
        });
    }

    fn install(self: &Rc<Self>) {
        std::thread::spawn(|| {
            let result = system::install_uxplay();
            on_ui(move |c| {
                if let Err(e) = result {
                    c.state.borrow_mut().notice = format!("Not installed: {e}");
                }
                c.check();
                c.render();
            });
        });
    }

    /// Starts UxPlay with the current settings, ending the one that runs.
    fn start_uxplay(self: &Rc<Self>) {
        let run = self.run.get() + 1;
        self.run.set(run);
        self.running.borrow_mut().take();
        let mut s = self.state.borrow_mut();
        let Some(program) = uxplay::find().filter(|_| system::installed()) else {
            s.missing();
            return;
        };
        s.pin = s.cfg.pin.then(uxplay::new_pin);
        s.receiver = Receiver::Starting;
        if let Err(e) = uxplay::write_options(&s.cfg, &self.dir) {
            eprintln!("couldn't write UxPlay's options file: {e}");
        }
        let args = uxplay::arguments(&s.cfg, s.pin.as_deref(), &self.dir, s.checks.as_ref().is_none_or(|c| c.knows_rc));
        let events = Arc::new(move |event: Event| {
            on_ui(move |c| {
                if c.run.get() == run {
                    c.apply(|s| s.event(event));
                }
            })
        });
        // On this (the main) thread: UxPlay ends with the thread that started it.
        match Running::start(&program, &args, &self.dir, events) {
            Ok(running) => *self.running.borrow_mut() = Some(running),
            Err(e) => s.receiver = Receiver::Failed(format!("{e:#}")),
        }
    }

    fn key(self: &Rc<Self>, name: &str) {
        let key = match name {
            "up" => Key::Up,
            "down" => Key::Down,
            "left" => Key::Left,
            "right" => Key::Right,
            "enter" => Key::Enter,
            "back" => Key::Back,
            "fullscreen" => {
                return self.apply(|s| {
                    let on = !s.cfg.window_fullscreen;
                    s.cfg.window_fullscreen = on;
                    vec![Effect::Save, Effect::SetFullscreen(on)]
                })
            }
            _ => return,
        };
        self.apply(|s| s.key(key));
    }

    fn render(&self) {
        let s = self.state.borrow();
        let w = &self.window;
        w.set_screen(s.screen as i32);
        w.set_receiver_name(s.cfg.name.as_str().into());
        let (status, is_error) = s.status();
        w.set_status_text(status.into());
        w.set_status_error(is_error);
        w.set_error_text(s.error().into());
        w.set_fix_text(s.fix_text().into());
        w.set_page_pin(if s.receiver == Receiver::Ready { s.pin.clone().unwrap_or_default() } else { String::new() }.into());
        sync(&self.chips, (!s.notice.is_empty()).then(|| s.notice.as_str().into()).into_iter().collect());

        w.set_source_name(s.source.as_str().into());
        w.set_pin(if s.pin_wanted { s.pin.clone().unwrap_or_default() } else { String::new() }.into());
        w.set_beam_detail(s.beam_detail().into());
        let step = |label: String, state| StepItem { label: label.into(), state };
        sync(&self.steps, vec![step(format!("Found {}", s.source), 2), step("Starting the picture and sound".into(), 1)]);

        let (share, cap) = match s.cfg.text_size {
            TextSize::Small => (0.75, 13.0),
            TextSize::Medium => (0.85, 16.0),
            TextSize::Large => (1.0, 40.0),
        };
        w.set_text_share(share);
        w.set_text_cap(cap);
        w.set_ready_focus(s.focus as i32);
        w.set_pin_on(s.cfg.pin);
        w.set_sound_on(s.cfg.sound);
        w.set_details_open(s.cfg.details_open);
        w.set_about_open(s.about);
        w.set_asking(s.asking);
        w.set_agree_focused(s.agree_focused);
        w.set_editing_name(s.editing);
        sync(&self.overview, s.overview().into_iter().map(Into::into).collect());
        let ticks = s.ticks().into_iter().map(|(label, known)| step(label, known.map_or(1, |yes| if yes { 2 } else { 0 })));
        sync(&self.ticks, ticks.collect());
        sync(&self.details, s.details().into_iter().map(|r| setting_row(r, false)).collect());
        sync(&self.terms, s.terms().into_iter().map(|r| setting_row(r, false)).collect());
        sync(&self.about, s.about_rows().into_iter().map(|r| setting_row(r, false)).collect());
        let rows = s.rows().into_iter().enumerate();
        sync(&self.rows, rows.map(|(i, r)| setting_row(r, s.screen == Screen::Settings && i == s.row)).collect());
    }
}

fn setting_row(r: Row, focused: bool) -> SettingRow {
    let options = r.options.iter().enumerate().map(|(i, label)| OptionItem {
        label: (*label).into(),
        enabled: true,
        selected: i == r.chosen,
        ..Default::default()
    });
    SettingRow {
        kind: r.kind.into(),
        label: r.label.into(),
        hint: r.hint.into(),
        value: r.value.into(),
        options: ModelRc::new(VecModel::from(options.collect::<Vec<_>>())),
        on: r.on,
        focused,
        ..Default::default()
    }
}

/// Updates a model in place so existing UI items (and their focus) are kept.
fn sync<T: Clone + 'static>(model: &VecModel<T>, items: Vec<T>) {
    if model.row_count() != items.len() {
        model.set_vec(items);
        return;
    }
    for (i, item) in items.into_iter().enumerate() {
        model.set_row_data(i, item);
    }
}

fn wire(window: &AppWindow, controller: &Rc<Controller>) {
    /// Connects a callback to a closure that gets the controller first.
    macro_rules! on {
        ($callback:ident, |$c:ident $(, $arg:ident)*| $body:expr) => {
            window.$callback({
                let weak = Rc::downgrade(controller);
                move |$($arg),*| {
                    if let Some($c) = weak.upgrade() {
                        $body
                    }
                }
            })
        };
    }
    let index = |i: i32| i.max(0) as usize;
    on!(on_key, |c, name| c.key(&name));
    on!(on_open_settings, |c| c.apply(|s| s.open_settings()));
    on!(on_close_settings, |c| c.apply(|s| s.close_settings()));
    on!(on_rename, |c| c.apply(|s| s.rename()));
    on!(on_name_accepted, |c, text| c.apply(|s| s.name_entered(&text)));
    on!(on_toggle_details, |c| c.apply(|s| s.toggle_details()));
    on!(on_disconnect, |c| c.apply(|s| s.disconnect()));
    on!(on_fix, |c| c.apply(|s| s.fix()));
    on!(on_open_sister, |c| c.apply(|_| vec![Effect::OpenSister]));
    on!(on_open_coffee, |c| c.apply(|_| vec![Effect::OpenCoffee]));
    on!(on_open_download, |c| c.apply(|_| vec![Effect::OpenDownload]));
    on!(on_answer, |c, agree| c.apply(|s| s.answer(agree)));
    on!(on_show_about, |c, open| c.apply(|s| {
        s.about = open;
        vec![]
    }));
    on!(on_row_clicked, |c, i| c.apply(|s| {
        s.click_row(index(i));
        vec![]
    }));
    on!(on_option_clicked, |c, i, j| c.apply(|s| {
        s.click_option(index(i), index(j));
        vec![]
    }));
}

/// The installed file is compressed and unpacks itself into memory (tools/launcher.sh).
/// Once running, the unpacked copy isn't needed any more.
fn remove_unpacked_copy() {
    if std::env::var_os("LUMAPORT_UNPACKED").is_none() {
        return;
    }
    std::env::remove_var("LUMAPORT_UNPACKED");
    if let Ok(exe) = std::env::current_exe() {
        let _ = std::fs::remove_file(&exe);
        if let Some(dir) = exe.parent() {
            let _ = std::fs::remove_dir(dir); // only works when empty
        }
    }
}

fn main() -> Result<()> {
    remove_unpacked_copy();
    if std::env::args().any(|a| a == "--version") {
        println!("LumaPort {}", VERSION.trim());
        return Ok(());
    }
    let dir = config::dir()?;
    #[cfg(windows)]
    if let Err(e) = windows::write_licenses(&dir) {
        eprintln!("couldn't write the license texts: {e}");
    }
    let cfg = Config::load(&dir.join("lumaport.toml"));
    let fullscreen = cfg.window_fullscreen;

    let window = AppWindow::new()?;
    // Ties the window to lumaport.desktop (name and icon); needs the window system, so after it.
    #[cfg(unix)]
    slint::set_xdg_app_id(std::env::var("FLATPAK_ID").unwrap_or_else(|_| "lumaport".into()))?;
    window.set_corner_text(VERSION.trim().into());
    let controller = Rc::new(Controller {
        window: window.clone_strong(),
        dir,
        state: RefCell::new(UiState::new(cfg)),
        running: RefCell::default(),
        run: Cell::new(0),
        chips: Rc::default(),
        steps: Rc::default(),
        rows: Rc::default(),
        overview: Rc::default(),
        ticks: Rc::default(),
        details: Rc::default(),
        about: Rc::default(),
        terms: Rc::default(),
    });
    window.set_chips(controller.chips.clone().into());
    window.set_steps(controller.steps.clone().into());
    window.set_rows(controller.rows.clone().into());
    window.set_overview(controller.overview.clone().into());
    window.set_ticks(controller.ticks.clone().into());
    window.set_details(controller.details.clone().into());
    window.set_about(controller.about.clone().into());
    window.set_terms(controller.terms.clone().into());
    CONTROLLER.with(|c| *c.borrow_mut() = Rc::downgrade(&controller));
    wire(&window, &controller);
    controller.render();
    controller.check();

    window.show()?;
    if fullscreen {
        window.window().set_fullscreen(true);
    }
    #[cfg(feature = "screenshots")]
    if let Some(dir) = std::env::var_os("LUMAPORT_SCREENSHOTS") {
        tour::start(controller.clone(), PathBuf::from(dir));
    }
    slint::run_event_loop()?;
    window.hide()?;
    // Ends UxPlay, so the name disappears from the devices' lists.
    controller.running.borrow_mut().take();
    Ok(())
}

/// Developer tool: goes through the screens with example data and saves a PNG of each.
#[cfg(feature = "screenshots")]
mod tour {
    use super::*;
    use std::time::Duration;

    type Step = (&'static str, fn(&Rc<Controller>));

    const STEPS: &[Step] = &[
        ("0-as-started", |_| {}),
        ("1-ready", |c| {
            c.run.set(u64::MAX / 2); // the real UxPlay's messages no longer count
            let mut s = c.state.borrow_mut();
            s.cfg = Config { name: "Living Room".into(), ..Config::default() };
            // Documentation address (RFC 5737), so screenshots show no real one.
            s.checks = Some(system::Checks {
                uxplay: Some("1.73.2".into()),
                avahi: true,
                video: Some(true),
                sound: Some(true),
                link: Some(("Wi-Fi".into(), [192, 0, 2, 10].into())),
                can_install: true,
                knows_rc: true,
            });
            s.receiver = Receiver::Ready;
        }),
        ("2-panel", |c| c.apply(|s| s.open_settings())),
        ("3-details", |c| {
            c.apply(|s| s.close_settings());
            c.state.borrow_mut().cfg.details_open = true;
        }),
        ("4-pin-page", |c| {
            let mut s = c.state.borrow_mut();
            s.cfg.details_open = false;
            s.cfg.pin = true;
            s.pin = Some("4827".into());
        }),
        ("5-pin-wanted", |c| c.apply(|s| s.event(Event::PinWanted))),
        ("6-connecting", |c| c.apply(|s| s.event(Event::Connecting("Sam's iPhone".into())))),
        ("7-beaming", |c| c.apply(|s| s.event(Event::Picture))),
        ("8-ended", |c| c.apply(|s| s.event(Event::Disconnected))),
        ("9-missing", |c| {
            let mut s = c.state.borrow_mut();
            s.notice.clear();
            s.receiver = Receiver::Missing;
            s.checks.as_mut().unwrap().uxplay = None;
        }),
        ("10-about", |c| c.state.borrow_mut().about = true),
        ("11-terms", |c| {
            let mut s = c.state.borrow_mut();
            s.about = false;
            s.missing();
        }),
    ];

    pub fn start(c: Rc<Controller>, dir: PathBuf) {
        let _ = std::fs::create_dir_all(&dir);
        let next = Cell::new(0);
        let timer = slint::Timer::default();
        timer.start(slint::TimerMode::Repeated, Duration::from_millis(1200), move || {
            let i = next.get();
            if i > 0 {
                match c.window.window().take_snapshot() {
                    Ok(shot) => {
                        let file = std::fs::File::create(dir.join(format!("{}.png", STEPS[i - 1].0))).expect("create PNG");
                        let mut png = png::Encoder::new(std::io::BufWriter::new(file), shot.width(), shot.height());
                        png.set_color(png::ColorType::Rgba);
                        png.write_header().and_then(|mut w| w.write_image_data(shot.as_bytes())).expect("write PNG");
                    }
                    Err(e) => eprintln!("snapshot failed: {e}"),
                }
            }
            let Some((_, step)) = STEPS.get(i) else {
                let _ = slint::quit_event_loop();
                return;
            };
            step(&c);
            c.render();
            next.set(i + 1);
        });
        std::mem::forget(timer);
    }
}
