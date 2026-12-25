//! Until `open-settings-on-windows`.

#![cfg(target_os = "windows")]

use std::io::Read;
use std::process::{Command, Stdio};
use std::thread::sleep;
use std::time::{Duration, Instant};

#[test]
fn on_windows_it_says_that_it_does_not_work_yet() {
    let home = tempfile::tempdir().unwrap();
    for arguments in [&[] as &[&str], &["--raise"]] {
        let mut program = Command::new(env!("CARGO_BIN_EXE_odial-settings"))
            .args(arguments)
            .env("APPDATA", home.path())
            .env("LOCALAPPDATA", home.path())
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
    }
    assert_eq!(home.path().read_dir().unwrap().count(), 0, "nothing is left behind");
}
