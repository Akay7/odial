//! Starts the program, without a desktop that it could reach.

use std::path::Path;
use std::process::{Child, Command, Output, Stdio};
use std::thread::sleep;
use std::time::{Duration, Instant};

/// Enough to read all fonts of a busy computer from the disk.
const LIMIT: Duration = Duration::from_secs(60);

/// Is ended at the latest when it is dropped.
struct Running(Child);

impl Running {
    fn new(arguments: &[&str], home: &Path) -> Self {
        let mut command = Command::new(env!("CARGO_BIN_EXE_odial-display"));
        command.args(arguments).env_clear().env("HOME", home);
        // Windows: the same folder for everything, and pipes that nobody else uses.
        for variable in ["APPDATA", "LOCALAPPDATA", "TMP", "TEMP"] {
            command.env(variable, home.join(".config"));
        }
        command.env("ODIAL_PIPES", home.file_name().unwrap());
        command.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
        Self(command.spawn().unwrap())
    }

    /// Waits for its end. It must not print much.
    fn output(mut self) -> Output {
        let start = Instant::now();
        while self.0.try_wait().unwrap().is_none() {
            assert!(start.elapsed() < LIMIT, "it does not end");
            sleep(Duration::from_millis(10));
        }
        let read = |pipe: &mut dyn std::io::Read| {
            let mut text = Vec::new();
            pipe.read_to_end(&mut text).unwrap();
            text
        };
        let stdout = read(self.0.stdout.as_mut().unwrap());
        let stderr = read(self.0.stderr.as_mut().unwrap());
        Output { status: self.0.wait().unwrap(), stdout, stderr }
    }
}

impl Drop for Running {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn display(arguments: &[&str], home: &Path) -> Output {
    Running::new(arguments, home).output()
}

#[cfg(target_os = "linux")]
#[test]
fn a_second_display_ends_with_status_2() {
    use odial_display::linux::receiver::Receiver;

    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("display.sock");
    let _first = Receiver::bind(&path).unwrap();
    let second = display(&["--socket", path.to_str().unwrap()], dir.path());
    let message = String::from_utf8_lossy(&second.stderr).into_owned();
    assert_eq!(second.status.code(), Some(2), "{message}");
    assert!(message.contains("already running"), "{message}");
}

#[test]
fn a_mistake_in_the_configuration_ends_with_status_2() {
    let home = tempfile::tempdir().unwrap();
    let folder = home.path().join(".config/odial");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("config.toml"), "[display]\nmargin = 9999").unwrap();
    let output = display(&[], home.path());
    let message = String::from_utf8_lossy(&output.stderr).into_owned();
    assert_eq!(output.status.code(), Some(2), "{message}");
    assert!(message.contains("config.toml") && message.contains("margin"), "{message}");
}

/// Its name has to be taken, so that it ends at once.
fn names_what_is_skipped(arguments: &[&str], home: &Path) {
    let file = home.join("later.toml");
    std::fs::write(&file, "[display]\nstyle = \"neon\"\n").unwrap();
    let output = display(&[arguments, &["--config", file.to_str().unwrap()]].concat(), home);
    let message = String::from_utf8_lossy(&output.stderr).into_owned();
    assert!(message.contains("line 2") && message.contains("neon"), "{message}");
    assert!(message.contains("already running"), "{message}");
}

#[cfg(target_os = "linux")]
#[test]
fn what_is_skipped_in_the_file_is_named() {
    let home = tempfile::tempdir().unwrap();
    let path = home.path().join("display.sock");
    let _first = odial_display::linux::receiver::Receiver::bind(&path).unwrap();
    names_what_is_skipped(&["--socket", path.to_str().unwrap()], home.path());
}

#[cfg(target_os = "windows")]
mod windows {
    use std::fs;

    use odial::windows::pipe::{self, Names, Program};
    use odial::windows::requests::{self, Answer, Request};
    use tempfile::TempDir;

