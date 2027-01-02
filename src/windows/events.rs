//! News about windows and desktops. Windows tells them to a function, which only posts `NEWS`
//! to the window of its thread: finding out more can let other news through, and the function
//! would then be called while it still runs.

use std::cell::{Cell, RefCell};
use std::io;

use tracing::debug;
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::UI::Accessibility::{HWINEVENTHOOK, SetWinEventHook, UnhookWinEvent};
use windows::Win32::UI::WindowsAndMessaging::{
    CHILDID_SELF, EVENT_OBJECT_NAMECHANGE, GetWindowThreadProcessId, OBJID_WINDOW, PostMessageW,
    WINEVENT_OUTOFCONTEXT, WM_APP,
};

/// Own message: something has happened. Call `seen` before finding out what.
pub const NEWS: u32 = WM_APP + 0x100;

thread_local! {
    /// The events that this thread follows.
    static FOLLOWED: RefCell<Vec<Followed>> = const { RefCell::new(Vec::new()) };
    /// Whether `NEWS` is on its way. One is enough, however much happens.
    static IS_POSTED: Cell<bool> = const { Cell::new(false) };
    /// Whether there was more than new titles, which some programs have many times per second.
    static IS_MORE: Cell<bool> = const { Cell::new(false) };
}

struct Followed {
    hook: HWINEVENTHOOK,
    /// Gets the news.
    own: HWND,
    /// The only window that counts, if any.
    window: Option<HWND>,
}

/// Follows a kind of event while it exists. It belongs to the thread that made it, which has to
/// handle messages.
pub struct Events(HWINEVENTHOOK);

impl Events {
    /// Posts `NEWS` to `own` for each `event` anywhere.
    pub fn everywhere(own: HWND, event: u32) -> io::Result<Self> {
        Self::follow(own, event, None)
    }

    /// The same, but only for one window. Nothing happens in others, not even in this program.
    pub fn of(own: HWND, event: u32, window: HWND) -> io::Result<Self> {
        Self::follow(own, event, Some(window))
    }

    fn follow(own: HWND, event: u32, window: Option<HWND>) -> io::Result<Self> {
        let (mut process, mut thread) = (0, 0);
        if let Some(window) = window {
            // SAFETY: only the number of the process is written.
            thread = unsafe { GetWindowThreadProcessId(window, Some(&mut process)) };
            if thread == 0 {
                // It is gone. Without a thread, the events of all programs would come.
                return Err(io::Error::last_os_error());
            }
        }
        // SAFETY: `on_event` has the signature that Windows expects, and lives for ever.
        let hook = unsafe {
            let how = WINEVENT_OUTOFCONTEXT;
            SetWinEventHook(event, event, None, Some(on_event), process, thread, how)
        };
        if hook.is_invalid() {
            return Err(io::Error::other("Windows does not tell about its windows"));
        }
        FOLLOWED.with_borrow_mut(|followed| followed.push(Followed { hook, own, window }));
        Ok(Self(hook))
    }
}

impl Drop for Events {
    fn drop(&mut self) {
        FOLLOWED.with_borrow_mut(|followed| followed.retain(|one| one.hook != self.0));
        // SAFETY: this thread has made it, and it cannot leave the thread.
        if !unsafe { UnhookWinEvent(self.0) }.as_bool() {
            debug!("cannot stop following events");
        }
    }
}

/// From now on, there can be another `NEWS`. Says whether anything else than a title has changed
/// since the last time.
pub fn seen() -> bool {
    IS_POSTED.set(false);
    IS_MORE.replace(false)
}

/// Whether `NEWS` is on its way.
pub fn are_posted() -> bool {
    IS_POSTED.get()
}

/// Windows only calls this while the thread waits for messages.
extern "system" fn on_event(
    hook: HWINEVENTHOOK,
    event: u32,
    window: HWND,
    object: i32,
    child: i32,
    _thread: u32,
    _time: u32,
) {
    let own = FOLLOWED.with_borrow(|followed| {
        let one = followed.iter().find(|one| one.hook == hook)?;
        let is_window = object == OBJID_WINDOW.0 && child == CHILDID_SELF as i32;
        let counts = one.window.is_none_or(|followed| followed == window && is_window);
        counts.then_some(one.own)
    });
    let Some(own) = own else { return };
    if event != EVENT_OBJECT_NAMECHANGE {
        IS_MORE.set(true);
    }
    if !IS_POSTED.get() {
        // SAFETY: it only takes numbers, and fails if the window is gone.
        match unsafe { PostMessageW(Some(own), NEWS, WPARAM(0), LPARAM(0)) } {
            Ok(()) => IS_POSTED.set(true),
            Err(error) => debug!("cannot tell about news: {error}"),
        }
    }
}
