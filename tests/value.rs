//! `odial --value`, which only exists on Windows. Nothing here changes the volume or the
//! brightness.

use std::process::{Command, Output};

/// Runs odial with a mistake in the configuration of its user.
fn odial(arguments: &[&str]) -> Output {
    let folder = tempfile::tempdir().unwrap();
    std::fs::create_dir(folder.path().join("odial")).unwrap();
    std::fs::write(folder.path().join("odial/config.toml"), "not a configuration").unwrap();
    let mut odial = Command::new(env!("CARGO_BIN_EXE_odial"));
    for variable in ["APPDATA", "LOCALAPPDATA", "XDG_CONFIG_HOME"] {
        odial.env(variable, folder.path());
    }
    odial.args(arguments).output().unwrap()
}

#[cfg(target_os = "windows")]
#[test]
fn a_value_is_a_number_or_there_is_a_reason() {
    for name in ["volume", "brightness"] {
        let output = odial(&["--value", name]);
        let (text, reason) =
            (String::from_utf8(output.stdout).unwrap(), String::from_utf8(output.stderr).unwrap());
        if output.status.success() {
            let percent: u8 = text.trim().parse().unwrap();
            assert!(percent <= 100, "{name}: {percent}");
            assert_eq!(reason, "");
        } else {
            // A computer of GitHub has no sound and no built-in screen.
            assert_eq!((output.status.code(), text.as_str()), (Some(1), ""), "{name}: {reason}");
            assert!(reason.starts_with("odial: ") && reason.trim().len() > 10, "{reason:?}");
        }
    }
}

/// Such a command needs no other program: odial answers it itself, which is much faster.
#[cfg(target_os = "windows")]
#[test]
fn odial_knows_the_commands_that_ask_for_its_own_values() {
    use odial::windows::value::Quantity::{self, Brightness, Volume};

    let asked = Quantity::asked_by;
    assert_eq!(asked("odial --value volume"), Some(Volume));
    assert_eq!(asked("  odial  --value\tbrightness "), Some(Brightness));
    for other in [
        "",
        "odial",
        "odial --value",
        "odial --value temperature",
        "odial --value volume & echo 1",
        "odial --value volume --check",
        "echo odial --value volume",
        r"C:\odial.exe --value volume",
    ] {
        assert_eq!(asked(other), None, "{other}");
    }
}

#[cfg(target_os = "windows")]
#[test]
fn an_unknown_value_is_a_mistake_of_the_user() {
    let output = odial(&["--value", "temperature"]);
    assert_eq!(output.status.code(), Some(2));
    let reason = String::from_utf8(output.stderr).unwrap();
    assert!(reason.contains("volume") && reason.contains("brightness"), "{reason}");
    assert_eq!(odial(&["--value", "volume", "--check"]).status.code(), Some(2));
}

#[cfg(target_os = "linux")]
#[test]
fn there_are_no_values_on_linux() {
    let help = odial(&["--help"]);
    assert!(!String::from_utf8(help.stdout).unwrap().contains("--value"));
    assert_eq!(odial(&["--value", "volume"]).status.code(), Some(2));
}
