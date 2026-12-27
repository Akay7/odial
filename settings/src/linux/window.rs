//! What is special about the window.

use iced::window::settings::PlatformSpecific;
use iced::{Settings, Subscription, Task};
use odial::linux::{kde, scheme};

use crate::colours::Colours;
use crate::window::Message;

/// What the desktop has to know about the window. Fails if it cannot open.
pub fn window_settings() -> anyhow::Result<PlatformSpecific> {
    // The same as the name of the `.desktop` file, so that the desktop finds the icon.
    let application_id = kde::SETTINGS_WINDOW.into();
    Ok(PlatformSpecific { application_id, ..Default::default() })
}

/// Has to be called on the thread of the window, before it opens.
pub fn prepare() {}

/// The font and the size of the text.
pub fn settings() -> Settings {
    Settings::default()
}

/// `None` if they cannot be read.
pub fn colours() -> Option<Colours> {
    scheme::chosen().map(Colours::of)
}

/// What the window has to know besides clicks and keys.
pub fn events() -> Subscription<Message> {
    Subscription::none()
}

/// Does what belongs to one of these events.
pub fn follow(_message: &Message, _is_usual: bool) -> Task<Message> {
    Task::none()
}

/// Shows a window that asks something.
pub fn show() -> Task<Message> {
    Task::none()
}
