//! Keeps the pointer still while a finger is on the dial, with a hook that sees all events of
//! mice and of the touchpad before the programs do.

use std::cell::Cell;
use std::io;
use std::time::{Duration, Instant};

use tokio::sync::watch;
use tokio::time::sleep;
use tracing::{debug, warn};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, HC_ACTION, HHOOK, KillTimer, LLMHF_INJECTED, MSLLHOOKSTRUCT, SetTimer,
    SetWindowsHookExW, UnhookWindowsHookEx, WH_MOUSE_LL, WM_APP, WM_LBUTTONDOWN, WM_LBUTTONUP,
    WM_MBUTTONDOWN, WM_MBUTTONUP, WM_MOUSEMOVE, WM_RBUTTONDOWN, WM_RBUTTONUP, WM_TIMER,
    WM_XBUTTONDOWN, WM_XBUTTONUP, XBUTTON1,
};

use super::messages::{Kind, MessageThread};
use super::output::MARK;

/// Windows makes the click of a tap only when the finger has left. This is how long after that
/// it can come. Not measured yet.
pub const TAP_TIME: Duration = Duration::from_millis(300);

/// Own messages: hold the pointer, and let it go with a tap time in milliseconds.
const HOLD: u32 = WM_APP;
const RELEASE: u32 = WM_APP + 1;
/// The only timer of the window.
const TIMER: usize = 1;
/// Only for a full queue of messages.
const RETRY_DELAY: Duration = Duration::from_millis(10);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Button {
    Left,
    Right,
    Middle,
    Back,
    Forward,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    Move,
    Press(Button),
    Release(Button),
    /// Always passes: the wheel, and everything that comes from a program.
    Other,
}

impl Event {
    /// From what Windows passes to the hook.
    pub fn new(kind: u32, details: &MSLLHOOKSTRUCT) -> Self {
        // A function of the dial can click and scroll.
        if details.flags & LLMHF_INJECTED != 0 || details.dwExtraInfo == MARK {
            return Self::Other;
        }
        let extra = || {
            let number = (details.mouseData >> 16) as u16;
            if number == XBUTTON1 { Button::Back } else { Button::Forward }
        };
        match kind {
            WM_MOUSEMOVE => Self::Move,
            WM_LBUTTONDOWN => Self::Press(Button::Left),
            WM_LBUTTONUP => Self::Release(Button::Left),
            WM_RBUTTONDOWN => Self::Press(Button::Right),
            WM_RBUTTONUP => Self::Release(Button::Right),
            WM_MBUTTONDOWN => Self::Press(Button::Middle),
            WM_MBUTTONUP => Self::Release(Button::Middle),
            WM_XBUTTONDOWN => Self::Press(extra()),
            WM_XBUTTONUP => Self::Release(extra()),
            _ => Self::Other,
        }
    }
}

/// Decides which events may pass. Pure.
#[derive(Debug, Clone, Copy)]
pub struct Gate {
    held: bool,
    /// Until when a press is the click of a tap that has ended.
    taps_until: Option<Instant>,
    /// The buttons whose press was stopped, one bit for each.
    stopped: u8,
}

impl Default for Gate {
    fn default() -> Self {
        Self::OPEN
    }
}

impl Gate {
    const OPEN: Self = Self { held: false, taps_until: None, stopped: 0 };

    /// A finger is on the dial.
    pub fn hold(&mut self) {
        self.held = true;
    }

    /// It has left.
    pub fn release(&mut self, tap_time: Duration, now: Instant) {
        if std::mem::take(&mut self.held) {
            self.taps_until = Some(now + tap_time);
        }
    }

    pub fn passes(&mut self, event: Event, now: Instant) -> bool {
        match event {
            Event::Move => !self.held,
            Event::Press(button) => {
                let passes = !self.stops_presses(now);
                if passes {
                    self.stopped &= !bit(button);
                } else {
                    self.stopped |= bit(button);
                }
                passes
            }
            // Its press may have been before the touch, and the button must not stay down.
            Event::Release(button) => {
                let passes = self.stopped & bit(button) == 0;
                self.stopped &= !bit(button);
                passes
            }
            Event::Other => true,
        }
    }

    /// Whether everything passes from now on, so that nobody needs to ask.
    pub fn is_idle(&self, now: Instant) -> bool {
        !self.stops_presses(now) && self.stopped == 0
    }

    fn stops_presses(&self, now: Instant) -> bool {
        self.held || self.taps_until.is_some_and(|end| now < end)
    }
}

fn bit(button: Button) -> u8 {
    1 << button as u8
}

thread_local! {
    /// For the hook, which gets no data of its own. Windows calls it on the thread that set it.
    static GATE: Cell<Gate> = const { Cell::new(Gate::OPEN) };
}

