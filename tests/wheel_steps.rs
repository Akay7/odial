//! How the mouse moves for a radial menu, on every system.

use std::io;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use odial::wheel::{Step, Way, direction, stride};

async fn wait(milliseconds: u64) {
    tokio::time::sleep(Duration::from_millis(milliseconds)).await;
}

#[test]
fn directions_begin_at_the_top_and_go_clockwise() {
    for (degrees, expected) in [
        (0.0, (0.0, -1.0)),
        (90.0, (1.0, 0.0)),
        (180.0, (0.0, 1.0)),
        (270.0, (-1.0, 0.0)),
        (360.0, (0.0, -1.0)),
    ] {
        let (x, y) = direction(degrees);
        assert!((x - expected.0).hypot(y - expected.1) < 1e-9, "{degrees}: {x}, {y}");
    }
}

#[test]
fn the_mouse_gets_to_every_side_in_small_steps() {
    let mut at = (0, 0);
    for to in [(0.0_f64, -150.0_f64), (150.0, 0.0), (-106.0, 106.0), (0.4, 0.4)] {
        for _ in 0..40 {
            let step = stride(at, to, 12.0);
            assert!(f64::from(step.0).hypot(f64::from(step.1)) <= 13.0, "{step:?}");
            at = (at.0 + step.0, at.1 + step.1);
        }
        assert_eq!((f64::from(at.0), f64::from(at.1)), (to.0.round(), to.1.round()));
        assert_eq!(stride(at, to, 12.0), (0, 0), "it stays there");
    }
}

type Steps = Arc<Mutex<Vec<Step>>>;

/// To the right, with what it has done.
fn way(reach: f64) -> (Way, Steps) {
    let steps = Steps::default();
    let log = steps.clone();
    let way = Way::start((reach, 0.0), reach, move |step| {
        log.lock().unwrap().push(step);
        Ok(())
    });
    (way, steps)
}

#[tokio::test(start_paused = true)]
async fn each_step_says_how_far_the_mouse_has_come() {
    let (way, steps) = way(150.0);
    wait(300).await;
    way.turn((0.0, 150.0));
    wait(300).await;
    let mut at = (0, 0);
    for step in std::mem::take(&mut *steps.lock().unwrap()) {
        at = (at.0 + step.by.0, at.1 + step.by.1);
        assert_eq!(step.at, at);
    }
    assert_eq!(at, (0, 150));
    assert_eq!(way.end(), (0, 150));
    wait(300).await;
    assert!(steps.lock().unwrap().is_empty());
}

/// As on Windows, which only looks at the clock every 16 ms.
#[tokio::test(start_paused = true)]
async fn the_mouse_gets_to_the_other_side_in_time_if_it_is_woken_up_late() {
    for reach in [150.0, 375.0, 2000.0] {
        let (way, steps) = way(reach);
        wait(300).await;
        steps.lock().unwrap().clear();
        way.turn((-reach, 0.0));
        for _ in 0..12 {
            tokio::time::advance(Duration::from_millis(16)).await;
        }
        let count = steps.lock().unwrap().len();
        assert!(count > 5, "still in small steps, and not in {count}");
        assert_eq!(way.end(), (-reach as i32, 0));
    }
}

#[tokio::test(start_paused = true)]
async fn the_mouse_ends_where_it_is_told_to() {
    let (way, steps) = way(150.0);
    wait(20).await;
    let come = way.end();
    assert!(come.0 > 0 && come.0 < 150, "{come:?}");
    let count = steps.lock().unwrap().len();
    wait(300).await;
    assert_eq!(steps.lock().unwrap().len(), count);
}

/// Somebody else can be at the screen by then.
#[tokio::test(start_paused = true)]
async fn the_mouse_waits_for_the_next_direction_after_a_late_step() {
    let (way, steps) = way(150.0);
    wait(20).await;
    steps.lock().unwrap().clear();
    tokio::time::advance(Duration::from_secs(2)).await;
    wait(300).await;
    assert!(steps.lock().unwrap().is_empty());
    way.turn((0.0, 150.0));
    wait(300).await;
    assert_eq!(way.end(), (0, 150));
}

#[tokio::test(start_paused = true)]
async fn the_mouse_stands_still_after_a_movement_has_failed() {
    let count = Arc::new(Mutex::new(0));
    let counted = count.clone();
    let way = Way::start((150.0, 0.0), 150.0, move |_| {
        *counted.lock().unwrap() += 1;
        Err(io::Error::other("gone"))
    });
    wait(300).await;
    way.turn((0.0, 150.0));
    wait(300).await;
    assert_eq!(*count.lock().unwrap(), 1);
    assert_eq!(way.end(), (0, 0), "it has not come anywhere");
}
