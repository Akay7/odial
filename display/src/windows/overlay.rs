//! Puts the dial on the screen.
// STAND-IN: `show-dial-on-windows` replaces the drawing. Everything arrives, but nothing is shown.

use std::io;
use std::sync::mpsc;

use anyhow::Context;
use odial::config::{Config, Display};
use odial::windows::log;

use super::Requests;
use crate::reload;

#[derive(clap::Args)]
pub struct OwnArguments {}

/// Shows what odial sends. Uses `load` when `requests` ask for the configuration to be read
/// again. Returns when they ask to stop, or with an error.
pub fn run(
    _arguments: OwnArguments,
    configured: Display,
    requests: io::Result<Requests>,
    load: impl Fn() -> anyhow::Result<Config> + 'static,
) -> anyhow::Result<()> {
    let requests = requests.context("cannot listen to odial")?;
    log::problem("odial-display", "the dial on the screen does not work on Windows yet");
    let (wake, woken) = mpsc::channel();
    requests.wake_with(move || {
        // It only fails at the end.
        let _ = wake.send(());
    });
    let mut display = configured;
    loop {
        woken.recv()?;
        let arrived = requests.take();
        if arrived.reload {
            display = reload::display(display, load());
        }
        if arrived.stop {
            return Ok(());
        }
    }
}

/// Whether only the user can help, so that trying again does not.
pub fn is_for_the_user(error: &anyhow::Error) -> bool {
    error.downcast_ref::<io::Error>().is_some_and(|error| error.kind() == io::ErrorKind::AddrInUse)
}
