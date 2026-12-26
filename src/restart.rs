//! When a program that has ended is started again. On Linux, systemd decides this by the lines in
//! `dist/*.service`, which say the same.

use std::collections::VecDeque;
use std::time::{Duration, Instant};

/// For what only the user can fix.
pub const USER_STATUS: i32 = 2;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rules {
    /// How long to wait after a failure.
    pub delay: Duration,
    /// So many failures within the interval are too many.
    pub failures: usize,
    pub interval: Duration,
}

impl Default for Rules {
    fn default() -> Self {
        Self { delay: Duration::from_secs(3), failures: 20, interval: Duration::from_secs(120) }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Next {
    /// It has done what it had to do.
    Done,
    /// The user has to do something first.
    ForTheUser,
    /// Trying again does not help.
    TooOften,
    Again(Instant),
}

/// The failures of one program.
#[derive(Debug)]
pub struct Restarts {
    rules: Rules,
    /// When the last ones were, the oldest first.
    failures: VecDeque<Instant>,
}

impl Restarts {
    pub fn new(rules: Rules) -> Self {
        Self { rules, failures: VecDeque::new() }
    }

    /// Decides what comes after the end of the program. `status` is missing if it has none.
    pub fn ended(&mut self, status: Option<i32>, now: Instant) -> Next {
        match status {
            Some(0) => return Next::Done,
            Some(USER_STATUS) => return Next::ForTheUser,
            _ => self.failures.push_back(now),
        }
        while self.failures.front().is_some_and(|first| now - *first >= self.rules.interval) {
            self.failures.pop_front();
        }
        if self.failures.len() >= self.rules.failures {
            Next::TooOften
        } else {
            Next::Again(now + self.rules.delay)
        }
    }

    /// The user wants to try it anew.
    pub fn forget(&mut self) {
        self.failures.clear();
    }
}
