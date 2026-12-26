//! How others reach odial, and odial the on-screen dial: the settings window over the session
//! bus, requests to stop and to reload as signals, and the display at its socket.

use std::os::unix::fs::MetadataExt;
use std::os::unix::net::UnixDatagram;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;
use std::{fs, io};

use futures_util::StreamExt;
use nix::unistd::getuid;
use tokio::signal::unix::{Signal, SignalKind, signal};
use tokio::sync::watch;
use tokio::task::AbortHandle;
use tracing::warn;
use zbus::connection::Builder;
use zbus::fdo::{self, DBusProxy};
use zbus::message::Header;
use zbus::object_server::SignalEmitter;
use zbus::{Connection, interface, proxy};

use super::desktop::Desktop;
use super::files;
use crate::config::{Active, Menu, Window};
use crate::daemon::Control;
use crate::preview::{self, Current, Draft, Preview};
use crate::setup::Setup;

const PATH: &str = "/org/odial/Settings";
/// An odial that hangs must not hang the window.
const CALL_TIMEOUT: Duration = Duration::from_secs(2);
/// Stands for the menu for all other applications.
const OTHERS: i32 = -1;

/// What others ask of odial.
pub struct Link {
    terminate: Signal,
    interrupt: Signal,
    hangup: Signal,
    reload: Signal,
}

impl Link {
    /// A request also counts if it comes before `next`. Must be called within a Tokio runtime.
    pub fn open() -> anyhow::Result<Self> {
        Ok(Self {
            terminate: signal(SignalKind::terminate())?,
            interrupt: signal(SignalKind::interrupt())?,
            hangup: signal(SignalKind::hangup())?,
            reload: signal(SignalKind::user_defined1())?,
        })
    }

    /// The latest preview of the settings window. Here it comes over the connection that
    /// `desktop` has, which already offers the object for the window.
    pub fn previews(
        &mut self,
        desktop: &Desktop,
        _setups: watch::Receiver<Arc<Setup>>,
    ) -> anyhow::Result<watch::Receiver<Option<Preview>>> {
        Ok(desktop.previews.clone())
    }

    /// Waits for the next request. Safe to cancel.
    pub async fn next(&mut self) -> Control {
        tokio::select! {
            _ = self.terminate.recv() => Control::Stop,
            _ = self.interrupt.recv() => Control::Stop,
            _ = self.hangup.recv() => Control::Stop,
            Some(()) = self.reload.recv() => Control::Reload,
        }
    }

    /// Call it last, when everything is given back.
    pub async fn close(self) {}
}

/// The way to the on-screen dial.
pub struct ToDisplay {
    socket: PathBuf,
    /// Whose display counts.
    user: u32,
    display: Option<UnixDatagram>,
}

impl Default for ToDisplay {
    fn default() -> Self {
        Self::new(files::display_socket(), getuid().as_raw())
    }
}

impl ToDisplay {
    pub fn new(socket: PathBuf, user: u32) -> Self {
        Self { socket, user, display: None }
    }

    /// Call it before each message. Fails if no program of the user is listening, even if one
    /// has left its socket behind.
    pub fn reach(&mut self) -> io::Result<()> {
        self.display = None;
        let connected = self.connect().map_err(|error| {
            io::Error::new(error.kind(), format!("{}: {error}", self.socket.display()))
        });
        self.display = Some(connected?);
        Ok(())
    }

    fn connect(&self) -> io::Result<UnixDatagram> {
        if fs::metadata(&self.socket)?.uid() != self.user {
            return Err(io::Error::other("it belongs to another user"));
        }
        let display = UnixDatagram::unbound()?;
        display.set_nonblocking(true)?;
        display.connect(&self.socket)?;
        Ok(display)
    }

    /// The error is `WouldBlock` if the display is behind.
    pub fn send(&mut self, message: &[u8]) -> io::Result<()> {
        let display = self.display.as_ref().ok_or(io::ErrorKind::NotConnected)?;
        display.send(message).map(drop)
    }
}

/// odial's end. Windows are told apart by their names on the bus.
struct Desk {
    rules: Arc<Mutex<preview::Desk<String>>>,
    /// The task that waits for the end of the window that the preview is from.
    waiting: Mutex<Option<AbortHandle>>,
}

impl Desk {
    fn rules(&self) -> MutexGuard<'_, preview::Desk<String>> {
        self.rules.lock().expect("nothing panics with it")
    }
}

// Not spawned, so that previews are used in the order they arrive.
#[interface(name = "org.odial.Settings", spawn = false)]
impl Desk {
    /// The menu for the window that was used last.
    fn current(&self) -> i32 {
        to_number(self.rules().current().menu)
    }

    /// The class, executable and title of the window that was used last.
    fn window(&self) -> (String, String, String) {
        let Window { class, executable, title } = self.rules().current().window;
        (class, executable, title)
    }

    /// Whether the settings window is the active one.
    fn is_active(&self) -> bool {
        self.rules().is_active()
    }

    /// Lets an open settings window change to that menu.
    async fn recall(&self, #[zbus(signal_emitter)] emitter: SignalEmitter<'_>) -> fdo::Result<()> {
        Ok(Self::recalled(&emitter, self.current()).await?)
    }

