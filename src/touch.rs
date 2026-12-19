//! Turns kernel input events into single-finger touches.

use evdev::{AbsoluteAxisCode, EventSummary, InputEvent, KeyCode, SynchronizationCode};

/// A position in touchpad units.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Touch {
    Down(Point),
    Move(Point),
    /// The finger lifted.
    Up,
    /// This was not a dial touch after all, or it can no longer be followed.
    Cancel,
}

/// What the touchpad says about itself when asked directly.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PadState {
    pub touched: bool,
    pub position: Point,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum State {
    Idle,
    /// One finger is down; holds the last reported position.
    Single(Point),
    /// Touched, but not by one finger we know from its start. Waiting for a full lift.
    Ignored,
    /// The kernel dropped events. Waiting for `resync`.
    Lost,
}

/// Feed it raw events: `evdev`'s own recovery from dropped events can miss a lift.
pub struct TouchTracker {
    state: State,
    /// The kernel only sends values that changed, so this outlives a touch.
    position: Point,
    touched: bool,
    /// In this frame, the number of fingers became two or more.
    several_fingers: bool,
    /// In this frame, a finger landed. It may replace one that lifted in the same frame.
    new_finger: bool,
}

impl TouchTracker {
    pub fn new(pad: PadState) -> Self {
        Self {
            state: if pad.touched { State::Ignored } else { State::Idle },
            position: pad.position,
            touched: pad.touched,
            several_fingers: false,
            new_finger: false,
        }
    }

    /// Whether events were dropped. If so, discard the events already read, read the
    /// touchpad's state and call `resync`.
    pub fn lost_events(&self) -> bool {
        self.state == State::Lost
    }

    pub fn resync(&mut self, pad: PadState) {
        *self = Self::new(pad);
    }

    pub fn handle(&mut self, event: InputEvent) -> Option<Touch> {
        if self.state == State::Lost {
            return None;
        }
        match event.destructure() {
            EventSummary::AbsoluteAxis(_, axis, value) => match axis {
                AbsoluteAxisCode::ABS_X => self.position.x = value.into(),
                AbsoluteAxisCode::ABS_Y => self.position.y = value.into(),
                AbsoluteAxisCode::ABS_MT_TRACKING_ID => self.new_finger |= value >= 0,
                _ => {}
            },
            EventSummary::Key(_, key, value) => match key {
                KeyCode::BTN_TOUCH => self.touched = value != 0,
                KeyCode::BTN_TOOL_DOUBLETAP
                | KeyCode::BTN_TOOL_TRIPLETAP
                | KeyCode::BTN_TOOL_QUADTAP
                | KeyCode::BTN_TOOL_QUINTTAP => self.several_fingers |= value != 0,
                _ => {}
            },
            EventSummary::Synchronization(_, SynchronizationCode::SYN_REPORT, _) => {
                return self.end_of_frame();
            }
            EventSummary::Synchronization(_, SynchronizationCode::SYN_DROPPED, _) => {
                let touch = matches!(self.state, State::Single(_)).then_some(Touch::Cancel);
                self.state = State::Lost;
                return touch;
            }
            _ => {}
        }
        None
    }

    fn end_of_frame(&mut self) -> Option<Touch> {
        let several_fingers = std::mem::take(&mut self.several_fingers);
        let new_finger = std::mem::take(&mut self.new_finger);
        let position = self.position;
        let (state, touch) = match self.state {
            State::Idle if !self.touched => return None,
            State::Idle if several_fingers => (State::Ignored, None),
            State::Idle => (State::Single(position), Some(Touch::Down(position))),
            State::Single(_) if !self.touched => (State::Idle, Some(Touch::Up)),
            State::Single(_) if several_fingers || new_finger => {
                (State::Ignored, Some(Touch::Cancel))
            }
            State::Single(last) if last == position => return None,
            State::Single(_) => (State::Single(position), Some(Touch::Move(position))),
            State::Ignored if !self.touched => (State::Idle, None),
            State::Ignored | State::Lost => return None,
        };
        self.state = state;
        touch
    }
}
