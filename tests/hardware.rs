use std::cell::Cell;
use std::fs;
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, UNIX_EPOCH};

use evdev::{AbsoluteAxisCode as Abs, EventType, InputEvent, KeyCode, RelativeAxisCode as Rel};
use odial::config::Config;
use odial::touch::{PadState, Point, Touch, TouchTracker};
use odial::{light, output, touchpad};

// Touchpad discovery

fn add_device(sys: &Path, event: &str, name: &str, id: (&str, &str), hidraw: Option<&str>) {
    let device = sys.join(event).join("device");
    fs::create_dir_all(device.join("id")).unwrap();
    fs::write(device.join("name"), format!("{name}\n")).unwrap();
    fs::write(device.join("id/vendor"), format!("{}\n", id.0)).unwrap();
    fs::write(device.join("id/product"), format!("{}\n", id.1)).unwrap();
    if let Some(hidraw) = hidraw {
        fs::create_dir_all(device.join("device/hidraw").join(hidraw)).unwrap();
    }
}

#[test]
fn the_asus_touchpad_is_found_among_other_devices() {
    let sys = tempfile::tempdir().unwrap();
    let id = ("2808", "0357");
    add_device(sys.path(), "event5", "ELAN9008:00 04F3:4631 Touchpad", ("04f3", "4631"), None);
    add_device(sys.path(), "event8", "ELAN9009:00 04F3:2F2A Touchpad", ("04f3", "2f2a"), None);
    add_device(sys.path(), "event6", "SynPS/2 Synaptics TouchPad", ("0002", "0007"), None);
    add_device(sys.path(), "event7", "Logitech Touchpad", ("046d", "0001"), None);
    add_device(sys.path(), "event12", "ASCF1A03:00 2808:0357 Mouse", id, Some("hidraw2"));
    add_device(sys.path(), "event13", "ASCF1A03:00 2808:0357 Touchpad", id, Some("hidraw2"));
    fs::create_dir(sys.path().join("mouse3")).unwrap();

    let found = touchpad::find(sys.path()).unwrap().unwrap();
    assert_eq!(found.name, "ASCF1A03:00 2808:0357 Touchpad");
    assert_eq!((found.vendor, found.product), (0x2808, 0x0357));
    assert_eq!(found.event, Path::new("/dev/input/event13"));
    assert_eq!(found.hidraw.as_deref(), Some(Path::new("/dev/hidraw2")));
}

#[test]
fn a_touchpad_without_hidraw_is_still_found() {
    let sys = tempfile::tempdir().unwrap();
    add_device(sys.path(), "event4", "ASUE1200:00 04F3:31AF Touchpad", ("04f3", "31af"), None);
    let found = touchpad::find(sys.path()).unwrap().unwrap();
    assert_eq!((found.vendor, found.hidraw), (0x04f3, None));
}

#[test]
fn finding_no_touchpad_is_not_an_error() {
    let sys = tempfile::tempdir().unwrap();
    add_device(sys.path(), "event0", "AT Translated Set 2 keyboard", ("0001", "0001"), None);
    assert_eq!(touchpad::find(sys.path()).unwrap(), None);
    assert!(touchpad::find(&sys.path().join("missing")).is_err());
}

// Following touches

fn pad(touched: bool, x: f64) -> PadState {
    PadState { touched, position: Point { x, y: 0.0 } }
}

fn frame(events: &[(EventType, u16, i32)]) -> Vec<InputEvent> {
    let event =
        |(kind, code, value): &(EventType, u16, i32)| InputEvent::new(kind.0, *code, *value);
    events.iter().chain([&(EventType::SYNCHRONIZATION, 0, 0)]).map(event).collect()
}

fn down(x: i32) -> Vec<InputEvent> {
    frame(&[(EventType::KEY, KeyCode::BTN_TOUCH.0, 1), (EventType::ABSOLUTE, Abs::ABS_X.0, x)])
}

