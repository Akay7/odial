//! What the settings window shows on the dial. How it reaches odial belongs to the platform.

use std::sync::Arc;

use tokio::sync::watch;

use crate::config::{Active, Config, ConfigError, Menu, Window};
use crate::setup::Setup;

/// What the dial has while the settings window is open.
#[derive(Debug, Clone, PartialEq)]
pub struct Preview {
    /// With the menus that are not saved yet, if there are any. Only the menus count.
    pub config: Option<Config>,
    /// The menu that is chosen in the window.
    pub menu: Menu,
}

/// The same before odial has read it.
#[derive(Debug, Clone, PartialEq)]
pub struct Draft {
    /// The text of a whole configuration, or nothing for the file as it is.
    pub text: Option<String>,
    pub menu: Menu,
}

/// What the user came from.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Current {
    pub menu: Menu,
    /// Empty if odial does not tell it.
    pub window: Window,
}

/// odial's end. `Id` is what the connection tells the settings windows apart by.
pub struct Desk<Id> {
    setups: watch::Receiver<Arc<Setup>>,
    windows: watch::Receiver<Active>,
    previews: watch::Sender<Option<Preview>>,
    /// The window that the preview is from.
    owner: Option<Id>,
}

impl<Id: PartialEq> Desk<Id> {
    /// The receiver has the latest preview.
    pub fn new(
        setups: watch::Receiver<Arc<Setup>>,
        windows: watch::Receiver<Active>,
    ) -> (Self, watch::Receiver<Option<Preview>>) {
        let (previews, receiver) = watch::channel(None);
        (Self { setups, windows, previews, owner: None }, receiver)
    }

    /// The window that was used last, and its menu.
    pub fn current(&self) -> Current {
        let window = self.windows.borrow().window.clone();
        Current { menu: self.setups.borrow().config.menu_for(&window), window }
    }

    /// Whether the settings window is the active one.
    pub fn is_active(&self) -> bool {
        self.windows.borrow().is_settings
    }

    /// Uses the draft of a window from now on, also instead of that of another one. Tells
    /// whether it is another one: then call `leave` when it ends, however it does.
    pub fn show(&mut self, window: Id, draft: Draft) -> Result<bool, ConfigError> {
        let config = draft.text.as_deref().map(Config::parse).transpose()?;
        let preview = Preview { config, menu: draft.menu };
        self.previews.send_if_modified(|current| {
            let is_new = current.as_ref() != Some(&preview);
            *current = Some(preview);
            is_new
        });
        let is_other = self.owner.as_ref() != Some(&window);
        self.owner = Some(window);
        Ok(is_other)
    }

    /// Ends the preview with its window, unless another one has taken over.
    pub fn leave(&mut self, window: &Id) {
        if self.owner.as_ref() == Some(window) {
            self.owner = None;
            self.previews.send_replace(None);
        }
    }
}
