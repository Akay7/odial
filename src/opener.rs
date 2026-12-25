//! Opens the settings window.

use std::fs::File;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::time::Duration;
use std::{env, io, thread};

use crate::files;

const PROGRAM: &str = "odial-settings";
/// Longer than someone needs to look at the lock.
const LOOK_TIME: Duration = Duration::from_millis(20);

pub struct Opener {
    program: PathBuf,
    /// Locked by every settings window while it is open, whoever opened it.
    lock: PathBuf,
    /// The window that was opened last, in case there is no lock.
    window: Option<Child>,
    /// The program that brings an open window to the front.
    raising: Option<Child>,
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
        Self { program, lock, window: None, raising: None }
    }

    /// Brings the window to the front if it is already open.
    pub fn open(&mut self) -> io::Result<()> {
        let mut is_open = self.is_open();
        if is_open {
            // Whoever looks at the lock at the same time holds it for an instant.
            thread::sleep(LOOK_TIME);
            is_open = self.is_open();
        }
        if is_open {
            if self.raising.is_none() {
                self.raising = Some(self.start(&["--raise"], Stdio::null())?);
            }
            return Ok(());
        }
        // The window gets the lock with its input, so that it counts as open from now on and
        // until it ends. It takes one of its own, but that needs a moment.
        let input = self.take_lock().map_or_else(|_| Stdio::null(), Stdio::from);
        self.window = Some(self.start(&[], input)?);
        Ok(())
    }

    fn start(&self, arguments: &[&str], input: Stdio) -> io::Result<Child> {
        let started = Command::new(&self.program).args(arguments).stdin(input).spawn();
        started.map_err(|error| {
            let text = format!("cannot open the settings, {}: {error}", self.program.display());
            io::Error::new(error.kind(), text)
        })
    }

    pub fn is_open(&mut self) -> bool {
        let is_child = |window: &mut Child| matches!(window.try_wait(), Ok(None));
        // The system keeps a program that has ended until someone asks for it.
        self.raising.take_if(|raising| !is_child(raising));
        self.window.as_mut().is_some_and(is_child) || files::is_settings_open(&self.lock)
    }

    fn take_lock(&self) -> io::Result<File> {
        let lock = File::create(&self.lock)?;
        lock.lock_shared()?;
        Ok(lock)
    }
}
