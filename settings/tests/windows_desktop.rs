//! What the settings window has from Windows. No window is opened, and nothing is changed.

#![cfg(target_os = "windows")]

use std::cell::{Cell, RefCell};
use std::panic::resume_unwind;
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};
use std::sync::mpsc::channel;
use std::thread;
use std::time::{Duration, Instant};
use std::{env, io};

use iced_test::futures::futures::executor::block_on_stream;
use iced_test::runtime::task::into_stream;
use iced_test::runtime::{Action, window};
use odial::windows::asus::ServiceState;
use odial_settings::start_menu::application;
use odial_settings::window::Message;
use odial_settings::windows::order::{self, Place, place, within};
use odial_settings::windows::window::{follow, show};
use odial_settings::windows::{applications, asus, changes, icon};
use windows::Win32::Foundation::{GENERIC_ALL, HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{
    BITMAP, DeleteObject, GetMonitorInfoW, GetObjectW, MONITOR_DEFAULTTONEAREST, MONITORINFO,
    MonitorFromWindow,
};
use windows::Win32::System::StationsAndDesktops::{
    CreateDesktopW, DESKTOP_CONTROL_FLAGS, SetThreadDesktop,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, EnumWindows, GWL_EXSTYLE, GetIconInfo, GetWindowLongPtrW,
    GetWindowRect, HICON, HWND_TOP, HWND_TOPMOST, ICONINFO, RegisterClassW, SET_WINDOW_POS_FLAGS,
    SW_HIDE, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SetWindowPos, ShowWindow, WINDOW_EX_STYLE,
    WNDCLASSW, WS_EX_TOPMOST, WS_POPUP, WS_VISIBLE,
};
use windows::core::{BOOL, HSTRING, PCWSTR, w};

#[test]
fn the_window_is_above_the_dial_only_while_it_is_used() {
    let dialog = "a dialog of another program";
    assert_eq!(place(true, Some((dialog, false))), Place::Top);
    assert_eq!(place::<&str>(true, None), Place::Top);
    // Otherwise it would stay above the window that the user has changed to.
    assert_eq!(place(false, Some((dialog, false))), Place::Below(dialog));
    // Directly below one of these, it would still be above all ordinary ones.
    assert_eq!(place(false, Some((dialog, true))), Place::Ordinary);
    assert_eq!(place::<&str>(false, None), Place::Ordinary);
}

/// Calls `check` on a desktop of its own that nobody sees. No window there can be the active one.
fn on_own_desktop(check: impl FnOnce() + Send + 'static) {
    let run = move || {
        // The threads of the tests have numbers.
        let name = format!("odial-settings-{}-{:?}", std::process::id(), thread::current().id());
        let flags = DESKTOP_CONTROL_FLAGS(0);
        // SAFETY: the name lives longer than the call. The desktop is never closed, and is gone
        // when the tests end.
        unsafe {
            let desktop =
                CreateDesktopW(&HSTRING::from(name), None, None, flags, GENERIC_ALL.0, None);
            match desktop {
                Ok(desktop) => SetThreadDesktop(desktop).unwrap(),
                Err(error) => return eprintln!("skipped: no desktop: {error}"),
            }
        }
        check();
    };
    if let Err(panic) = thread::spawn(run).join() {
        resume_unwind(panic);
    }
}

/// A new window, in front of the others. It ends with its thread.
fn window(class: PCWSTR, owner: Option<HWND>, place: [i32; 4]) -> HWND {
    let [left, top, width, height] = place;
    let (kind, name) = (WS_POPUP | WS_VISIBLE, w!("test"));
    // SAFETY: the texts live for ever.
    unsafe {
        let usual = WINDOW_EX_STYLE(0);
        CreateWindowExW(usual, class, name, kind, left, top, width, height, owner, None, None, None)
    }
    .unwrap()
}

fn put(window: HWND, after: HWND) {
    let flags: SET_WINDOW_POS_FLAGS = SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE;
    // SAFETY: always allowed.
    unsafe { SetWindowPos(window, Some(after), 0, 0, 0, 0, flags) }.unwrap();
}

/// The names of these windows, from front to back. All are asked for at once: Windows has some of
/// its own on a new desktop, and a way from one to the next ends at one that is gone meanwhile.
fn order<'a>(names: &[(&'a str, HWND)]) -> Vec<&'a str> {
    extern "system" fn add(window: HWND, list: LPARAM) -> BOOL {
        // SAFETY: it is the list below, which only this uses now.
        unsafe { &mut *(list.0 as *mut Vec<HWND>) }.push(window);
        true.into()
    }
    let mut windows = Vec::<HWND>::new();
    // SAFETY: the list lives longer than the call.
    unsafe { EnumWindows(Some(add), LPARAM(&raw mut windows as isize)) }.unwrap();
    let name = |window| names.iter().find(|(_, named)| *named == window).map(|(name, _)| *name);
    windows.into_iter().filter_map(name).collect()
}

