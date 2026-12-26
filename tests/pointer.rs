//! What the mouse may still do while a finger is on the dial. No test here sets a real hook: a
//! broken one would freeze the mouse of whoever runs them.

#![cfg(target_os = "windows")]

use std::io;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use odial::windows::output::MARK;
use odial::windows::pointer::{self, Button, Event, Gate, HOLD_LIMIT, MEMORY, RENEWAL, TAP_TIME};
use tokio::sync::watch;
use windows::Win32::UI::WindowsAndMessaging::{
    LLMHF_INJECTED, LLMHF_LOWER_IL_INJECTED, MSLLHOOKSTRUCT, WM_LBUTTONDOWN, WM_LBUTTONUP,
    WM_MBUTTONDOWN, WM_MBUTTONUP, WM_MOUSEHWHEEL, WM_MOUSEMOVE, WM_MOUSEWHEEL, WM_RBUTTONDOWN,
    WM_RBUTTONUP, WM_XBUTTONDOWN, WM_XBUTTONUP,
};

const PRESS: Event = Event::Press(Button::Left);
const RELEASE: Event = Event::Release(Button::Left);
const RIGHT_PRESS: Event = Event::Press(Button::Right);
const RIGHT_RELEASE: Event = Event::Release(Button::Right);
const SHORT: Duration = Duration::from_millis(1);

/// Held from the start.
struct Rig {
    gate: Gate,
    now: Instant,
}

impl Rig {
    fn held() -> Self {
        let mut rig = Self { gate: Gate::default(), now: Instant::now() };
        rig.gate.hold(rig.now);
        rig
    }

    fn released() -> Self {
        let mut rig = Self::held();
        rig.release();
        rig
    }

    fn release(&mut self) {
        self.gate.release(TAP_TIME, self.now);
    }

    fn wait(&mut self, time: Duration) {
        self.now += time;
    }

    /// The touch goes on for so long.
    fn go_on(&mut self, time: Duration) {
        let end = self.now + time;
        while self.now < end {
            self.wait(RENEWAL);
            self.gate.renew(self.now);
        }
    }

    fn passes(&mut self, event: Event) -> bool {
        self.gate.passes(event, self.now)
    }
}

#[test]
fn without_a_touch_everything_passes() {
    let mut gate = Gate::default();
    let now = Instant::now();
    assert!(gate.is_idle(now));
    for event in [Event::Move, PRESS, RELEASE, Event::Other] {
        assert!(gate.passes(event, now), "{event:?}");
    }
    // Letting go without holding is not the end of a touch.
    gate.release(TAP_TIME, now);
    assert!(gate.is_idle(now) && gate.passes(PRESS, now));
}

#[test]
fn a_touch_stops_movements_and_presses() {
    let mut rig = Rig::held();
    rig.go_on(Duration::from_secs(60));
    assert!(!rig.passes(Event::Move));
    assert!(!rig.passes(PRESS));
    assert!(!rig.passes(RELEASE), "its press never arrived");
    assert!(rig.passes(Event::Other), "the wheel, and what programs send");
    assert!(!rig.gate.is_idle(rig.now));
}

#[test]
fn a_moment_after_the_touch_only_presses_are_stopped() {
    let mut rig = Rig::released();
    rig.wait(TAP_TIME - SHORT);
    assert!(rig.passes(Event::Move) && rig.passes(Event::Other) && rig.passes(RELEASE));
    assert!(!rig.passes(PRESS));
    assert!(!rig.passes(RELEASE));
    assert!(!rig.gate.is_idle(rig.now));
}

#[test]
fn later_everything_passes() {
    let mut rig = Rig::released();
    rig.wait(TAP_TIME);
    assert!(rig.gate.is_idle(rig.now));
    for event in [Event::Move, PRESS, RELEASE, Event::Other] {
        assert!(rig.passes(event), "{event:?}");
    }
}

#[test]
fn a_button_pressed_before_the_touch_does_not_stay_down() {
    let mut rig = Rig::held();
    assert!(rig.passes(RELEASE));
}

#[test]
fn the_release_of_a_stopped_press_can_come_after_the_touch() {
    let mut rig = Rig::held();
    assert!(!rig.passes(PRESS));
    // However long the touch is.
    rig.go_on(MEMORY * 3);
    rig.release();
    rig.wait(MEMORY - SHORT);
    assert!(!rig.gate.is_idle(rig.now), "the hook is still needed");
    assert!(rig.passes(RIGHT_PRESS) && rig.passes(RIGHT_RELEASE), "another button");
    assert!(!rig.passes(RELEASE));
    assert!(rig.gate.is_idle(rig.now));
    assert!(rig.passes(PRESS) && rig.passes(RELEASE));
}