/// Has the hook while the gate needs it.
struct Holder<Hook, Set> {
    set: Set,
    hook: Option<Hook>,
}

impl<Hook, Set: FnMut() -> io::Result<Hook>> Holder<Hook, Set> {
    fn hold(&mut self) {
        change_gate(Gate::hold);
        // A new one for each touch: Windows removes one that was too slow, and does not tell.
        match (self.set)() {
            Ok(hook) => self.hook = Some(hook),
            Err(error) => warn!("cannot hold the pointer: {error}"),
        }
    }

    fn release(&mut self, window: HWND, tap_time: usize) {
        let tap_time = Duration::from_millis(tap_time as u64);
        change_gate(|gate| gate.release(tap_time, Instant::now()));
        if !self.tidy(window) {
            // It comes again and again. SAFETY: it only takes numbers.
            let timer = unsafe { SetTimer(Some(window), TIMER, tap_time.as_millis() as u32, None) };
            if timer == 0 {
                debug!("no timer, so the hook stays until the next touch");
            }
        }
    }

    /// Removes the hook if it is no longer needed, and tells whether there is none.
    fn tidy(&mut self, window: HWND) -> bool {
        let is_idle = GATE.get().is_idle(Instant::now());
        if is_idle {
            self.hook = None;
            // SAFETY: it only takes numbers, and fails if there is no timer.
            let _ = unsafe { KillTimer(Some(window), TIMER) };
        }
        is_idle
    }
}

fn change_gate(change: impl FnOnce(&mut Gate)) {
    let mut gate = GATE.get();
    change(&mut gate);
    GATE.set(gate);
}

/// Starts the thread that has the hook, which `set` sets each time. It has this thread for
/// itself, so that nothing else can delay the mouse.
pub fn start<Hook: 'static>(
    set: impl FnMut() -> io::Result<Hook> + Send + 'static,
) -> io::Result<MessageThread> {
    let setup = |_| Ok(Holder { set, hook: None });
    MessageThread::start("pointer", Kind::MessageOnly, setup, |holder, message| {
        match message.id {
            HOLD => holder.hold(),
            RELEASE => holder.release(message.window, message.wparam.0),
            WM_TIMER => drop(holder.tidy(message.window)),
            _ => return None,
        }
        Some(LRESULT(0))
    })
}

/// Holds the pointer while `wanted` is true. When its sender is gone, the thread ends, and the
/// hook with it. `switch` is that of `Dial::follow`.
pub async fn follow(
    thread: MessageThread,
    mut wanted: watch::Receiver<bool>,
    switch: watch::Receiver<Option<bool>>,
) {
    while wanted.changed().await.is_ok() {
        loop {
            // The driver that switches the dial also hides taps from Windows.
            let tap_time = if switch.borrow().is_some() { Duration::ZERO } else { TAP_TIME };
            let hold = *wanted.borrow_and_update();
            let (id, time) = if hold { (HOLD, 0) } else { (RELEASE, tap_time.as_millis()) };
            match thread.post(id, time as usize, 0) {
                Ok(()) => break,
                Err(error) => debug!("cannot reach the thread of the pointer yet: {error}"),
            }
            sleep(RETRY_DELAY).await;
        }
    }
}

/// Sees all events of the mouse while it exists.
pub struct MouseHook(HHOOK);

impl MouseHook {
    /// Only for a thread that handles its messages at once: the mouse waits for it.
    pub fn new() -> io::Result<Self> {
        // SAFETY: `on_mouse` has the signature that Windows expects, and lives for ever.
        let hook = unsafe {
            let program = GetModuleHandleW(None)?;
            SetWindowsHookExW(WH_MOUSE_LL, Some(on_mouse), Some(program.into()), 0)
        };
        Ok(Self(hook?))
    }
}

impl Drop for MouseHook {
    fn drop(&mut self) {
        // SAFETY: this thread has set it. It fails if Windows has removed it already.
        let _ = unsafe { UnhookWindowsHookEx(self.0) };
    }
}

/// Must be fast, because Windows waits for it: no log, no lock and no memory.
extern "system" fn on_mouse(code: i32, kind: WPARAM, details: LPARAM) -> LRESULT {
    if code == HC_ACTION as i32 {
        // SAFETY: with this code, Windows passes such an event.
        let event = Event::new(kind.0 as u32, unsafe { &*(details.0 as *const MSLLHOOKSTRUCT) });
        let mut gate = GATE.get();
        let passes = gate.passes(event, Instant::now());
        GATE.set(gate);
        if !passes {
            return LRESULT(1);
        }
    }
    // SAFETY: these are the arguments that Windows has passed.
    unsafe { CallNextHookEx(None, code, kind, details) }
}
