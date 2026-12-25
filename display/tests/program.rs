//! Starts the program, without a desktop that it could reach.

use std::path::Path;
use std::process::{Command, Output};

fn display(arguments: &[&str], home: &Path) -> Output {
    Command::new(env!("CARGO_BIN_EXE_odial-display"))
        .args(arguments)
        .env_clear()
        .env("HOME", home)
        // Windows: the same folder as on Linux.
        .env("APPDATA", home.join(".config"))
        .output()
        .unwrap()
}

#[cfg(target_os = "linux")]
#[test]
fn a_second_display_ends_with_status_2() {
    use odial_display::linux::receiver::Receiver;

    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("display.sock");
    let _first = Receiver::bind(&path).unwrap();
    let second = display(&["--socket", path.to_str().unwrap()], dir.path());
    let message = String::from_utf8_lossy(&second.stderr).into_owned();
    assert_eq!(second.status.code(), Some(2), "{message}");
    assert!(message.contains("already running"), "{message}");
}

#[test]
fn a_mistake_in_the_configuration_ends_with_status_2() {
    let home = tempfile::tempdir().unwrap();
    let folder = home.path().join(".config/odial");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("config.toml"), "[display]\nposition = \"moon\"").unwrap();
    let output = display(&[], home.path());
    let message = String::from_utf8_lossy(&output.stderr).into_owned();
    assert_eq!(output.status.code(), Some(2), "{message}");
    assert!(message.contains("config.toml") && message.contains("moon"), "{message}");
}

/// Until `show-dial-on-windows`.
#[cfg(target_os = "windows")]
#[test]
fn on_windows_it_says_that_it_does_not_work_yet() {
    let home = tempfile::tempdir().unwrap();
    let output = display(&[], home.path());
    let message = String::from_utf8_lossy(&output.stderr).into_owned();
    assert_eq!(output.status.code(), Some(2), "{message}");
    assert!(message.contains("does not work on Windows yet"), "{message}");
}
