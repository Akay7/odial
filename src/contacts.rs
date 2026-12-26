//! Turns the reports of a touchpad, which name every finger on it, into single-finger touches.
//!
//! Only Windows uses this so far. The kernel of Linux does it by itself.

use std::mem;

use crate::touch::{Point, Touch};

/// A place where something touches the touchpad, or has just stopped to.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Contact {
    /// The same as long as the finger is down. Then another one can get it.
    pub id: u32,
    pub position: Point,
    /// False in the report that tells of the lift.
    pub is_down: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Report {
    /// How many contacts there are now. If they need several reports, the others have 0.
    pub count: usize,
    /// When the touchpad has looked, in its own unit. It starts again at 0 now and then.
    pub scan_time: u32,
    /// All that the report has room for. What is beyond the count means nothing.
    pub contacts: Vec<Contact>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Frame {
    /// All contacts of one moment.
    Complete(Vec<Contact>),
    /// Some of them are missing.
    Lost,
}

/// Puts the reports of one moment together.
#[derive(Debug, Default)]
pub struct Frames {
    contacts: Vec<Contact>,
    /// How many contacts are still to come.
    missing: usize,
    scan_time: u32,
}

impl Frames {
    /// Returns what is known with this report, in order.
    pub fn add(&mut self, report: Report) -> Vec<Frame> {
        let mut frames = Vec::new();
        let continues = report.count == 0 && report.scan_time == self.scan_time;
        if self.missing > 0 && !continues {
            frames.push(Frame::Lost);
            self.missing = 0;
        }
        if self.missing == 0 {
            self.contacts.clear();
            self.missing = report.count;
            self.scan_time = report.scan_time;
        }
        let before = self.contacts.len();
        self.contacts.extend(report.contacts.into_iter().take(self.missing));
        self.missing -= self.contacts.len() - before;
        if self.missing == 0 {
            frames.push(Frame::Complete(mem::take(&mut self.contacts)));
        }
        frames
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum State {
    Idle,
    /// One finger is down; holds its number and the last reported position.
    Single(u32, Point),
    /// Perhaps touched, but not by one finger we know from its start. Waiting for a full lift.
    Ignored,
}

/// Follows one finger, and only from its start.
#[derive(Debug)]
pub struct ContactTracker(State);

impl ContactTracker {
    /// The first frame can have fingers that were down before, because nobody can be asked
    /// about them.
    pub fn new() -> Self {
        Self(State::Ignored)
    }

    /// `contacts` are all of one moment.
    pub fn follow(&mut self, contacts: &[Contact]) -> Option<Touch> {
        let fingers: Vec<_> = contacts.iter().filter(|contact| contact.is_down).collect();
        let (state, touch) = match (self.0, fingers.as_slice()) {
            (State::Single(..), []) => (State::Idle, Some(Touch::Up)),
            (_, []) => (State::Idle, None),
            (State::Idle, [finger]) => {
                (State::Single(finger.id, finger.position), Some(Touch::Down(finger.position)))
            }
            (State::Single(id, last), [finger]) if finger.id == id => {
                let has_moved = finger.position != last;
                let touch = has_moved.then_some(Touch::Move(finger.position));
                (State::Single(id, finger.position), touch)
            }
            (State::Single(..), _) => (State::Ignored, Some(Touch::Cancel)),
            (State::Idle | State::Ignored, _) => (State::Ignored, None),
        };
        self.0 = state;
        touch
    }

    /// Something is missing, so the fingers may be others now.
    pub fn lose(&mut self) -> Option<Touch> {
        self.stop(State::Ignored)
    }

    /// There was no report for so long that no finger can be down. Its lift got lost.
    pub fn silence(&mut self) -> Option<Touch> {
        self.stop(State::Idle)
    }

    fn stop(&mut self, state: State) -> Option<Touch> {
        let before = mem::replace(&mut self.0, state);
        matches!(before, State::Single(..)).then_some(Touch::Cancel)
    }
}

impl Default for ContactTracker {
    fn default() -> Self {
        Self::new()
    }
}

/// The whole way from reports to touches.
#[derive(Debug, Default)]
pub struct Fingers {
    frames: Frames,
    tracker: ContactTracker,
}

impl Fingers {
    /// See `ContactTracker::new`.
    pub fn new() -> Self {
        Self::default()
    }

    pub fn report(&mut self, report: Report) -> Vec<Touch> {
        let follow = |frame| match frame {
            Frame::Complete(contacts) => self.tracker.follow(&contacts),
            Frame::Lost => self.tracker.lose(),
        };
        self.frames.add(report).into_iter().filter_map(follow).collect()
    }

    /// See `ContactTracker::lose`.
    pub fn lose(&mut self) -> Option<Touch> {
        self.frames = Frames::default();
        self.tracker.lose()
    }

    /// See `ContactTracker::silence`.
    pub fn silence(&mut self) -> Option<Touch> {
        self.frames = Frames::default();
        self.tracker.silence()
    }
}
