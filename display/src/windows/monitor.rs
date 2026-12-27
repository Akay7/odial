//! The screens of the computer, as Windows knows them.

use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::Graphics::Gdi::{
    GetMonitorInfoW, HMONITOR, MONITOR_DEFAULTTOPRIMARY, MONITORINFO, MonitorFromWindow,
};
use windows::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};
use windows::Win32::UI::WindowsAndMessaging::{GetClassNameW, GetForegroundWindow, GetShellWindow};

use super::screen::Screen;

/// With this number, a screen has the scale 1.
const USUAL_DPI: f64 = 96.0;
/// The desktop is one of these if it is not the window that the shell calls its own.
const DESKTOP: &str = "WorkerW";

/// The number of a screen. It may be gone.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Monitor(pub HMONITOR);

impl Monitor {
    /// The one that the user is working on.
    pub fn active() -> Self {
        // SAFETY: always allowed. There is no window for a moment while the user changes it.
        Self::of(Some(unsafe { GetForegroundWindow() }))
    }

    /// The one with most of the window, or else the main one.
    pub fn of(window: Option<HWND>) -> Self {
        // The desktop is on all screens, which says nothing.
        let window = window.filter(|window| !is_desktop(*window));
        // SAFETY: always allowed, also if the window is gone.
        Self(unsafe { MonitorFromWindow(window.unwrap_or_default(), MONITOR_DEFAULTTOPRIMARY) })
    }

    /// Its free area and scale at this moment.
    pub fn screen(self) -> Option<Screen> {
        let mut info =
            MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
        let (mut dpi, mut same) = (0, 0);
        // SAFETY: both only write to these, and fail if the screen is gone.
        unsafe {
            GetMonitorInfoW(self.0, &mut info).ok().ok()?;
            GetDpiForMonitor(self.0, MDT_EFFECTIVE_DPI, &mut dpi, &mut same).ok()?;
        }
        let RECT { left, top, right, bottom } = info.rcWork;
        Some(Screen { free: [left, top, right, bottom], scale: f64::from(dpi) / USUAL_DPI })
    }
}

fn is_desktop(window: HWND) -> bool {
    let mut class = [0; 16];
    // SAFETY: always allowed, and it writes at most as much as there is room.
    let (shell, length) = unsafe { (GetShellWindow(), GetClassNameW(window, &mut class)) };
    let class = String::from_utf16_lossy(&class[..length.max(0) as usize]);
    window == shell || class == DESKTOP
}
