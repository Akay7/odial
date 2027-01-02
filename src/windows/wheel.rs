//! Holds a button for the radial menu of an app or game and points in it: with the cursor, the
//! mouse or a stick. Windows does not release a key when odial ends, so this has to be certain
//! itself.

use std::io;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use tokio::time::{Instant, sleep};
use tracing::{debug, warn};
use windows::Win32::Foundation::{HANDLE, HWND, POINT, RECT};
use windows::Win32::Graphics::Gdi::{ClientToScreen, MONITOR_DEFAULTTOPRIMARY, MonitorFromWindow};
use windows::Win32::Security::{
    GetSidSubAuthority, GetSidSubAuthorityCount, GetTokenInformation, TOKEN_MANDATORY_LABEL,
    TOKEN_QUERY, TokenIntegrityLevel,
};
use windows::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};
use windows::Win32::UI::HiDpi::{
    DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, GetDpiForMonitor, MDT_EFFECTIVE_DPI,
    SetThreadDpiAwarenessContext,
};
use windows::Win32::UI::Input::KeyboardAndMouse::INPUT;
use windows::Win32::UI::WindowsAndMessaging::{
    CURSOR_SHOWING, CURSOR_SUPPRESSED, CURSORINFO, GetClientRect, GetCursorInfo,
    GetForegroundWindow, GetSystemMetrics, IsIconic, SM_CXSCREEN, SM_CXVIRTUALSCREEN, SM_CYSCREEN,
    SM_CYVIRTUALSCREEN, SM_XVIRTUALSCREEN, SM_YVIRTUALSCREEN, USER_DEFAULT_SCREEN_DPI,
};
use windows::core::Owned;

use super::gamepad::{self, Controls, Gamepad};
use super::window::program_of;
use super::{keys, output};
use crate::config::{Aim, Key, Wheel};
use crate::dial::Grip;
use crate::wheel::{AFTER, PATIENCE, Task, Way, direction};

/// How long to wait before the next try to release a button.
const RETRY_DELAY: Duration = Duration::from_millis(250);

/// A part of the desktop in pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Area {
    pub left: i32,
    pub top: i32,
    pub width: i32,
    pub height: i32,
}

impl Area {
    /// The pixel for this place, or the one at the edge.
    fn pixel(&self, (x, y): (f64, f64)) -> (i32, i32) {
        let inside = |place: f64, from: i32, side: i32| {
            (place.round() as i32).clamp(from, from + (side - 1).max(0))
        };
        (inside(x, self.left, self.width), inside(y, self.top, self.height))
    }
}

/// How the desktop is at one moment, in pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct View {
    /// All screens together.
    pub screens: Area,
    /// Of the active window without its frame.
    pub middle: (f64, f64),
    /// How large things are on its screen. 1 is the size without a scale.
    pub scale: f64,
    /// Where the cursor is, unless the active program hides it.
    pub cursor: Option<(i32, i32)>,
}

/// What a wheel needs of Windows. The tests have another one.
pub trait Desk: Send + Sync + 'static {
    /// Sends events that belong together.
    fn send(&self, events: &[INPUT]) -> io::Result<()>;
    fn view(&self) -> View;
    /// Whether the active program gets what is sent. Windows drops it without an error if that
    /// one has more rights, such as those of an administrator. Nothing if it does not tell.
    fn takes_input(&self) -> Option<bool>;
    /// Whether a button or key is down, whoever holds it. This is only certain if `takes_input`
    /// says yes.
    fn is_down(&self, button: Key) -> bool;
    /// Whether there is a driver that can add a controller.
    fn has_driver(&self) -> bool;
    /// Adds a controller, which takes a while, or removes it.
    fn want_controller(&self, wanted: bool);
    /// Whether it is there by now.
    fn has_controller(&self) -> bool;
    /// What is held and pushed on it from now on.
    fn control(&self, controls: Controls);
}

fn needs_controller(wheel: &Wheel) -> bool {
    wheel.holds_gamepad() || wheel.aim.is_stick()
}

