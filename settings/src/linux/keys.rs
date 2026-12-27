//! Keys that have no name in the window.

use iced::keyboard::key::NativeCode;
use odial::config::Key;

/// What redoes in most programs, without `KEY_`.
pub const REDO: &[&str] = &["LEFTCTRL", "LEFTSHIFT", "Z"];

/// `None` if the kernel does not know it either.
pub fn from_native(code: NativeCode) -> Option<Key> {
    /// Keys have other numbers in the desktop's protocol than in the kernel.
    const OFFSET: u32 = 8;

    let NativeCode::Xkb(number) = code else { return None };
    let number = number.checked_sub(OFFSET).filter(|number| *number > 0)?;
    Key::from_code(number.try_into().ok()?)
}
