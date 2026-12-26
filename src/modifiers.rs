//! Which of the keys Shift, Ctrl and Alt the user holds. Each system has its own way to find out
//! what is pressed, in `platform::modifiers`.

use std::time::{Duration, Instant};

use crate::config::Modifier;

/// The keys that are down, on either side of the keyboard.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Pressed {
    pub shift: bool,
    pub ctrl: bool,
    pub alt: bool,
}

impl Pressed {
    /// The key if it is the only one. Several are a shortcut with something else, or AltGr, which
    /// Windows reports as Ctrl and Alt.
    pub fn only(self) -> Option<Modifier> {
        match (self.shift, self.ctrl, self.alt) {
            (true, false, false) => Some(Modifier::Shift),
            (false, true, false) => Some(Modifier::Ctrl),
            (false, false, true) => Some(Modifier::Alt),
            _ => None,
        }
    }
}

/// How long a key has to be held, or released, until that counts.
pub const LASTING: Duration = Duration::from_millis(30);

/// Leaves out changes that do not last. KWin has one state for all keyboards, so it also reports
/// the keys that odial presses for an action and releases at once. The user does not notice the
/// delay, because their finger still has to move.
#[derive(Debug, Default)]
pub struct Steady {
    /// What counts.
    key: Option<Modifier>,
    /// Another one that may count soon, and since when it is there.
    next: Option<(Option<Modifier>, Instant)>,
}

impl Steady {
    /// Takes what is held from now on. A change that `key` has not made count yet is forgotten if
    /// this ends it: after a busy moment, nobody knows how long it really was there.
    pub fn report(&mut self, key: Option<Modifier>, now: Instant) {
        match self.next {
            _ if self.key == key => self.next = None,
            Some((next, _)) if next == key => {}
            _ => self.next = Some((key, now)),
        }
    }

    /// What counts now.
    pub fn key(&mut self, now: Instant) -> Option<Modifier> {
        if let Some((key, since)) = self.next
            && now >= since + LASTING
        {
            self.key = key;
            self.next = None;
        }
        self.key
    }

    /// When `key` changes if there are no reports until then.
    pub fn due(&self) -> Option<Instant> {
        self.next.map(|(_, since)| since + LASTING)
    }
}
