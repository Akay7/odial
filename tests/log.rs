//! Keep this the only test here: `tracing` remembers for the whole process which messages are
//! wanted, so tests that run beside it would disturb it.

use std::io;
use std::sync::{Arc, Mutex};

use odial::config::{Active, Config, Profile};
use odial::daemon::{self, Machine, Presence, Touches};
use odial::dial::{Dial, Effect};
use odial::log;
use odial::setup::Setup;
use odial::touch::{Point, Touch};
use tokio::sync::watch;

/// Touches the dial once, then the touchpad is gone.
struct OneTouch(Option<Vec<Touch>>);

impl Touches for OneTouch {
    async fn next(&mut self) -> io::Result<Vec<Touch>> {
        self.0.take().ok_or_else(|| io::Error::other("gone"))
    }
}

struct AlwaysHere;

impl Presence for AlwaysHere {
    async fn changed(&mut self) -> io::Result<()> {
        std::future::pending().await
    }

    async fn check(&mut self) -> io::Result<bool> {
        Ok(true)
    }
}

struct Nothing;

impl Machine for Nothing {
    fn use_profile(&mut self, _: &Arc<Profile>) {}

    fn use_config(&mut self, _: &Config) {}

    fn renew(&mut self) -> io::Result<()> {
        Ok(())
    }

    fn arrive(&mut self) -> io::Result<()> {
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
    let written = Written::default();
    let writer = written.clone();
    let subscriber = log::subscriber(filter.parse().unwrap(), hide_touches, move || writer.clone());
    let _guard = tracing::subscriber::set_default(subscriber);

    // Holding the icon for no time at all switches the dial on.
    let config = Config::parse("[settings]\nactivation_time = 0.0").unwrap();
    let layout = config.layout_for(0x2808, 0x0357, true).unwrap();
    let dial = Dial::new(
        config.settings.clone(),
        layout,
        Point { x: 4010.0, y: 2443.0 },
        Arc::new(config.default.clone()),
    );
    let (icon, ring) = (Point { x: 3900.0, y: 100.0 }, Point { x: 586.0, y: 273.0 });
    let touches = vec![Touch::Down(icon), Touch::Up, Touch::Down(ring), Touch::Up];
    let (_windows, window) = watch::channel(Active::default());
    let stop = std::future::pending();
    let mut touches = OneTouch(Some(touches));
    let (_setups, setup) = watch::channel(Arc::new(Setup { config, layout, chosen: None }));
    daemon::operate(setup, dial, &mut touches, window, &mut AlwaysHere, &mut Nothing, stop)
        .await
        .unwrap_err();

    let written = written.0.lock().unwrap();
    String::from_utf8(written.clone()).unwrap()
}

#[tokio::test]
async fn touches_can_be_kept_out_of_the_log() {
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
