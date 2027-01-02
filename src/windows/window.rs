//! The active window, as the configuration sees it.

use std::io;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering::SeqCst};
use std::sync::{Arc, Condvar, Mutex, PoisonError};
use std::time::Duration;

use tokio::sync::watch;
use tracing::debug;
use windows::Win32::Foundation::{
    APPMODEL_ERROR_NO_APPLICATION, ERROR_SUCCESS, HANDLE, HWND, LPARAM, LRESULT, WPARAM,
};
use windows::Win32::Storage::EnhancedStorage::PKEY_AppUserModel_ID;
use windows::Win32::Storage::Packaging::Appx::GetApplicationUserModelId;
use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx, CoUninitialize};
use windows::Win32::System::Threading::{
    GetCurrentProcess, OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
    QueryFullProcessImageNameW,
};
use windows::Win32::UI::Shell::PropertiesSystem::{IPropertyStore, SHGetPropertyStoreForWindow};
use windows::Win32::UI::WindowsAndMessaging::{
    EVENT_OBJECT_DESTROY, EVENT_OBJECT_NAMECHANGE, EVENT_SYSTEM_FOREGROUND,
    EVENT_SYSTEM_MINIMIZEEND, EVENT_SYSTEM_MINIMIZESTART, FindWindowExW, GetClassNameW,
    GetForegroundWindow, GetWindowTextW, GetWindowThreadProcessId, KillTimer, PostMessageW,
    SetTimer, WM_APP, WM_TIMER,
};
use windows::core::{Owned, PCWSTR, PWSTR, w};

use super::events::{self, Events};
use super::messages::{Kind, Message, MessageThread};
use super::settings::minimised_of;
use crate::config::{Active, Window};

/// Is beside `odial.exe`.
const SETTINGS_PROGRAM: &str = "odial-settings.exe";

/// The window that Windows puts around apps of the Store, and the one of the app inside.
const FRAME: &str = "ApplicationFrameWindow";
const APP: PCWSTR = w!("Windows.UI.Core.CoreWindow");
/// Of the File Explorer. The other windows of that program are the desktop and the taskbars.
const FOLDER: &str = "CabinetWClass";
/// The start menu, the search and other parts of Windows. Lowercase.
const SYSTEM_APPS: &str = r"\windows\systemapps\";

/// The longest title and class that count, and the longest path that Windows has.
const LONGEST_TITLE: usize = 1024;
const LONGEST_PATH: usize = 0x8000;

/// How often to look again if something is not there yet, and for how long.
const WAIT: Duration = Duration::from_millis(100);
const MOST_WAITS: u32 = 20;
/// Own message: look whether another window is active. Windows does not tell of each one.
const LOOK: u32 = WM_APP + 0x101;
/// A finger waits for the answer. It usually takes less than a millisecond.
pub const LOOK_LIMIT: Duration = Duration::from_millis(50);
/// The only timer of the window for messages.
const TIMER: usize = 1;

/// What Windows tells about a window. What it does not tell is empty.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Seen {
    pub title: String,
    /// What Windows calls its class, which is seldom the name of a program.
    pub kind: String,
    /// The program, or the app in a frame.
    pub executable: String,
    /// The application id of the window, or else of the program.
    pub id: String,
}

impl Seen {
    /// Whether this is a frame whose app is still missing.
    pub fn is_waiting(&self) -> bool {
        self.kind == FRAME && self.executable.is_empty()
    }
}

/// What the configuration sees of a window, or nothing for the settings window of odial, whose
/// program is `settings`. A part of Windows itself, such as the taskbar, counts as no window.
pub fn describe(seen: &Seen, settings: &str) -> Option<Window> {
    let path = seen.executable.to_lowercase();
    if !path.is_empty() && path == settings.to_lowercase() {
        return None;
    }
    let file = seen.executable.rsplit('\\').next().unwrap_or_default();
    let is_explorer = file.eq_ignore_ascii_case("explorer.exe");
    if is_explorer && seen.kind != FOLDER || path.contains(SYSTEM_APPS) {
        return Some(Window::default());
    }
    let name = match file.len().checked_sub(4).and_then(|end| file.split_at_checked(end)) {
        Some((name, end)) if end.eq_ignore_ascii_case(".exe") => name,
        _ => file,
    };
    let class = format!("{name} {}", seen.id).trim().to_owned();
    Some(Window { class, executable: seen.executable.clone(), title: seen.title.clone() })
}

/// Asks Windows about a window. The thread needs COM for the application id.
pub fn read(window: HWND) -> Seen {
    // SAFETY: it writes at most as much as the buffer has room for. It does not wait for windows
    // of other programs.
    let title = text::<LONGEST_TITLE>(|buffer| unsafe { GetWindowTextW(window, buffer) });
    let kind = class_of(window);
    let owner = if kind == FRAME { app_in(window) } else { Some(window) };
    let program = owner.and_then(program_of);
    let id = id_of(window).or_else(|| app_id(**program.as_ref()?));
    let executable = program.and_then(|program| path_of(*program)).unwrap_or_default();
    Seen { title, kind, executable, id: id.unwrap_or_default() }
}

