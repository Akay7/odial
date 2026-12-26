//! Performs actions: keys and scrolling with `SendInput`, commands with `cmd`.

use std::collections::HashSet;
use std::ffi::OsString;
use std::os::windows::ffi::OsStringExt;
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::Duration;
use std::{env, io, process};

use tokio::process::{Child, Command};
use tokio::time::timeout;
use tracing::{debug, warn};
use windows::Win32::Foundation::{HANDLE, MAX_PATH};
use windows::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, TH32CS_SNAPTHREAD, THREADENTRY32, Thread32First, Thread32Next,
};
use windows::Win32::System::JobObjects::{
    AssignProcessToJobObject, CreateJobObjectW, TerminateJobObject,
};
use windows::Win32::System::SystemInformation::GetSystemDirectoryW;
use windows::Win32::System::Threading::{
    CREATE_NO_WINDOW, CREATE_SUSPENDED, OpenThread, ResumeThread, THREAD_SUSPEND_RESUME,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{INPUT, SendInput};

use super::brightness::Brightness;
use super::keys;
use crate::config::{Action, Config, Key};
use crate::output::{keys_used, run_command};

/// Marks the keys and the scrolling that odial sends, in `dwExtraInfo` ("odia").
pub const MARK: usize = 0x6f64_6961;

type SendEvents = dyn FnMut(&[INPUT]) -> io::Result<()>;

pub struct Output {
    send: Box<SendEvents>,
    change_brightness: Box<dyn FnMut(i32)>,
    /// Keys without a match that the log has already.
    named: HashSet<Key>,
}

impl Output {
    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        let mut brightness = Brightness::default();
        Self::with(send, move |steps| brightness.step(steps))
    }

    /// `send` gets the events that belong together, and `change_brightness` gets steps. So tests
    /// can see what would happen.
    pub fn with(
        send: impl FnMut(&[INPUT]) -> io::Result<()> + 'static,
        change_brightness: impl FnMut(i32) + 'static,
    ) -> Self {
        let change_brightness = Box::new(change_brightness);
        Self { send: Box::new(send), change_brightness, named: HashSet::new() }
    }

    /// Names the keys that `config` uses and Windows does not have. There is nothing else to
    /// prepare here.
    pub fn offer(&mut self, config: &Config) -> io::Result<()> {
        for key in keys_used(config) {
            if !keys::has_match(key) && self.named.insert(key) {
                warn!("Windows has no {}, so a shortcut with it does nothing", key.name());
            }
        }
        Ok(())
    }

    /// Never fails: Windows only refuses while a prompt is in front, and that passes. Must be
    /// called within a Tokio runtime.
    pub fn perform(&mut self, action: &Action) -> io::Result<()> {
        match action {
            Action::Keys(keys) => {
                if let Some(shortcut) = keys::shortcut(keys) {
                    self.send(&shortcut.presses, &shortcut.releases);
                    if shortcut.brightness != 0 {
                        (self.change_brightness)(shortcut.brightness);
                    }
                }
            }
            Action::Scroll(steps) => self.send(&[keys::wheel(*steps)], &[]),
            Action::Command(command) => run_command(command),
        }
        Ok(())
    }

    /// Sends all at once, so that nothing comes between.
    fn send(&mut self, presses: &[INPUT], releases: &[INPUT]) {
        let all = [presses, releases].concat();
        if all.is_empty() {
            return;
        }
        if let Err(error) = (self.send)(&all) {
            warn!("Windows does not take keys or scrolling now: {error}");
            // Some may have been pressed.
            if !releases.is_empty()
                && let Err(error) = (self.send)(releases)
            {
                debug!("nor their release: {error}");
            }
        }
    }
}

fn send(events: &[INPUT]) -> io::Result<()> {
    // SAFETY: the size is the one of the structure, which has the type that it says.
    let sent = unsafe { SendInput(events, size_of::<INPUT>() as i32) };
    if sent as usize == events.len() { Ok(()) } else { Err(io::Error::last_os_error()) }
}

/// A command for the shell of the system. It finds the programs of odial by their name.
pub fn shell(command: &str) -> Command {
    let program = env::current_exe().ok();
    shell_beside(program.as_deref().and_then(Path::parent), command)
}

