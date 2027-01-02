//! What odial does with the desktop of Windows while it runs.

use std::io;
use std::sync::Arc;

use tokio::sync::{Notify, watch};
use tokio::task::JoinHandle;
use tracing::warn;

use super::asus;
use super::devices::Touchpad;
use super::pointer::{self, MouseHook};
use super::presence::standing;
use super::radial::{self, WindowsDial};
use super::session::Computer;
use super::window::{self, Following, LOOK_LIMIT};
use crate::config::Active;
use crate::daemon::Standing;
use crate::setup::Setup;

pub struct Desktop {
    /// The active window.
    pub windows: watch::Receiver<Active>,
    /// Holds the pointer while it is true. Drop all copies before `close`.
    pub pointer: Option<watch::Sender<bool>>,
    /// Keeps Windows from reacting to the dial while it is true. Drop all copies before `close`.
    pub dial: Option<watch::Sender<bool>>,
    /// For `Dial::follow`: the dial in the touchpad's driver, if that has one.
    pub switch: watch::Receiver<Option<bool>>,
    /// Reports the active window as long as it exists.
    follower: Option<Following>,
    /// What `pointer` and `dial` do.
    tasks: Vec<JoinHandle<()>>,
}

impl Desktop {
    /// Goes on without what Windows refuses.
    pub async fn connect(
        _touchpad: &Touchpad,
        _setups: watch::Receiver<Arc<Setup>>,
    ) -> anyhow::Result<Self> {
        let (follower, windows) = match window::follow() {
            Ok((follower, windows)) => (Some(follower), windows),
            Err(error) => {
                warn!("there are no functions per application: {error}");
                (None, watch::channel(Active::default()).1)
            }
        };
        let switch = asus::switch();
        let (pointer, wanted) = watch::channel(false);
        let mut tasks = Vec::new();
        match pointer::start(MouseHook::new) {
            Ok(thread) => {
                let follow = pointer::follow(thread, wanted.clone(), switch.clone());
                tasks.push(tokio::spawn(follow));
            }
            Err(error) => warn!("the pointer moves while the dial turns: {error}"),
        }
        let (dial, is_on) = watch::channel(false);
        match take_dial(is_on, wanted, switch.clone()) {
            Ok(task) => tasks.push(task),
            Err(error) => warn!("Windows reacts to the dial too: {error}"),
        }
        Ok(Self { windows, pointer: Some(pointer), dial: Some(dial), switch, follower, tasks })
    }

    /// Makes sure that `windows` is right, if Windows allows to follow the active window at all.
    pub fn looker(&self) -> impl FnMut() + Send + 'static + use<> {
        let look = self.follower.as_ref().map(|follower| follower.looker(LOOK_LIMIT));
        move || look.iter().for_each(|look| look())
    }

    /// Gives the pointer and the dial of Windows back.
    pub async fn close(self) {
        drop((self.pointer, self.dial));
        for task in self.tasks {
            if let Err(error) = task.await {
                warn!("holding the pointer or the dial of Windows failed: {error}");
            }
        }
    }
}

/// Takes the dial of Windows while that of odial is on and in use.
fn take_dial(
    is_on: watch::Receiver<bool>,
    touches: watch::Receiver<bool>,
    switch: watch::Receiver<Option<bool>>,
) -> io::Result<JoinHandle<()>> {
    let news = Arc::new(Notify::new());
    // Another window can also be the one that locks the screen.
    let mut computer = Computer::new(news.clone())?;
    let may_take = move || standing(&mut computer) == Standing::Here;
    let thread = radial::start(WindowsDial::take, news.clone())?;
    Ok(tokio::spawn(radial::follow(thread, is_on, touches, switch, news, may_take)))
}
