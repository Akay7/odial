//! When odial takes the dial that the driver of ASUS reports to Windows. No test here takes the
//! real one: whoever runs them may be using it.

#![cfg(target_os = "windows")]

use std::io;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::Relaxed};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use odial::windows::radial::{self, Plan, RETRY, SETTLE, Step};
use tokio::sync::{Notify, watch};
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{
    PBT_APMRESUMEAUTOMATIC, PBT_APMSUSPEND, PostMessageW, WM_POWERBROADCAST,
};

const SHORT: Duration = Duration::from_millis(1);

// What to do when

/// What a plan wants, with the milliseconds since the start.
fn steps(plan: &mut Plan, start: Instant) -> Vec<(u128, Step)> {
    let mut steps = Vec::new();
    while let Some(next) = plan.next() {
        assert_eq!(plan.due(next - SHORT), None, "nothing before its time");
        let step = plan.due(next).expect("something to do at this time");
        steps.push((next.saturating_duration_since(start).as_millis(), step));
        assert!(steps.len() < 10, "it never ends: {steps:?}");
    }
    steps
}

/// The dial is on and taken.
fn taken(start: Instant) -> Plan {
    let mut plan = Plan::default();
    plan.switch(true, start);
    assert_eq!(steps(&mut plan, start), [(0, Step::Take)], "at once, and then it stays");
    plan
}

#[test]
fn while_the_dial_is_off_there_is_nothing_to_do() {
    let now = Instant::now();
    let mut plan = Plan::default();
    assert_eq!(plan.next(), None);
    assert_eq!(plan.due(now), None);
    plan.change_window(now);
    plan.touch(now);
    assert_eq!(steps(&mut plan, now), []);
    // This also comes at the start.
    plan.switch(false, now);
    assert_eq!(steps(&mut plan, now), [(0, Step::GiveBack)], "harmless");
}

#[test]
fn it_is_given_back_at_once_when_the_dial_goes_off() {
    let start = Instant::now();
    let mut plan = taken(start);
    // Nothing that was planned takes it again.
    plan.change_window(start);
    plan.change_window(start + SHORT);
    plan.switch(false, start + SHORT * 2);
    assert_eq!(steps(&mut plan, start), [(2, Step::GiveBack)]);
}

#[test]
fn going_off_and_on_takes_it_again() {
    let start = Instant::now();
    let mut plan = taken(start);
    plan.switch(false, start);
    plan.switch(true, start + SHORT);
    assert_eq!(steps(&mut plan, start), [(1, Step::Take)], "which gives the old one back first");
}

#[test]
fn another_window_takes_the_dial_again() {
    let start = Instant::now();
    let mut plan = taken(start);
    let change = start + Duration::from_secs(1);
    plan.change_window(change);
    assert_eq!(steps(&mut plan, change), [(SETTLE.as_millis(), Step::Take)]);
}

#[test]
fn further_changes_do_not_put_that_off_and_the_last_one_counts_too() {
    let start = Instant::now();
    let mut plan = taken(start);
    for time in [0, 30, 60, 80] {
        plan.change_window(start + Duration::from_millis(time));
    }
    // Windows decides about the last one after the first time.
    let settle = SETTLE.as_millis();
    assert_eq!(steps(&mut plan, start), [(settle, Step::Take), (settle + 80, Step::Take)]);
}

#[test]
fn a_late_look_takes_it_only_once() {
    let start = Instant::now();
    let mut plan = taken(start);
    plan.change_window(start);
    plan.change_window(start + SHORT);
    let late = start + SETTLE * 2;
    assert_eq!(plan.due(late), Some(Step::Take));
    assert_eq!(plan.due(late), None);
}

/// Windows does not always tell that it has given the dial to somebody else.
#[test]
fn each_touch_takes_the_dial_again() {
    let start = Instant::now();
    let mut plan = taken(start);
    let touch = start + Duration::from_secs(1);
    plan.touch(touch);
    assert_eq!(steps(&mut plan, touch), [(0, Step::Take)]);
}

#[test]
fn a_window_that_comes_just_before_a_touch_or_the_dial_counts_as_well() {
    let start = Instant::now();
    let half = SETTLE / 2;
    let expected = [(half.as_millis(), Step::Take), (SETTLE.as_millis(), Step::Take)];
    let mut plan = taken(start);
    plan.change_window(start);
    plan.touch(start + half);
    assert_eq!(steps(&mut plan, start), expected);

    let mut plan = Plan::default();
    plan.change_window(start);
    plan.switch(true, start + half);
    assert_eq!(steps(&mut plan, start), expected);

    let mut plan = Plan::default();
    plan.change_window(start);
    plan.switch(true, start + SETTLE);
    assert_eq!(steps(&mut plan, start), [(SETTLE.as_millis(), Step::Take)], "it has settled");
}

