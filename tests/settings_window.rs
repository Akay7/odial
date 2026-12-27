//! Finding the settings window. The test program takes the place of the settings program, so there
//! is one test: the windows of several ones could not be told apart.

#![cfg(target_os = "windows")]

use std::time::{Duration, Instant};
use std::{env, thread};

use odial::windows::messages::{Kind, MessageThread};
use odial::windows::settings::{
    active_of, find_of, find_usual_of, is_active, mark, minimised_of, raise,
};
use odial::windows::window::follow_with;
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::UI::Accessibility::NotifyWinEvent;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, EVENT_SYSTEM_MINIMIZESTART,
    GWL_EXSTYLE, GetForegroundWindow, IsIconic, IsZoomed, LWA_ALPHA, MSG, OBJID_WINDOW, PM_REMOVE,
    PeekMessageW, RegisterClassW, SW_HIDE, SW_MAXIMIZE, SW_MINIMIZE, SW_SHOWMINNOACTIVE,
    SW_SHOWNOACTIVATE, SetLayeredWindowAttributes, SetWindowLongPtrW, SetWindowTextW, ShowWindow,
    WINDOW_EX_STYLE, WNDCLASSW, WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW,
    WS_OVERLAPPEDWINDOW,
};
use windows::core::{HSTRING, w};

/// Set on GitHub. On a computer that somebody uses, this part takes the focus away for a moment.
/// AGENTS.md says how to run it.
const VARIABLES: [&str; 2] = ["CI", "ODIAL_TAKE_FOCUS"];

const PATIENCE: Duration = Duration::from_secs(5);

struct TestWindow(HWND);

impl TestWindow {
    /// Nobody sees it, because it is outside of all screens, and transparent. It has no button in
    /// the taskbar, because nobody can activate it.
    fn new(owner: Option<HWND>, kind: WINDOW_EX_STYLE) -> Self {
        unsafe extern "system" fn handle(w: HWND, m: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
            // SAFETY: the arguments are those of Windows.
            unsafe { DefWindowProcW(w, m, wp, lp) }
        }
        let class = w!("odial test of the settings window");
        let style = WS_EX_LAYERED | WS_EX_NOACTIVATE | kind;
        // SAFETY: the class stays registered, which fails the second time, and all texts live.
        unsafe {
            let class_of_it =
                WNDCLASSW { lpfnWndProc: Some(handle), lpszClassName: class, ..Default::default() };
            RegisterClassW(&class_of_it);
            let window = CreateWindowExW(
                style,
                class,
                w!("odial test"),
                WS_OVERLAPPEDWINDOW,
                -20_000,
                -20_000,
                300,
                200,
                owner,
                None,
                None,
                None,
            );
            let window = window.expect("no window");
            SetLayeredWindowAttributes(window, Default::default(), 0, LWA_ALPHA).unwrap();
            Self(window)
        }
    }

    fn show(&self, how: windows::Win32::UI::WindowsAndMessaging::SHOW_WINDOW_CMD) {
        // SAFETY: the window belongs to this thread.
        let _ = unsafe { ShowWindow(self.0, how) };
    }

    /// Lets the window handle its messages until the condition is true.
    fn wait(&self, condition: impl Fn() -> bool) -> bool {
        let start = Instant::now();
        while !condition() {
            if start.elapsed() > PATIENCE {
                return false;
            }
            let mut message = MSG::default();
            // SAFETY: the message lives long enough.
            unsafe {
                while PeekMessageW(&mut message, None, 0, 0, PM_REMOVE).as_bool() {
                    DispatchMessageW(&message);
                }
            }
            thread::sleep(Duration::from_millis(10));
        }
        true
    }
}

impl Drop for TestWindow {
    fn drop(&mut self) {
        // SAFETY: the window belongs to this thread.
        let _ = unsafe { DestroyWindow(self.0) };
    }
}

/// What odial learns about the settings while they are minimised, as this window is.
fn check_hidden(program: &str, window: &TestWindow) {
    assert_eq!(minimised_of(program), Some(window.0));
    // SAFETY: always allowed.
    let active = || unsafe { GetForegroundWindow() };
    let (_thread, windows) = follow_with(active, program.into()).unwrap();
    let hidden = || windows.borrow().are_settings_hidden;
    assert!(window.wait(hidden), "minimised before odial started");
    window.show(SW_SHOWNOACTIVATE);
    assert!(window.wait(|| !hidden()), "shown again");
    window.show(SW_SHOWMINNOACTIVE);
    assert!(window.wait(hidden), "minimised again");

    let other = TestWindow::new(None, WINDOW_EX_STYLE(0));
    other.show(SW_SHOWNOACTIVATE);
    assert_eq!(minimised_of(program), None, "one of two");
    window.show(SW_SHOWNOACTIVATE);
    assert!(window.wait(|| !hidden()));
    window.show(SW_SHOWMINNOACTIVE);
    thread::sleep(Duration::from_millis(300));
    assert!(!hidden(), "one of two");
    drop(other);
    // Closing the active window makes another one the active one. This one cannot be that, so any
    // news has to do.
    // SAFETY: it only tells others about the window.
    unsafe { NotifyWinEvent(EVENT_SYSTEM_MINIMIZESTART, window.0, OBJID_WINDOW.0, 0) };
    assert!(window.wait(hidden), "the other one is closed");
}

