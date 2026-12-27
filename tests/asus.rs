//! Living beside the dial of ASUS. The services are only asked, and all settings are in a key
//! of the test.

#![cfg(target_os = "windows")]

use std::io;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::{Arc, mpsc};
use std::time::{Duration, Instant};

use odial::windows::asus::{self, Hive, SERVICE, ServiceState};
use tokio::sync::watch;
use tokio::time::timeout;
use windows::Win32::Foundation::ERROR_FILE_NOT_FOUND;
use windows::Win32::System::Registry::{
    HKEY, HKEY_CURRENT_USER, KEY_SET_VALUE, REG_DWORD, REG_OPTION_VOLATILE, RegCreateKeyExW,
    RegDeleteKeyValueW, RegDeleteTreeW, RegSetValueExW,
};
use windows::Win32::System::Services::{
    SERVICE_CONTINUE_PENDING, SERVICE_PAUSE_PENDING, SERVICE_PAUSED, SERVICE_RUNNING,
    SERVICE_START_PENDING, SERVICE_STOP_PENDING, SERVICE_STOPPED,
};
use windows::core::{HSTRING, Owned, PCWSTR};

const PATIENCE: Duration = Duration::from_secs(10);

// The service

#[test]
fn any_state_but_stopped_is_in_the_way() {
    for state in [
        SERVICE_START_PENDING,
        SERVICE_RUNNING,
        SERVICE_STOP_PENDING,
        SERVICE_PAUSE_PENDING,
        SERVICE_PAUSED,
        SERVICE_CONTINUE_PENDING,
    ] {
        assert_eq!(ServiceState::from(state), ServiceState::Active, "{state:?}");
    }
    assert_eq!(ServiceState::from(SERVICE_STOPPED), ServiceState::Stopped);

    let reason = asus::why_in_the_way(Ok(ServiceState::Active)).unwrap();
    assert!(reason.contains("ASUSDialService"), "{reason}");
    for state in [ServiceState::Stopped, ServiceState::Missing] {
        assert_eq!(asus::why_in_the_way(Ok(state)), None);
    }
}

#[test]
fn an_answer_that_windows_refuses_counts_as_in_the_way() {
    let refused = || Err(io::Error::from(io::ErrorKind::PermissionDenied));
    let reason = asus::why_in_the_way(refused()).unwrap();
    let error = io::Error::from(io::ErrorKind::PermissionDenied).to_string();
    assert!(reason.contains(SERVICE) && reason.contains(&error), "{reason}");
    // The log has it only once.
    assert_eq!(asus::why_in_the_way(refused()), Some(reason));
}

#[test]
fn windows_knows_its_services() {
    let made_up = asus::service("odial-has-no-such-service").unwrap();
    assert_eq!(made_up, ServiceState::Missing);
    assert_eq!(asus::service("RpcSs").unwrap(), ServiceState::Active, "always runs");
    // Whatever it is here, there is an answer.
    asus::service(SERVICE).unwrap();
}

// The dial in the driver of the touchpad

/// The settings of a driver, in a key of their own that goes with this. If a test is killed,
/// it goes when the user signs out.
struct Settings(String);

fn make_key(path: &str) -> Owned<HKEY> {
    let mut key = HKEY::default();
    // SAFETY: the text lives long enough. The key is new, and only closed by its owner.
    unsafe {
        let (root, path, how) = (HKEY_CURRENT_USER, HSTRING::from(path), REG_OPTION_VOLATILE);
        let none = PCWSTR::null();
        RegCreateKeyExW(root, &path, None, none, how, KEY_SET_VALUE, None, &mut key, None)
            .ok()
            .unwrap();
        Owned::new(key)
    }
}

impl Settings {
    fn new(name: &str) -> Self {
        Self(format!(r"Software\odial-test-{}-{name}", std::process::id()))
    }

