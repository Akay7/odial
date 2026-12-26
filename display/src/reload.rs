//! Reading the configuration again while the display runs.

use std::io::{self, Read, Write};
use std::os::fd::{AsFd, BorrowedFd};
use std::os::unix::net::UnixStream;

use nix::libc::SIGUSR1;
use odial::config::{Config, Display};

/// The signals that ask for it, as something to wait for like a file.
pub struct Requests(UnixStream);

impl Requests {
    /// Not with a blocked signal and `signalfd`: programs that the display starts would inherit
    /// the block.
    pub fn listen() -> io::Result<Self> {
        let (receiver, sender) = UnixStream::pair()?;
        receiver.set_nonblocking(true)?;
        sender.set_nonblocking(true)?;
        let note = move || {
            // If it is full, there are enough requests in it.
            let _ = (&sender).write(&[0]);
        };
        // SAFETY: a signal may interrupt anything, and writing to a file is allowed even then.
        unsafe { signal_hook_registry::register(SIGUSR1, note) }?;
        Ok(Self(receiver))
    }

    /// Whether there was a request since the last time.
    pub fn take(&mut self) -> io::Result<bool> {
        let mut any = false;
        loop {
            match self.0.read(&mut [0; 64]) {
                Ok(0) => return Ok(any),
                Ok(_) => any = true,
                Err(error) if error.kind() == io::ErrorKind::WouldBlock => return Ok(any),
                Err(error) => return Err(error),
            }
        }
    }
}

impl AsFd for Requests {
    fn as_fd(&self) -> BorrowedFd<'_> {
        self.0.as_fd()
    }
}

/// Says what of the configuration has no effect.
pub fn name_ignored(config: &Config) {
    for note in &config.ignored {
        eprintln!("odial-display: ignoring a part of the configuration, {note}");
    }
}

/// What the configuration that has just been loaded says, or the old one if there is a problem.
pub fn display(old: Display, loaded: anyhow::Result<Config>) -> Display {
    match loaded {
        Ok(config) => {
            name_ignored(&config);
            config.display
        }
        Err(error) => {
            eprintln!("odial-display: keeping the old configuration: {error:#}");
            old
        }
    }
}
