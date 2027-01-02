//! Holds a button for the radial menu of an app or game and points in it with the cursor or the
//! mouse. Windows does not release a key when odial ends, so this has to be certain itself.

use std::io;
use std::sync::Arc;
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

use super::window::{class_of, program_of};
use super::{keys, output};
use crate::config::{Aim, Key, Need, Wheel};
use crate::dial::Grip;
use crate::wheel::{AFTER, PATIENCE, Task, Way, direction};

/// How long to wait before the next try to release a button.
const RETRY_DELAY: Duration = Duration::from_millis(250);

/// The class of the windows of Blender, however it was installed.
const BLENDER: &str = "GHOST_WindowClass";
/// How far the middle of Blender's View menu at least is from the sides of its window, and from the
/// top and the bottom. Measured in version 5.3.1. To the sides, an error of 50 still leads to the
/// right entry, which is enough for most of its other menus too.
const ROOM: (f64, f64) = (210.0, 135.0);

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

    fn middle(&self) -> (f64, f64) {
        let middle = |from: i32, side: i32| f64::from(from) + f64::from(side) / 2.0;
        (middle(self.left, self.width), middle(self.top, self.height))
    }

    fn has(&self, (x, y): (i32, i32)) -> bool {
        self.pixel((x.into(), y.into())) == (x, y)
    }

    /// The part of it that is in the other one.
    fn within(&self, other: &Self) -> Self {
        let common = |from: i32, side: i32, other: i32, other_side: i32| {
            let start = from.max(other);
            (start, ((from + side).min(other + other_side) - start).max(0))
        };
        let (left, width) = common(self.left, self.width, other.left, other.width);
        let (top, height) = common(self.top, self.height, other.top, other.height);
        Self { left, top, width, height }
    }
}

/// How the desktop is at one moment, in pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct View {
    /// All screens together.
    pub screens: Area,
    /// Of the active window without its frame.
    pub middle: (f64, f64),
    /// The same window, if it is one of Blender. That moves a menu that does not fit into it.
    pub bounds: Option<Area>,
    /// How large things are on its screen. 1 is the size without a scale.
    pub scale: f64,
    /// Where the cursor is, unless the active program hides it.
    pub cursor: Option<(i32, i32)>,
}

/// Where Blender puts the middle of a menu that was opened with the cursor at `place`.
fn middle_of_menu(window: Area, scale: f64, place: (i32, i32)) -> (i32, i32) {
    let inside = |place: i32, from: i32, side: i32, room: f64| {
        let room = (room * scale).round() as i32;
        // If it does not fit at all, its left and upper side can be seen.
        place.min(from + side - room).max(from + room)
    };
    let x = inside(place.0, window.left, window.width, ROOM.0);
    (x, inside(place.1, window.top, window.height, ROOM.1))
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
}

/// Why this wheel does nothing on Windows, if it does not. It is the end of a sentence.
pub fn does_nothing(wheel: &Wheel) -> Option<&'static str> {
    if wheel.needs(Need::Gamepad) {
        // Games only see one that a driver adds.
        Some("odial has no controller on Windows")
    } else if keys::held(wheel.hold).is_none() {
        Some("Windows cannot hold its button")
    } else {
        None
    }
}

/// At most one wheel, and what is still to do after it.
pub struct Grips {
    desk: Arc<dyn Desk>,
    open: Option<Open>,
    /// What puts the mouse back.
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
    /// The cursor can be seen, and was at `place`. It goes around `middle`, and does not leave
    /// `bounds`, if there are any.
    Cursor {
        place: (i32, i32),
        middle: (i32, i32),
        bounds: Option<Area>,
        screens: Area,
        scale: f64,
    },
    /// A game hides it, and wants to know the movements.
    Hidden,
}

impl Origin {
    fn of(view: &View) -> Self {
        let &View { screens, scale, cursor, .. } = view;
        let Some(place) = cursor else { return Self::Hidden };
        let window = view.bounds.filter(|window| window.has(place));
        // The mouse cannot go to the rest of it.
        let bounds = window.map(|window| window.within(&screens));
        let middle = window
            .map(|window| middle_of_menu(window, scale, place))
            .filter(|middle| bounds.is_some_and(|bounds| bounds.has(*middle)))
            .unwrap_or(place);
        Self::Cursor { place, middle, bounds, screens, scale }
    }

    /// How far the mouse goes, if the configuration says `reach`.
    fn reach(self, reach: f64) -> f64 {
        match self {
            Self::Cursor { scale, .. } => reach * scale,
            Self::Hidden => reach,
        }
    }

    /// Where it goes in the direction `(x, y)`, seen from the middle of the menu.
    fn target(self, (x, y): (f64, f64), reach: f64) -> (f64, f64) {
        let mut way = self.reach(reach);
        if let Self::Cursor { middle, bounds: Some(bounds), .. } = self {
            // Blender hears nothing of a cursor outside. A shorter way leads to the same entry, or
            // to none if it is very short.
            let to_edge = |part: f64, at: i32, from: i32, side: i32| match part {
                0.0 => f64::INFINITY,
                part if part < 0.0 => f64::from(from - at) / part,
                part => f64::from(from + side - 1 - at) / part,
            };
            way = way.min(to_edge(x, middle.0, bounds.left, bounds.width));
            way = way.min(to_edge(y, middle.1, bounds.top, bounds.height));
        }
        (x * way, y * way)
    }

