//! What odial does with the desktop of Windows while it runs.

use std::sync::Arc;

use tokio::sync::watch;
use tokio::task::JoinHandle;
use tracing::warn;

use super::devices::Touchpad;
use super::messages::MessageThread;
use super::pointer::{self, MouseHook};
use super::{asus, window};
use crate::config::Active;
use crate::setup::Setup;

pub struct Desktop {
    /// The active window.
    pub windows: watch::Receiver<Active>,
    /// Holds the pointer while it is true. Drop all copies before `close`.
    pub pointer: Option<watch::Sender<bool>>,
    /// For `Dial::follow`: the dial in the touchpad's driver, if that has one.
    pub switch: watch::Receiver<Option<bool>>,
    /// Reports the active window as long as it exists.
    _follower: Option<MessageThread>,
    pointer_task: Option<JoinHandle<()>>,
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
        let (pointer, pointer_task) = match pointer::start(MouseHook::new) {
            Ok(thread) => {
                let (pointer, wanted) = watch::channel(false);
                let task = tokio::spawn(pointer::follow(thread, wanted, switch.clone()));
                (Some(pointer), Some(task))
            }
            Err(error) => {
                warn!("the pointer moves while the dial turns: {error}");
                (None, None)
            }
        };
        Ok(Self { windows, pointer, switch, _follower: follower, pointer_task })
    }

    /// Gives the pointer back.
    pub async fn close(self) {
        drop(self.pointer);
        if let Some(task) = self.pointer_task
            && let Err(error) = task.await
        {
            warn!("holding the pointer failed: {error}");
        }
    }
}
