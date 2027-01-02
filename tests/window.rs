//! What the configuration sees of the windows of Windows.

#![cfg(target_os = "windows")]

use std::sync::Arc;
use std::sync::atomic::{AtomicIsize, Ordering::Relaxed};
use std::sync::mpsc::{self, Receiver};
use std::time::{Duration, Instant};

use odial::config::{Active, Config, Menu, Window};
use odial::windows::events::{self, Events};
use odial::windows::messages::{Kind, Message, MessageThread};
use odial::windows::window::{self, LOOK_LIMIT, Seen, describe};
use tokio::sync::watch;
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::Storage::EnhancedStorage::PKEY_AppUserModel_ID;
use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx};
use windows::Win32::UI::Accessibility::NotifyWinEvent;
use windows::Win32::UI::Shell::PropertiesSystem::{IPropertyStore, SHGetPropertyStoreForWindow};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, EVENT_OBJECT_NAMECHANGE, EVENT_SYSTEM_MINIMIZESTART, MSG,
    OBJID_WINDOW, PM_NOREMOVE, PeekMessageW, RegisterClassW, SetWindowTextW, WINDOW_EX_STYLE,
    WNDCLASSW, WS_POPUP,
};
use windows::core::{HSTRING, w};

const PATIENCE: Duration = Duration::from_secs(5);
const SETTINGS: &str = r"C:\Program Files\odial\odial-settings.exe";
const FRAME: &str = "ApplicationFrameWindow";

fn seen(kind: &str, executable: &str, id: &str) -> Seen {
    Seen {
        title: "A title".into(),
        kind: kind.into(),
        executable: executable.into(),
        id: id.into(),
    }
}

fn described(kind: &str, executable: &str, id: &str) -> Window {
    describe(&seen(kind, executable, id), SETTINGS).expect("taken for the settings")
}

// The rules

#[test]
fn the_class_is_the_program_and_the_application_id() {
    let firefox = r"C:\Program Files\Mozilla Firefox\firefox.exe";
    let expected = Window {
        class: "firefox 308046B0AF4A39CB".into(),
        executable: firefox.into(),
        title: "A title".into(),
    };
    assert_eq!(described("MozillaWindowClass", firefox, "308046B0AF4A39CB"), expected);

    let code = r"C:\Programs\Microsoft VS Code\Code.EXE";
    let window = described("Chrome_WidgetWin_1", code, "");
    assert_eq!((window.class.as_str(), window.executable.as_str()), ("Code", code));
    // A name can have dots of its own.
    assert_eq!(described("x", r"C:\python3.12.exe", "").class, "python3.12");
    assert_eq!(described("x", r"C:\screen.scr", "").class, "screen.scr");
}

#[test]
fn a_configuration_from_linux_finds_firefox() {
    let config = "[[app]]\nmatch = [\"firefox\"]\n[[app.function]]\ntitle = \"Tabs\"\nclockwise = { scroll = 1 }\n";
    let config = Config::parse(config).unwrap();
    let firefox = r"C:\Program Files\Mozilla Firefox\firefox.exe";
    let window = described("MozillaWindowClass", firefox, "308046B0AF4A39CB");
    assert_eq!(config.menu_for(&window), Menu::App(0));
    let editor = described("Notepad", r"C:\Windows\System32\notepad.exe", "");
    assert_eq!(config.menu_for(&editor), Menu::Others);
}

#[test]
fn what_windows_does_not_tell_is_empty() {
    let window = described("x", "", "Some.App");
    assert_eq!((window.class.as_str(), window.executable.as_str()), ("Some.App", ""));
    assert_eq!(window.title, "A title");
    assert_eq!(described("x", "", "").class, "");
}

#[test]
fn an_app_in_a_frame_counts_as_itself() {
    let app = r"C:\Program Files\WindowsApps\Some.Clock_1.0_x64__abc\Time.exe";
    let clock = seen(FRAME, app, "Some.Clock_abc!App");
    assert!(!clock.is_waiting());
    assert_eq!(describe(&clock, SETTINGS).unwrap().class, "Time Some.Clock_abc!App");

    let starting = seen(FRAME, "", "Some.Clock_abc!App");
    assert!(starting.is_waiting(), "the app is not there yet");
    let window = describe(&starting, SETTINGS).unwrap();
    assert_eq!((window.class.as_str(), window.executable.as_str()), ("Some.Clock_abc!App", ""));
    assert!(!seen("x", "", "").is_waiting(), "others do not change");
}

