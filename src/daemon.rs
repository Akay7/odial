//! The loop that connects touches, time and windows to the dial, and the dial to its effects.

use std::future::Future;
use std::io;
use std::sync::Arc;

use tokio::sync::watch;
use tokio::time::{Instant, sleep_until};
use tracing::{debug, info, trace};

use crate::config::{Active, Config, Profile};
use crate::dial::{Dial, Effect};
use crate::setup::Setup;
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
    /// There is another configuration. The user may not be at the screen.
    fn use_config(&mut self, config: &Config);
    /// Called after `use_config` when the user is at the screen, unless they arrive just then.
    fn renew(&mut self) -> io::Result<()>;
    fn perform(&mut self, effect: Effect) -> io::Result<()>;
    /// Whether the settings window or another one is the active one now. Only called if the
    /// desktop tells it, and it has changed.
    fn use_front(&mut self, is_settings: bool);
    /// Whether the user has a settings window open. The dial then stays, used or not, unless the
    /// desktop tells that the window is hidden.
    fn is_settings_open(&mut self) -> bool;
}

/// Runs the dial while its user is at the screen. Touches belong to someone else when not.
///
/// The dial starts with the current one of `setups` and uses later ones from when they come.
/// Runs until `stop` is ready or something fails. Either way, the dial is switched off and the
/// pointer released before this returns.
pub async fn operate(
    mut setups: watch::Receiver<Arc<Setup>>,
    mut dial: Dial,
    touches: &mut impl Touches,
    mut windows: watch::Receiver<Active>,
    presence: &mut impl Presence,
    machine: &mut impl Machine,
    stop: impl Future<Output = ()>,
) -> io::Result<()> {
    tokio::pin!(stop);
    // Not marked as seen: the caller may have prepared the dial and the machine with an older one.
    let mut setup = setups.borrow().clone();
    let mut profile = Arc::new(setup.profile_for(&windows.borrow_and_update()).clone());
    machine.use_profile(&profile);
    let mut effects = dial.set_profile(profile.clone());
    let mut here = false;
    let mut check = true;
    let mut is_new = false;
    let mut find_profile = false;
    let mut front = None;
    let mut hidden = windows.borrow().are_settings_hidden;
    if *windows.borrow() != Active::default() {
        find_front(&mut front, &windows, machine);
    }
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
                    is_new = false;
                    info!("at the screen");
                    if let Err(error) = machine.arrive() {
                        break Err(error);
                    }
                }
                Ok(true) if std::mem::take(&mut is_new) => {
                    if let Err(error) = machine.renew() {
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
            () = timer => {
                let now = now();
                stay_with_settings(&mut dial, machine, hidden, now);
                effects = dial.tick(now);
            }
            touches = touches.next() => match touches {
                // They are still read, so that none are left for later.
                Ok(_) if !here => {}
                Ok(touches) => {
                    let now = now();
                    stay_with_settings(&mut dial, machine, hidden, now);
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
                find_front(&mut front, &windows, machine);
                let was_hidden = std::mem::replace(&mut hidden, windows.borrow().are_settings_hidden);
                if hidden && !was_hidden {
                    // Until now, the time could end at any moment.
                    dial.stay(now());
                }
                find_profile = true;
            }
            Ok(()) = setups.changed() => {
                setup = setups.borrow_and_update().clone();
                machine.use_config(&setup.config);
                effects = dial.configure(setup.config.settings.clone(), setup.layout);
                is_new = true;
                find_profile = true;
                check = true;
            }
        }
        if std::mem::take(&mut find_profile) {
            // Not marked as seen: there may be more news in it than the window.
            let functions = setup.profile_for(&windows.borrow());
            if *functions != *profile {
                profile = Arc::new(functions.clone());
                machine.use_profile(&profile);
                effects.extend(dial.set_profile(profile.clone()));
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

/// Not for every window or title, because each time the picture is sent again.
fn find_front(
    front: &mut Option<bool>,
    windows: &watch::Receiver<Active>,
    machine: &mut impl Machine,
) {
    let is_settings = windows.borrow().is_settings;
    if front.replace(is_settings) != Some(is_settings) {
        machine.use_front(is_settings);
    }
}

/// Lets the dial stay if it is only about to go because nobody uses it. Not with `hidden` settings.
fn stay_with_settings(
    dial: &mut Dial,
    machine: &mut impl Machine,
    hidden: bool,
    now: std::time::Instant,
) {
    if !hidden && dial.is_unused(now) && machine.is_settings_open() {
        dial.stay(now);
    }
}

/// Whether an effect only gives something back, and so must happen even if the user has left.
fn is_release(effect: &Effect) -> bool {
    matches!(effect, Effect::Switch(false) | Effect::HoldPointer(false))
}

fn now() -> std::time::Instant {
    Instant::now().into_std()
}
