//! The active window, and holding the pointer.
// STAND-IN: `follow-windows-desktop` replaces it. No window is known, and the pointer is not held.

use std::sync::Arc;

use tokio::sync::watch;

use super::devices::Touchpad;
use crate::config::Active;
use crate::setup::Setup;

pub struct Desktop {
    /// The active window.
    pub windows: watch::Receiver<Active>,
    /// Holds the pointer while it is true. Drop all copies before `close`.
    pub pointer: Option<watch::Sender<bool>>,
}

impl Desktop {
    pub async fn connect(
        _touchpad: &Touchpad,
        _setups: watch::Receiver<Arc<Setup>>,
    ) -> anyhow::Result<Self> {
        Ok(Self { windows: watch::channel(Active::default()).1, pointer: None })
    }

    /// Gives the pointer back.
    pub async fn close(self) {}
}