#[test]
fn a_refusal_is_not_for_ever() {
    let start = Instant::now();
    let mut plan = taken(start);
    plan.refuse(start);
    assert_eq!(steps(&mut plan, start), [(RETRY.as_millis(), Step::Take)]);
    // Another window comes first.
    plan.change_window(start);
    plan.refuse(start);
    assert_eq!(steps(&mut plan, start), [(SETTLE.as_millis(), Step::Take)]);
    plan.switch(false, start);
    plan.refuse(start);
    assert_eq!(steps(&mut plan, start), [(0, Step::GiveBack)], "it is off");
}

// With a pretend dial

#[derive(Default)]
struct Counts {
    /// How many have been taken so far.
    taken: AtomicUsize,
    /// How many of them are still there.
    now: AtomicUsize,
    /// The most that were there at the same time.
    most: AtomicUsize,
}

struct FakeDial(Arc<Counts>);

impl FakeDial {
    fn new(counts: &Arc<Counts>) -> Self {
        counts.taken.fetch_add(1, Relaxed);
        counts.most.fetch_max(counts.now.fetch_add(1, Relaxed) + 1, Relaxed);
        Self(counts.clone())
    }
}

impl Drop for FakeDial {
    fn drop(&mut self) {
        self.0.now.fetch_sub(1, Relaxed);
    }
}

struct Taking {
    dial: watch::Sender<bool>,
    touches: watch::Sender<bool>,
    switch: watch::Sender<Option<bool>>,
    /// Another window has come to the front.
    news: Arc<Notify>,
    /// Whether odial may act.
    is_here: Arc<AtomicBool>,
    /// Of the thread that has the dial.
    window: isize,
    counts: Arc<Counts>,
    task: tokio::task::JoinHandle<()>,
}

impl Taking {
    fn start(switch: Option<bool>) -> Self {
        let counts = Arc::new(Counts::default());
        let counted = counts.clone();
        Self::with(switch, counts, move || Ok(FakeDial::new(&counted)))
    }

    fn with(
        switch: Option<bool>,
        counts: Arc<Counts>,
        mut take: impl FnMut() -> io::Result<FakeDial> + Send + 'static,
    ) -> Self {
        let news = Arc::new(Notify::new());
        let thread = radial::start(move |_| take(), news.clone()).unwrap();
        let window = thread.window().0 as isize;
        let (dial, is_on) = watch::channel(false);
        let (touches, touched) = watch::channel(false);
        let (switch, switched) = watch::channel(switch);
        let is_here = Arc::new(AtomicBool::new(true));
        let asked = is_here.clone();
        let may_take = move || asked.load(Relaxed);
        let follow = radial::follow(thread, is_on, touched, switched, news.clone(), may_take);
        let task = tokio::spawn(follow);
        Self { dial, touches, switch, news, is_here, window, counts, task }
    }

    /// Waits until this is so. Much too long is a failure.
    async fn until(&self, what: &str, is_so: impl Fn(&Counts) -> bool) {
        until(what, || is_so(&self.counts)).await;
    }
}

async fn until(what: &str, is_so: impl Fn() -> bool) {
    let start = Instant::now();
    while !is_so() {
        assert!(start.elapsed() < Duration::from_secs(10), "never: {what}");
        tokio::time::sleep(SHORT).await;
    }
}

#[tokio::test]
async fn the_dial_is_taken_while_it_is_on() {
    let taking = Taking::start(Some(true));
    tokio::time::sleep(SETTLE).await;
    assert_eq!(taking.counts.taken.load(Relaxed), 0, "it is off at the start");
    taking.dial.send_replace(true);
    taking.until("taken", |counts| counts.now.load(Relaxed) == 1).await;
    tokio::time::sleep(SETTLE * 3).await;
    assert_eq!(taking.counts.now.load(Relaxed), 1, "kept without any touch");
    assert_eq!(taking.counts.taken.load(Relaxed), 1);
    taking.dial.send_replace(false);
    taking.until("given back", |counts| counts.now.load(Relaxed) == 0).await;
}

#[tokio::test]
async fn every_touch_takes_a_new_one_after_the_old_one_has_gone() {
    let taking = Taking::start(Some(true));
    taking.dial.send_replace(true);
    taking.until("taken", |counts| counts.taken.load(Relaxed) == 1).await;
    for count in 2..=4 {
        taking.touches.send_replace(true);
        taking.until("taken again", |counts| counts.taken.load(Relaxed) == count).await;
        taking.touches.send_replace(false);
        tokio::time::sleep(SHORT * 20).await;
        assert_eq!(taking.counts.taken.load(Relaxed), count, "lifting the finger does nothing");
        assert_eq!(taking.counts.now.load(Relaxed), 1);
    }
    assert_eq!(taking.counts.most.load(Relaxed), 1, "giving back is for the whole program");
}

#[tokio::test]
async fn another_window_takes_it_again() {
    let taking = Taking::start(Some(true));
    // Not a reason to do anything.
    taking.news.notify_one();
    tokio::time::sleep(SETTLE * 2).await;
    taking.dial.send_replace(true);
    taking.until("taken", |counts| counts.taken.load(Relaxed) == 1).await;
    tokio::time::sleep(SETTLE * 2).await;
    assert_eq!(taking.counts.taken.load(Relaxed), 1, "the window was there before");
    taking.news.notify_one();
    taking.until("taken again", |counts| counts.taken.load(Relaxed) == 2).await;
}