/// At most one wheel, and what is still to do after it.
pub struct Grips {
    desk: Arc<dyn Desk>,
    open: Option<Open>,
    controls: Controls,
    /// What puts the mouse or the stick back.
    back: Option<Back>,
    /// What still has to release these buttons.
    releases: Vec<(Key, Task)>,
}

struct Open {
    wheel: Wheel,
    has_pointed: bool,
    mouse: Option<(Way, Origin)>,
}

/// Where the mouse was before the first movement.
#[derive(Clone, Copy)]
enum Origin {
    /// The cursor can be seen, and was here.
    Cursor { place: (i32, i32), screens: Area, scale: f64 },
    /// A game hides it, and wants to know the movements.
    Hidden,
}

impl Origin {
    /// How much further the mouse goes than the configuration says.
    fn scale(self) -> f64 {
        match self {
            Self::Cursor { scale, .. } => scale,
            Self::Hidden => 1.0,
        }
    }

    /// Moves the mouse by `by`, which leads to `at`, seen from here. Only hidden movements arrive
    /// as they are sent. What can be seen, Windows would accelerate.
    fn movement(self, by: (i32, i32), at: (i32, i32)) -> INPUT {
        match self {
            Self::Cursor { place, screens, .. } => {
                let to = (f64::from(place.0 + at.0), f64::from(place.1 + at.1));
                cursor(screens.pixel(to), screens)
            }
            Self::Hidden => keys::movement(by),
        }
    }
}

struct Back {
    what: Pointer,
    task: Task,
}

/// What points, and how it gets back.
#[derive(Clone, Copy)]
enum Pointer {
    Mouse(INPUT),
    /// Nothing else is held on the controller by then.
    Stick,
}

impl Pointer {
    fn put_back(self, desk: &dyn Desk) {
        match self {
            Self::Mouse(event) => {
                if let Err(error) = desk.send(&[event]) {
                    warn!("cannot bring the mouse back: {error}");
                }
            }
            Self::Stick => desk.control(Controls::default()),
        }
    }
}

impl Grips {
    pub fn new(desk: impl Desk) -> Self {
        Self {
            desk: Arc::new(desk),
            open: None,
            controls: Controls::default(),
            back: None,
            releases: Vec::new(),
        }
    }

