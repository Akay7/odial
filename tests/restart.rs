use std::fs;
use std::time::{Duration, Instant};

use odial::restart::{Next, Restarts, Rules, USER_STATUS};

const CRASH: Option<i32> = Some(-1073741819);

fn seconds(seconds: f64) -> Duration {
    Duration::from_secs_f64(seconds)
}

#[test]
fn only_a_failure_that_may_go_away_is_tried_again() {
    let start = Instant::now();
    let mut restarts = Restarts::new(Rules::default());
    assert_eq!(restarts.ended(Some(0), start), Next::Done);
    assert_eq!(restarts.ended(Some(2), start), Next::ForTheUser);
    for status in [Some(1), Some(101), CRASH, None] {
        assert_eq!(restarts.ended(status, start), Next::Again(start + seconds(3.0)), "{status:?}");
    }
}

/// What comes after so many failures, one every `pause` seconds.
fn after(restarts: &mut Restarts, start: Instant, failures: u32, pause: f64) -> Vec<Next> {
    (0..failures).map(|number| restarts.ended(CRASH, start + seconds(pause) * number)).collect()
}

fn is_again(next: &Next) -> bool {
    matches!(next, Next::Again(_))
}

#[test]
fn twenty_failures_within_two_minutes_are_too_many() {
    let start = Instant::now();
    let all = after(&mut Restarts::new(Rules::default()), start, 20, 3.0);
    assert!(all[..19].iter().all(is_again), "{all:?}");
    assert_eq!(all[19], Next::TooOften);
    // The first and the last one are 119.7 and 120.08 seconds apart.
    let all = after(&mut Restarts::new(Rules::default()), start, 20, 6.3);
    assert_eq!(all[19], Next::TooOften);
    let all = after(&mut Restarts::new(Rules::default()), start, 200, 6.32);
    assert!(all.iter().all(is_again), "{all:?}");
}

#[test]
fn a_new_start_forgets_the_failures() {
    let start = Instant::now();
    let mut restarts = Restarts::new(Rules::default());
    after(&mut restarts, start, 20, 3.0);
    restarts.forget();
    let all = after(&mut restarts, start + seconds(60.0), 20, 3.0);
    assert!(all[..19].iter().all(is_again), "{all:?}");
    assert_eq!(all[19], Next::TooOften);
}

#[test]
fn the_rules_are_those_of_the_services() {
    for service in ["dist/odial.service", "dist/odial-display.service"] {
        let text = fs::read_to_string(service).unwrap();
        let value = |name: &str| {
            let line = text.lines().find_map(|line| line.strip_prefix(name)?.strip_prefix('='));
            line.unwrap_or_else(|| panic!("no {name} in {service}")).to_owned()
        };
        assert_eq!(value("Restart"), "on-failure");
        assert_eq!(value("RestartPreventExitStatus"), USER_STATUS.to_string());
        let rules = Rules::default();
        assert_eq!(value("RestartSec"), rules.delay.as_secs().to_string());
        assert_eq!(value("StartLimitBurst"), rules.failures.to_string());
        assert_eq!(value("StartLimitIntervalSec"), rules.interval.as_secs().to_string());
    }
}
