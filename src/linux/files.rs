//! The folders of a user, by the rules of XDG.

use std::env;
use std::path::PathBuf;

use anyhow::Context;
use nix::unistd::getuid;

/// The help for `--config`, in all programs.
pub const CONFIG_HELP: &str = "Configuration file [default: ~/.config/odial/config.toml]";

/// Has the configuration of the user.
pub fn configuration() -> anyhow::Result<PathBuf> {
    user_directory("XDG_CONFIG_HOME", ".config")
}

/// Has what odial remembers itself. It may not exist yet.
pub fn state() -> anyhow::Result<PathBuf> {
    user_directory("XDG_STATE_HOME", ".local/state")
}

/// Only the user can look into it, and it is empty after a restart of the computer.
pub fn session() -> PathBuf {
    absolute("XDG_RUNTIME_DIR").unwrap_or_else(|| format!("/run/user/{}", getuid()).into())
}

/// Where the on-screen dial listens.
pub fn display_socket() -> PathBuf {
    session().join("odial-display.sock")
}

/// Where the desktop takes connections for Wayland.
pub fn wayland_socket() -> PathBuf {
    // A name that is a whole path takes the place of the folder.
    session().join(env::var_os("WAYLAND_DISPLAY").unwrap_or_else(|| "wayland-0".into()))
}

/// odial's directory below an XDG base directory or its default in the home directory.
fn user_directory(variable: &str, default: &str) -> anyhow::Result<PathBuf> {
    let base = match absolute(variable) {
        Some(base) => base,
        None => PathBuf::from(env::var_os("HOME").context("HOME is not set")?).join(default),
    };
    Ok(base.join("odial"))
}

fn absolute(variable: &str) -> Option<PathBuf> {
    env::var_os(variable).map(PathBuf::from).filter(|path| path.is_absolute())
}
