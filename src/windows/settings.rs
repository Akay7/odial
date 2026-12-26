//! The settings window, which belongs to another program: finding it, and bringing it to the
//! front. The on-screen dial and the settings program itself need that.

use windows::Win32::Foundation::{HANDLE, HWND, LPARAM};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GW_OWNER, GWL_EXSTYLE, GetForegroundWindow, GetPropW, GetWindow,
    GetWindowLongPtrW, IsIconic, IsWindowVisible, SW_RESTORE, SetForegroundWindow, SetPropW,
    ShowWindowAsync, WS_EX_TOOLWINDOW,
};
use windows::core::{BOOL, PCWSTR, w};

use super::window::{path_of, program_of, settings_program};

/// The mark of the window for the usual configuration file. Windows removes it with the window.
const USUAL: PCWSTR = w!("odial settings for the usual file");

/// Tells the other programs that this window is for the usual configuration file, and not for one
/// that was named at its start.
pub fn mark(window: HWND) {
    // SAFETY: the text lives for ever, and the value is only a number. Without the mark, a second
    // start says that it does not find the window.
    let _ = unsafe { SetPropW(window, USUAL, Some(HANDLE(1 as _))) };
}

/// The window of the settings program beside this one, if it is on the screen or minimised. The
/// one for the usual file comes first.
pub fn find() -> Option<HWND> {
    find_of(&settings_program()?)
}

/// Only the one for the usual file.
pub fn find_usual() -> Option<HWND> {
    find_usual_of(&settings_program()?)
}

/// The front window of the program with this path. Those that the user does not see as a window of
/// their own do not count: hidden ones, dialogs of another window, and tool windows. winit has one
/// of these in every program, which is visible for Windows and transparent for the user.
pub fn find_of(program: &str) -> Option<HWND> {
    find_usual_of(program).or_else(|| search(program, |_| true))
}

/// The same with the mark for the usual file.
pub fn find_usual_of(program: &str) -> Option<HWND> {
    // SAFETY: it fails if the window is gone.
    search(program, |window| unsafe { !GetPropW(window, USUAL).is_invalid() })
}

/// One of the windows of the program with this path, if all of them are minimised.
pub fn minimised_of(program: &str) -> Option<HWND> {
    let window = search(program, |_| true)?;
    // SAFETY: always allowed.
    let is_shown = |window| unsafe { !IsIconic(window).as_bool() };
    search(program, is_shown).is_none().then_some(window)
}

/// The front window of the program for which `counts` is true.
fn search(program: &str, counts: fn(HWND) -> bool) -> Option<HWND> {
    let mut search = Search { program: program.to_lowercase(), counts, found: None };
    // SAFETY: `search` is only used until this returns. It is an error if the search ends early.
    let _ = unsafe { EnumWindows(Some(look), LPARAM(&raw mut search as isize)) };
    search.found
}

struct Search {
    program: String,
    counts: fn(HWND) -> bool,
    found: Option<HWND>,
}

/// Gets every window, from the front to the back, until it returns `false`.
extern "system" fn look(window: HWND, search: LPARAM) -> BOOL {
    // SAFETY: `search` gives it, and waits meanwhile.
    let search = unsafe { &mut *(search.0 as *mut Search) };
    let is_there = || {
        // SAFETY: these fail if the window is gone.
        unsafe {
            let style = GetWindowLongPtrW(window, GWL_EXSTYLE) as u32;
            IsWindowVisible(window).as_bool()
                && GetWindow(window, GW_OWNER).is_err()
                && style & WS_EX_TOOLWINDOW.0 == 0
        }
    };
    if is_there() && (search.counts)(window) && belongs_to(window, &search.program) {
        search.found = Some(window);
    }
    search.found.is_none().into()
}

/// The settings window, if the user is working with it.
pub fn active() -> Option<HWND> {
    active_of(&settings_program()?)
}

/// The same for the program with this path.
pub fn active_of(program: &str) -> Option<HWND> {
    // SAFETY: always allowed.
    let window = unsafe { GetForegroundWindow() };
    belongs_to(window, &program.to_lowercase()).then_some(window)
}

/// `program` is its path in lower case.
fn belongs_to(window: HWND, program: &str) -> bool {
    let path = program_of(window).and_then(|program| path_of(*program));
    path.is_some_and(|path| path.to_lowercase() == program)
}

/// Whether the user is working with this window.
pub fn is_active(window: HWND) -> bool {
    // SAFETY: always allowed.
    unsafe { GetForegroundWindow() == window }
}

/// Asks Windows to show the window in front of the others, as large as it was. Windows only does
/// that for a program that the user has just used, see `output::send_nothing`. It takes a moment,
/// see `is_active`.
pub fn raise(window: HWND) {
    // SAFETY: these fail if the window is gone, and do not wait for its program.
    unsafe {
        if IsIconic(window).as_bool() {
            let _ = ShowWindowAsync(window, SW_RESTORE);
        }
        let _ = SetForegroundWindow(window);
    }
}
