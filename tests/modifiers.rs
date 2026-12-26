//! What both systems need to know which key the user holds.

use std::time::{Duration, Instant};

use odial::config::Modifier;
use odial::modifiers::{LASTING, Pressed, Steady};

const SHIFT: Option<Modifier> = Some(Modifier::Shift);
const CTRL: Option<Modifier> = Some(Modifier::Ctrl);

#[test]
fn only_a_single_key_counts() {
    for (shift, ctrl, alt, expected) in [
        (false, false, false, None),
        (true, false, false, SHIFT),
        (false, true, false, CTRL),
        (false, false, true, Some(Modifier::Alt)),
        (true, true, false, None),
        (true, false, true, None),
        // As Windows reports AltGr
        (false, true, true, None),
        (true, true, true, None),
    ] {
        let pressed = Pressed { shift, ctrl, alt };
        assert_eq!(pressed.only(), expected, "{pressed:?}");
    }
}

/// Reports with their times in milliseconds, and what counts right after each. Changes that are due
/// in between are taken in time, as somebody does who also waits for them.
fn follow(reports: &[(u64, Option<Modifier>)]) -> (Steady, Instant, Vec<Option<Modifier>>) {
    let (mut steady, start) = (Steady::default(), Instant::now());
    let mut counted = Vec::new();
    for (time, key) in reports {
        let now = start + Duration::from_millis(*time);
        if let Some(due) = steady.due()
            && due < now
        {
            steady.key(due);
        }
        steady.report(*key, now);
        counted.push(steady.key(now));
    }
    (steady, start, counted)
}

#[test]
fn a_change_counts_when_it_has_lasted() {
    let (mut steady, start, _) = follow(&[(0, SHIFT)]);
    assert_eq!(steady.due(), Some(start + LASTING));
    assert_eq!(steady.key(start + LASTING - Duration::from_millis(1)), None);
    assert_eq!(steady.key(start + LASTING), SHIFT);
    assert_eq!(steady.due(), None, "nothing is left to wait for");

    // The same again does not start the time anew.
    let (_, _, counted) = follow(&[(0, SHIFT), (20, SHIFT), (30, SHIFT)]);
    assert_eq!(counted, [None, None, SHIFT]);
    let (_, _, counted) = follow(&[(0, SHIFT), (500, None), (529, None), (530, None)]);
    assert_eq!(counted, [None, SHIFT, SHIFT, None]);
}

#[test]
fn what_odial_presses_itself_does_not_count() {
    let mut reports = vec![(0, SHIFT)];
    // Two hundred shortcuts with Ctrl, one every five milliseconds.
    for step in 0..200 {
        reports.extend([(100 + step * 5, None), (102 + step * 5, SHIFT)]);
    }
    let (mut steady, start, counted) = follow(&reports);
    assert!(counted[1..].iter().all(|key| *key == SHIFT), "{counted:?}");
    assert_eq!(steady.due(), None);

    // The user lets go in between. The last report is late enough to be true.
    steady.report(None, start + Duration::from_millis(1100));
    assert_eq!(steady.key(start + Duration::from_millis(1129)), SHIFT);
    assert_eq!(steady.key(start + Duration::from_millis(1130)), None);
}

/// odial has read that its own Ctrl is down, and is busy with something else until long after the
/// release. That comes first then, so nobody knows how long Ctrl was down.
#[test]
fn a_change_that_is_over_does_not_count_late() {
    for (before, own) in [(SHIFT, None), (None, CTRL)] {
        let (mut steady, start) = (Steady::default(), Instant::now());
        let at = |time| start + Duration::from_millis(time);
        steady.report(before, at(0));
        assert_eq!(steady.key(at(100)), before);
        steady.report(own, at(200));
        steady.report(before, at(300));
        assert_eq!(steady.due(), None);
        assert_eq!(steady.key(at(300)), before);
        assert_eq!(steady.key(at(400)), before);
    }
}
