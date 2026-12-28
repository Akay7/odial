//! Commands of the user, which run in the shell of the system: `sh` or `cmd`.

#[path = "shared/listener.rs"]
mod listener;

use std::io::{self, Write};
use std::path::Path;
use std::process::Stdio;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use std::{env, fs};

use odial::output::run_command;
use odial::platform::output::{read, text};
use tokio::process::Command;

/// Enough for everything that should happen, also on a busy computer.
const PATIENCE: Duration = Duration::from_secs(30);

/// Tells tests that another one starts where to write. Without it they do nothing.
const REPORT: &str = "ODIAL_TEST_REPORT";

/// This program with one of these tests, and with `REPORT`. It ends with what this returns.
fn test(name: &str, report: &Path) -> Command {
    let mut test = Command::new(env::current_exe().unwrap());
    test.args(["--exact", name]).env(REPORT, report).stdout(Stdio::null()).kill_on_drop(true);
    test
}

/// The one for this system.
fn either<T>(linux: T, windows: T) -> T {
    if cfg!(target_os = "windows") { windows } else { linux }
}

/// Waits until a command has written this into the file.
async fn wait_for(file: &Path, expected: &str) {
    let start = Instant::now();
    loop {
        let text = fs::read_to_string(file).unwrap_or_default();
        if text.trim() == expected {
            return;
        }
        assert!(start.elapsed() < PATIENCE, "it has {text:?} instead of {expected:?}");
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
}

/// Writes a script that says "started" in a file of that name, and after some seconds "late" in
/// another one. It ends by itself, so that it does no harm if nobody stops it.
fn slow_script(directory: &Path, seconds: u64) -> String {
    let (name, text) = either(
        (
            "slow.sh",
            format!(
                "cd \"$(dirname \"$0\")\"; echo started > started; sleep {seconds}; echo late > late"
            ),
        ),
        (
            "slow.cmd",
            // It waits for a second between two of them.
            format!(
                "@cd /d \"%~dp0\"\r\n@echo started> started\r\n\
                 @ping -n {} 127.0.0.1 >nul\r\n@echo late> late\r\n",
                seconds + 1
            ),
        ),
    );
    let path = directory.join(name);
    fs::write(&path, text).unwrap();
    either(format!("sh '{}'", path.display()), format!("\"{}\"", path.display()))
}

// Without waiting for them

#[tokio::test]
async fn commands_run_without_being_waited_for() {
    let dir = tempfile::tempdir().unwrap();
    let script = slow_script(dir.path(), 3);
    run_command(&script);
    assert!(!dir.path().join("late").exists(), "it was waited for");
    wait_for(&dir.path().join("started"), "started").await;
    wait_for(&dir.path().join("late"), "late").await;
}

#[derive(Clone, Default)]
struct Log(Arc<Mutex<Vec<u8>>>);

impl Write for Log {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0.lock().unwrap().write(bytes)
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

#[tokio::test]
async fn commands_that_fail_or_cannot_start_are_logged() {
    let log = Log::default();
    let writer = log.clone();
    listener::keep_another();
    let subscriber = tracing_subscriber::fmt().with_writer(move || writer.clone()).finish();
    let _guard = tracing::subscriber::set_default(subscriber);
    run_command("impossible\0command");
    run_command("exit 3");
    let start = Instant::now();
    loop {
        let text = String::from_utf8(log.0.lock().unwrap().clone()).unwrap();
        if text.contains("impossible") && text.contains("exit 3") {
            break;
        }
        assert!(start.elapsed() < PATIENCE, "{text}");
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
}

#[tokio::test]
async fn commands_cannot_read_the_terminal() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("end");
    // An input that stays open, like that of a terminal. The one of this test may be empty.
    let _test = test("with_an_open_input", &file).stdin(Stdio::piped()).spawn().unwrap();
    wait_for(&file, "end").await;
}

#[tokio::test]
async fn with_an_open_input() {
    let Some(file) = env::var_os(REPORT) else { return };
    // Both read until the end of their input.
    let end = Path::new(&file).display();
    run_command(&either(
        format!("cat; echo end > '{end}'"),
        format!("findstr x & echo end> \"{end}\""),
    ));
    wait_for(Path::new(&file), "end").await;
}

// Values

#[tokio::test]
async fn the_output_of_a_command_is_read() {
    let output = read("echo 45", PATIENCE).await.unwrap();
    assert!(output.status.success());
    assert_eq!(String::from_utf8_lossy(&output.stdout).trim(), "45");
}

#[tokio::test]
async fn a_failure_is_no_error_but_has_its_status() {
    let command = either("echo 45; echo oh >&2; exit 3", "echo 45& echo oh>&2& exit 3");
    let output = read(command, PATIENCE).await.unwrap();
    assert_eq!(output.status.code(), Some(3));
    assert_eq!(String::from_utf8_lossy(&output.stdout).trim(), "45", "without the errors");
}

#[tokio::test]
async fn more_than_plain_letters_are_understood() {
    let output = read("echo 20 °C", PATIENCE).await.unwrap();
    assert_eq!(text(&output.stdout).trim(), "20 °C");
    assert_eq!(text("20 °C, ж".as_bytes()), "20 °C, ж", "many programs write UTF-8 everywhere");
}

/// Such as a program that a value command starts if it does not run yet.
#[tokio::test]
async fn what_a_command_leaves_behind_goes_on() {
    // It must not keep the output open, or it counts as the command itself. On Windows `start`
    // passes it on, even with `>nul`.
    let hidden = "powershell -NoProfile -Command Start-Process -WindowStyle Hidden";
    // On a busy computer, PowerShell can end after the script. Then once more with a longer one.
    for seconds in [3, 8, 20] {
        let dir = tempfile::tempdir().unwrap();
        let script = slow_script(dir.path(), seconds);
        let command = either(
            format!("{script} > /dev/null & echo 45"),
            format!("{hidden} '{}'& echo 45", script.trim_matches('"')),
        );
        let output = read(&command, PATIENCE).await.unwrap();
        assert_eq!(text(&output.stdout).trim(), "45");
        let was_waited_for = dir.path().join("late").exists();
        wait_for(&dir.path().join("late"), "late").await;
        if !was_waited_for {
            return;
        }
    }
    panic!("it was waited for");
}

#[tokio::test]
async fn a_command_that_cannot_start_is_an_error() {
    assert!(read("impossible\0command", PATIENCE).await.is_err());
}

#[tokio::test]
async fn a_slow_command_is_stopped_with_everything_that_it_started() {
    // A child in the middle of a pipe, and one that goes on after the command itself has ended.
    let commands: [fn(&str) -> String; 2] = [
        |script| format!("{script} | {}", either("cat", "findstr x")),
        |script| either(format!("{script} &"), format!("start \"\" /b cmd /d /c {script}")),
    ];
    let (mut dirs, mut longest) = (Vec::new(), 0);
    for command in commands {
        // A busy computer can need longer until the script begins. Then once more with more time,
        // but less than the script needs: to stop it before it has begun says nothing.
        for limit in [1, 2, 4, 8, 0] {
            assert!(limit > 0, "it never begins");
            let dir = tempfile::tempdir().unwrap();
            longest = longest.max(limit + 2);
            let command = command(&slow_script(dir.path(), limit + 2));
            // That it did not wait for the end is seen below: there is no "late".
            let error = read(&command, Duration::from_secs(limit)).await.unwrap_err();
            assert_eq!(error.kind(), io::ErrorKind::TimedOut, "{command}: {error}");
            let has_begun = dir.path().join("started").exists();
            dirs.push(dir);
            if has_begun {
                break;
            }
        }
    }
    tokio::time::sleep(Duration::from_secs(longest + 1)).await;
    for dir in dirs {
        assert!(!dir.path().join("late").exists(), "a child went on");
    }
}

/// What only `cmd` does.
#[cfg(target_os = "windows")]
mod windows_only {
    use std::path::PathBuf;
    use std::sync::mpsc;

    use odial::windows::output::{shell, shell_beside};
    use odial::windows::value::Quantity;
    use tempfile::TempDir;
    use tokio::runtime::Builder;
    use tokio::task::spawn_blocking;
    use windows::Win32::System::Console::{GetConsoleProcessList, GetConsoleWindow};
    use windows::Win32::UI::WindowsAndMessaging::IsWindowVisible;

    use super::*;

    async fn output(mut command: Command) -> String {
        let output = command.stdin(Stdio::null()).output().await.unwrap();
        assert!(output.status.success(), "{output:?}");
        String::from_utf8_lossy(&output.stdout).trim().to_owned()
    }

    /// A folder whose name has a space, with odial in it.
    fn installed() -> (TempDir, PathBuf) {
        let directory = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).unwrap();
        let folder = directory.path().join("two words");
        fs::create_dir(&folder).unwrap();
        fs::hard_link(env!("CARGO_BIN_EXE_odial"), folder.join("odial.exe")).unwrap();
        (directory, folder)
    }

    #[tokio::test]
    async fn odial_is_found_by_its_name() {
        let (_directory, folder) = installed();
        let expected = concat!("odial ", env!("CARGO_PKG_VERSION"));
        assert_eq!(output(shell_beside(Some(&folder), "odial --version")).await, expected);
        let path = output(shell_beside(Some(&folder), "echo %PATH%")).await;
        assert!(path.ends_with(&env::var("PATH").unwrap()), "{path}");
        assert!(output(shell("echo %PATH%")).await.contains(&env::var("PATH").unwrap()));
    }

    /// There is no odial beside this test, so `cmd` would not find one.
    #[tokio::test]
    async fn own_values_are_read_without_another_program() {
        for (command, quantity) in [
            ("odial --value volume", Quantity::Volume),
            ("odial --value brightness", Quantity::Brightness),
        ] {
            let expected = quantity.read().map(|percent| percent.to_string());
            match (read(command, PATIENCE).await, expected) {
                // The user may be changing it.
                (Ok(output), Ok(percent)) if text(&output.stdout) != percent => {
                    assert!(text(&output.stdout).parse::<u8>().is_ok_and(|percent| percent <= 100));
                }
                (Ok(output), Ok(_)) => assert!(output.status.success()),
                // A computer of GitHub has neither.
                (result, expected) => assert!(result.is_err() && expected.is_err(), "{result:?}"),
            }
        }
    }

    /// `cmd` looks for programs first where it was started.
    #[tokio::test]
    async fn a_program_in_the_folder_of_the_user_does_not_take_its_place() {
        let home = tempfile::tempdir().unwrap();
        fs::write(home.path().join("odial.cmd"), "@echo the wrong one\r\n").unwrap();
        let report = home.path().join("report");
        let mut test = test("windows_only::with_another_odial", &report);
        // Some terminals have this variable, which would hide a mistake.
        test.env("USERPROFILE", home.path()).env_remove("NoDefaultCurrentDirectoryInExePath");
        assert!(test.status().await.unwrap().success());
        let expected = concat!("odial ", env!("CARGO_PKG_VERSION"));
        assert_eq!(fs::read_to_string(report).unwrap(), expected);
    }

    #[tokio::test]
    async fn with_another_odial() {
        let Some(report) = env::var_os(REPORT) else { return };
        let (_directory, folder) = installed();
        fs::write(report, output(shell_beside(Some(&folder), "odial --version")).await).unwrap();
    }

    #[tokio::test]
    async fn quotes_keep_words_together() {
        let (_directory, folder) = installed();
        let program = folder.join("odial.exe");
        let expected = concat!("odial ", env!("CARGO_PKG_VERSION"));
        let command = format!("\"{}\" --version", program.display());
        assert_eq!(output(shell(&command)).await, expected);

        let script = folder.join("show.cmd");
        fs::write(&script, "@echo [%~1] %2\r\n").unwrap();
        let command = format!("\"{}\" \"two words\" \"a & b\"", script.display());
        assert_eq!(output(shell(&command)).await, "[two words] \"a & b\"");
        assert_eq!(output(shell("echo \"a\" b \"c\"")).await, "\"a\" b \"c\"", "as it is typed");
    }

    #[tokio::test]
    async fn commands_start_in_the_folder_of_the_user() {
        assert_eq!(output(shell("cd")).await, env::var("USERPROFILE").unwrap());
    }

    #[tokio::test]
    async fn no_console_is_shown() {
        let directory = tempfile::tempdir().unwrap();
        let report = directory.path().join("report");
        let this = env::current_exe().unwrap();
        let test = "windows_only::inside_a_command";
        let mut command = shell(&format!("\"{}\" --exact {test}", this.display()));
        command.env(REPORT, &report);
        output(command).await;
        wait_for(&report, "its own console, not visible").await;
    }

    /// It takes too long for the only thread of the dial.
    #[test]
    fn a_value_command_is_started_on_another_thread() {
        let directory = tempfile::tempdir().unwrap();
        let file = directory.path().join("started");
        let command = format!("echo 45& echo started> \"{}\"", file.display());
        let runtime = Builder::new_current_thread().enable_all().max_blocking_threads(1).build();
        runtime.unwrap().block_on(async {
            let (free, waiting) = mpsc::channel::<()>();
            // The only thread for what takes long is busy.
            spawn_blocking(move || waiting.recv());
            let mut reading = std::pin::pin!(read(&command, PATIENCE));
            let moment = Duration::from_millis(500);
            assert!(tokio::time::timeout(moment, &mut reading).await.is_err());
            assert!(!file.exists(), "the thread of the dial has started it");
            drop(free);
            assert_eq!(text(&reading.await.unwrap().stdout).trim(), "45");
        });
        assert!(file.exists());
    }

    #[test]
    fn inside_a_command() {
        let Some(report) = env::var_os(REPORT) else { return };
        let mut processes = [0; 64];
        // SAFETY: the list has the length that it says, and the others only read.
        let (count, is_visible) = unsafe {
            let count = GetConsoleProcessList(&mut processes) as usize;
            (count, IsWindowVisible(GetConsoleWindow()).as_bool())
        };
        // This program and the `cmd` that has started it. Otherwise it is the console of the test,
        // or there is none.
        let whose = if count == 2 { "its own console" } else { "another console" };
        let seen = if is_visible { "visible" } else { "not visible" };
        fs::write(report, format!("{whose}, {seen}")).unwrap();
    }
}
