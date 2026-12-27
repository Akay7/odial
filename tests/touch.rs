//! Following one finger. Both trackers have the same rules: the one for the events of the kernel
//! of Linux, and the one for reports with all contacts.

use odial::contacts::{Contact, ContactTracker};
use odial::touch::{Point, Touch};

/// Its number and its position. The number stays the same until the finger lifts.
type Finger = (i32, i32, i32);

fn point(x: i32, y: i32) -> Point {
    Point { x: x.into(), y: y.into() }
}

fn down(x: i32, y: i32) -> Touch {
    Touch::Down(point(x, y))
}

/// A touchpad with the tracker that follows it.
trait Pad: Sized {
    /// Nobody touches it.
    fn new() -> Self;

    /// The tracker starts while these fingers are down.
    fn touched(fingers: &[Finger]) -> Self;

    /// All fingers that are down now.
    fn frame(&mut self, fingers: &[Finger]) -> Vec<Touch>;

    /// Something is missing, and meanwhile the fingers have become these.
    fn lose(&mut self, fingers: &[Finger]) -> Vec<Touch>;
}

struct Contacts(ContactTracker);

impl Pad for Contacts {
    fn new() -> Self {
        let mut pad = Self::touched(&[]);
        assert_eq!(pad.frame(&[]), []);
        pad
    }

    fn touched(_fingers: &[Finger]) -> Self {
        Self(ContactTracker::new())
    }

    fn frame(&mut self, fingers: &[Finger]) -> Vec<Touch> {
        let contact =
            |&(id, x, y): &Finger| Contact { id: id as u32, position: point(x, y), is_down: true };
        let contacts: Vec<_> = fingers.iter().map(contact).collect();
        self.0.follow(&contacts).into_iter().collect()
    }

    fn lose(&mut self, _fingers: &[Finger]) -> Vec<Touch> {
        self.0.lose().into_iter().collect()
    }
}

