//! The loop that connects touches, time and windows to the dial, and the dial to its effects.

use std::future::Future;
use std::io;
use std::sync::Arc;

use tokio::sync::watch;
use tokio::time::{Instant, sleep_until};
use tracing::{debug, trace};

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

/// What carries out the dial's effects.
pub trait Machine {
    /// Called before any effect that refers to the profile.
    fn use_profile(&mut self, profile: &Arc<Profile>);
    fn perform(&mut self, effect: Effect) -> io::Result<()>;
}

/// Runs the dial until `stop` is ready or a device fails. Either way, the dial is switched
/// off and the pointer released before this returns.
pub async fn operate(
    config: &Config,
    mut dial: Dial,
    touches: &mut impl Touches,
    mut windows: watch::Receiver<Window>,
    machine: &mut impl Machine,
    stop: impl Future<Output = ()>,
) -> io::Result<()> {
    tokio::pin!(stop);
    let mut profile = Arc::new(config.profile_for(&windows.borrow_and_update()).clone());
    machine.use_profile(&profile);
    let mut effects = dial.set_profile(profile.clone());
    let result = loop {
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
                Ok(touches) => {
                    let now = now();
                    touches.iter().for_each(|touch| trace!("{touch:?}"));
                    effects.extend(touches.into_iter().flat_map(|touch| dial.touch(touch, now)));
                }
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
    for effect in dial.shut_down() {
        // Keep going, so that one broken device does not keep the others from being released.
        let _ = machine.perform(effect);
    }
    result
}

fn now() -> std::time::Instant {
    Instant::now().into_std()
}