#[test]
fn only_the_windows_of_the_file_explorer_count_as_the_explorer() {
    for explorer in [r"C:\Windows\explorer.exe", r"C:\WINDOWS\Explorer.EXE"] {
        let window = described("CabinetWClass", explorer, "Microsoft.Windows.Explorer");
        assert!(window.class.to_lowercase().starts_with("explorer "), "{window:?}");
        for own in ["Progman", "WorkerW", "Shell_TrayWnd", "Shell_SecondaryTrayWnd"] {
            assert_eq!(described(own, explorer, ""), Window::default(), "{own}");
        }
    }
    let other = described("Progman", r"C:\Tools\explorer.exe.exe", "");
    assert_eq!(other.class, "explorer.exe");
}

#[test]
fn the_start_menu_and_the_search_are_no_programs() {
    let apps = r"C:\Windows\SystemApps\";
    for program in
        [r"MicrosoftWindows.Client.CBS_cw5n1h2txyewy\SearchHost.exe", r"ShellExperienceHost.exe"]
    {
        let own = format!("{apps}{program}");
        for path in [own.clone(), own.to_uppercase()] {
            assert_eq!(described("Windows.UI.Core.CoreWindow", &path, "x"), Window::default());
        }
    }
    let settings = r"C:\Windows\ImmersiveControlPanel\SystemSettings.exe";
    assert_eq!(described(FRAME, settings, "").class, "SystemSettings");
    assert_eq!(described("x", r"D:\SystemApps\mine.exe", "").class, "mine");
}

#[test]
fn only_the_settings_window_beside_odial_is_the_one_of_odial() {
    for own in [SETTINGS.to_owned(), SETTINGS.to_uppercase()] {
        assert_eq!(describe(&seen("x", &own, ""), SETTINGS), None);
    }
    let other = r"C:\Other\odial-settings.exe";
    assert_eq!(described("x", other, "").class, "odial-settings");
    assert_eq!(described("x", "", "").class, "", "also not one that nobody knows");
    assert_eq!(describe(&seen("x", "", ""), "").unwrap().class, "");
}

// Reading them

/// An invisible window on a thread of its own, which can change its title.
fn window_named(title: &str, id: Option<&str>) -> MessageThread {
    let (title, id) = (HSTRING::from(title), id.map(str::to_owned));
    let setup = move |window| {
        // SAFETY: the window belongs to this thread, and all texts live long enough.
        unsafe {
            SetWindowTextW(window, &title)?;
            if let Some(id) = id {
                CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()?;
                let properties: IPropertyStore = SHGetPropertyStoreForWindow(window)?;
                properties.SetValue(&PKEY_AppUserModel_ID, &id.as_str().into())?;
            }
        }
        Ok(())
    };
    MessageThread::start("a window", Kind::TopLevel, setup, |(), _| None).unwrap()
}

#[test]
fn title_id_and_program_of_a_window_can_be_read() {
    // SAFETY: always allowed, and this thread ends soon.
    unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) }.unwrap();
    let own = std::env::current_exe().unwrap().display().to_string();
    let named = window_named("Übung – 1", Some("odial.test"));
    let seen = window::read(named.window());
    assert_eq!((seen.title.as_str(), seen.id.as_str()), ("Übung – 1", "odial.test"));
    // Windows gives the letter of the drive as it likes.
    assert!(seen.executable.eq_ignore_ascii_case(&own), "{} and {own}", seen.executable);
    assert!(!seen.kind.is_empty());

    let plain = window_named("", None);
    let seen = window::read(plain.window());
    assert_eq!((seen.title.as_str(), seen.id.as_str()), ("", ""));
}

#[test]
fn a_window_that_is_gone_has_nothing() {
    let named = window_named("gone", None);
    let window = named.window();
    drop(named);
    assert_eq!(window::read(window), Seen::default());
}

// Following them

/// Reports whenever there is news about a window, and whether that is more than a title.
fn news_of(window: HWND, event: u32) -> (MessageThread, Receiver<bool>) {
    let (reports, received) = mpsc::channel();
    let window = window.0 as isize;
    let setup = move |own| Ok((Events::of(own, event, HWND(window as _))?, reports));
    let thread = MessageThread::start("news", Kind::MessageOnly, setup, |(_, reports), message| {
        if message.id == events::NEWS {
            let _ = reports.send(events::seen());
        }
        None
    });
    (thread.unwrap(), received)
}

fn rename(window: HWND, title: &str) {
    // SAFETY: the window exists, and its thread answers.
    unsafe { SetWindowTextW(window, &HSTRING::from(title)) }.unwrap();
}

extern "system" fn usual(window: HWND, id: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    // SAFETY: these are the arguments that Windows has passed.
    unsafe { DefWindowProcW(window, id, wparam, lparam) }
}

