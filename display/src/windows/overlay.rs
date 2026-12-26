//! Puts the dial on the screen, above everything else. The mouse can drag it, and a click opens
//! the settings.

use std::io;

use anyhow::Context;
use odial::config::{Config, Display};
use odial::files;
use odial::opener::Opener;
use odial::scheme::Scheme;
use odial::windows::{log, scheme, settings};
use windows::Win32::System::Threading::{
    GetCurrentThread, SetThreadPriority, THREAD_PRIORITY_ABOVE_NORMAL,
};
use windows::Win32::UI::HiDpi::{
    DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetProcessDpiAwarenessContext,
};
use windows::Win32::UI::WindowsAndMessaging::{DispatchMessageW, GetMessageW, MSG};

use super::Requests;
use super::layers::{Event, Layers, events};
use super::monitor::Monitor;
use super::screen::Screen;
use crate::drag::Drag;
use crate::look::Look;
use crate::message::View;
use crate::picture::{Painter, side_at};
use crate::place::{Place, room};
use crate::reload;

const PROGRAM: &str = "odial-display";

#[derive(clap::Args)]
pub struct OwnArguments {}

/// Shows what odial sends. Uses `load` when `requests` ask for the configuration to be read
/// again. Returns when they ask to stop, or with an error.
pub fn run(
    _arguments: OwnArguments,
    configured: Display,
    requests: io::Result<Requests>,
    load: impl Fn() -> anyhow::Result<Config> + 'static,
) -> anyhow::Result<()> {
    let requests = requests.context("cannot listen to odial")?;
    // Before anything else with windows. Otherwise Windows would stretch the picture.
    // SAFETY: always allowed. It fails if it was called before, which is fine.
    let _ = unsafe { SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
    // While other programs use all processors, single pictures took ten times as long without it.
    // SAFETY: always allowed, and only for this thread. If it fails, the dial works as well.
    let _ = unsafe { SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_ABOVE_NORMAL) };
    let mut overlay = Overlay::new(configured, Surroundings::default())
        .context("cannot make the window of the dial")?;
    requests.wake_with(overlay.layers.waker());
    let mut message = MSG::default();
    loop {
        // SAFETY: `message` lives long enough. 0 would be a wish of another program to end this
        // one, which has its own way for that.
        if unsafe { GetMessageW(&mut message, None, 0, 0) }.0 < 0 {
            return Err(windows::core::Error::from_thread()).context("cannot listen to Windows");
        }
        // SAFETY: it is what Windows has just written.
        unsafe { DispatchMessageW(&message) };
        for event in events() {
            if event != Event::Arrived {
                overlay.handle(event);
                continue;
            }
            let arrived = requests.take();
            if arrived.reload {
                overlay.reconfigure(reload::display(overlay.configured, load()));
            }
            if let Some(view) = arrived.view {
                overlay.show(view);
            }
            if arrived.stop {
                return Ok(());
            }
        }
    }
}

/// Whether only the user can help, so that trying again does not.
pub fn is_for_the_user(error: &anyhow::Error) -> bool {
    error.downcast_ref::<io::Error>().is_some_and(|error| error.kind() == io::ErrorKind::AddrInUse)
}

/// What the dial asks Windows about. Tests have answers of their own.
pub struct Surroundings {
    pub scheme: Box<dyn Fn() -> Option<Scheme>>,
    /// The screen that the user is working on.
    pub active: Box<dyn Fn() -> Monitor>,
    pub screen: Box<dyn Fn(Monitor) -> Option<Screen>>,
}

impl Default for Surroundings {
    fn default() -> Self {
        Self {
            scheme: Box::new(scheme::chosen),
            active: Box::new(Monitor::active),
            screen: Box::new(Monitor::screen),
        }
    }
}

pub struct Overlay {
    layers: Layers,
    surroundings: Surroundings,
    painter: Painter,
    /// The style of `configured`. While the dial is on the screen, its colours are the ones that
    /// Windows has now.
    look: Look,
    configured: Display,
    /// Where it was dragged to.
    place: Option<Place>,
    /// While the left button is down.
    drag: Option<Drag>,
    settings: Opener,
    view: View,
    /// Exists while the dial is on the screen.
    shown: Option<Shown>,
    /// The last picture is missing, so the next message has to try again.
    has_failed: bool,
}

struct Shown {
    monitor: Monitor,
    screen: Screen,
    /// Its style is not used here. A new position is for the next time the dial appears.
    configured: Display,
}

impl Overlay {
    pub fn new(configured: Display, surroundings: Surroundings) -> io::Result<Self> {
        let overlay = Self {
            layers: Layers::new()?,
            painter: Painter::new(),
            look: look(&configured, &surroundings),
            surroundings,
            configured,
            place: files::display_place().ok().and_then(|path| Place::load(&path)),
            drag: None,
            settings: Opener::default(),
            view: View::Off,
            shown: None,
            has_failed: false,
        };
        // Look for the fonts now rather than when the dial is first used.
        let sample = View::Function { title: "odial".into(), value: None, unit: None, key: None };
        overlay.painter.paint(&sample, &overlay.look, 1.0);
        Ok(overlay)
    }