    /// As in a new installation, but with the dial switched on for good.
    fn with_dial(name: &str, is_on: u32) -> Self {
        let settings = Self::new(name);
        settings.set("MainParameters", "DIAL", 1);
        settings.set("AlgoParameters", "DIAL_PARAM_02", 2);
        settings.set("AlgoParameters", "DIAL_PARAM_07", is_on);
        settings
    }

    /// Makes the keys if they are not there.
    fn set(&self, part: &str, name: &str, value: u32) {
        let _whole = make_key(&self.0);
        let key = make_key(&format!(r"{}\{part}", self.0));
        // SAFETY: the key is open.
        let result = unsafe {
            let data = Some(value.to_ne_bytes());
            RegSetValueExW(
                *key,
                &HSTRING::from(name),
                None,
                REG_DWORD,
                data.as_ref().map(|data| &data[..]),
            )
        };
        result.ok().unwrap();
    }

    fn remove(&self, part: &str, name: &str) {
        let key = HSTRING::from(format!(r"{}\{part}", self.0));
        // SAFETY: both texts live long enough.
        let result = unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, &key, &HSTRING::from(name)) };
        result.ok().unwrap();
    }

    fn remove_all(&self) -> io::Result<()> {
        // SAFETY: the text lives long enough, and names a key of this test.
        match unsafe { RegDeleteTreeW(HKEY_CURRENT_USER, &HSTRING::from(&self.0)) } {
            // Not every test makes one.
            ERROR_FILE_NOT_FOUND => Ok(()),
            result => Ok(result.ok()?),
        }
    }

    fn switch(&self) -> watch::Receiver<Option<bool>> {
        asus::switch_in(Hive::User, &self.0, || true).unwrap()
    }
}

impl Drop for Settings {
    fn drop(&mut self) {
        if let Err(error) = self.remove_all() {
            let message = format!(r"HKEY_CURRENT_USER\{} is left behind: {error}", self.0);
            // A second panic would hide the first one.
            if std::thread::panicking() { eprintln!("{message}") } else { panic!("{message}") }
        }
    }
}

async fn next(switch: &mut watch::Receiver<Option<bool>>) -> Option<bool> {
    timeout(PATIENCE, switch.changed()).await.expect("no change").unwrap();
    *switch.borrow_and_update()
}

#[tokio::test]
async fn the_state_is_known_from_the_start() {
    for (value, expected) in [(0, false), (1, true)] {
        let settings = Settings::with_dial("start", value);
        assert_eq!(*settings.switch().borrow(), Some(expected));
    }
}

#[tokio::test]
async fn a_swipe_arrives() {
    let settings = Settings::with_dial("swipe", 0);
    let mut switch = settings.switch();
    for value in [1, 0, 1] {
        settings.set("AlgoParameters", "DIAL_PARAM_07", value);
        assert_eq!(next(&mut switch).await, Some(value == 1));
    }
    // Other settings are no news.
    settings.set("AlgoParameters", "DIAL_PARAM_02", 3);
    tokio::time::sleep(Duration::from_millis(200)).await;
    assert!(!switch.has_changed().unwrap());
}

#[tokio::test]
async fn without_a_dial_in_the_driver_odial_switches() {
    let missing = Settings::new("missing");
    assert_eq!(*missing.switch().borrow(), None);

    let off_for_good = Settings::with_dial("off", 1);
    off_for_good.set("MainParameters", "DIAL", 0);
    assert_eq!(*off_for_good.switch().borrow(), None);

    for (part, name) in [("MainParameters", "DIAL"), ("AlgoParameters", "DIAL_PARAM_07")] {
        let incomplete = Settings::with_dial("incomplete", 1);
        incomplete.remove(part, name);
        assert_eq!(*incomplete.switch().borrow(), None, "without {name}");
    }

    let unused = Settings::with_dial("unused", 1);
    let switch = asus::switch_in(Hive::User, &unused.0, || false).unwrap();
    assert_eq!(*switch.borrow(), None, "the touchpad has another driver");
}