    /// Why this wheel does nothing now, if it does not. It is the end of a sentence.
    pub fn does_nothing(&self, wheel: &Wheel) -> Option<&'static str> {
        if needs_controller(wheel) && !self.desk.has_driver() {
            Some("it needs a controller, and the driver ViGEmBus for that is not installed")
        } else if !wheel.holds_gamepad() && keys::held(wheel.hold).is_none() {
            Some("Windows cannot hold its button")
        } else {
            None
        }
    }

    /// Adds a controller that games see, or removes it. What it holds is released first.
    pub fn want_controller(&mut self, wanted: bool) {
        if !wanted {
            if self.open.as_ref().is_some_and(|open| needs_controller(&open.wheel)) {
                self.close();
            }
            self.back.take_if(|back| matches!(back.what, Pointer::Stick));
        }
        self.desk.want_controller(wanted);
    }

    /// Never fails: if Windows takes nothing now, that passes. Must be called within a Tokio
    /// runtime.
    pub fn perform(&mut self, grip: Grip) {
        match grip {
            Grip::Open(wheel) => self.open(wheel),
            Grip::Point(degrees) => self.point(degrees),
            Grip::Close => self.close(),
        }
    }

    fn open(&mut self, wheel: Wheel) {
        self.close();
        if let Some(Back { what, task }) = self.back.take()
            && !task.is_finished()
        {
            what.put_back(&*self.desk);
        }
        if needs_controller(&wheel) && !self.desk.has_controller() {
            return debug!("no controller yet, so this touch does nothing");
        }
        let press = keys::held(wheel.hold);
        if press.is_none() && !wheel.holds_gamepad() {
            return;
        }
        // It belongs to this touch now.
        self.releases
            .retain(|(button, task)| !keys::is_same(*button, wheel.hold) && !task.is_finished());
        self.open = Some(Open { wheel, has_pointed: false, mouse: None });
        match press {
            Some((press, _)) => self.send(&[press]),
            None => self.hold(wheel.hold, true),
        }
    }

    fn point(&mut self, degrees: f64) {
        let Some(open) = &mut self.open else { return };
        let (x, y) = direction(degrees);
        let reach = open.wheel.reach;
        let is_first = !std::mem::replace(&mut open.has_pointed, true);
        if open.wheel.aim.is_stick() {
            self.controls.push(open.wheel.aim, (x, y));
            return self.desk.control(self.controls);
        }
        if open.wheel.aim == Aim::Cursor {
            let View { screens, middle, scale, .. } = self.desk.view();
            let reach = reach * scale;
            let place = screens.pixel((middle.0 + x * reach, middle.1 + y * reach));
            if is_first {
                // It can be there from the last time, and the game waits for a movement.
                let beside = if place.0 > screens.left { place.0 - 1 } else { place.0 + 1 };
                self.send(&[cursor((beside, place.1), screens)]);
            }
            return self.send(&[cursor(place, screens)]);
        }
        if let Some((way, origin)) = &open.mouse {
            let reach = reach * origin.scale();
            return way.turn((x * reach, y * reach));
        }
        let View { screens, scale, cursor, .. } = self.desk.view();
        let origin = match cursor {
            Some(place) => Origin::Cursor { place, screens, scale },
            None => Origin::Hidden,
        };
        let reach = reach * origin.scale();
        let desk = self.desk.clone();
        let way = Way::start((x * reach, y * reach), reach, move |step| {
            desk.send(&[origin.movement(step.by, step.at)])
        });
        open.mouse = Some((way, origin));
    }

    /// Releases the button, if one is held. The rest of the touch then does nothing.
    fn close(&mut self) {
        let Some(Open { wheel, has_pointed, mouse }) = self.open.take() else { return };
        if let Some((way, origin)) = mouse {
            let (x, y) = way.end();
            if wheel.back && (x, y) != (0, 0) {
                self.put_back(Pointer::Mouse(origin.movement((-x, -y), (0, 0))));
            }
        } else if has_pointed && wheel.aim.is_stick() {
            self.put_back(Pointer::Stick);
        }
        if wheel.holds_gamepad() {
            self.hold(wheel.hold, false);
        } else {
            self.release(wheel.hold, false);
        }
        // The stick follows a little later.
        self.controls = Controls::default();
    }

    /// Presses or releases a button of the controller.
    fn hold(&mut self, button: Key, down: bool) {
        self.controls.hold(button, down);
        self.desk.control(self.controls);
    }

    fn put_back(&mut self, what: Pointer) {
        let desk = self.desk.clone();
        let start = Instant::now();
        let task = Task::start(async move {
            sleep(AFTER).await;
            // After a long time, somebody else can have the mouse.
            if matches!(what, Pointer::Stick) || start.elapsed() <= PATIENCE {
                what.put_back(&*desk);
            }
        });
        self.back = Some(Back { what, task });
    }

    /// For when the user has left the screen: the mouse is not theirs any more, and nobody else
    /// gets a controller.
    pub fn leave(&mut self) {
        self.back = None;
        self.want_controller(false);
    }

    /// Releases the buttons of these wheels that are down, for when odial was killed while it held
    /// one. Must be called within a Tokio runtime.
    pub fn release_all(&mut self, wheels: impl IntoIterator<Item = Wheel>) {
        for wheel in wheels {
            self.release(wheel.hold, true);
        }
    }

    /// Tries until it is certain that the button is up.
    fn release(&mut self, button: Key, may_be_up: bool) {
        // Those of a controller go up with it.
        let Some((_, event)) = keys::held(button) else { return };
        let desk = self.desk.clone();
        let mut release = Release { button, event, may_be_up };
        if release.is_done(&*desk) {
            return;
        }
        debug!("{} may still be down", button.name());
        let task = Task::start(async move {
            loop {
                sleep(RETRY_DELAY).await;
                if release.is_done(&*desk) {
                    return debug!("{} is up now", button.name());
                }
            }
        });
        self.releases.push((button, task));
    }

    fn send(&self, events: &[INPUT]) {
        if let Err(error) = self.desk.send(events) {
            warn!("Windows does not take a radial menu now: {error}");
        }
    }
}

