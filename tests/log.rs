//! Keep this the only test here: `tracing` remembers for the whole process which messages are
//! wanted, so tests that run beside it would disturb it.

#[path = "shared/listener.rs"]
mod listener;

use std::io;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use odial::config::{Active, Config, Modifier, Profile};
use odial::daemon::{self, HeldKeys, Inputs, Machine, Presence, Standing, Touches};
use odial::dial::{Dial, Effect};
use odial::log;
use odial::setup::Setup;
use odial::touch::{Point, Touch};
use tokio::sync::{mpsc, watch};

/// Touches the dial once, then the touchpad is gone.
struct OneTouch(Option<Vec<Touch>>);

impl Touches for OneTouch {
    async fn next(&mut self) -> io::Result<Vec<Touch>> {
        self.0.take().ok_or_else(|| io::Error::other("gone"))
    }
}

/// No function here has a key.
struct NoKeys;

impl HeldKeys for NoKeys {
    fn need(&mut self, _: bool) {}

    fn are_told(&self) -> bool {
        false
    }

    fn held(&mut self) -> Option<Modifier> {
        None
    }

    async fn changed(&mut self) {
        std::future::pending().await
    }
}

struct AlwaysHere;

impl Presence for AlwaysHere {
    async fn changed(&mut self) -> io::Result<()> {
        std::future::pending().await
    }

    async fn check(&mut self) -> io::Result<Standing> {
        Ok(Standing::Here)
    }
}

/// Gives these answers one after the other, and then has no more.
struct Story<Answers>(Answers);

impl<Answers: Iterator<Item = Option<&'static str>>> Presence for Story<Answers> {
    async fn changed(&mut self) -> io::Result<()> {
        Ok(())
    }

    async fn check(&mut self) -> io::Result<Standing> {
        match self.0.next() {
            Some(Some(reason)) => Ok(Standing::Away(reason.into())),
            Some(None) => Ok(Standing::Here),
            None => Err(io::Error::other("the end")),
        }
    }
}

/// Is never touched.
struct Untouched(mpsc::Receiver<Vec<Touch>>);

impl Touches for Untouched {
    async fn next(&mut self) -> io::Result<Vec<Touch>> {
        self.0.recv().await.ok_or_else(|| io::Error::other("gone"))
    }
}

struct Nothing;

impl Machine for Nothing {
    fn use_front(&mut self, _: bool) {}

    fn use_keys(&mut self, _: bool) {}

    fn use_profile(&mut self, _: &Arc<Profile>) {}

    fn use_config(&mut self, _: &Config) {}

    fn renew(&mut self) -> io::Result<()> {
        Ok(())
    }

    fn arrive(&mut self) -> io::Result<()> {
        Ok(())
    }

    fn leave(&mut self) -> io::Result<()> {
        Ok(())
    }

    fn perform(&mut self, _: Effect) -> io::Result<()> {
        Ok(())
    }

    fn is_settings_open(&mut self) -> bool {
        false
    }
}

#[derive(Clone, Default)]
struct Written(Arc<Mutex<Vec<u8>>>);

