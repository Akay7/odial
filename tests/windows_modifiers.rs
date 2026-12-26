//! Whether Shift, Ctrl or Alt is held on Windows. No test presses a key, or asks for those of the
//! real keyboard.

#![cfg(target_os = "windows")]

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

use odial::config::{Key, Modifier};
use odial::daemon::HeldKeys;
use odial::windows::modifiers::{Modifiers, modifier};
use tokio::time::{Instant, timeout};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    VIRTUAL_KEY, VK_A, VK_CAPITAL, VK_CONTROL, VK_LCONTROL, VK_LMENU, VK_LSHIFT, VK_LWIN, VK_MENU,
    VK_RCONTROL, VK_RMENU, VK_RSHIFT, VK_SHIFT,
};

/// What odial finds out while these keys are down.
fn held(down: &[VIRTUAL_KEY]) -> Option<Modifier> {
    let down = down.to_vec();
    Modifiers::with(move |key| down.contains(&key)).held()
}

#[test]
fn a_key_counts_on_either_side() {
    for (side, both, modifier) in [
        (VK_LSHIFT, VK_SHIFT, Modifier::Shift),
        (VK_RSHIFT, VK_SHIFT, Modifier::Shift),
        (VK_LCONTROL, VK_CONTROL, Modifier::Ctrl),
        (VK_RCONTROL, VK_CONTROL, Modifier::Ctrl),
        (VK_LMENU, VK_MENU, Modifier::Alt),
        (VK_RMENU, VK_MENU, Modifier::Alt),
    ] {
        assert_eq!(held(&[side, both]), Some(modifier), "{side:?}");
    }
    assert_eq!(held(&[VK_LSHIFT, VK_RSHIFT, VK_SHIFT]), Some(Modifier::Shift));
    assert_eq!(held(&[]), None);
}

#[test]
fn several_keys_and_others_do_not_count() {
    assert_eq!(held(&[VK_LCONTROL, VK_LSHIFT]), None);
    assert_eq!(held(&[VK_LCONTROL, VK_RMENU]), None, "this is AltGr");
    assert_eq!(held(&[VK_CAPITAL, VK_LWIN]), None);
}

#[test]
fn nothing_else_about_the_keyboard_is_asked() {
    let asked = Rc::new(RefCell::new(Vec::new()));
    let seen = asked.clone();
    let mut modifiers = Modifiers::with(move |key| {
        seen.borrow_mut().push(key);
        false
    });
    modifiers.need(true);
    assert!(asked.borrow().is_empty(), "nobody has asked yet");
    modifiers.held();
    let allowed = [VK_LSHIFT, VK_RSHIFT, VK_LCONTROL, VK_RCONTROL, VK_LMENU, VK_RMENU];
    assert!(asked.borrow().iter().all(|key| allowed.contains(key)), "{asked:?}");
    assert!(!asked.borrow().contains(&VK_A) && asked.borrow().len() == 6);
}

#[tokio::test(start_paused = true)]
async fn a_change_is_looked_for_every_fifty_milliseconds() {
    let is_down = Rc::new(Cell::new(true));
    let shift = is_down.clone();
    let mut modifiers = Modifiers::with(move |key| key == VK_LSHIFT && shift.get());
    assert_eq!(modifiers.held(), Some(Modifier::Shift));
    is_down.set(false);
    let start = Instant::now();
    timeout(Duration::from_secs(5), modifiers.changed()).await.expect("it never looks");
    assert_eq!(start.elapsed(), Duration::from_millis(50));
    assert_eq!(modifiers.held(), None);
}

#[test]
fn both_keys_of_a_modifier_are_known_by_their_names() {
    for (left, right, expected) in [
        (Key::KEY_LEFTSHIFT, Key::KEY_RIGHTSHIFT, Modifier::Shift),
        (Key::KEY_LEFTCTRL, Key::KEY_RIGHTCTRL, Modifier::Ctrl),
        (Key::KEY_LEFTALT, Key::KEY_RIGHTALT, Modifier::Alt),
    ] {
        assert_eq!((modifier(left), modifier(right)), (Some(expected), Some(expected)));
    }
    for other in [Key::KEY_A, Key::KEY_LEFTMETA, Key::KEY_CAPSLOCK, Key::BTN_LEFT] {
        assert_eq!(modifier(other), None, "{other:?}");
    }
}

#[test]
fn windows_always_tells_the_keys() {
    let mut modifiers = Modifiers::with(|key| panic!("nobody has asked for {key:?}"));
    assert!(modifiers.are_told());
    modifiers.need(true);
    assert!(modifiers.are_told());
}