#[tokio::test]
async fn the_dial_in_the_driver_can_go_and_come_back() {
    let settings = Settings::with_dial("update", 1);
    let mut switch = settings.switch();
    settings.set("MainParameters", "DIAL", 0);
    assert_eq!(next(&mut switch).await, None);
    settings.set("MainParameters", "DIAL", 1);
    assert_eq!(next(&mut switch).await, Some(true));
    // An update can remove everything and add it again.
    settings.remove_all().unwrap();
    assert_eq!(next(&mut switch).await, None);
    settings.set("MainParameters", "DIAL", 1);
    settings.set("AlgoParameters", "DIAL_PARAM_07", 0);
    assert_eq!(next(&mut switch).await, Some(false));
    settings.set("AlgoParameters", "DIAL_PARAM_07", 1);
    assert_eq!(next(&mut switch).await, Some(true));
}

/// By the time odial looks, there is a new key, and nobody tells about its changes yet.
#[tokio::test]
async fn an_update_that_is_over_at_once_is_noticed_at_once() {
    let settings = Settings::with_dial("fast", 0);
    let (entered, is_reading) = mpsc::channel();
    let (go_on, may_go_on) = mpsc::channel::<()>();
    let is_used = move || {
        let _ = entered.send(());
        // Also when the test has ended.
        let _ = may_go_on.recv_timeout(PATIENCE);
        true
    };
    go_on.send(()).unwrap();
    let mut switch = asus::switch_in(Hive::User, &settings.0, is_used).unwrap();
    is_reading.recv_timeout(PATIENCE).unwrap();
    settings.set("AlgoParameters", "DIAL_PARAM_02", 3);
    is_reading.recv_timeout(PATIENCE).unwrap();
    settings.remove_all().unwrap();
    settings.set("MainParameters", "DIAL", 1);
    settings.set("AlgoParameters", "DIAL_PARAM_07", 1);
    let start = Instant::now();
    for _ in 0..10 {
        go_on.send(()).unwrap();
    }
    assert_eq!(next(&mut switch).await, Some(true));
    assert!(start.elapsed() < Duration::from_secs(2), "after {:?}", start.elapsed());
}

/// Nobody tells that the touchpad has got its driver.
#[tokio::test]
async fn a_driver_that_comes_after_its_settings_is_noticed() {
    let settings = Settings::with_dial("late", 1);
    let is_there = Arc::new(AtomicBool::new(false));
    let is_used = {
        let is_there = is_there.clone();
        move || is_there.load(Relaxed)
    };
    let mut switch = asus::switch_in(Hive::User, &settings.0, is_used).unwrap();
    assert_eq!(*switch.borrow(), None);
    is_there.store(true, Relaxed);
    assert_eq!(next(&mut switch).await, Some(true));
    // The time that passed changes nothing about the news.
    let start = Instant::now();
    settings.set("AlgoParameters", "DIAL_PARAM_07", 0);
    assert_eq!(next(&mut switch).await, Some(false));
    assert!(start.elapsed() < Duration::from_secs(2), "after {:?}", start.elapsed());
}

/// Whether somebody waits for changes or for the key itself.
#[tokio::test]
async fn the_thread_ends_when_nobody_wants_to_know_any_more() {
    for settings in [Settings::with_dial("end", 1), Settings::new("end-missing")] {
        let (kept, ended) = mpsc::channel::<()>();
        let is_used = move || {
            let _ = &kept;
            true
        };
        let switch = asus::switch_in(Hive::User, &settings.0, is_used).unwrap();
        let other = switch.clone();
        drop(switch);
        tokio::time::sleep(Duration::from_millis(100)).await;
        assert_eq!(ended.try_recv(), Err(mpsc::TryRecvError::Empty), "ended too early");
        drop(other);
        let wait = move || ended.recv_timeout(Duration::from_secs(1));
        let end = tokio::task::spawn_blocking(wait).await.unwrap();
        assert_eq!(end, Err(mpsc::RecvTimeoutError::Disconnected), "goes on");
    }
}

/// Whatever the driver is where the tests run.
#[tokio::test]
async fn the_real_driver_can_be_asked() {
    let _: Option<bool> = *asus::switch().borrow();
}
