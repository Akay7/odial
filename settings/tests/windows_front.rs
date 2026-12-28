//! Whether a new window notices that it has been in front. No window comes to the front here: the
//! test only says so.

#![cfg(target_os = "windows")]

use std::sync::Arc;
use std::sync::atomic::{AtomicIsize, AtomicUsize, Ordering::SeqCst};
use std::thread::sleep;
use std::time::{Duration, Instant};

use odial::windows::messages::{Kind, MessageThread};
use odial_settings::windows::front::Front;
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::Accessibility::NotifyWinEvent;
use windows::Win32::UI::WindowsAndMessaging::{
    CHILDID_SELF, EVENT_SYSTEM_FOREGROUND, GetDesktopWindow, OBJID_WINDOW,
};

/// Says which window is in front.
struct Pretended {
    in_front: Arc<AtomicIsize>,
    front: Front,
}

impl Pretended {
    fn new(window: HWND) -> Self {
        let in_front = Arc::new(AtomicIsize::new(window.0 as isize));
        let asked = in_front.clone();
        let front = Front::follow_with(move || HWND(asked.load(SeqCst) as _)).unwrap();
        assert!(!front.has_been());
        Self { in_front, front }
    }

    fn put(&self, window: HWND) {
        self.in_front.store(window.0 as isize, SeqCst);
    }

    /// Long enough for whatever still happens.
    fn has_been_after_a_while(&self) -> bool {
        sleep(Duration::from_millis(300));
        self.front.has_been()
    }
}

fn becomes_known(front: &Front) {
    let start = Instant::now();
    while !front.has_been() {
        assert!(start.elapsed() < Duration::from_secs(5), "it is not known");
        sleep(Duration::from_millis(1));
    }
}

/// As Windows does when a window comes to the front, or shall come there.
fn tell(window: HWND) {
    // SAFETY: it only tells others about the window.
    unsafe {
        let (object, child) = (OBJID_WINDOW.0, CHILDID_SELF as i32);
        NotifyWinEvent(EVENT_SYSTEM_FOREGROUND, window, object, child);
    }
}

/// Belongs to Windows.
fn foreign() -> HWND {
    // SAFETY: always allowed.
    unsafe { GetDesktopWindow() }
}

/// Nobody sees it.
fn own() -> MessageThread {
    MessageThread::start("own", Kind::TopLevel, |_| Ok(()), |(), _| None).unwrap()
}

/// All in one test, because each would hear what the others tell.
#[test]
fn an_own_window_that_was_really_in_front_counts_from_then_on() {
    let own = own();
    let pretended = Pretended::new(foreign());
    tell(foreign());
    assert!(!pretended.has_been_after_a_while(), "that was a window of another program");
    tell(own.window());
    assert!(!pretended.has_been_after_a_while(), "Windows has kept it behind");

    pretended.put(own.window());
    tell(own.window());
    becomes_known(&pretended.front);
    pretended.put(foreign());
    tell(foreign());
    assert!(pretended.has_been_after_a_while(), "it was in front, whatever is there now");

    // While the user changes windows, there is none in front for a moment.
    for before in [HWND::default(), foreign()] {
        let (before, own) = (before.0 as isize, own.window().0 as isize);
        let looks = AtomicUsize::new(0);
        let in_front = move || if looks.fetch_add(1, SeqCst) == 0 { before } else { own };
        let front = Front::follow_with(move || HWND(in_front() as _)).unwrap();
        tell(HWND(own as _));
        becomes_known(&front);
    }
}
