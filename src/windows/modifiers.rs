//! Asks Windows whether Shift, Ctrl or Alt is held.

use std::time::Duration;

use tokio::time::sleep;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, VIRTUAL_KEY, VK_LCONTROL, VK_LMENU, VK_LSHIFT, VK_RCONTROL, VK_RMENU,
    VK_RSHIFT,
};

use crate::config::{Key, Modifier};
use crate::daemon::HeldKeys;
use crate::modifiers::Pressed;

/// How often to look for a change while it matters. Windows only tells changes to a hook for the
/// whole keyboard, which would see everything that is typed.
const PERIOD: Duration = Duration::from_millis(50);

pub struct Modifiers {
    is_down: Box<dyn Fn(VIRTUAL_KEY) -> bool>,
}

impl Modifiers {
    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        Self::with(is_down)
    }

    /// `is_down` says whether a key is down, so that tests need no keyboard.
    pub fn with(is_down: impl Fn(VIRTUAL_KEY) -> bool + 'static) -> Self {
        Self { is_down: Box::new(is_down) }
    }
}

impl HeldKeys for Modifiers {
    /// There is nothing to prepare.
    fn need(&mut self, _needed: bool) {}

    fn are_told(&self) -> bool {
        true
    }

    fn held(&mut self) -> Option<Modifier> {
        let is_held = |modifier| sides(modifier).map(&self.is_down).contains(&true);
        let pressed = Pressed {
            shift: is_held(Modifier::Shift),
            ctrl: is_held(Modifier::Ctrl),
            alt: is_held(Modifier::Alt),
        };
        pressed.only()
    }

    async fn changed(&mut self) {
        sleep(PERIOD).await;
    }
}

/// Whether the user holds this key now, on either side of the keyboard.
pub fn is_held(modifier: Modifier) -> bool {
    sides(modifier).map(is_down).contains(&true)
}

/// Which of the three this key is.
pub fn modifier(key: Key) -> Option<Modifier> {
    match key {
        Key::KEY_LEFTSHIFT | Key::KEY_RIGHTSHIFT => Some(Modifier::Shift),
        Key::KEY_LEFTCTRL | Key::KEY_RIGHTCTRL => Some(Modifier::Ctrl),
        Key::KEY_LEFTALT | Key::KEY_RIGHTALT => Some(Modifier::Alt),
        _ => None,
    }
}

/// The left and the right key.
fn sides(modifier: Modifier) -> [VIRTUAL_KEY; 2] {
    match modifier {
        Modifier::Shift => [VK_LSHIFT, VK_RSHIFT],
        Modifier::Ctrl => [VK_LCONTROL, VK_RCONTROL],
        Modifier::Alt => [VK_LMENU, VK_RMENU],
    }
}

/// While a program of the administrator is active, Windows says no for every key.
fn is_down(key: VIRTUAL_KEY) -> bool {
    // SAFETY: only takes a number. The sign of the answer says whether the key is down.
    unsafe { GetAsyncKeyState(key.0.into()) < 0 }
}