impl Drop for Grips {
    /// For the end of odial, also after a panic. Nothing can be tried again by then.
    fn drop(&mut self) {
        let open = self.open.take().map(|open| open.wheel.hold);
        let is_waiting = |(button, task): &(Key, Task)| {
            (!task.is_finished() && self.desk.is_down(*button)).then_some(*button)
        };
        for button in self.releases.iter().filter_map(is_waiting).chain(open) {
            if let Some((_, release)) = keys::held(button) {
                let _ = self.desk.send(&[release]);
            }
        }
    }
}

/// A button that has to go up.
struct Release {
    button: Key,
    event: INPUT,
    /// If it is, nothing is sent: the next program could take that for a click.
    may_be_up: bool,
}

impl Release {
    /// Tries once. Says whether the button is up now for certain.
    fn is_done(&mut self, desk: &dyn Desk) -> bool {
        let before = desk.takes_input();
        if self.may_be_up && !desk.is_down(self.button) {
            return before == Some(true);
        }
        let was_sent = desk.send(&[self.event]).is_ok();
        // Another program can have come to the front meanwhile.
        let taken = [before, desk.takes_input()];
        self.may_be_up |= was_sent && !taken.contains(&Some(false));
        was_sent && taken == [Some(true); 2]
    }
}

/// Puts the cursor on this pixel.
fn cursor((x, y): (i32, i32), screens: Area) -> INPUT {
    /// Windows divides all screens together into this many parts.
    const PARTS: i64 = 65536;
    // Rounded up, because Windows rounds down when it looks for the pixel.
    let part = |place: i32, side: i32| {
        let side = i64::from(side.max(1));
        ((i64::from(place) * PARTS + side - 1) / side) as i32
    };
    keys::place((part(x - screens.left, screens.width), part(y - screens.top, screens.height)))
}

/// The real one.
#[derive(Default)]
pub struct WindowsDesk {
    gamepad: Mutex<Option<Gamepad>>,
}

impl Desk for WindowsDesk {
    fn send(&self, events: &[INPUT]) -> io::Result<()> {
        in_pixels(|| output::send(events))
    }

    fn view(&self) -> View {
        // SAFETY: always allowed, and a window that is gone only makes the others fail.
        view_of(unsafe { GetForegroundWindow() })
    }

    fn takes_input(&self) -> Option<bool> {
        // SAFETY: always allowed.
        takes_input(unsafe { GetForegroundWindow() })
    }

    fn is_down(&self, button: Key) -> bool {
        keys::is_down(button)
    }

    fn has_driver(&self) -> bool {
        gamepad::has_driver()
    }

    fn want_controller(&self, wanted: bool) {
        gamepad::keep(&mut self.gamepad.lock().unwrap(), wanted, || {
            let add = || Gamepad::add().map_err(|error| warn!("cannot add a controller: {error}"));
            self.has_driver().then(add)?.ok()
        });
    }

    fn has_controller(&self) -> bool {
        self.gamepad.lock().unwrap().as_ref().is_some_and(Gamepad::is_ready)
    }

    fn control(&self, controls: Controls) {
        if let Some(gamepad) = &*self.gamepad.lock().unwrap() {
            gamepad.set(controls);
        }
    }
}

/// How it is while this window is the active one.
pub fn view_of(window: HWND) -> View {
    in_pixels(|| {
        // SAFETY: these only take numbers.
        let [left, top, width, height, main_width, main_height] = [
            SM_XVIRTUALSCREEN,
            SM_YVIRTUALSCREEN,
            SM_CXVIRTUALSCREEN,
            SM_CYVIRTUALSCREEN,
            SM_CXSCREEN,
            SM_CYSCREEN,
        ]
        .map(|number| unsafe { GetSystemMetrics(number) });
        // The main screen begins at 0.
        let main = (f64::from(main_width) / 2.0, f64::from(main_height) / 2.0);
        View {
            screens: Area { left, top, width, height },
            middle: middle_of(window).unwrap_or(main),
            scale: scale_of(window),
            cursor: visible_cursor(),
        }
    })
}

