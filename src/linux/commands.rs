//! Commands to a running odial. On Linux, `systemctl --user` has them.

use std::process::ExitCode;

/// What the help says about odial.
pub const ABOUT: &str = "DialPad driver for ASUS laptops on Linux";

#[derive(clap::Args)]
pub struct Commands {}

impl Commands {
    /// Carries out the one that was given, if there is one.
    pub fn run(&self) -> Option<ExitCode> {
        None
    }
}
