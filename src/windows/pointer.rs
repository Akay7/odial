//! Keeps the pointer still while a finger is on the dial, with a hook that sees all events of
//! mice and of the touchpad before the programs do.

use std::cell::Cell;
use std::io;
use std::time::{Duration, Instant};

use tokio::sync::watch;
use tokio::time::{sleep, timeout};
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
/// The pointer is free again so long after the last sign that the finger is still there. So
/// odial cannot freeze the mouse when it hangs.
pub const HOLD_LIMIT: Duration = Duration::from_secs(2);
/// How often there is such a sign.
pub const RENEWAL: Duration = Duration::from_millis(500);
/// How long after a touch the release of a stopped press can still come. Later it belongs to a
/// press that the hook has not seen, and stopping it would leave a button down.
pub const MEMORY: Duration = Duration::from_secs(3);

/// Own messages: a touch has begun, it goes on, and it has ended, with a tap time in
/// milliseconds.
const HOLD: u32 = WM_APP;
const RENEW: u32 = WM_APP + 1;
const RELEASE: u32 = WM_APP + 2;
/// The only timer of the window, and how often it looks whether the hook is still needed.
const TIMER: usize = 1;
const CHECK_PERIOD: Duration = Duration::from_millis(100);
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
    /// When the touch has ended, or ends if nobody renews it.
    end: Option<Instant>,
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
    const OPEN: Self = Self { held: false, end: None, taps_until: None, stopped: 0 };

    /// A finger has landed on the dial.
    pub fn hold(&mut self, now: Instant) {
        // Their releases have come where the hook does not see them.
        self.stopped = 0;
        self.renew(now);
    }

    /// It is still there.
    pub fn renew(&mut self, now: Instant) {
        self.held = true;
        self.end = Some(now + HOLD_LIMIT);
    }

    /// It has left.
    pub fn release(&mut self, tap_time: Duration, now: Instant) {
        if self.is_held(now) {
            self.end = Some(now);
            self.taps_until = Some(now + tap_time);
        }
        self.held = false;
    }

    pub fn is_held(&self, now: Instant) -> bool {
        self.held && is_before(now, self.end)
    }

    pub fn passes(&mut self, event: Event, now: Instant) -> bool {
        match event {
            Event::Move => !self.is_held(now),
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
                let is_stopped = self.stopped & bit(button) != 0 && self.remembers(now);
                self.stopped &= !bit(button);
                !is_stopped
            }
            Event::Other => true,
        }
    }

    /// Whether everything passes from now on, so that nobody needs to ask.
    pub fn is_idle(&self, now: Instant) -> bool {
        !self.stops_presses(now) && (self.stopped == 0 || !self.remembers(now))
    }

    fn stops_presses(&self, now: Instant) -> bool {
        self.is_held(now) || is_before(now, self.taps_until)
    }

    /// Whether `stopped` still counts.
    fn remembers(&self, now: Instant) -> bool {
        is_before(now, self.end.map(|end| end + MEMORY))
    }
}

fn is_before(now: Instant, end: Option<Instant>) -> bool {
    end.is_some_and(|end| now < end)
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
    fn hold(&mut self, window: HWND) {
        change_gate(Gate::hold);
        self.set_hook(window);
    }

    fn renew(&mut self, window: HWND) {
        let was_held = GATE.get().is_held(Instant::now());
        change_gate(Gate::renew);
        // It came too late, so the hook may be gone.
        if !was_held {
            self.set_hook(window);
        }
    }

    fn release(&mut self, window: HWND, tap_time: usize) {
        let tap_time = Duration::from_millis(tap_time as u64);
        change_gate(|gate, now| gate.release(tap_time, now));
        self.tidy(window);
    }

    /// A new one for each touch: Windows removes one that was too slow, and does not tell.
    fn set_hook(&mut self, window: HWND) {
        match (self.set)() {
            Ok(hook) => self.hook = Some(hook),
            Err(error) => warn!("cannot hold the pointer: {error}"),
        }
        // It comes again and again. SAFETY: it only takes numbers.
        let timer = unsafe { SetTimer(Some(window), TIMER, CHECK_PERIOD.as_millis() as u32, None) };
        if timer == 0 {
            // The gate opens in time all the same.
            debug!("no timer, so the hook can stay until the next touch");
        }
    }

    /// Removes the hook if it is no longer needed.
    fn tidy(&mut self, window: HWND) {
        if GATE.get().is_idle(Instant::now()) {
            self.hook = None;
            // SAFETY: it only takes numbers, and fails if there is no timer.
            let _ = unsafe { KillTimer(Some(window), TIMER) };
        }
    }
}