    /// Moves the mouse by `by`, which leads to `at`, seen from the middle of the menu. Only hidden
    /// movements arrive as they are sent. What can be seen, Windows would accelerate.
    fn movement(self, by: (i32, i32), at: (i32, i32)) -> INPUT {
        match self {
            Self::Cursor { middle, screens, .. } => {
                let to = (f64::from(middle.0 + at.0), f64::from(middle.1 + at.1));
                cursor(screens.pixel(to), screens)
            }
            Self::Hidden => keys::movement(by),
        }
    }

    /// Moves the mouse from `at` to where it was before, if it is not there.
    fn way_back(self, at: (i32, i32)) -> Option<INPUT> {
        match self {
            Self::Cursor { place, middle, screens, .. } => {
                ((middle.0 + at.0, middle.1 + at.1) != place).then(|| cursor(place, screens))
            }
            Self::Hidden => (at != (0, 0)).then(|| keys::movement((-at.0, -at.1))),
        }
    }
}

struct Back {
    movement: INPUT,
    task: Task,
}

fn bring_back(desk: &dyn Desk, movement: INPUT) {
    if let Err(error) = desk.send(&[movement]) {
        warn!("cannot bring the mouse back: {error}");
    }
}

fn send(desk: &dyn Desk, events: &[INPUT]) {
    if let Err(error) = desk.send(events) {
        warn!("Windows does not take a radial menu now: {error}");
    }
}

impl Grips {
    pub fn new(desk: impl Desk) -> Self {
        Self { desk: Arc::new(desk), open: None, back: None, releases: Vec::new() }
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
        if let Some(Back { movement, task }) = self.back.take()
            && !task.is_finished()
        {
            bring_back(&*self.desk, movement);
        }
        if does_nothing(&wheel).is_some() {
            return;
        }
        let Some((press, _)) = keys::held(wheel.hold) else { return };
        // It belongs to this touch now.
        self.releases
            .retain(|(button, task)| !keys::is_same(*button, wheel.hold) && !task.is_finished());
        self.open = Some(Open { wheel, has_pointed: false, mouse: None });
        self.send(&[press]);
    }

    fn point(&mut self, degrees: f64) {
        let Some(open) = &mut self.open else { return };
        let (x, y) = direction(degrees);
        let reach = open.wheel.reach;
        let is_first = !std::mem::replace(&mut open.has_pointed, true);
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
            return way.turn(origin.target((x, y), reach));
        }
        let origin = Origin::of(&self.desk.view());
        if let Origin::Cursor { place, middle, .. } = origin
            && place != middle
        {
            // At once. If the finger lifts before `way` has begun, the cursor would otherwise still
            // be at its place, which is at another entry.
            send(&*self.desk, &[origin.movement((0, 0), (0, 0))]);
        }
        let desk = self.desk.clone();
        let way = Way::start(origin.target((x, y), reach), origin.reach(reach), move |step| {
            desk.send(&[origin.movement(step.by, step.at)])
        });
        open.mouse = Some((way, origin));
    }

    /// Releases the button, if one is held. The rest of the touch then does nothing.
    fn close(&mut self) {
        let Some(Open { wheel, mouse, .. }) = self.open.take() else { return };
        if let Some((way, origin)) = mouse
            && let Some(movement) = origin.way_back(way.end())
            && wheel.back
        {
            self.put_back(movement);
        }
        self.release(wheel.hold, false);
    }

    fn put_back(&mut self, movement: INPUT) {
        let desk = self.desk.clone();
        let start = Instant::now();
        let task = Task::start(async move {
            sleep(AFTER).await;
            // After a long time, somebody else can have the mouse.
            if start.elapsed() <= PATIENCE {
                bring_back(&*desk, movement);
            }
        });
        self.back = Some(Back { movement, task });
    }

    /// For when the user has left the screen: the mouse is not theirs any more.
    pub fn leave(&mut self) {
        self.back = None;
    }

    /// Releases the buttons of these wheels that are down, for when odial was killed while it held
    /// one. It never holds those that do nothing. Must be called within a Tokio runtime.
    pub fn release_all(&mut self, wheels: impl IntoIterator<Item = Wheel>) {
        for wheel in wheels.into_iter().filter(|wheel| does_nothing(wheel).is_none()) {
            self.release(wheel.hold, true);
        }
    }

    /// Tries until it is certain that the button is up.
    fn release(&mut self, button: Key, may_be_up: bool) {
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
        send(&*self.desk, events);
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
pub struct WindowsDesk;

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
        let inside = inside_of(window);
        View {
            screens: Area { left, top, width, height },
            middle: inside.map_or(main, |area| area.middle()),
            bounds: inside.filter(|_| class_of(window) == BLENDER),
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

/// This window without its frame. Nothing if there is none that can be seen.
fn inside_of(window: HWND) -> Option<Area> {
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
    let (width, height) = (inside.right, inside.bottom);
    is_seen.then_some(Area { left: corner.x, top: corner.y, width, height })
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