impl io::Write for Written {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0.lock().unwrap().write(bytes)
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

async fn log_of_a_touch(filter: &str, hide_touches: bool) -> String {
    let (icon, ring) = (Point { x: 3900.0, y: 100.0 }, Point { x: 586.0, y: 273.0 });
    let middle = Point { x: 2000.0, y: 1200.0 };
    let touches =
        vec![Touch::Down(icon), Touch::Move(middle), Touch::Up, Touch::Down(ring), Touch::Up];
    log_of("", filter, hide_touches, &mut OneTouch(Some(touches)), &mut AlwaysHere).await
}

async fn log_of(
    config: &str,
    filter: &str,
    hide_touches: bool,
    touches: &mut impl Touches,
    presence: &mut impl Presence,
) -> String {
    let written = Written::default();
    let writer = written.clone();
    listener::keep_another();
    let subscriber = log::subscriber(filter.parse().unwrap(), hide_touches, move || writer.clone());
    let _guard = tracing::subscriber::set_default(subscriber);

    let config = Config::parse(config).unwrap();
    let layout = config.layout_for(0x2808, 0x0357, true).unwrap();
    let dial = Dial::new(
        config.settings.clone(),
        layout,
        Point { x: 4010.0, y: 2443.0 },
        Arc::new(config.default.clone()),
    );
    let (_windows, windows) = watch::channel(Active::default());
    let stop = std::future::pending();
    let (_setups, setups) = watch::channel(Arc::new(Setup { config, layout, chosen: None }));
    let inputs = Inputs { setups, windows, switch: watch::channel(None).1 };
    let ended =
        daemon::operate(inputs, dial, touches, &mut NoKeys, presence, &mut Nothing, stop).await;
    ended.unwrap_err();

    let written = written.0.lock().unwrap();
    String::from_utf8(written.clone()).unwrap()
}

#[tokio::test]
async fn touches_can_be_kept_out_and_each_new_reason_for_a_pause_is_there_once() {
    let (locked, asus) = (Some("the screen is locked"), Some("the ASUS dial runs"));
    let story = [locked, locked, asus, asus, locked, None, None, locked, locked].into_iter();
    let (_nobody, untouched) = mpsc::channel(1);
    let log = log_of("", "odial=info", false, &mut Untouched(untouched), &mut Story(story)).await;
    let plain = log.replace("\u{1b}[0m", "").replace("\u{1b}[2m", "");
    let messages: Vec<_> = plain
        .lines()
        .filter_map(|line| line.split_once("odial::daemon: "))
        .map(|(_, m)| m)
        .collect();
    let expected = [
        "the screen is locked, so the dial pauses",
        "the ASUS dial runs, so the dial pauses",
        "the screen is locked, so the dial pauses",
        "at the screen",
        "the screen is locked, so the dial pauses",
    ];
    assert_eq!(messages, expected, "{log}");

    let complete = log_of_a_touch("trace", false).await;
    assert!(complete.contains("HoldPointer(true)"), "{complete}");
    assert!(complete.contains("Point {"), "{complete}");
    for filter in ["trace", "odial=trace", "odial::daemon=trace"] {
        let hidden = log_of_a_touch(filter, true).await;
        assert!(hidden.contains("HoldPointer(true)"), "{hidden}");
        assert!(!hidden.contains("Point {"), "{hidden}");
    }
    // What everybody gets who has not asked for more.
    let usual = log_of_a_touch(&log::filter().to_string(), false).await;
    assert!(usual.contains("at the screen") && !usual.contains("Point {"), "{usual}");
    // Windows has files for it, not only a terminal.
    assert!(cfg!(target_os = "linux") || !usual.contains('\x1b'), "{usual}");
}

/// A finger that stays on the ring until a wheel points.
struct LongTouch(Option<Vec<Touch>>);

impl Touches for LongTouch {
    async fn next(&mut self) -> io::Result<Vec<Touch>> {
        if let Some(touches) = self.0.take() {
            return Ok(touches);
        }
        tokio::time::sleep(Duration::from_secs(1)).await;
        Err(io::Error::other("gone"))
    }
}

#[tokio::test]
async fn the_direction_in_a_wheel_can_be_kept_out() {
    let wheel = "[[default.function]]\ntitle = \"W\"\nwheel = { hold = \"KEY_TAB\" }\n";
    for hide_touches in [true, false] {
        let (icon, ring) = (Point { x: 3900.0, y: 100.0 }, Point { x: 586.0, y: 273.0 });
        let middle = Point { x: 2000.0, y: 1200.0 };
        let touches = vec![Touch::Down(icon), Touch::Move(middle), Touch::Up, Touch::Down(ring)];
        let touches = &mut LongTouch(Some(touches));
        let log = log_of(wheel, "trace", hide_touches, touches, &mut AlwaysHere).await;
        assert!(log.contains("Open("), "{log}");
        assert_eq!(log.contains("Point("), !hide_touches, "{log}");
    }
}
