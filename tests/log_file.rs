//! The log files on Windows, with limits that are reached soon.

#![cfg(target_os = "windows")]

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use odial::windows::log::LogFile;
use tempfile::TempDir;

const LIMIT: usize = 100;

struct Folder {
    dir: TempDir,
    path: PathBuf,
}

impl Folder {
    fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("odial").join("odial.log");
        Self { dir, path }
    }

    fn older(&self) -> PathBuf {
        self.dir.path().join("odial").join("odial.old.log")
    }

    fn open(&self) -> LogFile {
        LogFile::new(self.path.clone(), LIMIT)
    }

    /// The older file and the present one, which are never too long.
    fn all(&self) -> String {
        let read = |path: &Path| {
            let text = fs::read_to_string(path).unwrap_or_default();
            assert!(text.len() <= LIMIT, "{} bytes in {}", text.len(), path.display());
            text
        };
        read(&self.older()) + &read(&self.path)
    }
}

/// Has 20 bytes.
fn message(number: usize) -> String {
    format!("message number {number:4}\n")
}

fn write(file: &mut LogFile, text: &str) {
    file.write_all(text.as_bytes()).unwrap();
}

#[test]
fn a_log_goes_on_where_it_was() {
    let folder = Folder::new();
    write(&mut folder.open(), &message(1));
    write(&mut folder.open(), &message(2));
    assert_eq!(folder.all(), message(1) + &message(2));
    assert!(!folder.older().exists());
}

#[test]
fn nothing_is_made_before_there_is_a_message() {
    let folder = Folder::new();
    drop(folder.open());
    assert!(!folder.path.parent().unwrap().exists());
}

#[test]
fn a_full_file_becomes_the_older_one() {
    let folder = Folder::new();
    let mut file = folder.open();
    for number in 0..5 {
        write(&mut file, &message(number));
    }
    assert!(!folder.older().exists(), "it is exactly full");
    write(&mut file, &message(5));
    assert_eq!(fs::read_to_string(folder.older()).unwrap().len(), LIMIT);
    assert_eq!(fs::read_to_string(&folder.path).unwrap(), message(5));
    for number in 6..100 {
        write(&mut file, &message(number));
        let expected: String = (number - 5..=number).map(message).collect();
        assert!(folder.all().ends_with(&expected), "the latest messages are missing");
    }
}

#[test]
fn two_instances_can_use_the_same_file() {
    let folder = Folder::new();
    let mut files = [folder.open(), folder.open()];
    let mut turns = [0, 1, 1, 0, 0, 0, 1].into_iter().cycle();
    for number in 0..200 {
        write(&mut files[turns.next().unwrap()], &message(number));
        assert!(folder.all().contains(&message(number)), "{number} is missing");
    }
    // One that has slept while the other one has changed the files several times.
    for number in 200..220 {
        write(&mut files[0], &message(number));
    }
    write(&mut files[1], &message(220));
    assert!(folder.all().contains(&message(219)) && folder.all().contains(&message(220)));
}

#[test]
fn a_file_that_cannot_be_renamed_is_emptied() {
    let folder = Folder::new();
    // A folder with something in it cannot be replaced.
    fs::create_dir_all(folder.older().join("in the way")).unwrap();
    let mut file = folder.open();
    for number in 0..50 {
        write(&mut file, &message(number));
        let text = fs::read_to_string(&folder.path).unwrap();
        assert!(text.len() <= LIMIT && text.ends_with(&message(number)), "{text}");
    }
}

#[test]
fn a_message_that_is_too_long_is_cut() {
    let folder = Folder::new();
    let mut file = folder.open();
    write(&mut file, &message(1));
    // Not in the middle of a letter.
    write(&mut file, &format!("{}\n", "ü".repeat(LIMIT)));
    assert_eq!(fs::read_to_string(&folder.path).unwrap(), "ü".repeat(49) + "\n");
    write(&mut file, &message(2));
    assert_eq!(folder.all(), "ü".repeat(49) + "\n" + &message(2));
}

#[test]
fn a_file_that_cannot_be_written_is_an_error_and_can_work_later() {
    let folder = Folder::new();
    fs::create_dir_all(&folder.path).unwrap();
    let mut file = folder.open();
    assert!(file.write_all(b"lost\n").is_err());
    fs::remove_dir(&folder.path).unwrap();
    write(&mut file, &message(1));
    assert_eq!(folder.all(), message(1));
}
