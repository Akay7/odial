//! What the settings window shows, and its way to odial over the session bus.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use futures_util::StreamExt;
use tokio::sync::watch;
use tokio::task::AbortHandle;
use tracing::warn;
use zbus::connection::Builder;
use zbus::fdo::{self, DBusProxy};
use zbus::message::Header;
use zbus::object_server::SignalEmitter;
use zbus::{Connection, interface, proxy};

use crate::config::{Active, Config, Menu, Window};
use crate::setup::Setup;

const PATH: &str = "/org/odial/Settings";
/// An odial that hangs must not hang the window.
const CALL_TIMEOUT: Duration = Duration::from_secs(2);
/// Stands for the menu for all other applications.
const OTHERS: i32 = -1;

/// What the dial has while the settings window is open.
#[derive(Debug, Clone, PartialEq)]
pub struct Preview {
    /// With the menus that are not saved yet, if there are any. Only the menus count.
    pub config: Option<Config>,
    /// The menu that is chosen in the window.
    pub menu: Menu,
}

/// The same before odial has read it.
#[derive(Debug, Clone, PartialEq)]
pub struct Draft {
    /// The text of a whole configuration, or nothing for the file as it is.
    pub text: Option<String>,
    pub menu: Menu,
}

/// What the user came from.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Current {
    pub menu: Menu,
    /// Empty if odial does not tell it.
    pub window: Window,
}

/// A window, by its name on the bus, and the task that waits for its end.
struct Owner {
    name: String,
    waiting: AbortHandle,
}

/// odial's end.
struct Desk {
    setups: watch::Receiver<Arc<Setup>>,
    windows: watch::Receiver<Active>,
    previews: watch::Sender<Option<Preview>>,
    /// The window that the preview is from.
    owner: Arc<Mutex<Option<Owner>>>,
}

// Not spawned, so that previews are used in the order they arrive.
#[interface(name = "org.odial.Settings", spawn = false)]
impl Desk {
    /// The menu for the window that was used last.
    fn current(&self) -> i32 {
        to_number(self.setups.borrow().config.menu_for(&self.windows.borrow().window))
    }

    /// The class, executable and title of the window that was used last.
    fn window(&self) -> (String, String, String) {
        let Window { class, executable, title } = self.windows.borrow().window.clone();
        (class, executable, title)
    }

    /// Whether the settings window is the active one.
    fn is_active(&self) -> bool {
        self.windows.borrow().is_settings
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
        let refuse = |error: String| fdo::Error::InvalidArgs(error);
        let config = match text {
            "" => None,
            text => Some(Config::parse(text).map_err(|error| refuse(error.to_string()))?),
        };
        let preview = Preview { config, menu: to_menu(menu) };
        self.previews.send_if_modified(|current| {
            let is_new = current.as_ref() != Some(&preview);
            *current = Some(preview);
            is_new
        });
        let Some(sender) = header.sender() else { return Ok(()) };
        let sender = sender.to_string();
        let mut owner = self.owner.lock().expect("nothing panics with it");
        if owner.as_ref().is_some_and(|owner| owner.name == sender) {
            return Ok(());
        }
        let waiting = tokio::spawn({
            let (connection, name) = (connection.clone(), sender.clone());
            let (owner, previews) = (self.owner.clone(), self.previews.clone());
            async move {
                if let Err(error) = has_ended(&connection, &name).await {
                    warn!("cannot tell when the settings window closes: {error}");
                }
                let mut owner = owner.lock().expect("nothing panics with it");
                // Unless another window has taken over.
                if owner.as_ref().is_some_and(|owner| owner.name == name) {
                    *owner = None;
                    previews.send_replace(None);
                }
            }
        });
        let new = Owner { name: sender, waiting: waiting.abort_handle() };
        if let Some(old) = owner.replace(new) {
            old.waiting.abort();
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
    let (previews, receiver) = watch::channel(None);
    let desk = Desk { setups, windows, previews, owner: Arc::default() };
    (builder.serve_at(PATH, desk), receiver)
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
