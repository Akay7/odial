//! Keep this the only test here: it sends a signal to its process.

use std::process::Command;

use nix::sys::signal::{Signal, raise};
use odial::config::{Config, Display, Position};
use odial_display::reload::{self, Requests};

#[test]
fn a_signal_asks_for_the_new_position() {
    let mut requests = Requests::listen().unwrap();
    assert!(!requests.take().unwrap());
    raise(Signal::SIGUSR1).unwrap();
    raise(Signal::SIGUSR1).unwrap();
    assert!(requests.take().unwrap());
    assert!(!requests.take().unwrap(), "one reload is enough");

    // The settings window, for example, must not start with a blocked signal.
    let status = Command::new("cat").arg("/proc/self/status").output().unwrap();
    let status = String::from_utf8(status.stdout).unwrap();
    let blocked = status.lines().find_map(|line| line.strip_prefix("SigBlk:")).unwrap();
    assert_eq!(blocked.trim().trim_start_matches('0'), "");

    let old = Display { position: Position::Top, margin: 5 };
    let new = Config::parse("[display]\nposition = \"bottom-right\"").unwrap();
    let expected = Display { position: Position::BottomRight, margin: 40 };
    assert_eq!(reload::position(old, Ok(new)), expected);
    let mistake = Config::parse("[display]\nposition = \"moon\"").map_err(Into::into);
    assert_eq!(reload::position(old, mistake), old);
}
