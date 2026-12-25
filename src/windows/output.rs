//! Performs actions: keys and scrolling, and commands with the shell.
// STAND-IN: `read-windows-touchpad` replaces everything except `MARK`. There is no output, and
// commands cannot start.

use std::convert::Infallible;
use std::time::Duration;
use std::{io, process};

use tokio::process::Command;

use crate::config::{Action, Config};

/// Marks the keys and the scrolling that odial sends, in `dwExtraInfo` ("odia").
pub const MARK: usize = 0x6f64_6961;

pub struct Output(Infallible);

impl Output {
    /// Makes sure that everything `config` uses can be sent.
    pub fn offer(&mut self, _config: &Config) -> io::Result<()> {
        match self.0 {}
    }

    /// Must be called within a Tokio runtime.
    pub fn perform(&mut self, _action: &Action) -> io::Result<()> {
        match self.0 {}
    }
}

/// A command for the shell of the system.
pub fn shell(_command: &str) -> Command {
    Command::new("odial has no shell on Windows yet")
}

/// Runs a shell command and waits for its end, but not longer than `limit`: then it is ended
/// with everything that it has started, and the error is `TimedOut`.
pub async fn read(_command: &str, _limit: Duration) -> io::Result<process::Output> {
    Err(io::ErrorKind::Unsupported.into())
}
