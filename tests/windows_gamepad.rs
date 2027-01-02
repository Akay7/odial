//! The controller that odial adds on Windows with the driver ViGEmBus. The driver of these tests
//! only writes down what it gets. Nothing is added to the computer, even if it has the real one.

#![cfg(target_os = "windows")]

use std::fs::{File, OpenOptions};
use std::io;
use std::os::windows::fs::OpenOptionsExt;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::time::Duration;

use odial::config::{Aim, Key, Wheel};
use odial::windows::gamepad::{self, Bus, Controls, Driver, Gamepad};
use windows::Win32::Storage::FileSystem::FILE_FLAG_OVERLAPPED;

/// For a computer that is busy.
const LIMIT: Duration = Duration::from_secs(60);

const PLUG_IN: u32 = 0x2a_a004;
const UNPLUG: u32 = 0x2a_a008;
const CHECK_VERSION: u32 = 0x2a_a00c;
const WAIT_READY: u32 = 0x2a_a010;
const SUBMIT: u32 = 0x2a_a808;

/// What the driver does with a request and its numbers.
type Answer = fn(u32, &[u32]) -> io::Result<()>;

#[derive(Default)]
struct Log {
    requests: Mutex<Vec<(u32, Vec<u8>)>>,
    news: Condvar,
}

impl Log {
    /// Waits for so many requests, and takes all.
    fn take(&self, count: usize) -> Vec<(u32, Vec<u8>)> {
        let all = self.requests.lock().unwrap();
        let (mut all, wait) =
            self.news.wait_timeout_while(all, LIMIT, |all| all.len() < count).unwrap();
        assert!(!wait.timed_out(), "only {all:x?}");
        std::mem::take(&mut *all)
    }
}

struct TestBus {
    log: Arc<Log>,
    answer: Answer,
}

impl Bus for TestBus {
    fn control(&self, code: u32, input: &[u8]) -> io::Result<()> {
        self.log.requests.lock().unwrap().push((code, input.to_vec()));
        self.log.news.notify_all();
        let numbers: Vec<_> =
            input.as_chunks().0.iter().map(|number| u32::from_le_bytes(*number)).collect();
        (self.answer)(code, &numbers)
    }
}

fn add(answer: Answer) -> (Gamepad, Arc<Log>) {
    add_within(LIMIT, answer)
}

fn add_within(limit: Duration, answer: Answer) -> (Gamepad, Arc<Log>) {
    let log = Arc::new(Log::default());
    let bus = TestBus { log: log.clone(), answer };
    (Gamepad::add_with(limit, move || Ok(bus)).unwrap(), log)
}

