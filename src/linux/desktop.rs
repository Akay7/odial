//! What odial does with KDE while it runs. Everything goes over one connection to the session
//! bus, also what `link` offers to the settings window.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use anyhow::bail;
use tokio::sync::watch;
use tokio::task::JoinHandle;
use tokio::time::timeout;
use tracing::warn;
use zbus::Connection;
use zbus::connection::Builder;

use super::files;
use super::kde::{self, Place, PointerHold, Reports};
use super::touchpad::Touchpad;
use crate::config::Active;
use crate::daemon::UserError;
use crate::preview::Preview;
use crate::setup::Setup;

const CONNECT_TIMEOUT: Duration = Duration::from_secs(5);

/// The desktop, as far as there is one that odial knows.
pub struct Desktop {
    /// The active window.
    pub windows: watch::Receiver<Active>,
    /// Where the active window is, as long as a radial menu needs that.
    pub places: watch::Receiver<Option<Place>>,
    /// Holds the pointer while it is true. Drop all copies before `close`.
    pub pointer: Option<watch::Sender<bool>>,
    /// Wants to know whether odial's dial is on. Nobody on Linux does.
    pub dial: Option<watch::Sender<bool>>,
    /// For `Dial::follow`. No driver on Linux has a dial of its own.
    pub switch: watch::Receiver<Option<bool>>,
    /// For `link`, which gets them over the same connection.
    pub(super) previews: watch::Receiver<Option<Preview>>,
    kde: Option<Kde>,
}

impl Desktop {
    /// Goes on without KDE if that is missing, but not if odial already runs.
    pub async fn connect(
        touchpad: &Touchpad,
        setups: watch::Receiver<Arc<Setup>>,
    ) -> anyhow::Result<Self> {
        let switch = watch::channel(None).1;
        match Kde::connect(&touchpad.event, setups).await {
            Ok((kde, Reports { windows, places, previews }, pointer)) => Ok(Self {
                windows,
                places,
                pointer: Some(pointer),
                dial: None,
                switch,
                previews,
                kde: Some(kde),
            }),
            Err(zbus::Error::NameTaken) => bail!(UserError::AlreadyRunning),
            Err(error) => {
                warn!(
                    "no KDE, so there are no functions per application, and the pointer moves while the dial turns: {error}"
                );
                let windows = watch::channel(Active::default()).1;
                let previews = watch::channel(None).1;
                let places = watch::channel(None).1;
                Ok(Self { windows, places, pointer: None, dial: None, switch, previews, kde: None })
            }
        }
    }

    /// To the session bus, if KDE is there.
    pub(super) fn connection(&self) -> Option<&Connection> {
        self.kde.as_ref().map(|kde| &kde.connection)
    }

    /// Gives the pointer back and removes what odial has added to the desktop.
    pub async fn close(self) {
        drop(self.pointer);
        if let Some(kde) = self.kde {
            kde.close().await;
        }
    }
}

/// The connection to KDE and the tasks that use it.
struct Kde {
    connection: Connection,
    pointer_task: JoinHandle<()>,
    script: PathBuf,
    script_task: JoinHandle<()>,
    place_script: PathBuf,
    place_task: JoinHandle<()>,
}

impl Kde {
    async fn connect(
        event: &Path,
        setups: watch::Receiver<Arc<Setup>>,
    ) -> zbus::Result<(Self, Reports, watch::Sender<bool>)> {
        let connecting = async {
            let (connection, reports) = kde::connect(Builder::session(), setups.clone()).await?;
            kde::claim_name(&connection).await?;
            zbus::Result::Ok((connection, reports))
        };
        let (connection, reports) = timeout(CONNECT_TIMEOUT, connecting)
            .await
            .map_err(|_| zbus::Error::Failure("the session bus does not answer".into()))??;

        let state = files::state().map_err(|error| zbus::Error::Failure(error.to_string()))?;
        let mut hold = PointerHold::new(&connection, event, state.join("pointer-held")).await?;
        if let Err(error) = hold.recover().await {
            warn!("cannot give the touchpad back after an earlier crash: {error}");
        }
        let (pointer, wanted) = watch::channel(false);
        let pointer_task = tokio::spawn(hold.follow(wanted));

        let script = files::session().join("odial-active-window.js");
        let script_task = tokio::spawn({
            let (connection, script) = (connection.clone(), script.clone());
            async move {
                if let Err(error) = kde::keep_script_loaded(&connection, &script).await {
                    warn!("no longer following the active window: {error}");
                }
            }
        });
        let place_script = files::session().join("odial-window-place.js");
        let place_task = tokio::spawn({
            let (connection, script) = (connection.clone(), place_script.clone());
            async move {
                if let Err(error) = kde::keep_place_known(&connection, &script, setups).await {
                    warn!("no longer learning where windows are: {error}");
                }
            }
        });
        let kde = Self { connection, pointer_task, script, script_task, place_script, place_task };
        Ok((kde, reports, pointer))
    }

    /// Everybody has to have dropped the sender for the pointer.
    async fn close(self) {
        if let Err(error) = self.pointer_task.await {
            warn!("holding the pointer failed: {error}");
        }
        self.script_task.abort();
        if let Err(error) = kde::unload_script(&self.connection, &self.script).await {
            warn!("cannot remove the script from KWin: {error}");
        }
        self.place_task.abort();
        if let Err(error) = kde::forget_place(&self.connection, &self.place_script).await {
            warn!("cannot remove the script for windows from KWin: {error}");
        }
    }
}
