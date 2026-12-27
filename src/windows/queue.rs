//! Lets a thread write the lines of the log. Writing can take for ever, for example while text is
//! selected in the terminal, and meanwhile the program must go on: it may hold the pointer.

use std::collections::VecDeque;
use std::io::{self, Write};
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::thread;
use std::time::Instant;

/// Lines on their way to one output. The thread ends after this is dropped and the rest written.
pub struct Queue(Arc<Shared>);

struct Shared {
    state: Mutex<State>,
    /// By both sides.
    changed: Condvar,
}

#[derive(Default)]
struct State {
    waiting: VecDeque<Line>,
    /// Of all that wait, in bytes.
    length: usize,
    /// How much may wait before more has no room.
    room: usize,
    /// So many lines had no room after the last one that waits.
    missing: usize,
    is_writing: bool,
    is_closed: bool,
}

struct Line {
    /// So many before it had no room.
    missing: usize,
    text: Vec<u8>,
}

impl Queue {
    /// `room` is how many bytes may wait before more is left out.
    pub fn start(
        name: &str,
        room: usize,
        mut output: impl Write + Send + 'static,
    ) -> io::Result<Self> {
        let state = Mutex::new(State { room, ..Default::default() });
        let shared = Arc::new(Shared { state, changed: Condvar::new() });
        let queue = Self(shared.clone());
        thread::Builder::new().name(name.into()).spawn(move || {
            while let Some(Line { missing, text }) = shared.next() {
                // Nobody can be told if one of them fails.
                if missing > 0 {
                    let _ = writeln!(
                        output,
                        "Lines missing here, because writing was too slow: {missing}"
                    );
                }
                let _ = output.write_all(&text);
            }
        })?;
        Ok(queue)
    }

    /// Never waits for the output. Without room, only the number of such lines is written.
    pub fn push(&self, text: &[u8]) {
        let mut state = self.0.state();
        if state.length >= state.room {
            state.missing += 1;
            return;
        }
        let missing = std::mem::take(&mut state.missing);
        state.length += text.len();
        state.waiting.push_back(Line { missing, text: text.into() });
        drop(state);
        self.0.changed.notify_all();
    }

    /// Waits until everything is written, but not longer than that.
    pub fn finish(&self, until: Instant) {
        let limit = until.saturating_duration_since(Instant::now());
        let is_busy =
            |state: &mut State| state.is_writing || state.missing > 0 || !state.waiting.is_empty();
        let _ = self.0.changed.wait_timeout_while(self.0.state(), limit, is_busy);
    }
}

impl Drop for Queue {
    fn drop(&mut self) {
        self.0.state().is_closed = true;
        self.0.changed.notify_all();
    }
}

impl Shared {
    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().expect("nothing panics with it")
    }

    /// What to write next, or nothing at the end. The one before is written.
    fn next(&self) -> Option<Line> {
        let mut state = self.state();
        state.is_writing = false;
        self.changed.notify_all();
        let is_idle =
            |state: &mut State| state.waiting.is_empty() && state.missing == 0 && !state.is_closed;
        state = self.changed.wait_while(state, is_idle).expect("nothing panics with it");
        let next = match state.waiting.pop_front() {
            Some(line) => line,
            None if state.missing > 0 => {
                Line { missing: std::mem::take(&mut state.missing), text: Vec::new() }
            }
            None => return None,
        };
        state.length -= next.text.len();
        state.is_writing = true;
        Some(next)
    }
}
