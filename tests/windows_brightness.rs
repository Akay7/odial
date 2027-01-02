//! Steps of the brightness on Windows. No test changes that of a real screen.

#![cfg(target_os = "windows")]

#[path = "shared/listener.rs"]
mod listener;

use std::io::{self, Write};
use std::sync::{Arc, Mutex, mpsc};
use std::thread;
use std::time::{Duration, Instant};

use odial::windows::brightness::{Level, Panel, Screen, explain, first, follow};
use windows::Win32::Foundation::{S_FALSE, S_OK};
use windows::Win32::System::Wmi::{WBEM_E_NOT_SUPPORTED, WBEM_S_TIMEDOUT};
use windows::core::{Error, HRESULT};

const NOTHING: [u8; 0] = [];

/// Remembers what was asked of it.
#[derive(Clone, Default)]
struct Simulated(Arc<Mutex<State>>);

#[derive(Default)]
struct State {
    percent: u8,
    reads: usize,
    sets: Vec<u8>,
    /// How long each change takes.
    delay: Duration,
    /// So many calls fail.
    failures: usize,
}

impl Simulated {
    fn at(percent: u8) -> Self {
        let screen = Self::default();
        screen.0.lock().unwrap().percent = percent;
        screen
    }

    fn fails(state: &mut State) -> io::Result<()> {
        if state.failures > 0 {
            state.failures -= 1;
            return Err(io::Error::other("no such screen"));
        }
        Ok(())
    }

    fn sets(&self) -> Vec<u8> {
        self.0.lock().unwrap().sets.clone()
    }
}

impl Screen for Simulated {
    fn brightness(&mut self) -> io::Result<u8> {
        let mut state = self.0.lock().unwrap();
        Self::fails(&mut state)?;
        state.reads += 1;
        Ok(state.percent)
    }

    fn set_brightness(&mut self, percent: u8) -> io::Result<()> {
        let mut state = self.0.lock().unwrap();
        Self::fails(&mut state)?;
        let delay = state.delay;
        state.sets.push(percent);
        // It lags behind while it changes.
        drop(state);
        thread::sleep(delay);
        Ok(())
    }
}

/// Waits for the end, but not for ever.
fn run(action: impl FnOnce() + Send + 'static) {
    let (done, ended) = mpsc::channel();
    thread::spawn(move || {
        action();
        let _ = done.send(());
    });
    ended.recv_timeout(Duration::from_secs(5)).expect("it does not end");
}

/// What a screen is set to by steps that come at once.
fn change(from: u8, steps: &[i32]) -> Vec<u8> {
    let mut screen = Simulated::at(from);
    Level::default().change(steps, Instant::now(), &mut screen).unwrap();
    screen.sets()
}

#[test]
fn a_step_is_two_percent_like_one_of_the_volume() {
    assert_eq!(change(50, &[1]), [52]);
    assert_eq!(change(50, &[-1]), [48]);
    assert_eq!(change(47, &[1]), [49]);
}

#[test]
fn it_stays_between_nothing_and_all() {
    assert_eq!(change(99, &[1]), [100]);
    assert_eq!(change(1, &[-1]), [0]);
    assert_eq!(change(100, &[1]), NOTHING, "there is nothing to change");
    assert_eq!(change(0, &[-1]), NOTHING);
    assert_eq!(change(98, &[1, 1, 1, -1]), NOTHING, "back where it was");
    assert_eq!(change(97, &[1, 1, 1, -1]), [98], "turning back works at once at the end");
}

#[test]
fn steps_that_wait_are_one_change() {
    assert_eq!(change(20, &[1; 10]), [40]);
}

/// The screen may still be on its way.
#[test]
fn it_goes_on_from_its_own_value_during_a_rotation() {
    let (mut screen, level, start) = (Simulated::at(50), Level::default(), Instant::now());
    for (step, expected) in [52, 54, 56].into_iter().enumerate() {
        let now = start + Duration::from_millis(900) * step as u32;
        level.change(&[1], now, &mut screen).unwrap();
        assert_eq!(screen.sets().last(), Some(&expected));
    }
    assert_eq!(screen.0.lock().unwrap().reads, 1);
}

