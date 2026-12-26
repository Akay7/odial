//! The folders of a user. They come from the environment, so that tests can use others.

use std::path::PathBuf;
use std::{env, fs};

use anyhow::Context;

/// The help for `--config`, in all programs.
pub const CONFIG_HELP: &str = r"Configuration file [default: %APPDATA%\odial\config.toml]";

/// Has the configuration of the user.
pub fn configuration() -> anyhow::Result<PathBuf> {
    folder("APPDATA")
}

/// Has what odial remembers itself. It may not exist yet.
pub fn state() -> anyhow::Result<PathBuf> {
    folder("LOCALAPPDATA")
}

/// For files that only matter while programs of odial run. It exists, if that is possible.
///
/// Windows has no folder that is emptied at the end of a session, so nothing may rely on that.
pub fn session() -> PathBuf {
    let folder = state().unwrap_or_else(|_| env::temp_dir().join("odial"));
    // Without it, opening the file fails, and that error says more.
    let _ = fs::create_dir_all(&folder);
    folder
}

fn folder(variable: &str) -> anyhow::Result<PathBuf> {
    let base = env::var_os(variable).map(PathBuf::from).filter(|path| path.is_absolute());
    Ok(base.with_context(|| format!("{variable} is not set to a complete path"))?.join("odial"))
}