fn is_topmost(window: HWND) -> bool {
    // SAFETY: always allowed.
    unsafe { GetWindowLongPtrW(window, GWL_EXSTYLE) as u32 & WS_EX_TOPMOST.0 != 0 }
}

const NOWHERE: [i32; 4] = [0; 4];

/// The desktop is a window, too, behind all others. Below it, nobody would find the settings.
#[test]
fn a_click_on_the_empty_desktop_leaves_the_window_where_it_can_be_seen() {
    on_own_desktop(|| {
        unsafe extern "system" fn handle(w: HWND, m: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
            // SAFETY: the arguments are those of Windows.
            unsafe { DefWindowProcW(w, m, wp, lp) }
        }
        // The one with the pictures, as Windows makes it for some backgrounds.
        let class = WNDCLASSW {
            lpfnWndProc: Some(handle),
            lpszClassName: w!("WorkerW"),
            ..Default::default()
        };
        // SAFETY: the name lives for ever.
        assert_ne!(unsafe { RegisterClassW(&class) }, 0);
        let shell = window(w!("STATIC"), None, NOWHERE);
        let pictures = window(w!("WorkerW"), None, NOWHERE);
        let other = window(w!("STATIC"), None, NOWHERE);
        let settings = window(w!("STATIC"), None, NOWHERE);
        let names =
            [("shell", shell), ("pictures", pictures), ("other", other), ("settings", settings)];
        for desktop in [shell, pictures, HWND::default()] {
            order::arrange(settings, true, settings, shell);
            assert!(is_topmost(settings));
            order::arrange(settings, false, desktop, shell);
            assert_eq!(order(&names), ["settings", "other", "pictures", "shell"]);
            assert!(!is_topmost(settings), "it would stay above what is used next");
        }
        // Without a shell, this class says nothing.
        order::arrange(settings, false, pictures, HWND::default());
        assert_eq!(order(&names), ["other", "pictures", "settings", "shell"]);
    });
}

#[test]
fn a_dialog_and_its_window_stay_together() {
    on_own_desktop(|| {
        let nothing = HWND::default();
        let behind = window(w!("STATIC"), None, NOWHERE);
        let main = window(w!("STATIC"), None, NOWHERE);
        let dialog = window(w!("STATIC"), Some(main), NOWHERE);
        let question = window(w!("STATIC"), Some(dialog), NOWHERE);
        let settings = window(w!("STATIC"), None, NOWHERE);
        let names = [
            ("behind", behind),
            ("main", main),
            ("dialog", dialog),
            ("question", question),
            ("settings", settings),
        ];
        for active in [question, dialog, main] {
            order::arrange(settings, true, settings, nothing);
            order::arrange(settings, false, active, nothing);
            assert_eq!(order(&names), ["question", "dialog", "main", "settings", "behind"]);
        }
        // Below one that is always on top, it would be above all others.
        put(main, HWND_TOPMOST);
        order::arrange(settings, true, settings, nothing);
        order::arrange(settings, false, dialog, nothing);
        // Making it so has changed the order of the first three.
        assert_eq!(order(&names)[3..], ["settings", "behind"]);
        assert!(is_topmost(main) && !is_topmost(settings));
    });
}

/// Some programs have a main window that nobody sees.
#[test]
fn a_hidden_main_window_does_not_take_the_settings_to_the_back() {
    on_own_desktop(|| {
        let main = window(w!("STATIC"), None, NOWHERE);
        // SAFETY: always allowed.
        let _ = unsafe { ShowWindow(main, SW_HIDE) };
        let shown = window(w!("STATIC"), Some(main), NOWHERE);
        let other = window(w!("STATIC"), None, NOWHERE);
        let settings = window(w!("STATIC"), None, NOWHERE);
        let names = [("shown", shown), ("other", other), ("settings", settings)];
        order::arrange(settings, true, settings, HWND::default());
        // As Windows does for the one that is activated.
        put(shown, HWND_TOP);
        order::arrange(settings, false, shown, HWND::default());
        assert_eq!(order(&names), ["shown", "settings", "other"]);
    });
}

