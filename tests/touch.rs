#![cfg(target_os = "linux")]

use evdev::{AbsoluteAxisCode as Abs, EventType, InputEvent, KeyCode, SynchronizationCode};
use odial::linux::touch::{PadState, TouchTracker};
use odial::touch::{Point, Touch};

const TOUCH: KeyCode = KeyCode::BTN_TOUCH;
const ONE: KeyCode = KeyCode::BTN_TOOL_FINGER;
const TWO: KeyCode = KeyCode::BTN_TOOL_DOUBLETAP;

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

fn point(x: i32, y: i32) -> Point {
    Point { x: x.into(), y: y.into() }
}

struct Pad(TouchTracker);

impl Pad {
    fn new() -> Self {
        Self(TouchTracker::new(PadState { touched: false, position: point(7, 8) }))
    }

    fn touched() -> Self {
        Self(TouchTracker::new(PadState { touched: true, position: point(7, 8) }))
    }

    fn lose_events(&mut self) -> Option<Touch> {
        self.0.handle(InputEvent::new(
            EventType::SYNCHRONIZATION.0,
            SynchronizationCode::SYN_DROPPED.0,
            0,
        ))
    }

    fn resync(&mut self, touched: bool, position: Point) {
        self.0.resync(PadState { touched, position });
    }

    /// Sends the events followed by the end of the frame.
    fn frame(&mut self, events: &[InputEvent]) -> Vec<Touch> {
        let end =
            InputEvent::new(EventType::SYNCHRONIZATION.0, SynchronizationCode::SYN_REPORT.0, 0);
        events.iter().chain([&end]).filter_map(|event| self.0.handle(*event)).collect()
    }

    fn down(&mut self, px: i32, py: i32) -> Vec<Touch> {
        self.frame(&[finger(1), key(TOUCH, 1), key(ONE, 1), x(px), y(py)])
    }

    fn lift(&mut self) -> Vec<Touch> {
        self.frame(&[finger(-1), key(TOUCH, 0), key(ONE, 0)])
    }
}

#[test]
fn touch_move_and_lift() {
    let mut pad = Pad::new();
    assert_eq!(pad.down(10, 20), [Touch::Down(point(10, 20))]);
    assert_eq!(pad.frame(&[x(11), y(21)]), [Touch::Move(point(11, 21))]);
    assert_eq!(pad.frame(&[y(22)]), [Touch::Move(point(11, 22))]);
    assert_eq!(pad.lift(), [Touch::Up]);
}

#[test]
fn unchanged_coordinates_are_remembered() {
    let mut pad = Pad::new();
    assert_eq!(pad.frame(&[key(TOUCH, 1), key(ONE, 1)]), [Touch::Down(point(7, 8))]);
    pad.lift();
    pad.down(10, 20);
    pad.lift();
    assert_eq!(pad.frame(&[key(TOUCH, 1), key(ONE, 1), x(30)]), [Touch::Down(point(30, 20))]);
}

#[test]
fn a_resting_finger_reports_nothing() {
    let mut pad = Pad::new();
    pad.down(10, 20);
    assert_eq!(pad.frame(&[]), []);
    assert_eq!(pad.frame(&[x(10)]), []);
    pad.frame(&[x(11)]);
    assert_eq!(pad.frame(&[]), []);
}

#[test]
fn a_second_finger_cancels_until_all_fingers_lift() {
    let mut pad = Pad::new();
    pad.down(10, 20);
    assert_eq!(pad.frame(&[key(ONE, 0), key(TWO, 1), x(12)]), [Touch::Cancel]);
    assert_eq!(pad.frame(&[x(13)]), []);
    assert_eq!(pad.frame(&[key(TWO, 0), key(ONE, 1), x(14)]), []);
    assert_eq!(pad.frame(&[x(15)]), []);
    assert_eq!(pad.lift(), []);
    assert_eq!(pad.down(1, 2), [Touch::Down(point(1, 2))]);
}

#[test]
fn fingers_landing_together_are_ignored() {
    for tool in
        [TWO, KeyCode::BTN_TOOL_TRIPLETAP, KeyCode::BTN_TOOL_QUADTAP, KeyCode::BTN_TOOL_QUINTTAP]
    {
        let mut pad = Pad::new();
        assert_eq!(pad.frame(&[key(TOUCH, 1), key(tool, 1), x(10), y(20)]), []);
        assert_eq!(pad.frame(&[key(tool, 0), key(ONE, 1), x(11)]), []);
        assert_eq!(pad.lift(), []);
    }
}

#[test]
fn a_finger_that_stays_after_two_is_ignored_at_once() {
    let mut pad = Pad::new();
    pad.down(10, 20);
    assert_eq!(pad.frame(&[key(ONE, 0), key(TWO, 1)]), [Touch::Cancel]);
    assert_eq!(pad.frame(&[key(TWO, 0), key(ONE, 1)]), []);
}

#[test]
fn another_finger_taking_over_in_one_frame_is_not_a_movement() {
    let mut pad = Pad::new();
    pad.down(10, 20);
    assert_eq!(pad.frame(&[finger(-1), finger(2), x(900), y(700)]), [Touch::Cancel]);
    assert_eq!(pad.frame(&[x(901)]), []);
    pad.lift();
    assert_eq!(pad.down(1, 2), [Touch::Down(point(1, 2))]);
}

#[test]
fn losing_events_cancels_the_touch() {
    let mut pad = Pad::new();
    pad.down(10, 20);
    assert!(!pad.0.lost_events());
    assert_eq!(pad.lose_events(), Some(Touch::Cancel));
    assert!(pad.0.lost_events());
    assert_eq!(pad.down(50, 60), [], "events are not trusted before the state is re-read");
    pad.resync(false, point(90, 91));
    assert!(!pad.0.lost_events());
    assert_eq!(pad.frame(&[key(TOUCH, 1), key(ONE, 1)]), [Touch::Down(point(90, 91))]);
}

#[test]
fn a_finger_still_down_after_losing_events_is_ignored() {
    let mut pad = Pad::new();
    pad.down(10, 20);
    pad.lose_events();
    pad.resync(true, point(90, 91));
    assert_eq!(pad.frame(&[x(92)]), []);
    assert_eq!(pad.lift(), []);
    assert_eq!(pad.down(1, 2), [Touch::Down(point(1, 2))]);
}

#[test]
fn losing_events_without_a_touch_reports_nothing() {
    let mut pad = Pad::new();
    assert_eq!(pad.lose_events(), None);
}

#[test]
fn a_finger_present_at_startup_is_ignored() {
    let mut pad = Pad::touched();
    assert_eq!(pad.frame(&[x(50), y(60)]), []);
    assert_eq!(pad.lift(), []);
    assert_eq!(pad.down(51, 61), [Touch::Down(point(51, 61))]);
}
