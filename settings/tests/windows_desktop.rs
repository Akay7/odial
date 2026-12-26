//! What the settings window has from Windows. No window is opened, and nothing is changed.

#![cfg(target_os = "windows")]

use std::cell::{Cell, RefCell};
use std::path::Path;
use std::sync::mpsc::channel;
use std::thread;
use std::time::{Duration, Instant};
use std::{env, io};

use iced_test::futures::futures::executor::block_on_stream;
use iced_test::runtime::task::into_stream;
use iced_test::runtime::{Action, window};
use odial::windows::asus::ServiceState;
use odial_settings::start_menu::application;
use odial_settings::windows::order::{Place, place};
use odial_settings::windows::window::show;
use odial_settings::windows::{applications, asus, changes, icon};
use windows::Win32::Graphics::Gdi::{BITMAP, DeleteObject, GetObjectW};
use windows::Win32::UI::WindowsAndMessaging::{GetIconInfo, HICON, ICONINFO};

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
    let reads = Cell::new(0);
    let read = || {
        let value = values[reads.get().min(values.len() - 1)];
        reads.set(reads.get() + 1);
        value
    };
    let told = RefCell::new(Vec::new());
    // The end of the events comes long after the second look.
    let end = thread::spawn(move || {
        thread::sleep(Duration::from_millis(300));
        drop(event);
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

/// Prints numbers and no names: which programs somebody has is their own business.
#[test]
fn the_start_menu_can_be_read() {
    let start = Instant::now();
    let entries = thread::spawn(applications::entries).join().unwrap().unwrap();
    let time = start.elapsed();
    let known = entries.iter().filter(|entry| application(&entry.as_entry()).is_some()).count();
    println!("{} entries in {time:?}, {known} of them programs", entries.len());
    assert!(entries.iter().all(|entry| !entry.name.is_empty()));
    // Its own thread is over, and the next one can start again.
    let programs = applications::search().recv_timeout(Duration::from_secs(60)).unwrap();
    println!("{} programs in the search", programs.len());
    assert!(programs.len() <= known);
}
