//! Whether odial may act: its user is at the screen, and the dial of ASUS does not run.

use std::io;
use std::sync::Arc;
use std::time::Duration;

use tokio::sync::Notify;
use tokio::time::{Instant, Interval, MissedTickBehavior, interval_at};

use super::asus::{self, ServiceState};
use super::session::Computer;
use crate::daemon::{Presence, Standing};

/// How often to ask without news.
const PERIOD: Duration = Duration::from_secs(2);

/// How Windows says that no session is at the screen, because it is just changing it.
pub const NOBODY: u32 = u32::MAX;

/// What decides about the user.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Facts {
    /// The session of odial, and the one at the computer's own screen.
    pub session: u32,
    pub at_the_screen: u32,
    /// False also if Windows does not know.
    pub is_unlocked: bool,
    /// The desktop of odial, and the one that gets the input, unless Windows refuses to tell.
    pub desktop: String,
    pub input_desktop: Option<String>,
    /// The path of the program whose window is in front, if there is one and it can be asked.
    pub front: Option<String>,
}

/// Why the user is not at the screen, if so. It becomes the start of a sentence in the log.
pub fn why_away(facts: &Facts) -> Option<&'static str> {
    let is_own = |input: &String| input.eq_ignore_ascii_case(&facts.desktop);
    if facts.at_the_screen == NOBODY {
        Some("nobody is at the screen")
    } else if facts.at_the_screen != facts.session {
        // Another user, or this one from another computer.
        Some("another session is at the computer's screen")
    } else if !facts.is_unlocked {
        Some("the screen is locked")
    } else if facts.front.as_deref().is_some_and(is_lock_picture) {
        Some("Windows shows the lock picture")
    } else if !facts.input_desktop.as_ref().is_some_and(is_own) {
        // It asks for an administrator, for example.
        Some("Windows covers the desktop")
    } else {
        None
    }
}

/// Whether this program shows the picture before signing in. After sleeping, it can be on the screen
/// although Windows says that this is not locked. The program itself runs all the time.
fn is_lock_picture(path: &str) -> bool {
    let mut parts = path.rsplit('\\');
    parts.next().is_some_and(|file| file.eq_ignore_ascii_case("LockApp.exe"))
        && parts
            .next()
            .is_some_and(|folder| folder.to_ascii_lowercase().starts_with("microsoft.lockapp_"))
}

/// Whom to ask.
pub trait Station {
    fn dial_of_asus(&mut self) -> io::Result<ServiceState>;
    fn facts(&mut self) -> io::Result<Facts>;
}

/// Whether odial may act now.
pub fn standing(station: &mut impl Station) -> Standing {
    if let Some(reason) = asus::why_in_the_way(station.dial_of_asus()) {
        return Standing::Away(reason);
    }
    match station.facts() {
        Ok(facts) => match why_away(&facts) {
            Some(reason) => Standing::Away(reason.into()),
            None => Standing::Here,
        },
        // It is asked again soon.
        Err(error) => Standing::Away(format!("cannot tell who is at the screen ({error})")),
    }
}

/// Asks a station again when there is news, and now and then: nobody tells about the service of
/// ASUS, and Windows can tell about a session before it answers differently.
pub struct Watcher<S> {
    station: S,
    news: Arc<Notify>,
    /// Goes on while `changed` is dropped and called again, which every touch does.
    again: Interval,
}

impl<S: Station> Watcher<S> {
    /// Must be called within a Tokio runtime.
    pub fn new(station: S, news: Arc<Notify>) -> Self {
        let mut again = interval_at(Instant::now() + PERIOD, PERIOD);
        // Not several times in a row after the computer has slept.
        again.set_missed_tick_behavior(MissedTickBehavior::Delay);
        Self { station, news, again }
    }
}

impl<S: Station> Presence for Watcher<S> {
    async fn changed(&mut self) -> io::Result<()> {
        tokio::select! {
            () = self.news.notified() => {}
            _ = self.again.tick() => {}
        }
        Ok(())
    }

    async fn check(&mut self) -> io::Result<Standing> {
        Ok(standing(&mut self.station))
    }
}

/// Whether the user of this program may use the dial now.
pub async fn connect() -> anyhow::Result<Watcher<Computer>> {
    let news = Arc::new(Notify::new());
    let computer = Computer::new(news.clone())?;
    Ok(Watcher::new(computer, news))
}