/// The hook does not see everything: Windows can drop it, and does not call it for a prompt or
/// a program of the administrator. A real button must not stay down for that.
#[test]
fn a_release_that_was_missed_is_forgotten_after_a_while() {
    let mut rig = Rig::held();
    assert!(!rig.passes(PRESS));
    rig.release();
    rig.wait(MEMORY);
    assert!(rig.gate.is_idle(rig.now));
    assert!(rig.passes(RELEASE), "of a press that the hook has not seen");
}

#[test]
fn a_release_that_was_missed_is_forgotten_with_the_next_touch() {
    let mut rig = Rig::held();
    assert!(!rig.passes(PRESS));
    rig.release();
    rig.wait(SHORT);
    // The button is pressed where the hook does not see it, and let go during the touch.
    rig.gate.hold(rig.now);
    assert!(rig.passes(RELEASE));
}

#[test]
fn a_release_that_was_missed_does_not_matter_for_the_next_click() {
    let mut rig = Rig::held();
    assert!(!rig.passes(PRESS));
    rig.release();
    rig.wait(TAP_TIME * 10);
    assert!(rig.passes(PRESS) && rig.passes(RELEASE));
    assert!(rig.gate.is_idle(rig.now));
}

#[test]
fn a_second_touch_can_begin_before_the_first_is_over() {
    let mut rig = Rig::released();
    rig.wait(TAP_TIME / 2);
    rig.gate.hold(rig.now);
    rig.wait(TAP_TIME);
    assert!(!rig.passes(Event::Move) && !rig.passes(PRESS) && !rig.passes(RELEASE));
    rig.release();
    rig.wait(TAP_TIME / 2);
    assert!(!rig.passes(PRESS), "the time counts anew");
    // Letting go twice does not make it longer.
    rig.release();
    assert!(!rig.passes(RELEASE));
    rig.wait(TAP_TIME / 2);
    assert!(rig.passes(PRESS));
}

/// So odial cannot freeze the mouse when it hangs.
#[test]
fn a_touch_that_nobody_renews_ends_by_itself() {
    let mut rig = Rig::held();
    rig.go_on(HOLD_LIMIT * 2);
    assert!(!rig.passes(PRESS));
    rig.wait(HOLD_LIMIT - SHORT);
    assert!(!rig.passes(Event::Move) && !rig.passes(RIGHT_PRESS));
    rig.wait(SHORT);
    assert!(rig.passes(Event::Move) && rig.passes(RIGHT_PRESS) && rig.passes(RIGHT_RELEASE));
    assert!(!rig.passes(RELEASE), "its press never arrived");
    assert!(rig.gate.is_idle(rig.now));
    // Nobody knows when the finger has really left, so no click is lost for that.
    rig.release();
    assert!(rig.gate.is_idle(rig.now) && rig.passes(PRESS) && rig.passes(RELEASE));
}

#[test]
fn a_touch_that_goes_on_after_all_is_held_again() {
    let mut rig = Rig::held();
    assert!(!rig.passes(PRESS));
    rig.wait(HOLD_LIMIT + SHORT);
    rig.gate.renew(rig.now);
    assert!(!rig.passes(Event::Move));
    assert!(!rig.passes(RELEASE), "still the same touch");
    rig.release();
    assert!(!rig.passes(PRESS));
}

#[test]
fn no_click_is_lost_where_the_driver_hides_taps() {
    let mut rig = Rig::held();
    rig.gate.release(Duration::ZERO, rig.now);
    assert!(rig.gate.is_idle(rig.now) && rig.passes(PRESS));
}

#[test]
fn the_messages_of_windows_are_understood() {
    let event = |kind, data: u32, flags| {
        let details = MSLLHOOKSTRUCT { mouseData: data << 16, flags, ..Default::default() };
        Event::new(kind, &details)
    };
    let cases = [
        (WM_MOUSEMOVE, 0, Event::Move),
        (WM_LBUTTONDOWN, 0, Event::Press(Button::Left)),
        (WM_LBUTTONUP, 0, Event::Release(Button::Left)),
        (WM_RBUTTONDOWN, 0, Event::Press(Button::Right)),
        (WM_RBUTTONUP, 0, Event::Release(Button::Right)),
        (WM_MBUTTONDOWN, 0, Event::Press(Button::Middle)),
        (WM_MBUTTONUP, 0, Event::Release(Button::Middle)),
        (WM_XBUTTONDOWN, 1, Event::Press(Button::Back)),
        (WM_XBUTTONUP, 1, Event::Release(Button::Back)),
        (WM_XBUTTONDOWN, 2, Event::Press(Button::Forward)),
        (WM_XBUTTONUP, 2, Event::Release(Button::Forward)),
        (WM_MOUSEWHEEL, 120, Event::Other),
        (WM_MOUSEHWHEEL, 120, Event::Other),
        (0x7fff, 0, Event::Other),
    ];
    for (kind, data, expected) in cases {
        assert_eq!(event(kind, data, 0), expected, "{kind:#x}");
        assert_eq!(event(kind, data, LLMHF_INJECTED), Event::Other, "sent by a program");
        let flags = LLMHF_INJECTED | LLMHF_LOWER_IL_INJECTED;
        assert_eq!(event(kind, data, flags), Event::Other, "by one with fewer rights");
    }
}

