//! Whether odial starts when its user signs in. The installer lets Windows start
//! `odial --autostart` for every account, and only an administrator can switch that off. So each
//! user can do it here, for their own account.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use anyhow::Context;
use tracing::info;
use windows::Win32::Foundation::{ERROR_FILE_NOT_FOUND, ERROR_PATH_NOT_FOUND};
use windows::Win32::System::Registry::{
    HKEY_LOCAL_MACHINE, REG_ROUTINE_FLAGS, RRF_RT_REG_BINARY, RRF_RT_REG_SZ, RegGetValueW,
};
use windows::core::{PCWSTR, w};

use super::{files, log, supervisor};

/// In the folder for state. It is empty, and there if the user does not want the start.
const FILE: &str = "autostart-off";
/// What the installer writes behind the path of odial.
const OPTION: &str = "--autostart";

const STARTS: &str = "odial starts when you sign in.";
const STAYS_AWAY: &str = "odial does not start any more when you sign in. \
    If it runs now, it goes on; `odial --stop` ends it.";

#[derive(Debug, Clone, Copy, clap::ValueEnum)]
pub enum Wish {
    On,
    Off,
}

/// Without a wish, this is the start at sign-in: the same as `--session`, unless the user does
/// not want it.
pub fn run(wish: Option<Wish>) -> ExitCode {
    // If nobody can say where the choice is, odial starts as for everybody.
    let Some(wish) = wish else {
        if Choice::own().is_ok_and(|choice| !choice.is_on()) {
            let _log = log::start(supervisor::NAME, false);
            info!("not started, because it is switched off; `odial --autostart on` undoes that");
            return ExitCode::SUCCESS;
        }
        return supervisor::session();
    };
    let on = matches!(wish, Wish::On);
    match Choice::own().and_then(|choice| choice.set(on)) {
        Ok(()) => {
            println!("{}", if on { STARTS } else { STAYS_AWAY });
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("odial: {error:#}");
            ExitCode::FAILURE
        }
    }
}

/// What a user has chosen for their own account.
pub struct Choice(PathBuf);

impl Choice {
    /// Of this user.
    pub fn own() -> anyhow::Result<Self> {
        Ok(Self::in_folder(&files::state()?))
    }

    /// Of the user with this folder for state. It may not exist yet.
    pub fn in_folder(folder: &Path) -> Self {
        Self(folder.join(FILE))
    }

    pub fn is_on(&self) -> bool {
        !self.0.exists()
    }

    pub fn set(&self, on: bool) -> anyhow::Result<()> {
        let result = if on {
            match fs::remove_file(&self.0) {
                Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
                result => result,
            }
        } else {
            let folder = self.0.parent().map_or(Ok(()), fs::create_dir_all);
            folder.and_then(|()| fs::write(&self.0, ""))
        };
        result.with_context(|| format!("cannot change {}", self.0.display()))
    }
}

/// What Windows has about the start of odial for all accounts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    /// What the installer lets Windows start.
    pub command: Option<String>,
    /// What an administrator has chosen among the startup apps, as Windows keeps it.
    pub approval: Option<Vec<u8>>,
}

impl Entry {
    /// Every user may read it.
    pub fn read() -> io::Result<Self> {
        let command = value(w!(r"SOFTWARE\Microsoft\Windows\CurrentVersion\Run"), RRF_RT_REG_SZ)?;
        let approval = value(
            w!(r"SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run"),
            RRF_RT_REG_BINARY,
        )?;
        let command = command.map(|bytes| {
            let units = bytes.as_chunks().0.iter().map(|unit| u16::from_le_bytes(*unit));
            String::from_utf16_lossy(&units.take_while(|unit| *unit != 0).collect::<Vec<_>>())
        });
        Ok(Self { command, approval })
    }

    /// Whether Windows starts odial at sign-in, and odial then follows the choice of the user.
    pub fn is_in_use(&self) -> bool {
        self.is_installed() && !self.is_off()
    }

    /// Whether it would, if an administrator had not switched that off for all accounts.
    pub fn is_switched_off(&self) -> bool {
        self.is_installed() && self.is_off()
    }

    fn is_installed(&self) -> bool {
        self.command.as_ref().is_some_and(|command| command.trim_end().ends_with(OPTION))
    }

    fn is_off(&self) -> bool {
        // Windows does not document it: an odd number stands for "off".
        let state = self.approval.as_ref().and_then(|approval| approval.first());
        state.is_some_and(|state| state % 2 == 1)
    }
}

/// The value of odial in this part of the settings for all accounts, if it is there.
fn value(part: PCWSTR, kind: REG_ROUTINE_FLAGS) -> io::Result<Option<Vec<u8>>> {
    // Longer than any path that odial is installed in.
    let mut bytes = vec![0; 2048];
    let mut length = bytes.len() as u32;
    let to = Some(bytes.as_mut_ptr().cast());
    // SAFETY: Windows gets the true length and changes it to that of the value.
    let result = unsafe {
        RegGetValueW(HKEY_LOCAL_MACHINE, part, w!("odial"), kind, None, to, Some(&mut length))
    };
    if result == ERROR_FILE_NOT_FOUND || result == ERROR_PATH_NOT_FOUND {
        return Ok(None);
    }
    result.ok()?;
    bytes.truncate(length as usize);
    Ok(Some(bytes))
}
