//! Whether a window of this program has been in front. A new one may only raise itself as long as
//! Windows has kept it behind: afterwards, the user can have chosen another one.

use std::io;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, OnceLock};
use std::thread::sleep;
use std::time::Duration;

use odial::windows::events::{self, Events};
use odial::windows::messages::{Kind, Message, MessageThread};
use windows::Win32::Foundation::{HWND, LRESULT};
use windows::Win32::UI::WindowsAndMessaging::{
    EVENT_SYSTEM_FOREGROUND, GetForegroundWindow, GetWindowThreadProcessId,
};

/// How often to look after each change, and how long to wait in between. That is a number and not
/// a time, so that a busy computer does not look less often.
const LOOKS: usize = 50;
const LOOK_DELAY: Duration = Duration::from_millis(2);

/// Of this program, until it ends.
static OWN: OnceLock<Front> = OnceLock::new();

/// Follows which window is in front, on a thread that has nothing else to do.
pub struct Front {
    has_been: Arc<AtomicBool>,
    _thread: MessageThread,
}

impl Front {
    /// `in_front` says which window it is.
    pub fn follow_with(in_front: impl Fn() -> HWND + Send + 'static) -> io::Result<Self> {
        let has_been = Arc::new(AtomicBool::new(false));
        let seen = has_been.clone();
        let setup = |own| Events::everywhere(own, EVENT_SYSTEM_FOREGROUND);
        let handle = move |_: &mut Events, message: Message| {
            if message.id != events::NEWS {
                return None;
            }
            events::seen();
            // Windows also tells this about a window that it keeps behind. So only what is really
            // in front counts. For a moment that can still be the window before, or none.
            for _ in 0..LOOKS {
                if seen.load(Ordering::Relaxed) || is_own(in_front()) {
                    seen.store(true, Ordering::Relaxed);
                    break;
                }
                sleep(LOOK_DELAY);
            }
            Some(LRESULT(0))
        };
        let thread = MessageThread::start("front", Kind::MessageOnly, setup, handle)?;
        Ok(Self { has_been, _thread: thread })
    }

    /// Whether it was seen in front since the start.
    pub fn has_been(&self) -> bool {
        self.has_been.load(Ordering::Relaxed)
    }
}

fn is_own(window: HWND) -> bool {
    let mut process = 0;
    // SAFETY: only the number of the process is written. It stays 0 if there is no such window.
    unsafe { GetWindowThreadProcessId(window, Some(&mut process)) };
    process == std::process::id()
}

/// Has to be called before the window opens.
pub fn follow() -> io::Result<()> {
    if OWN.get().is_none() {
        // SAFETY: always allowed.
        let _ = OWN.set(Front::follow_with(|| unsafe { GetForegroundWindow() })?);
    }
    Ok(())
}

/// Without `follow`, nobody knows, and the answer is no.
pub fn has_been() -> bool {
    OWN.get().is_some_and(Front::has_been)
}
