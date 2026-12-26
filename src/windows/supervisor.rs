//! `odial --session` runs odial and its display, as systemd does on Linux: it starts them again
//! after a failure, and ends them when it ends. Applications that they have started go on.

use std::future::Future;
use std::os::windows::io::AsRawHandle;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{ExitCode, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};
use std::{env, io, process};

use tokio::net::windows::named_pipe::NamedPipeServer;
use tokio::process::{Child, Command};
use tokio::runtime::Builder;
use tokio::sync::mpsc;
use tokio::task::JoinSet;
use tokio::time::{sleep, sleep_until};
use tracing::{error, info, warn};
use windows::Win32::Foundation::{HANDLE, HANDLE_FLAG_INHERIT, HANDLE_FLAGS, SetHandleInformation};
use windows::Win32::System::Threading::DETACHED_PROCESS;

use super::ending::Ending;
use super::log;
use super::pipe::{Connection, Listener, Names, PATIENCE, Program};
use super::privilege::Rights;
use super::requests::{self, Answer, Client, MAX_LENGTH, Request};
use crate::restart::{Next, Restarts, Rules, USER_STATUS};

pub const NAME: &str = "odial-session";
const STOP_LIMIT: Duration = Duration::from_secs(5);
/// How long a new session waits for the end of the one before. That may have to end its programs
/// by force first.
const START_LIMIT: Duration = STOP_LIMIT.saturating_add(PATIENCE);
const RETRY_DELAY: Duration = Duration::from_millis(50);

/// A program that is kept running.
#[derive(Debug, Clone)]
pub struct Kept {
    /// How it is reached.
    pub program: Program,
    pub path: PathBuf,
    pub arguments: Vec<String>,
}

pub struct Session {
    pub names: Names,
    pub programs: [Kept; 2],
    pub rules: Rules,
    /// How long a program may take to end.
    pub stop_limit: Duration,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    /// Somebody wanted it.
    Stopped,
    /// Both programs have ended for good.
    NothingLeft { failed: bool },
}

/// Runs odial and its display until they have ended for good or somebody stops them. If the user
/// already has a session, that one starts what has ended, and this returns at once. Refuses the
/// rights of an administrator, see `Rights`.
pub fn session() -> ExitCode {
    let _log = log::start(NAME, false);
    match Rights::own().map(|rights| rights.refusal()) {
        Ok(None) => {}
        Ok(Some(reason)) => {
            log::problem(NAME, reason);
            return ExitCode::from(USER_STATUS as u8);
        }
        Err(error) => {
            log::problem(NAME, error);
            return ExitCode::FAILURE;
        }
    }
    match run_session() {
        Ok(Outcome::NothingLeft { failed: true }) => ExitCode::FAILURE,
        Ok(_) => ExitCode::SUCCESS,
        Err(error) => {
            log::problem(NAME, &error);
            let is_for_the_user = error.kind() == io::ErrorKind::AddrInUse;
            if is_for_the_user { ExitCode::from(USER_STATUS as u8) } else { ExitCode::FAILURE }
        }
    }
}

fn run_session() -> io::Result<Outcome> {
    let names = Names::own()?;
    let kept = |program, name| {
        Ok(Kept { program, path: beside(name)?, arguments: Vec::new() }) as io::Result<_>
    };
    let programs = [kept(Program::Odial, "odial")?, kept(Program::Display, "odial-display")?];
    Builder::new_current_thread().enable_all().build()?.block_on(async {
        let Some(listener) = claim_or_start(&names, START_LIMIT).await? else {
            info!("odial already runs, or is started again by the session that was there before");
            return Ok(Outcome::Stopped);
        };
        let mut ending = Ending::watch()?;
        let session = Session { names, programs, rules: Rules::default(), stop_limit: STOP_LIMIT };
        let outcome = session.run(listener, ending.next()).await;
        // Only now, because Windows may end this program after it.
        drop(ending);
        Ok(outcome)
    })
}

/// A program of odial with this name, in the folder of this one.
pub fn beside(name: &str) -> io::Result<PathBuf> {
    Ok(env::current_exe()?.with_file_name(format!("{name}{}", env::consts::EXE_SUFFIX)))
}

