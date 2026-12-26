//! What odial runs with, and how that is replaced while it runs.

use std::path::Path;
use std::sync::Arc;

use tokio::sync::watch;
use tracing::{info, warn};

use crate::config::{Active, Config, Layout, Menu, Profile};
use crate::files;
use crate::preview::Preview;

/// A configuration that fits the touchpad.
#[derive(Debug, Clone, PartialEq)]
pub struct Setup {
    pub config: Config,
    /// Not always the one in the configuration.
    pub layout: Layout,
    /// Chosen in the settings window, if that is open.
    pub chosen: Option<Menu>,
}

#[derive(Debug, thiserror::Error)]
#[error("the touchpad {0:04x}:{1:04x} is not known; describe it in the [layout] section")]
pub struct UnknownTouchpad(u16, u16);

impl Setup {
    /// `touchpad` is its vendor and product. With `known_first`, a configured layout is only
    /// for touchpads that odial does not know.
    pub fn new(
        config: Config,
        touchpad: (u16, u16),
        known_first: bool,
    ) -> Result<Self, UnknownTouchpad> {
        let (vendor, product) = touchpad;
        let layout = config
            .layout_for(vendor, product, known_first)
            .ok_or(UnknownTouchpad(vendor, product))?;
        if config.layout.is_some_and(|configured| configured != layout) {
            warn!("ignoring the [layout] section, because an installed odial knows this touchpad");
        }
        Ok(Self { config, layout, chosen: None })
    }

    /// The functions for where the user works.
    pub fn profile_for(&self, active: &Active) -> &Profile {
        match self.chosen {
            Some(menu) if active.is_settings => self.config.profile(menu),
            _ => self.config.profile_for(&active.window),
        }
    }

    /// Reads the configuration file, see `files::load_config`.
    pub fn load(
        named: Option<&Path>,
        touchpad: (u16, u16),
        known_first: bool,
    ) -> anyhow::Result<Self> {
        let config = files::load_config(named)?;
        // Before anything else can be wrong with it: it may be the reason.
        config.warn_of_ignored();
        Ok(Self::new(config, touchpad, known_first)?)
    }
}

/// Puts together what is in the file and what the settings window shows.
pub struct Sources {
    file: Setup,
    preview: Option<Preview>,
    setups: watch::Sender<Arc<Setup>>,
}

impl Sources {
    pub fn new(file: Setup) -> (Self, watch::Receiver<Arc<Setup>>) {
        let (setups, receiver) = watch::channel(Arc::new(file.clone()));
        (Self { file, preview: None, setups }, receiver)
    }

    /// Uses what has just been loaded from now on, or keeps the old setup if there is a problem.
    pub fn reload(&mut self, loaded: anyhow::Result<Setup>) {
        match loaded {
            Ok(setup) => {
                self.file = setup;
                self.send();
                info!("using the configuration as it is now");
            }
            Err(error) => warn!("keeping the old configuration: {error:#}"),
        }
    }

    /// Uses the preview until the next one, or only the file again if there is none.
    pub fn show(&mut self, preview: Option<Preview>) {
        self.preview = preview;
        self.send();
    }

    fn send(&self) {
        let mut setup = self.file.clone();
        if let Some(Preview { config, menu }) = &self.preview {
            setup.chosen = Some(*menu);
            if let Some(config) = config {
                setup.config = setup.config.with_menus_of(config);
            }
        }
        self.setups.send_replace(Arc::new(setup));
    }
}