#[test]
fn after_a_pause_it_asks_again() {
    let (mut screen, level, start) = (Simulated::at(50), Level::default(), Instant::now());
    level.change(&[1], start, &mut screen).unwrap();
    // By the user, for example
    screen.0.lock().unwrap().percent = 20;
    level.change(&[1], start + Duration::from_secs(1), &mut screen).unwrap();
    assert_eq!(screen.sets(), [52, 22]);
}

#[test]
fn after_a_failure_it_asks_again() {
    let (mut screen, level, now) = (Simulated::at(50), Level::default(), Instant::now());
    level.change(&[1], now, &mut screen).unwrap();
    screen.0.lock().unwrap().failures = 1;
    assert!(level.change(&[1], now, &mut screen).is_err());
    screen.0.lock().unwrap().percent = 52;
    level.change(&[1], now, &mut screen).unwrap();
    assert_eq!(screen.sets(), [52, 54]);
}

/// Windows tells older values in between, so the dial would jump back while it turns.
#[test]
fn a_value_that_was_just_set_is_known_without_asking() {
    let (mut screen, level, start) = (Simulated::at(50), Level::default(), Instant::now());
    assert_eq!(level.latest(start), None);
    level.change(&[1], start, &mut screen).unwrap();
    assert_eq!(level.latest(start), Some(52));
    assert_eq!(level.latest(start + Duration::from_millis(999)), Some(52));
    assert_eq!(level.latest(start + Duration::from_secs(1)), None, "by then it may be another");
    // At the end of the scale there is nothing to set, but the value is known.
    let later = start + Duration::from_secs(9);
    screen.0.lock().unwrap().percent = 100;
    level.change(&[1], later, &mut screen).unwrap();
    assert_eq!(level.latest(later), Some(100));
    screen.0.lock().unwrap().failures = 1;
    level.change(&[-1], later, &mut screen).unwrap_err();
    assert_eq!(level.latest(later), None, "nobody knows whether it was set");
}

/// The screen takes its time, and the dial does not wait for that.
#[test]
fn the_value_is_known_before_the_screen_has_it() {
    let level = Arc::new(Level::default());
    let mut screen = Simulated::at(50);
    screen.0.lock().unwrap().delay = Duration::from_millis(500);
    let (known, start) = (level.clone(), Instant::now());
    let changing = thread::spawn(move || level.change(&[1], start, &mut screen).unwrap());
    while known.latest(start).is_none() {
        assert!(start.elapsed() < Duration::from_secs(5), "it is never known");
        thread::sleep(Duration::from_millis(1));
    }
    assert_eq!(known.latest(start), Some(52));
    assert!(!changing.is_finished(), "only after the screen");
    changing.join().unwrap();
}

/// The first change takes until all steps are there.
struct Busy {
    screen: Simulated,
    all_sent: mpsc::Receiver<()>,
}

impl Screen for Busy {
    fn brightness(&mut self) -> io::Result<u8> {
        self.screen.brightness()
    }

    fn set_brightness(&mut self, percent: u8) -> io::Result<()> {
        self.screen.set_brightness(percent)?;
        // An error, at once, when the other end is gone.
        let _ = self.all_sent.recv();
        Ok(())
    }
}

#[test]
fn many_quick_steps_end_at_the_right_value_without_waiting_for_the_screen() {
    let screen = Simulated::at(0);
    let (sender, steps) = mpsc::channel();
    let (sending, all_sent) = mpsc::channel();
    let mut busy = Some(Busy { screen: screen.clone(), all_sent });
    thread::spawn(move || {
        for _ in 0..15 {
            sender.send(1).unwrap();
            thread::sleep(Duration::from_millis(1));
        }
        drop(sending);
    });
    run(move || follow(&Level::default(), steps, move || Ok(busy.take().expect("one is enough"))));
    let sets = screen.sets();
    assert_eq!(sets.last(), Some(&30));
    assert!(sets.len() <= 2, "those that came meanwhile are one change: {sets:?}");
}

