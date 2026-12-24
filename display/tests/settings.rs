//! Opening the settings window, with a small script in its place.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use odial::files;
use odial_display::picture::strips;
use odial_display::settings::Opener;

const SIZE: u32 = 236;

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

#[test]
fn the_dial_takes_clicks_and_its_corners_do_not() {
    let strips = strips(SIZE);
    let takes = |x: f64, y: f64| {
        strips.iter().any(|strip| {
            let [left, top, width, height] = strip.map(f64::from);
            (left..left + width).contains(&x) && (top..top + height).contains(&y)
        })
    };
    let middle = f64::from(SIZE) / 2.0;
    for degrees in (0..360).step_by(5) {
        let (sin, cos) = f64::from(degrees).to_radians().sin_cos();
        assert!(takes(middle + 106.0 * sin, middle + 106.0 * cos), "{degrees} degrees, inside");
        assert!(!takes(middle + 114.0 * sin, middle + 114.0 * cos), "{degrees} degrees, outside");
    }
    assert!(takes(middle, middle) && !takes(1.0, 1.0));
    assert!(strips.len() <= 64, "{}", strips.len());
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
