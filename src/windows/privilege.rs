//! On Linux, the installed program has rights that it has to give up. On Windows it has none:
//! every program of a user may read the touchpad. But a user can have too many.

use std::{io, ptr, slice};

use tracing::warn;
use windows::Win32::Foundation::{ERROR_BAD_LENGTH, HANDLE};
use windows::Win32::Security::{
    GetTokenInformation, TOKEN_ELEVATION_TYPE, TOKEN_QUERY, TokenElevationType,
    TokenElevationTypeFull, TokenElevationTypeLimited,
};
use windows::Win32::System::RemoteDesktop::{WTSEnumerateProcessesW, WTSFreeMemory};
use windows::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};
use windows::Win32::UI::WindowsAndMessaging::{GetShellWindow, GetWindowThreadProcessId};
use windows::core::Owned;

use super::pipe::{self, Names};

/// Calls `open`. The answer is always that there was no special right.
pub fn with_granted_group<T>(open: impl FnOnce() -> T) -> io::Result<(T, bool)> {
    Ok((open(), false))
}

/// How a program got its rights.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Elevation {
    /// The account only has one set of rights. It is an ordinary one, or Windows never asks here.
    None,
    /// Windows has asked for an administrator before it started the program.
    ByPrompt,
    /// It is an administrator, but the program does not have these rights.
    Reduced,
}

/// What decides whether a program may start odial.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rights {
    pub elevation: Elevation,
    /// The number of the session of Windows.
    pub session: u32,
    /// The desktop belongs to another user.
    pub is_someone_else: bool,
    /// Its pipes have names of their own, so it is not the odial of a user.
    pub is_test: bool,
}

impl Rights {
    /// Those of this program.
    pub fn own() -> io::Result<Self> {
        let names = Names::own()?;
        // Whoever cannot be told from the user is not kept from their dial.
        let desktop = desktop_user().unwrap_or_else(|error| {
            warn!("Windows does not say whose desktop this is: {error}");
            None
        });
        Ok(Self {
            elevation: elevation()?,
            session: names.session,
            is_someone_else: desktop.is_some_and(|user| user != names.user),
            is_test: pipe::has_own_prefix(),
        })
    }

    /// Why odial must not run with them. Whatever the dial starts would have them too.
    pub fn refusal(&self) -> Option<&'static str> {
        if self.is_test {
            None
        } else if self.session == 0 {
            Some("odial only runs for a user who is signed in, not among the services of Windows")
        } else if self.elevation == Elevation::ByPrompt {
            Some(
                "odial does not run with the rights of an administrator, because every program \
                 that the dial starts would have them. Start it as an ordinary user",
            )
        } else if self.is_someone_else {
            // The built-in administrator cannot be told from an ordinary user in another way.
            Some(
                "odial only runs for the user who is signed in at this desktop, not for another \
                 account that has started it there",
            )
        } else {
            None
        }
    }
}

/// How often Windows is asked for the programs at most.
pub const TRIES: usize = 5;

/// Asks again if Windows cannot list the programs now. That happens while many of them start, as
/// after signing in, and is over with the next call.
pub fn unless_busy<T>(mut ask: impl FnMut() -> io::Result<T>) -> io::Result<T> {
    let busy = Some(ERROR_BAD_LENGTH.0 as i32);
    for _ in 1..TRIES {
        match ask() {
            Err(error) if error.raw_os_error() == busy => {}
            answer => return answer,
        }
    }
    ask()
}

/// The user of the program that has made the desktop, normally Explorer. Nothing if there is none,
/// or if Windows does not tell: an ordinary user only gets to know this about themselves.
pub fn desktop_user() -> io::Result<Option<String>> {
    let mut shell = 0;
    let mut list = ptr::null_mut();
    let mut count = 0;
    // SAFETY: the variables live long enough. The list is only used before it is freed, and has as
    // many entries as Windows says.
    unsafe {
        GetWindowThreadProcessId(GetShellWindow(), Some(&mut shell));
        if shell == 0 {
            return Ok(None);
        }
        // Not by opening the program, which an administrator may not do with those of others.
        unless_busy(|| Ok(WTSEnumerateProcessesW(None, 0, 1, &mut list, &mut count)?))?;
        let programs = slice::from_raw_parts(list, count as usize);
        let user = programs.iter().find(|program| program.ProcessId == shell);
        let user = user.map(|program| program.pUserSid).filter(|user| !user.0.is_null());
        let user = user.map(pipe::to_text).transpose();
        WTSFreeMemory(list.cast());
        user
    }
}

fn elevation() -> io::Result<Elevation> {
    let mut token = HANDLE::default();
    let mut kind = TOKEN_ELEVATION_TYPE::default();
    // SAFETY: `token` and `kind` live long enough, Windows gets the true length, and the handle
    // is only closed by its owner.
    unsafe {
        OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token)?;
        let token = Owned::new(token);
        let (to, length) = ((&raw mut kind).cast(), size_of_val(&kind) as u32);
        GetTokenInformation(*token, TokenElevationType, Some(to), length, &mut 0)?;
    }
    Ok(match kind {
        kind if kind == TokenElevationTypeFull => Elevation::ByPrompt,
        kind if kind == TokenElevationTypeLimited => Elevation::Reduced,
        _ => Elevation::None,
    })
}
