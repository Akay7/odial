//! A thread with a window that nobody sees. Much of what Windows tells a program only comes as a
//! message to a window: touches, other windows, the end of the session.

use std::cell::RefCell;
use std::io;
use std::sync::mpsc;
use std::thread::{self, JoinHandle};
use std::time::Duration;

use tracing::debug;
use windows::Win32::Foundation::{
    ERROR_CLASS_ALREADY_EXISTS, GetLastError, HINSTANCE, HWND, LPARAM, LRESULT, WPARAM,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetMessageW, HWND_MESSAGE,
    MSG, PostMessageW, PostQuitMessage, RegisterClassW, WINDOW_EX_STYLE, WM_APP, WM_CLOSE,
    WM_DESTROY, WNDCLASSW, WS_POPUP,
};
use windows::core::{PCWSTR, w};

const CLASS: PCWSTR = w!("odial-messages");
/// The last of the numbers that a program may use as it likes. Ends the thread.
const END: u32 = 0xbfff;
const RETRY_DELAY: Duration = Duration::from_millis(10);

/// Who else can find the window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// Nobody, so it only gets what is meant for it.
    MessageOnly,
    /// All programs, so it also gets what Windows tells every window, such as the end of the
    /// session. It is never shown.
    TopLevel,
}

/// See the documentation of Windows for what the numbers mean.
#[derive(Debug, Clone, Copy)]
pub struct Message {
    pub window: HWND,
    pub id: u32,
    pub wparam: WPARAM,
    pub lparam: LPARAM,
}

type Handler = Box<dyn FnMut(Message) -> Option<LRESULT>>;

thread_local! {
    /// Of the only window that this thread has.
    static HANDLER: RefCell<Option<Handler>> = const { RefCell::new(None) };
}

/// Runs until it is dropped, which waits for the end of the thread.
pub struct MessageThread {
    /// Not an `HWND`, so that other threads can use it too.
    window: isize,
    thread: Option<JoinHandle<()>>,
}

impl MessageThread {
    /// Starts a thread of this name with a window, and calls `setup` there. If that fails, so
    /// does this.
    ///
    /// `handle` then gets each message with what `setup` has made, and may answer it; without an
    /// answer, Windows does what is usual. At the end, what `setup` has made is dropped on the
    /// thread, while the window still exists. A panic in `handle` ends the program.
    ///
    /// Own messages have numbers from `WM_APP` to 0xbffe. If one comes while `handle` is busy,
    /// because it called something that lets messages through, it waits for its turn. Others
    /// are then answered by Windows.
    pub fn start<State: 'static>(
        name: &str,
        kind: Kind,
        setup: impl FnOnce(HWND) -> io::Result<State> + Send + 'static,
        mut handle: impl FnMut(&mut State, Message) -> Option<LRESULT> + Send + 'static,
    ) -> io::Result<Self> {
        let (started, result) = mpsc::channel();
        let run = move || {
            let window = match Window::new(kind) {
                Ok(window) => window,
                Err(error) => return drop(started.send(Err(error))),
            };
            let mut state = match setup(window.0) {
                Ok(state) => state,
                Err(error) => return drop(started.send(Err(error))),
            };
            // It ends before the window does.
            let _handler = Installed::new(Box::new(move |message| handle(&mut state, message)));
            let _ = started.send(Ok(window.0.0 as isize));
            pass_messages();
        };
        let thread = thread::Builder::new().name(name.into()).spawn(run)?;
        match result.recv() {
            Ok(Ok(window)) => Ok(Self { window, thread: Some(thread) }),
            failed => {
                let ended = thread.join();
                match failed {
                    Ok(Err(error)) => Err(error),
                    _ => Err(io::Error::other(format!("the thread {name} ended: {ended:?}"))),
                }
            }
        }
    }

    pub fn window(&self) -> HWND {
        HWND(self.window as _)
    }

    /// Puts a message at the end of the queue.
    pub fn post(&self, id: u32, wparam: usize, lparam: isize) -> io::Result<()> {
        post(self.window(), id, WPARAM(wparam), LPARAM(lparam))
    }
}

