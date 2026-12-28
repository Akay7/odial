//! The windows of the dial. Most of this happens on a desktop of its own that nobody sees, so it
//! does not disturb anyone, and no other window can be in the way. Only the last test shows the
//! dial on the screen for a moment, if somebody is there.
//!
//! Nothing here moves the mouse or presses anything.

#![cfg(target_os = "windows")]

use std::cell::Cell;
use std::panic::resume_unwind;
use std::rc::Rc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, OnceLock};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};
use std::{env, fs};

use odial::config::{Config, Display, Size, Style};
use odial::files;
use odial::scheme::Scheme;
use odial::windows::pipe::{self, Connection, Names, Program};
use odial::windows::presence::{Station, why_away};
use odial::windows::requests::{self, Request};
use odial::windows::scheme;
use odial::windows::session::Computer;
use odial_display::look::Look;
use odial_display::message::{Slice, View};
use odial_display::picture::{Painter, side_at};
use odial_display::place::Place;
use odial_display::platform::{self, OwnArguments};
use odial_display::windows::layers::{Event, Layers, events};
use odial_display::windows::monitor::Monitor;
use odial_display::windows::overlay::{Overlay, Surroundings};
use odial_display::windows::receiver::Receiver;
use odial_display::windows::screen::Screen;
use resvg::tiny_skia::Pixmap;
use serde_json::{Value, json};
use tempfile::TempDir;
use tokio::net::windows::named_pipe::NamedPipeClient;
use tokio::sync::{Mutex, MutexGuard, Notify};
use tokio::time::sleep;
use windows::Win32::Foundation::{GENERIC_ALL, HWND, LPARAM, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{GetDC, GetPixel, ReleaseDC};
use windows::Win32::System::StationsAndDesktops::{
    CreateDesktopW, DESKTOP_CONTROL_FLAGS, HDESK, SetThreadDesktop,
};
use windows::Win32::System::SystemServices::MK_LBUTTON;
use windows::Win32::System::Threading::{
    GetThreadPriority, OpenThread, THREAD_PRIORITY_ABOVE_NORMAL, THREAD_QUERY_LIMITED_INFORMATION,
};
use windows::Win32::UI::HiDpi::{
    DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetProcessDpiAwarenessContext,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DestroyWindow, EnumWindows, FindWindowExW, GUITHREADINFO, GWL_EXSTYLE,
    GetClassNameW, GetForegroundWindow, GetGUIThreadInfo, GetSystemMetrics, GetWindowLongPtrW,
    GetWindowRect, GetWindowThreadProcessId, IsWindowVisible, PostMessageW, SM_CXSCREEN,
    SM_CYSCREEN, SWP_NOACTIVATE, SWP_NOSIZE, SendMessageW, SetWindowPos, WINDOW_EX_STYLE,
    WM_CAPTURECHANGED, WM_DISPLAYCHANGE, WM_DPICHANGED, WM_DWMCOLORIZATIONCOLORCHANGED,
    WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSEMOVE, WM_SETTINGCHANGE, WM_SYSCOLORCHANGE,
    WS_EX_APPWINDOW, WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST,
    WS_EX_TRANSPARENT, WS_POPUP, WS_VISIBLE, WindowFromPoint,
};
use windows::core::{BOOL, HSTRING, Owned, w};

/// Enough to read all fonts of a busy computer from the disk.
const LIMIT: Duration = Duration::from_secs(60);
/// Of the dial from its middle, as a part of the width of the picture.
const RADIUS: f64 = 110.0 / 236.0;

/// One dial at a time.
static TURN: Mutex<()> = Mutex::const_new(());

/// The display as it runs in its program, on a thread.
struct Dial {
    names: Names,
    configuration: Arc<std::sync::Mutex<String>>,
    odial: Connection<NamedPipeClient>,
    thread: Option<JoinHandle<anyhow::Result<()>>>,
    _turn: MutexGuard<'static, ()>,
}

/// What it has on the screen.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Shown {
    picture: HWND,
    disc: HWND,
    /// The place of both.
    at: RECT,
}

impl Dial {
    /// On the desktop that nobody sees. `None` if this computer has nothing like that.
    async fn hidden(configuration: &str) -> Option<Self> {
        let Some(desktop) = own_desktop() else {
            eprintln!("skipped: no desktop");
            return None;
        };
        Some(Self::start(Some(desktop), configuration, None).await)
    }

