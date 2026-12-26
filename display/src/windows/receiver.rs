//! What odial and others send to the display, over its pipe. The window has a loop of its own for
//! the messages of Windows, so this listens on another thread.

use std::sync::{Arc, Mutex, MutexGuard, mpsc};
use std::thread::{self, JoinHandle};
use std::{io, mem};

use odial::display::MAX_MESSAGE;
use odial::windows::pipe::{Connection, Listener, Names, Program};
use odial::windows::requests::{Answer, Request};
use tokio::net::windows::named_pipe::NamedPipeServer;
use tokio::runtime::Builder;
use tokio::sync::oneshot;

use crate::message::{Message, View, parse};

/// What has come since the last time.
#[derive(Debug, Default, PartialEq)]
pub struct Arrived {
    /// Only the last one counts.
    pub view: Option<View>,
    /// The configuration has to be read again.
    pub reload: bool,
    pub stop: bool,
}

/// Listens until it is dropped.
pub struct Receiver {
    shared: Arc<Shared>,
    /// Its end is the sign to stop.
    running: Option<oneshot::Sender<()>>,
    thread: Option<JoinHandle<()>>,
}

impl Receiver {
    /// The error is `AddrInUse` if the user already has a display.
    pub fn listen() -> io::Result<Self> {
        Self::listen_on(&Names::own()?)
    }

    pub fn listen_on(names: &Names) -> io::Result<Self> {
        let names = names.clone();
        let shared = Arc::<Shared>::default();
        let (running, stopped) = oneshot::channel();
        let (started, result) = mpsc::channel();
        let state = shared.clone();
        let run = move || {
            let runtime = match Builder::new_current_thread().enable_all().build() {
                Ok(runtime) => runtime,
                Err(error) => return drop(started.send(Err(error))),
            };
            runtime.block_on(async {
                let listener = match Listener::claim(&names, Program::Display) {
                    Ok(listener) => listener,
                    Err(error) => return drop(started.send(Err(error))),
                };
                let _ = started.send(Ok(()));
                tokio::select! {
                    () = listener.serve(|number, pipe| talk(state.clone(), number, pipe)) => {}
                    _ = stopped => {}
                }
            });
        };
        let thread = Some(thread::Builder::new().name("receiver".into()).spawn(run)?);
        let receiver = Self { shared, running: Some(running), thread };
        result.recv().map_err(io::Error::other)??;
        Ok(receiver)
    }

    /// Calls `wake` on another thread each time that something has arrived, and at once if that
    /// was before.
    pub fn wake_with(&self, wake: impl Fn() + Send + Sync + 'static) {
        let mut state = self.shared.state();
        state.wake = Some(Arc::new(wake));
        let is_waiting = state.arrived != Arrived::default();
        drop(state);
        if is_waiting {
            self.shared.wake();
        }
    }

    pub fn take(&self) -> Arrived {
        mem::take(&mut self.shared.state().arrived)
    }
}

impl Drop for Receiver {
    fn drop(&mut self) {
        drop(self.running.take());
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

#[derive(Default)]
struct Shared(Mutex<State>);

#[derive(Default)]
struct State {
    arrived: Arrived,
    /// The connection that the last picture came from.
    source: Option<u64>,
    wake: Option<Arc<dyn Fn() + Send + Sync>>,
}

impl Shared {
    fn state(&self) -> MutexGuard<'_, State> {
        self.0.lock().expect("nothing panics with it")
    }

    fn wake(&self) {
        // Called without the lock, because it may call `take`.
        let wake = self.state().wake.clone();
        if let Some(wake) = wake {
            wake();
        }
    }
}

/// Lasts as long as the connection.
async fn talk(shared: Arc<Shared>, number: u64, pipe: NamedPipeServer) {
    let mut other = Connection::new(pipe, MAX_MESSAGE);
    let result = receive_all(&shared, number, &mut other).await;
    let mut state = shared.state();
    let was_shown = state.source == Some(number);
    if was_shown {
        // Otherwise the dial would stay on the screen after odial has crashed.
        state.source = None;
        state.arrived.view = Some(View::Off);
    }
    drop(state);
    if was_shown {
        shared.wake();
    }
    if let Err(error) = result {
        other.give_up(&error);
    }
}

async fn receive_all(
    shared: &Shared,
    number: u64,
    other: &mut Connection<NamedPipeServer>,
) -> io::Result<()> {
    while let Some(line) = other.read().await? {
        // The dial finds out itself which window is active, see `layers`.
        if let Some(Message { view, .. }) = parse(&line) {
            let mut state = shared.state();
            state.arrived.view = Some(view);
            state.source = Some(number);
            drop(state);
            shared.wake();
            continue;
        }
        match serde_json::from_slice(&line) {
            Ok(Request::Reload) => shared.state().arrived.reload = true,
            Ok(Request::Stop) => shared.state().arrived.stop = true,
            // odial does not wait for answers here.
            _ => continue,
        }
        // The display may end when it wakes up, so the answer comes first.
        let answered = other.write(&Answer::Done).await;
        shared.wake();
        answered?;
    }
    Ok(())
}