    use super::*;

    fn names(home: &TempDir) -> Names {
        let prefix = home.path().file_name().unwrap().to_str().unwrap().into();
        Names { prefix, ..Names::own().unwrap() }
    }

    async fn is_running(names: &Names) {
        let start = Instant::now();
        while pipe::connect(names, Program::Display).await.is_err() {
            assert!(start.elapsed() < LIMIT, "it does not start");
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    }

    fn configure(home: &TempDir, text: &str) {
        let folder = home.path().join(".config/odial");
        fs::create_dir_all(&folder).unwrap();
        fs::write(folder.join("config.toml"), text).unwrap();
    }

    fn log(home: &TempDir) -> String {
        fs::read_to_string(home.path().join(".config/odial/odial-display.log")).unwrap_or_default()
    }

    #[test]
    fn it_opens_no_console() {
        let program = fs::read(env!("CARGO_BIN_EXE_odial-display")).unwrap();
        let program = String::from_utf8_lossy(&program);
        let entry = program.split_once("<consoleAllocationPolicy").expect("no entry").1;
        assert!(entry.split_once("</").unwrap().0.ends_with(">detached"));
    }

    #[test]
    fn a_mistake_is_in_the_log() {
        let home = tempfile::tempdir().unwrap();
        configure(&home, "[display]\nmargin = 9999");
        assert_eq!(display(&[], home.path()).status.code(), Some(2));
        let log = log(&home);
        assert!(log.contains("config.toml") && log.contains("margin"), "{log}");
        assert!(log.contains("ERROR") && !log.contains('\x1b'), "{log}");
        assert!(log.split('-').next().unwrap().parse::<u32>().is_ok(), "no time: {log}");
    }

    #[tokio::test]
    async fn what_is_skipped_in_the_file_is_named() {
        let home = tempfile::tempdir().unwrap();
        let _first = pipe::Listener::claim(&names(&home), Program::Display).unwrap();
        names_what_is_skipped(&[], home.path());
        assert!(log(&home).contains("neon"), "{}", log(&home));
    }

    #[tokio::test]
    async fn a_second_display_ends_with_status_2_and_the_first_goes_on() {
        let home = tempfile::tempdir().unwrap();
        let names = names(&home);
        let mut first = Running::new(&[], home.path());
        is_running(&names).await;
        let second = display(&[], home.path());
        let message = String::from_utf8_lossy(&second.stderr).into_owned();
        assert_eq!(second.status.code(), Some(2), "{message}");
        assert!(message.contains("already running"), "{message}");
        assert!(first.0.try_wait().unwrap().is_none());
        is_running(&names).await;
    }

    #[tokio::test]
    async fn it_reads_the_configuration_again_and_stops_when_asked() {
        let home = tempfile::tempdir().unwrap();
        let names = names(&home);
        // It can be asked before it has read the configuration, and a mistake would end it then.
        // What it skips is in the log as soon as it has.
        configure(&home, "[display]\nstyle = \"neon\"");
        let running = Running::new(&[], home.path());
        let start = Instant::now();
        while !log(&home).contains("neon") {
            assert!(start.elapsed() < LIMIT, "it does not read: {}", log(&home));
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        configure(&home, "[display]\nmargin = 9999");
        let ask = async |request| requests::ask(&names, Program::Display, &request).await.unwrap();
        assert_eq!(ask(Request::Reload).await, Answer::Done);
        let start = Instant::now();
        // The last of its messages. The mistake alone is there a moment before.
        while !log(&home).contains("keeping the old configuration") {
            assert!(start.elapsed() < LIMIT, "{}", log(&home));
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        assert!(log(&home).contains("margin"), "{}", log(&home));
        assert_eq!(ask(Request::Stop).await, Answer::Done);
        let output = running.output();
        assert_eq!(output.status.code(), Some(0), "{output:?}");
    }
}
