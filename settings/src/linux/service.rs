//! Makes a running odial use the saved configuration.

use std::path::Path;
use std::process::Command;

/// Lets odial and its display read the file again, and tells whether odial runs as a service
/// at all.
pub fn apply() -> Result<bool, String> {
    apply_with(Path::new("systemctl"))
}

/// `systemctl` is the program to ask.
pub fn apply_with(systemctl: &Path) -> Result<bool, String> {
    let run = |arguments: &[&str]| {
        let output = Command::new(systemctl).arg("--user").args(arguments).output();
        output.map_err(|error| error.to_string())
    };
    // Restarts what cannot reload, such as a service file of an older version.
    let output = run(&["try-reload-or-restart", "odial", "odial-display"])?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).trim().to_owned());
    }
    Ok(run(&["is-active", "--quiet", "odial"])?.status.success())
}

/// There, systemd starts odial, and the window does not offer to change that.
pub fn start_at_sign_in(_: bool) -> Result<(), String> {
    Err("systemd starts odial".into())
}

/// Only Windows has such a page, so the window never asks for it.
pub fn open_startup_apps() -> Result<(), String> {
    Err("systemd starts odial".into())
}
