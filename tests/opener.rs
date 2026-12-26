//! Opening the settings window, with a small script in its place.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use odial::files;
use odial::opener::Opener;

/// A program that one test starts briefly holds the open files of all others, such as a lock or
/// a script that is being written. So they take turns.
static TURN: Mutex<()> = Mutex::new(());

fn my_turn() -> MutexGuard<'static, ()> {
    TURN.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Writes a line and then stays open until the file `close` exists.
fn program(folder: &Path) -> std::path::PathBuf {
    let path = folder.join("odial-settings");
    let script = format!(
        "#!/bin/sh\n[ \"$1\" = --raise ] && {{ echo raised >> {0}/raised; exit; }}\necho started >> {0}/log\nfor i in $(seq 200); do [ -e {0}/close ] && exit; sleep 0.05; done\n",
        folder.display()
    );
    fs::write(&path, script).unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
    path
}

fn starts(folder: &Path) -> usize {
    fs::read_to_string(folder.join("log")).unwrap_or_default().lines().count()
}

fn raises(folder: &Path) -> usize {
    fs::read_to_string(folder.join("raised")).unwrap_or_default().lines().count()
}

fn wait_until(mut condition: impl FnMut() -> bool) {
    let start = Instant::now();
    while !condition() {
        assert!(start.elapsed() < Duration::from_secs(10), "nothing happened");
        std::thread::sleep(Duration::from_millis(5));
    }
}

#[test]
fn only_one_window_is_opened_at_a_time() {
    let _turn = my_turn();
    let dir = tempfile::tempdir().unwrap();
    let mut opener = Opener::new(program(dir.path()), dir.path().join("lock"));
    opener.open().unwrap();
    wait_until(|| starts(dir.path()) == 1);
    assert_eq!(raises(dir.path()), 0);
    for count in 1..=3 {
        // Clicks before the last one is done are left out.
        wait_until(|| {
            opener.open().unwrap();
            raises(dir.path()) >= count
        });
    }
    fs::write(dir.path().join("close"), "").unwrap();
    wait_until(|| !opener.is_open());
    assert_eq!(starts(dir.path()), 1);
    opener.open().unwrap();
    wait_until(|| starts(dir.path()) == 2);
}

#[test]
fn a_missing_program_is_an_error_and_not_the_end() {
    let _turn = my_turn();
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("odial-settings");
    let mut opener = Opener::new(path.clone(), dir.path().join("lock"));
    let error = opener.open().unwrap_err().to_string();
    assert!(error.contains(path.to_str().unwrap()), "{error}");
    program(dir.path());
    opener.open().unwrap();
    fs::write(dir.path().join("close"), "").unwrap();
}

/// Saving restarts the display, which then does not remember the window any more.
#[test]
fn a_window_opened_by_someone_else_counts_too() {
    let _turn = my_turn();
    let dir = tempfile::tempdir().unwrap();
    let lock = dir.path().join("lock");
    // This is what the settings window does while it is open.
    let window = fs::File::create(&lock).unwrap();
    window.lock_shared().unwrap();
    let mut opener = Opener::new(program(dir.path()), lock);
    opener.open().unwrap();
    assert!(opener.is_open());
    wait_until(|| raises(dir.path()) == 1);
    assert_eq!(starts(dir.path()), 0);
    drop(window);
    assert!(!opener.is_open());
    opener.open().unwrap();
    wait_until(|| starts(dir.path()) == 1);
    fs::write(dir.path().join("close"), "").unwrap();
}

/// The window needs a moment until it has a lock of its own, and odial looks at the lock.
#[test]
fn the_settings_count_as_open_from_the_click_until_they_close() {
    let _turn = my_turn();
    let dir = tempfile::tempdir().unwrap();
    let lock = dir.path().join("lock");
    assert!(!files::is_settings_open(&lock), "there is no such file yet");
    let mut opener = Opener::new(program(dir.path()), lock.clone());
    opener.open().unwrap();
    assert!(files::is_settings_open(&lock), "at once");
    wait_until(|| starts(dir.path()) == 1);
    // A restart of the display.
    drop(opener);
    assert!(files::is_settings_open(&lock));
    fs::write(dir.path().join("close"), "").unwrap();
    wait_until(|| !files::is_settings_open(&lock));
}

#[test]
fn a_window_that_did_not_start_does_not_count() {
    let _turn = my_turn();
    let dir = tempfile::tempdir().unwrap();
    let lock = dir.path().join("lock");
    let mut opener = Opener::new(dir.path().join("missing"), lock.clone());
    assert!(opener.open().is_err());
    assert!(!files::is_settings_open(&lock));
}

/// Whoever looks at the lock holds it for an instant.
#[test]
fn a_look_at_the_lock_is_no_open_window() {
    let _turn = my_turn();
    let dir = tempfile::tempdir().unwrap();
    let lock = dir.path().join("lock");
    let look = fs::File::create(&lock).unwrap();
    look.lock().unwrap();
    let looking = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_micros(500));
        drop(look);
    });
    let mut opener = Opener::new(program(dir.path()), lock);
    opener.open().unwrap();
    looking.join().unwrap();
    wait_until(|| starts(dir.path()) == 1);
    assert_eq!(raises(dir.path()), 0);
    fs::write(dir.path().join("close"), "").unwrap();
}