    /// `place` is where it was dragged to before.
    async fn start(desktop: Option<isize>, configuration: &str, place: Option<&str>) -> Self {
        static COUNT: AtomicU32 = AtomicU32::new(0);
        let turn = TURN.lock().await;
        let file = folder().join("odial/display-place");
        let _ = fs::remove_file(&file);
        if let Some(place) = place {
            fs::write(&file, place).unwrap();
        }
        let number = COUNT.fetch_add(1, Ordering::Relaxed);
        let prefix = format!("odial-test-window-{}-{number}", std::process::id());
        let names = Names { prefix, ..Names::own().unwrap() };
        let configuration = Arc::new(std::sync::Mutex::new(configuration.to_owned()));
        let text = configuration.clone();
        let load = move || Ok(Config::parse(&text.lock().unwrap())?);
        let requests = Receiver::listen_on(&names);
        let run = move || {
            move_to(desktop);
            platform::run(OwnArguments {}, load()?.display, requests, load)
        };
        let thread = Some(thread::spawn(run));
        move_to(desktop);
        let pipe = pipe::connect(&names, Program::Display).await.unwrap();
        Self { names, configuration, odial: Connection::new(pipe, 1000), thread, _turn: turn }
    }

    async fn send(&mut self, message: Value) {
        self.odial.write(&message).await.unwrap();
    }

    async fn reload(&mut self, configuration: &str) {
        *self.configuration.lock().unwrap() = configuration.into();
        self.send(json!({"type": "reload"})).await;
        assert!(self.odial.read().await.unwrap().is_some(), "no answer");
    }

    /// The menu with its first part selected.
    async fn open(&mut self) {
        self.send(json!({"enabled": true, "titles": TITLES, "icons": [], "selected": 0})).await;
    }

    async fn close(&mut self) {
        self.send(json!({"enabled": false})).await;
        until("the dial leaves the screen", || windows().is_empty().then_some(())).await;
    }

    fn shown(&self) -> Option<Shown> {
        let has_ended = self.thread.as_ref().is_some_and(JoinHandle::is_finished);
        assert!(!has_ended, "the display has ended");
        let [picture, disc] = windows()[..] else { return None };
        (place(picture) == place(disc)).then_some(Shown { picture, disc, at: place(disc) })
    }

    async fn appears(&self) -> Shown {
        until("the dial appears", || self.shown()).await
    }
}

impl Drop for Dial {
    fn drop(&mut self) {
        let Some(thread) = self.thread.take() else { return };
        let names = self.names.clone();
        // A runtime cannot wait inside another one.
        let stopping = thread::spawn(move || {
            let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build()?;
            runtime.block_on(requests::ask(&names, Program::Display, &Request::Stop))
        });
        if stopping.join().is_ok_and(|result| result.is_ok()) {
            let _ = thread.join();
        }
    }
}

/// Without texts in the ring, which would be where the colour is looked at.
const TITLES: [Option<&str>; 4] = [Some(""), None, None, None];

/// In the ring at 45 degrees, from the corner of a picture with this side.
fn selected_part(side: i32) -> (i32, i32) {
    let (middle, way) = (f64::from(side) / 2.0, f64::from(side) * RADIUS * 0.83 * 0.5f64.sqrt());
    ((middle + way) as i32, (middle - way) as i32)
}

/// In the corner, where it is least in the way.
fn configuration(style: Style, size: Size) -> String {
    let (style, size) = (style.name(), size.name());
    format!("[display]\nstyle = \"{style}\"\nsize = \"{size}\"\nposition = \"bottom-right\"\n")
}

async fn until<T>(what: &str, look: impl Fn() -> Option<T>) -> T {
    let start = Instant::now();
    loop {
        if let Some(found) = look() {
            return found;
        }
        assert!(start.elapsed() < LIMIT, "it does not happen that {what}");
        sleep(Duration::from_millis(5)).await;
    }
}

/// Instead of the one where the user's dial remembers its place.
fn folder() -> &'static std::path::Path {
    static FOLDER: OnceLock<TempDir> = OnceLock::new();
    let folder = FOLDER.get_or_init(|| {
        let folder = tempfile::tempdir().unwrap();
        fs::create_dir(folder.path().join("odial")).unwrap();
        // SAFETY: this is always allowed on Windows.
        unsafe { env::set_var("LOCALAPPDATA", folder.path()) };
        // SAFETY: always allowed. The tests count in pixels, like the display.
        unsafe { SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) }
            .unwrap();
        folder
    });
    folder.path()
}

