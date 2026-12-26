//! On Linux, the installed program has rights that it has to give up. On Windows it has none:
//! every program of a user may read the touchpad. But a user can have too many.

use std::io;

use windows::Win32::Foundation::HANDLE;
use windows::Win32::Security::{
    GetTokenInformation, TOKEN_ELEVATION_TYPE, TOKEN_QUERY, TokenElevationType,
    TokenElevationTypeFull, TokenElevationTypeLimited,
};
use windows::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};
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
    /// Its pipes have names of their own, so it is not the odial of a user.
    pub is_test: bool,
}

impl Rights {
    /// Those of this program.
    pub fn own() -> io::Result<Self> {
        let session = Names::own()?.session;
        Ok(Self { elevation: elevation()?, session, is_test: pipe::has_own_prefix() })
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
        } else {
            None
        }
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
