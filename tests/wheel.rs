#![cfg(target_os = "linux")]

//! The button that stays down for the radial menu of an app or game, and what points in it.

use std::io;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use evdev::{AbsoluteAxisCode as Abs, EventType, InputEvent, RelativeAxisCode as Rel};
use odial::config::{Aim, Key, Wheel};
use odial::dial::Grip;
use odial::linux::kde::Place;
use odial::linux::wheel::{Device, Grips, axes_of, stride};
use tokio::sync::watch;

const HERE: Place = Place { middle: (720.0, 450.0), screens: (1440.0, 900.0) };

fn wheel(hold: Key, aim: Aim) -> Wheel {
    Wheel { hold, aim, reach: 150.0, back: false }
}

type Sent = Arc<Mutex<Vec<(Device, Vec<InputEvent>)>>>;

struct Rig {
    sent: Sent,
    grips: Grips,
    places: watch::Sender<Option<Place>>,
}

impl Rig {
    fn new() -> Self {
        let sent = Sent::default();
        let log = sent.clone();
        let mut grips = Grips::new(move |device, events: &[InputEvent]| {
            log.lock().unwrap().push((device, events.to_vec()));
            Ok(())
        });
        let (places, receiver) = watch::channel(Some(HERE));
        grips.follow(receiver);
        Self { sent, grips, places }
    }

    fn open(&mut self, hold: Key, aim: Aim) {
        self.grips.perform(Grip::Open(wheel(hold, aim))).unwrap();
    }

    fn point(&mut self, degrees: f64) {
        self.grips.perform(Grip::Point(degrees)).unwrap();
    }

    fn close(&mut self) {
        self.grips.perform(Grip::Close).unwrap();
    }

    /// What was sent since the last call, in short words.
    fn take(&self) -> Vec<String> {
        let sent = std::mem::take(&mut *self.sent.lock().unwrap());
        sent.into_iter()
            .map(|(device, events)| {
                let events: Vec<_> = events.iter().map(short).collect();
                format!("{device:?}: {}", events.join(" "))
            })
            .collect()
    }

    /// Where all movements of the mouse lead together.
    fn way(&self) -> (i32, i32) {
        let mut way = (0, 0);
        for (device, events) in std::mem::take(&mut *self.sent.lock().unwrap()) {
            for event in events.iter().filter(|event| event.event_type() == EventType::RELATIVE) {
                assert_eq!(device, Device::Keys);
                let side = if event.code() == Rel::REL_X.0 { &mut way.0 } else { &mut way.1 };
                *side += event.value();
            }
        }
        way
    }
}

fn short(event: &InputEvent) -> String {
    let code = event.code();
    let name = match event.event_type() {
        EventType::KEY => Key::from_code(code).unwrap().name().to_owned(),
        EventType::ABSOLUTE => format!("{:?}", Abs(code)),
        _ => format!("{:?}", Rel(code)),
    };
    format!("{name}={}", event.value())
}

async fn wait(milliseconds: u64) {
    tokio::time::sleep(Duration::from_millis(milliseconds)).await;
}

// Keys and the cursor

#[tokio::test(start_paused = true)]
async fn a_key_is_held_while_the_cursor_points() {
    let mut rig = Rig::new();
    rig.open(Key::KEY_TAB, Aim::Cursor);
    assert_eq!(rig.take(), ["Keys: KEY_TAB=1"]);
    rig.point(90.0);
    // First a little beside it: the kernel leaves out places that have not changed, but something
    // else can have moved the cursor.
    let place = "Cursor: ABS_X=39595 ABS_Y=32768";
    assert_eq!(rig.take(), ["Cursor: ABS_X=39594 ABS_Y=32769", place]);
    rig.point(0.0);
    assert_eq!(rig.take(), ["Cursor: ABS_X=32768 ABS_Y=21845"]);
    rig.close();
    wait(500).await;
    assert_eq!(rig.take(), ["Keys: KEY_TAB=0"]);
}

