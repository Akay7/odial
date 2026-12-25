//! Whether the user is at the screen.
// STAND-IN: `follow-windows-desktop` replaces it. Nobody ever is, so the dial does nothing.

use std::io;

use crate::daemon::Presence;

pub struct Nobody;

/// Whether the user of this program is at the screen.
pub async fn connect() -> anyhow::Result<Nobody> {
    Ok(Nobody)
}

impl Presence for Nobody {
    async fn changed(&mut self) -> io::Result<()> {
        std::future::pending().await
    }

    async fn check(&mut self) -> io::Result<bool> {
        Ok(false)
    }
}
