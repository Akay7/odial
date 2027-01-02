//! Performs actions: keys and scrolling with `SendInput`, commands with `cmd`.

use std::collections::HashSet;
use std::ffi::OsString;
use std::os::windows::ffi::OsStringExt;
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::path::{Path, PathBuf};
use std::process::{ExitStatus, Stdio};
use std::time::Duration;
use std::{env, io, process};

use tokio::process::{Child, Command};
use tokio::task::spawn_blocking;
use tokio::time::timeout;
use tracing::{debug, warn};
use windows::Win32::Foundation::{HANDLE, MAX_PATH};
use windows::Win32::Globalization::{CP_OEMCP, MULTI_BYTE_TO_WIDE_CHAR_FLAGS, MultiByteToWideChar};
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
use super::desktop::Desktop;
use super::keys;
use super::modifiers::{Modifiers, is_held, modifier};
use super::value::Quantity;
use super::wheel::{Grips, WindowsDesk};
use crate::config::{Action, App, Config, Key, Modifier, Need};
use crate::dial::Grip;
use crate::output::{keys_used, run_command};

/// Marks the keys and the scrolling that odial sends, in `dwExtraInfo` ("odia").
pub const MARK: usize = 0x6f64_6961;

type SendEvents = dyn FnMut(&[INPUT]) -> io::Result<()>;

pub struct Output {
    send: Box<SendEvents>,
    change_brightness: Box<dyn FnMut(i32)>,
    is_held: Box<dyn Fn(Modifier) -> bool>,
    /// Keys without a match that the log has already.
    named: HashSet<Key>,
    grips: Grips,
    /// What the log has already said about radial menus that do nothing.
    wheels: HashSet<String>,
    /// Whether there has been a configuration.
    is_used: bool,
}