#[test]
fn a_window_that_opens_is_moved_into_the_free_part_of_the_screen() {
    // The PX13 at 250 %, with the taskbar at the bottom.
    let free = [0, 0, 2880, 1680];
    assert_eq!(within([200, 30, 2350, 1660], free), [200, 30, 2350, 1660], "it has room");
    assert_eq!(within([200, 130, 2350, 1760], free), [200, 50, 2350, 1680]);
    assert_eq!(within([1000, 1000, 3150, 2630], free), [730, 50, 2880, 1680]);
    assert_eq!(within([-100, -50, 2050, 1580], free), [0, 0, 2150, 1630]);
    // Lower and narrower if it has to be.
    assert_eq!(within([500, 300, 3650, 2100], free), [0, 0, 2880, 1680]);
    // Another screen, left of the first one, with the taskbar at its top.
    let free = [-1920, 48, 0, 1080];
    assert_eq!(within([-500, 700, 360, 1350], free), [-860, 430, 0, 1080]);
    assert_eq!(within([-1900, 0, -1040, 650], free), [-1900, 48, -1040, 698]);

    on_own_desktop(|| {
        let window = window(w!("STATIC"), None, [0, 0, 300, 200]);
        let mut monitor =
            MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
        let mut at = RECT::default();
        // SAFETY: there is room for the answers.
        unsafe {
            let screen = MonitorFromWindow(window, MONITOR_DEFAULTTONEAREST);
            assert!(GetMonitorInfoW(screen, &mut monitor).as_bool());
            let free = monitor.rcWork;
            let flags = SWP_NOACTIVATE;
            let (left, top) = (free.right - 100, free.bottom - 50);
            SetWindowPos(window, None, left, top, 300, 200, flags).unwrap();
            order::into_free_part(window);
            GetWindowRect(window, &mut at).unwrap();
            assert_eq!((at.right, at.bottom), (free.right, free.bottom));
            assert_eq!((at.left, at.top), (free.right - 300, free.bottom - 200));
        }
    });
}

fn width(icon: HICON) -> i32 {
    let mut info = ICONINFO::default();
    let mut colours = BITMAP::default();
    // SAFETY: there is room for both, and the pictures are copies for this function.
    unsafe {
        GetIconInfo(icon, &mut info).unwrap();
        let size = size_of_val(&colours) as i32;
        assert_ne!(GetObjectW(info.hbmColor.into(), size, Some((&raw mut colours).cast())), 0);
        for picture in [info.hbmColor, info.hbmMask] {
            let _ = DeleteObject(picture.into());
        }
    }
    colours.bmWidth
}

#[test]
fn a_program_gives_its_icon_in_both_sizes() {
    let folder = env::var_os("SystemRoot").unwrap();
    let icon = icon::of(&Path::new(&folder).join("explorer.exe")).expect("no icon");
    let (large, small) = (width(*icon.large), width(*icon.small));
    assert!(small >= 16 && large > small, "{large} and {small}");
    assert!(icon::of(&env::current_exe().unwrap()).is_none(), "this one has none");
    assert!(icon::of(&Path::new(&folder).join("no such program.exe")).is_none());
}

/// How often a new value was told, for the values that are read after each event.
fn told(values: &[u32], events: usize) -> Vec<u32> {
    let (event, waiting) = channel();
    for _ in 0..events {
        event.send(()).unwrap();
    }
    let reads = Arc::new(AtomicUsize::new(0));
    let counted = reads.clone();
    let read = || values[counted.fetch_add(1, SeqCst).min(values.len() - 1)];
    let told = RefCell::new(Vec::new());
    // At the start, after each event, and once more after the last one. The events end some time
    // after that, so that there could be another look.
    let expected = 1 + events + events.min(1);
    let end = thread::spawn(move || {
        let start = Instant::now();
        while reads.load(SeqCst) < expected && start.elapsed() < Duration::from_secs(5) {
            thread::sleep(Duration::from_millis(1));
        }
        thread::sleep(Duration::from_millis(100));
        drop(event);
        assert_eq!(reads.load(SeqCst), expected, "looks");
    });
    changes::follow(&waiting, Duration::from_millis(20), read, |value| {
        told.borrow_mut().push(value);
        true
    });
    end.join().unwrap();
    told.into_inner()
}

