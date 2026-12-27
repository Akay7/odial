//! Which screen the dial appears on. The windows here are never shown.

#![cfg(target_os = "windows")]

use odial_display::windows::monitor::Monitor;
use windows::Win32::Foundation::{HWND, LPARAM, RECT};
use windows::Win32::Graphics::Gdi::{
    EnumDisplayMonitors, GetMonitorInfoW, HDC, HMONITOR, MONITORINFO,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::HiDpi::{
    DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, GetDpiForMonitor, MDT_EFFECTIVE_DPI,
    SetThreadDpiAwarenessContext,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, GetShellWindow, MONITORINFOF_PRIMARY,
    RegisterClassW, WINDOW_EX_STYLE, WNDCLASSW, WS_POPUP,
};
use windows::core::{BOOL, PCWSTR, w};

/// Every screen: its number for Windows, all of it, what is free, its scale, whether it is the
/// main one.
fn all() -> Vec<(HMONITOR, RECT, [i32; 4], f64, bool)> {
    extern "system" fn add(monitor: HMONITOR, _: HDC, _: *mut RECT, list: LPARAM) -> BOOL {
        // SAFETY: it is the list below, which only this uses now.
        unsafe { &mut *(list.0 as *mut Vec<HMONITOR>) }.push(monitor);
        true.into()
    }
    let mut monitors = Vec::<HMONITOR>::new();
    // SAFETY: the list lives longer than the call.
    unsafe {
        SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let list = LPARAM(&raw mut monitors as isize);
        assert!(EnumDisplayMonitors(None, None, Some(add), list).as_bool());
    }
    let describe = |monitor| {
        let mut info =
            MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
        let (mut dpi, mut same) = (0, 0);
        // SAFETY: both only write to these.
        unsafe {
            assert!(GetMonitorInfoW(monitor, &mut info).as_bool());
            GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut dpi, &mut same).unwrap();
        }
        let RECT { left, top, right, bottom } = info.rcWork;
        let is_main = info.dwFlags & MONITORINFOF_PRIMARY != 0;
        (monitor, info.rcMonitor, [left, top, right, bottom], f64::from(dpi) / 96.0, is_main)
    };
    monitors.into_iter().map(describe).collect()
}

/// Is destroyed when it is dropped.
struct Hidden(HWND);

impl Hidden {
    fn new(class: PCWSTR, at: &RECT) -> Self {
        extern "system" fn answer(
            window: HWND,
            id: u32,
            wparam: windows::Win32::Foundation::WPARAM,
            lparam: LPARAM,
        ) -> windows::Win32::Foundation::LRESULT {
            // SAFETY: these are the arguments that Windows has passed.
            unsafe { DefWindowProcW(window, id, wparam, lparam) }
        }
        // SAFETY: the texts live for ever. If the class exists already, it is from here.
        unsafe {
            let program = GetModuleHandleW(None).unwrap().into();
            RegisterClassW(&WNDCLASSW {
                lpfnWndProc: Some(answer),
                hInstance: program,
                lpszClassName: class,
                ..Default::default()
            });
            let (x, y) = ((at.left + at.right) / 2, (at.top + at.bottom) / 2);
            let style = WINDOW_EX_STYLE(0);
            let program = Some(program);
            let window = CreateWindowExW(
                style, class, None, WS_POPUP, x, y, 9, 9, None, None, program, None,
            );
            Self(window.unwrap())
        }
    }
}

impl Drop for Hidden {
    fn drop(&mut self) {
        // SAFETY: it belongs to this thread.
        let _ = unsafe { DestroyWindow(self.0) };
    }
}

#[test]
fn the_dial_is_on_the_screen_of_the_active_window() {
    for (monitor, whole, free, scale, _) in all() {
        let window = Hidden::new(w!("odial-test"), &whole);
        let found = Monitor::of(Some(window.0));
        assert_eq!(found, Monitor(monitor));
        let screen = found.screen().unwrap();
        assert_eq!((screen.free, screen.scale), (free, scale));
    }
}

#[test]
fn without_a_window_or_only_with_the_desktop_it_is_the_main_one() {
    let monitors = all();
    let Some((main, ..)) = monitors.iter().find(|monitor| monitor.4) else {
        eprintln!("skipped: no screen");
        return;
    };
    assert_eq!(Monitor::of(None), Monitor(*main));
    // SAFETY: always allowed.
    let shell = unsafe { GetShellWindow() };
    assert_eq!(Monitor::of(Some(shell)), Monitor(*main));
    // The desktop can also be a window of this class. This one is not it, but on each screen.
    for (_, whole, ..) in &monitors {
        let desktop = Hidden::new(w!("WorkerW"), whole);
        assert_eq!(Monitor::of(Some(desktop.0)), Monitor(*main));
    }
}

#[test]
fn a_screen_that_is_gone_has_no_area() {
    assert_eq!(Monitor(HMONITOR(1 as _)).screen(), None);
}
