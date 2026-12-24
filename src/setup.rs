//! What odial runs with, and how that is replaced while it runs.

use std::path::Path;
use std::sync::Arc;

use tokio::sync::watch;
use tracing::{info, warn};

use crate::config::{Config, Layout};
use crate::files;

/// A configuration that fits the touchpad.
#[derive(Debug, Clone, PartialEq)]
pub struct Setup {
    pub config: Config,
    /// Not always the one in the configuration.
    pub layout: Layout,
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
        Ok(Self { config, layout })
    }

    /// Reads the configuration file, see `files::load_config`.
    pub fn load(
        named: Option<&Path>,
        touchpad: (u16, u16),
        known_first: bool,
    ) -> anyhow::Result<Self> {
        Ok(Self::new(files::load_config(named)?, touchpad, known_first)?)
    }
}

/// Uses what has just been loaded from now on, or keeps the old setup if there is a problem.
pub fn reload(setups: &watch::Sender<Arc<Setup>>, loaded: anyhow::Result<Setup>) {
    match loaded {
        Ok(setup) => {
            setups.send_replace(Arc::new(setup));
            info!("using the configuration as it is now");
        }
        Err(error) => warn!("keeping the old configuration: {error:#}"),
    }
}