pub(super) fn class_of(window: HWND) -> String {
    // SAFETY: it writes at most as much as the buffer has room for, and does not wait.
    text::<LONGEST_TITLE>(|buffer| unsafe { GetClassNameW(window, buffer) })
}

/// What `write` puts into a buffer. It returns the length.
fn text<const LONGEST: usize>(write: impl FnOnce(&mut [u16]) -> i32) -> String {
    let mut buffer = [0; LONGEST];
    let length = usize::try_from(write(&mut buffer)).unwrap_or(0);
    String::from_utf16_lossy(&buffer[..length.min(LONGEST)])
}

fn app_in(frame: HWND) -> Option<HWND> {
    // SAFETY: the texts live for ever, and it fails if the window is gone.
    unsafe { FindWindowExW(Some(frame), None, APP, PCWSTR::null()) }.ok()
}

/// The process of a window. Also one of an administrator tells its name.
pub(super) fn program_of(window: HWND) -> Option<Owned<HANDLE>> {
    let mut process = 0;
    // SAFETY: only the number of the process is written.
    unsafe { GetWindowThreadProcessId(window, Some(&mut process)) };
    // SAFETY: the handle is new, and only closed by its owner.
    unsafe {
        Some(Owned::new(OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, process).ok()?))
    }
}

pub(super) fn path_of(program: HANDLE) -> Option<String> {
    let mut path = vec![0; LONGEST_PATH];
    let mut length = path.len() as u32;
    // SAFETY: the buffer has room for `length` letters.
    unsafe {
        let to = PWSTR(path.as_mut_ptr());
        QueryFullProcessImageNameW(program, PROCESS_NAME_WIN32, to, &mut length)
    }
    .ok()?;
    Some(String::from_utf16_lossy(path.get(..length as usize)?))
}

/// Only if the program has given one to its window.
fn id_of(window: HWND) -> Option<String> {
    // SAFETY: all of it lives until the end of this function.
    let id = unsafe {
        let properties: IPropertyStore = SHGetPropertyStoreForWindow(window).ok()?;
        properties.GetValue(&PKEY_AppUserModel_ID).ok()?
    };
    Some(id.to_string()).filter(|id| !id.is_empty())
}

/// Only apps in a package have one for the whole program.
fn app_id(program: HANDLE) -> Option<String> {
    let mut id = [0; LONGEST_TITLE];
    let mut length = id.len() as u32;
    // SAFETY: the buffer has room for `length` letters.
    let result = unsafe {
        let to = PWSTR(id.as_mut_ptr());
        GetApplicationUserModelId(program, &mut length, Some(to))
    };
    match result {
        // The length includes the end of the text.
        ERROR_SUCCESS => {
            Some(String::from_utf16_lossy(id.get(..(length as usize).saturating_sub(1))?))
        }
        APPMODEL_ERROR_NO_APPLICATION => None,
        error => {
            debug!("no application id: {}", io::Error::from_raw_os_error(error.0 as i32));
            None
        }
    }
}

/// The program of the settings window of odial.
pub(super) fn settings_program() -> Option<String> {
    // SAFETY: always allowed, and there is nothing to close.
    let own = path_of(unsafe { GetCurrentProcess() })?;
    Some(Path::new(&own).with_file_name(SETTINGS_PROGRAM).display().to_string())
}

/// Reports the active window until the thread is dropped.
pub fn follow() -> io::Result<(Following, watch::Receiver<Active>)> {
    // SAFETY: always allowed.
    follow_with(|| unsafe { GetForegroundWindow() }, settings_program().unwrap_or_default())
}

/// The same with somebody else who says which window is active, and the path of the settings
/// program.
pub fn follow_with(
    active: impl FnMut() -> HWND + Send + 'static,
    settings: String,
) -> io::Result<(Following, watch::Receiver<Active>)> {
    let (reports, windows) = watch::channel(Active::default());
    let looks = Arc::<Looks>::default();
    let counted = looks.clone();
    let setup = |own| {
        let mut follower = Follower {
            active,
            settings,
            reports,
            looks: counted,
            window: HWND::default(),
            titles: None,
            waits: 0,
            look_again: true,
            is_timing: false,
            closing: None,
            _changes: [
                Events::everywhere(own, EVENT_SYSTEM_FOREGROUND)?,
                Events::everywhere(own, EVENT_SYSTEM_MINIMIZESTART)?,
                Events::everywhere(own, EVENT_SYSTEM_MINIMIZEEND)?,
            ],
            _com: Com::new()?,
        };
        follower.look(own, true);
        Ok(follower)
    };
    let thread = MessageThread::start("active window", Kind::MessageOnly, setup, Follower::handle);
    Ok((Following { thread: thread?, looks }, windows))
}

/// Reports the active window as long as it exists.
pub struct Following {
    pub thread: MessageThread,
    looks: Arc<Looks>,
}

