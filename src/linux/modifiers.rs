//! Asks KWin whether Shift, Ctrl or Alt is held, over a Wayland connection that never has a
//! window. KWin tells nothing else about the keyboard there, except its locks.

use std::convert::Infallible;
use std::future::pending;
use std::io;
use std::os::fd::AsFd;
use std::path::PathBuf;
use std::time::Duration;

use anyhow::Context;
use tokio::io::Interest;
use tokio::io::unix::AsyncFd;
use tokio::net::UnixStream;
use tokio::sync::watch;
use tokio::time::{Instant, sleep_until, timeout};
use tracing::{debug, warn};
use wayland_client::backend::WaylandError;
use wayland_client::protocol::wl_callback::{self, WlCallback};
use wayland_client::protocol::wl_registry::{self, WlRegistry};
use wayland_client::{Connection, Dispatch, Proxy, QueueHandle};
use wayland_protocols_plasma::keystate::client::org_kde_kwin_keystate::{
    self as keystate, OrgKdeKwinKeystate,
};

use super::files;
use crate::config::Modifier;
use crate::daemon::HeldKeys;
use crate::modifiers::{Pressed, Steady};

/// The first version that tells which keys are pressed. Earlier ones only know the locks.
const VERSION: u32 = 5;

/// How long to wait before connecting again. It doubles with each failure, up to 32 seconds.
const RETRY_DELAY: Duration = Duration::from_millis(500);

/// What KWin tells. It is only asked while somebody needs it.
pub struct Modifiers {
    needed: watch::Sender<bool>,
    held: watch::Receiver<Option<Modifier>>,
    are_told: watch::Receiver<bool>,
}

impl Modifiers {
    /// Must be called within a Tokio runtime, and after giving up the group of the program: the
    /// desktop belongs to the user.
    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        Self::at(files::wayland_socket())
    }

    /// The same for a compositor that listens at `socket`.
    pub fn at(socket: PathBuf) -> Self {
        let (needed, wanted) = watch::channel(false);
        let (keys, held) = watch::channel(None);
        let (tells, are_told) = watch::channel(false);
        let follower = Follower { socket, keys, tells, is_settled: false, failures: 0 };
        tokio::spawn(follower.follow(wanted));
        Self { needed, held, are_told }
    }

    /// The key that is held now, for whoever is not told by `HeldKeys`.
    pub fn key(&self) -> watch::Receiver<Option<Modifier>> {
        self.held.clone()
    }
}

impl HeldKeys for Modifiers {
    fn need(&mut self, needed: bool) {
        self.needed.send_if_modified(|current| std::mem::replace(current, needed) != needed);
    }

    fn are_told(&self) -> bool {
        *self.are_told.borrow()
    }

    fn held(&mut self) -> Option<Modifier> {
        *self.held.borrow_and_update()
    }

    async fn changed(&mut self) {
        if self.held.changed().await.is_err() {
            pending().await
        }
    }
}

/// The task that has the connection.
struct Follower {
    socket: PathBuf,
    keys: watch::Sender<Option<Modifier>>,
    /// Whether KWin tells keys over the connection that there is now.
    tells: watch::Sender<bool>,
    /// It has worked, or the log says that it does not. Later problems are nothing new, and they
    /// also come when the user signs out.
    is_settled: bool,
    failures: u32,
}

impl Follower {
    /// Follows KWin whenever that is needed, until nobody can need it any more.
    async fn follow(mut self, mut needed: watch::Receiver<bool>) {
        // The last answer stays when nobody is left who could change it, so ask for that as well.
        while needed.wait_for(|needed| *needed).await.is_ok() && needed.has_changed().is_ok() {
            let end = tokio::select! {
                Err(error) = self.listen() => Some(error),
                () = async { drop(needed.wait_for(|needed| !needed).await) } => None,
            };
            self.tell(None);
            self.tells.send_replace(false);
            let Some(error) = end else { continue };
            if std::mem::replace(&mut self.is_settled, true) {
                debug!("the desktop does not tell which keys are held: {error:#}");
            } else {
                warn!(
                    "cannot ask the desktop which keys are held, so a function with a key only works from the menu. It needs KDE Plasma 6.6 or newer on Wayland: {error:#}"
                );
            }
            let delay = RETRY_DELAY * 2_u32.pow(self.failures.min(6));
            self.failures += 1;
            let _ = timeout(delay, needed.wait_for(|needed| !needed)).await;
        }
    }

