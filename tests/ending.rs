//! What odial does when the user signs out. The tests send the messages that Windows would send,
//! only to windows of their own process.

#![cfg(target_os = "windows")]

use std::sync::{Mutex, MutexGuard};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use odial::daemon::Control;
use odial::windows::ending::Ending;
use odial::windows::link::Link;
use tokio::time::{sleep, timeout};
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::System::Threading::GetCurrentProcessId;
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetClassNameW, GetWindowThreadProcessId, SMTO_NORMAL, SendMessageTimeoutW,
    WM_ENDSESSION, WM_QUERYENDSESSION,
};
use windows::core::BOOL;

const LIMIT: Duration = Duration::from_secs(10);

/// One test at a time, so that each finds its own window.
fn alone() -> MutexGuard<'static, ()> {
    static ALONE: Mutex<()> = Mutex::new(());
    ALONE.lock().unwrap_or_else(|error| error.into_inner())
}

/// Finds the window as Windows does, which only looks at top-level ones.
fn window() -> isize {
    unsafe extern "system" fn look(window: HWND, found: LPARAM) -> BOOL {
        let (mut process, mut class) = (0, [0; 64]);
        // SAFETY: `found` is the vector below, and the others live long enough.
        unsafe {
            GetWindowThreadProcessId(window, Some(&mut process));
            let length = GetClassNameW(window, &mut class) as usize;
            let class = String::from_utf16_lossy(&class[..length]);
            if process == GetCurrentProcessId() && class == "odial-messages" {
                (*(found.0 as *mut Vec<isize>)).push(window.0 as isize);
            }
        }
        true.into()
    }
    let mut found = Vec::<isize>::new();
    // SAFETY: `found` lives until it returns.
    unsafe { EnumWindows(Some(look), LPARAM(&raw mut found as isize)) }.unwrap();
    assert_eq!(found.len(), 1, "windows for the end of the session");
    found[0]
}

/// Sends the message and waits for the answer on another thread. The result has the answer, and
/// how long it took.
fn send(id: u32, wparam: usize) -> JoinHandle<(usize, Duration)> {
    let window = window();
    thread::spawn(move || {
        let (start, mut answer) = (Instant::now(), 0);
        // SAFETY: `answer` lives until the call returns.
        let sent = unsafe {
            let (window, wparam) = (HWND(window as _), WPARAM(wparam));
            let limit = LIMIT.as_millis() as u32;
            let answer = Some(&raw mut answer);
            SendMessageTimeoutW(window, id, wparam, LPARAM(0), SMTO_NORMAL, limit, answer)
        };
        assert_ne!(sent.0, 0, "no answer");
        (answer, start.elapsed())
    })
}

async fn has_come(ending: &mut Ending) -> bool {
    timeout(Duration::from_millis(100), ending.next()).await.is_ok()
}

#[tokio::test]
#[allow(clippy::await_holding_lock)]
async fn windows_waits_until_everything_is_given_back() {
    let _alone = alone();
    let mut ending = Ending::watch().unwrap();
    assert!(!has_come(&mut ending).await);
    let asking = send(WM_ENDSESSION, 1);
    timeout(LIMIT, ending.next()).await.expect("it does not know");
    sleep(Duration::from_millis(500)).await;
    assert!(!asking.is_finished(), "Windows can end the program already");
    drop(ending);
    let (_, waited) = asking.join().unwrap();
    assert!(waited < Duration::from_secs(2), "{waited:?}");
}

#[tokio::test]
#[allow(clippy::await_holding_lock)]
async fn windows_does_not_wait_for_ever() {
    let _alone = alone();
    let _ending = Ending::watch().unwrap();
    let (_, waited) = send(WM_ENDSESSION, 1).join().unwrap();
    // After five seconds, Windows would ask the user whether to end the program.
    assert!((3..5).contains(&waited.as_secs()), "{waited:?}");
}

#[tokio::test]
#[allow(clippy::await_holding_lock)]
async fn a_sign_out_that_was_called_off_changes_nothing() {
    let _alone = alone();
    let mut ending = Ending::watch().unwrap();
    assert_eq!(send(WM_QUERYENDSESSION, 0).join().unwrap().0, 1, "odial does not object");
    assert!(!has_come(&mut ending).await);
    send(WM_ENDSESSION, 0).join().unwrap();
    assert!(!has_come(&mut ending).await);
}

#[tokio::test]
#[allow(clippy::await_holding_lock)]
async fn odial_stops_and_closes_its_link_last() {
    let _alone = alone();
    // SAFETY: always safe on Windows.
    unsafe { std::env::set_var("ODIAL_PIPES", format!("odial-test-end-{}", std::process::id())) };
    let mut link = Link::open().unwrap();
    let asking = send(WM_ENDSESSION, 1);
    let asked = timeout(LIMIT, link.next()).await.expect("it does not know");
    assert_eq!(asked, Control::Stop);
    sleep(Duration::from_millis(200)).await;
    assert!(!asking.is_finished());
    link.close().await;
    asking.join().unwrap();
}