/// Two invisible windows of the same thread.
fn two_windows() -> (MessageThread, HWND) {
    let (reports, received) = mpsc::channel();
    let setup = move |_| {
        // SAFETY: the texts live for ever. It ends with the thread.
        let second = unsafe {
            let kind = w!("odial-test");
            let class =
                WNDCLASSW { lpfnWndProc: Some(usual), lpszClassName: kind, ..Default::default() };
            RegisterClassW(&class);
            let (title, style) = (w!("second"), WINDOW_EX_STYLE(0));
            CreateWindowExW(style, kind, title, WS_POPUP, 0, 0, 0, 0, None, None, None, None)
        }?;
        let _ = reports.send(second.0 as isize);
        Ok(())
    };
    let thread = MessageThread::start("two windows", Kind::TopLevel, setup, |(), _| None).unwrap();
    (thread, HWND(received.recv_timeout(PATIENCE).unwrap() as _))
}

#[test]
fn a_new_title_is_news_but_only_for_that_window() {
    let (named, second) = two_windows();
    let other = window_named("other", None);
    let (_thread, news) = news_of(named.window(), EVENT_OBJECT_NAMECHANGE);
    rename(second, "another of the same program");
    rename(other.window(), "another");
    assert!(news.recv_timeout(Duration::from_millis(300)).is_err(), "news of another window");
    for title in ["two", "three"] {
        rename(named.window(), title);
        assert!(!news.recv_timeout(PATIENCE).unwrap(), "only the title has changed");
        assert_eq!(window::read(named.window()).title, title);
    }
}

#[test]
fn something_else_than_a_title_is_told_apart() {
    let named = window_named("one", None);
    let window = named.window().0 as isize;
    let (reports, received) = mpsc::channel();
    let setup = move |own| {
        let of = |event| Events::of(own, event, HWND(window as _));
        Ok((of(EVENT_OBJECT_NAMECHANGE)?, of(EVENT_SYSTEM_MINIMIZESTART)?, reports))
    };
    let handle = |(_, _, reports): &mut (_, _, mpsc::Sender<bool>), message: Message| {
        if message.id == events::NEWS {
            let _ = reports.send(events::seen());
        }
        None
    };
    let _thread = MessageThread::start("news", Kind::MessageOnly, setup, handle).unwrap();
    for _ in 0..2 {
        rename(named.window(), "two");
        assert!(!received.recv_timeout(PATIENCE).unwrap());
        // SAFETY: it only tells others about the window.
        unsafe {
            NotifyWinEvent(EVENT_SYSTEM_MINIMIZESTART, named.window(), OBJID_WINDOW.0, 0);
        }
        assert!(received.recv_timeout(PATIENCE).unwrap());
    }
}

/// Some programs change their title all the time.
#[test]
fn news_that_nobody_has_seen_yet_do_not_pile_up() {
    let named = window_named("one", None);
    let (reports, received) = mpsc::channel();
    let window = named.window().0 as isize;
    let setup =
        move |own| Ok((Events::of(own, EVENT_OBJECT_NAMECHANGE, HWND(window as _))?, reports));
    let thread = MessageThread::start("slow", Kind::MessageOnly, setup, |(_, reports), message| {
        if message.id == events::NEWS {
            // Never `seen`, so there must not be another one.
            let _ = reports.send(());
        }
        None
    });
    let _thread = thread.unwrap();
    for number in 0..100 {
        rename(named.window(), &number.to_string());
    }
    received.recv_timeout(PATIENCE).unwrap();
    assert!(received.recv_timeout(Duration::from_millis(300)).is_err());
}

/// Follows what the test calls the active window.
struct Following {
    active: Arc<AtomicIsize>,
    follower: window::Following,
    windows: watch::Receiver<Active>,
}

impl Following {
    fn start(active: HWND) -> Self {
        let active = Arc::new(AtomicIsize::new(active.0 as isize));
        let asked = active.clone();
        let (follower, windows) =
            window::follow_with(move || HWND(asked.load(Relaxed) as _), SETTINGS.into()).unwrap();
        Self { active, follower, windows }
    }

    /// As when Windows tells it.
    fn activate(&self, window: HWND) {
        self.active.store(window.0 as isize, Relaxed);
        self.follower.thread.post(events::NEWS, 0, 0).unwrap();
    }

    fn until(&self, title: &str) {
        let start = Instant::now();
        while self.windows.borrow().window.title != title {
            assert!(start.elapsed() < PATIENCE, "never {title:?}: {:?}", self.windows.borrow());
            std::thread::sleep(Duration::from_millis(1));
        }
    }
}

#[test]
fn another_window_and_each_of_its_titles_are_reported() {
    let (one, two) = (window_named("one", None), window_named("two", None));
    let following = Following::start(one.window());
    following.until("one");
    following.activate(two.window());
    following.until("two");
    for title in ["three", "four"] {
        rename(two.window(), title);
        following.until(title);
    }
    following.activate(one.window());
    following.until("one");
}

