//! Makes a running odial use the saved configuration.
// STAND-IN: `open-settings-on-windows` replaces it. odial is never reached.

use super::window::NOT_YET;

/// Lets odial and its display read the file again, and tells whether odial runs at all.
pub fn apply() -> Result<bool, String> {
    Err(NOT_YET.into())
}