impl Output {
    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        let mut brightness = Brightness::default();
        let change_brightness = move |steps| brightness.step(steps);
        Self::with(send, change_brightness, is_held, Grips::new(WindowsDesk::default()))
    }

    /// `send` gets the events that belong together, `change_brightness` gets steps, and `is_held`
    /// says which keys the user holds. So tests can see what would happen.
    pub fn with(
        send: impl FnMut(&[INPUT]) -> io::Result<()> + 'static,
        change_brightness: impl FnMut(i32) + 'static,
        is_held: impl Fn(Modifier) -> bool + 'static,
        grips: Grips,
    ) -> Self {
        let (send, change_brightness) = (Box::new(send), Box::new(change_brightness));
        Self {
            send,
            change_brightness,
            is_held: Box::new(is_held),
            named: HashSet::new(),
            grips,
            wheels: HashSet::new(),
            is_used: false,
        }
    }

    /// Nothing to do here: for Windows, media keys mean the same whatever is held.
    pub fn follow(&mut self, _keys: &Modifiers, _desktop: &Desktop) {}

    /// Names the keys that `config` uses and Windows does not have, and the radial menus that do
    /// nothing. Adds a controller if one of them needs it. The first time, it also releases what was
    /// held when odial was killed.
    pub fn offer(&mut self, config: &Config) -> io::Result<()> {
        for key in keys_used(config) {
            if !keys::has_match(key) && self.named.insert(key) {
                warn!("Windows has no {}, so what uses it does nothing", key.name());
            }
        }
        let others = ("all other apps".to_string(), &config.default);
        for (app, profile) in
            config.apps.iter().map(|app| (name_of(app), &app.profile)).chain([others])
        {
            for function in profile.all() {
                let wheel = function.wheel.as_ref();
                let Some(reason) = wheel.and_then(|wheel| self.grips.does_nothing(wheel)) else {
                    continue;
                };
                let line = format!("`{}` for {app} does nothing, because {reason}", function.title);
                if !self.wheels.contains(&line) {
                    warn!("{line}");
                    self.wheels.insert(line);
                }
            }
        }
        self.grips.want_controller(config.needs(Need::Gamepad));
        // Later, what is down belongs to the user.
        if !std::mem::replace(&mut self.is_used, true) {
            self.grips.release_all(config.functions().filter_map(|function| function.wheel));
        }
        Ok(())
    }

    /// The mouse belongs to somebody else now, and they must not see the controller.
    pub fn withdraw(&mut self) -> io::Result<()> {
        self.grips.leave();
        Ok(())
    }

    /// Holds a button for a radial menu and points in it. Never fails, as `perform`. Must be called
    /// within a Tokio runtime.
    pub fn grip(&mut self, grip: Grip) -> io::Result<()> {
        self.grips.perform(grip);
        Ok(())
    }

    /// Never fails: Windows only refuses while a prompt is in front, and that passes. Must be
    /// called within a Tokio runtime.
    pub fn perform(&mut self, action: &Action) -> io::Result<()> {
        match action {
            Action::Keys(keys) => {
                // Pressing and releasing Ctrl would also end the Ctrl that the user holds.
                let is_there = |key: &Key| modifier(*key).is_some_and(&self.is_held);
                let missing: Vec<_> = keys.iter().copied().filter(|key| !is_there(key)).collect();
                if let Some(shortcut) = keys::shortcut(&missing) {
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

/// What the configuration looks for.
fn name_of(app: &App) -> String {
    let name = app.patterns.iter().chain(&app.titles).next();
    format!("`{}`", name.map_or("", String::as_str))
}

/// Makes this program the one that got the last input, and only that one may bring a window to the
/// front. A finger on the touchpad gives this right to nobody. The pointer stays where it is.
///
/// Only for a program that the user has started to see its window.
pub fn send_nothing() -> io::Result<()> {
    send(&[keys::nothing()])
}

pub(super) fn send(events: &[INPUT]) -> io::Result<()> {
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
    if let Some(home) = env::home_dir().filter(|home| home.is_dir()) {
        shell.current_dir(home);
    }
    // Otherwise `cmd` looks for programs there first, and one with the name of odial would win.
    shell.env("NoDefaultCurrentDirectoryInExePath", "1");
    shell
}

fn system_folder() -> PathBuf {
    let mut path = [0; MAX_PATH as usize];
    // SAFETY: the buffer is as long as it says.
    let length = unsafe { GetSystemDirectoryW(Some(&mut path)) } as usize;
    OsString::from_wide(path.get(..length).unwrap_or_default()).into()
}

/// What a program has written. Many write UTF-8, but `cmd` itself uses the older code page that
/// Windows has for the terminal.
pub fn text(written: &[u8]) -> String {
    if let Ok(text) = str::from_utf8(written) {
        return text.to_owned();
    }
    // There are never more letters than bytes.
    let mut letters = vec![0; written.len()];
    let how = MULTI_BYTE_TO_WIDE_CHAR_FLAGS(0);
    // SAFETY: both have the length that they say.
    let length = unsafe { MultiByteToWideChar(CP_OEMCP, how, written, Some(&mut letters)) };
    letters.truncate(usize::try_from(length).unwrap_or_default());
    String::from_utf16_lossy(&letters)
}

/// Whether `read` answers this command itself, within some milliseconds.
pub fn is_quick(command: &str) -> bool {
    Quantity::asked_by(command).is_some()
}

/// Runs a shell command and waits for its end, but not longer than `limit`: then it is ended
/// with everything that it has started, and the error is `TimedOut`.
pub async fn read(command: &str, limit: Duration) -> io::Result<process::Output> {
    if let Some(quantity) = Quantity::asked_by(command) {
        let percent = timeout(limit, spawn_blocking(move || quantity.read())).await???;
        let stdout = percent.to_string().into();
        return Ok(process::Output { status: ExitStatus::default(), stdout, stderr: Vec::new() });
    }
    let command = command.to_owned();
    // The dial has only one thread, and would stand still for most of the time that this takes.
    let (child, mut job) = spawn_blocking(move || start(&command)).await??;
    let output = timeout(limit, child.wait_with_output()).await??;
    job.ends_all = false;
    Ok(output)
}

/// Starts a command whose output is wanted, in a job of its own. Looking for its thread takes
/// about 60 ms.
fn start(command: &str) -> io::Result<(Child, Job)> {
    let mut child = shell(command)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        // So that it cannot start anything before it is in the job.
        .creation_flags((CREATE_NO_WINDOW | CREATE_SUSPENDED).0)
        .spawn()?;
    match Job::start(&child) {
        Ok(job) => Ok((child, job)),
        Err(error) => {
            let _ = child.start_kill();
            Err(error)
        }
    }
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
                return Ok(());
            }
            next = Thread32Next(all, &mut entry);
        }
    }
    Err(io::Error::other("the command has no thread"))
}
