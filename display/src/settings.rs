//! Opens the settings window.

use std::fs::{File, TryLockError};
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::{env, io};

use odial::files;

const PROGRAM: &str = "odial-settings";

pub struct Opener {
    program: PathBuf,
    /// Locked by every settings window while it is open, whoever opened it.
    lock: PathBuf,
    /// The window that was opened last. It needs a moment until it has the lock.
    window: Option<Child>,
}

impl Default for Opener {
    /// Uses the program next to this one, where both are installed, or else one in `PATH`.
    fn default() -> Self {
        let beside = env::current_exe().ok().map(|path| path.with_file_name(PROGRAM));
        let program = beside.filter(|path| path.is_file()).unwrap_or_else(|| PROGRAM.into());
        Self::new(program, files::settings_lock())
    }
}

impl Opener {
    pub fn new(program: PathBuf, lock: PathBuf) -> Self {
        Self { program, lock, window: None }
    }

    /// Does nothing while the window is open.
    pub fn open(&mut self) -> io::Result<()> {
        if self.is_open() {
            return Ok(());
        }
        let window = Command::new(&self.program).stdin(Stdio::null()).spawn().map_err(|error| {
            let text = format!("cannot open the settings, {}: {error}", self.program.display());
            io::Error::new(error.kind(), text)
        })?;
        self.window = Some(window);
        Ok(())
    }

    pub fn is_open(&mut self) -> bool {
        let is_child = |window: &mut Child| matches!(window.try_wait(), Ok(None));
        self.window.as_mut().is_some_and(is_child) || self.is_locked()
    }

    fn is_locked(&self) -> bool {
        // The lock is given back at the end, when the file is closed.
        File::open(&self.lock)
            .is_ok_and(|file| matches!(file.try_lock(), Err(TryLockError::WouldBlock)))
    }
}