/// Also if Windows should not say that a program has sent it.
#[test]
fn what_odial_sends_passes_by_its_mark() {
    let details = MSLLHOOKSTRUCT { dwExtraInfo: MARK, ..Default::default() };
    assert_eq!(Event::new(WM_MBUTTONDOWN, &details), Event::Other);
}

// When there is a hook

/// Counts how many there are.
struct FakeHook(Arc<AtomicUsize>);

impl FakeHook {
    fn new(count: &Arc<AtomicUsize>) -> Self {
        count.fetch_add(1, Relaxed);
        Self(count.clone())
    }
}

impl Drop for FakeHook {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Relaxed);
    }
}

struct Holding {
    wanted: watch::Sender<bool>,
    switch: watch::Sender<Option<bool>>,
    hooks: Arc<AtomicUsize>,
    task: tokio::task::JoinHandle<()>,
}

impl Holding {
    fn start(switch: Option<bool>) -> Self {
        Self::with(switch, || {})
    }

    /// Calls `at_start` for each new hook, where Windows would call the hook.
    fn with(switch: Option<bool>, mut at_start: impl FnMut() + Send + 'static) -> Self {
        let hooks = Arc::new(AtomicUsize::new(0));
        let set = {
            let hooks = hooks.clone();
            move || {
                at_start();
                Ok(FakeHook::new(&hooks))
            }
        };
        let thread = pointer::start(set).unwrap();
        let (wanted, wish) = watch::channel(false);
        let (switch, switched) = watch::channel(switch);
        let task = tokio::spawn(pointer::follow(thread, wish, switched));
        Self { wanted, switch, hooks, task }
    }

    /// How long it takes until there are so many hooks. Much too long is a failure.
    async fn until(&self, count: usize) -> Duration {
        let start = Instant::now();
        while self.hooks.load(Relaxed) != count {
            assert!(start.elapsed() < Duration::from_secs(10), "never {count} hooks");
            tokio::time::sleep(SHORT).await;
        }
        start.elapsed()
    }
}

#[tokio::test]
async fn there_is_a_hook_from_the_touch_until_a_tap_would_have_clicked() {
    let holding = Holding::start(None);
    tokio::time::sleep(Duration::from_millis(50)).await;
    assert_eq!(holding.hooks.load(Relaxed), 0, "nothing delays the mouse without a touch");
    holding.wanted.send_replace(true);
    holding.until(1).await;
    // Another touch before the end gets a hook of its own.
    holding.wanted.send_replace(false);
    tokio::time::sleep(TAP_TIME / 3).await;
    holding.wanted.send_replace(true);
    tokio::time::sleep(TAP_TIME * 2).await;
    assert_eq!(holding.hooks.load(Relaxed), 1);
    holding.wanted.send_replace(false);
    let time = holding.until(0).await;
    assert!(time > TAP_TIME / 2, "gone after {time:?}");
}

#[tokio::test]
async fn the_hook_goes_at_once_where_the_driver_hides_taps() {
    let holding = Holding::start(Some(true));
    for _ in 0..3 {
        holding.wanted.send_replace(true);
        holding.until(1).await;
        holding.wanted.send_replace(false);
        let time = holding.until(0).await;
        assert!(time < TAP_TIME, "gone after {time:?}");
    }
    // The driver no longer does that.
    holding.switch.send_replace(None);
    holding.wanted.send_replace(true);
    holding.until(1).await;
    holding.wanted.send_replace(false);
    assert!(holding.until(0).await > TAP_TIME / 2);
}

/// What the hook is told about an event on this thread.
fn passes(kind: u32, flags: u32) -> bool {
    pointer::passes(kind, &MSLLHOOKSTRUCT { flags, ..Default::default() })
}