#[test]
fn a_window_that_windows_does_not_tell_about_is_found_on_request() {
    let (one, two) = (window_named("one", None), window_named("two", None));
    let following = Following::start(one.window());
    following.until("one");
    let look = following.follower.looker(PATIENCE);
    for (window, title) in [(two.window(), "two"), (one.window(), "one")].repeat(20) {
        following.active.store(window.0 as isize, Relaxed);
        look();
        // Without waiting: whoever has asked can rely on it.
        assert_eq!(following.windows.borrow().window.title, title);
    }
}

/// While it finds something out, Windows can let other messages through.
#[test]
fn looking_waits_for_a_follower_that_is_busy() {
    let (one, two) = (window_named("one", None), window_named("two", None));
    let active = Arc::new(AtomicIsize::new(one.window().0 as isize));
    let (asked, (is_busy, busy)) = (active.clone(), mpsc::channel());
    let mut is_first = true;
    let slow = move || {
        let window = asked.load(Relaxed);
        // The first time is before `follow_with` returns.
        if !std::mem::take(&mut is_first) {
            let _ = is_busy.send(());
            let (start, mut message) = (Instant::now(), MSG::default());
            while start.elapsed() < Duration::from_millis(50) {
                // SAFETY: `message` lives long enough. Nothing is taken out of the queue.
                let _ = unsafe { PeekMessageW(&mut message, None, 0, 0, PM_NOREMOVE) };
                std::thread::sleep(Duration::from_millis(1));
            }
        }
        HWND(window as _)
    };
    let (follower, windows) = window::follow_with(slow, SETTINGS.into()).unwrap();
    let look = follower.looker(PATIENCE);
    for (window, title) in [(two.window(), "two"), (one.window(), "one")].repeat(3) {
        follower.thread.post(events::NEWS, 0, 0).unwrap();
        // It has already asked for the window by then.
        busy.recv_timeout(PATIENCE).unwrap();
        active.store(window.0 as isize, Relaxed);
        look();
        assert_eq!(windows.borrow().window.title, title);
        let start = Instant::now();
        while busy.recv_timeout(Duration::from_millis(300)).is_ok() {
            assert!(start.elapsed() < PATIENCE, "it never ends looking");
        }
    }
}

/// It happens at each touch.
#[test]
fn looking_at_the_same_window_only_asks_which_one_it_is() {
    let one = window_named("one", None);
    let (handle, count) = (one.window().0 as isize, Arc::new(AtomicIsize::new(0)));
    let counter = count.clone();
    let active = move || {
        counter.fetch_add(1, Relaxed);
        HWND(handle as _)
    };
    let (follower, mut windows) = window::follow_with(active, SETTINGS.into()).unwrap();
    // Once more after the start, see `look_again`.
    std::thread::sleep(Duration::from_millis(300));
    windows.mark_unchanged();
    let before = count.load(Relaxed);
    let look = follower.looker(PATIENCE);
    (0..50).for_each(|_| look());
    // Two each time if it also read the window. What happens on the computer can add a few.
    let asked = count.load(Relaxed) - before;
    assert!((50..75).contains(&asked), "{asked}");
    assert!(!windows.has_changed().unwrap());
}

/// The finger must not wait for a window that does not answer.
#[test]
fn looking_does_not_take_long() {
    let delay = Arc::new(AtomicIsize::new(0));
    let asked = delay.clone();
    let active = move || {
        std::thread::sleep(Duration::from_millis(asked.load(Relaxed) as u64));
        HWND::default()
    };
    let (follower, _windows) = window::follow_with(active, SETTINGS.into()).unwrap();
    let look = follower.looker(LOOK_LIMIT);
    delay.store(1000, Relaxed);
    let start = Instant::now();
    look();
    assert!(start.elapsed() < Duration::from_millis(500), "{:?}", start.elapsed());
    delay.store(0, Relaxed);
    // Nobody can answer any more.
    let look = follower.looker(PATIENCE);
    drop(follower);
    let start = Instant::now();
    look();
    assert!(start.elapsed() < PATIENCE);
}

/// Nobody tells when the next one is there.
#[test]
fn a_window_that_is_not_there_yet_is_looked_for_again() {
    let (one, two) = (window_named("one", None), window_named("two", None));
    let following = Following::start(HWND::default());
    following.active.store(one.window().0 as isize, Relaxed);
    following.until("one");
    // The last one stays until then.
    following.activate(HWND::default());
    std::thread::sleep(Duration::from_millis(300));
    following.until("one");
    following.active.store(two.window().0 as isize, Relaxed);
    following.until("two");
}

/// Whatever the active window is where the tests run.
#[test]
fn following_the_active_window_starts_and_ends() {
    let start = Instant::now();
    let (thread, windows) = window::follow().unwrap();
    let _: Active = windows.borrow().clone();
    drop(thread);
    assert!(windows.has_changed().is_err(), "nobody reports any more");
    assert!(start.elapsed() < PATIENCE);
}
