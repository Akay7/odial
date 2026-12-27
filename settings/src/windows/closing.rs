//! What another program does that wants this one to close, such as `taskkill` and so Setup: it asks
//! all windows. winit has a hidden one, which passes on what other threads have to say, such as
//! the result of saving. It would obey, and the window that the user sees would hear nothing more.

use std::cell::Cell;

use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::WindowsAndMessaging::{
    CallWindowProcW, EnumThreadWindows, GWLP_WNDPROC, GetClassNameW, GetWindowLongPtrW,
    SetWindowLongPtrW, WM_CLOSE, WNDPROC,
};
use windows::core::BOOL;

/// What winit calls that window.
const HIDDEN: &str = "Winit Thread Event Target";

thread_local! {
    /// What the hidden window of this thread does with its messages.
    static USUAL: Cell<WNDPROC> = const { Cell::new(None) };
}

/// Lets the hidden window ignore that it shall close. Only the visible one then reacts, and it can
/// ask the user. Has to run on the thread of the windows. The result is false if there is no hidden
/// one.
pub fn only_by_visible() -> bool {
    if USUAL.get().is_none() {
        // SAFETY: `look` has the signature that Windows expects, and needs nothing else.
        let _ = unsafe { EnumThreadWindows(GetCurrentThreadId(), Some(look), LPARAM(0)) };
    }
    USUAL.get().is_some()
}

extern "system" fn look(window: HWND, _: LPARAM) -> BOOL {
    let mut name = [0; 64];
    // SAFETY: it writes at most as much as there is room.
    let length = unsafe { GetClassNameW(window, &mut name) };
    let name = &name[..usize::try_from(length).unwrap_or(0)];
    if String::from_utf16_lossy(name) != HIDDEN {
        return true.into();
    }
    // SAFETY: the window belongs to this thread, so it gets no message meanwhile. Windows keeps
    // there what `USUAL` is, and `answer` has the same signature.
    unsafe {
        let usual = GetWindowLongPtrW(window, GWLP_WNDPROC);
        USUAL.set(std::mem::transmute::<isize, WNDPROC>(usual));
        SetWindowLongPtrW(window, GWLP_WNDPROC, answer as *const () as isize);
    }
    false.into()
}

unsafe extern "system" fn answer(w: HWND, message: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    if message == WM_CLOSE {
        return LRESULT(0);
    }
    // SAFETY: the arguments are those of Windows, and `USUAL` was set before this was.
    unsafe { CallWindowProcW(USUAL.get(), w, message, wp, lp) }
}