/// Runs the functions as tests of both trackers.
macro_rules! for_both {
    ($($name:ident,)*) => {
        mod contacts {
            $(#[test] fn $name() { super::$name::<super::Contacts>(); })*
        }

        #[cfg(target_os = "linux")]
        mod events {
            $(#[test] fn $name() { super::$name::<super::linux::Events>(); })*
        }
    };
}

for_both! {
    touch_move_and_lift,
    a_resting_finger_reports_nothing,
    a_second_finger_cancels_until_all_fingers_lift,
    fingers_landing_together_are_ignored,
    a_finger_that_stays_after_two_is_ignored_at_once,
    another_finger_taking_over_in_one_frame_is_not_a_movement,
    a_finger_still_down_after_a_loss_is_ignored,
    a_loss_without_a_touch_reports_nothing,
    a_finger_present_at_startup_is_ignored,
}

fn touch_move_and_lift<P: Pad>() {
    let mut pad = P::new();
    assert_eq!(pad.frame(&[(1, 10, 20)]), [down(10, 20)]);
    assert_eq!(pad.frame(&[(1, 11, 21)]), [Touch::Move(point(11, 21))]);
    assert_eq!(pad.frame(&[(1, 11, 22)]), [Touch::Move(point(11, 22))]);
    assert_eq!(pad.frame(&[]), [Touch::Up]);
    assert_eq!(pad.frame(&[]), []);
    assert_eq!(pad.frame(&[(2, 30, 20)]), [down(30, 20)]);
}

fn a_resting_finger_reports_nothing<P: Pad>() {
    let mut pad = P::new();
    pad.frame(&[(1, 10, 20)]);
    assert_eq!(pad.frame(&[(1, 10, 20)]), []);
    assert_eq!(pad.frame(&[(1, 11, 20)]), [Touch::Move(point(11, 20))]);
    assert_eq!(pad.frame(&[(1, 11, 20)]), []);
}

fn a_second_finger_cancels_until_all_fingers_lift<P: Pad>() {
    let mut pad = P::new();
    pad.frame(&[(1, 10, 20)]);
    assert_eq!(pad.frame(&[(1, 12, 20), (2, 500, 600)]), [Touch::Cancel]);
    assert_eq!(pad.frame(&[(1, 13, 20), (2, 500, 600)]), []);
    assert_eq!(pad.frame(&[(1, 14, 20)]), []);
    assert_eq!(pad.frame(&[(1, 15, 20)]), []);
    assert_eq!(pad.frame(&[]), []);
    assert_eq!(pad.frame(&[(3, 1, 2)]), [down(1, 2)]);
}

fn fingers_landing_together_are_ignored<P: Pad>() {
    for count in 2..=5 {
        let mut pad = P::new();
        let fingers: Vec<_> = (1..=count).map(|id| (id, 10 * id, 20)).collect();
        assert_eq!(pad.frame(&fingers), [], "{count} fingers");
        assert_eq!(pad.frame(&[(1, 11, 20)]), []);
        assert_eq!(pad.frame(&[]), []);
        assert_eq!(pad.frame(&[(6, 1, 2)]), [down(1, 2)]);
    }
}

fn a_finger_that_stays_after_two_is_ignored_at_once<P: Pad>() {
    let mut pad = P::new();
    pad.frame(&[(1, 10, 20)]);
    assert_eq!(pad.frame(&[(1, 10, 20), (2, 500, 600)]), [Touch::Cancel]);
    assert_eq!(pad.frame(&[(2, 500, 600)]), []);
}

fn another_finger_taking_over_in_one_frame_is_not_a_movement<P: Pad>() {
    let mut pad = P::new();
    pad.frame(&[(1, 10, 20)]);
    assert_eq!(pad.frame(&[(2, 900, 700)]), [Touch::Cancel]);
    assert_eq!(pad.frame(&[(2, 901, 700)]), []);
    pad.frame(&[]);
    assert_eq!(pad.frame(&[(3, 1, 2)]), [down(1, 2)]);
}

fn a_finger_still_down_after_a_loss_is_ignored<P: Pad>() {
    let mut pad = P::new();
    pad.frame(&[(1, 10, 20)]);
    assert_eq!(pad.lose(&[(1, 90, 91)]), [Touch::Cancel]);
    assert_eq!(pad.frame(&[(1, 92, 91)]), []);
    assert_eq!(pad.frame(&[]), []);
    assert_eq!(pad.frame(&[(2, 1, 2)]), [down(1, 2)]);
}

fn a_loss_without_a_touch_reports_nothing<P: Pad>() {
    let mut pad = P::new();
    assert_eq!(pad.lose(&[]), []);
    assert_eq!(pad.frame(&[]), []);
    assert_eq!(pad.frame(&[(1, 1, 2)]), [down(1, 2)]);
}

fn a_finger_present_at_startup_is_ignored<P: Pad>() {
    let mut pad = P::touched(&[(1, 7, 8)]);
    assert_eq!(pad.frame(&[(1, 50, 60)]), []);
    assert_eq!(pad.frame(&[]), []);
    assert_eq!(pad.frame(&[(2, 51, 61)]), [down(51, 61)]);
}

/// What only the events of the kernel have.
#[cfg(target_os = "linux")]
mod linux {
    use evdev::{AbsoluteAxisCode as Abs, EventType, InputEvent, KeyCode, SynchronizationCode};
    use odial::linux::touch::{PadState, TouchTracker};
    use odial::touch::{Point, Touch};

    use super::{Finger, Pad, point};

    const TOUCH: KeyCode = KeyCode::BTN_TOUCH;
    const ONE: KeyCode = KeyCode::BTN_TOOL_FINGER;
    /// Which one is on tells the number of fingers.
    const TOOLS: [KeyCode; 5] = [
        ONE,
        KeyCode::BTN_TOOL_DOUBLETAP,
        KeyCode::BTN_TOOL_TRIPLETAP,
        KeyCode::BTN_TOOL_QUADTAP,
        KeyCode::BTN_TOOL_QUINTTAP,
    ];

    fn key(code: KeyCode, value: i32) -> InputEvent {
        InputEvent::new(EventType::KEY.0, code.0, value)
    }

    fn x(value: i32) -> InputEvent {
        InputEvent::new(EventType::ABSOLUTE.0, Abs::ABS_X.0, value)
    }

    fn y(value: i32) -> InputEvent {
        InputEvent::new(EventType::ABSOLUTE.0, Abs::ABS_Y.0, value)
    }

    fn finger(id: i32) -> InputEvent {
        InputEvent::new(EventType::ABSOLUTE.0, Abs::ABS_MT_TRACKING_ID.0, id)
    }

    /// Sends the events that the kernel would: only what has changed.
    pub struct Events {
        tracker: TouchTracker,
        fingers: Vec<Finger>,
    }

    impl Events {
        /// Sends the events followed by the end of the frame.
        fn send(&mut self, events: &[InputEvent]) -> Vec<Touch> {
            let end =
                InputEvent::new(EventType::SYNCHRONIZATION.0, SynchronizationCode::SYN_REPORT.0, 0);
            events.iter().chain([&end]).filter_map(|event| self.tracker.handle(*event)).collect()
        }

        fn lose_events(&mut self) -> Option<Touch> {
            self.tracker.handle(InputEvent::new(
                EventType::SYNCHRONIZATION.0,
                SynchronizationCode::SYN_DROPPED.0,
                0,
            ))
        }

        fn resync(&mut self, touched: bool, position: Point) {
            self.tracker.resync(PadState { touched, position });
        }
    }

    impl Pad for Events {
        fn new() -> Self {
            Self::touched(&[])
        }

        fn touched(fingers: &[Finger]) -> Self {
            let position = fingers.first().map_or(point(7, 8), |&(_, x, y)| point(x, y));
            let pad = PadState { touched: !fingers.is_empty(), position };
            Self { tracker: TouchTracker::new(pad), fingers: fingers.to_vec() }
        }

        fn frame(&mut self, fingers: &[Finger]) -> Vec<Touch> {
            let before = std::mem::replace(&mut self.fingers, fingers.to_vec());
            let has = |fingers: &[Finger], id| fingers.iter().any(|finger| finger.0 == id);
            let mut events = Vec::new();
            events.extend(before.iter().filter(|old| !has(fingers, old.0)).map(|_| finger(-1)));
            let new = fingers.iter().filter(|new| !has(&before, new.0));
            events.extend(new.map(|new| finger(new.0)));
            if before.is_empty() != fingers.is_empty() {
                events.push(key(TOUCH, i32::from(!fingers.is_empty())));
            }
            if before.len() != fingers.len() {
                let tool = |count: usize| count.checked_sub(1).map(|index| TOOLS[index]);
                events.extend(tool(before.len()).map(|tool| key(tool, 0)));
                events.extend(tool(fingers.len()).map(|tool| key(tool, 1)));
            }
            // The position is the one of the oldest finger.
            if let Some(&(_, new_x, new_y)) = fingers.first() {
                let old = before.first();
                events.extend((old.map(|old| old.1) != Some(new_x)).then(|| x(new_x)));
                events.extend((old.map(|old| old.2) != Some(new_y)).then(|| y(new_y)));
            }
            self.send(&events)
        }

        fn lose(&mut self, fingers: &[Finger]) -> Vec<Touch> {
            let touch = self.lose_events();
            let position = fingers.first().map_or(point(7, 8), |&(_, x, y)| point(x, y));
            self.resync(!fingers.is_empty(), position);
            self.fingers = fingers.to_vec();
            touch.into_iter().collect()
        }
    }

    #[test]
    fn unchanged_coordinates_are_remembered() {
        let mut pad = Events::new();
        let down = [key(TOUCH, 1), key(ONE, 1)];
        let lift = [finger(-1), key(TOUCH, 0), key(ONE, 0)];
        assert_eq!(pad.send(&down), [Touch::Down(point(7, 8))]);
        pad.send(&lift);
        pad.send(&[finger(1), key(TOUCH, 1), key(ONE, 1), x(10), y(20)]);
        pad.send(&lift);
        let down = [key(TOUCH, 1), key(ONE, 1), x(30)];
        assert_eq!(pad.send(&down), [Touch::Down(point(30, 20))]);
    }

    #[test]
    fn events_are_not_trusted_before_the_state_is_read_again() {
        let mut pad = Events::new();
        pad.frame(&[(1, 10, 20)]);
        assert!(!pad.tracker.lost_events());
        assert_eq!(pad.lose_events(), Some(Touch::Cancel));
        assert!(pad.tracker.lost_events());
        let down = [finger(1), key(TOUCH, 1), key(ONE, 1), x(50), y(60)];
        assert_eq!(pad.send(&down), []);
        pad.resync(false, point(90, 91));
        assert!(!pad.tracker.lost_events());
        let down = [key(TOUCH, 1), key(ONE, 1)];
        assert_eq!(pad.send(&down), [Touch::Down(point(90, 91))]);
    }
}