/// Starts `odial --session` and does not wait for it. `odial` is the path of that program, see
/// `beside`.
pub fn launch(odial: &Path) -> io::Result<()> {
    command(odial).arg("--session").spawn().map(drop)
}

/// For a program of odial that goes on without this one. It gets no console, and keeps neither
/// the output of this program open nor the folder that this was started in.
fn command(program: &Path) -> process::Command {
    // Windows also passes on what the new program does not ask for.
    for own in
        [io::stdin().as_raw_handle(), io::stdout().as_raw_handle(), io::stderr().as_raw_handle()]
    {
        // SAFETY: it only changes a mark of the handle, and fails if there is none.
        let _ =
            unsafe { SetHandleInformation(HANDLE(own), HANDLE_FLAG_INHERIT.0, HANDLE_FLAGS(0)) };
    }
    let mut command = process::Command::new(program);
    if let Some(folder) = program.parent() {
        command.current_dir(folder);
    }
    command.creation_flags(DETACHED_PROCESS.0);
    command.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    command
}

/// Takes the place of the session. If there already is one, it starts what has ended for good
/// instead, and the result is nothing. If that one is just ending, this waits for it, but not
/// longer than `limit`. The error is `AddrInUse` if the name belongs to somebody else.
pub async fn claim_or_start(names: &Names, limit: Duration) -> io::Result<Option<Listener>> {
    let deadline = Instant::now() + limit;
    loop {
        let taken = match Listener::claim(names, Program::Session) {
            Err(error) if error.kind() == io::ErrorKind::AddrInUse => error,
            result => return result.map(Some),
        };
        match requests::ask(names, Program::Session, &Request::Start).await {
            Ok(_) => return Ok(None),
            Err(error) if Instant::now() >= deadline => {
                let is_nobody_there = error.kind() == io::ErrorKind::NotFound;
                return Err(if is_nobody_there { taken } else { error });
            }
            Err(_) => sleep(RETRY_DELAY).await,
        }
    }
}

impl Session {
    /// Must be called within a Tokio runtime. `ending` is ready when Windows ends the session.
    pub async fn run(self, listener: Listener, ending: impl Future<Output = ()>) -> Outcome {
        let Self { names, programs, rules, stop_limit } = self;
        let is_ending = Arc::new(AtomicBool::new(false));
        let (ask, mut asked) = mpsc::unbounded_channel();
        let mut serving = JoinSet::new();
        serving.spawn(listener.serve({
            let is_ending = is_ending.clone();
            move |_, pipe| talk(pipe, ask.clone(), is_ending.clone())
        }));

        let mut slots = programs.map(|kept| Slot::new(kept, rules));
        slots.iter_mut().for_each(Slot::start);
        tokio::pin!(ending);
        loop {
            let [odial, display] = &mut slots;
            let request = if odial.has_ended() && display.has_ended() {
                match asked.try_recv() {
                    Ok(request) => request,
                    // Nothing waits before this returns, so a later request gets no answer, and
                    // whoever sent it takes this place.
                    Err(_) => {
                        info!("nothing is left to run");
                        let failed = odial.has_failed || display.has_failed;
                        return Outcome::NothingLeft { failed };
                    }
                }
            } else {
                tokio::select! {
                    // First what could keep the others from being started.
                    biased;
                    () = &mut ending => Request::Stop,
                    // The channel never closes, because `serving` has the other end.
                    Some(request) = asked.recv() => request,
                    () = odial.change() => continue,
                    () = display.change() => continue,
                }
            };
            if request == Request::Stop {
                break;
            }
            slots.iter_mut().for_each(Slot::start_anew);
        }
        is_ending.store(true, Ordering::Relaxed);
        info!("stopping");
        let [odial, display] = &mut slots;
        tokio::join!(odial.stop(&names, stop_limit), display.stop(&names, stop_limit));
        info!("stopped");
        Outcome::Stopped
    }
}