impl Following {
    /// Makes the thread look whether another window is active. What it finds is reported when
    /// the call returns, unless that takes longer than `most`.
    pub fn looker(&self, most: Duration) -> impl Fn() + Send + 'static + use<> {
        // Not an `HWND`, so that another thread can use it.
        let (window, looks) = (self.thread.window().0 as isize, self.looks.clone());
        move || {
            let number = looks.wanted.fetch_add(1, SeqCst) + 1;
            // Not sent: a thread that is busy would answer at once, and look later.
            // SAFETY: it only takes numbers, and fails if the window is gone.
            let result =
                unsafe { PostMessageW(Some(HWND(window as _)), LOOK, WPARAM(0), LPARAM(0)) };
            if let Err(error) = result {
                return debug!("cannot ask for the active window: {error}");
            }
            let done = looks.done.lock().unwrap_or_else(PoisonError::into_inner);
            let is_waiting = |done: &mut u64| *done < number;
            let waited = looks.news.wait_timeout_while(done, most, is_waiting);
            if waited.is_ok_and(|(_, result)| result.timed_out()) {
                debug!("no time to wait for the active window");
            }
        }
    }
}

/// How often somebody wanted the follower to look, and how many of these it has done.
#[derive(Default)]
struct Looks {
    wanted: AtomicU64,
    done: Mutex<u64>,
    news: Condvar,
}

struct Follower<Ask> {
    /// Says which window is active.
    active: Ask,
    settings: String,
    reports: watch::Sender<Active>,
    looks: Arc<Looks>,
    /// The active one.
    window: HWND,
    /// Its changes of title. Those of all windows would come too often.
    titles: Option<Events>,
    /// How often it was looked at because something was missing.
    waits: u32,
    /// Windows tells that a window will be minimised before it is.
    look_again: bool,
    /// Whether the timer runs.
    is_timing: bool,
    /// The end of a minimised settings window.
    closing: Option<Events>,
    _changes: [Events; 3],
    /// The last one, because it has to outlive what uses it.
    _com: Com,
}

impl<Ask: FnMut() -> HWND> Follower<Ask> {
    fn handle(&mut self, message: Message) -> Option<LRESULT> {
        match message.id {
            events::NEWS => {
                let is_more = events::seen();
                self.waits = 0;
                self.look_again |= is_more;
                self.look(message.window, is_more);
            }
            LOOK => {
                // First, so that the answer is not older than what it counts for.
                let wanted = self.looks.wanted.load(SeqCst);
                let window = (self.active)();
                if window != self.window {
                    // It can also be on its way, or there is none for a moment.
                    if !window.is_invalid() && !events::are_posted() {
                        debug!("Windows has not told that another window is active");
                    }
                    self.waits = 0;
                    self.look(message.window, true);
                }
                *self.looks.done.lock().unwrap_or_else(PoisonError::into_inner) = wanted;
                self.looks.news.notify_all();
            }
            WM_TIMER => {
                self.waits += 1;
                let look_again = std::mem::take(&mut self.look_again);
                self.look(message.window, look_again);
            }
            _ => return None,
        }
        Some(LRESULT(0))
    }

    /// `at_settings` says whether to look for the settings windows, too. That takes longer.
    fn look(&mut self, own: HWND, at_settings: bool) {
        let window = (self.active)();
        let mut new = self.reports.borrow().clone();
        // There is none for a moment while the user changes windows.
        let mut is_waiting = window.is_invalid();
        if !is_waiting {
            if window != self.window {
                self.window = window;
                self.titles = Events::of(own, EVENT_OBJECT_NAMECHANGE, window)
                    .inspect_err(|error| debug!("cannot follow the title of a window: {error}"))
                    .ok();
            }
            let seen = read(window);
            is_waiting = seen.is_waiting();
            new = new.after(describe(&seen, &self.settings));
        }
        if at_settings {
            let minimised = minimised_of(&self.settings);
            new.are_settings_hidden = minimised.is_some();
            // A window that opens later need not become the active one, so this counts at once.
            self.closing = minimised.and_then(|window| {
                Events::of(own, EVENT_OBJECT_DESTROY, window)
                    .inspect_err(|error| debug!("cannot follow the settings window: {error}"))
                    .ok()
            });
        }
        self.reports.send_if_modified(|current| {
            let changed = *current != new;
            *current = new;
            changed
        });
        // SAFETY: these only take numbers.
        unsafe {
            if (is_waiting || self.look_again) && self.waits < MOST_WAITS {
                // Another call would begin the time again, and there can always be more news.
                if !self.is_timing {
                    SetTimer(Some(own), TIMER, WAIT.as_millis() as u32, None);
                    self.is_timing = true;
                }
            } else {
                self.is_timing = false;
                // It fails if there is none.
                let _ = KillTimer(Some(own), TIMER);
            }
        }
    }
}

/// COM for the thread that makes it.
struct Com;

impl Com {
    fn new() -> io::Result<Self> {
        // SAFETY: the thread has handled no COM before, and `drop` ends it.
        unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) }.ok()?;
        Ok(Self)
    }
}

impl Drop for Com {
    fn drop(&mut self) {
        // SAFETY: it belongs to the call in `new`.
        unsafe { CoUninitialize() };
    }
}
