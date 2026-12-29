//! Media keys while the user holds Shift, Ctrl or Alt. A key that odial presses would arrive in
//! KDE Plasma together with the held one, and Plasma does nothing for Ctrl and Volume Up. So odial
//! asks which action belongs to the key, and lets Plasma carry it out.

use std::time::Duration;

use tokio::sync::{mpsc, watch};
use tokio::time::{Instant, timeout_at};
use tracing::{debug, warn};
use zbus::proxy::CacheProperties;
use zbus::{Connection, OwnedObjectPath, proxy};

use crate::config::{Key, Modifier};

/// How long a step may take until Plasma has said what it does. An answer takes milliseconds,
/// unless Plasma hangs. Later, the finger has gone, and someone else may be at the screen.
pub const PATIENCE: Duration = Duration::from_millis(500);

/// An action with its unique and its friendly name, the same for its component and its context,
/// then its keys now and by default.
type Info = (String, String, String, String, String, String, Vec<i32>, Vec<i32>);

#[proxy(
    interface = "org.kde.KGlobalAccel",
    default_service = "org.kde.kglobalaccel",
    default_path = "/kglobalaccel"
)]
trait GlobalShortcuts {
    /// `key` is a number of Qt, with those of the held keys.
    #[zbus(name = "getGlobalShortcutsByKey")]
    fn by_key(&self, key: i32) -> zbus::Result<Vec<Info>>;
    #[zbus(name = "getComponent")]
    fn component(&self, name: &str) -> zbus::Result<OwnedObjectPath>;
}

#[proxy(interface = "org.kde.kglobalaccel.Component", default_service = "org.kde.kglobalaccel")]
trait Component {
    /// Whether its program runs. The shortcuts of others are still known.
    #[zbus(name = "isActive")]
    fn is_active(&self) -> zbus::Result<bool>;
    #[zbus(name = "invokeShortcut")]
    fn invoke(&self, action: &str, context: &str) -> zbus::Result<()>;
}

struct Step {
    key: Key,
    held: Modifier,
    /// Afterwards, it is left out.
    deadline: Instant,
}

/// Hands media keys to Plasma while a key is held.
pub struct Shortcuts {
    held: watch::Receiver<Option<Modifier>>,
    steps: mpsc::UnboundedSender<Step>,
}

impl Shortcuts {
    /// `press` is for keys that mean nothing to Plasma. Must be called within a Tokio runtime.
    pub fn new(
        connection: &Connection,
        held: watch::Receiver<Option<Modifier>>,
        press: impl Fn(Key) + Send + 'static,
    ) -> Self {
        let (steps, waiting) = mpsc::unbounded_channel();
        tokio::spawn(carry_out(connection.clone(), waiting, press));
        Self { held, steps }
    }

    /// Whether these keys are taken care of. If not, they have to be pressed.
    pub fn take(&self, keys: &[Key]) -> bool {
        let (Some(held), [key]) = (*self.held.borrow(), keys) else { return false };
        let step = Step { key: *key, held, deadline: Instant::now() + PATIENCE };
        number(*key).is_some() && self.steps.send(step).is_ok()
    }
}

/// One after the other, until nobody can send more.
async fn carry_out(
    connection: Connection,
    mut steps: mpsc::UnboundedReceiver<Step>,
    press: impl Fn(Key),
) {
    // Later problems are nothing new.
    let mut is_named = false;
    while let Some(Step { key, held, deadline }) = steps.recv().await {
        let is_late = || Instant::now() >= deadline;
        if is_late() {
            debug!("too late to ask for {}", key.name());
            continue;
        }
        let answer = timeout_at(deadline, find(&connection, key, held)).await;
        // `timeout_at` prefers an answer that came while odial was stopped.
        if answer.is_ok() && is_late() {
            debug!("too late for {}", key.name());
            continue;
        }
        let action = match answer {
            Ok(Ok(action)) => action,
            Ok(Err(error)) => {
                if !std::mem::replace(&mut is_named, true) {
                    warn!(
                        "cannot ask Plasma what {} does while a key is held: {error}",
                        key.name()
                    );
                }
                None
            }
            Err(_) => {
                if !std::mem::replace(&mut is_named, true) {
                    warn!("Plasma does not say what {} does, so steps are left out", key.name());
                }
                continue;
            }
        };
        let Some((component, action, context)) = action else {
            press(key);
            continue;
        };
        // The key is not pressed as well after an error, because the action may have happened.
        if let Err(error) = component.invoke(&action, &context).await {
            warn!("Plasma did not carry out {action}: {error}");
        }
    }
}

/// What Plasma does for the key together with the held one, or else for the key alone: the
/// component, the action and its context.
async fn find(
    connection: &Connection,
    key: Key,
    held: Modifier,
) -> zbus::Result<Option<(ComponentProxy<'static>, String, String)>> {
    let Some(alone) = number(key) else { return Ok(None) };
    let shortcuts = GlobalShortcutsProxy::builder(connection)
        .cache_properties(CacheProperties::No)
        .build()
        .await?;
    for number in [alone | modifier(held), alone] {
        for (action, _, component, _, context, ..) in shortcuts.by_key(number).await? {
            let component = ComponentProxy::builder(connection)
                .path(shortcuts.component(&component).await?)
                .cache_properties(CacheProperties::No)
                .build()
                .await?;
            if component.is_active().await? {
                return Ok(Some((component, action, context)));
            }
        }
    }
    Ok(None)
}

/// `Qt::KeyboardModifier`
fn modifier(modifier: Modifier) -> i32 {
    match modifier {
        Modifier::Shift => 0x0200_0000,
        Modifier::Ctrl => 0x0400_0000,
        Modifier::Alt => 0x0800_0000,
    }
}

/// `Qt::Key` of a key that means the same in every layout, and nothing to most applications.
fn number(key: Key) -> Option<i32> {
    let number = match key {
        Key::KEY_VOLUMEDOWN => 0x70,
        Key::KEY_MUTE => 0x71,
        Key::KEY_VOLUMEUP => 0x72,
        Key::KEY_PLAYPAUSE | Key::KEY_PLAYCD | Key::KEY_PLAY => 0x80,
        Key::KEY_STOPCD => 0x81,
        Key::KEY_PREVIOUSSONG => 0x82,
        Key::KEY_NEXTSONG => 0x83,
        Key::KEY_PAUSECD => 0x85,
        Key::KEY_BRIGHTNESSUP => 0xb2,
        Key::KEY_BRIGHTNESSDOWN => 0xb3,
        Key::KEY_KBDILLUMTOGGLE => 0xb4,
        Key::KEY_KBDILLUMUP => 0xb5,
        Key::KEY_KBDILLUMDOWN => 0xb6,
        Key::KEY_REWIND => 0xc5,
        Key::KEY_FASTFORWARD => 0x102,
        Key::KEY_MICMUTE => 0x113,
        _ => return None,
    };
    Some(0x0100_0000 | number)
}