#[test]
fn only_other_colours_than_before_are_told() {
    let nothing = [0_u32; 0];
    assert_eq!(told(&[1], 0), nothing, "nobody has to know those from the start");
    assert_eq!(told(&[1, 1, 1], 1), nothing, "Windows also tells about what did not change");
    assert_eq!(told(&[1, 2, 2], 1), [2], "once, and not after the second look again");
    assert_eq!(told(&[1, 1, 2], 1), [2], "it can take a moment");
    assert_eq!(told(&[1, 2, 3, 3], 2), [2, 3]);
}

#[test]
fn nothing_is_read_for_a_window_that_is_gone() {
    let (event, waiting) = channel();
    event.send(()).unwrap();
    let reads = Cell::new(0);
    let read = || reads.replace(reads.get() + 1);
    changes::follow(&waiting, Duration::from_secs(60), read, |_| false);
    assert_eq!(reads.get(), 2);
}

#[test]
fn the_dial_of_asus_is_only_in_the_way_while_it_runs() {
    assert_eq!(asus::warning(Ok(ServiceState::Missing)), None);
    assert_eq!(asus::warning(Ok(ServiceState::Stopped)), None);
    let help = |answer| {
        let text = asus::warning(answer).expect("nothing is said");
        assert!(text.contains("\"ASUS Dial Service\"") && text.contains("Services"), "{text}");
        assert!(text.contains("administrator") && text.contains("Disabled"), "{text}");
        text
    };
    assert!(help(Ok(ServiceState::Active)).contains("is on"));
    let refused = help(Err(io::Error::from(io::ErrorKind::PermissionDenied)));
    assert!(refused.contains("permission denied"), "{refused}");
}

/// The buttons in the taskbar can close a window that is minimised, and then nobody would see the
/// question.
#[test]
fn a_question_restores_a_minimised_window() {
    let id = iced::window::Id::unique();
    let mut restored = false;
    for action in block_on_stream(into_stream(show()).expect("nothing happens")) {
        match action {
            Action::Window(window::Action::GetLatest(answer)) => answer.send(Some(id)).unwrap(),
            Action::Window(window::Action::Minimize(this, is_minimised)) => {
                assert_eq!((this, is_minimised), (id, false));
                restored = true;
            }
            _ => panic!("something else"),
        }
    }
    assert!(restored);
}

/// The user can have come back from **Services**, or from a terminal.
#[test]
fn a_window_that_is_used_again_asks_what_has_changed() {
    let id = iced::window::Id::unique();
    let asked = |message: &Message| {
        let mut asked = [0, 0];
        for action in block_on_stream(into_stream(follow(message, true)).expect("nothing happens"))
        {
            match action {
                Action::Output(Message::InTheWay(_)) => asked[0] += 1,
                Action::Output(Message::StartsAtSignIn(_)) => asked[1] += 1,
                Action::Output(other) => panic!("{other:?}"),
                _ => {}
            }
        }
        asked
    };
    assert_eq!(asked(&Message::Opened(id)), [1, 1]);
    assert_eq!(asked(&Message::Focused(id)), [1, 1]);
    assert_eq!(asked(&Message::Unfocused(id)), [0, 0]);
    assert!(into_stream(follow(&Message::OpenScreen, true)).is_none());
}

/// Prints numbers and no names: which programs somebody has is their own business.
#[test]
fn the_start_menu_can_be_read() {
    let start = Instant::now();
    let entries = thread::spawn(applications::entries).join().unwrap().unwrap();
    let time = start.elapsed();
    let known = entries.iter().filter(|entry| application(&entry.as_entry()).is_some()).count();
    println!("{} entries in {time:?}, {known} of them programs", entries.len());
    assert!(entries.iter().all(|entry| !entry.name.is_empty()));
    let explorer = "=explorer".to_owned();
    // Every Windows has it.
    let is_explorer = |classes: &[String]| classes.contains(&explorer);
    let found = entries.iter().filter_map(|entry| application(&entry.as_entry()));
    assert_eq!(found.filter(|found| is_explorer(&found.classes)).count(), 1);
    // Its own thread is over, and the next one can start again.
    let programs = applications::search().recv_timeout(Duration::from_secs(60)).unwrap();
    println!("{} programs in the search", programs.len());
    assert!(programs.len() <= known);
    assert_eq!(programs.iter().filter(|found| is_explorer(&found.classes)).count(), 1);
}