/// Beside the one of the user, and never on the screen. It is gone when the tests end.
fn own_desktop() -> Option<isize> {
    static DESKTOP: OnceLock<Option<isize>> = OnceLock::new();
    *DESKTOP.get_or_init(|| {
        let name = HSTRING::from(format!("odial-test-{}", std::process::id()));
        let flags = DESKTOP_CONTROL_FLAGS(0);
        // SAFETY: the name lives longer than the call.
        let desktop = unsafe { CreateDesktopW(&name, None, None, flags, GENERIC_ALL.0, None) };
        desktop.inspect_err(|error| eprintln!("{error}")).ok().map(|desktop| desktop.0 as isize)
    })
}

/// Lets this thread see and make windows there.
fn move_to(desktop: Option<isize>) {
    if let Some(desktop) = desktop {
        // SAFETY: the desktop is never closed. It fails if the thread has windows already.
        unsafe { SetThreadDesktop(HDESK(desktop as _)) }.unwrap();
    }
}

/// Calls `check` on a thread of the desktop that nobody sees, without another dial there.
fn on_own_desktop(check: impl FnOnce() + Send + 'static) {
    let Some(desktop) = own_desktop() else {
        eprintln!("skipped: no desktop");
        return;
    };
    let _turn = TURN.blocking_lock();
    let _ = fs::remove_file(folder().join("odial/display-place"));
    let run = move || {
        move_to(Some(desktop));
        check();
    };
    if let Err(panic) = thread::spawn(run).join() {
        resume_unwind(panic);
    }
}

/// Those of the dial that can be seen on this desktop, from front to back.
fn windows() -> Vec<HWND> {
    extern "system" fn add(window: HWND, list: LPARAM) -> BOOL {
        // SAFETY: it is the list below, which only this uses now.
        unsafe { &mut *(list.0 as *mut Vec<HWND>) }.push(window);
        true.into()
    }
    let mut windows = Vec::<HWND>::new();
    // SAFETY: the list lives longer than the call, which fails if there are no windows at all.
    let _ = unsafe { EnumWindows(Some(add), LPARAM(&raw mut windows as isize)) };
    windows.retain(|window| {
        let mut class = [0; 32];
        // SAFETY: always allowed, and it writes at most as much as there is room.
        let length = unsafe { GetClassNameW(*window, &mut class) };
        let class = String::from_utf16_lossy(&class[..length as usize]);
        // SAFETY: always allowed.
        let is_visible = unsafe { IsWindowVisible(*window) }.as_bool();
        is_visible && class == "odial-display" && owner(*window).0 == std::process::id()
    });
    windows
}

/// The process and the thread of a window.
fn owner(window: HWND) -> (u32, u32) {
    let mut process = 0;
    // SAFETY: only the number is written.
    let thread = unsafe { GetWindowThreadProcessId(window, Some(&mut process)) };
    (process, thread)
}

/// What the thread that has this window knows, such as its active window. The one of the whole
/// desktop is only known while that is on the screen.
fn beside(window: HWND) -> GUITHREADINFO {
    let size = size_of::<GUITHREADINFO>() as u32;
    let mut info = GUITHREADINFO { cbSize: size, ..Default::default() };
    // SAFETY: only `info` is written to, which has its size.
    unsafe { GetGUIThreadInfo(owner(window).1, &mut info) }.unwrap();
    info
}

fn place(window: HWND) -> RECT {
    let mut place = RECT::default();
    // SAFETY: only `place` is written to. It stays empty if the window is gone.
    let _ = unsafe { GetWindowRect(window, &mut place) };
    place
}

fn style_of(window: HWND) -> WINDOW_EX_STYLE {
    // SAFETY: always allowed.
    WINDOW_EX_STYLE(unsafe { GetWindowLongPtrW(window, GWL_EXSTYLE) } as u32)
}

/// Which window a click there would reach.
fn below(x: f64, y: f64) -> HWND {
    // SAFETY: always allowed.
    unsafe { WindowFromPoint(POINT { x: x.round() as i32, y: y.round() as i32 }) }
}

