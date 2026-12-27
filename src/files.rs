//! Where odial and its display keep the files of a user. `platform::files` knows the folders.

use std::fs::{File, TryLockError};
use std::path::{Path, PathBuf};
use std::{fs, io};

use anyhow::Context;

use crate::config::Config;
use crate::platform::files::{configuration, session, state};

/// The configuration that the user can write. It may not exist.
pub fn config_file() -> anyhow::Result<PathBuf> {
    Ok(configuration()?.join("config.toml"))
}

/// Reads the named file, or the user's file if there is one, or else uses the defaults.
pub fn load_config(named: Option<&Path>) -> anyhow::Result<Config> {
    let (path, required) = match named {
        Some(path) => (path.to_owned(), true),
        None => (config_file()?, false),
    };
    let text = match fs::read_to_string(&path) {
        Err(error) if error.kind() == io::ErrorKind::NotFound && !required => String::new(),
        text => text.with_context(|| format!("cannot read {}", path.display()))?,
    };
    Config::parse(&text).with_context(|| format!("{} is invalid", path.display()))
}

/// Every settings window holds a shared lock on this file while it is open.
pub fn settings_lock() -> PathBuf {
    session().join("odial-settings.lock")
}

/// Whether someone holds the lock at that path. See `settings_lock`.
pub fn is_settings_open(lock: &Path) -> bool {
    let Ok(file) = File::open(lock) else { return false };
    let result = file.try_lock();
    // Closing the file does that, too, but on Windows perhaps only some time later.
    let _ = file.unlock();
    matches!(result, Err(TryLockError::WouldBlock))
}

/// Where the on-screen dial remembers the place it was dragged to.
pub fn display_place() -> anyhow::Result<PathBuf> {
    Ok(state()?.join("display-place"))
}
