//! Until `open-settings-on-windows`.

#![cfg(target_os = "windows")]

use std::io::Read;
use std::process::{Command, Stdio};
use std::thread::sleep;
use std::time::{Duration, Instant};

#[test]
fn on_windows_it_says_that_it_does_not_work_yet() {
    let home = tempfile::tempdir().unwrap();
    let log = home.path().join("odial").join("odial-settings.log");
    for arguments in [&[] as &[&str], &["--raise"]] {
        let mut program = Command::new(env!("CARGO_BIN_EXE_odial-settings"))
            .args(arguments)
            .env("APPDATA", home.path())
            .env("LOCALAPPDATA", home.path())
            .env("ODIAL_PIPES", home.path().file_name().unwrap())
            .env_remove("ODIAL_LOG")
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        // It must not leave a window open if it does work.
        let start = Instant::now();
        let status = loop {
            if let Some(status) = program.try_wait().unwrap() {
                break status;
            }
            if start.elapsed() > Duration::from_secs(5) {
                program.kill().unwrap();
                panic!("{arguments:?}: it does not end");
            }
            sleep(Duration::from_millis(10));
        };
        let mut message = String::new();
        program.stderr.take().unwrap().read_to_string(&mut message).unwrap();
        assert_eq!(status.code(), Some(1), "{message}");
        assert!(message.contains("does not work on Windows yet"), "{message}");
        assert_eq!(std::fs::read_to_string(&log).unwrap(), message);
        std::fs::remove_file(&log).unwrap();
    }
    let left = home.path().join("odial").read_dir().unwrap().count();
    assert_eq!((left, home.path().read_dir().unwrap().count()), (0, 1), "nothing else is left");
}

#[test]
fn it_opens_no_console() {
    let program = std::fs::read(env!("CARGO_BIN_EXE_odial-settings")).unwrap();
    let program = String::from_utf8_lossy(&program);
    let entry = program.split_once("<consoleAllocationPolicy").expect("no entry").1;
    assert!(entry.split_once("</").unwrap().0.ends_with(">detached"));
}