#[tokio::test]
async fn only_the_circle_takes_clicks_and_never_the_focus() {
    let Some(mut dial) = Dial::hidden("").await else { return };
    for style in Style::LOOKS {
        for size in Size::ALL {
            let name = format!("{style:?} {size:?}");
            dial.reload(&configuration(style, size)).await;
            dial.open().await;
            let shown = dial.appears().await;
            assert_eq!(beside(shown.disc).hwndActive, HWND::default(), "{name} is active");

            let screen = Monitor::of(Some(shown.disc)).screen().unwrap();
            let RECT { left, top, right, bottom } = shown.at;
            let side = side_at(Look::of(style, size, || None).size, screen.scale) as i32;
            assert_eq!((right - left, bottom - top), (side, side), "{name}");
            for window in [shown.picture, shown.disc] {
                let style = style_of(window);
                // Without the taskbar, there is no Alt + Tab either.
                let wanted = WS_EX_LAYERED | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW | WS_EX_TOPMOST;
                assert!(style.contains(wanted) && !style.contains(WS_EX_APPWINDOW), "{style:?}");
            }
            assert!(style_of(shown.picture).contains(WS_EX_TRANSPARENT));

            let (x, y) = (f64::from(left + right) / 2.0, f64::from(top + bottom) / 2.0);
            assert_eq!(below(x, y), shown.disc, "the middle, {name}");
            let is_own = |window| [shown.disc, shown.picture].contains(&window);
            for angle in (0..360).step_by(15) {
                let (sin, cos) = f64::from(angle).to_radians().sin_cos();
                let at = |part: f64| {
                    let way = f64::from(side) * RADIUS * part;
                    below(x + way * sin, y - way * cos)
                };
                // The ring is empty in some styles.
                assert_eq!(at(0.75), shown.disc, "the ring at {angle}, {name}");
                assert_eq!(at(0.98), shown.disc, "the edge at {angle}, {name}");
                assert!(!is_own(at(1.04)), "the shadow at {angle}, {name}");
            }
            for (x, y) in [(left, top), (right - 1, top), (left, bottom - 1)] {
                assert!(!is_own(below(x.into(), y.into())), "a corner, {name}");
            }
            dial.close().await;
            assert!(!is_own(below(x, y)), "it is hidden, {name}");
        }
    }
}

#[tokio::test]
async fn a_dial_that_is_shown_follows_the_configuration() {
    let Some(mut dial) = Dial::hidden(&configuration(Style::Light, Size::Normal)).await else {
        return;
    };
    dial.open().await;
    let first = dial.appears().await;
    let screen = Monitor::of(Some(first.disc)).screen().unwrap();
    dial.reload(&configuration(Style::Kde, Size::Compact)).await;
    let side = side_at(Look::of(Style::Light, Size::Compact, || None).size, screen.scale) as i32;
    let smaller = until("the dial is smaller", || {
        dial.shown().filter(|shown| shown.at.right - shown.at.left == side)
    });
    let smaller = smaller.await;
    assert_eq!((smaller.picture, smaller.disc), (first.picture, first.disc), "still the same");
    // It keeps its distance from the corner.
    let gap = |shown: &Shown| (screen.free[2] - shown.at.right, screen.free[3] - shown.at.bottom);
    let (one, other) = (gap(&first), gap(&smaller));
    assert!(one.0.abs_diff(other.0) <= 2 && one.1.abs_diff(other.1) <= 2, "{one:?} {other:?}");

    // A mistake in the file changes nothing.
    dial.reload("[display]\nmargin = 9999").await;
    sleep(Duration::from_millis(200)).await;
    assert_eq!(dial.shown(), Some(smaller));

    dial.reload("[display]\nshow = false").await;
    until("the dial is switched off", || windows().is_empty().then_some(())).await;
    dial.open().await;
    sleep(Duration::from_millis(200)).await;
    assert_eq!(windows(), []);
    // It is open all the time for odial, so it comes back.
    dial.reload(&configuration(Style::Light, Size::Compact)).await;
    dial.appears().await;
}

#[tokio::test]
async fn it_appears_where_it_was_dragged_to() {
    let Some(desktop) = own_desktop() else { return };
    let mut dial = Dial::start(Some(desktop), "", Some("31 40\n")).await;
    dial.open().await;
    let shown = dial.appears().await;
    // Nothing is active on this desktop.
    let monitor = Monitor::of(None);
    assert_eq!(Monitor::of(Some(shown.disc)), monitor);
    let corner = monitor.screen().unwrap().corner(Place { x: 31, y: 40 }, 0);
    assert_eq!((shown.at.left, shown.at.top), corner);
}

