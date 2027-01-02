//! `odial --autostart`, and who may run odial, on Windows. The programs that it starts end at
//! once, because the configuration has a mistake.

#![cfg(target_os = "windows")]

#[path = "shared/program.rs"]
mod program;

use std::path::PathBuf;
use std::process::{self, Child, Command, Output, Stdio};
use std::sync::atomic::{AtomicU32, Ordering};
use std::thread::sleep;
use std::time::{Duration, Instant};
use std::{fs, io};

use odial::windows::privilege::{Elevation, Rights, TRIES, desktop_user, unless_busy};
use tempfile::TempDir;

const LIMIT: Duration = Duration::from_secs(20);

/// An installed odial with the folders and the pipes of a user who only exists here.
struct Home {
    dir: TempDir,
    pipes: String,
}

impl Home {
    fn new() -> Self {
        static COUNT: AtomicU32 = AtomicU32::new(0);
        let number = COUNT.fetch_add(1, Ordering::Relaxed);
        let home = Self {
            dir: tempfile::tempdir().unwrap(),
            pipes: format!("odial-test-autostart-{}-{number}", process::id()),
        };
        for folder in ["configuration/odial", "programs"] {
            fs::create_dir_all(home.dir.path().join(folder)).unwrap();
        }
        let mistake = "[settings]\nthreshold = 0";
        fs::write(home.dir.path().join("configuration/odial/config.toml"), mistake).unwrap();
        for name in ["odial.exe", "odial-display.exe"] {
            let program = home.dir.path().join("programs").join(name);
            program::put(env!("CARGO_BIN_EXE_odial"), &program);
        }
        home
    }

    /// The folder does not exist before odial makes it.
    fn state(&self) -> PathBuf {
        self.dir.path().join("state/odial")
    }

    fn odial(&self, arguments: &[&str]) -> Output {
        let mut command = Command::new(self.dir.path().join("programs/odial.exe"));
        command.args(arguments).env("ODIAL_PIPES", &self.pipes).env_remove("ODIAL_LOG");
        command.env("APPDATA", self.dir.path().join("configuration"));
        command.env("LOCALAPPDATA", self.dir.path().join("state"));
        command.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
        wait(command.spawn().unwrap()).unwrap()
    }

    /// Whether these arguments start odial. It leaves no trace for the next question.
    fn starts_with(&self, arguments: &[&str]) -> bool {
        let output = self.odial(arguments);
        let log = self.state().join("odial.log");
        let has_started = log.exists();
        if has_started {
            fs::remove_file(log).unwrap();
        }
        // Then the session has tried it and failed.
        let status = if has_started { 1 } else { 0 };
        assert_eq!(output.status.code(), Some(status), "{}", text(&output.stderr));
        has_started
    }
}