/// Whether the program of this window gets what odial sends. Windows does not tell it about
/// programs of its own, which can have more rights, nor while a prompt is in front.
pub fn takes_input(window: HWND) -> Option<bool> {
    let level = level_of(*program_of(window)?).ok()?;
    // SAFETY: always allowed, and there is nothing to close.
    let own = level_of(unsafe { GetCurrentProcess() }).ok()?;
    Some(level <= own)
}

/// Otherwise Windows tells made-up sizes on a screen with a scale, because odial does not say for
/// the whole program that it knows about them.
pub fn in_pixels<T>(ask: impl FnOnce() -> T) -> T {
    // SAFETY: this only changes what Windows tells this thread, and only until the end.
    unsafe {
        let before = SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let answer = ask();
        if !before.is_invalid() {
            SetThreadDpiAwarenessContext(before);
        }
        answer
    }
}

/// Nothing if there is no window that can be seen.
fn middle_of(window: HWND) -> Option<(f64, f64)> {
    let mut inside = RECT::default();
    let mut corner = POINT::default();
    // SAFETY: the variables live long enough, and the calls fail if the window is gone.
    unsafe {
        if window.is_invalid() || IsIconic(window).as_bool() {
            return None;
        }
        GetClientRect(window, &mut inside).ok()?;
        ClientToScreen(window, &mut corner).ok().ok()?;
    }
    let is_seen = inside.right > 0 && inside.bottom > 0;
    let middle = |corner: i32, side: i32| f64::from(corner) + f64::from(side) / 2.0;
    is_seen.then(|| (middle(corner.x, inside.right), middle(corner.y, inside.bottom)))
}

/// That of the screen with most of the window, or of the main one.
fn scale_of(window: HWND) -> f64 {
    let (mut across, mut down) = (0, 0);
    // SAFETY: the variables live long enough, and there always is a main screen.
    let result = unsafe {
        let screen = MonitorFromWindow(window, MONITOR_DEFAULTTOPRIMARY);
        GetDpiForMonitor(screen, MDT_EFFECTIVE_DPI, &mut across, &mut down)
    };
    match result {
        Ok(()) => f64::from(across) / f64::from(USER_DEFAULT_SCREEN_DPI),
        Err(error) => {
            debug!("Windows does not tell the scale of the screen: {error}");
            1.0
        }
    }
}

fn visible_cursor() -> Option<(i32, i32)> {
    let mut info = CURSORINFO { cbSize: size_of::<CURSORINFO>() as u32, ..Default::default() };
    // SAFETY: it has the size that it says.
    unsafe { GetCursorInfo(&mut info) }.ok()?;
    // Programs hide it by a count, or by choosing none. After a touch of the screen it is only
    // hidden until the next movement.
    let is_there = info.flags == CURSOR_SUPPRESSED
        || info.flags == CURSOR_SHOWING && !info.hCursor.is_invalid();
    is_there.then_some((info.ptScreenPos.x, info.ptScreenPos.y))
}

/// How far Windows trusts a program. One of an administrator has a higher number.
fn level_of(program: HANDLE) -> io::Result<u32> {
    /// Enough for the label and the longest identifier, and aligned for both.
    const LENGTH: usize = 16;
    let mut buffer = [0_u64; LENGTH];
    let mut token = HANDLE::default();
    // SAFETY: Windows gets the true length, and fills the buffer with a label whose pointer leads
    // into it. An identifier always has a last part. The handle is only closed by its owner.
    unsafe {
        OpenProcessToken(program, TOKEN_QUERY, &mut token)?;
        let token = Owned::new(token);
        let (to, length) = (buffer.as_mut_ptr().cast(), size_of_val(&buffer) as u32);
        GetTokenInformation(*token, TokenIntegrityLevel, Some(to), length, &mut 0)?;
        let id = (*buffer.as_ptr().cast::<TOKEN_MANDATORY_LABEL>()).Label.Sid;
        let last = u32::from(*GetSidSubAuthorityCount(id)).saturating_sub(1);
        Ok(*GetSidSubAuthority(id, last))
    }
}
