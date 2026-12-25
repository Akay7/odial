//! What the actions need on every platform.

use std::process::Stdio;

use tracing::warn;

use crate::config::{Action, Config, Key};
use crate::platform::output::shell;

/// Every key the configuration can send; may contain duplicates.
pub fn keys_used(config: &Config) -> Vec<Key> {
    let profiles = config.apps.iter().map(|app| &app.profile).chain([&config.default]);
    profiles
        .flat_map(|profile| &profile.functions)
        .flat_map(|function| std::iter::once(function).chain(function.functions.iter().flatten()))
        .flat_map(|function| [&function.clockwise, &function.counterclockwise, &function.press])
        .filter_map(|action| match action {
            Some(Action::Keys(keys)) => Some(keys),
            _ => None,
        })
        .flatten()
        .copied()
        .collect()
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
