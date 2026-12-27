//! Reading the configuration again while the display runs.

use odial::config::{Config, Display};
use odial::platform::log;

/// Says what of the configuration has no effect.
pub fn name_ignored(config: &Config) {
    for note in &config.ignored {
        let text = format_args!("ignoring a part of the configuration, {note}");
        log::problem("odial-display", text);
    }
}

/// What the configuration that has just been loaded says, or the old one if there is a problem.
pub fn display(old: Display, loaded: anyhow::Result<Config>) -> Display {
    match loaded {
        Ok(config) => {
            name_ignored(&config);
            config.display
        }
        Err(error) => {
            let text = format_args!("keeping the old configuration: {error:#}");
            log::problem("odial-display", text);
            old
        }
    }
}