#[tokio::test]
async fn it_leaves_the_screen_with_odial_and_ends_when_asked() {
    let Some(mut dial) = Dial::hidden(&configuration(Style::Dusk, Size::Compact)).await else {
        return;
    };
    dial.open().await;
    let shown = dial.appears().await;
    dial.send(json!({"type": "stop"})).await;
    let thread = dial.thread.take().unwrap();
    until("the display ends", || thread.is_finished().then_some(())).await;
    thread.join().unwrap().unwrap();
    assert_eq!(windows(), []);
    assert_eq!(place(shown.disc), RECT::default(), "the window is gone");
}

/// Those of the test itself: nobody clicks here. The mouse can be moved meanwhile, and then it was
/// no click, so this tries again.
#[tokio::test]
async fn a_click_opens_the_settings() {
    // It is missing, so no window opens, but the lock for it comes first.
    assert!(!odial::windows::started::settings_program().exists(), "a real window would open");
    let Some(mut dial) = Dial::hidden("").await else { return };
    let lock = files::settings_lock();
    assert!(lock.starts_with(folder()));
    let _ = fs::remove_file(&lock);
    dial.open().await;
    let shown = dial.appears().await;
    let tries = Cell::new(0);
    until("the settings are opened", || {
        if tries.replace(tries.get() + 1) % 100 == 0 {
            for message in [WM_LBUTTONDOWN, WM_LBUTTONUP] {
                // SAFETY: it only takes numbers.
                unsafe { PostMessageW(Some(shown.disc), message, WPARAM(0), LPARAM(0)) }.unwrap();
            }
        }
        lock.exists().then_some(())
    })
    .await;
    assert_eq!(dial.shown(), Some(shown), "it goes on");
    until("the lock is free again", || (!files::is_settings_open(&lock)).then_some(())).await;
}

#[test]
fn settings_that_are_used_stay_above_a_dial_that_appears() {
    on_own_desktop(|| {
        let style = WS_EX_TOPMOST | WS_EX_TOOLWINDOW;
        let kind = WS_POPUP | WS_VISIBLE;
        let name = w!("the settings");
        // SAFETY: the texts live for ever. The window ends with its thread.
        let settings = unsafe {
            CreateWindowExW(style, w!("STATIC"), name, kind, 0, 0, 9, 9, None, None, None, None)
        }
        .unwrap();
        let mut layers = Layers::new().unwrap();
        let view = View::Function { title: "a".into(), value: None, unit: None };
        let look = Look::of(Style::Light, Size::Compact, || None);
        let picture = Painter::new().paint(&view, &look, 1.0);
        for active in [None, Some(settings), None] {
            layers.show(&picture, (0, 0), || active).unwrap();
            let [above, disc] = windows()[..] else { panic!("no dial") };
            let place = |window| {
                let mut at = HWND::default();
                let mut place = 0;
                // SAFETY: always allowed. It fails behind the last one.
                while let Ok(next) = unsafe { FindWindowExW(None, Some(at), None, None) } {
                    if next == window {
                        return place;
                    }
                    (at, place) = (next, place + 1);
                }
                panic!("it is gone")
            };
            let is_settings_first = place(settings) < place(above) && place(above) < place(disc);
            assert_eq!(is_settings_first, active.is_some());
            assert!(style_of(settings).contains(WS_EX_TOPMOST), "both are");
            assert!(style_of(disc).contains(WS_EX_TOPMOST), "both are");
            layers.hide();
        }
    });
}

/// With a title, so that it is not only the same as another one.
fn function() -> View {
    View::Function { title: "a".into(), value: None, unit: None }
}

/// The windows of the only dial on this desktop, if it is there.
fn on_screen() -> Option<Shown> {
    match windows()[..] {
        [] => None,
        [picture, disc] => {
            assert_eq!(place(picture), place(disc));
            Some(Shown { picture, disc, at: place(disc) })
        }
        _ => panic!("only one of the two windows is there"),
    }
}

