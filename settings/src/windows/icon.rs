//! The icon of the program, for the title bar and the taskbar. The window has none by itself.

use std::env;
use std::path::Path;

use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::UI::Shell::ExtractIconExW;
use windows::Win32::UI::WindowsAndMessaging::{
    HICON, ICON_BIG, ICON_SMALL, SendMessageW, WM_SETICON,
};
use windows::core::{HSTRING, Owned};

pub struct Icon {
    pub large: Owned<HICON>,
    pub small: Owned<HICON>,
}

/// The first icon in the file of a program, or nothing if it has none.
pub fn of(program: &Path) -> Option<Icon> {
    let (mut large, mut small) = (HICON::default(), HICON::default());
    let path = HSTRING::from(program);
    // SAFETY: the text lives long enough, and there is room for one of each size. Whoever asks
    // for icons owns them.
    let (large, small) = unsafe {
        // The number of icons, which is unclear for an error.
        ExtractIconExW(&path, 0, Some(&mut large), Some(&mut small), 1);
        (Owned::new(large), Owned::new(small))
    };
    (!large.is_invalid() && !small.is_invalid()).then_some(Icon { large, small })
}

/// Gives a window the icon of this program. It keeps it until the program ends.
pub fn give_own(window: HWND) {
    let Some(Icon { large, small }) = env::current_exe().ok().and_then(|path| of(&path)) else {
        return;
    };
    for (size, icon) in [(ICON_BIG, large), (ICON_SMALL, small)] {
        // SAFETY: the icon is never destroyed, and the window belongs to this thread.
        unsafe {
            let icon = std::mem::ManuallyDrop::new(icon);
            SendMessageW(
                window,
                WM_SETICON,
                Some(WPARAM(size as usize)),
                Some(LPARAM(icon.0 as isize)),
            );
        }
    }
}
