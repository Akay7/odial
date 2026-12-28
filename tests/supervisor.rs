//! `odial --session` with stand-ins for its programs, and shorter times than usual.

#![cfg(target_os = "windows")]

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant};
use std::{env, fs, io, process, thread};

use odial::restart::Rules;
use odial::windows::pipe::{self, Connection, Listener, Names, Program};
use odial::windows::requests::{self, Answer, Request};
use odial::windows::supervisor::{Kept, Outcome, Session, claim_or_start};
use tempfile::TempDir;
use tokio::sync::{oneshot, watch};
use tokio::task::JoinHandle;
use tokio::time::{sleep, timeout};

/// Enough for a program to start on a busy computer.
const LIMIT: Duration = Duration::from_secs(60);
const DELAY: Duration = Duration::from_millis(300);
const STOP_LIMIT: Duration = Duration::from_millis(1500);

// The stand-in

/// The test program itself takes the place of odial and its display. It does what files in the
/// folder of the test say, and ends at the latest when that folder is gone.
#[test]
#[ignore = "the other tests start it as a program"]
#[expect(clippy::zombie_processes, reason = "the application goes on after it")]
fn stand_in() {
    let mut arguments = env::args().skip_while(|argument| argument != "stand_in").skip(1);
    let (Some(folder), Some(prefix), Some(name)) =
        (arguments.next(), arguments.next(), arguments.next())
    else {
        return;
    };
    let folder = PathBuf::from(folder);
    if name == "application" {
        return application(&folder);
    }
    let names = Names { prefix, ..Names::own().unwrap() };
    let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
    if name == "session" {
        let display = env::current_exe().unwrap();
        runtime.block_on(async {
            let listener = Listener::claim(&names, Program::Session).unwrap();
            let session = session(&folder, &names, display);
            let _ = timeout(LIMIT, session.run(listener, std::future::pending())).await;
        });
        return;
    }
    let file = |suffix: &str| folder.join(format!("{name}.{suffix}"));
    let starts = fs::read_to_string(file("starts")).unwrap_or_default();
    fs::write(file("starts"), starts + &process::id().to_string() + "\n").unwrap();
    if file("application").exists() {
        let mut application = Command::new(env::current_exe().unwrap());
        application.args(stand_in_arguments(&folder, &names.prefix, "application"));
        application.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
        application.spawn().unwrap();
    }
    let program = if name == "odial" { Program::Odial } else { Program::Display };
    let status = runtime.block_on(async {
        let (stop, stopped) = oneshot::channel();
        let stop = std::sync::Arc::new(std::sync::Mutex::new(Some(stop)));
        let is_deaf = file("deaf").exists();
        let serving = async {
            if file("slow").exists() {
                sleep(Duration::from_millis(500)).await;
            }
            if file("mute").exists() {
                std::future::pending().await
            }
            let serving = Listener::claim(&names, program).unwrap().serve(move |_, pipe| {
                let stop = stop.clone();
                async move {
                    let mut other = Connection::new(pipe, 1000);
                    while let Ok(Some(line)) = other.read().await {
                        assert_eq!(line, br#"{"type":"stop"}"#);
                        let _ = other.write(&Answer::Done).await;
                        if !is_deaf && let Some(stop) = stop.lock().unwrap().take() {
                            let _ = stop.send(());
                        }
                    }
                }
            });
            serving.await;
        };
        let told = async {
            let start = Instant::now();
            loop {
                if let Ok(status) = fs::read_to_string(file("end"))
                    && let Ok(status) = status.parse::<i32>()
                {
                    fs::remove_file(file("end")).unwrap();
                    return status;
                }
                if !folder.exists() || start.elapsed() > LIMIT {
                    return 9;
                }
                sleep(Duration::from_millis(10)).await;
            }
        };
        tokio::select! {
            () = serving => 9,
            Ok(()) = stopped => {
                fs::write(file("stopped"), "").unwrap();
                0
            }
            status = told => status,
        }
    });
    process::exit(status);
}

/// Shows that it lives by deleting a file.
fn application(folder: &Path) {
    let start = Instant::now();
    while folder.exists() && start.elapsed() < LIMIT {
        let _ = fs::remove_file(folder.join("alive"));
        thread::sleep(Duration::from_millis(10));
    }
}

fn stand_in_arguments(folder: &Path, prefix: &str, name: &str) -> Vec<String> {
    let folder = folder.display().to_string();
    let fixed = ["--ignored", "--exact", "stand_in"].map(String::from);
    fixed.into_iter().chain([folder, prefix.into(), name.into()]).collect()
}

// The session

/// Stand-ins for odial, and for the display if `display` is this test program.
fn session(folder: &Path, names: &Names, display: PathBuf) -> Session {
    let kept = |program, path, name| {
        let arguments = stand_in_arguments(folder, &names.prefix, name);
        Kept { program, path, arguments }
    };
    let programs = [
        kept(Program::Odial, env::current_exe().unwrap(), "odial"),
        kept(Program::Display, display, "display"),
    ];
    let rules = Rules { delay: DELAY, failures: 3, interval: Duration::from_secs(60) };
    Session { names: names.clone(), programs, rules, stop_limit: STOP_LIMIT }
}

struct Rig {
    dir: TempDir,
    names: Names,
    /// Those of the session.
    delay: Duration,
    stop_limit: Duration,
    ending: Option<oneshot::Sender<()>>,
    task: Option<JoinHandle<Outcome>>,
}

impl Rig {
    fn new() -> Self {
        static COUNT: AtomicU32 = AtomicU32::new(0);
        let number = COUNT.fetch_add(1, Ordering::Relaxed);
        let prefix = format!("odial-test-session-{}-{number}", process::id());
        let names = Names { prefix, ..Names::own().unwrap() };
        let dir = tempfile::tempdir().unwrap();
        Self { dir, names, delay: DELAY, stop_limit: STOP_LIMIT, ending: None, task: None }
    }

    fn write(&self, file: &str, text: &str) {
        fs::write(self.dir.path().join(file), text).unwrap();
    }

    fn start(&mut self) {
        self.start_with(env::current_exe().unwrap());
    }

    fn start_with(&mut self, display: PathBuf) {
        let mut session = session(self.dir.path(), &self.names, display);
        (session.rules.delay, session.stop_limit) = (self.delay, self.stop_limit);
        let listener = Listener::claim(&self.names, Program::Session).unwrap();
        let (ending, ended) = oneshot::channel::<()>();
        self.ending = Some(ending);
        self.task = Some(tokio::spawn(session.run(listener, async { drop(ended.await) })));
    }

    fn starts(&self, name: &str) -> usize {
        let file = self.dir.path().join(format!("{name}.starts"));
        fs::read_to_string(file).unwrap_or_default().lines().count()
    }

    async fn becomes(&self, odial: usize, display: usize) {
        let start = Instant::now();
        while (self.starts("odial"), self.starts("display")) != (odial, display) {
            let starts = (self.starts("odial"), self.starts("display"));
            assert!(start.elapsed() < LIMIT, "{starts:?} instead of {:?}", (odial, display));
            sleep(Duration::from_millis(10)).await;
        }
    }

    /// Whether the program has ended because it was asked to, and not by force.
    fn was_asked(&self, name: &str) -> bool {
        self.dir.path().join(format!("{name}.stopped")).exists()
    }

    /// Both programs run and can be reached.
    async fn runs(&self) {
        for program in [Program::Odial, Program::Display] {
            let reaching = async {
                while pipe::connect(&self.names, program).await.is_err() {
                    sleep(Duration::from_millis(10)).await;
                }
            };
            timeout(LIMIT, reaching).await.expect("it does not run");
        }
    }

    /// Lets the program end with this status, and waits until it has.
    async fn end(&self, name: &str, status: i32) {
        let file = format!("{name}.end");
        self.write(&file, &status.to_string());
        let start = Instant::now();
        while self.dir.path().join(&file).exists() {
            assert!(start.elapsed() < LIMIT, "it does not end");
            sleep(Duration::from_millis(10)).await;
        }
    }

    async fn ask(&self, request: Request) -> io::Result<Answer> {
        requests::ask(&self.names, Program::Session, &request).await
    }

    async fn outcome(&mut self) -> Outcome {
        let task = self.task.take().unwrap();
        timeout(LIMIT, task).await.expect("the session goes on").unwrap()
    }

    /// Asks to stop, and tells how long that took.
    async fn stop(&mut self) -> Duration {
        let start = Instant::now();
        assert_eq!(self.ask(Request::Stop).await.unwrap(), Answer::Done);
        assert_eq!(self.outcome().await, Outcome::Stopped);
        for program in [Program::Odial, Program::Display] {
            let left = pipe::try_connect(&self.names, program);
            assert_eq!(left.unwrap_err().kind(), io::ErrorKind::NotFound, "{program} still runs");
        }
        start.elapsed()
    }
}

#[tokio::test]
async fn a_program_that_fails_is_started_again_after_a_moment() {
    let mut rig = Rig::new();
    rig.start();
    rig.runs().await;
    rig.becomes(1, 1).await;
    for (count, status) in [(2, 1), (3, 101)] {
        rig.end("odial", status).await;
        let start = Instant::now();
        rig.becomes(count, 1).await;
        assert!(start.elapsed() >= DELAY / 2, "{:?}", start.elapsed());
    }
    rig.runs().await;
    rig.stop().await;
    rig.becomes(3, 1).await;
}

#[tokio::test]
async fn what_only_the_user_can_fix_is_not_tried_again_until_they_ask() {
    let mut rig = Rig::new();
    rig.start();
    rig.runs().await;
    rig.end("odial", 2).await;
    sleep(DELAY * 2).await;
    rig.becomes(1, 1).await;
    // As by `odial --session` a second time.
    assert!(claim_or_start(&rig.names, LIMIT).await.unwrap().is_none());
    rig.becomes(2, 1).await;
    rig.runs().await;
    rig.end("display", 0).await;
    sleep(DELAY * 2).await;
    rig.becomes(2, 1).await;
    assert_eq!(rig.ask(Request::Start).await.unwrap(), Answer::Done);
    rig.becomes(2, 2).await;
    rig.runs().await;
    assert_eq!(rig.ask(Request::Start).await.unwrap(), Answer::Done);
    sleep(DELAY).await;
    rig.becomes(2, 2).await;
    rig.stop().await;
}

#[tokio::test]
async fn a_program_that_fails_too_often_is_given_up() {
    let mut rig = Rig::new();
    rig.start();
    rig.runs().await;
    for count in 1..=3 {
        rig.becomes(count, 1).await;
        rig.end("odial", 1).await;
    }
    sleep(DELAY * 2).await;
    rig.becomes(3, 1).await;
    rig.ask(Request::Start).await.unwrap();
    rig.becomes(4, 1).await;
    rig.end("odial", 1).await;
    rig.becomes(5, 1).await;
    rig.runs().await;
    rig.stop().await;
}

#[tokio::test]
async fn a_program_that_is_missing_does_not_disturb_the_other() {
    let mut rig = Rig::new();
    rig.start_with(rig.dir.path().join("missing.exe"));
    rig.becomes(1, 0).await;
    // Until the display is given up.
    sleep(DELAY * 4).await;
    rig.end("odial", 0).await;
    assert_eq!(rig.outcome().await, Outcome::NothingLeft { failed: true });
}

#[tokio::test]
async fn the_session_ends_when_nothing_is_left_to_do() {
    let mut rig = Rig::new();
    rig.start();
    rig.runs().await;
    rig.end("odial", 0).await;
    rig.end("display", 0).await;
    assert_eq!(rig.outcome().await, Outcome::NothingLeft { failed: false });
    assert!(claim_or_start(&rig.names, LIMIT).await.unwrap().is_some(), "a new one can begin");
}

#[tokio::test]
async fn nothing_is_started_after_stopping() {
    let mut rig = Rig::new();
    // Long enough to stop before that, also on a busy computer.
    rig.delay = Duration::from_secs(2);
    rig.stop_limit = LIMIT;
    rig.start();
    rig.runs().await;
    rig.end("odial", 1).await;
    rig.stop().await;
    assert!(rig.was_asked("display"));
    sleep(rig.delay + DELAY).await;
    rig.becomes(1, 1).await;
}

#[tokio::test]
async fn a_program_that_has_just_started_is_stopped() {
    let mut rig = Rig::new();
    rig.write("odial.slow", "");
    // So that force only comes if nobody asks.
    rig.stop_limit = LIMIT / 2;
    rig.start();
    rig.becomes(1, 1).await;
    rig.stop().await;
    assert!(rig.was_asked("odial"));
}

#[tokio::test]
async fn a_program_that_does_not_react_is_ended_by_force() {
    let mut rig = Rig::new();
    rig.write("odial.deaf", "");
    rig.stop_limit = Duration::from_secs(3);
    rig.start();
    rig.runs().await;
    let start = Instant::now();
    let stopping = rig.ask(Request::Stop).await.unwrap();
    assert_eq!(stopping, Answer::Done);
    // Whoever asks now has to wait for the end.
    sleep(Duration::from_millis(100)).await;
    assert!(rig.ask(Request::Start).await.unwrap_err().to_string().contains("ending"));
    rig.stop().await;
    let took = start.elapsed();
    assert!(took >= rig.stop_limit, "{took:?}");
    assert!(!rig.was_asked("odial"));
    rig.becomes(1, 1).await;
}

#[tokio::test]
async fn an_application_from_the_dial_goes_on() {
    let mut rig = Rig::new();
    rig.write("odial.application", "");
    rig.start();
    rig.runs().await;
    rig.stop().await;
    sleep(Duration::from_millis(100)).await;
    rig.write("alive", "");
    let start = Instant::now();
    while rig.dir.path().join("alive").exists() {
        assert!(start.elapsed() < Duration::from_secs(5), "it has ended");
        sleep(Duration::from_millis(10)).await;
    }
}

/// It could keep whoever reads the output waiting, and the folder could not be deleted.
#[tokio::test]
async fn the_programs_keep_neither_the_output_nor_the_folder_of_the_session() {
    let rig = Rig::new();
    let work = rig.dir.path().join("work");
    fs::create_dir(&work).unwrap();
    let (mut printed, output) = io::pipe().unwrap();
    let mut session = Command::new(env::current_exe().unwrap());
    session.args(stand_in_arguments(rig.dir.path(), &rig.names.prefix, "session"));
    session.current_dir(&work).stdin(Stdio::null());
    session.stdout(output.try_clone().unwrap()).stderr(output);
    let mut running = session.spawn().unwrap();
    // It has the output, too.
    drop(session);
    rig.runs().await;
    // The programs go on without it.
    running.kill().unwrap();
    running.wait().unwrap();
    let reading = tokio::task::spawn_blocking(move || io::copy(&mut printed, &mut io::sink()));
    let is_read = timeout(Duration::from_secs(2), reading).await.is_ok();
    let is_deleted = fs::remove_dir(&work).is_ok();
    for program in [Program::Odial, Program::Display] {
        requests::ask(&rig.names, program, &Request::Stop).await.unwrap();
    }
    assert_eq!((is_read, is_deleted), (true, true), "the output ends, the folder is free");
}

#[tokio::test]
async fn an_odial_that_somebody_else_has_started_goes_on() {
    let mut rig = Rig::new();
    rig.write("odial.mute", "");
    let other = Listener::claim(&rig.names, Program::Odial).unwrap();
    let (sender, asked) = watch::channel(0);
    let other = tokio::spawn(other.serve(move |_, pipe| {
        let sender = sender.clone();
        async move {
            let mut asking = Connection::new(pipe, 1000);
            while let Ok(Some(_)) = asking.read().await {
                sender.send_modify(|count| *count += 1);
                let _ = asking.write(&Answer::Done).await;
            }
        }
    }));
    rig.start();
    rig.becomes(1, 1).await;
    assert_eq!(rig.ask(Request::Stop).await.unwrap(), Answer::Done);
    assert_eq!(rig.outcome().await, Outcome::Stopped);
    assert_eq!(*asked.borrow(), 0, "it was asked to stop");
    assert!(pipe::try_connect(&rig.names, Program::Odial).is_ok());
    other.abort();
}

/// Such as when the user signs out.
#[tokio::test]
async fn the_programs_end_with_the_session() {
    let mut rig = Rig::new();
    rig.start();
    rig.runs().await;
    rig.ending.take().unwrap().send(()).unwrap();
    assert_eq!(rig.outcome().await, Outcome::Stopped);
    for program in [Program::Odial, Program::Display] {
        assert!(pipe::try_connect(&rig.names, program).is_err());
    }
}

#[tokio::test]
async fn a_new_session_takes_the_place_of_one_that_is_ending() {
    let names = Rig::new().names;
    let listener = Listener::claim(&names, Program::Session).unwrap();
    let ending = tokio::spawn(listener.serve(|_, pipe| async move {
        let mut other = Connection::new(pipe, 1000);
        while let Ok(Some(_)) = other.read().await {
            let _ = other.write(&Answer::Refused { reason: "ending".into() }).await;
        }
    }));
    let start = Instant::now();
    let end = async {
        sleep(Duration::from_millis(500)).await;
        ending.abort();
    };
    let (claimed, ()) = tokio::join!(claim_or_start(&names, Duration::from_secs(2)), end);
    assert!(claimed.unwrap().is_some() && start.elapsed() >= Duration::from_millis(500));

    let listener = Listener::claim(&names, Program::Session).unwrap();
    let _ending = tokio::spawn(listener.serve(|_, _pipe| async {}));
    let result = timeout(LIMIT, claim_or_start(&names, Duration::from_secs(2)))
        .await
        .expect("it waits for ever");
    assert!(result.is_err());
}
