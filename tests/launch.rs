//! Keep this the only test here: it changes the environment of its process, for the programs that
//! it starts.

#![cfg(target_os = "windows")]

#[path = "shared/program.rs"]
mod program;

use std::time::{Duration, Instant};
use std::{env, fs, thread};

use odial::windows::supervisor::launch;

#[test]
fn a_session_can_be_started_without_waiting_for_it() {
    let dir = tempfile::tempdir().unwrap();
    let folder = dir.path().join("odial");
    fs::create_dir(&folder).unwrap();
    // The programs end at once, because only the user can fix this.
    fs::write(folder.join("config.toml"), "[settings]\nthreshold = 0").unwrap();
    for name in ["odial.exe", "odial-display.exe"] {
        program::put(env!("CARGO_BIN_EXE_odial"), &dir.path().join(name));
    }
    for variable in ["APPDATA", "LOCALAPPDATA", "TMP", "TEMP"] {
        // SAFETY: always safe on Windows.
        unsafe { env::set_var(variable, dir.path()) };
    }
    // SAFETY: as above.
    unsafe { env::set_var("ODIAL_PIPES", format!("odial-test-launch-{}", std::process::id())) };
    let start = Instant::now();
    launch(&dir.path().join("odial.exe")).unwrap();
    assert!(start.elapsed() < Duration::from_secs(2), "it has waited");
    let log = || fs::read_to_string(folder.join("odial-session.log")).unwrap_or_default();
    while !log().contains("nothing is left to run") {
        assert!(start.elapsed() < Duration::from_secs(20), "{}", log());
        thread::sleep(Duration::from_millis(10));
    }
    assert!(launch(&dir.path().join("missing.exe")).is_err());
    // Its last moments, so that the folder can go.
    while fs::remove_file(dir.path().join("odial.exe")).is_err() {
        assert!(start.elapsed() < Duration::from_secs(20), "it does not end");
        thread::sleep(Duration::from_millis(10));
    }
}