impl Drop for MessageThread {
    fn drop(&mut self) {
        let Some(thread) = self.thread.take() else { return };
        // It fails while the queue is full.
        while !thread.is_finished() && self.post(END, 0, 0).is_err() {
            thread::sleep(RETRY_DELAY);
        }
        let _ = thread.join();
    }
}

/// The handler of this thread, with what it owns.
struct Installed;

impl Installed {
    fn new(handler: Handler) -> Self {
        HANDLER.set(Some(handler));
        Self
    }
}

impl Drop for Installed {
    fn drop(&mut self) {
        // First out of the cell, because dropping it can lead to more messages.
        drop(HANDLER.take());
    }
}

struct Window(HWND);

impl Window {
    fn new(kind: Kind) -> io::Result<Self> {
        let parent = match kind {
            Kind::MessageOnly => Some(HWND_MESSAGE),
            Kind::TopLevel => None,
        };
        // SAFETY: the texts live for ever, and `answer` has the signature that Windows expects.
        let window = unsafe {
            let program = HINSTANCE::from(GetModuleHandleW(None)?);
            let class = WNDCLASSW {
                lpfnWndProc: Some(answer),
                hInstance: program,
                lpszClassName: CLASS,
                ..Default::default()
            };
            // One is enough for all threads.
            if RegisterClassW(&class) == 0 && GetLastError() != ERROR_CLASS_ALREADY_EXISTS {
                return Err(io::Error::last_os_error());
            }
            let (style, no_name) = (WINDOW_EX_STYLE(0), PCWSTR::null());
            let program = Some(program);
            CreateWindowExW(
                style, CLASS, no_name, WS_POPUP, 0, 0, 0, 0, parent, None, program, None,
            )
        };
        Ok(Self(window?))
    }
}

impl Drop for Window {
    fn drop(&mut self) {
        // SAFETY: it belongs to this thread, and nobody else destroys it.
        if let Err(error) = unsafe { DestroyWindow(self.0) } {
            debug!("cannot destroy the window for messages: {error}");
        }
    }
}

/// Returns when `END` has come or the window is gone.
fn pass_messages() {
    let mut message = MSG::default();
    // SAFETY: `message` lives long enough. The answer is -1 for an error, which cannot happen
    // with these arguments, and 0 for the end.
    unsafe {
        while GetMessageW(&mut message, None, 0, 0).0 > 0 {
            DispatchMessageW(&message);
        }
    }
}

fn post(window: HWND, id: u32, wparam: WPARAM, lparam: LPARAM) -> io::Result<()> {
    // SAFETY: it only takes numbers, and fails if the window is gone.
    Ok(unsafe { PostMessageW(Some(window), id, wparam, lparam) }?)
}

/// Windows calls this for every message to the window, on the thread that it belongs to.
extern "system" fn answer(window: HWND, id: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    // Without its window, nobody could end the thread any more.
    if id == END || id == WM_DESTROY {
        // SAFETY: always allowed.
        unsafe { PostQuitMessage(0) };
        return LRESULT(0);
    }
    let message = Message { window, id, wparam, lparam };
    let answer = HANDLER.with(|handler| match handler.try_borrow_mut() {
        Ok(mut handler) => handler.as_mut().and_then(|handle| handle(message)),
        Err(_) if (WM_APP..END).contains(&id) => {
            if let Err(error) = post(window, id, wparam, lparam) {
                debug!("lost {message:?}: {error}");
            }
            Some(LRESULT(0))
        }
        Err(_) => None,
    });
    match answer {
        Some(answer) => answer,
        // Any program may send it, and Windows would destroy the window.
        None if id == WM_CLOSE => LRESULT(0),
        // SAFETY: these are the arguments that Windows has passed.
        None => unsafe { DefWindowProcW(window, id, wparam, lparam) },
    }
}