/// Answers one other program. Only requests to start and to stop get through.
async fn talk(pipe: NamedPipeServer, ask: mpsc::UnboundedSender<Request>, ends: Arc<AtomicBool>) {
    let mut other = Connection::new(pipe, MAX_LENGTH);
    let answering = async {
        while let Some(line) = other.read().await? {
            let answer = match serde_json::from_slice(&line) {
                Ok(Request::Start) if ends.load(Ordering::Relaxed) => {
                    Answer::Refused { reason: "odial is ending just now".into() }
                }
                Ok(request @ (Request::Start | Request::Stop)) => {
                    // From now on nothing else can be started.
                    ends.fetch_or(request == Request::Stop, Ordering::Relaxed);
                    let _ = ask.send(request);
                    Answer::Done
                }
                Ok(_) => Answer::Refused { reason: "only odial itself does that".into() },
                Err(error) => Answer::Refused { reason: error.to_string() },
            };
            other.write(&answer).await?;
        }
        Ok(())
    };
    let result: io::Result<()> = answering.await;
    if let Err(error) = result {
        other.give_up(&error);
    }
}

enum State {
    Running(Box<Child>),
    /// Is started then.
    Waiting(Instant),
    /// For good, unless somebody asks to start it anew.
    Ended,
}

struct Slot {
    kept: Kept,
    restarts: Restarts,
    state: State,
    /// Why it has ended for good.
    has_failed: bool,
}

impl Slot {
    fn new(kept: Kept, rules: Rules) -> Self {
        Self { kept, restarts: Restarts::new(rules), state: State::Ended, has_failed: false }
    }

    fn has_ended(&self) -> bool {
        matches!(self.state, State::Ended)
    }

    fn start(&mut self) {
        let Kept { program, path, arguments } = &self.kept;
        match Command::from(command(path)).args(arguments).spawn() {
            Ok(child) => {
                info!("started {program}");
                self.state = State::Running(Box::new(child));
            }
            Err(error) => {
                error!("cannot start {}: {error}", path.display());
                self.decide(None);
            }
        }
    }

    fn start_anew(&mut self) {
        self.restarts.forget();
        if self.has_ended() {
            self.start();
        }
    }

    /// Waits for the end of the program, or until it is time to start it again, and does what
    /// has to be done. Safe to cancel.
    async fn change(&mut self) {
        match &mut self.state {
            State::Running(child) => {
                let status = child.wait().await;
                let program = self.kept.program;
                match &status {
                    Ok(status) if status.success() => info!("{program} has ended"),
                    Ok(status) => warn!("{program} has ended with {status}"),
                    Err(error) => error!("cannot wait for {program}: {error}"),
                }
                self.decide(status.ok().and_then(|status| status.code()));
            }
            State::Waiting(until) => {
                sleep_until((*until).into()).await;
                self.start();
            }
            State::Ended => std::future::pending().await,
        }
    }

    fn decide(&mut self, status: Option<i32>) {
        let program = self.kept.program;
        let next = self.restarts.ended(status, Instant::now());
        match next {
            Next::Again(_) | Next::Done => {}
            Next::ForTheUser => {
                error!("{program} is not started again before its problem is solved, see its log");
            }
            Next::TooOften => error!("{program} fails again and again, so it is not started again"),
        }
        self.has_failed = matches!(next, Next::ForTheUser | Next::TooOften);
        self.state = match next {
            Next::Again(at) => State::Waiting(at),
            _ => State::Ended,
        };
    }

    async fn stop(&mut self, names: &Names, limit: Duration) {
        if let State::Running(child) = &mut self.state {
            let (program, number) = (self.kept.program, child.id());
            let asking = async {
                // Just after its start it has no pipe yet.
                while !is_asked_to_stop(names, program, number).await {
                    sleep(RETRY_DELAY).await;
                }
                std::future::pending::<()>().await;
            };
            tokio::select! {
                _ = child.wait() => {}
                () = asking => {}
                () = sleep(limit) => {
                    warn!("{program} does not react, so it is ended by force");
                    if let Err(error) = child.kill().await {
                        error!("cannot end {program}: {error}");
                    }
                }
            }
        }
        self.state = State::Ended;
    }
}

/// Only the process with this number: another one with the same name is not ours.
async fn is_asked_to_stop(names: &Names, program: Program, process: Option<u32>) -> bool {
    let asking = async {
        let mut client = Client::connect(names, program).await?;
        if Some(client.process()?) != process {
            return Err(io::ErrorKind::NotFound.into());
        }
        client.ask(&Request::Stop, |_| {}).await
    };
    asking.await.is_ok()
}
