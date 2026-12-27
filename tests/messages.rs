//! The thread with a window that gets the messages of Windows.

#![cfg(target_os = "windows")]

use std::io;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;
use std::time::{Duration, Instant};

use odial::windows::messages::{Kind, Message, MessageThread};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{
    DispatchMessageW, GA_PARENT, GetAncestor, GetDesktopWindow, IsWindow, IsWindowVisible, MSG,
    PM_REMOVE, PeekMessageW, SMTO_NORMAL, SendMessageTimeoutW, SendMessageW, WM_APP, WM_CLOSE,
    WM_DESTROY, WM_NULL,
};

const PATIENCE: Duration = Duration::from_secs(5);

/// Reports the numbers of own messages, and answers with one more.
fn reporting(kind: Kind) -> (MessageThread, Receiver<(u32, usize)>) {
    let (reports, received) = mpsc::channel();
    let setup = move |_| Ok(reports);
    let handle = |reports: &mut Sender<(u32, usize)>, message: Message| {
        (message.id >= WM_APP).then(|| {
            let _ = reports.send((message.id, message.wparam.0));
            LRESULT(message.wparam.0 as isize + 1)
        })
    };
    (MessageThread::start("test", kind, setup, handle).unwrap(), received)
}

/// Sends a message and waits for the answer, but not for ever.
fn ask(window: HWND, id: u32, wparam: usize) -> usize {
    let mut answer = 0;
    let answer_to = Some(&raw mut answer);
    // SAFETY: `answer` lives until the call returns.
    let sent = unsafe {
        let patience = PATIENCE.as_millis() as u32;
        SendMessageTimeoutW(window, id, WPARAM(wparam), LPARAM(0), SMTO_NORMAL, patience, answer_to)
    };
    assert_ne!(sent.0, 0, "no answer");
    answer
}

/// Drops the handle, but does not wait for ever.
fn end(thread: MessageThread) {
    let (done, ended) = mpsc::channel();
    thread::spawn(move || {
        drop(thread);
        let _ = done.send(());
    });
    ended.recv_timeout(PATIENCE).expect("the thread does not end");
}

#[test]
fn messages_arrive_in_order_and_get_an_answer() {
    for kind in [Kind::MessageOnly, Kind::TopLevel] {
        let (thread, received) = reporting(kind);
        for number in 0..100 {
            thread.post(WM_APP + 1, number, 0).unwrap();
        }
        for number in 0..100 {
            assert_eq!(received.recv_timeout(PATIENCE), Ok((WM_APP + 1, number)));
        }
        assert_eq!(ask(thread.window(), WM_APP + 2, 41), 42);
        assert_eq!(received.recv_timeout(PATIENCE), Ok((WM_APP + 2, 41)));
        assert_eq!(ask(thread.window(), WM_NULL, 41), 0, "the answer of Windows");
        end(thread);
    }
}

#[test]
fn others_only_find_a_top_level_window_and_nobody_sees_it() {
    for (kind, is_top_level) in [(Kind::MessageOnly, false), (Kind::TopLevel, true)] {
        let (thread, _received) = reporting(kind);
        // SAFETY: these only read, and the window exists.
        let (parent, desktop, is_visible) = unsafe {
            let window = thread.window();
            (GetAncestor(window, GA_PARENT), GetDesktopWindow(), IsWindowVisible(window).as_bool())
        };
        assert_eq!((parent == desktop, is_visible), (is_top_level, false));
        end(thread);
    }
}

#[test]
fn a_setup_that_fails_is_reported() {
    let (kept, ended) = mpsc::channel::<()>();
    let setup = move |_| -> io::Result<()> {
        let _kept = kept;
        Err(io::Error::new(io::ErrorKind::AddrInUse, "somebody else has it"))
    };
    let result = MessageThread::start("test", Kind::MessageOnly, setup, |(), _| None);
    let error = result.err().expect("it started");
    assert_eq!(error.kind(), io::ErrorKind::AddrInUse);
    assert_eq!(error.to_string(), "somebody else has it");
    assert_eq!(ended.recv_timeout(PATIENCE), Err(mpsc::RecvTimeoutError::Disconnected));
}

/// Tells where it was dropped, and whether the window was still there.
struct Kept(HWND, Sender<(Option<String>, bool)>);

