//! What Windows says about the session of odial and the computer's screen.

use std::io;
use std::sync::Arc;

use tokio::sync::Notify;
use tracing::warn;
use windows::Win32::Foundation::{HANDLE, HWND};
use windows::Win32::System::RemoteDesktop::{
    NOTIFY_FOR_THIS_SESSION, ProcessIdToSessionId, WTS_SESSIONSTATE_UNLOCK, WTSFreeMemory,
    WTSGetActiveConsoleSessionId, WTSINFOEXW, WTSQuerySessionInformationW,
    WTSRegisterSessionNotification, WTSSessionInfoEx, WTSUnRegisterSessionNotification,
};
use windows::Win32::System::StationsAndDesktops::{
    DESKTOP_CONTROL_FLAGS, DESKTOP_READOBJECTS, GetThreadDesktop, GetUserObjectInformationW, HDESK,
    OpenInputDesktop, UOI_NAME,
};
use windows::Win32::System::Threading::{GetCurrentProcessId, GetCurrentThreadId};
use windows::Win32::UI::WindowsAndMessaging::{
    EVENT_SYSTEM_DESKTOPSWITCH, EVENT_SYSTEM_FOREGROUND, GetForegroundWindow, WM_WTSSESSION_CHANGE,
};
use windows::core::{Owned, PWSTR};

use super::asus::{self, ServiceState};
use super::events::{self, Events};
use super::messages::{Kind, MessageThread};
use super::presence::{Facts, Station};
use super::window;

/// Names of desktops are much shorter.
const LONGEST_NAME: usize = 256;

/// This computer.
pub struct Computer {
    session: u32,
    _news: Option<MessageThread>,
}

impl Computer {
    /// Tells `news` when the session, the desktop at the screen or the window in front changes.
    pub fn new(news: Arc<Notify>) -> io::Result<Self> {
        let mut session = 0;
        // SAFETY: only the number is written.
        unsafe { ProcessIdToSessionId(GetCurrentProcessId(), &mut session) }?;
        let news = follow(news)
            .inspect_err(|error| {
                warn!(
                    "odial learns late who is at the screen and which window is in front: {error}"
                )
            })
            .ok();
        Ok(Self { session, _news: news })
    }
}

impl Station for Computer {
    fn dial_of_asus(&mut self) -> io::Result<ServiceState> {
        asus::service(asus::SERVICE)
    }

    fn facts(&mut self) -> io::Result<Facts> {
        // SAFETY: always allowed, and there is nothing to close.
        let (at_the_screen, own) =
            unsafe { (WTSGetActiveConsoleSessionId(), GetThreadDesktop(GetCurrentThreadId())?) };
        // SAFETY: the handle is new, and only closed by its owner.
        let input = unsafe {
            OpenInputDesktop(DESKTOP_CONTROL_FLAGS(0), false, DESKTOP_READOBJECTS)
                .map(|desktop| Owned::new(desktop))
        };
        Ok(Facts {
            session: self.session,
            at_the_screen,
            is_unlocked: is_unlocked(self.session)?,
            desktop: name_of(own)?,
            // Refused while Windows covers the desktop with one of its own.
            input_desktop: input.ok().and_then(|desktop| name_of(*desktop).ok()),
            front: path_in_front(),
        })
    }
}

fn path_in_front() -> Option<String> {
    // SAFETY: always allowed.
    let window = unsafe { GetForegroundWindow() };
    if window.is_invalid() {
        return None;
    }
    window::path_of(*window::program_of(window)?)
}

fn is_unlocked(session: u32) -> io::Result<bool> {
    let (mut buffer, mut length) = (PWSTR::null(), 0);
    // SAFETY: Windows makes the buffer, and says how long it is.
    unsafe {
        WTSQuerySessionInformationW(None, session, WTSSessionInfoEx, &mut buffer, &mut length)?;
        let state = (length as usize >= size_of::<WTSINFOEXW>())
            .then(|| buffer.0.cast::<WTSINFOEXW>().read_unaligned());
        WTSFreeMemory(buffer.0.cast());
        match state {
            Some(state) if state.Level == 1 => {
                let flags = state.Data.WTSInfoExLevel1.SessionFlags;
                Ok(flags == WTS_SESSIONSTATE_UNLOCK as i32)
            }
            _ => Err(io::Error::other("Windows describes the session in another way")),
        }
    }
}

fn name_of(desktop: HDESK) -> io::Result<String> {
    let mut name = [0_u16; LONGEST_NAME];
    // SAFETY: the buffer has the length that is given, in bytes.
    unsafe {
        let to = Some(name.as_mut_ptr().cast());
        let length = size_of_val(&name) as u32;
        GetUserObjectInformationW(HANDLE(desktop.0), UOI_NAME, to, length, None)
    }?;
    let end = name.iter().position(|&letter| letter == 0).unwrap_or(name.len());
    Ok(String::from_utf16_lossy(&name[..end]))
}

/// Tells `news` until the thread is dropped. What comes with the messages does not matter,
/// because odial asks again.
pub fn follow(news: Arc<Notify>) -> io::Result<MessageThread> {
    let setup = |window| {
        let desktops = Events::everywhere(window, EVENT_SYSTEM_DESKTOPSWITCH)
            .inspect_err(|error| warn!("no news about a covered desktop: {error}"));
        let front = Events::everywhere(window, EVENT_SYSTEM_FOREGROUND)
            .inspect_err(|error| warn!("no news about the lock picture: {error}"));
        let session = SessionNews::new(window)
            .inspect_err(|error| warn!("no news about the session: {error}"));
        Ok((desktops.ok(), front.ok(), session.ok()))
    };
    MessageThread::start("session", Kind::MessageOnly, setup, move |_, message| {
        match message.id {
            events::NEWS => {
                events::seen();
            }
            WM_WTSSESSION_CHANGE => {}
            _ => return None,
        }
        news.notify_one();
        None
    })
}

/// Windows tells a window about its session while this exists.
struct SessionNews(HWND);

impl SessionNews {
    fn new(window: HWND) -> io::Result<Self> {
        // SAFETY: the window belongs to this thread.
        unsafe { WTSRegisterSessionNotification(window, NOTIFY_FOR_THIS_SESSION) }?;
        Ok(Self(window))
    }
}

impl Drop for SessionNews {
    fn drop(&mut self) {
        // SAFETY: the window still exists, as `MessageThread` says.
        let _ = unsafe { WTSUnRegisterSessionNotification(self.0) };
    }
}
