//! Opening the settings window, with a small script in its place.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError, mpsc};
use std::thread;
use std::time::{Duration, Instant};

use odial::files;
use odial::opener::Opener;

/// A program that one test starts briefly holds the open files of all others, such as a lock or
/// a script that is being written. So they take turns.
static TURN: Mutex<()> = Mutex::new(());

fn my_turn() -> MutexGuard<'static, ()> {
    TURN.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Takes the place of the program. It writes a line and then stays open until the file `close`
/// exists, but not for longer than ten seconds.
#[cfg(target_os = "linux")]
fn program(folder: &Path) -> PathBuf {
    use std::os::unix::fs::PermissionsExt;

    let path = folder.join("odial-settings");
    let script = format!(
        "#!/bin/sh\n[ \"$1\" = --raise ] && {{ echo raised >> {0}/raised; exit; }}\necho started >> {0}/log\nfor i in $(seq 200); do [ -e {0}/close ] && exit; sleep 0.05; done\n",
        folder.display()
    );
    fs::write(&path, script).unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
    path
}

/// Here, `ping` is the only way to wait for a moment.
#[cfg(target_os = "windows")]
fn program(folder: &Path) -> PathBuf {
    let path = folder.join("odial-settings.cmd");
    let script = "@echo off\r\ncd /d \"%~dp0\"\r\n\
                  if \"%~1\"==\"--raise\" (echo raised>>raised& exit)\r\n\
                  echo started>>log\r\n\
                  for /l %%i in (1,1,10) do (if exist close (exit) else ping -n 2 127.0.0.1 >nul)\r\n";
    fs::write(&path, script).unwrap();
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
    // The script would not do on Windows, where `cmd.exe` starts and does not find it.
    let name = if cfg!(target_os = "windows") { "odial-settings.exe" } else { "odial-settings" };
    let path = dir.path().join(name);
    let mut opener = Opener::new(path.clone(), dir.path().join("lock"));
    let error = opener.open().unwrap_err().to_string();
    assert!(error.contains(path.to_str().unwrap()), "{error}");
    #[cfg(target_os = "linux")]
    program(dir.path());
    #[cfg(target_os = "windows")]
    fs::copy(r"C:\Windows\System32\hostname.exe", &path).unwrap();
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
    let start = Instant::now();
    opener.open().unwrap();
    // Others could only be looking at the lock.
    assert!(start.elapsed() >= Duration::from_millis(20), "it has not waited for them");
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

/// Without its `.exe` it would never be found.
#[cfg(target_os = "windows")]
#[test]
fn the_program_beside_this_one_is_used() {
    let own = std::env::current_exe().unwrap();
    let program = odial::windows::started::settings_program();
    assert_eq!(program, own.with_file_name("odial-settings.exe"));
}

/// Whoever looks at the lock holds it for an instant.
#[test]
fn a_look_at_the_lock_is_no_open_window() {
    let _turn = my_turn();
    let dir = tempfile::tempdir().unwrap();
    let lock = dir.path().join("lock");
    let look = fs::File::create(&lock).unwrap();
    look.lock().unwrap();
    let mut opener = Opener::new(program(dir.path()), lock);
    assert!(opener.is_open(), "it looks like that");
    // With a limit, because it would wait for this lock for ever if it did not look again.
    let (done, opened) = mpsc::channel();
    thread::spawn(move || {
        opener.open_with(|| drop(look)).unwrap();
        let _ = done.send(opener);
    });
    let _opener = opened.recv_timeout(Duration::from_secs(10)).expect("it still waits");
    wait_until(|| starts(dir.path()) == 1);
    assert_eq!(raises(dir.path()), 0);
    fs::write(dir.path().join("close"), "").unwrap();
}
