//! The place of the window among the others. The dial on the screen is above all ordinary windows,
//! and so is this one as long as the user works with it.

use windows::Win32::Foundation::HWND;
use windows::Win32::UI::WindowsAndMessaging::{
    GWL_EXSTYLE, GetForegroundWindow, GetWindowLongPtrW, HWND_NOTOPMOST, HWND_TOPMOST,
    SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SetWindowPos, WS_EX_TOPMOST,
};

/// Where the window belongs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Place<Window> {
    /// Above everything, also above the dial.
    Top,
    /// Directly below this one, which the user works with now.
    Below(Window),
    /// Above the other ordinary windows.
    Ordinary,
}

/// `active` is the window that the user works with, if there is one, and whether it is above the
/// ordinary ones itself.
pub fn place<Window>(is_focused: bool, active: Option<(Window, bool)>) -> Place<Window> {
    match active {
        _ if is_focused => Place::Top,
        // Below that one, this window would stay above the others, too.
        Some((window, is_topmost)) if !is_topmost => Place::Below(window),
        _ => Place::Ordinary,
    }
}

/// The window has just opened, perhaps behind another one.
pub fn opened(window: HWND) {
    // SAFETY: always allowed.
    arrange(window, unsafe { GetForegroundWindow() } == window);
}

pub fn focused(window: HWND) {
    arrange(window, true);
}

pub fn unfocused(window: HWND) {
    arrange(window, false);
}

fn arrange(window: HWND, is_focused: bool) {
    // SAFETY: these fail if a window is gone, and then the place does not matter any more.
    unsafe {
        let active = Some(GetForegroundWindow());
        let active = active.filter(|active| !active.is_invalid() && *active != window);
        let is_topmost = |window| GetWindowLongPtrW(window, GWL_EXSTYLE) as u32 & WS_EX_TOPMOST.0;
        let after = match place(is_focused, active.map(|active| (active, is_topmost(active) != 0)))
        {
            Place::Top => HWND_TOPMOST,
            Place::Below(active) => active,
            Place::Ordinary => HWND_NOTOPMOST,
        };
        let only_order = SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE;
        let _ = SetWindowPos(window, Some(after), 0, 0, 0, 0, only_order);
    }
}
