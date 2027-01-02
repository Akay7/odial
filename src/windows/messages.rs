//! A thread with a window that nobody sees. Much of what Windows tells a program only comes as a
//! message to a window: touches, other windows, the end of the session.

use std::cell::RefCell;
use std::collections::VecDeque;
use std::io;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, mpsc};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use tracing::debug;
use windows::Win32::Foundation::{
    ERROR_CLASS_ALREADY_EXISTS, GetLastError, HINSTANCE, HWND, LPARAM, LRESULT, WPARAM,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetMessageW, HWND_MESSAGE,
    InSendMessage, MSG, PostMessageW, PostQuitMessage, RegisterClassW, WINDOW_EX_STYLE, WM_APP,
    WM_CLOSE, WM_DESTROY, WNDCLASSW, WS_POPUP,
};
use windows::core::{PCWSTR, w};

const CLASS: PCWSTR = w!("odial-messages");
/// The last of the numbers that a program may use as it likes. Ends the thread.
const END: u32 = 0xbfff;
const RETRY_DELAY: Duration = Duration::from_millis(10);

/// Who else can find the window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// Only who looks for windows of this kind. It gets nothing that goes to all windows.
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
    /// Own messages that came while the handler was busy.
    static WAITING: RefCell<VecDeque<Message>> = const { RefCell::new(VecDeque::new()) };
    /// Whether the owner wants the thread to end.
    static ENDING: RefCell<Arc<AtomicBool>> = RefCell::default();
}

/// Runs until it is dropped, which waits for the end of the thread.
pub struct MessageThread {
    /// Not an `HWND`, so that other threads can use it too.
    window: isize,
    ending: Arc<AtomicBool>,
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
    /// because it called something that lets messages through, it waits for its turn, and
    /// whoever has sent it goes on without an answer. So they should be posted, and must not
    /// have pointers to what the sender only lends. Others are then answered by Windows.
    /// `PostThreadMessageW` does not reach `handle`: such a message has no window.
    ///
    /// Other programs cannot end the thread. If that is not enough for the owner, a channel in
    /// what `setup` makes tells by its closing that the thread is gone.
    pub fn start<State: 'static>(
        name: &str,
        kind: Kind,
        setup: impl FnOnce(HWND) -> io::Result<State> + Send + 'static,
        mut handle: impl FnMut(&mut State, Message) -> Option<LRESULT> + Send + 'static,
    ) -> io::Result<Self> {
        let (started, result) = mpsc::channel();
        let ending = Arc::new(AtomicBool::new(false));
        let is_ending = ending.clone();
        let run = move || {
            ENDING.set(is_ending);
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
            Ok(Ok(window)) => Ok(Self { window, ending, thread: Some(thread) }),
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

    /// The same, but tries again as long as the queue is full.
    pub async fn deliver(&self, id: u32, wparam: usize) {
        while let Err(error) = self.post(id, wparam, 0) {
            debug!("cannot reach a thread for messages yet: {error}");
            tokio::time::sleep(RETRY_DELAY).await;
        }
    }
}

impl Drop for MessageThread {
    fn drop(&mut self) {
        let Some(thread) = self.thread.take() else { return };
        self.ending.store(true, Ordering::Release);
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
            // Windows never posts that one, so it is from somebody else.
            if message.message != WM_DESTROY {
                DispatchMessageW(&message);
            }
        }
    }
}

fn post(window: HWND, id: u32, wparam: WPARAM, lparam: LPARAM) -> io::Result<()> {
    // SAFETY: it only takes numbers, and fails if the window is gone.
    Ok(unsafe { PostMessageW(Some(window), id, wparam, lparam) }?)
}

/// Windows calls this for every message to the window, on the thread that it belongs to.
extern "system" fn answer(window: HWND, id: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    let is_end = match id {
        // Any program may send both.
        END => ENDING.with_borrow(|ending| ending.load(Ordering::Acquire)),
        // Without its window, nobody could end the thread any more.
        // SAFETY: it only asks whether this message came from another thread.
        WM_DESTROY => !unsafe { InSendMessage() }.as_bool(),
        _ => false,
    };
    if is_end {
        // SAFETY: always allowed.
        unsafe { PostQuitMessage(0) };
    }
    if id == END || id == WM_DESTROY {
        return LRESULT(0);
    }
    let message = Message { window, id, wparam, lparam };
    let answer = match hand_over(message) {
        Ok(answer) => {
            while let Some(message) = WAITING.with_borrow_mut(VecDeque::pop_front) {
                let _ = hand_over(message);
            }
            answer
        }
        Err(Busy) if (WM_APP..END).contains(&id) => {
            WAITING.with_borrow_mut(|waiting| waiting.push_back(message));
            Some(LRESULT(0))
        }
        Err(Busy) => None,
    };
    match answer {
        Some(answer) => answer,
        // Any program may send it, and Windows would destroy the window.
        None if id == WM_CLOSE => LRESULT(0),
        // SAFETY: these are the arguments that Windows has passed.
        None => unsafe { DefWindowProcW(window, id, wparam, lparam) },
    }
}

/// The handler is further up in the calls of this thread.
struct Busy;

fn hand_over(message: Message) -> Result<Option<LRESULT>, Busy> {
    HANDLER.with(|handler| {
        let mut handler = handler.try_borrow_mut().map_err(|_| Busy)?;
        Ok(handler.as_mut().and_then(|handle| handle(message)))
    })
}
