//! Runs programs that get a group from their file, as the installed odial does. A user
//! namespace makes that possible without root.

#![cfg(target_os = "linux")]

use std::env;
use std::fs::{self, File};
use std::io;
use std::process::{Command, Output};

use nix::errno::Errno;
use nix::sys::prctl;
use nix::unistd::{Gid, getgid, getresgid, setresgid};
use odial::linux::privilege::with_granted_group;

/// A group that the namespace takes from the user's subordinate ids.
const GROUP: u32 = 1;
/// Tells `inside_a_program_with_the_group` which file only `GROUP` can read.
const SECRET: &str = "ODIAL_TEST_SECRET";

/// Runs `script` as the current user with `$1` being a copy of `program` that grants `GROUP`
/// and `$2` a file that only `GROUP` can read. `None` if the system does not allow it.
fn with_group(program: &str, script: &str) -> Option<Output> {
    // Not in /tmp, where setgid is often switched off.
    let directory = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).unwrap();
    let run = |program: &str, script: &str| {
        let copy = directory.path().join("program");
        let secret = directory.path().join("secret");
        fs::copy(program, &copy).unwrap();
        // Not valid as a configuration either, so that no test can start a real dial.
        fs::write(&secret, "not a configuration").unwrap();
        let setup = format!(
            "chgrp {GROUP} \"$1\"; chmod 2755 \"$1\"; chown {GROUP}:{GROUP} \"$2\"; chmod 640 \"$2\"
             exec setpriv --inh-caps=-all --ambient-caps=-all sh -c '{script}' sh \"$1\" \"$2\""
        );
        let output = Command::new("unshare")
            .args(["--map-current-user", "--map-auto", "--keep-caps", "sh", "-ec", &setup, "sh"])
            .args([&copy, &secret])
            .output();
        fs::remove_file(copy).unwrap();
        fs::remove_file(secret).unwrap();
        output
    };
    // Where namespaces are forbidden, as in Docker, the `unshare` in `run` would never end.
    let namespaces = Command::new("unshare").args(["--user", "true"]).output();
    let allowed = namespaces.is_ok_and(|output| output.status.success());
    // Only the granted group lets a copy of `cat` read the file.
    let granted = || run("/usr/bin/cat", r#"! cat "$2" 2>/dev/null && "$1" "$2""#);
    if !allowed || !granted().is_ok_and(|output| output.status.success()) {
        eprintln!("skipped: programs cannot get a group from their file here");
        return None;
    }
    Some(run(program, script).unwrap())
}

fn text(output: &Output) -> String {
    let (stdout, stderr) = (&output.stdout, &output.stderr);
    format!("{}{}", String::from_utf8_lossy(stdout), String::from_utf8_lossy(stderr))
}

#[test]
fn the_group_opens_the_devices_and_cannot_come_back() {
    let this = env::current_exe().unwrap();
    let script =
        format!(r#"{SECRET}="$2" exec "$1" --exact inside_a_program_with_the_group --nocapture"#);
    let Some(output) = with_group(this.to_str().unwrap(), &script) else { return };
    assert!(output.status.success(), "{}", text(&output));
    assert!(text(&output).contains("everything checked"), "{}", text(&output));
}

/// Does nothing unless started by `the_group_opens_the_devices_and_cannot_come_back`.
#[test]
fn inside_a_program_with_the_group() {
    let Some(secret) = env::var_os(SECRET) else { return };
    let (own, group) = (getgid(), Gid::from_raw(GROUP));
    assert_eq!(getresgid().unwrap().effective, group);

    let (device, granted) = with_granted_group(|| File::open(&secret)).unwrap();
    let mut device = device.unwrap();
    assert!(granted);
    assert_eq!(io::read_to_string(&mut device).unwrap(), "not a configuration");

    let groups = getresgid().unwrap();
    assert_eq!((groups.real, groups.effective, groups.saved), (own, own, own));
    assert_eq!(setresgid(own, group, own), Err(Errno::EPERM));
    assert!(File::open(&secret).is_err());
    assert!(!prctl::get_dumpable().unwrap());

    // What the dial starts gets neither the file nor the group.
    let child = Command::new("sh")
        .args(["-c", "ls -l /proc/self/fd; cat \"$0\""])
        .arg(&secret)
        .output()
        .unwrap();
    assert!(!child.status.success());
    assert!(!String::from_utf8_lossy(&child.stdout).contains("secret"), "{}", text(&child));
    println!("everything checked");
}

#[test]
fn without_a_granted_group_nothing_changes() {
    assert_eq!(with_granted_group(|| 7).unwrap(), (7, false));
    assert!(prctl::get_dumpable().unwrap());
}

#[test]
fn odial_does_not_use_the_group_to_read_its_configuration() {
    let odial = env!("CARGO_BIN_EXE_odial");
    for arguments in ["--check --config", "--config"] {
        let script = format!(r#""$1" {arguments} "$2""#);
        let Some(output) = with_group(odial, &script) else { return };
        assert_eq!(output.status.code(), Some(2), "{}", text(&output));
        assert!(text(&output).contains("Permission denied"), "{}", text(&output));
    }
}
