//! What is special about the window.
// STAND-IN: `open-settings-on-windows` replaces it. The window does not open.

use anyhow::bail;
use iced::window::settings::PlatformSpecific;

pub const NOT_YET: &str = "the settings window does not work on Windows yet";

/// Fails if the window cannot open.
pub fn window_settings() -> anyhow::Result<PlatformSpecific> {
    bail!(NOT_YET)
}
