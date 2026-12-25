//! The connection to odial.
// STAND-IN: `open-settings-on-windows` replaces it. odial is never reached.

use anyhow::bail;

use super::window::NOT_YET;
use crate::link::Link;

/// Starts to send every draft to odial.
pub fn connect() -> Link {
    Link::none()
}

/// Brings the window that is already open to the front.
pub fn raise() -> anyhow::Result<()> {
    bail!(NOT_YET)
}
