//! What decides whether odial starts at sign-in on Windows: what the installer and an
//! administrator have set, which is only read here, and the wish of the user.

#![cfg(target_os = "windows")]

use std::fs;

use odial::windows::autostart::{Choice, Entry};

const COMMAND: &str = r#""C:\Program Files\odial\odial.exe" --autostart"#;

fn entry(command: Option<&str>, approval: Option<&[u8]>) -> Entry {
    Entry { command: command.map(Into::into), approval: approval.map(Into::into) }
}

#[test]
fn windows_starts_an_installed_odial() {
    assert!(entry(Some(COMMAND), None).is_in_use());
    // After it was switched off and on again among the startup apps
    assert!(entry(Some(COMMAND), Some(&[2, 0, 0, 0])).is_in_use());
    assert!(entry(Some(COMMAND), Some(&[6, 0, 0, 0])).is_in_use());
}

#[test]
fn windows_does_not_start_one_that_nobody_installed() {
    assert!(!entry(None, None).is_in_use());
    // What Windows remembers of an earlier one
    assert!(!entry(None, Some(&[2, 0, 0, 0])).is_in_use());
    // An entry that somebody made does not ask for the wish of the user.
    assert!(!entry(Some(r"C:\odial\odial.exe --session"), None).is_in_use());
}

#[test]
fn an_administrator_can_switch_it_off_for_all() {
    let since = [3, 0, 0, 0, 0x20, 0x6e, 0x5b, 0x1a, 0x5d, 0x76, 0xdc, 1];
    assert!(!entry(Some(COMMAND), Some(&since)).is_in_use());
    assert!(entry(Some(COMMAND), Some(&since)).is_switched_off());
}

#[test]
fn only_an_installed_odial_can_be_switched_off() {
    assert!(!entry(Some(COMMAND), None).is_switched_off());
    assert!(!entry(Some(COMMAND), Some(&[2, 0, 0, 0])).is_switched_off());
    // Nobody has installed it, or not with this entry, so nothing is missing.
    assert!(!entry(None, None).is_switched_off());
    assert!(!entry(None, Some(&[3, 0, 0, 0])).is_switched_off());
    let own = Some(r"C:\odial\odial.exe --session");
    assert!(!entry(own, Some(&[3, 0, 0, 0])).is_switched_off());
}

#[test]
fn everybody_may_look_what_windows_starts() {
    // It fails if Windows refuses. What is there depends on the computer.
    println!("{:?}", Entry::read().unwrap());
}

#[test]
fn a_choice_is_kept_until_the_next_one() {
    let dir = tempfile::tempdir().unwrap();
    // It does not exist yet, as in a new account.
    let folder = dir.path().join("odial");
    let choice = Choice::in_folder(&folder);
    assert!(choice.is_on(), "for everybody who never chose");
    choice.set(true).unwrap();
    assert!(!folder.exists(), "there is nothing to remember");
    for on in [false, false, true, true, false] {
        choice.set(on).unwrap();
        assert_eq!(Choice::in_folder(&folder).is_on(), on);
    }
}

#[test]
fn a_choice_that_cannot_be_kept_is_an_error() {
    let dir = tempfile::tempdir().unwrap();
    let folder = dir.path().join("odial");
    fs::write(&folder, "a file is in the way").unwrap();
    let choice = Choice::in_folder(&folder);
    let error = format!("{:#}", choice.set(false).unwrap_err());
    assert!(error.contains("autostart-off"), "{error}");
    assert!(choice.is_on());
}
