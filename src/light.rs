//! The light that shows the dial on the touchpad.

use std::io;

use tokio::sync::watch;
use tracing::warn;

const UNLOCK: u8 = 0x60;
const LOCK: u8 = 0x61;
const ACTIVATE: u8 = 0x01;
const DEACTIVATE: u8 = 0x00;

/// The feature reports that switch the light. The first byte is the report id.
pub fn reports(on: bool) -> [[u8; 5]; 2] {
    let commands = if on { [UNLOCK, ACTIVATE] } else { [LOCK, DEACTIVATE] };
    commands.map(|command| [0x0d, 0x14, 0x03, command, 0xad])
}

/// Switches the light, unless someone else does.
pub struct Lamp<Set> {
    /// Nothing if there is no light, or it does not work.
    set: Option<Set>,
    /// See `Dial::follow`.
    switch: watch::Receiver<Option<bool>>,
}

impl<Set: FnMut(bool) -> io::Result<()>> Lamp<Set> {
    pub fn new(set: Option<Set>, switch: watch::Receiver<Option<bool>>) -> Self {
        Self { set, switch }
    }

    /// Problems are only logged, because the dial can go on without a light.
    pub fn switch(&mut self, on: bool) {
        if self.switch.borrow().is_none()
            && let Some(set) = &mut self.set
            && let Err(error) = set(on)
        {
            warn!("cannot switch the light, so the dial works without it: {error}");
            self.set = None;
        }
    }
}