    pub fn show(&mut self, view: View) {
        let is_new = view != self.view;
        self.view = view;
        if is_new || self.has_failed || self.shown.is_some() != self.is_visible() {
            self.update();
        }
    }

    /// Uses other settings, also for a dial that is on the screen.
    fn reconfigure(&mut self, configured: Display) {
        self.configured = configured;
        self.refresh();
    }

    fn is_visible(&self) -> bool {
        self.view.is_visible(&self.configured)
    }

    /// Makes the screen show what it should.
    fn update(&mut self) {
        if !self.is_visible() {
            self.close();
            return;
        }
        if self.shown.is_none() {
            // The colours may be others than the last time.
            self.look = look(&self.configured, &self.surroundings);
            self.shown = self.appear();
        }
        self.draw();
    }

    /// On the screen that the user is working on. `None` if Windows has none at this moment.
    fn appear(&self) -> Option<Shown> {
        let monitor = (self.surroundings.active)();
        let screen = (self.surroundings.screen)(monitor)?;
        Some(Shown { monitor, screen, configured: self.configured })
    }

    /// Takes the dial off the screen, also while it is dragged.
    fn close(&mut self) {
        self.shown = None;
        self.has_failed = false;
        self.layers.hide();
        self.end_drag();
    }

    /// Looks for other colours and another size of the screen while the dial is on it.
    fn refresh(&mut self) {
        // There may have been no screen for a moment.
        if self.shown.is_some() != self.is_visible() {
            return self.update();
        }
        let Some(shown) = &mut self.shown else { return };
        let look = look(&self.configured, &self.surroundings);
        let is_same_look = look == self.look;
        self.look = look;
        let screen = (self.surroundings.screen)(shown.monitor);
        let is_same_screen = screen == Some(shown.screen);
        if is_same_look && is_same_screen {
            return;
        }
        match screen {
            Some(screen) => shown.screen = screen,
            // It is not connected any more, so the dial moves to another one.
            None => self.shown = self.appear(),
        }
        if !is_same_screen {
            // It has begun on a screen that is not like that any more.
            self.end_drag();
        }
        self.draw();
    }

    fn draw(&mut self) {
        let (Some(shown), Some(place)) = (&self.shown, self.place()) else {
            return self.layers.hide();
        };
        let picture = self.painter.paint(&self.view, &self.look, shown.screen.scale);
        let corner = shown.screen.corner(place, picture.width());
        let result = self.layers.show(&picture, corner, settings::active);
        if let (Err(error), false) = (&result, self.has_failed) {
            log::problem(PROGRAM, format_args!("cannot draw the dial: {error}"));
        }
        self.has_failed = result.is_err();
    }

    /// Where the dial is on its screen.
    fn place(&self) -> Option<Place> {
        let shown = self.shown.as_ref()?;
        Some(Place::choose(self.place, &shown.configured, self.room(shown)))
    }

    /// How far the dial can go.
    fn room(&self, shown: &Shown) -> (i32, i32) {
        room(shown.screen.area(), self.look.size)
    }

    pub fn handle(&mut self, event: Event) {
        match event {
            Event::Pressed(mouse) => self.grab(mouse),
            Event::Moved(mouse) => self.follow(mouse),
            Event::Released(mouse) => {
                self.follow(mouse);
                if self.end_drag() {
                    self.open_settings();
                }
            }
            Event::Lost => {
                self.end_drag();
            }
            Event::Changed => self.refresh(),
            Event::Arrived => unreachable!("`run` handles it"),
        }
    }

    fn open_settings(&mut self) {
        if let Err(error) = self.settings.open() {
            log::problem(PROGRAM, error);
        }
    }

    fn grab(&mut self, mouse: (i32, i32)) {
        let (Some(shown), Some(place)) = (&self.shown, self.place()) else { return };
        self.drag = Some(Drag::new(shown.screen.from_corner(mouse), place));
        self.layers.capture();
    }

    /// Moves the dial with the mouse while the button is down.
    fn follow(&mut self, mouse: (i32, i32)) {
        let Some(shown) = &self.shown else { return };
        let (room, screen) = (self.room(shown), shown.screen);
        let mouse = screen.from_corner(mouse);
        let Some(place) = self.drag.as_mut().and_then(|drag| drag.motion(mouse, room)) else {
            return;
        };
        if self.place != Some(place) {
            self.place = Some(place);
            let corner = screen.corner(place, side_at(self.look.size, screen.scale));
            if let Err(error) = self.layers.move_to(corner) {
                log::problem(PROGRAM, format_args!("cannot move the dial: {error}"));
            }
        }
    }

    /// Remembers the place, and tells whether it was only a click.
    fn end_drag(&mut self) -> bool {
        let Some(drag) = self.drag.take() else { return false };
        self.layers.release();
        if drag.is_click() {
            return true;
        }
        if let Some(place) = self.place {
            let saved = files::display_place().and_then(|path| Ok(place.save(&path)?));
            if let Err(error) = saved {
                let text = format_args!("cannot remember the place of the dial: {error:#}");
                log::problem(PROGRAM, text);
            }
        }
        false
    }
}

/// With the colours that Windows has now.
fn look(configured: &Display, surroundings: &Surroundings) -> Look {
    Look::of(configured.style, configured.size, &surroundings.scheme)
}
