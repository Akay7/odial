//! The loop that connects touches, time and windows to the dial, and the dial to its effects.

use std::future::Future;
use std::io;
use std::path::PathBuf;
use std::sync::Arc;

use tokio::sync::watch;
use tokio::time::{Instant, sleep_until};
use tracing::{debug, info, trace};

use crate::config::{Active, Config, Modifier, Profile};
use crate::dial::{Dial, Effect, Grip};
use crate::setup::Setup;
use crate::touch::Touch;

/// What only the user can fix, so trying again does not help.
#[derive(Debug, thiserror::Error)]
pub enum UserError {
    /// With everything that it says itself.
    #[error("{0:#}")]
    Configuration(anyhow::Error),
    #[error(
        "may not open {}. An administrator has to set odial up once for this computer, see \
         \"Install\" in its README. Then start the installed program, not a copy of it", .0.display()
    )]
    NoAccess(PathBuf),
    #[error("odial is already running")]
    AlreadyRunning,
    #[error("odial is already running, or another account has taken its name")]
    NameTaken,
}

/// What others can ask of a running odial.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Control {
    /// Read the configuration again.
    Reload,
    /// Switch the dial off and end.
    Stop,
}

/// Where touches come from.
pub trait Touches {
    /// Must be safe to cancel.
    fn next(&mut self) -> impl Future<Output = io::Result<Vec<Touch>>>;
}

/// Knows whether the user holds Shift, Ctrl or Alt, and nothing else about the keyboard.
pub trait HeldKeys {
    /// Whether the configuration has functions for keys. Called at the start and for each new one.
    /// As long as there are none, nobody asks for keys, and the desktop need not be asked either.
    fn need(&mut self, needed: bool);
    /// Whether the desktop tells keys at all, as far as that is known by now.
    fn are_told(&self) -> bool;
    /// The key that is held now, if it is only one.
    fn held(&mut self) -> Option<Modifier>;
    /// Waits until that may have changed since `held` was called. Must be safe to cancel.
    fn changed(&mut self) -> impl Future<Output = ()>;
}

/// Whether odial may act now.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Standing {
    /// Its user is at the screen, and nothing else is in the way.
    Here,
    /// Not now, and why. It becomes the start of a sentence in the log.
    Away(String),
}

/// Knows whether odial may act: above all, whether its user is at the screen.
pub trait Presence {
    /// Waits until that may have changed. Must be safe to cancel.
    fn changed(&mut self) -> impl Future<Output = io::Result<()>>;
    /// Finds out how it is now.
    fn check(&mut self) -> impl Future<Output = io::Result<Standing>>;
}

/// What carries out the dial's effects.
pub trait Machine {
    /// Called before any effect that refers to the profile.
    fn use_profile(&mut self, profile: &Arc<Profile>);
    /// The user has come to the screen. Nothing is performed before the first time.
    fn arrive(&mut self) -> io::Result<()>;
    /// The user has left the screen. Everything is released by now.
    fn leave(&mut self) -> io::Result<()>;
    /// There is another configuration. The user may not be at the screen.
    fn use_config(&mut self, config: &Config);
    /// Called after `use_config` when the user is at the screen, unless they arrive just then.
    fn renew(&mut self) -> io::Result<()>;
    fn perform(&mut self, effect: Effect) -> io::Result<()>;
    /// Whether the settings window or another one is the active one now. Only called if the
    /// desktop tells it, and it has changed.
    fn use_front(&mut self, is_settings: bool);
    /// Whether the desktop tells which keys are held. It does not until the first call, and each
    /// change comes before the next effects.
    fn use_keys(&mut self, are_told: bool);
    /// Whether the user has a settings window open. The dial then stays, used or not, unless the
    /// desktop tells that the window is hidden.
    fn is_settings_open(&mut self) -> bool;
}

/// What the dial goes by, besides touches. It starts with what is there, and uses later ones
/// from when they come.
pub struct Inputs {
    pub setups: watch::Receiver<Arc<Setup>>,
    pub windows: watch::Receiver<Active>,
    /// See `Dial::follow`.
    pub switch: watch::Receiver<Option<bool>>,
}