#[test]
fn the_cursor_is_around_the_middle_of_the_window() {
    // In units of the desktop, as KWin reads it.
    let at = |place: Option<Place>, degrees, reach| {
        let (x, y) = axes_of(place, degrees, reach);
        let screens = place.map_or((1000.0, 1000.0), |place| place.screens);
        ((f64::from(x) / 65536.0 * screens.0).round(), (f64::from(y) / 65536.0 * screens.1).round())
    };
    assert_eq!(at(Some(HERE), 0.0, 150.0), (720.0, 300.0));
    assert_eq!(at(Some(HERE), 90.0, 150.0), (870.0, 450.0));
    assert_eq!(at(Some(HERE), 180.0, 150.0), (720.0, 600.0));
    assert_eq!(at(Some(HERE), 270.0, 150.0), (570.0, 450.0));
    assert_eq!(at(Some(HERE), 45.0, 100.0), (791.0, 379.0));
    // The right one of two screens, of which one is higher.
    let right = Place { middle: (1440.0 + 960.0, 540.0), screens: (3360.0, 1080.0) };
    assert_eq!(at(Some(right), 270.0, 150.0), (2250.0, 540.0));
    // It cannot leave the screens.
    let edge = Place { middle: (20.0, 880.0), ..HERE };
    assert_eq!(at(Some(edge), 270.0, 150.0), (0.0, 880.0));
    assert_eq!(at(Some(edge), 180.0, 150.0).0, 20.0);
    assert!(at(Some(edge), 180.0, 150.0).1 <= 900.0);
    assert!(axes_of(Some(edge), 180.0, 150.0).1 <= 65535);
    // The size is not known either, but the middle is.
    assert_eq!(axes_of(None, 90.0, 150.0).1, 32768);
}

#[tokio::test(start_paused = true)]
async fn the_cursor_uses_the_place_that_the_window_has_by_then() {
    let mut rig = Rig::new();
    rig.open(Key::KEY_TAB, Aim::Cursor);
    rig.places.send_replace(Some(Place { middle: (360.0, 225.0), ..HERE }));
    rig.take();
    rig.point(0.0);
    assert!(rig.take()[1].starts_with("Cursor: ABS_X=16384 "));
}

// The mouse

#[test]
fn the_mouse_gets_to_every_side_in_small_steps() {
    let mut at = (0, 0);
    for to in [(0.0, -150.0), (150.0, 0.0), (-106.0, 106.0), (0.4, 0.4)] {
        for _ in 0..40 {
            let step = stride(at, to, 12.0);
            assert!(f64::from(step.0).hypot(f64::from(step.1)) <= 13.0, "{step:?}");
            at = (at.0 + step.0, at.1 + step.1);
        }
        assert_eq!((f64::from(at.0), f64::from(at.1)), (to.0.round(), to.1.round()));
        assert_eq!(stride(at, to, 12.0), (0, 0), "it stays there");
    }
}

#[tokio::test(start_paused = true)]
async fn the_mouse_ends_where_it_began_however_fast_the_finger_was() {
    let mut rig = Rig::new();
    rig.open(Key::BTN_MIDDLE, Aim::Mouse);
    assert_eq!(rig.take(), ["Keys: BTN_MIDDLE=1"]);
    rig.point(90.0);
    wait(300).await;
    assert_eq!(rig.way(), (150, 0));
    for (step, pause) in [(10, 9), (40, 1), (90, 30)] {
        for degrees in (90..=360 + 90).step_by(step) {
            rig.point(f64::from(degrees));
            wait(pause).await;
        }
    }
    wait(300).await;
    assert_eq!(rig.way(), (0, 0));
    rig.point(180.0);
    wait(300).await;
    assert_eq!(rig.way(), (-150, 150));
}

#[tokio::test(start_paused = true)]
async fn the_mouse_arrives_soon_however_far_it_goes() {
    for reach in [10.0, 150.0, 300.0, 2000.0] {
        let mut rig = Rig::new();
        let wheel = Wheel { reach, ..wheel(Key::BTN_MIDDLE, Aim::Mouse) };
        rig.grips.perform(Grip::Open(wheel)).unwrap();
        rig.point(90.0);
        wait(100).await;
        assert_eq!(rig.way(), (reach as i32, 0));
        rig.point(270.0);
        wait(200).await;
        assert_eq!(rig.way(), (-2 * reach as i32, 0));
    }
}

#[tokio::test(start_paused = true)]
async fn the_mouse_does_not_go_on_after_odial_was_stopped_for_a_while() {
    let mut rig = Rig::new();
    rig.open(Key::BTN_MIDDLE, Aim::Mouse);
    rig.point(90.0);
    wait(20).await;
    rig.take();
    // Somebody else can be at the screen by now, and only the next effect asks for that.
    tokio::time::advance(Duration::from_secs(2)).await;
    wait(300).await;
    assert!(rig.take().is_empty());
    rig.point(90.0);
    wait(300).await;
    assert!(rig.way().0 > 0, "it goes on with the next one");
}

