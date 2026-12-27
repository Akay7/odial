//! Commands to a running odial.

use std::io;
use std::process::ExitCode;
use std::time::Duration;

use tokio::runtime::Builder;
use tokio::time::{Instant, sleep};
use windows::Win32::Foundation::{CloseHandle, HANDLE, WAIT_TIMEOUT};
use windows::Win32::System::Threading::{OpenProcess, PROCESS_SYNCHRONIZE, WaitForSingleObject};

use super::autostart::{self, Wish};
use super::link::{self, Reached};
use super::pipe::{self, Names, Program};
use super::requests::{Client, Request};
use super::supervisor;
use super::value::Quantity;

/// What the help says about odial.
pub const ABOUT: &str = "DialPad driver for ASUS laptops on Windows";

const STOP_LIMIT: Duration = Duration::from_secs(10);
const POLL_DELAY: Duration = Duration::from_millis(20);

#[derive(clap::Args)]
pub struct Commands {
    /// Let a running odial and its display read the configuration again
    #[arg(long, exclusive = true)]
    reload: bool,
    /// End odial and its display
    #[arg(long, exclusive = true)]
    stop: bool,
    /// Run odial and its display, and start them again after a failure
    #[arg(long, exclusive = true)]
    session: bool,
    /// What Windows starts when you sign in: the same as --session, unless you have switched it
    /// off. `off` and `on` change that for your account
    #[arg(long, value_name = "on|off", exclusive = true)]
    autostart: Option<Option<Wish>>,
    /// Print the volume or the brightness in percent and exit
    #[arg(long, value_name = "NAME", exclusive = true)]
    value: Option<Quantity>,
}

impl Commands {
    /// Carries out the one that was given, if there is one.
    pub fn run(&self) -> Option<ExitCode> {
        let result = if self.reload {
            run(reload)
        } else if self.stop {
            run(async |names| stop(names, STOP_LIMIT).await)
        } else if self.session {
            return Some(supervisor::session());
        } else if let Some(wish) = self.autostart {
            return Some(autostart::run(wish));
        } else {
            print(self.value?)
        };
        // These only print, without a log.
        Some(match result {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => {
                eprintln!("{error}");
                ExitCode::FAILURE
            }
        })
    }
}

/// For the value commands of the configuration.
fn print(quantity: Quantity) -> io::Result<()> {
    let percent = quantity
        .read()
        .map_err(|error| io::Error::new(error.kind(), format!("odial: cannot read it: {error}")))?;
    println!("{percent}");
    Ok(())
}

fn run(command: impl AsyncFnOnce(&Names) -> io::Result<()>) -> io::Result<()> {
    let names = Names::own()?;
    Builder::new_current_thread().enable_all().build()?.block_on(command(&names))
}

fn not_running() -> io::Error {
    io::Error::new(io::ErrorKind::NotFound, "odial is not running")
}

async fn reload(names: &Names) -> io::Result<()> {
    let Reached { odial, display } = link::reload(names).await?;
    if !odial {
        return Err(not_running());
    }
    if !display {
        println!("odial reads the configuration again. odial-display is not running.");
    }
    Ok(())
}

/// Ends odial, its display and `odial --session`. Only succeeds when all of them have ended, so
/// that their files can be replaced. They have so much time for that. One that hangs does not keep
/// the others running.
pub async fn stop(names: &Names, limit: Duration) -> io::Result<()> {
    let found = |program| Running::find(names, program);
    let (session, odial, display) =
        tokio::join!(found(Program::Session), found(Program::Odial), found(Program::Display));
    // The session first, so that it does not start the others again.
    let mut running: Vec<_> = [session, odial, display].into_iter().flatten().collect();
    if running.is_empty() {
        return Err(not_running());
    }
    let deadline = Instant::now() + limit;
    for program in &mut running {
        program.ask_to_stop().await;
    }
    loop {
        running.retain(|program| program.is_running(names));
        if running.is_empty() {
            return Ok(());
        }
        if Instant::now() >= deadline {
            let left: Vec<_> = running.iter().map(|left| left.program.to_string()).collect();
            return Err(io::Error::other(format!("still running: {}", left.join(", "))));
        }
        sleep(POLL_DELAY).await;
    }
}

/// A program that has to end.
struct Running {
    program: Program,
    /// Missing if it takes no connection, because it hangs.
    client: Option<Client>,
    /// Missing if it takes no connection or belongs to an administrator.
    process: Option<Process>,
}

impl Running {
    async fn find(names: &Names, program: Program) -> Option<Self> {
        let client = match Client::connect(names, program).await {
            Err(error) if error.kind() == io::ErrorKind::NotFound => return None,
            result => result.ok(),
        };
        // Now, because the number could mean another process after the connection has ended.
        let number = client.as_ref().and_then(|client| client.process().ok());
        let process = number.and_then(|number| Process::open(number).ok());
        Some(Self { program, client, process })
    }

    async fn ask_to_stop(&mut self) {
        if let Some(mut client) = self.client.take() {
            // It fails if the program has ended already. If it hangs, that shows later.
            let _ = client.ask(&Request::Stop, |_| {}).await;
        }
    }

    fn is_running(&self, names: &Names) -> bool {
        match &self.process {
            Some(process) => process.is_running(),
            // Its pipe ends with it.
            None => !pipe::try_connect(names, self.program)
                .is_err_and(|error| error.kind() == io::ErrorKind::NotFound),
        }
    }
}

struct Process(HANDLE);

impl Process {
    fn open(number: u32) -> io::Result<Self> {
        // SAFETY: it only takes numbers.
        Ok(Self(unsafe { OpenProcess(PROCESS_SYNCHRONIZE, false, number) }?))
    }

    fn is_running(&self) -> bool {
        // SAFETY: the handle is open.
        unsafe { WaitForSingleObject(self.0, 0) == WAIT_TIMEOUT }
    }
}

impl Drop for Process {
    fn drop(&mut self) {
        // SAFETY: it is open, and nobody uses it any more.
        let _ = unsafe { CloseHandle(self.0) };
    }
}