#[test]
fn a_batch_may_hold_several_touches() {
    let mut tracker = TouchTracker::new(pad(false, 0.0));
    let lift = frame(&[(EventType::KEY, KeyCode::BTN_TOUCH.0, 0)]);
    let batch = [down(5), lift, down(6)].concat();
    let touches = touchpad::follow(&mut tracker, batch.into_iter(), UNIX_EPOCH, || {
        panic!("nothing was lost")
    })
    .unwrap();
    let at = |x| Touch::Down(Point { x, y: 0.0 });
    assert_eq!(touches, [at(5.0), Touch::Up, at(6.0)]);
}

#[test]
fn dropped_events_are_replaced_by_the_real_state() {
    let mut tracker = TouchTracker::new(pad(false, 0.0));
    let dropped = vec![InputEvent::new(EventType::SYNCHRONIZATION.0, 3, 0)];
    let batch = [down(5), dropped, down(6)].concat();
    let reads = Cell::new(0);
    let touches = touchpad::follow(&mut tracker, batch.into_iter(), UNIX_EPOCH, || {
        reads.set(reads.get() + 1);
        Ok(pad(false, 50.0))
    })
    .unwrap();
    assert_eq!(touches, [Touch::Down(Point { x: 5.0, y: 0.0 }), Touch::Cancel]);
    assert_eq!(reads.get(), 1);
    assert!(!tracker.lost_events());
}

/// `InputEvent::new` makes events from 1970, so they wait longer than the ones made now.
#[test]
fn touches_that_waited_too_long_are_not_followed() {
    let now =
        |event: InputEvent| InputEvent::new_now(event.event_type().0, event.code(), event.value());
    let oldest = UNIX_EPOCH + Duration::from_secs(1);
    let mut tracker = TouchTracker::new(pad(false, 0.0));
    let fresh = down(5).into_iter().map(now);
    let touches = touchpad::follow(&mut tracker, fresh, oldest, || panic!("not old")).unwrap();
    assert_eq!(touches, [Touch::Down(Point { x: 5.0, y: 0.0 })]);

    // The finger may be another one by now, so it only counts after a new start.
    let old = [down(6), down(7)].concat().into_iter();
    let touches = touchpad::follow(&mut tracker, old, oldest, || Ok(pad(true, 8.0))).unwrap();
    assert_eq!(touches, [Touch::Cancel]);
    let moved = down(9).into_iter().map(now);
    let touches = touchpad::follow(&mut tracker, moved, oldest, || panic!("not old")).unwrap();
    assert_eq!(touches, []);
}

// Light

#[test]
fn light_reports_match_the_hardware_protocol() {
    assert_eq!(
        light::reports(true),
        [[0x0d, 0x14, 0x03, 0x60, 0xad], [0x0d, 0x14, 0x03, 0x01, 0xad]]
    );
    assert_eq!(
        light::reports(false),
        [[0x0d, 0x14, 0x03, 0x61, 0xad], [0x0d, 0x14, 0x03, 0x00, 0xad]]
    );
}

#[test]
fn a_device_without_the_light_is_an_error() {
    let file = tempfile::NamedTempFile::new().unwrap();
    assert!(light::Light::open(file.path()).unwrap().set(true).is_err());
    assert!(light::Light::open(Path::new("/nonexistent")).is_err());
}

// Actions

#[test]
fn combinations_are_released_in_reverse() {
    let (ctrl, z) = (KeyCode::KEY_LEFTCTRL, KeyCode::KEY_Z);
    let event = |key: KeyCode, value| vec![InputEvent::new(EventType::KEY.0, key.0, value)];
    let frames = output::key_frames(&[ctrl, z]);
    let same = |a: &[InputEvent], b: &[InputEvent]| {
        let plain = |e: &InputEvent| (e.event_type(), e.code(), e.value());
        a.iter().map(plain).eq(b.iter().map(plain))
    };
    let expected = [event(ctrl, 1), event(z, 1), event(z, 0), event(ctrl, 0)];
    assert_eq!(frames.len(), 4);
    assert!(frames.iter().zip(&expected).all(|(a, b)| same(a, b)), "{frames:?}");
}

