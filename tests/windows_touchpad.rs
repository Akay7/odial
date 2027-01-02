//! Finding the touchpad and reading its reports. No test needs a touchpad or a finger.

#![cfg(target_os = "windows")]

use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use made::{Finger, TICKS};
use odial::config::{Action, Config};
use odial::contacts::Contact;
use odial::daemon::Touches;
use odial::dial::{Dial, Effect};
use odial::light;
use odial::touch::{Point, Touch};
use odial::windows::devices::{self, Light};
use odial::windows::reports::Description;
use odial::windows::touchpad::{self, Backlog, Device, Input, Reading, TouchReader};
use windows::Win32::Foundation::{LPARAM, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{
    GIDC_ARRIVAL, GIDC_REMOVAL, PostMessageW, WM_INPUT, WM_INPUT_DEVICE_CHANGE,
};

#[path = "windows/made.rs"]
mod made;

// Finding it

fn device(id: &str, (vendor, product): (u16, u16), (page, usage): (u16, u16)) -> Device {
    let path = format!(r"\\?\HID#{id}#5&1a2b3c4d&0&0001#{{4d1e55b2-f16f-11cf-88cb-001111000030}}");
    Device { handle: 1, path, vendor, product, page, usage }
}

const PRECISION_TOUCHPAD: (u16, u16) = (0x0d, 0x05);
const PX13: (u16, u16) = (0x2808, 0x0357);

/// Everything else that a PX13 has, and a touchpad of another maker.
fn others() -> Vec<Device> {
    vec![
        device("ELAN9008&Col01", (0x04f3, 0x4631), (0x0d, 0x04)),
        // Not seen, but on Linux this touchscreen also has a touchpad.
        device("ELAN9008&Col04", (0x04f3, 0x4631), PRECISION_TOUCHPAD),
        device("ELAN9009&Col02", (0x04f3, 0x2f2a), PRECISION_TOUCHPAD),
        device("ASUS2020&Col01", (0x0b05, 0x0220), (0x01, 0x0e)),
        device("ASCF1A03&Col05", PX13, (0xff00, 0x01)),
        device("ASCF1A03&Col04", PX13, (0xff00, 0xc7)),
        device("VID_046D&PID_B038&Col02", (0x046d, 0xb038), PRECISION_TOUCHPAD),
        device("SYNA30B4&Col05", (0x06cb, 0xce7d), PRECISION_TOUCHPAD),
    ]
}

#[test]
fn the_asus_touchpad_is_found_among_other_devices() {
    let touchpad = device("ASCF1A03&Col02", PX13, PRECISION_TOUCHPAD);
    let mut devices = others();
    devices.insert(5, touchpad.clone());
    assert_eq!(touchpad::choose(devices), Some(touchpad));
}

#[test]
fn small_letters_in_the_path_do_not_matter() {
    let mut touchpad = device("ASUE1200&Col02", (0x04f3, 0x31af), PRECISION_TOUCHPAD);
    touchpad.path = touchpad.path.to_lowercase();
    assert_eq!(touchpad::choose(vec![touchpad.clone()]), Some(touchpad));
}

#[test]
fn without_an_asus_touchpad_there_is_none() {
    assert_eq!(touchpad::choose(vec![]), None);
    assert_eq!(touchpad::choose(others()), None);
    // The maker only counts at its place.
    let mut other = device("VID_046D&PID_B038", (0x046d, 0xb038), PRECISION_TOUCHPAD);
    other.path = format!("{}#HID#ASCF1A03", other.path);
    assert_eq!(touchpad::choose(vec![other]), None);
}

#[test]
fn listing_the_devices_works_on_every_computer() {
    touchpad::list().unwrap();
}

// Reading reports

fn description() -> Description {
    Description::new(made::DESCRIPTION).unwrap()
}

fn point(x: u32, y: u32) -> Point {
    Point { x: x.into(), y: y.into() }
}

#[test]
fn the_description_tells_the_size_of_the_touchpad_and_of_its_reports() {
    assert_eq!(description().far_corner(), point(4010, 2443));
    assert_eq!(description().feature_length(), 257);
    for broken in [&[][..], &[0; 64], &[0xff; 100]] {
        assert!(Description::new(broken).is_err());
    }
}

#[test]
fn a_report_tells_all_contacts() {
    let fingers = [
        Finger { id: 3, ..Finger::at(4010, 2443) },
        Finger { id: 5, is_down: false, ..Finger::at(0, 7) },
        Finger { id: 1, is_meant: false, ..Finger::at(586, 573) },
    ];
    let report = description().read(&made::report(65_535, &fingers)).unwrap();
    assert_eq!((report.count, report.scan_time), (3, 65_535));
    let contact = |id, x, y, is_down| Contact { id, position: point(x, y), is_down };
    let expected =
        [contact(3, 4010, 2443, true), contact(5, 0, 7, false), contact(1, 586, 573, true)];
    assert_eq!(report.contacts[..3], expected);
    assert!(report.contacts[3..].iter().all(|contact| !contact.is_down));
}

#[test]
fn what_is_no_report_of_touches_is_left_out() {
    let whole = made::report(1, &[Finger::at(10, 20)]);
    let mut other = whole.clone();
    other[0] = 0x0d;
    for bytes in [&[][..], &[4], &whole[..47], &[&whole[..], &[0]].concat(), &other] {
        assert_eq!(description().read(bytes), None, "{} bytes", bytes.len());
    }
}

// From reports to touches

/// Reads a message with these reports.
fn read(reading: &mut Reading, reports: &[Vec<u8>]) -> Vec<Touch> {
    reading.read(&reports.concat(), reports[0].len(), false)
}

/// Nobody touches it.
fn reading() -> Reading {
    let mut reading = Reading::new(description());
    assert_eq!(read(&mut reading, &[made::report(0, &[])]), []);
    reading
}

#[test]
fn one_message_can_have_several_reports() {
    let mut reading = reading();
    let (down, lifted) = (Finger::at(10, 20), Finger { is_down: false, ..Finger::at(10, 20) });
    let reports = [
        made::report(40, &[down]),
        made::report(80, &[Finger::at(11, 20)]),
        made::report(120, &[lifted]),
    ];
    let touches = read(&mut reading, &reports);
    assert_eq!(touches, [Touch::Down(point(10, 20)), Touch::Move(point(11, 20)), Touch::Up]);
}

#[test]
fn a_report_that_cannot_be_read_is_lost() {
    let finger = [Finger::at(10, 20)];
    let whole = made::report(80, &finger);
    let mut other = whole.clone();
    other[0] = 0x0d;

    for (bytes, size) in [(&other[..], 48), (&whole[..20], 20), (&whole[..20], 48), (&whole, 0)] {
        let mut reading = reading();
        assert_eq!(read(&mut reading, &[made::report(40, &finger)]).len(), 1);
        let touches = reading.read(bytes, size, false);
        assert_eq!(touches, [Touch::Cancel], "{} bytes, {size}", bytes.len());
        let moved = made::report(120, &[Finger::at(11, 20)]);
        assert_eq!(read(&mut reading, &[moved]), [], "it may be another finger");
        let lifted = [Finger { is_down: false, ..finger[0] }];
        assert_eq!(read(&mut reading, &[made::report(160, &lifted)]), []);
        assert_eq!(read(&mut reading, &[made::report(200, &finger)]).len(), 1);
    }
}

#[test]
fn a_message_without_reports_says_nothing() {
    let mut reading = reading();
    assert_eq!(read(&mut reading, &[made::report(40, &[Finger::at(10, 20)])]).len(), 1);
    for size in [0, 48] {
        assert_eq!(reading.read(&[], size, false), []);
    }
    let moved = made::report(80, &[Finger::at(11, 20)]);
    assert_eq!(read(&mut reading, &[moved]), [Touch::Move(point(11, 20))]);
}

#[test]
fn an_outdated_message_cancels_the_touch_until_the_finger_lifts() {
    let mut reading = reading();
    let finger = [Finger::at(10, 20)];
    assert_eq!(read(&mut reading, &[made::report(40, &finger)]).len(), 1);
    assert_eq!(reading.read(&made::report(80, &finger), 48, true), [Touch::Cancel]);
    assert_eq!(reading.read(&made::report(120, &finger), 48, true), []);
    assert_eq!(read(&mut reading, &[made::report(160, &finger)]), []);
    let lifted = [Finger { is_down: false, ..finger[0] }];
    assert_eq!(read(&mut reading, &[made::report(200, &lifted)]), []);
    assert_eq!(read(&mut reading, &[made::report(240, &finger)]).len(), 1);
}

#[test]
fn a_message_is_outdated_after_a_second() {
    // The clock starts again after 49.7 days. The time of a message is the same number, but with
    // a sign.
    for sent in [0, 5_000, i32::MAX as u32, u32::MAX - 500, u32::MAX] {
        for (age, expected) in [(0, false), (1000, false), (1001, true), (60_000, true)] {
            let now = sent.wrapping_add(age);
            assert_eq!(touchpad::is_outdated(sent as i32, now), expected, "{sent} {age}");
        }
        // The two clocks are read at different moments.
        assert!(!touchpad::is_outdated(sent as i32, sent.wrapping_sub(16)));
    }
}

#[test]
fn touches_that_were_taken_too_late_only_end_the_touch() {
    let (down, moved) = (Touch::Down(point(10, 20)), Touch::Move(point(11, 20)));
    let mut backlog = Backlog::default();
    assert_eq!(backlog.take(vec![down, moved], true), [], "nobody knows of a touch yet");
    assert_eq!(backlog.take(vec![moved], false), [], "its start was left out");
    assert_eq!(backlog.take(vec![Touch::Up, down, moved], false), [down, moved]);
    assert_eq!(backlog.take(vec![moved, Touch::Up, down], true), [Touch::Cancel]);
    assert_eq!(backlog.take(vec![moved], true), [], "once is enough");
    assert_eq!(backlog.take(vec![Touch::Cancel], false), []);
    assert_eq!(backlog.take(vec![down], false), [down]);
    assert_eq!(backlog.take(vec![Touch::Up], false), [Touch::Up]);
    assert_eq!(backlog.take(vec![down, Touch::Up], true), []);
}

// Whole gestures

const ONE: &str = r#"
[[default.function]]
title = "Wheel"
threshold = 30
clockwise = { scroll = 1 }
counterclockwise = { scroll = -1 }
"#;

/// The dial of a PX13 with one function, that gets its touches from reports.
struct Rig {
    reading: Reading,
    dial: Dial,
    now: Instant,
    scan_time: u32,
}

impl Rig {
    fn new() -> Self {
        let config = Config::parse(ONE).unwrap();
        let layout = config.layout_for(PX13.0, PX13.1, false).unwrap();
        let corner = description().far_corner();
        let dial = Dial::new(config.settings, layout, corner, Arc::new(config.default));
        Self { reading: reading(), dial, now: Instant::now(), scan_time: 0 }
    }

    /// Sends one report for each position of all fingers, and then one with their lift.
    fn gesture(&mut self, positions: &[Vec<Finger>]) -> (Vec<Touch>, Vec<Effect>) {
        let last = positions.last().unwrap().iter();
        let lifted = last.map(|finger| Finger { is_down: false, ..*finger }).collect();
        let (mut touches, mut effects) = (Vec::new(), Vec::new());
        for fingers in positions.iter().chain([&lifted]) {
            self.now += Duration::from_millis(4);
            // It has 16 bits.
            self.scan_time = (self.scan_time + TICKS) % 65_536;
            let new = read(&mut self.reading, &[made::report(self.scan_time, fingers)]);
            effects.extend(self.dial.tick(self.now));
            effects.extend(new.iter().flat_map(|touch| self.dial.touch(*touch, self.now)));
            touches.extend(new);
        }
        (touches, effects)
    }
}

/// From the corner icon towards the centre, marked as not meant like the real ones.
fn swipe() -> Vec<Vec<Finger>> {
    let position = |step: u32| Finger {
        is_meant: false,
        ..Finger::at(3950 - 1000 * step / 60, 30 + 600 * step / 60)
    };
    (0..=60).map(|step| vec![position(step)]).collect()
}

/// Around the dial of a PX13, in degrees clockwise from the top.
fn turn(degrees: std::ops::RangeInclusive<u32>) -> Vec<Vec<Finger>> {
    let position = |degrees: u32| {
        let (sin, cos) = f64::from(degrees).to_radians().sin_cos();
        Finger::at((586.0 + 320.0 * sin).round() as u32, (573.0 - 320.0 * cos).round() as u32)
    };
    degrees.map(|degrees| vec![position(degrees)]).collect()
}

#[test]
fn a_swipe_switches_the_dial_on_although_it_is_marked_as_not_meant() {
    let mut rig = Rig::new();
    assert_eq!(rig.gesture(&swipe()).1[0], Effect::Switch(true));
}

#[test]
fn a_finger_that_gets_or_loses_the_mark_stays_one_touch() {
    let mut rig = Rig::new();
    let mut positions = swipe();
    for (index, fingers) in positions.iter_mut().enumerate() {
        fingers[0].is_meant = index % 20 < 10;
    }
    let (touches, _) = rig.gesture(&positions);
    let is_move = |touch: &Touch| matches!(touch, Touch::Move(_));
    assert!(touches[1..61].iter().all(is_move), "{touches:?}");
    assert_eq!((touches.len(), touches[61]), (62, Touch::Up));
}

#[test]
fn a_turn_to_the_right_steps_to_the_right() {
    let mut rig = Rig::new();
    rig.gesture(&swipe());
    let (_, effects) = rig.gesture(&turn(200..=300));
    let runs: Vec<_> = effects.iter().filter(|effect| matches!(effect, Effect::Run(_))).collect();
    assert_eq!(runs, [&Effect::Run(Action::Scroll(1)); 3], "one for every 30 degrees");
    assert_eq!(effects.last(), Some(&Effect::HoldPointer(false)));
}

#[test]
fn a_resting_finger_stays_one_touch() {
    let mut rig = Rig::new();
    let finger = Finger::at(586, 250);
    let (touches, _) = rig.gesture(&vec![vec![finger]; 500]);
    assert_eq!(touches, [Touch::Down(point(586, 250)), Touch::Up], "two seconds");
}

#[test]
fn two_fingers_do_nothing() {
    let mut rig = Rig::new();
    assert_eq!(rig.gesture(&swipe()).1[0], Effect::Switch(true));
    let with_second = |fingers: Vec<Finger>| {
        let second = Finger { id: 1, x: fingers[0].x + 600, ..fingers[0] };
        vec![fingers[0], second]
    };
    let positions: Vec<_> = turn(200..=300).into_iter().map(with_second).collect();
    assert_eq!(rig.gesture(&positions), (vec![], vec![]));
}

// The light

#[test]
fn light_reports_are_as_long_as_windows_wants_them() {
    for on in [true, false] {
        for length in [257, 5, 0] {
            let long = devices::light_reports(on, length);
            for (long, short) in long.iter().zip(light::reports(on)) {
                assert_eq!(long.len(), length.max(5));
                assert_eq!(long[..5], short);
                assert!(long[5..].iter().all(|byte| *byte == 0));
            }
        }
    }
}

#[test]
fn a_device_without_the_light_is_an_error() {
    let file = tempfile::NamedTempFile::new().unwrap();
    assert!(Light::open(file.path(), 257).unwrap().set(true).is_err());
    assert!(Light::open(&file.path().join("missing"), 257).is_err());
}

// The thread

const PATIENCE: Duration = Duration::from_secs(5);

/// Longer than a touch may wait, but not by much.
const TOO_LONG: Duration = Duration::from_millis(1200);
/// The number of a message that keeps the thread of the reader busy for that long.
const BUSY: isize = 1000;

/// A reader that gets the reports put into the list instead of those of a real touchpad.
fn reader() -> (TouchReader, Arc<Mutex<Vec<Input>>>) {
    reader_that_asks(|| {})
}

/// The same, which calls `before` at the start of each touch.
fn reader_that_asks(
    before: impl FnMut() + Send + 'static,
) -> (TouchReader, Arc<Mutex<Vec<Input>>>) {
    let inputs = Arc::<Mutex<Vec<Input>>>::default();
    let source = inputs.clone();
    let touchpad = device("ASCF1A03&Col02", PX13, PRECISION_TOUCHPAD);
    let from = move |index: LPARAM| {
        if index.0 == BUSY {
            thread::sleep(TOO_LONG);
        }
        source.lock().unwrap().get(index.0 as usize).cloned()
    };
    (TouchReader::with_source(&touchpad, description(), from, before).unwrap(), inputs)
}

/// The same with these reports, after one without a finger.
fn reader_with(reports: &[Vec<u8>]) -> TouchReader {
    let (reader, inputs) = reader();
    let reports = [&[made::report(0, &[])], reports].concat();
    let input = |data: Vec<u8>| Input { device: 1, size: data.len(), data };
    inputs.lock().unwrap().extend(reports.into_iter().map(input));
    post(&reader, WM_INPUT, 1, 0);
    reader
}

fn finger_at(x: u32) -> Vec<u8> {
    made::report(1, &[Finger::at(x, 20)])
}

fn post(reader: &TouchReader, id: u32, wparam: u32, lparam: isize) {
    let window = Some(reader.window());
    // SAFETY: it only takes numbers.
    unsafe { PostMessageW(window, id, WPARAM(wparam as usize), LPARAM(lparam)) }.unwrap();
}

async fn next(reader: &mut TouchReader) -> std::io::Result<Vec<Touch>> {
    tokio::time::timeout(PATIENCE, reader.next()).await.expect("no touch")
}

/// Drops it, but does not wait for ever.
fn end(reader: TouchReader) {
    let (done, ended) = mpsc::channel();
    thread::spawn(move || {
        drop(reader);
        let _ = done.send(());
    });
    ended.recv_timeout(PATIENCE).expect("the thread does not end");
}

#[tokio::test]
async fn the_reader_reports_touches_and_cancels_them_after_silence() {
    // On a busy computer, there can be silence between the reports. Then once more.
    for _ in 0..20 {
        if reports_touches_and_cancels_them().await {
            return;
        }
    }
    panic!("the computer is always too busy");
}

/// Whether the reports came without a silence in between.
async fn reports_touches_and_cancels_them() -> bool {
    let (mut reader, inputs) = reader();
    assert_eq!(reader.far_corner(), point(4010, 2443));
    let input = |device, x| Input { device, data: made::report(1, &[Finger::at(x, 20)]), size: 48 };
    inputs.lock().unwrap().extend([
        Input { device: 1, data: made::report(1, &[]), size: 48 },
        input(1, 10),
        input(2, 11),
        input(1, 12),
    ]);
    // Before the last report, however late this test hears of it.
    let start = Instant::now();
    // The number after the last one means that Windows has nothing for the message.
    for index in 0..=4 {
        post(&reader, WM_INPUT, 1, index);
    }
    let sending = start.elapsed();
    assert_eq!(next(&mut reader).await.unwrap(), [Touch::Down(point(10, 20))]);
    let touches = next(&mut reader).await.unwrap();
    if touches == [Touch::Cancel] && sending > Duration::from_millis(200) {
        end(reader);
        return false;
    }
    assert_eq!(touches, [Touch::Move(point(12, 20))], "not the one of the other device");
    assert_eq!(next(&mut reader).await.unwrap(), [Touch::Cancel]);
    let silence = start.elapsed();
    assert!(silence > Duration::from_millis(200), "too early: {silence:?}");

    post(&reader, WM_INPUT, 1, 1);
    assert_eq!(next(&mut reader).await.unwrap(), [Touch::Down(point(10, 20))], "a new finger");
    assert_eq!(next(&mut reader).await.unwrap(), [Touch::Cancel], "after each silence");
    end(reader);
    true
}

/// What is found out then has to be there when the touch comes.
#[tokio::test]
async fn the_reader_asks_before_each_start_of_a_touch_and_only_then() {
    let asked = Arc::<Mutex<usize>>::default();
    let counter = asked.clone();
    let (mut reader, inputs) = reader_that_asks(move || {
        // Long enough to be overtaken by a touch that does not wait.
        thread::sleep(Duration::from_millis(50));
        *counter.lock().unwrap() += 1;
    });
    let input = |data: Vec<u8>| Input { device: 1, size: data.len(), data };
    let reports = [made::report(0, &[]), finger_at(10), finger_at(12)];
    inputs.lock().unwrap().extend(reports.into_iter().map(input));
    for index in [0, 1, 2, 1, 0, 1, 2, 0] {
        post(&reader, WM_INPUT, 1, index);
    }
    // A busy computer can make a silence, and so more touches.
    let (mut starts, mut ends, mut was_silent) = (0, 0, false);
    while ends < 2 {
        for touch in next(&mut reader).await.unwrap() {
            match touch {
                Touch::Down(_) => {
                    starts += 1;
                    assert!(*asked.lock().unwrap() >= starts, "start {starts} came first");
                }
                Touch::Move(_) => {}
                Touch::Up => ends += 1,
                Touch::Cancel => (ends, was_silent) = (ends + 1, true),
            }
        }
    }
    end(reader);
    // After a silence, there can be another start that nobody has waited for.
    assert!(was_silent || *asked.lock().unwrap() == starts);
}

/// Otherwise a touch would end in the middle of a turn.
#[tokio::test]
async fn reports_that_go_on_are_no_silence() {
    // Longer than a silence.
    const ENOUGH: Duration = Duration::from_millis(500);
    let mut reader = reader_with(&[finger_at(10), finger_at(12)]);
    // A computer that is too busy for this test can make a real silence. Then once more.
    for _ in 0..20 {
        let (start, mut count) = (Instant::now(), 0);
        // When the last report was sent that the reader has seen for sure.
        let mut seen = start;
        loop {
            let sent = Instant::now();
            post(&reader, WM_INPUT, 1, 1 + count % 2);
            match next(&mut reader).await.unwrap()[..] {
                [Touch::Down(_)] if count == 0 => {}
                [Touch::Move(_)] if count > 0 => {}
                [Touch::Cancel] => {
                    let silence = seen.elapsed();
                    assert!(silence > Duration::from_millis(200), "after only {silence:?}");
                    break;
                }
                ref touches => panic!("number {count}: {touches:?}"),
            }
            (seen, count) = (sent, count + 1);
            if start.elapsed() > ENOUGH && count > 4 {
                return end(reader);
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
        post(&reader, WM_INPUT, 1, 0);
        while !matches!(next(&mut reader).await.unwrap()[..], [Touch::Up | Touch::Cancel]) {}
    }
    panic!("the computer is always too busy");
}

/// Neither may hold the pointer, or keep the next finger from being a new one.
#[tokio::test]
async fn broken_and_empty_messages_do_not_keep_a_touch_open() {
    let broken = finger_at(10)[..20].to_vec();
    let mut reader = reader_with(&[finger_at(10), broken, vec![]]);
    for index in [2, 3] {
        post(&reader, WM_INPUT, 1, 1);
        assert_eq!(next(&mut reader).await.unwrap(), [Touch::Down(point(10, 20))], "{index}");
        let start = Instant::now();
        let touches = loop {
            post(&reader, WM_INPUT, 1, index);
            let waiting = tokio::time::timeout(Duration::from_millis(20), reader.next());
            if let Ok(touches) = waiting.await {
                break touches.unwrap();
            }
            assert!(start.elapsed() < PATIENCE, "the touch stays open");
        };
        assert_eq!(touches, [Touch::Cancel]);
        // While nobody touches it, one more, and then silence.
        tokio::time::sleep(Duration::from_millis(600)).await;
        post(&reader, WM_INPUT, 1, index);
        tokio::time::sleep(Duration::from_millis(600)).await;
    }
    post(&reader, WM_INPUT, 1, 1);
    assert_eq!(next(&mut reader).await.unwrap(), [Touch::Down(point(10, 20))]);
    end(reader);
}

/// The dial did not run for a while.
#[tokio::test]
async fn touches_that_waited_for_the_dial_are_left_out() {
    let mut reader = reader_with(&[finger_at(10), finger_at(12)]);
    post(&reader, WM_INPUT, 1, 1);
    assert_eq!(next(&mut reader).await.unwrap(), [Touch::Down(point(10, 20))]);
    post(&reader, WM_INPUT, 1, 2);
    thread::sleep(TOO_LONG);
    assert_eq!(next(&mut reader).await.unwrap(), [Touch::Cancel], "and not the movement");
    // Also what came last is too old by then.
    thread::sleep(TOO_LONG);
    post(&reader, WM_INPUT, 1, 1);
    assert_eq!(next(&mut reader).await.unwrap(), [Touch::Down(point(10, 20))], "a new finger");
    end(reader);
}

/// The thread of the reader did not run for a while, so reports may be missing.
#[tokio::test]
async fn reports_that_waited_for_the_reader_are_a_loss() {
    let mut reader = reader_with(&[finger_at(10), finger_at(12)]);
    post(&reader, WM_INPUT, 1, 1);
    assert_eq!(next(&mut reader).await.unwrap(), [Touch::Down(point(10, 20))]);
    post(&reader, WM_INPUT, 1, BUSY);
    post(&reader, WM_INPUT, 1, 1);
    // Until it has looked at the old report, but not until the silence.
    thread::sleep(TOO_LONG + Duration::from_millis(50));
    post(&reader, WM_INPUT, 1, 2);
    assert_eq!(next(&mut reader).await.unwrap(), [Touch::Cancel], "and not a movement");
    end(reader);
}

#[tokio::test]
async fn the_reader_fails_when_the_touchpad_is_gone() {
    let (mut reader, _inputs) = reader();
    post(&reader, WM_INPUT_DEVICE_CHANGE, GIDC_ARRIVAL, 1);
    post(&reader, WM_INPUT_DEVICE_CHANGE, GIDC_REMOVAL, 2);
    let waiting = tokio::time::timeout(Duration::from_millis(100), reader.next()).await;
    assert!(waiting.is_err(), "that was another device");
    post(&reader, WM_INPUT_DEVICE_CHANGE, GIDC_REMOVAL, 1);
    assert!(next(&mut reader).await.is_err());
    assert!(next(&mut reader).await.is_err(), "it does not come back by itself");
    end(reader);
}

#[test]
fn the_thread_ends_with_the_reader() {
    end(reader().0);
}

/// Windows only tells of its removal once the reader is there.
#[test]
fn a_touchpad_that_is_gone_before_the_start_is_an_error() {
    let touchpad = device("ASCF1A03&Col02", PX13, PRECISION_TOUCHPAD);
    let result = TouchReader::new(&touchpad, description(), || {});
    assert_eq!(result.err().map(|error| error.kind()), Some(std::io::ErrorKind::NotConnected));
}
