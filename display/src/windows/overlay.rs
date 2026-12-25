//! Puts the dial on the screen.
// STAND-IN: `show-dial-on-windows` replaces it, and `connect-windows-programs` brings the way from
// odial to the display. Nothing is shown.

use std::io;

use anyhow::bail;
use odial::config::{Config, Display};

#[derive(clap::Args)]
pub struct OwnArguments {}

/// Asks for the configuration to be read again.
pub struct Requests;

impl Requests {
    pub fn listen() -> io::Result<Self> {
        Ok(Self)
    }
}

/// Shows what odial sends. Uses `load` when `requests` ask for the configuration to be read
/// again. Only returns with an error.
pub fn run(
    _arguments: OwnArguments,
    _configured: Display,
    _requests: io::Result<Requests>,
    _load: impl Fn() -> anyhow::Result<Config> + 'static,
) -> anyhow::Result<()> {
    bail!("the dial on the screen does not work on Windows yet")
}

/// Whether only the user can help, so that trying again does not.
pub fn is_for_the_user(_error: &anyhow::Error) -> bool {
    true
}
