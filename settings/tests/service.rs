#![cfg(target_os = "linux")]

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use odial_settings::linux::service;

/// One test at a time: if another one starts a program while a script is being written, that
/// program holds the script open for a moment, and the script cannot be started.
static ALONE: Mutex<()> = Mutex::new(());

/// Takes the place of `systemctl` and notes what it is told.
fn fake(dir: &Path, script: &str) -> PathBuf {
    let path = dir.join("systemctl");
    let log = dir.join("log");
    fs::write(&path, format!("#!/bin/sh\necho \"$@\" >> {}\n{script}\n", log.display())).unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
    path
}

#[test]
fn both_services_are_reloaded_or_else_restarted() {
    let _alone = ALONE.lock().unwrap_or_else(|error| error.into_inner());
    let dir = tempfile::tempdir().unwrap();
    assert_eq!(service::apply_with(&fake(dir.path(), "exit 0")), Ok(true));
    assert_eq!(
        fs::read_to_string(dir.path().join("log")).unwrap(),
        "--user try-reload-or-restart odial odial-display\n--user is-active --quiet odial\n"
    );
}

#[test]
fn a_stopped_service_and_a_failure_are_told_apart() {
    let _alone = ALONE.lock().unwrap_or_else(|error| error.into_inner());
    let dir = tempfile::tempdir().unwrap();
    let stopped = fake(dir.path(), "[ \"$2\" != is-active ]");
    assert_eq!(service::apply_with(&stopped), Ok(false));
    let failing = fake(dir.path(), "echo no bus >&2; exit 1");
    assert_eq!(service::apply_with(&failing), Err("no bus".into()));
}