#[tokio::test]
async fn nothing_is_taken_while_odial_may_not_act() {
    let taking = Taking::start(Some(true));
    taking.is_here.store(false, Relaxed);
    taking.dial.send_replace(true);
    taking.touches.send_replace(true);
    tokio::time::sleep(SETTLE).await;
    assert_eq!(taking.counts.taken.load(Relaxed), 0);

    // Nobody tells that it may again.
    taking.is_here.store(true, Relaxed);
    taking.until("taken", |counts| counts.now.load(Relaxed) == 1).await;
    // The screen is locked, which brings another window to the front. odial does not know yet.
    taking.is_here.store(false, Relaxed);
    taking.news.notify_one();
    taking.until("given back", |counts| counts.now.load(Relaxed) == 0).await;
    assert_eq!(taking.counts.taken.load(Relaxed), 1);
}

#[tokio::test]
async fn without_the_driver_of_asus_nothing_is_taken() {
    let taking = Taking::start(None);
    taking.dial.send_replace(true);
    taking.touches.send_replace(true);
    tokio::time::sleep(SETTLE).await;
    assert_eq!(taking.counts.taken.load(Relaxed), 0);
    // It comes and goes, for example with an update, and the dial stays on.
    for count in 1..=2 {
        taking.switch.send_replace(Some(true));
        taking.until("taken", |counts| counts.now.load(Relaxed) == 1).await;
        assert_eq!(taking.counts.taken.load(Relaxed), count);
        taking.switch.send_replace(None);
        taking.until("given back", |counts| counts.now.load(Relaxed) == 0).await;
    }
}

#[tokio::test]
async fn it_goes_on_when_nobody_tells_about_the_driver() {
    let Taking { dial, switch, counts, touches: _touches, task, .. } = Taking::start(Some(true));
    drop(switch);
    dial.send_replace(true);
    until("taken", || counts.now.load(Relaxed) == 1).await;
    dial.send_replace(false);
    until("given back", || counts.now.load(Relaxed) == 0).await;
    assert!(!task.is_finished());
}

#[tokio::test]
async fn after_sleeping_it_is_taken_again() {
    let taking = Taking::start(Some(true));
    taking.dial.send_replace(true);
    taking.until("taken", |counts| counts.taken.load(Relaxed) == 1).await;
    let tell = |what: u32| {
        let window = HWND(taking.window as _);
        // SAFETY: it only takes numbers.
        unsafe { PostMessageW(Some(window), WM_POWERBROADCAST, WPARAM(what as _), LPARAM(0)) }
            .unwrap();
    };
    tell(PBT_APMSUSPEND);
    tokio::time::sleep(SETTLE * 2).await;
    assert_eq!(taking.counts.taken.load(Relaxed), 1, "it only falls asleep");
    tell(PBT_APMRESUMEAUTOMATIC);
    taking.until("taken again", |counts| counts.taken.load(Relaxed) == 2).await;
}

#[tokio::test]
async fn nothing_stays_taken_when_odial_ends() {
    let taking = Taking::start(Some(true));
    taking.dial.send_replace(true);
    taking.until("taken", |counts| counts.now.load(Relaxed) == 1).await;
    drop((taking.dial, taking.touches));
    taking.task.await.unwrap();
    assert_eq!(taking.counts.now.load(Relaxed), 0);
}

/// What the log says.
#[derive(Clone, Default)]
struct Lines(Arc<Mutex<Vec<u8>>>);

impl io::Write for Lines {
    fn write(&mut self, text: &[u8]) -> io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(text);
        Ok(text.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

#[tokio::test]
async fn each_refusal_is_told_once_and_tried_again() {
    let log = Lines::default();
    let writer = log.clone();
    // For all threads. The others in this file have nothing to warn of.
    let subscriber = tracing_subscriber::fmt().with_writer(move || writer.clone()).finish();
    tracing::subscriber::set_global_default(subscriber).unwrap();
    let counts = Arc::new(Counts::default());
    let tries = Arc::new(AtomicUsize::new(0));
    let (counted, tried) = (counts.clone(), tries.clone());
    let taking = Taking::with(Some(true), counts, move || match tried.fetch_add(1, Relaxed) {
        0 | 1 => Err(io::Error::other("not for you")),
        2 | 3 => Err(io::Error::other("not today")),
        _ => Ok(FakeDial::new(&counted)),
    });
    taking.dial.send_replace(true);
    until("tried", || tries.load(Relaxed) == 1).await;
    for count in 2..=5 {
        taking.touches.send_replace(true);
        until("tried", || tries.load(Relaxed) == count).await;
        taking.touches.send_replace(false);
    }
    taking.until("taken at last", |counts| counts.taken.load(Relaxed) == 1).await;
    let text = String::from_utf8(log.0.lock().unwrap().clone()).unwrap();
    for reason in ["not for you", "not today"] {
        assert_eq!(text.matches(reason).count(), 1, "{text}");
    }
}
