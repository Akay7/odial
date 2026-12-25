use std::process::Command;

use odial_display::receiver::Receiver;

/// Without an environment, so it could not reach a desktop even if it tried.
#[test]
fn a_second_display_ends_with_status_2() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("display.sock");
    let _first = Receiver::bind(&path).unwrap();
    let second = Command::new(env!("CARGO_BIN_EXE_odial-display"))
        .arg("--socket")
        .arg(&path)
        .env_clear()
        .env("HOME", dir.path())
        .output()
        .unwrap();
    let message = String::from_utf8_lossy(&second.stderr).into_owned();
    assert_eq!(second.status.code(), Some(2), "{message}");
    assert!(message.contains("already running"), "{message}");
}

#[test]
fn what_is_skipped_in_the_file_is_named() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("display.sock");
    // So that the next one ends at once.
    let _first = Receiver::bind(&path).unwrap();
    let file = dir.path().join("later.toml");
    std::fs::write(&file, "[display]\nstyle = \"neon\"\n").unwrap();
    let second = Command::new(env!("CARGO_BIN_EXE_odial-display"))
        .arg("--socket")
        .arg(&path)
        .arg("--config")
        .arg(&file)
        .env_clear()
        .env("HOME", dir.path())
        .output()
        .unwrap();
    let message = String::from_utf8_lossy(&second.stderr).into_owned();
    assert!(message.contains("line 2") && message.contains("neon"), "{message}");
    assert!(message.contains("already running"), "{message}");
}
