//! Reading the configuration again while the display runs.

use odial::config::{Config, Display};
use odial::platform::log;

/// What the configuration that has just been loaded says, or the old one if there is a problem.
pub fn display(old: Display, loaded: anyhow::Result<Config>) -> Display {
    match loaded {
        Ok(config) => config.display,
        Err(error) => {
            let text = format_args!("keeping the old configuration: {error:#}");
            log::problem("odial-display", text);
            old
        }
    }
}
