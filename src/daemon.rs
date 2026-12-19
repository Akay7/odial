//! The loop that connects touches, time and windows to the dial, and the dial to its effects.

use std::future::Future;
use std::io;
use std::sync::Arc;

use tokio::sync::watch;
use tokio::time::{Instant, sleep_until};
use tracing::{debug, info, trace};

use crate::config::{Config, Profile, Window};
use crate::dial::{Dial, Effect};
use crate::touch::Touch;
use crate::touchpad::TouchReader;

/// Where touches come from.
pub trait Touches {
    /// Must be safe to cancel.
    fn next(&mut self) -> impl Future<Output = io::Result<Vec<Touch>>>;
}

impl Touches for TouchReader {
    async fn next(&mut self) -> io::Result<Vec<Touch>> {
        self.next().await
    }
}

/// Knows whether odial's user is at the screen.
pub trait Presence {
    /// Waits until that may have changed. Must be safe to cancel.
    fn changed(&mut self) -> impl Future<Output = io::Result<()>>;
    /// Finds out how it is now.
    fn check(&mut self) -> impl Future<Output = io::Result<bool>>;
}

/// What carries out the dial's effects.
pub trait Machine {
    /// Called before any effect that refers to the profile.
    fn use_profile(&mut self, profile: &Arc<Profile>);
    /// The user has come to the screen. Nothing is performed before the first time.
    fn arrive(&mut self) -> io::Result<()>;
    fn perform(&mut self, effect: Effect) -> io::Result<()>;
}

/// Runs the dial while its user is at the screen. Touches belong to someone else when not.
///
/// Runs until `stop` is ready or something fails. Either way, the dial is switched off and the
/// pointer released before this returns.
pub async fn operate(
    config: &Config,
    mut dial: Dial,
    touches: &mut impl Touches,
    mut windows: watch::Receiver<Window>,
    presence: &mut impl Presence,
    machine: &mut impl Machine,
    stop: impl Future<Output = ()>,
) -> io::Result<()> {
    tokio::pin!(stop);
    let mut profile = Arc::new(config.profile_for(&windows.borrow_and_update()).clone());
    machine.use_profile(&profile);
    let mut effects = dial.set_profile(profile.clone());
    let mut here = false;
    let mut check = true;
    let result = loop {
        // Ask before doing anything. The news that the user left can be late, above all when
        // odial was stopped for a while, which any user can do to their own programs.
        if std::mem::take(&mut check) || !effects.is_empty() {
            let answer = tokio::select! {
                () = &mut stop => break Ok(()),
                answer = presence.check() => answer,
            };
            match answer {
                Ok(true) if !here => {
                    here = true;
                    info!("at the screen");
                    if let Err(error) = machine.arrive() {
                        break Err(error);
                    }
                }
                Ok(false) if here => {
                    here = false;
                    info!("someone else is at the screen, so the dial pauses");
                    effects.retain(is_release);
                    effects.extend(dial.shut_down());
                }
                Ok(_) => {}
                Err(error) => break Err(error),
            }
        }
        // Carry out all of them, so that a failure does not leave the pointer held.
        let results = effects.drain(..).map(|effect| {
            debug!("{effect:?}");
            machine.perform(effect)
        });
        if let Err(error) = results.fold(Ok(()), io::Result::and) {
            break Err(error);
        }
        let deadline = dial.deadline();
        let timer = async {
            match deadline {
                Some(deadline) => sleep_until(deadline.into()).await,
                None => std::future::pending().await,
            }
        };
        tokio::select! {
            () = &mut stop => break Ok(()),
            () = timer => effects = dial.tick(now()),
            touches = touches.next() => match touches {
                // They are still read, so that none are left for later.
                Ok(_) if !here => {}
                Ok(touches) => {
                    let now = now();
                    touches.iter().for_each(|touch| trace!("{touch:?}"));
                    effects.extend(touches.into_iter().flat_map(|touch| dial.touch(touch, now)));
                }
                Err(error) => break Err(error),
            },
            changed = presence.changed() => match changed {
                Ok(()) => check = true,
                Err(error) => break Err(error),
            },
            Ok(()) = windows.changed() => {
                let functions = config.profile_for(&windows.borrow_and_update()).clone();
                if functions != *profile {
                    profile = Arc::new(functions);
                    machine.use_profile(&profile);
                    effects = dial.set_profile(profile.clone());
                }
            }
        }
    };
    effects.retain(is_release);
    for effect in effects.into_iter().chain(dial.shut_down()) {
        // Keep going, so that one broken device does not keep the others from being released.
        let _ = machine.perform(effect);
    }
    result
}

/// Whether an effect only gives something back, and so must happen even if the user has left.
fn is_release(effect: &Effect) -> bool {
    matches!(effect, Effect::Switch(false) | Effect::HoldPointer(false))
}

fn now() -> std::time::Instant {
    Instant::now().into_std()
}