#[test]
fn scrolling_sends_whole_and_fine_steps_together() {
    let events: Vec<_> =
        output::scroll_frame(-2).iter().map(|e| (e.event_type(), e.code(), e.value())).collect();
    let wheel = (EventType::RELATIVE, Rel::REL_WHEEL.0, -2);
    let fine = (EventType::RELATIVE, Rel::REL_WHEEL_HI_RES.0, -240);
    assert_eq!(events, [wheel, fine]);
}

#[test]
fn keys_of_every_profile_and_action_are_offered() {
    let config = Config::parse(
        r#"
        [[default.function]]
        title = "A"
        clockwise = { keys = ["KEY_A"] }
        counterclockwise = { keys = ["KEY_B", "KEY_A"] }
        [[app]]
        match = ["x"]
        [[app.function]]
        title = "C"
        press = { keys = ["KEY_C"] }
        [[app.function]]
        title = "Group"
        [[app.function.function]]
        title = "D"
        clockwise = { keys = ["KEY_D"] }
        "#,
    )
    .unwrap();
    let mut keys = output::keys_used(&config);
    keys.sort_by_key(|key| key.0);
    keys.dedup();
    let mut expected = [KeyCode::KEY_A, KeyCode::KEY_B, KeyCode::KEY_C, KeyCode::KEY_D];
    expected.sort_by_key(|key| key.0);
    assert_eq!(keys, expected);
}

#[test]
fn another_device_is_only_needed_for_missing_keys() {
    let config = |keys: &str| {
        let text = format!("[[default.function]]\ntitle = \"A\"\npress = {{ keys = [{keys}] }}");
        Config::parse(&text).unwrap()
    };
    let device = [KeyCode::KEY_A, KeyCode::KEY_B].into_iter().collect();
    assert!(output::can_send(&device, &config(r#""KEY_A", "KEY_B""#)));
    assert!(output::can_send(&device, &config(r#""KEY_B""#)));
    assert!(!output::can_send(&device, &config(r#""KEY_B", "KEY_C""#)));
}

#[test]
fn a_file_that_makes_no_devices_is_an_error() {
    let file = tempfile::tempfile().unwrap();
    let mut output = output::Output::new(file);
    assert!(output.offer(&Config::parse("").unwrap()).is_err());
}

#[tokio::test]
async fn commands_run_without_being_waited_for() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("done");
    let start = Instant::now();
    output::run_command(&format!("sleep 0.3 && echo hi > {}", file.display()));
    assert!(start.elapsed() < Duration::from_millis(200));
    while fs::read_to_string(&file).unwrap_or_default() != "hi\n" {
        assert!(start.elapsed() < Duration::from_secs(10), "the command did not run");
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
}

#[derive(Clone, Default)]
struct Log(Arc<Mutex<Vec<u8>>>);

impl std::io::Write for Log {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().write(bytes)
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

#[tokio::test]
async fn commands_that_fail_or_cannot_start_are_logged() {
    let log = Log::default();
    let writer = log.clone();
    let subscriber = tracing_subscriber::fmt().with_writer(move || writer.clone()).finish();
    let _guard = tracing::subscriber::set_default(subscriber);
    output::run_command("impossible\0command");
    output::run_command("exit 3");
    let start = Instant::now();
    loop {
        let text = String::from_utf8(log.0.lock().unwrap().clone()).unwrap();
        if text.contains("impossible") && text.contains("exit 3") {
            break;
        }
        assert!(start.elapsed() < Duration::from_secs(10), "{text}");
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
}

#[tokio::test]
async fn commands_cannot_read_the_terminal() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("stdin");
    output::run_command(&format!("readlink /proc/self/fd/0 > {}", file.display()));
    let start = Instant::now();
    while fs::read_to_string(&file).unwrap_or_default() != "/dev/null\n" {
        assert!(start.elapsed() < Duration::from_secs(5), "stdin is not /dev/null");
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
}
