//! Where the log goes: into files, because nobody sees the error output unless odial was started
//! in a terminal. Each of them is written by a thread of its own, so that nothing has to wait.

use std::fmt::Display;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::panic;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use tracing::{Level, enabled, error};
use tracing_subscriber::util::SubscriberInitExt;

use super::files;
use super::queue::Queue;
use crate::log::{filter, subscriber};

/// Of each file. There are four programs with two files each, so all together have 4 MB.
const LIMIT: usize = 500_000;
/// How much may wait for each output, in bytes. That is much more than usual, but not much memory.
const ROOM: usize = 1024 * 1024;
/// How long the end of the program may wait for the outputs.
const LAST_LINES: Duration = Duration::from_secs(1);

/// Starts the log of this program, such as `odial`: a file and the error output. See
/// `log::subscriber` for `hide_touches`. Keep the result until the end of the program.
pub fn start(program: &'static str, hide_touches: bool) -> Log {
    // Without a folder, the error output has to do.
    let path = files::state().ok().map(|folder| folder.join(format!("{program}.log")));
    let file = path.map(|path| Queue::start("log file", ROOM, LogFile::new(path, LIMIT)));
    let printed = Queue::start("log output", ROOM, io::stderr());
    // Without the thread, that output is missing, and nobody can be told.
    let outputs = file.into_iter().chain([printed]).filter_map(Result::ok).collect();
    let outputs = Arc::new(Outputs(outputs));
    subscriber(filter(), hide_touches, outputs.clone()).init();
    let log = outputs.clone();
    panic::set_hook(Box::new(move |panic| {
        problem(program, panic);
        // Some of them end the program at once.
        log.finish();
    }));
    Log(outputs)
}

/// Its end waits until the last lines are written, but not for long.
#[must_use = "without it, the last lines can be missing"]
pub struct Log(Arc<Outputs>);

impl Drop for Log {
    fn drop(&mut self) {
        self.0.finish();
    }
}

/// Tells the user about a problem: in the log, or in the terminal if this program has none.
pub fn problem(program: &str, text: impl Display) {
    if enabled!(target: "odial", Level::ERROR) {
        error!(target: "odial", "{text}");
    } else {
        eprintln!("{program}: {text}");
    }
}

/// The file, if there is one, and the error output. If one of them is blocked, the other goes on.
struct Outputs(Vec<Queue>);

impl Outputs {
    fn finish(&self) {
        let until = Instant::now() + LAST_LINES;
        self.0.iter().for_each(|queue| queue.finish(until));
    }
}

impl Write for &Outputs {
    fn write(&mut self, message: &[u8]) -> io::Result<usize> {
        self.0.iter().for_each(|queue| queue.push(message));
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