#[tokio::test(start_paused = true)]
async fn the_mouse_stops_with_the_button() {
    let mut rig = Rig::new();
    rig.open(Key::BTN_MIDDLE, Aim::Mouse);
    rig.point(90.0);
    wait(20).await;
    rig.take();
    rig.close();
    wait(300).await;
    assert_eq!(rig.take(), ["Keys: BTN_MIDDLE=0"]);
    // The next wheel begins in the middle again.
    rig.open(Key::BTN_MIDDLE, Aim::Mouse);
    rig.point(0.0);
    wait(300).await;
    assert_eq!(rig.way(), (0, -150));
}

/// Points to the right for so long, and lifts.
async fn use_menu_at_cursor(rig: &mut Rig, milliseconds: u64) {
    let wheel = Wheel { back: true, ..wheel(Key::KEY_Z, Aim::Mouse) };
    rig.grips.perform(Grip::Open(wheel)).unwrap();
    rig.point(90.0);
    wait(milliseconds).await;
    rig.close();
}

#[tokio::test(start_paused = true)]
async fn the_mouse_comes_back_after_the_button() {
    let mut rig = Rig::new();
    use_menu_at_cursor(&mut rig, 300).await;
    assert_eq!(rig.take().last().unwrap(), "Keys: KEY_Z=0");
    wait(50).await;
    assert!(rig.take().is_empty(), "the app still has to see where it points");
    wait(20).await;
    assert_eq!(rig.take(), ["Keys: REL_X=-150 REL_Y=0"]);
    wait(500).await;
    assert!(rig.take().is_empty());
}

#[tokio::test(start_paused = true)]
async fn the_mouse_only_comes_back_as_far_as_it_went() {
    let mut rig = Rig::new();
    use_menu_at_cursor(&mut rig, 20).await;
    wait(500).await;
    assert_eq!(rig.way(), (0, 0));
    // A tap has not moved it.
    use_menu_at_cursor(&mut rig, 0).await;
    wait(500).await;
    assert_eq!(rig.way(), (0, 0));
}

#[tokio::test(start_paused = true)]
async fn the_next_touch_finds_the_mouse_where_it_was() {
    let mut rig = Rig::new();
    use_menu_at_cursor(&mut rig, 300).await;
    rig.take();
    wait(30).await;
    rig.open(Key::KEY_Z, Aim::Mouse);
    assert_eq!(rig.take(), ["Keys: REL_X=-150 REL_Y=0", "Keys: KEY_Z=1"]);
    wait(500).await;
    assert!(rig.take().is_empty(), "the time of the touch before does not count");
}

#[tokio::test(start_paused = true)]
async fn the_mouse_does_not_come_back_for_somebody_else() {
    let mut rig = Rig::new();
    use_menu_at_cursor(&mut rig, 300).await;
    rig.grips.forget(Device::Keys);
    rig.take();
    wait(500).await;
    assert!(rig.take().is_empty(), "the user has left the screen");
    use_menu_at_cursor(&mut rig, 300).await;
    rig.take();
    tokio::time::advance(Duration::from_secs(2)).await;
    wait(500).await;
    assert!(rig.take().is_empty(), "odial was stopped, so they may have left");
}

#[tokio::test(start_paused = true)]
async fn the_mouse_comes_back_without_the_gamepad() {
    let mut rig = Rig::new();
    use_menu_at_cursor(&mut rig, 300).await;
    rig.grips.forget(Device::Gamepad);
    wait(500).await;
    assert_eq!(rig.way(), (0, 0));
}

// The gamepad

#[tokio::test(start_paused = true)]
async fn the_stick_goes_back_after_the_button() {
    let mut rig = Rig::new();
    rig.open(Key::BTN_TL, Aim::RightStick);
    rig.point(90.0);
    rig.close();
    let pushed = "Gamepad: ABS_RX=32767 ABS_RY=0";
    assert_eq!(rig.take(), ["Gamepad: BTN_TL=1", pushed, "Gamepad: BTN_TL=0"]);
    wait(50).await;
    assert!(rig.take().is_empty(), "the game still has to see where it points");
    wait(20).await;
    assert_eq!(rig.take(), ["Gamepad: ABS_RX=0 ABS_RY=0"]);
    wait(500).await;
    assert!(rig.take().is_empty());
}