/// Sends a message, and lets the dial act on it as its program does. Windows never puts these
/// into the queue, so it cannot be posted.
fn tell(overlay: &mut Overlay, window: HWND, id: u32) {
    // What the test has led to before.
    drop(events());
    // SAFETY: the window belongs to this thread, and does not use the numbers.
    unsafe { SendMessageW(window, id, None, None) };
    let events = events();
    assert_eq!(events, [Event::Changed]);
    events.into_iter().for_each(|event| overlay.handle(event));
}

const CHANGES: [u32; 5] = [
    WM_DISPLAYCHANGE,
    WM_DPICHANGED,
    WM_SETTINGCHANGE,
    WM_DWMCOLORIZATIONCOLORCHANGED,
    WM_SYSCOLORCHANGE,
];

/// The mouse of the user stays where it is: the dial is only told about another one.
#[test]
fn the_dial_follows_the_mouse_while_the_button_is_down() {
    on_own_desktop(|| {
        let screen = Screen { free: [10, 20, 1210, 920], scale: 1.5 };
        let start = || {
            let surroundings =
                Surroundings { screen: Box::new(move |_| Some(screen)), ..Default::default() };
            let mut overlay = Overlay::new(Display::default(), surroundings).unwrap();
            overlay.show(function());
            overlay
        };
        let mut overlay = start();
        let first = on_screen().unwrap();
        let mouse = (first.at.left + 90, first.at.top + 200);
        overlay.handle(Event::Moved((mouse.0 + 50, mouse.1)));
        assert_eq!(on_screen(), Some(first), "nobody has pressed");

        overlay.handle(Event::Pressed(mouse));
        assert_eq!(beside(first.disc).hwndCapture, first.disc, "it has the mouse");
        overlay.handle(Event::Moved((mouse.0 + 3, mouse.1 - 3)));
        assert_eq!(on_screen(), Some(first), "it may still be a click");
        overlay.handle(Event::Moved((mouse.0 + 60, mouse.1 - 90)));
        let moved = on_screen().unwrap();
        let way = (moved.at.left - first.at.left, moved.at.top - first.at.top);
        assert_eq!(way, (60, -90), "both are whole points");
        overlay.handle(Event::Released((mouse.0 + 5000, mouse.1)));
        let end = on_screen().unwrap();
        assert_eq!((end.at.right, end.at.top), (screen.free[2], first.at.top), "at the edge");
        assert_eq!(beside(first.disc).hwndCapture, HWND::default());
        overlay.handle(Event::Moved(mouse));
        assert_eq!(on_screen(), Some(end), "the button is up again");

        drop(overlay);
        assert_eq!(on_screen(), None);
        let _overlay = start();
        assert_eq!(on_screen().unwrap().at, end.at, "at the next start");
    });
}

#[test]
fn a_dial_that_is_shown_follows_its_screen() {
    on_own_desktop(|| {
        let first = Screen { free: [0, 0, 1000, 700], scale: 1.0 };
        let screen = Rc::new(Cell::new(Some(first)));
        let now = screen.clone();
        let surroundings =
            Surroundings { screen: Box::new(move |_| now.get()), ..Default::default() };
        let mut overlay = Overlay::new(Display::default(), surroundings).unwrap();
        overlay.show(function());
        let shown = on_screen().unwrap();
        for (step, message) in (1..).zip(CHANGES) {
            overlay.handle(Event::Pressed((500, 350)));
            assert_eq!(beside(shown.disc).hwndCapture, shown.disc);
            let scale = 1.0 + f64::from(step) / 4.0;
            screen.set(Some(Screen { free: [0, 0, 1000, 700 - step], scale }));
            tell(&mut overlay, shown.disc, message);
            let RECT { left, top, right, bottom } = on_screen().unwrap().at;
            let side = side_at(236, scale) as i32;
            assert_eq!((right - left, bottom - top), (side, side), "{message:#x}");
            // In the middle, apart from the rounding to points.
            let off = (left + right - 1000, top + bottom - 700 + step);
            assert!(off.0.abs() <= 4 && off.1.abs() <= 4, "{off:?} at {scale}");
            assert_eq!(beside(shown.disc).hwndCapture, HWND::default(), "it was another place");
        }

        // For a moment, there may be no screen at all.
        screen.set(None);
        tell(&mut overlay, shown.disc, WM_DISPLAYCHANGE);
        assert_eq!(on_screen(), None, "without a screen, there is no place for it");
        screen.set(Some(first));
        tell(&mut overlay, shown.disc, WM_DISPLAYCHANGE);
        assert_eq!(on_screen(), Some(shown), "it is back");
        overlay.show(View::Off);
        tell(&mut overlay, shown.disc, WM_DISPLAYCHANGE);
        assert_eq!(on_screen(), None, "it stays off");
    });
}

