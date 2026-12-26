//! Commands of the user, which run in the shell of the system: `sh` or `cmd`.

use std::fs;
use std::io::{self, Write};
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use odial::output::run_command;
use odial::platform::output::read;

const PATIENCE: Duration = Duration::from_secs(10);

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

/// Writes a script that says "started" in a file of that name, and after three seconds "late" in
/// another one. It ends by itself, so that it does no harm if nobody stops it.
fn slow_script(directory: &Path) -> String {
    let (name, text) = either(
        ("slow.sh", "cd \"$(dirname \"$0\")\"; echo started > started; sleep 3; echo late > late"),
        (
            "slow.cmd",
            "@cd /d \"%~dp0\"\r\n@echo started> started\r\n@ping -n 4 127.0.0.1 >nul\r\n\
             @echo late> late\r\n",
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
    let script = slow_script(dir.path());
    let start = Instant::now();
    run_command(&script);
    assert!(start.elapsed() < Duration::from_secs(1));
    wait_for(&dir.path().join("started"), "started").await;
    assert!(!dir.path().join("late").exists());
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
    // Both read until the end of their input.
    let end = file.display();
    run_command(&either(
        format!("cat; echo end > '{end}'"),
        format!("findstr x & echo end> \"{end}\""),
    ));
    wait_for(&file, "end").await;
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
async fn a_command_that_cannot_start_is_an_error() {
    assert!(read("impossible\0command", PATIENCE).await.is_err());
}

#[tokio::test]
async fn a_slow_command_is_stopped_with_everything_that_it_started() {
    let dirs = [tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap()];
    let scripts = dirs.each_ref().map(|dir| slow_script(dir.path()));
    // A child in the middle of a pipe, and one that goes on after the command itself has ended.
    let commands = [
        format!("{} | {}", scripts[0], either("cat", "findstr x")),
        either(format!("{} &", scripts[1]), format!("start \"\" /b cmd /d /c {}", scripts[1])),
    ];
    for command in commands {
        let start = Instant::now();
        let error = read(&command, Duration::from_secs(1)).await.unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::TimedOut, "{command}: {error}");
        assert!(start.elapsed() < Duration::from_secs(2), "{command}: {:?}", start.elapsed());
    }
    tokio::time::sleep(Duration::from_secs(4)).await;
    for dir in dirs {
        assert!(dir.path().join("started").exists(), "one second was not enough to begin");
        assert!(!dir.path().join("late").exists(), "a child went on");
    }
}

/// What only `cmd` does.
#[cfg(target_os = "windows")]
mod windows_only {
    use std::env;
    use std::path::PathBuf;
    use std::process::Stdio;

    use odial::windows::output::{shell, shell_beside};
    use tempfile::TempDir;
    use windows::Win32::System::Console::{GetConsoleProcessList, GetConsoleWindow};
    use windows::Win32::UI::WindowsAndMessaging::IsWindowVisible;

    use super::*;

    /// Tells `inside_a_command` where to write.
    const REPORT: &str = "ODIAL_TEST_REPORT";

    async fn output(mut command: tokio::process::Command) -> String {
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

    /// Does nothing unless started by `no_console_is_shown`.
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