/// The same with the programs in this folder.
pub fn shell_beside(folder: Option<&Path>, command: &str) -> Command {
    // The full path, so that no other `cmd` can take its place. `/D` leaves out what the registry
    // wants to run with every `cmd`, and `/S` takes away the outer quotes and nothing else.
    let mut shell = Command::new(system_folder().join("cmd.exe"));
    shell.args(["/D", "/S", "/C"]).raw_arg(format!("\"{command}\""));
    shell.creation_flags(CREATE_NO_WINDOW.0);
    if let Some(mut path) = folder.and_then(|folder| env::join_paths([folder]).ok()) {
        if let Some(others) = env::var_os("PATH") {
            path.push(";");
            path.push(others);
        }
        shell.env("PATH", path);
    }
    // `cmd` looks for programs first where it was started.
    if let Some(home) = env::home_dir().filter(|home| home.is_dir()) {
        shell.current_dir(home);
    }
    shell
}

fn system_folder() -> PathBuf {
    let mut path = [0; MAX_PATH as usize];
    // SAFETY: the buffer is as long as it says.
    let length = unsafe { GetSystemDirectoryW(Some(&mut path)) } as usize;
    OsString::from_wide(path.get(..length).unwrap_or_default()).into()
}

/// Runs a shell command and waits for its end, but not longer than `limit`: then it is ended
/// with everything that it has started, and the error is `TimedOut`.
pub async fn read(command: &str, limit: Duration) -> io::Result<process::Output> {
    let mut child = shell(command)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        // So that it cannot start anything before it is in the job.
        .creation_flags((CREATE_NO_WINDOW | CREATE_SUSPENDED).0)
        .spawn()?;
    let mut job = match Job::start(&child) {
        Ok(job) => job,
        Err(error) => {
            let _ = child.start_kill();
            return Err(error);
        }
    };
    let output = timeout(limit, child.wait_with_output()).await??;
    job.ends_all = false;
    Ok(output)
}

/// A process with everything that it starts. Unless told otherwise, all of it ends with this.
struct Job {
    /// Not a `HANDLE`, so that other threads can use it too.
    handle: OwnedHandle,
    ends_all: bool,
}

impl Job {
    /// `child` was created with `CREATE_SUSPENDED`, and runs after this.
    fn start(child: &Child) -> io::Result<Self> {
        let gone = || io::Error::other("the command has already ended");
        let (process, id) = child.raw_handle().zip(child.id()).ok_or_else(gone)?;
        // SAFETY: a new job without a name belongs to nobody else, and the process exists as long
        // as `child`.
        let handle = unsafe {
            let handle = OwnedHandle::from_raw_handle(CreateJobObjectW(None, None)?.0);
            AssignProcessToJobObject(HANDLE(handle.as_raw_handle()), HANDLE(process))?;
            handle
        };
        let job = Self { handle, ends_all: true };
        resume(id)?;
        Ok(job)
    }
}

impl Drop for Job {
    fn drop(&mut self) {
        if self.ends_all {
            // SAFETY: the handle is open.
            if let Err(error) =
                unsafe { TerminateJobObject(HANDLE(self.handle.as_raw_handle()), 1) }
            {
                debug!("cannot end what a command has started: {error}");
            }
        }
    }
}

/// Lets a process run that was created with `CREATE_SUSPENDED`. The standard library does not
/// give its thread, so this looks for it among all.
fn resume(process: u32) -> io::Result<()> {
    let mut entry =
        THREADENTRY32 { dwSize: size_of::<THREADENTRY32>() as u32, ..Default::default() };
    let mut was_found = false;
    // SAFETY: `entry` has the size that it says, and the handles are open.
    unsafe {
        let all = OwnedHandle::from_raw_handle(CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD, 0)?.0);
        let all = HANDLE(all.as_raw_handle());
        let mut next = Thread32First(all, &mut entry);
        while next.is_ok() {
            if entry.th32OwnerProcessID == process {
                let thread = OpenThread(THREAD_SUSPEND_RESUME, false, entry.th32ThreadID)?;
                let thread = OwnedHandle::from_raw_handle(thread.0);
                if ResumeThread(HANDLE(thread.as_raw_handle())) == u32::MAX {
                    return Err(io::Error::last_os_error());
                }
                was_found = true;
            }
            next = Thread32Next(all, &mut entry);
        }
    }
    if was_found { Ok(()) } else { Err(io::Error::other("the command has no thread")) }
}