    #[zbus(signal)]
    async fn recalled(emitter: &SignalEmitter<'_>, menu: i32) -> zbus::Result<()>;

    /// `text` is empty for the file as it is.
    fn show(
        &self,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] connection: &Connection,
        text: &str,
        menu: i32,
    ) -> fdo::Result<()> {
        let text = (!text.is_empty()).then(|| text.to_owned());
        let draft = Draft { text, menu: to_menu(menu) };
        // A bus always adds the name.
        let name = header.sender().map(ToString::to_string).unwrap_or_default();
        let is_other = self.rules().show(name.clone(), draft);
        if !is_other.map_err(|error| fdo::Error::InvalidArgs(error.to_string()))? {
            return Ok(());
        }
        let waiting = (!name.is_empty()).then(|| {
            let (connection, rules) = (connection.clone(), self.rules.clone());
            let waiting = tokio::spawn(async move {
                if let Err(error) = has_ended(&connection, &name).await {
                    warn!("cannot tell when the settings window closes: {error}");
                }
                rules.lock().expect("nothing panics with it").leave(&name);
            });
            waiting.abort_handle()
        });
        let mut old = self.waiting.lock().expect("nothing panics with it");
        if let Some(old) = std::mem::replace(&mut *old, waiting) {
            old.abort();
        }
        Ok(())
    }
}

/// Waits until the program with this name has left the bus, which it also does if it crashes.
async fn has_ended(connection: &Connection, name: &str) -> zbus::Result<()> {
    let bus = DBusProxy::new(connection).await?;
    let mut changes = bus.receive_name_owner_changed_with_args(&[(0, name)]).await?;
    // It may have left before we listened.
    if let Ok(false) = bus.name_has_owner(name.try_into()?).await {
        return Ok(());
    }
    while let Some(change) = changes.next().await {
        if change.args()?.new_owner().is_none() {
            break;
        }
    }
    Ok(())
}

/// Offers the object for the settings window. The result has its latest preview.
pub fn serve(
    builder: Builder<'_>,
    setups: watch::Receiver<Arc<Setup>>,
    windows: watch::Receiver<Active>,
) -> (Builder<'_>, watch::Receiver<Option<Preview>>) {
    let (rules, previews) = preview::Desk::new(setups, windows);
    let desk = Desk { rules: Arc::new(Mutex::new(rules)), waiting: Mutex::default() };
    (builder.serve_at(PATH, desk), previews)
}

#[proxy(
    interface = "org.odial.Settings",
    default_service = "org.odial.Daemon",
    default_path = "/org/odial/Settings"
)]
trait Settings {
    fn current(&self) -> zbus::Result<i32>;
    fn window(&self) -> zbus::Result<(String, String, String)>;
    fn show(&self, text: &str, menu: i32) -> zbus::Result<()>;
    fn is_active(&self) -> zbus::Result<bool>;
    fn recall(&self) -> zbus::Result<()>;
    #[zbus(signal)]
    fn recalled(&self, menu: i32) -> zbus::Result<()>;
}

/// Whether the settings window is the active one, as far as odial knows.
pub async fn is_active(connection: &Connection) -> zbus::Result<bool> {
    SettingsProxy::new(connection).await?.is_active().await
}

/// Lets an open settings window change to the menu for the window that was used last.
pub async fn recall(connection: &Connection) -> zbus::Result<()> {
    SettingsProxy::new(connection).await?.recall().await
}

/// The settings window's end: tells `opened` what to begin with, if odial runs, and then odial
/// the latest draft until the sender is gone. `recalled` gets what to change to after each click
/// on the dial.
pub async fn send(
    builder: Builder<'_>,
    opened: impl FnOnce(Current),
    recalled: impl Fn(Current),
    mut drafts: watch::Receiver<Option<Draft>>,
) -> zbus::Result<()> {
    let connection = builder.method_timeout(CALL_TIMEOUT).build().await?;
    let odial = SettingsProxy::new(&connection).await?;
    let mut owners = odial.inner().receive_owner_changed().await?;
    let mut recalls = odial.receive_recalled().await?;
    match odial.current().await {
        Ok(menu) => opened(with_window(&odial, menu).await),
        // So that nobody waits for it.
        Err(_) => drop(opened),
    }
    let mut sent = None;
    loop {
        let draft = drafts.borrow_and_update().clone();
        if draft != sent
            && let Some(Draft { text, menu }) = draft.clone()
        {
            // Never empty, because a file without its last menu can be.
            let text = text.map_or(String::new(), |text| text + "\n");
            // If odial does not run, it gets the draft when it starts.
            let _ = odial.show(&text, to_number(menu)).await;
        }
        sent = draft;
        tokio::select! {
            changed = drafts.changed() => if changed.is_err() {
                return Ok(());
            },
            Some(_) = owners.next() => sent = None,
            Some(signal) = recalls.next() => {
                recalled(with_window(&odial, signal.args()?.menu).await);
            }
        }
    }
}

/// An older odial does not tell the window.
async fn with_window(odial: &SettingsProxy<'_>, menu: i32) -> Current {
    let (class, executable, title) = odial.window().await.unwrap_or_default();
    Current { menu: to_menu(menu), window: Window { class, executable, title } }
}

fn to_menu(number: i32) -> Menu {
    usize::try_from(number).map_or(Menu::Others, Menu::App)
}

fn to_number(menu: Menu) -> i32 {
    match menu {
        Menu::Others => OTHERS,
        Menu::App(index) => i32::try_from(index).unwrap_or(OTHERS),
    }
}