/// Windows tells that a window will be minimised before it is, so odial has to look again, however
/// often the active window changes its title.
fn check_second_look(program: &str, window: &TestWindow) {
    let other = TestWindow::new(None, WINDOW_EX_STYLE(0));
    other.show(SW_SHOWNOACTIVATE);
    // It has a thread of its own, which answers questions about it.
    let busy = MessageThread::start("busy", Kind::TopLevel, |_| Ok(()), |(), _| None).unwrap();
    let active = busy.window().0 as isize;
    let (_thread, windows) = follow_with(move || HWND(active as _), program.into()).unwrap();
    // The looks at the start are over then.
    thread::sleep(Duration::from_millis(300));
    // SAFETY: it only tells others about the window.
    unsafe { NotifyWinEvent(EVENT_SYSTEM_MINIMIZESTART, window.0, OBJID_WINDOW.0, 0) };
    thread::sleep(Duration::from_millis(20));
    // Instead of minimising, which would tell more.
    drop(other);
    let start = Instant::now();
    while !windows.borrow().are_settings_hidden {
        assert!(start.elapsed() < Duration::from_secs(2), "it does not look again");
        let title = HSTRING::from(format!("{:?}", start.elapsed()));
        // SAFETY: the window exists, and its thread answers.
        unsafe { SetWindowTextW(busy.window(), &title) }.unwrap();
        thread::sleep(Duration::from_millis(20));
    }
}

/// The settings are closed while they are minimised, so they are not hidden any more. A new window
/// need not become the active one.
fn check_closed(program: &str) {
    let window = TestWindow::new(None, WINDOW_EX_STYLE(0));
    window.show(SW_SHOWMINNOACTIVE);
    // SAFETY: always allowed.
    let active = || unsafe { GetForegroundWindow() };
    let (_thread, windows) = follow_with(active, program.into()).unwrap();
    let hidden = || windows.borrow().are_settings_hidden;
    assert!(window.wait(hidden));
    thread::sleep(Duration::from_millis(300));
    drop(window);
    let start = Instant::now();
    while hidden() {
        assert!(start.elapsed() < Duration::from_secs(2), "nobody has told that it is closed");
        thread::sleep(Duration::from_millis(10));
    }
}

#[test]
fn the_window_of_a_program_is_found_and_raised() {
    let program = env::current_exe().unwrap().display().to_string();
    assert_eq!(find_of(&program), None, "there is none yet");
    assert_eq!(minimised_of(&program), None);
    // As winit has one, in front or behind.
    let tool = TestWindow::new(None, WS_EX_TOOLWINDOW);
    tool.show(SW_SHOWNOACTIVATE);
    assert_eq!(find_of(&program), None, "it is not the window");
    let window = TestWindow::new(None, WINDOW_EX_STYLE(0));
    assert_eq!(find_of(&program), None, "it is hidden");
    window.show(SW_SHOWNOACTIVATE);
    assert_eq!(find_of(&program), Some(window.0));
    assert_eq!(find_of(&program.to_uppercase()), Some(window.0));
    assert_eq!(find_of(&format!("{program}x")), None);
    assert_eq!(find_of(""), None);
    assert_eq!(active_of(&program), None, "it is only shown");

    // One for another file is in front.
    let other = TestWindow::new(None, WINDOW_EX_STYLE(0));
    other.show(SW_SHOWNOACTIVATE);
    assert_eq!((find_of(&program), find_usual_of(&program)), (Some(other.0), None));
    mark(window.0);
    assert_eq!((find_of(&program), find_usual_of(&program)), (Some(window.0), Some(window.0)));
    window.show(SW_HIDE);
    assert_eq!((find_of(&program), find_usual_of(&program)), (Some(other.0), None));
    drop(other);
    window.show(SW_SHOWNOACTIVATE);

    let owned = TestWindow::new(Some(window.0), WINDOW_EX_STYLE(0));
    owned.show(SW_SHOWNOACTIVATE);
    assert_eq!(find_of(&program), Some(window.0), "a dialog is not the window");
    drop(owned);
    window.show(SW_SHOWMINNOACTIVE);
    assert_eq!(find_of(&program), Some(window.0), "minimised");
    check_hidden(&program, &window);
    check_second_look(&program, &window);
    window.show(SW_HIDE);
    assert_eq!(find_of(&program), None);
    check_closed(&program);

    if VARIABLES.iter().all(|name| env::var_os(name).is_none()) {
        println!("skipped: raising takes the focus");
        return;
    }
    // SAFETY: the window belongs to this thread. It can be the active one now.
    unsafe {
        let style: WINDOW_EX_STYLE = WS_EX_LAYERED | WS_EX_TOOLWINDOW;
        SetWindowLongPtrW(window.0, GWL_EXSTYLE, style.0 as isize);
    }
    window.show(SW_MAXIMIZE);
    window.show(SW_MINIMIZE);
    // SAFETY: always allowed.
    let is_minimised = || unsafe { IsIconic(window.0).as_bool() };
    assert!(is_minimised());
    raise(window.0);
    assert!(window.wait(|| !is_minimised()), "it is not restored");
    // SAFETY: always allowed.
    assert!(unsafe { IsZoomed(window.0).as_bool() }, "it was maximised");
    // Windows decides about that. It allows it if the test was just started by hand.
    let is_active = window.wait(|| is_active(window.0));
    println!("active: {is_active}");
    assert_eq!(active_of(&program), is_active.then_some(window.0));
}
