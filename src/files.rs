//! Where odial and its display keep the files of a user.

use std::fs::{File, TryLockError};
use std::path::{Path, PathBuf};
use std::{env, fs, io};

use anyhow::Context;
use nix::unistd::getuid;

use crate::config::Config;

/// Reads the named file, or the user's file if there is one, or else uses the defaults.
pub fn load_config(named: Option<&Path>) -> anyhow::Result<Config> {
    let (path, required) = match named {
        Some(path) => (path.to_owned(), true),
        None => (user_directory("XDG_CONFIG_HOME", ".config")?.join("config.toml"), false),
    };
    let text = match fs::read_to_string(&path) {
        Err(error) if error.kind() == io::ErrorKind::NotFound && !required => String::new(),
        text => text.with_context(|| format!("cannot read {}", path.display()))?,
    };
    Config::parse(&text).with_context(|| format!("{} is invalid", path.display()))
}

/// odial's directory below an XDG base directory or its default in the home directory.
pub fn user_directory(variable: &str, default: &str) -> anyhow::Result<PathBuf> {
    let base = match absolute(variable) {
        Some(base) => base,
        None => PathBuf::from(env::var_os("HOME").context("HOME is not set")?).join(default),
    };
    Ok(base.join("odial"))
}

/// Only the user can look into it, and it is empty after a restart of the computer.
pub fn runtime_directory() -> PathBuf {
    absolute("XDG_RUNTIME_DIR").unwrap_or_else(|| format!("/run/user/{}", getuid()).into())
}

/// Where the on-screen dial listens.
pub fn display_socket() -> PathBuf {
    runtime_directory().join("odial-display.sock")
}

/// Every settings window holds a shared lock on this file while it is open.
pub fn settings_lock() -> PathBuf {
    runtime_directory().join("odial-settings.lock")
}

/// Whether someone holds the lock at that path. See `settings_lock`.
pub fn is_settings_open(lock: &Path) -> bool {
    // The lock is given back at the end, when the file is closed.
    File::open(lock).is_ok_and(|file| matches!(file.try_lock(), Err(TryLockError::WouldBlock)))
}

/// Where the on-screen dial remembers the place it was dragged to.
pub fn display_place() -> anyhow::Result<PathBuf> {
    Ok(user_directory("XDG_STATE_HOME", ".local/state")?.join("display-place"))
}

fn absolute(variable: &str) -> Option<PathBuf> {
    env::var_os(variable).map(PathBuf::from).filter(|path| path.is_absolute())
}
