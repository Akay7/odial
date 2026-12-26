//! Makes a running odial use the saved configuration, or starts odial, also at sign-in.

use std::io;
use std::time::{Duration, Instant};

use odial::windows::autostart::{Choice, Entry};
use odial::windows::link::{Reached, reload};
use odial::windows::pipe::Names;
use odial::windows::supervisor::{beside, launch};
use tokio::time::sleep;

use super::link::runtime;

/// How long odial may take to start.
const PATIENCE: Duration = Duration::from_secs(5);
const RETRY_DELAY: Duration = Duration::from_millis(100);

/// Lets odial and its display read the file again, and starts what does not run. Afterwards both
/// run, so this never says that odial does not.
pub fn apply() -> Result<bool, String> {
    let names = Names::own().map_err(|error| error.to_string())?;
    apply_with(&names, || launch(&beside("odial")?), PATIENCE)
}

/// Whether odial starts when the user signs in. Nothing if Windows does not start it at all, as
/// without the installer: the choice of the user would change nothing then.
pub fn starts_at_sign_in() -> Option<bool> {
    let is_in_use = Entry::read().is_ok_and(|entry| entry.is_in_use());
    is_in_use.then(|| Choice::own().map_or(true, |choice| choice.is_on()))
}

/// Changes it for this account.
pub fn start_at_sign_in(on: bool) -> Result<(), String> {
    Choice::own().and_then(|choice| choice.set(on)).map_err(|error| format!("{error:#}"))
}

/// `start` starts odial and its display, or what is missing of them, and does not wait for it.
pub fn apply_with(
    names: &Names,
    start: impl FnOnce() -> io::Result<()>,
    patience: Duration,
) -> Result<bool, String> {
    let applying = async {
        let text = |error: io::Error| error.to_string();
        if let Reached { odial: true, display: true } = reload(names).await.map_err(text)? {
            return Ok(true);
        }
        start().map_err(|error| format!("cannot start odial: {error}"))?;
        let deadline = Instant::now() + patience;
        // What was started just now has read the file by itself, but this shows that it runs.
        while !reload(names).await.is_ok_and(|reached| reached.odial) {
            if Instant::now() >= deadline {
                return Err("odial does not start. The reason is in the log, in \
                            %LOCALAPPDATA%\\odial."
                    .into());
            }
            sleep(RETRY_DELAY).await;
        }
        Ok(true)
    };
    runtime().map_err(|error| error.to_string())?.block_on(applying)
}