#[tokio::test(start_paused = true)]
async fn the_stick_goes_back_without_the_mouse() {
    let mut rig = Rig::new();
    rig.open(Key::KEY_Q, Aim::RightStick);
    rig.point(90.0);
    rig.close();
    rig.take();
    rig.grips.forget(Device::Keys);
    wait(100).await;
    assert_eq!(rig.take(), ["Gamepad: ABS_RX=0 ABS_RY=0"]);
}

#[tokio::test(start_paused = true)]
async fn the_next_touch_finds_the_stick_in_its_middle() {
    let mut rig = Rig::new();
    rig.open(Key::BTN_TL, Aim::LeftStick);
    rig.point(180.0);
    rig.close();
    rig.take();
    wait(30).await;
    rig.open(Key::BTN_TL, Aim::RightStick);
    assert_eq!(rig.take(), ["Gamepad: ABS_X=0 ABS_Y=0", "Gamepad: BTN_TL=1"]);
    rig.point(0.0);
    assert_eq!(rig.take(), ["Gamepad: ABS_RX=0 ABS_RY=-32767"]);
    wait(500).await;
    assert!(rig.take().is_empty(), "the time of the touch before does not count");
}

#[tokio::test(start_paused = true)]
async fn a_tap_leaves_the_stick_alone() {
    let mut rig = Rig::new();
    rig.open(Key::BTN_TL, Aim::RightStick);
    rig.close();
    wait(500).await;
    assert_eq!(rig.take(), ["Gamepad: BTN_TL=1", "Gamepad: BTN_TL=0"]);
}

#[tokio::test(start_paused = true)]
async fn some_buttons_of_the_gamepad_are_axes() {
    for (hold, pressed, released) in [
        (Key::BTN_TL2, "ABS_Z=255", "ABS_Z=0"),
        (Key::BTN_TR2, "ABS_RZ=255", "ABS_RZ=0"),
        (Key::BTN_DPAD_UP, "ABS_HAT0Y=-1", "ABS_HAT0Y=0"),
        (Key::BTN_DPAD_DOWN, "ABS_HAT0Y=1", "ABS_HAT0Y=0"),
        (Key::BTN_DPAD_LEFT, "ABS_HAT0X=-1", "ABS_HAT0X=0"),
        (Key::BTN_DPAD_RIGHT, "ABS_HAT0X=1", "ABS_HAT0X=0"),
        (Key::BTN_SOUTH, "BTN_SOUTH=1", "BTN_SOUTH=0"),
    ] {
        let mut rig = Rig::new();
        rig.open(hold, Aim::RightStick);
        rig.close();
        assert_eq!(rig.take(), [pressed, released].map(|event| format!("Gamepad: {event}")));
    }
}

#[tokio::test(start_paused = true)]
async fn a_key_goes_with_a_stick_and_a_gamepad_button_with_the_cursor() {
    let mut rig = Rig::new();
    rig.open(Key::KEY_Q, Aim::LeftStick);
    rig.point(270.0);
    rig.close();
    wait(100).await;
    assert_eq!(
        rig.take(),
        [
            "Keys: KEY_Q=1",
            "Gamepad: ABS_X=-32767 ABS_Y=0",
            "Keys: KEY_Q=0",
            "Gamepad: ABS_X=0 ABS_Y=0",
        ]
    );
    rig.open(Key::BTN_TR, Aim::Cursor);
    rig.point(0.0);
    rig.close();
    let sent = rig.take();
    assert_eq!([&sent[0], sent.last().unwrap()], ["Gamepad: BTN_TR=1", "Gamepad: BTN_TR=0"]);
    assert!(sent[1].starts_with("Cursor: "));
}

#[tokio::test(start_paused = true)]
async fn a_broken_device_is_reported_and_still_released() {
    let sent = Arc::new(Mutex::new(0));
    let count = sent.clone();
    let mut grips = Grips::new(move |_, _: &[InputEvent]| {
        *count.lock().unwrap() += 1;
        Err(io::Error::other("gone"))
    });
    assert!(grips.perform(Grip::Open(wheel(Key::KEY_TAB, Aim::Mouse))).is_err());
    assert!(grips.perform(Grip::Close).is_err());
    assert_eq!(*sent.lock().unwrap(), 2);
    // Nothing is held any more.
    assert!(grips.perform(Grip::Close).is_ok());
    assert!(grips.perform(Grip::Point(0.0)).is_ok());
}
