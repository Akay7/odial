//! Where the log goes: into files, because nobody sees the error output unless odial was started
//! in a terminal.

use std::fmt::Display;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::panic;
use std::path::PathBuf;
use std::sync::Mutex;

use tracing::{Level, enabled, error};
use tracing_subscriber::util::SubscriberInitExt;

use super::files;
use crate::log::{filter, subscriber};

/// Of each file. There are four programs with two files each, so all together have 4 MB.
const LIMIT: usize = 500_000;

/// Starts the log of this program, such as `odial`: a file and the error output. See
/// `log::subscriber` for `hide_touches`.
pub fn start(program: &'static str, hide_touches: bool) {
    // Without a folder, the error output has to do.
    let path = files::state().ok().map(|folder| folder.join(format!("{program}.log")));
    let outputs = Outputs(path.map(|path| LogFile::new(path, LIMIT)));
    subscriber(filter(), hide_touches, Mutex::new(outputs)).init();
    panic::set_hook(Box::new(move |panic| problem(program, panic)));
}

/// Tells the user about a problem: in the log, or in the terminal if this program has none.
pub fn problem(program: &str, text: impl Display) {
    if enabled!(target: "odial", Level::ERROR) {
        error!(target: "odial", "{text}");
    } else {
        eprintln!("{program}: {text}");
    }
}

/// The file, if there is one, and the error output.
struct Outputs(Option<LogFile>);

impl Write for Outputs {
    fn write(&mut self, message: &[u8]) -> io::Result<usize> {
        // Each of them also if the other one fails, which nobody can be told.
        if let Some(file) = &mut self.0 {
            let _ = file.write_all(message);
        }
        let _ = io::stderr().write_all(message);
        Ok(message.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// Appends each message to a file. When that is full, it becomes the older one, and a new one
/// begins. It is opened for every message, so several instances can use the same path.
pub struct LogFile {
    path: PathBuf,
    /// The greatest length of a file.
    limit: usize,
}

impl LogFile {
    pub fn new(path: PathBuf, limit: usize) -> Self {
        Self { path, limit }
    }

    fn open(&self) -> io::Result<File> {
        if let Some(folder) = self.path.parent() {
            fs::create_dir_all(folder)?;
        }
        OpenOptions::new().append(true).create(true).open(&self.path)
    }

    /// Has room for a message of this length.
    fn with_room(&self, length: usize) -> io::Result<File> {
        let file = self.open()?;
        if file.metadata()?.len() + length as u64 <= self.limit as u64 {
            return Ok(file);
        }
        drop(file);
        if fs::rename(&self.path, self.path.with_extension("old.log")).is_err() {
            // The limit is more important than the old messages.
            File::create(&self.path)?;
        }
        self.open()
    }
}

impl Write for LogFile {
    fn write(&mut self, message: &[u8]) -> io::Result<usize> {
        if message.len() <= self.limit {
            self.with_room(message.len())?.write_all(message)?;
        } else {
            let is_inside = |byte: u8| byte & 0b1100_0000 == 0b1000_0000;
            let mut end = self.limit - 1;
            while end > 0 && is_inside(message[end]) {
                end -= 1;
            }
            self.with_room(self.limit)?.write_all(&[&message[..end], b"\n"].concat())?;
        }
        Ok(message.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}
