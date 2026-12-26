//! Starts the real program on Windows, with pipes and folders of its own. Every program has a
//! time limit, and ends with its test.

#![cfg(target_os = "windows")]

use std::os::windows::process::CommandExt;
use std::path::Path;
use std::process::{Child, Command, Output, Stdio};
use std::sync::atomic::{AtomicU32, Ordering};
use std::thread::sleep;
use std::time::{Duration, Instant};
use std::{env, fs, process};

use odial::config::Active;
use odial::daemon::Control;
use odial::setup::Setup;
use odial::windows::commands::stop;
use odial::windows::link::Link;
use odial::windows::pipe::{Connection, Listener, Names, Program};
use odial::windows::requests::{Answer, Request};
use tempfile::TempDir;
use tokio::sync::watch;
use windows::Win32::System::Threading::DETACHED_PROCESS;

const LIMIT: Duration = Duration::from_secs(20);

/// The folders and the pipes of a user who only exists here.
struct Home {
    dir: TempDir,
    pipes: String,
}

impl Home {
    fn new() -> Self {
        static COUNT: AtomicU32 = AtomicU32::new(0);
        let number = COUNT.fetch_add(1, Ordering::Relaxed);
        let pipes = format!("odial-test-command-{}-{number}", process::id());
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir(dir.path().join("odial")).unwrap();
        Self { dir, pipes }
    }

    fn names(&self) -> Names {
        Names { prefix: self.pipes.clone(), ..Names::own().unwrap() }
    }

    fn configure(&self, text: &str) {
        fs::write(self.dir.path().join("odial/config.toml"), text).unwrap();
    }

    fn read(&self, file: &str) -> String {
        fs::read_to_string(self.dir.path().join("odial").join(file)).unwrap_or_default()
    }

    fn command(&self, program: &Path, arguments: &[&str]) -> Command {
        let mut command = Command::new(program);
        command.args(arguments).env("ODIAL_PIPES", &self.pipes).env_remove("ODIAL_LOG");
        for variable in ["APPDATA", "LOCALAPPDATA", "TMP", "TEMP"] {
            command.env(variable, self.dir.path());
        }
        command.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
        command
    }

    fn start(&self, arguments: &[&str]) -> Running {
        let program = Path::new(env!("CARGO_BIN_EXE_odial"));
        Running(self.command(program, arguments).spawn().unwrap())
    }

    /// Runs odial until it ends.
    fn odial(&self, arguments: &[&str]) -> Output {
        self.start(arguments).output()
    }

