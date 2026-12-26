//! Living beside the dial of ASUS. The services are only asked, and all settings are in a key
//! of the test.

#![cfg(target_os = "windows")]

use std::io;
use std::sync::mpsc;
use std::time::Duration;

use odial::windows::asus::{self, Hive, SERVICE, ServiceState};
use tokio::sync::watch;
use tokio::time::timeout;
use windows::Win32::System::Registry::{
    HKEY_CURRENT_USER, REG_DWORD, RegDeleteKeyValueW, RegDeleteTreeW, RegSetKeyValueW,
};
use windows::Win32::System::Services::{
    SERVICE_CONTINUE_PENDING, SERVICE_PAUSE_PENDING, SERVICE_PAUSED, SERVICE_RUNNING,
    SERVICE_START_PENDING, SERVICE_STOP_PENDING, SERVICE_STOPPED,
};
use windows::core::HSTRING;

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

/// The settings of a driver, in a key of their own that goes with this.
struct Settings(String);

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

    fn part(&self, part: &str) -> HSTRING {
        format!(r"{}\{part}", self.0).into()
    }

    /// Makes the key if it is not there.
    fn set(&self, part: &str, name: &str, value: u32) {
        let (key, name) = (self.part(part), HSTRING::from(name));
        // SAFETY: the value has the length that is given.
        let result = unsafe {
            let (data, length) = ((&raw const value).cast(), size_of::<u32>() as u32);
            RegSetKeyValueW(HKEY_CURRENT_USER, &key, &name, REG_DWORD.0, Some(data), length)
        };
        result.ok().unwrap();
    }

    fn remove(&self, part: &str, name: &str) {
        let (key, name) = (self.part(part), HSTRING::from(name));
        // SAFETY: both texts live long enough.
        unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, &key, &name) }.ok().unwrap();
    }

    fn remove_all(&self) {
        // SAFETY: the text lives long enough, and names a key of this test.
        let _ = unsafe { RegDeleteTreeW(HKEY_CURRENT_USER, &HSTRING::from(&self.0)) };
    }

    fn switch(&self) -> watch::Receiver<Option<bool>> {
        asus::switch_in(Hive::User, &self.0, || true).unwrap()
    }
}

impl Drop for Settings {
    fn drop(&mut self) {
        self.remove_all();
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
    settings.remove_all();
    assert_eq!(next(&mut switch).await, None);
    settings.set("MainParameters", "DIAL", 1);
    settings.set("AlgoParameters", "DIAL_PARAM_07", 0);
    assert_eq!(next(&mut switch).await, Some(false));
    settings.set("AlgoParameters", "DIAL_PARAM_07", 1);
    assert_eq!(next(&mut switch).await, Some(true));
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
