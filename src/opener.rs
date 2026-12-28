//! Opens the settings window.

use std::fs::File;
use std::io;
use std::path::PathBuf;
use std::process::Command;
use std::thread;
use std::time::Duration;

use crate::files;

use crate::platform::started::{Started, settings_program};

/// Longer than someone needs to look at the lock.
const LOOK_TIME: Duration = Duration::from_millis(20);

pub struct Opener {
    program: PathBuf,
    /// Locked by every settings window while it is open, whoever opened it.
    lock: PathBuf,
    /// The window that was opened last, in case there is no lock.
    window: Option<Started>,
    /// The program that brings an open window to the front.
    raising: Option<Started>,
}

impl Default for Opener {
    fn default() -> Self {
        Self::new(settings_program(), files::settings_lock())
    }
}

impl Opener {
    pub fn new(program: PathBuf, lock: PathBuf) -> Self {
        Self { program, lock, window: None, raising: None }
    }

    /// Brings the window to the front if it is already open.
    pub fn open(&mut self) -> io::Result<()> {
        self.open_with(|| thread::sleep(LOOK_TIME))
    }

    /// The same with something else that takes long enough for others who look at the lock.
    pub fn open_with(&mut self, wait: impl FnOnce()) -> io::Result<()> {
        let mut is_open = self.is_open();
        if is_open {
            // Whoever looks at the lock at the same time holds it for an instant.
            wait();
            is_open = self.is_open();
        }
        if is_open {
            if self.raising.is_none() {
                self.raising = Some(self.start(&["--raise"], None)?);
            }
            return Ok(());
        }
        // So that the window counts as open from now on and until it ends. It takes a lock of its
        // own, but that needs a moment.
        self.window = Some(self.start(&[], self.take_lock().ok())?);
        Ok(())
    }

    fn start(&self, arguments: &[&str], lock: Option<File>) -> io::Result<Started> {
        let started = Started::new(Command::new(&self.program).args(arguments), lock);
        started.map_err(|error| {
            let text = format!("cannot open the settings, {}: {error}", self.program.display());
            io::Error::new(error.kind(), text)
        })
    }

    pub fn is_open(&mut self) -> bool {
        self.raising.take_if(|raising| !raising.is_running());
        self.window.as_mut().is_some_and(Started::is_running) || files::is_settings_open(&self.lock)
    }

    fn take_lock(&self) -> io::Result<File> {
        let lock = File::create(&self.lock)?;
        lock.lock_shared()?;
        Ok(lock)
    }
}
