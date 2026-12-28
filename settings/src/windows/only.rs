//! One window for the usual configuration file, however often it is started.

use std::io;
use std::thread::{self, sleep};
use std::time::{Duration, Instant};

use anyhow::bail;
use odial::windows::log;
use odial::windows::output::send_nothing;
use odial::windows::pipe::Names;
use odial::windows::settings::{self, is_active};
use windows::Win32::Foundation::{
    E_ACCESSDENIED, ERROR_ALREADY_EXISTS, GetLastError, HANDLE, HWND,
};
use windows::Win32::System::Threading::CreateMutexW;
use windows::core::{HSTRING, Owned};

use super::front;

/// How long another window may take to open or to close.
const PATIENCE: Duration = Duration::from_secs(5);
/// How long Windows may take to bring a window to the front.
const RAISE_LIMIT: Duration = Duration::from_secs(1);
const RETRY_DELAY: Duration = Duration::from_millis(50);

/// Exists as long as the window. The lock on the file does not say the same: the dial also holds
/// that one, while it is opening the window.
pub struct OnlyWindow {
    _mutex: Owned<HANDLE>,
}

/// Allows this program to open its window. If there already is one, that one comes to the front,
/// and the result is nothing.
pub fn claim() -> anyhow::Result<Option<OnlyWindow>> {
    // With the names of the pipes, so that tests do not meet a window that is in use.
    let name = format!(r"Local\{}-settings", Names::own()?.prefix);
    claim_with(&name, settings::find_usual, bring_to_front)
}

/// The same for this name. `find` looks for the window of whoever has it, and `raise` brings that
/// one to the front.
pub fn claim_with(
    name: &str,
    find: impl Fn() -> Option<HWND>,
    raise: impl Fn(HWND) -> anyhow::Result<()>,
) -> anyhow::Result<Option<OnlyWindow>> {
    let start = Instant::now();
    while start.elapsed() < PATIENCE {
        if let Some(only) = OnlyWindow::new(name)? {
            return Ok(Some(only));
        }
        // It may still be opening, or just be closing.
        if let Some(window) = find() {
            match raise(window) {
                Ok(()) => return Ok(None),
                Err(error) if find().is_some() => return Err(error),
                // It was closed meanwhile, so this one can open.
                Err(_) => {}
            }
        }
        sleep(RETRY_DELAY);
    }
    bail!("the settings window is open already, but cannot be found")
}

impl OnlyWindow {
    /// Nothing if another program has it.
    fn new(name: &str) -> io::Result<Option<Self>> {
        // It has to live longer than the question below, because giving back its memory can change
        // the last error.
        let name = HSTRING::from(name);
        // SAFETY: the handle is new, and closed by its owner, also if the mutex is an old one. Then
        // the last error says so.
        unsafe {
            let mutex = match CreateMutexW(None, false, &name) {
                // It belongs to a program with more rights, such as one of an administrator.
                Err(error) if error.code() == E_ACCESSDENIED => return Ok(None),
                mutex => mutex?,
            };
            let is_new = GetLastError() != ERROR_ALREADY_EXISTS;
            let mutex = Owned::new(mutex);
            Ok(is_new.then_some(Self { _mutex: mutex }))
        }
    }
}

/// Brings the window that is already open to the front. Fails if there is none, or if Windows does
/// not allow it. The button of the window in the taskbar flashes then.
pub fn raise() -> anyhow::Result<()> {
    let Some(window) = settings::find() else { bail!("no settings window is open") };
    bring_to_front(window)
}

/// Brings a new window to the front. Windows does that by itself after a click, but not after a
/// touch on the dial. It takes a moment, so it has a thread of its own.
///
/// The window has been there for a while when this is called. If it was in front and is not any
/// more, the user has chosen another one, which stays there.
pub fn show_new(window: HWND) {
    let window = window.0 as isize;
    thread::spawn(move || {
        let window = HWND(window as _);
        let was_there = || is_active(window) || front::has_been();
        if let Err(error) = bring_with(|| settings::raise(window), was_there, send_nothing) {
            log::problem("odial-settings", format_args!("{error:#}"));
        }
    });
}

fn bring_to_front(window: HWND) -> anyhow::Result<()> {
    bring_with(|| settings::raise(window), || is_active(window), send_nothing)
}

/// The same with others who ask Windows for it, know whether nothing is left to do, and make this
/// the program that got the last input.
pub fn bring_with(
    raise: impl Fn(),
    is_done: impl Fn() -> bool,
    send_nothing: impl Fn() -> io::Result<()>,
) -> anyhow::Result<()> {
    if is_done() {
        return Ok(());
    }
    let start = Instant::now();
    loop {
        raise();
        sleep(RETRY_DELAY);
        if is_done() {
            return Ok(());
        }
        if start.elapsed() > RAISE_LIMIT {
            bail!("Windows does not bring the settings window to the front");
        }
        // It also fails while Windows asks for an administrator. Then the time runs out.
        let _ = send_nothing();
    }
}