#[derive(Clone, Default)]
struct Log(Arc<Mutex<Vec<u8>>>);

impl Write for Log {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0.lock().unwrap().write(bytes)
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

#[test]
fn without_a_screen_the_log_says_why_once_and_it_is_tried_again() {
    let log = Log::default();
    let writer = log.clone();
    listener::keep_another();
    let subscriber = tracing_subscriber::fmt().with_writer(move || writer.clone()).finish();
    let (sender, steps) = mpsc::channel();
    sender.send(1).unwrap();
    let screen = Simulated::at(50);
    let (connected, mut sender, mut tries) = (screen.clone(), Some(sender), 0);
    // Each try sends the next step, so that none of them waits together with another.
    let connect = move || {
        tries += 1;
        if tries == 4 {
            sender = None;
            return Ok(connected.clone());
        }
        sender.as_ref().unwrap().send(1).unwrap();
        Err(io::Error::other("no such screen"))
    };
    run(move || {
        tracing::subscriber::with_default(subscriber, || follow(&Level::default(), steps, connect))
    });
    let log = String::from_utf8(log.0.lock().unwrap().clone()).unwrap();
    assert_eq!(log.matches("no such screen").count(), 1, "{log}");
    assert_eq!(screen.sets(), [52]);
}

/// Windows itself has no texts for them.
#[test]
fn failures_of_wmi_are_explained() {
    let reason = |code: u32| explain(Error::from(HRESULT(code as i32)).into()).to_string();
    for missing in [0x8004_1002, 0x8004_100C, 0x8004_1010] {
        assert_eq!(reason(missing), "there is no built-in screen whose brightness can be changed");
    }
    assert_eq!(reason(0x8004_1003), "Windows does not allow it");
    assert_eq!(reason(0x8004_1001), "error 0x80041001 of WMI");
    // Others have a text in the language of the user.
    let other = reason(0x8007_0005);
    assert!(!other.contains("WMI") && !other.contains("FormatMessage"), "{other}");
}

#[test]
fn a_late_answer_is_no_missing_screen() {
    let kind =
        |code, object: Option<u8>| first(HRESULT(code), object).map_err(|error| error.kind());
    assert_eq!(kind(S_OK.0, Some(7)), Ok(7));
    assert_eq!(kind(S_FALSE.0, None), Err(io::ErrorKind::NotFound));
    assert_eq!(kind(WBEM_S_TIMEDOUT.0, None), Err(io::ErrorKind::TimedOut));
    let refused = first::<u8>(HRESULT(WBEM_E_NOT_SUPPORTED.0), None).unwrap_err();
    assert_eq!(explain(refused).kind(), io::ErrorKind::NotFound);
}

/// Only reads. A computer without a built-in screen has none, but can still be asked.
#[test]
fn the_real_screen_has_a_brightness() {
    let reading = Panel::connect().and_then(|mut panel| Ok((panel.brightness()?, panel)));
    match reading.map_err(explain) {
        Ok((percent, panel)) => {
            assert!(percent <= 100, "{percent}");
            // What it would send for a change. It is not sent.
            let (path, arguments) = panel.request(45).unwrap();
            let path = path.display().to_string();
            assert!(path.contains("WmiMonitorBrightnessMethods."), "{path}");
            // SAFETY: it only reads.
            let text = unsafe { arguments.GetObjectText(0) }.unwrap().display().to_string();
            for line in ["Timeout = 0;", "Brightness = 45;"] {
                assert!(text.contains(line), "{text}");
            }
        }
        Err(error) => {
            assert_eq!(error.kind(), io::ErrorKind::NotFound, "{error}");
            eprintln!("skipped: {error}");
        }
    }
}
