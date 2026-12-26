//! The folders of a user on Windows.

#![cfg(target_os = "windows")]

use std::env;
use std::fs::File;
use std::path::Path;

use odial::files;
use odial::windows::files::state;

fn set(variable: &str, value: impl AsRef<Path>) {
    // SAFETY: always safe on Windows.
    unsafe { env::set_var(variable, value.as_ref()) };
}

/// All in one test, because the variables belong to the whole process.
#[test]
fn the_folders_come_from_the_environment() {
    let dir = tempfile::tempdir().unwrap();
    let (roaming, local) = (dir.path().join("Roaming"), dir.path().join("Local"));
    set("APPDATA", &roaming);
    set("LOCALAPPDATA", &local);
    // For the last part, which must not make a folder in the real one.
    set("TMP", dir.path());
    set("TEMP", dir.path());
    assert_eq!(files::config_file().unwrap(), roaming.join("odial").join("config.toml"));
    assert_eq!(state().unwrap(), local.join("odial"));
    assert_eq!(files::display_place().unwrap(), local.join("odial").join("display-place"));

    let lock = files::settings_lock();
    assert_eq!(lock, local.join("odial").join("odial-settings.lock"));
    assert!(!files::is_settings_open(&lock));
    let window = File::create(&lock).expect("the folder exists");
    assert!(!files::is_settings_open(&lock));
    window.lock_shared().unwrap();
    assert!(files::is_settings_open(&lock));
    drop(window);
    assert!(!files::is_settings_open(&lock));
    assert!(!roaming.exists(), "whoever saves a configuration makes that folder");

    for value in ["", "odial", r"\odial", "C:odial"] {
        set("APPDATA", value);
        set("LOCALAPPDATA", value);
        for (folder, variable) in [(files::config_file(), " APPDATA"), (state(), "LOCALAPPDATA")] {
            let error = format!(" {:#}", folder.expect_err(value));
            assert!(error.contains(variable), "{error}");
        }
        let lock = files::settings_lock();
        assert!(lock.starts_with(dir.path()) && lock.parent().unwrap().is_dir(), "{lock:?}");
    }
}