#[test]
fn a_dial_that_is_shown_follows_the_colours() {
    on_own_desktop(|| {
        let scheme = Rc::new(Cell::new(Scheme::BREEZE_DARK));
        let now = scheme.clone();
        let surroundings =
            Surroundings { scheme: Box::new(move || Some(now.get())), ..Default::default() };
        let display = Display { style: Style::DESKTOP, ..Default::default() };
        let mut overlay = Overlay::new(display, surroundings).unwrap();
        overlay.show(function());
        let shown = on_screen().unwrap();
        let mut is_drawn_after = |message| {
            // Nobody can read the picture here, but a new one is always put at the right place.
            // SAFETY: the window belongs to this thread.
            unsafe { SetWindowPos(shown.picture, None, 1, 1, 0, 0, SWP_NOSIZE | SWP_NOACTIVATE) }
                .unwrap();
            tell(&mut overlay, shown.disc, message);
            place(shown.picture) == shown.at
        };
        for message in CHANGES {
            assert!(!is_drawn_after(message), "nothing has changed");
            for next in [Scheme::BREEZE_LIGHT, Scheme::BREEZE_DARK] {
                scheme.set(next);
                assert!(is_drawn_after(message), "{message:#x}");
                assert!(!is_drawn_after(message), "it has these colours already");
            }
        }
    });
}

/// Otherwise the dial would follow the mouse until the next click, and take that.
#[tokio::test]
async fn it_only_has_the_mouse_while_the_button_is_down() {
    let Some(mut dial) = Dial::hidden("").await else { return };
    dial.open().await;
    let disc = dial.appears().await.disc;
    let post = |id, buttons| {
        // SAFETY: it only takes numbers.
        unsafe { PostMessageW(Some(disc), id, WPARAM(buttons), LPARAM(0)) }.unwrap();
    };
    let has_mouse = || beside(disc).hwndCapture == disc;
    let press = || async {
        // With the button in both messages, as Windows does it.
        post(WM_LBUTTONDOWN, MK_LBUTTON.0 as usize);
        post(WM_MOUSEMOVE, MK_LBUTTON.0 as usize);
        until("the dial has the mouse", || has_mouse().then_some(())).await;
        sleep(Duration::from_millis(50)).await;
        assert!(has_mouse(), "the button is still down");
    };
    let is_free = || until("the mouse is free", || (!has_mouse()).then_some(()));

    press().await;
    // The button went up while another window had the mouse.
    post(WM_MOUSEMOVE, 0);
    is_free().await;
    press().await;
    // This one is only sent, so the program has to notice it without a message in the queue.
    // SAFETY: the window does not use the numbers.
    unsafe { SendMessageW(disc, WM_CAPTURECHANGED, None, None) };
    is_free().await;
    press().await;
    dial.close().await;
    is_free().await;
}

/// Others may use all processors, and the dial would be late then.
#[tokio::test]
async fn it_does_not_wait_behind_busy_programs() {
    let Some(mut dial) = Dial::hidden("").await else { return };
    dial.open().await;
    let thread = owner(dial.appears().await.disc).1;
    // SAFETY: the number is of a thread that runs. The handle is closed at the end.
    let priority = unsafe {
        let thread = OpenThread(THREAD_QUERY_LIMITED_INFORMATION, false, thread).unwrap();
        GetThreadPriority(*Owned::new(thread))
    };
    assert_eq!(priority, THREAD_PRIORITY_ABOVE_NORMAL.0);
}