    /// The same, while other tasks go on.
    async fn odial_beside(&self, arguments: &[&str]) -> Output {
        let mut running = self.start(arguments);
        let start = Instant::now();
        while running.0.try_wait().unwrap().is_none() && start.elapsed() < LIMIT {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        running.output()
    }

    /// An odial without a touchpad. It notes what it is asked in the file `asked`.
    fn stand_in(&self) -> Running {
        let program = env::current_exe().unwrap();
        let arguments = ["--ignored", "--exact", "stand_in"];
        let running = Running(self.command(&program, &arguments).spawn().unwrap());
        let start = Instant::now();
        while !self.read("asked").contains("ready") {
            assert!(start.elapsed() < LIMIT, "it does not start");
            sleep(Duration::from_millis(10));
        }
        running
    }
}

/// Is ended at the latest when it is dropped.
struct Running(Child);

impl Running {
    /// What it has printed. There must not be much of it.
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

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

#[test]
#[ignore = "the other tests start it as a program"]
fn stand_in() {
    let Ok(folder) = env::var("LOCALAPPDATA") else { return };
    if env::var("ODIAL_PIPES").is_err() {
        return;
    }
    let mut asked = String::new();
    let mut note = |text: &str| {
        asked += text;
        fs::write(Path::new(&folder).join("odial/asked"), &asked).unwrap();
    };
    let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
    runtime.block_on(async {
        let mut link = Link::open().unwrap();
        let config = odial::config::Config::parse("").unwrap();
        let setup = Setup::new(config, (0x2808, 0x0357), false).unwrap();
        link.serve(watch::channel(setup.into()).1, watch::channel(Active::default()).1);
        note("ready");
        while let Ok(control) = tokio::time::timeout(LIMIT, link.next()).await {
            match control {
                Control::Reload => note(" reload"),
                Control::Stop => {
                    // Giving everything back takes a moment.
                    tokio::time::sleep(Duration::from_millis(300)).await;
                    note(" stopped");
                    break;
                }
            }
        }
        link.close().await;
    });
}

/// Something that listens in this process in the place of a program, and what it was asked.
fn listen(
    names: &Names,
    program: Program,
) -> (tokio::task::JoinHandle<()>, watch::Receiver<Vec<Request>>) {
    let listener = Listener::claim(names, program).unwrap();
    let (sender, asked) = watch::channel(Vec::new());
    let serving = listener.serve(move |_, pipe| {
        let sender = sender.clone();
        async move {
            let mut other = Connection::new(pipe, 1000);
            while let Ok(Some(line)) = other.read().await {
                sender.send_modify(|all| all.push(serde_json::from_slice(&line).unwrap()));
                other.write(&Answer::Done).await.unwrap();
            }
        }
    });
    (tokio::spawn(serving), asked)
}

// The program itself

#[test]
fn it_opens_no_console() {
    let program = fs::read(env!("CARGO_BIN_EXE_odial")).unwrap();
    let program = String::from_utf8_lossy(&program);
    let entry = program.split_once("<consoleAllocationPolicy").expect("no entry").1;
    let entry = entry.split_once("</").unwrap().0;
    assert!(entry.ends_with(">detached"), "{entry}");
}

#[test]
fn it_prints_into_a_pipe_without_a_console() {
    let home = Home::new();
    let mut command = home.command(Path::new(env!("CARGO_BIN_EXE_odial")), &["--check"]);
    let output = Running(command.creation_flags(DETACHED_PROCESS.0).spawn().unwrap()).output();
    assert_eq!(output.status.code(), Some(0), "{}", text(&output.stderr));
    assert_eq!(text(&output.stdout), "The configuration is valid.\n");
}

#[test]
fn the_help_names_the_commands() {
    let help = text(&Home::new().odial(&["--help"]).stdout);
    for command in ["--reload", "--stop", "--session"] {
        assert!(help.contains(command), "{help}");
        for other in ["--check", "--config=x"] {
            let both = Home::new().odial(&[command, other]);
            assert_eq!(both.status.code(), Some(2), "{command} {other}");
        }
    }
}

#[test]
fn a_mistake_is_in_the_log() {
    let home = Home::new();
    home.configure("[settings]\nthreshold = 0");
    let output = home.odial(&[]);
    assert_eq!(output.status.code(), Some(2), "{}", text(&output.stderr));
    let log = home.read("odial.log");
    let line = log.lines().find(|line| line.contains("threshold")).expect("not in the log");
    assert!(line.contains("config.toml") && line.contains("ERROR"), "{line}");
    let year = line.split('-').next().unwrap();
    assert!(year.parse::<u32>().is_ok_and(|year| year > 2000), "{line}");
    assert!(!log.contains('\x1b'), "{log}");
    assert_eq!(text(&output.stderr), log, "a terminal shows the same");
}

#[test]
fn checking_only_prints() {
    let home = Home::new();
    home.configure("[settings]\nthreshold = 0");
    let output = home.odial(&["--check"]);
    assert_eq!(output.status.code(), Some(2));
    assert!(text(&output.stderr).starts_with("odial: "), "{}", text(&output.stderr));
    assert_eq!(home.read("odial.log"), "");
}

// Commands to a running odial

#[test]
fn without_a_running_odial_there_is_nothing_to_do() {
    let home = Home::new();
    for command in ["--reload", "--stop"] {
        let output = home.odial(&[command]);
        assert_eq!(output.status.code(), Some(1));
        let message = text(&output.stderr);
        assert!(message.contains("not running"), "{message}");
        assert_eq!(text(&output.stdout), "");
    }
    assert_eq!(home.read("odial.log"), "");
}

#[tokio::test]
async fn both_programs_are_asked_to_reload() {
    let home = Home::new();
    let (display, asked) = listen(&home.names(), Program::Display);
    let output = home.odial_beside(&["--reload"]).await;
    assert_eq!(output.status.code(), Some(1), "without odial");
    assert!(text(&output.stderr).contains("odial is not running"), "{}", text(&output.stderr));
    assert_eq!(*asked.borrow(), [Request::Reload], "the display is asked anyway");

    let running = home.stand_in();
    let output = home.odial_beside(&["--reload"]).await;
    assert_eq!(output.status.code(), Some(0), "{}", text(&output.stderr));
    assert_eq!(text(&output.stderr), "");
    assert_eq!(asked.borrow().len(), 2);
    display.abort();
    let _ = display.await;
    let output = home.odial_beside(&["--reload"]).await;
    assert_eq!(output.status.code(), Some(0), "the display is not that important");
    let message = text(&output.stdout) + &text(&output.stderr);
    assert!(message.contains("odial-display is not running"), "{message}");
    let start = Instant::now();
    while home.read("asked") != "ready reload reload" {
        assert!(start.elapsed() < LIMIT, "{}", home.read("asked"));
        sleep(Duration::from_millis(10));
    }
    drop(running);
}

#[test]
fn a_stopped_odial_has_ended() {
    let home = Home::new();
    let mut running = home.stand_in();
    let output = home.odial(&["--stop"]);
    let is_running = running.0.try_wait().unwrap().is_none();
    assert_eq!(output.status.code(), Some(0), "{}", text(&output.stderr));
    assert!(!is_running, "it still runs");
    assert_eq!(home.read("asked"), "ready stopped");
    assert_eq!(home.odial(&["--stop"]).status.code(), Some(1));
}

/// This process has the pipe of the display, and goes on.
#[tokio::test]
async fn a_program_that_does_not_end_is_named() {
    let home = Home::new();
    let (display, asked) = listen(&home.names(), Program::Display);
    let limit = Duration::from_millis(300);
    let start = Instant::now();
    let message = stop(&home.names(), limit).await.unwrap_err().to_string();
    assert!(message.contains("odial-display") && message.contains("still"), "{message}");
    assert!(start.elapsed() >= limit, "it did not wait");
    assert_eq!(*asked.borrow(), [Request::Stop]);
    display.abort();
}

// The session. Its programs end at once here, because the configuration has a mistake.

/// A folder with odial, which also takes the place of the display.
fn installed(home: &Home) -> std::path::PathBuf {
    let folder = home.dir.path().join("programs");
    fs::create_dir(&folder).unwrap();
    for name in ["odial.exe", "odial-display.exe"] {
        fs::hard_link(env!("CARGO_BIN_EXE_odial"), folder.join(name)).unwrap();
    }
    folder.join("odial.exe")
}

#[test]
fn a_session_ends_when_only_the_user_can_help() {
    let home = Home::new();
    home.configure("[settings]\nthreshold = 0");
    let program = installed(&home);
    let output = Running(home.command(&program, &["--session"]).spawn().unwrap()).output();
    let log = home.read("odial-session.log");
    assert_eq!(output.status.code(), Some(1), "{log}");
    for program in ["odial", "odial-display"] {
        assert!(log.contains(&format!("started {program}\n")), "{log}");
        assert!(log.contains(&format!("{program} is not started again")), "{log}");
    }
    assert!(home.read("odial.log").contains("threshold"), "{}", home.read("odial.log"));
    assert_eq!(home.odial(&["--stop"]).status.code(), Some(1), "something is left");
}

#[tokio::test]
async fn a_second_session_leaves_it_to_the_first() {
    let home = Home::new();
    let program = installed(&home);
    let (first, asked) = listen(&home.names(), Program::Session);
    let mut second = Running(home.command(&program, &["--session"]).spawn().unwrap());
    let start = Instant::now();
    while second.0.try_wait().unwrap().is_none() && start.elapsed() < LIMIT {
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    assert_eq!(second.output().status.code(), Some(0));
    assert_eq!(*asked.borrow(), [Request::Start]);
    assert_eq!(home.read("odial.log"), "", "it has started odial");
    first.abort();
}