/// Runs the dial while its user is at the screen. Touches belong to someone else when not.
///
/// Runs until `stop` is ready or something fails. Either way, the dial is switched off and the
/// pointer released before this returns.
pub async fn operate(
    inputs: Inputs,
    mut dial: Dial,
    touches: &mut impl Touches,
    keys: &mut impl HeldKeys,
    presence: &mut impl Presence,
    machine: &mut impl Machine,
    stop: impl Future<Output = ()>,
) -> io::Result<()> {
    let Inputs { mut setups, mut windows, mut switch } = inputs;
    tokio::pin!(stop);
    // Not marked as seen: the caller may have prepared the dial and the machine with an older one.
    let mut setup = setups.borrow().clone();
    let mut active = windows.borrow_and_update().clone();
    let mut profile = Arc::new(setup.profile_for(&active).clone());
    machine.use_profile(&profile);
    let mut effects = dial.set_profile(profile.clone());
    keys.need(setup.config.uses_keys());
    let mut here = false;
    let mut is_leaving = false;
    // Why not, if that is known already.
    let mut reason = None;
    let mut check = true;
    let mut is_new = false;
    let mut find_profile = false;
    let mut front = None;
    let mut are_keys_told = false;
    if active != Active::default() {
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
                Ok(Standing::Here) if !here => {
                    here = true;
                    reason = None;
                    is_new = false;
                    info!("at the screen");
                    if let Err(error) = machine.arrive() {
                        break Err(error);
                    }
                    effects.extend(dial.follow(*switch.borrow_and_update()));
                }
                Ok(Standing::Here) if std::mem::take(&mut is_new) => {
                    if let Err(error) = machine.renew() {
                        break Err(error);
                    }
                }
                Ok(Standing::Here) => {}
                Ok(Standing::Away(why)) => {
                    if reason.as_ref() != Some(&why) {
                        info!("{why}, so the dial pauses");
                        reason = Some(why);
                    }
                    effects.retain(is_release);
                    if std::mem::take(&mut here) {
                        is_leaving = true;
                        effects.extend(dial.shut_down());
                    }
                }
                Err(error) => break Err(error),
            }
        }
        // First, so that the menu after a swipe is right. News alone changes nothing on the screen.
        if !effects.is_empty() && keys.are_told() != are_keys_told {
            are_keys_told = !are_keys_told;
            machine.use_keys(are_keys_told);
        }
        // Carry out all of them, so that a failure does not leave the pointer held.
        let results = effects.drain(..).map(|effect| {
            match effect {
                // It is where the finger is, and that is only for the level of touches.
                Effect::Wheel(Grip::Point(_)) => trace!("{effect:?}"),
                _ => debug!("{effect:?}"),
            }
            machine.perform(effect)
        });
        if let Err(error) = results.fold(Ok(()), io::Result::and) {
            break Err(error);
        }
        if std::mem::take(&mut is_leaving)
            && let Err(error) = machine.leave()
        {
            break Err(error);
        }
        let deadline = dial.deadline();
        let timer = async {
            match deadline {
                Some(deadline) => sleep_until(deadline.into()).await,
                None => std::future::pending().await,
            }
        };
        let mut new_touches = Vec::new();
        let mut find_window = false;
        tokio::select! {
            () = &mut stop => break Ok(()),
            () = timer => {
                let now = now();
                stay_with_settings(&mut dial, machine, active.are_settings_hidden, now);
                effects = dial.tick(now);
            }
            touches = touches.next() => match touches {
                // They are still read, so that none are left for later.
                Ok(_) if !here => {}
                Ok(touches) => {
                    // They are for the window that was active before them, also if that is news.
                    find_window = windows.has_changed().unwrap_or(false);
                    new_touches = touches;
                }
                Err(error) => break Err(error),
            },
            // Not all the time, because the user also types.
            () = keys.changed(), if dial.waits_for_keys() => effects = dial.hold_key(keys.held()),
            changed = presence.changed() => match changed {
                Ok(()) => check = true,
                Err(error) => break Err(error),
            },
            // During a pause, the dial stays off. It catches up when that ends.
            Ok(()) = switch.changed(), if here => {
                effects = dial.swiped(*switch.borrow_and_update(), now());
            }
            Ok(()) = windows.changed() => find_window = true,
            Ok(()) = setups.changed() => {
                setup = setups.borrow_and_update().clone();
                keys.need(setup.config.uses_keys());
                machine.use_config(&setup.config);
                effects = dial.configure(setup.config.settings.clone(), setup.layout);
                is_new = true;
                find_profile = true;
                check = true;
            }
        }
        if find_window {
            let news = windows.borrow_and_update().clone();
            find_front(&mut front, &windows, machine);
            let before = std::mem::replace(&mut active, news);
            // Also if it has the same functions: the button was for the one before.
            if !active.is_same_program(&before) {
                effects = dial.close_wheel();
            }
            if active.are_settings_hidden && !before.are_settings_hidden {
                // Until now, the time could end at any moment.
                dial.stay(now());
            }
            find_profile = true;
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
        if !new_touches.is_empty() {
            let now = now();
            stay_with_settings(&mut dial, machine, active.are_settings_hidden, now);
            if dial.uses_keys() {
                effects.extend(dial.hold_key(keys.held()));
            }
            new_touches.iter().for_each(|touch| trace!("{touch:?}"));
            effects.extend(new_touches.into_iter().flat_map(|touch| dial.touch(touch, now)));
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
    matches!(
        effect,
        Effect::Switch(false) | Effect::HoldPointer(false) | Effect::Wheel(Grip::Close)
    )
}

fn now() -> std::time::Instant {
    Instant::now().into_std()
}