#[tokio::test]
async fn the_hook_stops_events_from_the_start_and_only_on_its_thread() {
    let answers = Arc::new(Mutex::new(Vec::new()));
    let ask = {
        let answers = answers.clone();
        move || {
            let kinds = [WM_MOUSEMOVE, WM_LBUTTONUP, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSEWHEEL];
            let mut new = kinds.map(|kind| passes(kind, 0)).to_vec();
            new.push(passes(WM_LBUTTONDOWN, LLMHF_INJECTED));
            *answers.lock().unwrap() = new;
        }
    };
    let holding = Holding::with(None, ask);
    holding.wanted.send_replace(true);
    holding.until(1).await;
    // The first release is that of a press before the touch.
    assert_eq!(*answers.lock().unwrap(), [false, true, false, false, true, true]);
    assert!(passes(WM_MOUSEMOVE, 0) && passes(WM_LBUTTONDOWN, 0));
}

/// The release may still come, and then it has to be stopped too.
#[tokio::test]
async fn after_a_stopped_press_the_hook_stays_for_a_while() {
    let press = || assert!(!passes(WM_LBUTTONDOWN, 0));
    let holding = Holding::with(Some(true), press);
    holding.wanted.send_replace(true);
    holding.until(1).await;
    holding.wanted.send_replace(false);
    let time = holding.until(0).await;
    assert!(time > MEMORY - RENEWAL, "gone after {time:?}");
}

/// The runtime of the test does nothing else meanwhile, as if odial hung.
#[tokio::test]
async fn the_hook_goes_by_itself_if_odial_hangs() {
    let holding = Holding::start(None);
    holding.wanted.send_replace(true);
    holding.until(1).await;
    std::thread::sleep(HOLD_LIMIT + RENEWAL);
    assert_eq!(holding.hooks.load(Relaxed), 0, "the mouse stays frozen");
    // The finger is still there when odial goes on.
    holding.until(1).await;
    holding.wanted.send_replace(false);
    holding.until(0).await;
}

#[tokio::test]
async fn a_long_touch_keeps_its_hook() {
    let sets = Arc::new(AtomicUsize::new(0));
    let count = sets.clone();
    let holding = Holding::with(None, move || {
        count.fetch_add(1, Relaxed);
    });
    holding.wanted.send_replace(true);
    holding.until(1).await;
    let start = Instant::now();
    while start.elapsed() < HOLD_LIMIT + RENEWAL * 2 {
        assert_eq!(holding.hooks.load(Relaxed), 1, "gone after {:?}", start.elapsed());
        tokio::time::sleep(SHORT).await;
    }
    assert_eq!(sets.load(Relaxed), 1);
}

/// Both ends of a fast tap can arrive before the task for the pointer runs.
#[tokio::test]
async fn a_touch_that_is_over_at_once_is_protected_too() {
    let sets = Arc::new(AtomicUsize::new(0));
    let count = sets.clone();
    let holding = Holding::with(None, move || {
        count.fetch_add(1, Relaxed);
    });
    for taps in 1..=3 {
        holding.wanted.send_replace(true);
        holding.wanted.send_replace(false);
        holding.until(1).await;
        let time = holding.until(0).await;
        assert!(time > TAP_TIME / 2, "gone after {time:?}");
        assert_eq!(sets.load(Relaxed), taps);
    }
    // Between two touches, too: the second one gets a hook of its own.
    holding.wanted.send_replace(true);
    holding.until(1).await;
    holding.wanted.send_replace(false);
    holding.wanted.send_replace(true);
    tokio::time::sleep(TAP_TIME).await;
    assert_eq!((holding.hooks.load(Relaxed), sets.load(Relaxed)), (1, 5));
}

#[tokio::test]
async fn the_hook_goes_when_nobody_wants_anything_any_more() {
    let holding = Holding::start(None);
    holding.wanted.send_replace(true);
    holding.until(1).await;
    let Holding { wanted, hooks, task, .. } = holding;
    drop(wanted);
    tokio::time::timeout(Duration::from_secs(5), task).await.expect("goes on").unwrap();
    assert_eq!(hooks.load(Relaxed), 0);
}

#[tokio::test]
async fn a_hook_that_cannot_be_set_is_tried_again_with_the_next_touch() {
    let hooks = Arc::new(AtomicUsize::new(0));
    let set = {
        let (hooks, mut tries) = (hooks.clone(), 0);
        move || {
            tries += 1;
            if tries == 1 { Err(io::Error::other("no")) } else { Ok(FakeHook::new(&hooks)) }
        }
    };
    let (wanted, wish) = watch::channel(false);
    let (switch, switched) = watch::channel(None);
    let task = tokio::spawn(pointer::follow(pointer::start(set).unwrap(), wish, switched));
    let holding = Holding { wanted, switch, hooks, task };
    holding.wanted.send_replace(true);
    tokio::time::sleep(Duration::from_millis(50)).await;
    holding.wanted.send_replace(false);
    tokio::time::sleep(Duration::from_millis(50)).await;
    holding.wanted.send_replace(true);
    holding.until(1).await;
}