/// Ends it if it takes too long.
fn wait(mut child: Child) -> io::Result<Output> {
    let start = Instant::now();
    while child.try_wait()?.is_none() {
        if start.elapsed() > LIMIT {
            child.kill()?;
            child.wait()?;
            return Err(io::ErrorKind::TimedOut.into());
        }
        sleep(Duration::from_millis(10));
    }
    child.wait_with_output()
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

fn succeeds(output: &Output) {
    assert_eq!(output.status.code(), Some(0), "{}", text(&output.stderr));
}

#[test]
fn an_account_that_never_chose_has_the_start_at_sign_in() {
    let home = Home::new();
    assert!(home.starts_with(&["--autostart"]));
    // Also if it is switched on once more.
    succeeds(&home.odial(&["--autostart", "on"]));
    assert!(home.starts_with(&["--autostart"]));
}

#[test]
fn the_start_can_be_switched_off_and_on() {
    let home = Home::new();
    for time in ["first", "second"] {
        succeeds(&home.odial(&["--autostart", "off"]));
        assert!(!home.starts_with(&["--autostart"]), "the {time} time");
        // The settings window uses it when the user saves.
        assert!(home.starts_with(&["--session"]), "the {time} time");
    }
    succeeds(&home.odial(&["--autostart", "on"]));
    assert!(home.starts_with(&["--autostart"]));
    assert!(home.starts_with(&["--session"]));
}

#[test]
fn a_start_that_is_switched_off_says_so() {
    let home = Home::new();
    let output = home.odial(&["--autostart", "off"]);
    assert!(text(&output.stdout).contains("--stop"), "it goes on: {}", text(&output.stdout));
    let output = home.odial(&["--autostart"]);
    let message = text(&output.stderr);
    assert!(message.contains("--autostart on"), "{message}");
    // Nobody sees the terminal at sign-in.
    let log = fs::read_to_string(home.state().join("odial-session.log")).unwrap();
    assert!(log.contains("--autostart on"), "{log}");
}

#[test]
fn it_excludes_all_other_options() {
    let home = Home::new();
    assert!(text(&home.odial(&["--help"]).stdout).contains("--autostart"));
    for arguments in [
        ["--autostart=off", "--check"],
        ["--autostart=off", "--session"],
        ["--autostart=off", "--stop"],
        ["--autostart", "sometimes"],
    ] {
        assert_eq!(home.odial(&arguments).status.code(), Some(2), "{arguments:?}");
    }
    assert!(!home.state().exists(), "it was switched off anyway");
}

// Who may run it

const USER: Rights =
    Rights { elevation: Elevation::Reduced, session: 1, is_someone_else: false, is_test: false };

#[test]
fn ordinary_users_may_run_odial() {
    assert_eq!(USER.refusal(), None);
    // Without a second token: an account that is no administrator, or an administrator on a
    // computer that never asks. Nobody there could run it with fewer rights.
    let rights = Rights { elevation: Elevation::None, ..USER };
    assert_eq!(rights.refusal(), None);
    assert_eq!(Rights { session: 7, ..USER }.refusal(), None);
}

#[test]
fn nobody_may_run_it_with_the_rights_of_an_administrator() {
    let rights = Rights { elevation: Elevation::ByPrompt, ..USER };
    let reason = rights.refusal().unwrap();
    assert!(reason.contains("administrator"), "{reason}");
}

/// For Windows, the built-in administrator only has one set of rights, as an ordinary user does.
#[test]
fn nobody_may_run_it_at_the_desktop_of_another_user() {
    let rights = Rights { elevation: Elevation::None, is_someone_else: true, ..USER };
    let reason = rights.refusal().unwrap();
    assert!(reason.contains("signed in"), "{reason}");
}

#[test]
fn nobody_may_run_it_among_the_services() {
    for elevation in [Elevation::None, Elevation::ByPrompt, Elevation::Reduced] {
        let rights = Rights { elevation, session: 0, ..USER };
        assert!(rights.refusal().is_some(), "{elevation:?}");
    }
}

#[test]
fn tests_may_run_it_everywhere() {
    for elevation in [Elevation::None, Elevation::ByPrompt, Elevation::Reduced] {
        for session in [0, 1] {
            for is_someone_else in [false, true] {
                let rights = Rights { elevation, session, is_someone_else, is_test: true };
                assert_eq!(rights.refusal(), None);
            }
        }
    }
}

#[test]
fn windows_tells_what_this_program_may() {
    let rights = Rights::own().unwrap();
    println!("{rights:?}");
    // The mark of Windows for programs with the rights of an administrator, in any language
    let groups = text(&Command::new("whoami").arg("/groups").output().unwrap().stdout);
    let is_high = groups.contains("S-1-16-12288") || groups.contains("S-1-16-16384");
    assert!(is_high || rights.elevation != Elevation::ByPrompt, "{rights:?}");
    assert!(!rights.is_someone_else, "{rights:?}");
}

/// Seen in about one of 1000 calls while a compiler ran, and never twice in a row.
#[test]
fn windows_is_asked_again_if_it_cannot_list_the_programs_now() {
    const BUSY: i32 = 24;
    const DENIED: i32 = 5;
    let ask = |answers: &[Result<u32, i32>]| {
        let mut left = answers.iter();
        let answer = unless_busy(|| left.next().unwrap().map_err(io::Error::from_raw_os_error));
        (answer.map_err(|error| error.raw_os_error().unwrap()), left.len())
    };
    assert_eq!(ask(&[Ok(1), Ok(2)]), (Ok(1), 1));
    assert_eq!(ask(&[Err(BUSY), Err(BUSY), Ok(3), Ok(4)]), (Ok(3), 1));
    assert_eq!(ask(&[Err(DENIED), Ok(1)]), (Err(DENIED), 1), "that does not pass");
    assert_eq!(ask(&[Err(BUSY), Err(DENIED), Ok(1)]), (Err(DENIED), 1));
    assert_eq!(ask(&[Err(BUSY); TRIES + 1]), (Err(BUSY), 1), "it does not wait for ever");
}

#[test]
fn windows_tells_whose_desktop_it_is() {
    // Not on GitHub's computers, where nobody has one.
    let Some(user) = desktop_user().unwrap() else {
        println!("there is no desktop");
        return;
    };
    let own = text(&Command::new("whoami").arg("/user").output().unwrap().stdout);
    assert!(user.starts_with("S-1-") && own.contains(&user), "{user}, but this is {own}");
}
