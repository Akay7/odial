//! What the actions need on every platform.

use std::process::Stdio;

use tracing::warn;

use crate::config::{Action, Config, Key};
use crate::platform::output::shell;

/// Every key the configuration can send; may contain duplicates.
pub fn keys_used(config: &Config) -> Vec<Key> {
    let mut all = Vec::new();
    for function in config.functions() {
        for action in [&function.clockwise, &function.counterclockwise, &function.press] {
            if let Some(Action::Keys(keys)) = action {
                all.extend(keys);
            }
        }
        // Those of a gamepad are on another device.
        all.extend(function.wheel.filter(|wheel| !wheel.holds_gamepad()).map(|wheel| wheel.hold));
    }
    all
}

/// Starts a shell command without waiting for it. Problems are logged, because the dial can
/// go on without it. Must be called within a Tokio runtime.
pub fn run_command(command: &str) {
    let command = command.to_owned();
    let child = shell(&command).stdin(Stdio::null()).spawn();
    let mut child = match child {
        Ok(child) => child,
        Err(error) => return warn!("cannot start command {command:?}: {error}"),
    };
    tokio::spawn(async move {
        match child.wait().await {
            Ok(status) if status.success() => {}
            Ok(status) => warn!("command {command:?} failed: {status}"),
            Err(error) => warn!("command {command:?} got lost: {error}"),
        }
    });
}