fn wait_until(is_so: impl Fn() -> bool) {
    let start = std::time::Instant::now();
    while !is_so() {
        assert!(start.elapsed() < LIMIT, "it takes too long");
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// Numbers of 32 bits, as the driver reads them.
fn bytes(numbers: &[u32]) -> Vec<u8> {
    numbers.iter().flat_map(|number| number.to_le_bytes()).collect()
}

/// The answer of a driver that has waited for too long.
fn late() -> io::Error {
    const WAIT_TIMEOUT: i32 = 258;
    io::Error::from_raw_os_error(WAIT_TIMEOUT)
}

fn invalid() -> io::Error {
    const ERROR_INVALID_PARAMETER: i32 = 87;
    io::Error::from_raw_os_error(ERROR_INVALID_PARAMETER)
}

#[test]
fn a_controller_is_added_used_and_removed() {
    // The first two numbers belong to controllers of others.
    let (gamepad, log) =
        add(
            |code, numbers| {
                if code == PLUG_IN && numbers[1] < 3 { Err(invalid()) } else { Ok(()) }
            },
        );
    // Its length, its number, the kind for an Xbox 360 controller, and the ids of that.
    let plug_in = |number| (PLUG_IN, bytes(&[16, number, 0, 0x028e_045e]));
    let expected = [
        (CHECK_VERSION, bytes(&[8, 1])),
        plug_in(1),
        plug_in(2),
        plug_in(3),
        (WAIT_READY, bytes(&[8, 3])),
    ];
    assert_eq!(log.take(5), expected);
    wait_until(|| gamepad.is_ready());

    let mut controls = Controls::default();
    controls.hold(Key::BTN_TL, true);
    gamepad.set(controls);
    controls.push(Aim::RightStick, (1.0, 0.0));
    gamepad.set(controls);
    let report = |last: [u32; 3]| (SUBMIT, bytes(&[&[20, 3][..], &last].concat()));
    assert_eq!(log.take(2), [report([0x0100, 0, 0]), report([0x0100, 0, 0x7fff])]);

    drop(gamepad);
    assert_eq!(log.take(1), [(UNPLUG, bytes(&[8, 3]))]);
}

#[test]
fn an_older_driver_without_the_wait_is_enough() {
    let (gamepad, _) = add(|code, _| if code == WAIT_READY { Err(invalid()) } else { Ok(()) });
    wait_until(|| gamepad.is_ready());
}

#[test]
fn a_driver_that_refuses_ends_it() {
    let (gamepad, log) = add(|code, _| if code == CHECK_VERSION { Err(invalid()) } else { Ok(()) });
    wait_until(|| gamepad.has_ended());
    assert!(!gamepad.is_ready());
    gamepad.set(Controls::default());
    assert_eq!(log.take(0).len(), 1);
    // It does not try for ever.
    let (gamepad, log) = add(|code, _| if code == PLUG_IN { Err(invalid()) } else { Ok(()) });
    wait_until(|| gamepad.has_ended());
    assert!((5..100).contains(&log.take(0).len()));
    // If it does not answer at all, it does not do so for the next number either.
    let (gamepad, log) = add(|code, _| if code == PLUG_IN { Err(late()) } else { Ok(()) });
    wait_until(|| gamepad.has_ended());
    assert_eq!(log.take(0).len(), 2);
    let open = || Err::<TestBus, _>(io::ErrorKind::NotFound.into());
    let gamepad = Gamepad::add_with(LIMIT, open).unwrap();
    wait_until(|| gamepad.has_ended());
    assert!(!gamepad.is_ready());
}

/// The driver only waits for a second, and Windows can need longer for the first one.
#[test]
fn a_controller_that_needs_longer_gets_ready() {
    static COUNT: AtomicU32 = AtomicU32::new(0);
    let (gamepad, log) = add(|code, _| {
        let is_early = code == WAIT_READY && COUNT.fetch_add(1, Ordering::Relaxed) < 3;
        if is_early { Err(late()) } else { Ok(()) }
    });
    wait_until(|| gamepad.is_ready());
    assert_eq!(log.take(0).iter().filter(|request| request.0 == WAIT_READY).count(), 4);
}

#[test]
fn a_controller_that_never_gets_ready_is_removed() {
    let limit = Duration::from_millis(150);
    let (gamepad, log) =
        add_within(limit, |code, _| if code == WAIT_READY { Err(late()) } else { Ok(()) });
    wait_until(|| gamepad.has_ended());
    assert!(!gamepad.is_ready());
    assert_eq!(log.take(0).last().unwrap().0, UNPLUG);
}

/// The driver drops a change if Windows has not asked for the last one yet. A lost release would
/// leave the button down.
#[test]
fn a_change_that_the_driver_refuses_is_sent_again() {
    static COUNT: AtomicU32 = AtomicU32::new(0);
    static TAKEN: Mutex<Vec<u32>> = Mutex::new(Vec::new());
    let (gamepad, _) = add(|code, numbers| {
        if code == SUBMIT {
            if COUNT.fetch_add(1, Ordering::Relaxed) % 3 != 2 {
                return Err(io::Error::from_raw_os_error(259));
            }
            TAKEN.lock().unwrap().push(numbers[2]);
        }
        Ok(())
    });
    wait_until(|| gamepad.is_ready());
    for button in [Key::BTN_TL, Key::BTN_TR] {
        let mut controls = Controls::default();
        controls.hold(button, true);
        gamepad.set(controls);
        gamepad.set(Controls::default());
    }
    wait_until(|| TAKEN.lock().unwrap().len() == 4);
    assert_eq!(*TAKEN.lock().unwrap(), [0x0100, 0, 0x0200, 0], "each one, and in order");
    assert!(gamepad.is_ready());
}

/// For example because it was uninstalled.
#[test]
fn a_controller_that_has_gone_is_not_ready() {
    let limit = Duration::from_millis(150);
    let (gamepad, _) =
        add_within(limit, |code, _| if code == SUBMIT { Err(invalid()) } else { Ok(()) });
    wait_until(|| gamepad.is_ready());
    gamepad.set(Controls::default());
    wait_until(|| gamepad.has_ended());
    assert!(!gamepad.is_ready());
}

/// Otherwise the button would be down until the time is over.
#[test]
fn a_controller_that_nobody_wants_goes_at_once() {
    for refused in [WAIT_READY, SUBMIT] {
        let answer: Answer = if refused == SUBMIT {
            |code, _| if code == SUBMIT { Err(late()) } else { Ok(()) }
        } else {
            |code, _| if code == WAIT_READY { Err(late()) } else { Ok(()) }
        };
        let (gamepad, log) = add_within(Duration::from_secs(3600), answer);
        wait_until(|| log.requests.lock().unwrap().iter().any(|request| request.0 == WAIT_READY));
        if refused == SUBMIT {
            wait_until(|| gamepad.is_ready());
            gamepad.set(Controls::default());
        }
        drop(gamepad);
        wait_until(|| log.requests.lock().unwrap().last().unwrap().0 == UNPLUG);
    }
}

#[test]
fn there_is_one_while_it_is_wanted() {
    let works: Answer = |_, _| Ok(());
    let fails: Answer = |_, _| Err(invalid());
    let mut slot = None;
    gamepad::keep(&mut slot, false, || unreachable!("nobody wants it"));
    assert!(slot.is_none());
    gamepad::keep(&mut slot, true, || None);
    assert!(slot.is_none(), "without the driver");
    gamepad::keep(&mut slot, true, || Some(add(fails).0));
    wait_until(|| slot.as_ref().unwrap().has_ended());
    // For example because the driver was installed since.
    gamepad::keep(&mut slot, true, || Some(add(works).0));
    wait_until(|| slot.as_ref().unwrap().is_ready());
    gamepad::keep(&mut slot, true, || unreachable!("there is one"));
    assert!(slot.as_ref().unwrap().is_ready());
    gamepad::keep(&mut slot, false, || unreachable!("nobody wants it"));
    assert!(slot.is_none());
}

/// The dial must not wait for it.
#[test]
fn nothing_waits_for_the_driver() {
    static GATE: Mutex<()> = Mutex::new(());
    let closed = GATE.lock().unwrap();
    let (gamepad, _) = add(|_, _| {
        drop(GATE.lock().unwrap_or_else(|error| error.into_inner()));
        Ok(())
    });
    gamepad.set(Controls::default());
    assert!(!gamepad.is_ready() && !gamepad.has_ended());
    drop(gamepad);
    drop(closed);
}

#[test]
fn each_button_is_the_one_of_an_xbox_controller() {
    let held = |button| {
        let mut controls = Controls::default();
        controls.hold(button, true);
        let held = controls.bytes();
        controls.hold(button, false);
        assert_eq!(controls, Controls::default(), "{button:?}");
        held
    };
    for (button, bits) in [
        (Key::BTN_DPAD_UP, 0x0001_u16),
        (Key::BTN_DPAD_DOWN, 0x0002),
        (Key::BTN_DPAD_LEFT, 0x0004),
        (Key::BTN_DPAD_RIGHT, 0x0008),
        (Key::BTN_START, 0x0010),
        (Key::BTN_SELECT, 0x0020),
        (Key::BTN_THUMBL, 0x0040),
        (Key::BTN_THUMBR, 0x0080),
        (Key::BTN_TL, 0x0100),
        (Key::BTN_TR, 0x0200),
        (Key::BTN_MODE, 0x0400),
        (Key::BTN_SOUTH, 0x1000),
        (Key::BTN_EAST, 0x2000),
        // X and Y, as the settings window names them.
        (Key::BTN_NORTH, 0x4000),
        (Key::BTN_WEST, 0x8000),
    ] {
        let [low, high] = bits.to_le_bytes();
        assert_eq!(held(button), [low, high, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0], "{button:?}");
    }
    assert_eq!(held(Key::BTN_TL2), [0, 0, 255, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    assert_eq!(held(Key::BTN_TR2), [0, 0, 0, 255, 0, 0, 0, 0, 0, 0, 0, 0]);
    for button in Wheel::GAMEPAD {
        assert_ne!(held(button), [0; 12], "{button:?}");
    }
}

/// Up is positive there, unlike on the screen.
#[test]
fn a_stick_is_pushed_all_the_way() {
    let pushed = |aim, place| {
        let mut controls = Controls::default();
        controls.push(aim, place);
        let axis = |at: usize| {
            let bytes = controls.bytes();
            i16::from_le_bytes([bytes[at], bytes[at + 1]])
        };
        [4, 6, 8, 10].map(axis)
    };
    assert_eq!(pushed(Aim::LeftStick, (1.0, 0.0)), [32767, 0, 0, 0]);
    assert_eq!(pushed(Aim::LeftStick, (0.0, -1.0)), [0, 32767, 0, 0]);
    assert_eq!(pushed(Aim::RightStick, (0.0, 1.0)), [0, 0, 0, -32767]);
    assert_eq!(pushed(Aim::RightStick, (-1.0, 0.0)), [0, 0, -32767, 0]);
    let mut controls = Controls::default();
    controls.push(Aim::RightStick, (0.6, 0.8));
    controls.push(Aim::RightStick, (0.0, 0.0));
    assert_eq!(controls, Controls::default());
}

// The real way to a driver, with other ones that every computer has

fn open(path: &str, limit: Duration) -> Driver {
    let mut options = OpenOptions::new();
    let options = options.read(true).write(true).custom_flags(FILE_FLAG_OVERLAPPED.0);
    Driver { file: options.open(path).unwrap(), limit }
}

#[test]
fn a_refusal_has_the_number_of_windows() {
    const ERROR_INVALID_FUNCTION: i32 = 1;
    let error = open(r"\\.\NUL", LIMIT).control(CHECK_VERSION, &[0; 8]).unwrap_err();
    assert_eq!(error.raw_os_error(), Some(ERROR_INVALID_FUNCTION), "{error}");
}

/// Windows can tell who has opened a file when others want it too, and answers only then.
#[test]
fn a_request_that_takes_too_long_is_given_up() {
    const FSCTL_REQUEST_OPLOCK_LEVEL_1: u32 = 0x0009_0000;
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("file");
    File::create(&path).unwrap();
    let mut driver = open(path.to_str().unwrap(), Duration::from_millis(50));
    let error = driver.control(FSCTL_REQUEST_OPLOCK_LEVEL_1, &[]).unwrap_err();
    assert_eq!(error.kind(), io::ErrorKind::TimedOut, "{error}");
    // Nothing is left of it, so the next one is a new one, and gets its answer.
    driver.limit = LIMIT;
    let other = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(100));
        File::open(path).unwrap()
    });
    driver.control(FSCTL_REQUEST_OPLOCK_LEVEL_1, &[]).unwrap();
    // It waits for this.
    drop(driver);
    other.join().unwrap();
}