impl Drop for Kept {
    fn drop(&mut self) {
        // SAFETY: it only reads, and accepts a window that is gone.
        let has_window = unsafe { IsWindow(Some(self.0)) }.as_bool();
        let _ = self.1.send((thread::current().name().map(Into::into), has_window));
    }
}

#[test]
fn the_thread_ends_with_its_handle() {
    let (drops, dropped) = mpsc::channel();
    let setup = move |window| Ok(Kept(window, drops));
    let thread = MessageThread::start("a name", Kind::TopLevel, setup, |_, _| None).unwrap();
    let window = thread.window().0 as isize;
    assert!(dropped.try_recv().is_err());
    end(thread);
    let expected = (Some("a name".to_owned()), true);
    assert_eq!(dropped.try_recv(), Ok(expected), "what setup made is given back on the thread");
    // SAFETY: it only reads, and accepts a window that is gone.
    assert!(!unsafe { IsWindow(Some(HWND(window as *mut _))) }.as_bool());
}

/// Such as `taskkill`, which asks all windows of a program.
#[test]
fn others_cannot_close_the_window() {
    let (thread, received) = reporting(Kind::TopLevel);
    thread.post(WM_CLOSE, 0, 0).unwrap();
    thread.post(WM_APP, 7, 0).unwrap();
    assert_eq!(received.recv_timeout(PATIENCE), Ok((WM_APP, 7)));
    end(thread);
}

#[test]
fn a_message_during_another_one_waits_for_its_turn() {
    let (reports, received) = mpsc::channel();
    let handle = |reports: &mut Sender<String>, Message { window, id, wparam, .. }: Message| {
        let _ = reports.send(format!("begin {}", wparam.0));
        if wparam.0 == 1 {
            // SAFETY: the window belongs to this thread, so this calls it at once.
            unsafe { SendMessageW(window, id, Some(WPARAM(2)), None) };
        }
        let _ = reports.send(format!("end {}", wparam.0));
        Some(LRESULT(0))
    };
    let own = move |reports: &mut Sender<String>, message: Message| {
        if message.id == WM_APP { handle(reports, message) } else { None }
    };
    let thread = MessageThread::start("test", Kind::MessageOnly, |_| Ok(reports), own).unwrap();
    thread.post(WM_APP, 1, 0).unwrap();
    for expected in ["begin 1", "end 1", "begin 2", "end 2"] {
        assert_eq!(received.recv_timeout(PATIENCE).as_deref(), Ok(expected));
    }
    end(thread);
}

/// A dialog or a menu has such a loop of its own, and passes on what comes for the window.
#[test]
fn messages_during_a_loop_inside_another_one_keep_their_order() {
    let (busy, is_busy) = mpsc::channel();
    let (reports, received) = mpsc::channel();
    let handle = move |reports: &mut Sender<usize>, message: Message| {
        if message.id != WM_APP {
            return None;
        }
        if message.wparam.0 == 0 {
            let _ = busy.send(());
            let end = Instant::now() + Duration::from_millis(200);
            let mut inner = MSG::default();
            while Instant::now() < end {
                // SAFETY: `inner` lives long enough.
                unsafe {
                    if PeekMessageW(&mut inner, None, 0, 0, PM_REMOVE).as_bool() {
                        DispatchMessageW(&inner);
                    } else {
                        thread::sleep(Duration::from_millis(1));
                    }
                }
            }
        }
        let _ = reports.send(message.wparam.0);
        Some(LRESULT(0))
    };
    let thread = MessageThread::start("test", Kind::MessageOnly, |_| Ok(reports), handle).unwrap();
    thread.post(WM_APP, 0, 0).unwrap();
    is_busy.recv_timeout(PATIENCE).unwrap();
    for number in 1..=5 {
        thread.post(WM_APP, number, 0).unwrap();
    }
    let order: Vec<_> = (0..=5).map(|_| received.recv_timeout(PATIENCE).unwrap()).collect();
    assert_eq!(order, [0, 1, 2, 3, 4, 5]);
    end(thread);
}

#[test]
fn others_cannot_end_the_thread() {
    // The number that `MessageThread` itself uses for that.
    for id in [0xbfff, WM_DESTROY] {
        let (thread, received) = reporting(Kind::TopLevel);
        thread.post(id, 0, 0).unwrap();
        ask(thread.window(), id, 0);
        thread.post(WM_APP, 7, 0).unwrap();
        assert_eq!(received.recv_timeout(PATIENCE), Ok((WM_APP, 7)), "after {id:#x}");
        end(thread);
    }
}
