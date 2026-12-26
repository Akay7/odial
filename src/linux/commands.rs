//! Commands to a running odial. On Linux, `systemctl --user` has them.

use std::process::ExitCode;

#[derive(clap::Args)]
pub struct Commands {}

impl Commands {
    /// Carries out the one that was given, if there is one.
    pub fn run(&self) -> Option<ExitCode> {
        None
    }
}
