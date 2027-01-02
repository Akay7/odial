//! Holds a button for the radial menu of an app or game and points in it: with the cursor, the mouse or a
//! stick. The devices for it are in `output`.

use std::io;
use std::sync::Arc;

use evdev::{AbsoluteAxisCode, EventType, InputEvent, RelativeAxisCode};
use tokio::sync::watch;
use tokio::time::{Instant, sleep};
use tracing::warn;

use super::kde::Place;
use super::uinput::Axis;
use crate::config::{Aim, Key, Wheel};
use crate::dial::Grip;
use crate::wheel::{AFTER, PATIENCE, Task, Way, direction};

const STICK: i32 = 32767;
const TRIGGER: i32 = 255;
/// KWin divides all screens together into this many parts, for a device with these axes.
const PARTS: i32 = 65536;

/// Across all screens.
pub const CURSOR_AXES: [(AbsoluteAxisCode, Axis); 2] = {
    let axis = Axis { min: 0, max: PARTS - 1, fuzz: 0, flat: 0 };
    [(AbsoluteAxisCode::ABS_X, axis), (AbsoluteAxisCode::ABS_Y, axis)]
};

/// As the driver of the kernel for these controllers has them.
pub const GAMEPAD_AXES: [(AbsoluteAxisCode, Axis); 8] = {
    let stick = Axis { min: -STICK - 1, max: STICK, fuzz: 16, flat: 128 };
    let trigger = Axis { min: 0, max: TRIGGER, fuzz: 0, flat: 0 };
    let cross = Axis { min: -1, max: 1, fuzz: 0, flat: 0 };
    [
        (AbsoluteAxisCode::ABS_X, stick),
        (AbsoluteAxisCode::ABS_Y, stick),
        (AbsoluteAxisCode::ABS_RX, stick),
        (AbsoluteAxisCode::ABS_RY, stick),
        (AbsoluteAxisCode::ABS_Z, trigger),
        (AbsoluteAxisCode::ABS_RZ, trigger),
        (AbsoluteAxisCode::ABS_HAT0X, cross),
        (AbsoluteAxisCode::ABS_HAT0Y, cross),
    ]
};

/// Those that are not axes.
pub fn gamepad_buttons() -> Vec<Key> {
    Wheel::GAMEPAD.into_iter().filter(|key| axis_of(*key).is_none()).collect()
}

/// For a button that is an axis, and how far that goes.
fn axis_of(hold: Key) -> Option<(AbsoluteAxisCode, i32)> {
    Some(match hold {
        Key::BTN_TL2 => (AbsoluteAxisCode::ABS_Z, TRIGGER),
        Key::BTN_TR2 => (AbsoluteAxisCode::ABS_RZ, TRIGGER),
        Key::BTN_DPAD_UP => (AbsoluteAxisCode::ABS_HAT0Y, -1),
        Key::BTN_DPAD_DOWN => (AbsoluteAxisCode::ABS_HAT0Y, 1),
        Key::BTN_DPAD_LEFT => (AbsoluteAxisCode::ABS_HAT0X, -1),
        Key::BTN_DPAD_RIGHT => (AbsoluteAxisCode::ABS_HAT0X, 1),
        _ => return None,
    })
}

/// The virtual devices.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Device {
    /// The one for keys and the mouse, which is always there.
    Keys,
    Cursor,
    Gamepad,
}

type Send = dyn Fn(Device, &[InputEvent]) -> io::Result<()> + std::marker::Send + Sync;

/// At most one wheel, and what is still to do after it.
pub struct Grips {
    send: Arc<Send>,
    places: Option<watch::Receiver<Option<Place>>>,
    open: Option<Open>,
    back: Option<Back>,
}

struct Open {
    wheel: Wheel,
    has_pointed: bool,
    mouse: Option<Way>,
}

/// What puts the stick or the mouse back.
struct Back {
    device: Device,
    events: [InputEvent; 2],
    task: Task,
}

impl Grips {
    /// `send` gets the events that belong together.
    pub fn new(
        send: impl Fn(Device, &[InputEvent]) -> io::Result<()> + std::marker::Send + Sync + 'static,
    ) -> Self {
        Self { send: Arc::new(send), places: None, open: None, back: None }
    }

    /// Where the cursor points around from now on.
    pub fn follow(&mut self, places: watch::Receiver<Option<Place>>) {
        self.places = Some(places);
    }

    /// Must be called within a Tokio runtime.
    pub fn perform(&mut self, grip: Grip) -> io::Result<()> {
        match grip {
            Grip::Open(wheel) => self.open(wheel),
            Grip::Point(degrees) => self.point(degrees),
            Grip::Close => self.close(),
        }
    }

    fn open(&mut self, wheel: Wheel) -> io::Result<()> {
        self.close()?;
        if let Some(Back { device, events, task }) = self.back.take()
            && !task.is_finished()
        {
            (self.send)(device, &events)?;
        }
        self.open = Some(Open { wheel, has_pointed: false, mouse: None });
        self.hold(wheel, true)
    }

