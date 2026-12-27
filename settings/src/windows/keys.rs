//! Keys that have no name in the window.

use iced::keyboard::key::NativeCode;
use odial::config::Key;
use odial::windows::keys;

/// What redoes in most programs, without `KEY_`.
pub const REDO: &[&str] = &["LEFTCTRL", "Y"];

/// `None` if no keyboard has this key.
pub fn from_native(code: NativeCode) -> Option<Key> {
    let NativeCode::Windows(code) = code else { return None };
    keys::from_code(code)
}
