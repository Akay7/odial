//! Starting the settings window.

use std::fs::File;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::{env, io};

/// The program next to this one, where both are installed, or else one in `PATH`.
pub fn settings_program() -> PathBuf {
    const NAME: &str = "odial-settings";

    let beside = env::current_exe().ok().map(|path| path.with_file_name(NAME));
    beside.filter(|path| path.is_file()).unwrap_or_else(|| NAME.into())
}

/// A program that was started from here.
pub struct Started(Child);

impl Started {
    /// The program gets the lock with its input, so it has it from now on and until it ends, also
    /// if this program ends before.
    pub fn new(command: &mut Command, lock: Option<File>) -> io::Result<Self> {
        command.stdin(lock.map_or_else(Stdio::null, Stdio::from)).spawn().map(Self)
    }

    /// Ask it from time to time: the system keeps a program that has ended until someone does.
    pub fn is_running(&mut self) -> bool {
        matches!(self.0.try_wait(), Ok(None))
    }
}