    fn point(&mut self, degrees: f64) -> io::Result<()> {
        let Some(open) = &mut self.open else { return Ok(()) };
        let Wheel { aim, reach, .. } = open.wheel;
        let is_first = !std::mem::replace(&mut open.has_pointed, true);
        match aim {
            Aim::Cursor => {
                let place = self.places.as_ref().and_then(|places| *places.borrow());
                let (x, y) = axes_of(place, degrees, reach);
                if is_first {
                    // The kernel leaves out places that have not changed since the last time, but
                    // something else can have moved the cursor.
                    (self.send)(Device::Cursor, &cursor((x ^ 1, y ^ 1)))?;
                }
                (self.send)(Device::Cursor, &cursor((x, y)))
            }
            Aim::Mouse => {
                let (x, y) = direction(degrees);
                let to = (x * reach, y * reach);
                match &open.mouse {
                    Some(way) => way.turn(to),
                    None => {
                        let send = self.send.clone();
                        open.mouse = Some(Way::start(to, reach, move |step| {
                            send(Device::Keys, &movement(step.by))
                        }));
                    }
                }
                Ok(())
            }
            Aim::RightStick | Aim::LeftStick => {
                (self.send)(Device::Gamepad, &stick(aim, direction(degrees)))
            }
        }
    }

    /// Releases the button, if one is held. The rest of the touch then does nothing.
    pub fn close(&mut self) -> io::Result<()> {
        let Some(Open { wheel, has_pointed, mouse }) = self.open.take() else { return Ok(()) };
        let (x, y) = mouse.map(Way::end).unwrap_or_default();
        if has_pointed && wheel.aim.is_stick() {
            self.put_back(Device::Gamepad, stick(wheel.aim, (0.0, 0.0)));
        } else if wheel.back && (x, y) != (0, 0) {
            self.put_back(Device::Keys, movement((-x, -y)));
        }
        self.hold(wheel, false)
    }

    fn put_back(&mut self, device: Device, events: [InputEvent; 2]) {
        let send = self.send.clone();
        let start = Instant::now();
        let task = Task::start(async move {
            sleep(AFTER).await;
            if device == Device::Keys && start.elapsed() > PATIENCE {
                return;
            }
            if let Err(error) = send(device, &events) {
                warn!("cannot put the stick or the mouse back: {error}");
            }
        });
        self.back = Some(Back { device, events, task });
    }

    /// For when this device goes, or, for the mouse, when the user has left the screen. What it
    /// held, the kernel releases.
    pub fn forget(&mut self, device: Device) {
        self.back.take_if(|back| back.device == device);
    }

    fn hold(&self, wheel: Wheel, down: bool) -> io::Result<()> {
        let device = if wheel.holds_gamepad() { Device::Gamepad } else { Device::Keys };
        let event = match axis_of(wheel.hold) {
            Some((axis, end)) if device == Device::Gamepad => {
                InputEvent::new(EventType::ABSOLUTE.0, axis.0, if down { end } else { 0 })
            }
            _ => InputEvent::new(EventType::KEY.0, wheel.hold.code(), down.into()),
        };
        (self.send)(device, &[event])
    }
}

/// Where the cursor is on the axes of its device, in this direction from the middle of the window.
/// Without a place, that is the middle of all screens, and their size is only assumed.
pub fn axes_of(place: Option<Place>, degrees: f64, reach: f64) -> (i32, i32) {
    const SCREENS: (f64, f64) = (1920.0, 1080.0);
    let Place { middle, screens } =
        place.unwrap_or(Place { middle: (SCREENS.0 / 2.0, SCREENS.1 / 2.0), screens: SCREENS });
    let (x, y) = direction(degrees);
    let on_axis = |middle: f64, way: f64, side: f64| {
        let part = (middle + way * reach) / side * f64::from(PARTS);
        part.round().clamp(0.0, f64::from(PARTS - 1)) as i32
    };
    (on_axis(middle.0, x, screens.0), on_axis(middle.1, y, screens.1))
}

fn cursor((x, y): (i32, i32)) -> [InputEvent; 2] {
    [absolute(AbsoluteAxisCode::ABS_X, x), absolute(AbsoluteAxisCode::ABS_Y, y)]
}

fn movement((x, y): (i32, i32)) -> [InputEvent; 2] {
    let event =
        |axis: RelativeAxisCode, value| InputEvent::new(EventType::RELATIVE.0, axis.0, value);
    [event(RelativeAxisCode::REL_X, x), event(RelativeAxisCode::REL_Y, y)]
}

fn stick(aim: Aim, (x, y): (f64, f64)) -> [InputEvent; 2] {
    let (right, down) = match aim {
        Aim::LeftStick => (AbsoluteAxisCode::ABS_X, AbsoluteAxisCode::ABS_Y),
        _ => (AbsoluteAxisCode::ABS_RX, AbsoluteAxisCode::ABS_RY),
    };
    let value = |part: f64| (part * f64::from(STICK)).round() as i32;
    [absolute(right, value(x)), absolute(down, value(y))]
}

fn absolute(axis: AbsoluteAxisCode, value: i32) -> InputEvent {
    InputEvent::new(EventType::ABSOLUTE.0, axis.0, value)
}
