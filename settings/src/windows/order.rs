//! The place of the window among the others. The dial on the screen is above all ordinary windows,
//! and so is this one as long as the user works with it.

use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::Graphics::Gdi::{
    GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromWindow,
};
use windows::Win32::UI::WindowsAndMessaging::{
    GA_ROOTOWNER, GWL_EXSTYLE, GetAncestor, GetClassNameW, GetForegroundWindow, GetShellWindow,
    GetWindowLongPtrW, GetWindowRect, GetWindowThreadProcessId, HWND_NOTOPMOST, HWND_TOPMOST,
    IsIconic, IsZoomed, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER, SetWindowPos,
    WS_EX_TOPMOST,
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
    into_free_part(window);
    // SAFETY: always allowed.
    let active = unsafe { GetForegroundWindow() };
    changed(window, active == window);
}

pub fn focused(window: HWND) {
    changed(window, true);
}

pub fn unfocused(window: HWND) {
    changed(window, false);
}

fn changed(window: HWND, is_focused: bool) {
    // SAFETY: always allowed.
    let (active, shell) = unsafe { (GetForegroundWindow(), GetShellWindow()) };
    arrange(window, is_focused, active, shell);
}

/// Puts the window to its place. `active` is the one that the user works with, and `shell` the one
/// of the empty desktop.
pub fn arrange(window: HWND, is_focused: bool, active: HWND, shell: HWND) {
    let active = main_window(active, shell).filter(|main| *main != window);
    // SAFETY: these fail if a window is gone, and then the place does not matter any more.
    unsafe {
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

/// The window that a dialog belongs to, which is behind all of its dialogs, or else the window
/// itself. Nothing for the empty desktop: it is a window behind all others.
fn main_window(active: HWND, shell: HWND) -> Option<HWND> {
    // SAFETY: always allowed. There is none if the window is gone.
    let main = unsafe { GetAncestor(active, GA_ROOTOWNER) };
    (!main.is_invalid() && !is_desktop(main, shell)).then_some(main)
}

/// The desktop has a second window for some backgrounds, of the same program.
fn is_desktop(window: HWND, shell: HWND) -> bool {
    let program_of = |window| {
        let mut program = 0;
        // SAFETY: there is room for the number. It stays 0 if there is no such window.
        unsafe { GetWindowThreadProcessId(window, Some(&mut program)) };
        program
    };
    let class_of = |window| {
        let mut name = [0; 32];
        // SAFETY: it writes at most as much as there is room.
        let length = unsafe { GetClassNameW(window, &mut name) };
        String::from_utf16_lossy(&name[..usize::try_from(length).unwrap_or(0)])
    };
    window == shell
        || !shell.is_invalid()
            && program_of(window) == program_of(shell)
            && ["Progman", "WorkerW"].contains(&class_of(window).as_str())
}

/// Windows does not look where a new window ends, so the taskbar can cover its buttons if it is
/// large for the screen.
pub fn into_free_part(window: HWND) {
    let mut at = RECT::default();
    let mut monitor = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
    let sides = |rect: RECT| [rect.left, rect.top, rect.right, rect.bottom];
    // SAFETY: there is room for the answers. These fail if the window is gone.
    unsafe {
        // Those have their own place.
        if IsZoomed(window).as_bool() || IsIconic(window).as_bool() {
            return;
        }
        let screen = MonitorFromWindow(window, MONITOR_DEFAULTTONEAREST);
        let is_known = GetWindowRect(window, &mut at).is_ok()
            && GetMonitorInfoW(screen, &mut monitor).as_bool();
        let place = within(sides(at), sides(monitor.rcWork));
        if is_known && place != sides(at) {
            let [left, top, right, bottom] = place;
            let only_place = SWP_NOZORDER | SWP_NOACTIVATE;
            let _ = SetWindowPos(window, None, left, top, right - left, bottom - top, only_place);
        }
    }
}

/// Moves a window into the free part of its screen, and makes it smaller if it has no room there.
/// Both have the order left, top, right and bottom.
pub fn within(window: [i32; 4], free: [i32; 4]) -> [i32; 4] {
    let side = |start: usize| {
        let (from, to) = (free[start], free[start + 2]);
        let length = (window[start + 2] - window[start]).min(to - from);
        let at = window[start].min(to - length).max(from);
        (at, at + length)
    };
    let ((left, right), (top, bottom)) = (side(0), side(1));
    [left, top, right, bottom]
}
