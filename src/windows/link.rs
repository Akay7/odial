//! How others reach odial, and odial the on-screen dial.
// STAND-IN: `connect-windows-programs` replaces it. Nobody can ask odial for anything, a second
// odial is not noticed, and no display is ever reached.

use std::io;
use std::sync::Arc;

use tokio::sync::watch;

use super::desktop::Desktop;
use crate::daemon::Control;
use crate::preview::Preview;
use crate::setup::Setup;

/// What others ask of odial.
pub struct Link;

impl Link {
    /// A request also counts if it comes before `next`. Must be called within a Tokio runtime.
    pub fn open() -> anyhow::Result<Self> {
        Ok(Self)
    }

    /// The latest preview of the settings window.
    pub fn previews(
        &mut self,
        _desktop: &Desktop,
        _setups: watch::Receiver<Arc<Setup>>,
    ) -> anyhow::Result<watch::Receiver<Option<Preview>>> {
        Ok(watch::channel(None).1)
    }

    /// Waits for the next request. Safe to cancel.
    pub async fn next(&mut self) -> Control {
        std::future::pending().await
    }

    /// Call it last, when everything is given back.
    pub async fn close(self) {}
}

/// The way to the on-screen dial.
#[derive(Default)]
pub struct ToDisplay(());

impl ToDisplay {
    /// Call it before each message. Fails if no display of the user is listening.
    pub fn reach(&mut self) -> io::Result<()> {
        Err(io::Error::new(io::ErrorKind::NotFound, "all: not on Windows yet"))
    }

    /// The error is `WouldBlock` if the display is behind.
    pub fn send(&mut self, _message: &[u8]) -> io::Result<()> {
        Err(io::ErrorKind::NotConnected.into())
    }
}
