//! From the reports of a touchpad to touches: what `tests/touch.rs` does not have, because the
//! kernel of Linux does it by itself.

use odial::contacts::{Contact, ContactTracker, Fingers, Frame, Frames, Report};
use odial::touch::{Point, Touch};

fn contact(id: u32, x: i32) -> Contact {
    Contact { id, position: Point { x: x.into(), y: 0.0 }, is_down: true }
}

fn lifted(id: u32, x: i32) -> Contact {
    Contact { is_down: false, ..contact(id, x) }
}

/// Has room for two contacts, as some touchpads. The rest is zero.
fn report(count: usize, scan_time: u32, contacts: &[Contact]) -> Report {
    let mut contacts = contacts.to_vec();
    contacts.resize(2, lifted(0, 0));
    Report { count, scan_time, contacts }
}

fn down(x: i32) -> Touch {
    Touch::Down(Point { x: x.into(), y: 0.0 })
}

// Contacts to touches

#[test]
fn a_finger_lifts_with_and_without_a_report_of_it() {
    for end in [vec![lifted(3, 10)], vec![]] {
        let mut tracker = ContactTracker::new();
        tracker.follow(&[]);
        assert_eq!(tracker.follow(&[contact(3, 10)]), Some(down(10)));
        assert_eq!(tracker.follow(&end), Some(Touch::Up));
        assert_eq!(tracker.follow(&end), None);
        assert_eq!(tracker.follow(&[contact(3, 12)]), Some(down(12)));
    }
}

#[test]
fn a_contact_that_has_lifted_is_no_second_finger() {
    let mut tracker = ContactTracker::new();
    tracker.follow(&[]);
    assert_eq!(tracker.follow(&[lifted(1, 5), contact(2, 10)]), Some(down(10)));
    let moved = Touch::Move(Point { x: 11.0, y: 0.0 });
    assert_eq!(tracker.follow(&[contact(2, 11), lifted(1, 5)]), Some(moved));
}

#[test]
fn silence_during_a_touch_cancels_it_and_the_next_finger_is_a_new_one() {
    let mut tracker = ContactTracker::new();
    tracker.follow(&[]);
    tracker.follow(&[contact(1, 10)]);
    assert_eq!(tracker.silence(), Some(Touch::Cancel));
    assert_eq!(tracker.silence(), None);
    assert_eq!(tracker.follow(&[contact(1, 50)]), Some(down(50)));
}

#[test]
fn silence_without_a_touch_ends_waiting_for_a_lift() {
    let mut start = ContactTracker::new();
    assert_eq!(start.silence(), None);
    assert_eq!(start.follow(&[contact(1, 10)]), Some(down(10)));

    let mut several = ContactTracker::new();
    several.follow(&[]);
    several.follow(&[contact(1, 10), contact(2, 20)]);
    assert_eq!(several.silence(), None);
    assert_eq!(several.follow(&[contact(1, 10)]), Some(down(10)));
}

// Reports to frames

#[test]
fn one_report_can_be_a_whole_frame() {
    let mut frames = Frames::default();
    let one = frames.add(report(1, 100, &[contact(1, 10)]));
    assert_eq!(one, [Frame::Complete(vec![contact(1, 10)])], "without what is beyond the count");
    let two = [contact(1, 10), contact(2, 20)];
    assert_eq!(frames.add(report(2, 101, &two)), [Frame::Complete(two.to_vec())]);
}

#[test]
fn several_reports_with_one_scan_time_are_one_frame() {
    let mut frames = Frames::default();
    let all = [contact(1, 10), contact(2, 20), contact(3, 30)];
    for scan_time in [100, 101] {
        assert_eq!(frames.add(report(3, scan_time, &all[..2])), []);
        let last = frames.add(report(0, scan_time, &all[2..]));
        assert_eq!(last, [Frame::Complete(all.to_vec())]);
    }
}

#[test]
fn no_contacts_are_a_frame_too() {
    let mut frames = Frames::default();
    assert_eq!(frames.add(report(0, 100, &[])), [Frame::Complete(vec![])]);
    frames.add(report(1, 101, &[contact(1, 10)]));
    assert_eq!(frames.add(report(0, 101, &[])), [Frame::Complete(vec![])], "nothing is missing");
}

#[test]
fn a_frame_that_stays_incomplete_is_lost() {
    let two = [contact(1, 10), contact(2, 20)];
    let one = [contact(1, 11)];
    // The next frame begins with a count, or the scan time is another one.
    for (next, contacts) in [(report(1, 100, &one), one.to_vec()), (report(0, 101, &[]), vec![])] {
        let mut frames = Frames::default();
        assert_eq!(frames.add(report(3, 100, &two)), []);
        assert_eq!(frames.add(next), [Frame::Lost, Frame::Complete(contacts)]);
    }
}

#[test]
fn the_scan_time_may_start_again() {
    let mut frames = Frames::default();
    for scan_time in [65_535, 0, 0] {
        let frame = frames.add(report(1, scan_time, &[contact(1, 10)]));
        assert_eq!(frame, [Frame::Complete(vec![contact(1, 10)])], "at {scan_time}");
    }
}

// Both together

#[test]
fn an_incomplete_frame_cancels_the_touch_until_all_fingers_lift() {
    let mut fingers = Fingers::new();
    assert_eq!(fingers.report(report(0, 1, &[])), []);
    assert_eq!(fingers.report(report(1, 2, &[contact(1, 10)])), [down(10)]);
    let two = [contact(1, 10), contact(2, 20)];
    assert_eq!(fingers.report(report(3, 3, &two)), []);
    assert_eq!(fingers.report(report(1, 4, &[contact(1, 11)])), [Touch::Cancel]);
    assert_eq!(fingers.report(report(1, 5, &[lifted(1, 11)])), []);
    assert_eq!(fingers.report(report(1, 6, &[contact(1, 12)])), [down(12)]);
}

/// What is left of a frame must not make the next one incomplete.
#[test]
fn after_silence_or_a_loss_a_frame_starts_anew() {
    let two = [contact(1, 10), contact(2, 20)];
    let mut fingers = Fingers::new();
    fingers.report(report(3, 1, &two));
    assert_eq!(fingers.silence(), None);
    assert_eq!(fingers.report(report(1, 2, &[contact(1, 11)])), [down(11)]);
    fingers.report(report(3, 3, &two));
    assert_eq!(fingers.lose(), Some(Touch::Cancel));
    assert_eq!(fingers.report(report(0, 3, &[])), []);
    assert_eq!(fingers.report(report(1, 4, &[contact(1, 12)])), [down(12)]);
}