#[test]
fn every_picture_is_drawn_with_its_disc_or_not_at_all() {
    on_own_desktop(|| {
        let mut layers = Layers::new().unwrap();
        let picture = |side| Pixmap::new(side, side).unwrap();
        for (side, x, y) in [(200, 0, 0), (200, 300, 40), (260, 300, 40), (260, 10, 5)] {
            layers.show(&picture(side), (x, y), || None).unwrap();
            let shown = on_screen().unwrap();
            let end = (x + side as i32, y + side as i32);
            assert_eq!(shown.at, RECT { left: x, top: y, right: end.0, bottom: end.1 });
            let radius = f64::from(side) * RADIUS;
            let at = |part: f64| {
                let middle = f64::from(side) / 2.0;
                below(f64::from(x) + middle + radius * part, f64::from(y) + middle)
            };
            assert_eq!([at(0.0), at(0.97), at(-0.97)], [shown.disc; 3]);
            assert_ne!(at(1.04), shown.disc);
        }
        // Without its window, the next picture cannot be drawn.
        // SAFETY: it belongs to this thread.
        unsafe { DestroyWindow(on_screen().unwrap().picture) }.unwrap();
        assert!(layers.show(&picture(260), (0, 0), || None).is_err());
        assert_eq!(windows(), [], "a disc without a picture takes clicks");
    });
}

/// What can be seen there, also from other programs.
fn colour_at(x: i32, y: i32) -> [u8; 3] {
    // SAFETY: the whole screen can always be read, and is given back once.
    let colour = unsafe {
        let screen = GetDC(None);
        let colour = GetPixel(screen, x, y);
        ReleaseDC(None, screen);
        colour
    };
    let [red, green, blue, _] = colour.0.to_le_bytes();
    [red, green, blue]
}

/// Whether nothing at all can be seen on the main screen. Windows switches it off after a while,
/// without locking it.
fn is_dark() -> bool {
    // SAFETY: always allowed.
    let (width, height) = unsafe { (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN)) };
    let part = |whole: i32, number: i32| whole * (2 * number + 1) / 16;
    (0..64).all(|spot| colour_at(part(width, spot % 8), part(height, spot / 8)) == [0; 3])
}

/// The colour of the selected part, as the style wants it.
fn expected(painter: &Painter, style: Style, size: Size, scale: f64) -> [u8; 3] {
    let look = Look::of(style, size, scheme::chosen);
    let slices = TITLES.map(|title| Slice { title: title.map(Into::into), icon: None }).into();
    let picture = painter.paint(
        &View::Menu { slices, selected: Some(0), keys: Vec::new(), key: None },
        &look,
        scale,
    );
    let (x, y) = selected_part(picture.width() as i32);
    let pixel = picture.pixel(x as u32, y as u32).unwrap();
    assert_eq!(pixel.alpha(), 255, "nothing behind it can be seen");
    [pixel.red(), pixel.green(), pixel.blue()]
}

/// On the real screen, for about a second.
#[tokio::test]
async fn it_can_be_seen_on_the_screen_that_is_used() {
    let facts = Computer::new(Arc::new(Notify::new())).and_then(|mut computer| computer.facts());
    let reason = facts.as_ref().map_or(Some("Windows does not say who is there"), why_away);
    if let Some(reason) = reason {
        eprintln!("skipped: {reason}");
        return;
    }
    let painter = Painter::new();
    let mut dial = Dial::start(None, &configuration(Style::Light, Size::Compact), None).await;
    let screen_in_use = Monitor::active();
    dial.open().await;
    let shown = dial.appears().await;
    if Monitor::active() == screen_in_use {
        assert_eq!(Monitor::of(Some(shown.disc)), screen_in_use);
    }
    let scale = Monitor::of(Some(shown.disc)).screen().unwrap().scale;
    for style in [Style::Light, Style::Dusk, Style::DESKTOP] {
        dial.reload(&configuration(style, Size::Compact)).await;
        let expected = expected(&painter, style, Size::Compact, scale);
        let (x, y) = selected_part(shown.at.right - shown.at.left);
        let (x, y) = (shown.at.left + x, shown.at.top + y);
        let start = Instant::now();
        let is_seen = until(&format!("the dial is {style:?}, {expected:?}"), || {
            let seen = colour_at(x, y);
            let is_it = seen.iter().zip(expected).all(|(one, other)| one.abs_diff(other) <= 2);
            // Not at once, because the desktop itself can be black.
            let is_off = || start.elapsed() > Duration::from_secs(5) && is_dark();
            if is_it { Some(true) } else { is_off().then_some(false) }
        })
        .await;
        if !is_seen {
            eprintln!("skipped: the screen is off");
            return;
        }
        // SAFETY: always allowed.
        let active = unsafe { GetForegroundWindow() };
        assert_ne!(owner(active).0, std::process::id(), "it has taken the focus");
    }
}