    fn tell(&self, key: Option<Modifier>) {
        self.keys.send_if_modified(|current| std::mem::replace(current, key) != key);
    }

    /// Connects, and passes on what KWin tells until the connection ends. If KWin does not know
    /// the protocol, that end is still worth waiting for: another version may start then.
    async fn listen(&mut self) -> anyhow::Result<Infallible> {
        // Not `connect_to_env`, which would also take the number of an open file from
        // WAYLAND_SOCKET. The user could name one of the devices that only odial may open.
        let stream = UnixStream::connect(&self.socket)
            .await
            .with_context(|| format!("no connection to {}", self.socket.display()))?
            .into_std()?;
        let connection = Connection::from_socket(stream)?;
        let mut queue = connection.new_event_queue();
        connection.display().get_registry(&queue.handle(), ());
        // The answer comes after everything that KWin offers.
        connection.display().sync(&queue.handle(), ());
        let socket = connection.as_fd().try_clone_to_owned()?;
        // SAFETY: the `AsyncFd` owns this descriptor, which stays the same until it is dropped.
        let socket = unsafe { AsyncFd::register_with_interest(socket, Interest::READABLE) }?;
        let (mut desktop, mut steady) = (Desktop::default(), Steady::default());
        loop {
            queue.dispatch_pending(&mut desktop)?;
            connection.flush()?;
            if desktop.has_keys {
                self.is_settled = true;
                self.failures = 0;
                self.tells.send_replace(true);
            } else if desktop.is_complete && !std::mem::replace(&mut self.is_settled, true) {
                warn!(
                    "this desktop does not tell which keys are held, so a function with a key only works from the menu. KDE Plasma tells it from 6.6 on"
                );
            }
            let now = Instant::now().into_std();
            steady.report(desktop.pressed.only(), now);
            self.tell(steady.key(now));
            let due = steady.due();
            let lasted = async {
                match due {
                    Some(due) => sleep_until(due.into()).await,
                    None => pending().await,
                }
            };
            tokio::select! {
                // What KWin has told meanwhile comes first.
                biased;
                ready = socket.readable() => {
                    let mut ready = ready?;
                    // Without it, there are events left that the queue has to handle first.
                    let Some(reading) = queue.prepare_read() else { continue };
                    match reading.read() {
                        // The library of the system says it like this if nothing was there.
                        Ok(0) => ready.clear_ready(),
                        Ok(_) => {}
                        Err(WaylandError::Io(error)) if error.kind() == io::ErrorKind::WouldBlock => {
                            ready.clear_ready();
                        }
                        Err(error) => return Err(error.into()),
                    }
                }
                () = lasted => {}
            }
        }
    }
}

/// What KWin has told over one connection.
#[derive(Default)]
struct Desktop {
    /// It knows the protocol for the keys.
    has_keys: bool,
    /// It has named everything that it knows.
    is_complete: bool,
    pressed: Pressed,
}

impl Dispatch<WlRegistry, ()> for Desktop {
    fn event(
        desktop: &mut Self,
        registry: &WlRegistry,
        event: wl_registry::Event,
        (): &(),
        _: &Connection,
        queue: &QueueHandle<Self>,
    ) {
        if let wl_registry::Event::Global { name, interface, version } = event
            && interface == OrgKdeKwinKeystate::interface().name
            && version >= VERSION
        {
            // Asked once. After that, KWin tells every change by itself.
            registry.bind::<OrgKdeKwinKeystate, _, _>(name, VERSION, queue, ()).fetchStates();
            desktop.has_keys = true;
        }
    }
}

impl Dispatch<WlCallback, ()> for Desktop {
    fn event(
        desktop: &mut Self,
        _: &WlCallback,
        _: wl_callback::Event,
        (): &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        desktop.is_complete = true;
    }
}

impl Dispatch<OrgKdeKwinKeystate, ()> for Desktop {
    fn event(
        desktop: &mut Self,
        _: &OrgKdeKwinKeystate,
        event: keystate::Event,
        (): &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        let keystate::Event::StateChanged { key, state } = event else { return };
        // One that is locked, or waits for the next key, is not held.
        let is_pressed = state == keystate::State::Pressed as u32;
        match keystate::Key::try_from(key) {
            Ok(keystate::Key::Shift) => desktop.pressed.shift = is_pressed,
            Ok(keystate::Key::Control) => desktop.pressed.ctrl = is_pressed,
            Ok(keystate::Key::Alt) => desktop.pressed.alt = is_pressed,
            _ => {}
        }
    }
}
