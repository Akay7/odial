//! What the settings window needs from Linux and KDE Plasma. `windows` offers the same names to
//! `main`.

pub mod applications;
pub mod link;
pub mod service;

use iced::window::settings::PlatformSpecific;
use odial::linux::kde;

/// What is special about the window. Fails if it cannot open.
pub fn window_settings() -> anyhow::Result<PlatformSpecific> {
    // The same as the name of the `.desktop` file, so that the desktop finds the icon.
    let application_id = kde::SETTINGS_WINDOW.into();
    Ok(PlatformSpecific { application_id, ..Default::default() })
}
