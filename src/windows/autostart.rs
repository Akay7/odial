//! Whether odial starts when its user signs in. Windows starts `odial --autostart` for every
//! account, and only lets an administrator switch that off, so each user can do it here.

use std::fs;
use std::io;
use std::path::PathBuf;
use std::process::ExitCode;

use anyhow::Context;
use tracing::info;

use super::{files, log, supervisor};

/// In the folder for state. It is empty, and there if the user does not want the start.
const FILE: &str = "autostart-off";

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
    let Some(wish) = wish else {
        // If nobody can say, it starts as for everybody.
        if !file().is_ok_and(|file| file.exists()) {
            return supervisor::session();
        }
        let _log = log::start(supervisor::NAME, false);
        info!("not started, because of `odial --autostart off`; `odial --autostart on` undoes it");
        return ExitCode::SUCCESS;
    };
    match remember(wish) {
        Ok(()) => {
            println!(
                "{}",
                match wish {
                    Wish::On => STARTS,
                    Wish::Off => STAYS_AWAY,
                }
            );
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("odial: {error:#}");
            ExitCode::FAILURE
        }
    }
}

fn file() -> anyhow::Result<PathBuf> {
    Ok(files::state()?.join(FILE))
}

fn remember(wish: Wish) -> anyhow::Result<()> {
    let file = file()?;
    let result = match wish {
        Wish::Off => fs::create_dir_all(files::state()?).and_then(|()| fs::write(&file, "")),
        Wish::On => match fs::remove_file(&file) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
            result => result,
        },
    };
    result.with_context(|| format!("cannot change {}", file.display()))
}