fn change_gate(change: impl FnOnce(&mut Gate, Instant)) {
    let mut gate = GATE.get();
    change(&mut gate, Instant::now());
    GATE.set(gate);
}

/// Whether an event may pass on this thread. All that the hook does.
pub fn passes(kind: u32, details: &MSLLHOOKSTRUCT) -> bool {
    let mut gate = GATE.get();
    let passes = gate.passes(Event::new(kind, details), Instant::now());
    GATE.set(gate);
    passes
}

/// Starts the thread that has the hook, which `set` sets each time. It has this thread for
/// itself, so that nothing else can delay the mouse.
pub fn start<Hook: 'static>(
    set: impl FnMut() -> io::Result<Hook> + Send + 'static,
) -> io::Result<MessageThread> {
    let setup = |_| Ok(Holder { set, hook: None });
    MessageThread::start("pointer", Kind::MessageOnly, setup, |holder, message| {
        match message.id {
            HOLD => holder.hold(message.window),
            RENEW => holder.renew(message.window),
            RELEASE => holder.release(message.window, message.wparam.0),
            WM_TIMER => holder.tidy(message.window),
            _ => return None,
        }
        Some(LRESULT(0))
    })
}

/// Holds the pointer while `wanted` is true. When its sender is gone, the thread ends, and the
/// hook with it. `switch` is that of `Dial::follow`.
///
/// It has to run on the thread that handles the touches: when that one hangs, the signs that a
/// touch goes on stop too.
pub async fn follow(
    thread: MessageThread,
    mut wanted: watch::Receiver<bool>,
    switch: watch::Receiver<Option<bool>>,
) {
    let mut is_held = false;
    loop {
        let limit = if is_held { RENEWAL } else { Duration::MAX };
        match timeout(limit, wanted.changed()).await {
            Ok(Ok(())) => {}
            Ok(Err(_)) => break,
            Err(_) => {
                post(&thread, RENEW, 0).await;
                continue;
            }
        }
        let hold = *wanted.borrow_and_update();
        // Only the last wish is kept. If it is to let go again, a whole touch came at once.
        if hold || !is_held {
            post(&thread, HOLD, 0).await;
        }
        if !hold {
            // The driver that switches the dial also hides taps from Windows.
            let tap_time = if switch.borrow().is_some() { Duration::ZERO } else { TAP_TIME };
            post(&thread, RELEASE, tap_time.as_millis() as usize).await;
        }
        is_held = hold;
    }
}

/// Tries again as long as the queue is full.
async fn post(thread: &MessageThread, id: u32, wparam: usize) {
    while let Err(error) = thread.post(id, wparam, 0) {
        debug!("cannot reach the thread of the pointer yet: {error}");
        sleep(RETRY_DELAY).await;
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
    // SAFETY: with this code, Windows passes such an event.
    if code == HC_ACTION as i32
        && !passes(kind.0 as u32, unsafe { &*(details.0 as *const MSLLHOOKSTRUCT) })
    {
        return LRESULT(1);
    }
    // SAFETY: these are the arguments that Windows has passed.
    unsafe { CallNextHookEx(None, code, kind, details) }
}
