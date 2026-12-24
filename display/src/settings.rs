//! Opens the settings window.

use std::fs::File;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::{env, io};

use odial::files;

const PROGRAM: &str = "odial-settings";

pub struct Opener {
    program: PathBuf,
    /// Locked by every settings window while it is open, whoever opened it.
    lock: PathBuf,
    /// The window that was opened last, in case there is no lock.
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
        // The window gets the lock with its input, so that it counts as open from now on and
        // until it ends. It takes one of its own, but that needs a moment.
        let input = self.take_lock().map_or_else(|_| Stdio::null(), Stdio::from);
        let window = Command::new(&self.program).stdin(input).spawn().map_err(|error| {
            let text = format!("cannot open the settings, {}: {error}", self.program.display());
            io::Error::new(error.kind(), text)
        })?;
        self.window = Some(window);
        Ok(())
    }

    pub fn is_open(&mut self) -> bool {
        let is_child = |window: &mut Child| matches!(window.try_wait(), Ok(None));
        self.window.as_mut().is_some_and(is_child) || files::is_settings_open(&self.lock)
    }

    fn take_lock(&self) -> io::Result<File> {
        let lock = File::create(&self.lock)?;
        lock.lock_shared()?;
        Ok(lock)
    }
}
