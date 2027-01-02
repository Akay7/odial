//! What odial tells the display. `Place` is where that listens, and `Screen` stands in for it.

use std::io::Write;
use std::sync::Arc;
use std::sync::mpsc::RecvTimeoutError;
use std::time::Duration;

use odial::config::{Config, Modifier, Profile};
use odial::dial::{Direction, Feedback};
use odial::display::{self, MAX_MESSAGE, Update};
use odial::platform::link::ToDisplay;
use serde_json::{Value, json};
use tokio::sync::mpsc;
use tokio::task::JoinHandle;
use tokio::time::{Instant, sleep, timeout};

use self::place::{Place, Screen};

/// Enough for everything that should happen, also on a busy computer.
const PATIENCE: Duration = Duration::from_secs(20);

/// Commands that note each run, and print a value, or print one and fail.
#[cfg(target_os = "linux")]
const VALUES: [&str; 2] = ["echo run >> '$COUNT'; echo 40", "echo 13; exit 1"];
#[cfg(target_os = "windows")]
const VALUES: [&str; 2] = [r#"echo run>>"$COUNT"&echo 40"#, "echo 13&exit 1"];

const MENU: &str = r#"
[[default.function]]
title = "Scroll"
icon = "/scroll.svg"
clockwise = { scroll = 1 }

[[default.function]]
title = "Volume"
clockwise = { scroll = 1 }
value = '''$VALUE'''
unit = "%"

[[default.function]]
title = "Broken"
clockwise = { scroll = 1 }
value = '''$FAILURE'''
"#;

fn profile(text: &str) -> Arc<Profile> {
    Arc::new(Config::parse(text).unwrap().default)
}

struct Rig {
    updates: Option<mpsc::UnboundedSender<Update>>,
    screen: Option<Screen>,
    feed: JoinHandle<()>,
    place: Place,
    _watchdog: std::sync::mpsc::Sender<()>,
}

impl Rig {
    /// The dial is on and shows `MENU`. Its commands have a lot of time.
    fn new(with_screen: bool) -> Self {
        Self::with(with_screen, |way, updates| {
            tokio::spawn(display::feed_within(PATIENCE / 2, way, 4, updates))
        })
    }

    fn with(
        with_screen: bool,
        feed: impl FnOnce(ToDisplay, mpsc::UnboundedReceiver<Update>) -> JoinHandle<()>,
    ) -> Self {
        let place = Place::new();
        let screen = with_screen.then(|| place.listen());
        let (updates, receiver) = mpsc::unbounded_channel();
        let feed = feed(place.way(), receiver);
        let rig = Self { updates: Some(updates), screen, feed, place, _watchdog: watchdog() };
        rig.send(Update::Profile(profile(&rig.menu())));
        rig.send(Update::Switch(true));
        rig.view(None, None);
        rig
    }

    fn menu(&self) -> String {
        let value = VALUES[0].replace("$COUNT", self.place.count());
        MENU.replace("$VALUE", &value).replace("$FAILURE", VALUES[1])
    }

    fn value_runs(&self) -> usize {
        std::fs::read_to_string(self.place.count()).unwrap_or_default().lines().count()
    }

    fn send(&self, update: Update) {
        assert!(self.updates.as_ref().unwrap().send(update).is_ok(), "the feed ended");
    }

    fn view(&self, selected: Option<usize>, active: Option<usize>) {
        self.send(Update::Feedback(Feedback::View { group: None, selected, active }));
    }

    fn step(&self, function: usize) {
        let direction = Direction::Clockwise;
        self.send(Update::Feedback(Feedback::Step { function, direction }));
    }

    async fn raw(&self) -> Vec<u8> {
        let receive = self.screen.as_ref().unwrap().receive();
        timeout(PATIENCE, receive).await.expect("no message")
    }

    async fn shown(&self) -> Value {
        serde_json::from_slice(&self.raw().await).unwrap()
    }

    /// When the messages of the next second come. Meanwhile the user turns all the time, or once.
    ///
    /// Only for a clock that starts paused: it goes on when nobody has anything to do. So it does
    /// not matter how busy the computer is.
    async fn times(&self, turns_on: bool) -> Vec<Duration> {
        let screen = self.screen.as_ref().unwrap();
        let start = Instant::now();
        let mut times = Vec::new();
        self.step(1);
        while start.elapsed() < Duration::from_secs(1) {
            tokio::select! {
                biased;
                _ = screen.receive() => {
                    times.push(start.elapsed());
                    assert!(times.len() < 1000, "it never ends: {:?}", &times[..50]);
                }
                () = sleep(Duration::from_millis(1)) => {
                    if turns_on {
                        self.step(1);
                    }
                }
            }
        }
        times
    }
}

/// Ends the tests if one of them takes for ever. A feed that never pauses does not give the thread
/// back, so no time limit of Tokio can help. It goes away with what this returns.
fn watchdog() -> std::sync::mpsc::Sender<()> {
    let (sender, receiver) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        if receiver.recv_timeout(Duration::from_secs(120)) == Err(RecvTimeoutError::Timeout) {
            // Unlike `eprintln`, this is also shown if the test does not end by itself.
            let _ = writeln!(std::io::stderr(), "a test of the display never ends");
            std::process::exit(1);
        }
    });
    sender
}

fn value(text: &str) -> Option<&str> {
    Some(text)
}

fn menu(selected: Option<usize>) -> Value {
    json!({
        "enabled": true,
        "titles": ["Scroll", "Volume", "Broken", null],
        "icons": ["/scroll.svg", null, null, null],
        "selected": selected,
    })
}

fn function(title: &str, value: Option<&str>, unit: Option<&str>) -> Value {
    json!({"enabled": true, "title": title, "value": value, "unit": unit})
}

#[tokio::test]
async fn the_number_of_slices_can_change() {
    let rig = Rig::new(true);
    assert_eq!(rig.shown().await, menu(None));
    rig.send(Update::MenuSlices(5));
    let shown = rig.shown().await;
    assert_eq!(shown["titles"], json!(["Scroll", "Volume", "Broken", null, null]));
    assert_eq!(shown["icons"].as_array().unwrap().len(), 5);
}

#[tokio::test]
async fn a_group_is_shown_like_a_menu() {
    let rig = Rig::new(true);
    rig.shown().await;
    rig.send(Update::Profile(profile(
        r#"
[[default.function]]
title = "Scroll"
clockwise = { scroll = 1 }

[[default.function]]
title = "Programs"

[[default.function.function]]
title = "Konsole"
icon = "/konsole.svg"
press = { command = "konsole" }

[[default.function.function]]
title = "Level"
clockwise = { scroll = 1 }
value = "echo 7"
"#,
    )));
    let view = |selected, active| {
        rig.send(Update::Feedback(Feedback::View { group: Some(1), selected, active }));
    };
    let menu = |selected: Option<usize>| {
        json!({
            "enabled": true,
            "titles": ["Konsole", "Level", null, null],
            "icons": ["/konsole.svg", null, null, null],
            "selected": selected,
        })
    };
    view(Some(1), None);
    assert_eq!(rig.shown().await, menu(Some(1)));
    rig.send(Update::Feedback(Feedback::Press(true)));
    let pressed = json!({"enabled": true, "input": "center", "value": 1, "title": "Level"});
    assert_eq!(rig.shown().await, pressed);
    rig.send(Update::Feedback(Feedback::Press(false)));
    view(Some(1), Some(1));
    assert_eq!(rig.shown().await, function("Level", value("7"), None));
    view(None, None);
    assert_eq!(rig.shown().await, menu(None));

    // Another profile starts with its main menu, even with a group at the same place.
    rig.send(Update::Profile(profile(
        "[[default.function]]\ntitle = \"One\"\npress = { scroll = 1 }\n\
         [[default.function]]\ntitle = \"Two\"\n\
         [[default.function.function]]\ntitle = \"Inner\"\npress = { scroll = 1 }\n",
    )));
    let shown = rig.shown().await;
    assert_eq!(shown["titles"], json!(["One", "Two", null, null]));
}

#[tokio::test]
async fn switching_and_the_menu_are_shown() {
    let rig = Rig::new(true);
    assert_eq!(rig.shown().await, menu(None));
    rig.view(Some(1), None);
    assert_eq!(rig.shown().await, menu(Some(1)));
    rig.send(Update::Switch(false));
    assert_eq!(rig.shown().await, json!({"enabled": false}));
}

#[tokio::test]
async fn a_press_is_shown_and_then_the_view_again() {
    let rig = Rig::new(true);
    let pressed = |title| json!({"enabled": true, "input": "center", "value": 1, "title": title});
    rig.view(Some(0), None);
    assert_eq!(rig.shown().await, menu(Some(0)));
    rig.send(Update::Feedback(Feedback::Press(true)));
    assert_eq!(rig.shown().await, pressed("Scroll"));
    rig.send(Update::Feedback(Feedback::Press(false)));
    assert_eq!(rig.shown().await, menu(Some(0)));
    rig.view(None, Some(1));
    rig.shown().await;
    rig.send(Update::Feedback(Feedback::Press(true)));
    assert_eq!(rig.shown().await, pressed("Volume"));
}

#[tokio::test]
async fn an_open_function_shows_its_value() {
    let rig = Rig::new(true);
    rig.view(Some(1), Some(1));
    assert_eq!(rig.shown().await, function("Volume", value("40"), Some("%")));
    rig.step(1);
    assert_eq!(rig.shown().await, function("Volume", value("40"), Some("%")));
    assert_eq!(rig.value_runs(), 2);
}

#[tokio::test]
async fn a_function_for_a_key_is_shown_like_an_open_one() {
    let rig = Rig::new(true);
    let volume = function("Volume", value("40"), Some("%"));
    let own =
        "[[app]]\nmatch = [\"a\"]\n[[app.function]]\ntitle = \"Zoom\"\npress = { scroll = 1 }\n";
    let with_key = rig.menu().replace("unit = \"%\"", "unit = \"%\"\nmodifier = \"shift\"");
    let config = Config::parse(&format!("{with_key}{own}")).unwrap();
    // It is in both menus, but `Zoom` has the same number in that of the application.
    for (profile, back) in [
        (config.default.clone(), menu(Some(0))),
        (
            config.apps[0].profile.clone(),
            json!({
                "enabled": true,
                "titles": ["Zoom", null, null, null],
                "icons": [null, null, null, null],
                "selected": 0,
            }),
        ),
    ] {
        rig.send(Update::Profile(Arc::new(profile)));
        rig.view(Some(0), None);
        while rig.shown().await != back {}
        let runs = rig.value_runs();
        rig.send(Update::Feedback(Feedback::Quick(0)));
        assert_eq!(rig.shown().await, volume);
        rig.step(0);
        assert_eq!(rig.shown().await, volume);
        assert_eq!(rig.value_runs(), runs + 2, "each step may change the value");
        rig.view(Some(0), None);
        assert_eq!(rig.shown().await, back);
        rig.send(Update::Feedback(Feedback::Closed));
        assert_eq!(rig.shown().await, json!({"enabled": false}));
        rig.send(Update::Feedback(Feedback::Quick(0)));
        assert_eq!(rig.shown().await, volume, "it opens the dial");
        rig.send(Update::Feedback(Feedback::Closed));
        assert_eq!(rig.shown().await, json!({"enabled": false}));
    }
}

/// `MENU` with a key for Volume, and for one that is in a group.
const KEYS: &str = r#"
[[default.function]]
title = "Scroll"
clockwise = { scroll = 1 }

[[default.function]]
title = "Undo"
modifier = "ctrl"
clockwise = { scroll = 1 }

[[default.function]]
title = "Volume"
modifier = "shift"
clockwise = { scroll = 1 }

[[default.function]]
title = "View"

[[default.function.function]]
title = "Rotate"
modifier = "alt"
clockwise = { scroll = 1 }

[[default.function.function]]
title = "Tilt"
clockwise = { scroll = 1 }

[[app]]
match = ["a"]

[[app.function]]
title = "Zoom"
clockwise = { scroll = 1 }

[[app.function]]
title = "Brush"
modifier = "ctrl"
clockwise = { scroll = 1 }
"#;

/// What the last message says about keys: that of the menu, and that of a function.
async fn named(rig: &Rig) -> (Value, Value) {
    let shown = rig.shown().await;
    (shown["keys"].clone(), shown["key"].clone())
}

#[tokio::test]
async fn the_menu_names_every_key_until_something_is_selected() {
    let rig = Rig::new(true);
    let config = Config::parse(KEYS).unwrap();
    rig.send(Update::KeysTold(true));
    rig.send(Update::Profile(Arc::new(config.default.clone())));
    let view = |group, selected| {
        rig.send(Update::Feedback(Feedback::View { group, selected, active: None }));
    };
    let keys = || json!([["Shift", "Volume"], ["Ctrl", "Undo"], ["Alt", "Rotate"]]);
    // In the menu, and in the group.
    for (group, selected, expected) in [
        (None, None, (keys(), Value::Null)),
        (None, Some(0), (Value::Null, Value::Null)),
        (None, Some(1), (Value::Null, json!("Ctrl"))),
        (None, Some(2), (Value::Null, json!("Shift"))),
        (None, Some(3), (Value::Null, Value::Null)),
        (Some(3), None, (keys(), Value::Null)),
        (Some(3), Some(0), (Value::Null, json!("Alt"))),
        (Some(3), Some(1), (Value::Null, Value::Null)),
    ] {
        view(group, selected);
        assert_eq!(named(&rig).await, expected, "{group:?} {selected:?}");
    }

    // The application has its own function for Ctrl.
    rig.send(Update::Profile(Arc::new(config.apps[0].profile.clone())));
    let keys = json!([["Shift", "Volume"], ["Ctrl", "Brush"], ["Alt", "Rotate"]]);
    assert_eq!(named(&rig).await, (keys, Value::Null));
}

#[tokio::test]
async fn an_open_function_names_no_key() {
    let rig = Rig::new(true);
    rig.send(Update::KeysTold(true));
    rig.send(Update::Profile(profile(KEYS)));
    let index = profile(KEYS).function_for(Modifier::Shift).unwrap();
    rig.send(Update::Feedback(Feedback::Quick(index)));
    assert_eq!(rig.shown().await, function("Volume", None, None), "while Shift is held");
    rig.view(Some(2), Some(2));
    assert_eq!(rig.shown().await, function("Volume", None, None), "opened from the menu");
}

#[tokio::test]
async fn no_key_is_named_while_the_desktop_does_not_tell_them() {
    let rig = Rig::new(true);
    rig.send(Update::Profile(profile(KEYS)));
    rig.view(None, None);
    let nothing = (Value::Null, Value::Null);
    assert_eq!(named(&rig).await, nothing, "nobody has said so");
    rig.send(Update::KeysTold(true));
    assert_ne!(named(&rig).await, nothing);
    rig.send(Update::KeysTold(false));
    assert_eq!(named(&rig).await, nothing);
    rig.view(Some(2), None);
    assert_eq!(named(&rig).await, nothing);
    rig.send(Update::Feedback(Feedback::Quick(0)));
    assert_eq!(named(&rig).await, nothing);
}

#[tokio::test]
async fn a_long_message_leaves_the_names_of_the_keys_as_they_are() {
    let rig = Rig::new(true);
    rig.shown().await;
    // The first three have keys. In JSON, one of these letters takes six bytes.
    let functions: String = (0..36)
        .map(|i| {
            let key = ["alt", "ctrl", "shift"].get(i).map(|key| format!("modifier = \"{key}\"\n"));
            let title = "\\u0001".repeat(300);
            format!(
                "[[default.function]]\ntitle = \"{i} {title}\"\nclockwise = {{ scroll = 1 }}\n{}",
                key.unwrap_or_default()
            )
        })
        .collect();
    rig.send(Update::KeysTold(true));
    rig.send(Update::Profile(profile(&functions)));
    rig.view(None, None);
    let message = rig.raw().await;
    assert!(message.len() <= MAX_MESSAGE, "{} bytes", message.len());
    let message: Value = serde_json::from_slice(&message).unwrap();
    for (index, (key, title)) in [("Shift", "2 "), ("Ctrl", "1 "), ("Alt", "0 ")].iter().enumerate()
    {
        assert_eq!(message["keys"][index][0], *key);
        let shortened = message["keys"][index][1].as_str().unwrap();
        assert!(shortened.starts_with(title) && shortened.len() < 300, "{shortened:?}");
    }
    rig.view(Some(1), None);
    assert_eq!(rig.shown().await["key"], "Ctrl");
}

#[tokio::test]
async fn functions_without_a_working_value_show_none() {
    let rig = Rig::new(true);
    rig.view(Some(0), Some(0));
    assert_eq!(rig.shown().await, function("Scroll", None, None));
    rig.view(Some(2), Some(2));
    assert_eq!(rig.shown().await, function("Broken", None, None));
}

#[tokio::test]
async fn a_value_can_have_more_than_plain_letters() {
    let rig = Rig::new(true);
    rig.send(Update::Profile(profile(
        "[[default.function]]\ntitle = \"Heat\"\nclockwise = { scroll = 1 }\n\
         value = \"echo 20 °C\"",
    )));
    rig.view(None, Some(0));
    assert_eq!(rig.shown().await, function("Heat", value("20 °C"), None));
}

#[tokio::test]
async fn fast_rotation_shows_only_the_latest_state() {
    let rig = Rig::new(true);
    rig.view(None, Some(1));
    for _ in 0..50 {
        rig.step(1);
    }
    rig.view(Some(0), None);
    assert_eq!(rig.shown().await, menu(Some(0)));
    sleep(Duration::from_millis(300)).await;
    assert_eq!(rig.value_runs(), 0, "a replaced state needs no value");
}

/// Windows needs a moment for a step. The dial does not wait for it, but looks again.
#[cfg(target_os = "windows")]
#[tokio::test(start_paused = true)]
async fn a_value_of_windows_is_shown_at_once_and_followed_for_a_moment() {
    let rig = Rig::new(true);
    let volume = MENU.replace("$VALUE", "odial --value volume").replace("$FAILURE", VALUES[1]);
    rig.send(Update::Profile(profile(&volume)));
    rig.view(None, Some(1));
    // Until this first value is not followed any more.
    rig.times(false).await;

    let times = rig.times(false).await;
    // One every 12 ms, for 200 ms.
    assert!(times[0] < Duration::from_millis(10), "{times:?}");
    assert!((16..=18).contains(&times.len()), "{} messages: {times:?}", times.len());
    let last = times.last().unwrap().as_millis();
    assert!((190..=220).contains(&last), "{times:?}");
}

#[tokio::test(start_paused = true)]
async fn messages_are_not_sent_faster_than_the_display_reads() {
    let rig = Rig::new(true);
    rig.view(None, Some(0));
    rig.times(false).await;

    let times = rig.times(true).await;
    // One every 12 ms, and no pause between them.
    assert!((75..=84).contains(&times.len()), "{} messages: {times:?}", times.len());
    for eleven in times.windows(11) {
        let time = (eleven[10] - eleven[0]).as_millis();
        assert!((116..=135).contains(&time), "{time} ms: {eleven:?}");
    }
}

/// What the clock of the test above does not notice: how long odial itself needs for it.
#[cfg(target_os = "windows")]
#[tokio::test]
async fn a_value_of_windows_is_read_quickly() {
    let rig = Rig::new(true);
    let volume = MENU.replace("$VALUE", "odial --value volume").replace("$FAILURE", VALUES[1]);
    rig.send(Update::Profile(profile(&volume)));
    let screen = rig.screen.as_ref().unwrap();
    let (start, mut all) = (Instant::now(), Vec::new());
    // A busy computer can be too slow for that. Then once more: it has to work now and then.
    while start.elapsed() < Duration::from_secs(60) {
        // Until the last one is not followed any more.
        while timeout(Duration::from_millis(300), screen.receive()).await.is_ok() {}
        let step = Instant::now();
        rig.view(None, Some(1));
        assert_eq!(rig.shown().await["title"], "Volume");
        if step.elapsed() < Duration::from_millis(45) {
            return;
        }
        all.push(step.elapsed());
    }
    panic!("{all:?}");
}

/// The settings wait behind the dial for its message.
#[tokio::test]
async fn a_value_that_takes_too_long_is_left_out() {
    let command = if cfg!(target_os = "windows") {
        "ping -n 3 127.0.0.1 >nul & echo 40"
    } else {
        "sleep 2; echo 40"
    };
    let rig = Rig::with(true, |way, updates| tokio::spawn(display::feed(way, 4, updates)));
    rig.send(Update::Profile(profile(&rig.menu().replace(VALUES[1], command))));
    // On a busy computer, the command can end before odial looks at the time. Then once more.
    for _ in 0..5 {
        rig.view(None, Some(2));
        if rig.shown().await == function("Broken", None, None) {
            return;
        }
    }
    panic!("the value was waited for");
}

/// For Windows, the tests of `output::read` do this.
#[cfg(target_os = "linux")]
#[tokio::test]
async fn a_hanging_value_command_is_stopped_with_its_children() {
    // Enough for it to begin.
    let limit = Duration::from_secs(3);
    let rig =
        Rig::with(true, |way, updates| tokio::spawn(display::feed_within(limit, way, 4, updates)));
    let pids = rig.place.dir.path().join("pids");
    rig.send(Update::Profile(profile(&format!(
        "[[default.function]]\ntitle = \"Slow\"\nclockwise = {{ scroll = 1 }}\n\
         value = \"sh -c 'echo $$ > {}; sleep 60' | cat\"",
        pids.display()
    ))));
    rig.view(None, Some(0));
    assert_eq!(rig.shown().await, function("Slow", None, None));
    let pid = std::fs::read_to_string(pids).unwrap();
    let process = std::path::Path::new("/proc").join(pid.trim()).join("stat");
    // Gone, or a zombie that init has yet to collect.
    let goes_on = || std::fs::read_to_string(&process).is_ok_and(|state| !state.contains(") Z"));
    let end = async {
        while goes_on() {
            sleep(Duration::from_millis(10)).await
        }
    };
    timeout(PATIENCE, end).await.expect("still running");
}

#[tokio::test]
async fn without_a_screen_no_value_is_read() {
    let rig = Rig::new(false);
    rig.view(Some(1), Some(1));
    sleep(Duration::from_millis(200)).await;
    // On Linux, a display that has ended leaves its socket behind.
    drop(rig.place.listen());
    rig.step(1);
    sleep(Duration::from_millis(200)).await;
    assert_eq!(rig.value_runs(), 0);
}

#[tokio::test]
async fn a_display_that_stalls_still_learns_that_the_dial_is_off() {
    let rig = Rig::new(true);
    for i in 0..60 {
        rig.view(Some(i % 2), None);
        sleep(Duration::from_millis(20)).await;
    }
    rig.send(Update::Switch(false));
    let off = async { while rig.shown().await != json!({"enabled": false}) {} };
    timeout(PATIENCE, off).await.expect("the message was lost");
}

#[tokio::test]
async fn the_last_message_is_sent_before_the_feed_ends() {
    let mut rig = Rig::new(true);
    rig.shown().await;
    rig.send(Update::Switch(false));
    rig.updates = None;
    (&mut rig.feed).await.unwrap();
    assert_eq!(rig.shown().await, json!({"enabled": false}));
}

#[tokio::test]
async fn messages_fit_the_display() {
    let rig = Rig::new(true);
    rig.shown().await;
    let functions: String = (0..36)
        .map(|i| {
            format!(
                "[[default.function]]\ntitle = \"{i} {{ü}} {}\"\npress = {{ scroll = 1 }}\n\
                 icon = \"/usr/share/icons/breeze/actions/22/some-long-icon-name.svg\"\n",
                "x".repeat(i * 100)
            )
        })
        .collect();
    rig.send(Update::Profile(profile(&functions)));
    rig.view(Some(35), None);
    let message = rig.raw().await;
    assert!(message.len() <= MAX_MESSAGE, "{} bytes", message.len());
    let message: Value = serde_json::from_slice(&message).unwrap();
    assert_eq!(message["selected"], 35);
    assert!(message["titles"][35].as_str().unwrap().starts_with("35"));
}

#[tokio::test]
async fn another_users_display_gets_nothing() {
    for is_other in [true, false] {
        let place = Place::new();
        let screen = place.listen();
        let (updates, receiver) = mpsc::unbounded_channel();
        let way = if is_other { place.way_to_another_user() } else { place.way() };
        let feed = tokio::spawn(display::feed(way, 4, receiver));
        updates.send(Update::Switch(false)).unwrap();
        drop(updates);
        feed.await.unwrap();
        if is_other {
            let nothing = timeout(Duration::from_millis(200), screen.receive()).await;
            assert!(nothing.is_err(), "{nothing:?}");
        } else {
            timeout(PATIENCE, screen.receive()).await.expect("no message");
        }
    }
}

#[tokio::test]
async fn a_display_that_ends_and_comes_back_is_reached_again() {
    let mut rig = Rig::new(true);
    assert_eq!(rig.shown().await, menu(None));
    for selected in 0..3 {
        rig.screen = None;
        // Nobody gets this one.
        rig.send(Update::Switch(true));
        sleep(Duration::from_millis(100)).await;
        rig.screen = Some(rig.place.listen());
        rig.view(Some(selected), None);
        assert_eq!(rig.shown().await, menu(Some(selected)));
    }
}

/// Such large pictures that only a few of them can wait. On Linux, their size does not count.
#[cfg(target_os = "windows")]
#[tokio::test]
async fn a_display_that_stalls_with_large_pictures_goes_on_with_the_latest() {
    let rig = Rig::new(true);
    let functions: String = (0..36)
        .map(|i| {
            let title = format!("{i} {}", "x".repeat(400));
            format!("[[default.function]]\ntitle = \"{title}\"\npress = {{ scroll = 1 }}\n")
        })
        .collect();
    rig.send(Update::Profile(profile(&functions)));
    for i in 0..60 {
        rig.view(Some(i % 36), None);
        sleep(Duration::from_millis(20)).await;
    }
    rig.view(Some(35), None);
    let mut count = 0;
    let latest = async {
        while rig.shown().await["selected"] != 35 {
            count += 1;
        }
    };
    timeout(PATIENCE, latest).await.expect("the message was lost");
    assert!(count < 15, "{count} old pictures came first");
}

#[tokio::test]
async fn a_closed_dial_is_not_shown() {
    let rig = Rig::new(true);
    rig.view(None, Some(1));
    assert_eq!(rig.shown().await, function("Volume", value("40"), Some("%")));
    let runs = rig.value_runs();
    rig.send(Update::Feedback(Feedback::Closed));
    assert_eq!(rig.shown().await, json!({"enabled": false}));
    rig.send(Update::Switch(false));
    rig.shown().await;
    rig.send(Update::Switch(true));
    assert_eq!(rig.shown().await, json!({"enabled": false}), "on, but not open yet");
    assert_eq!(rig.value_runs(), runs);
}

#[tokio::test]
async fn only_a_view_opens_the_display() {
    let off = json!({"enabled": false});
    let rig = Rig::new(true);
    rig.shown().await;
    // Without being closed first, as when the dial is switched by a gesture.
    for on in [false, true] {
        rig.send(Update::Switch(on));
        assert_eq!(rig.shown().await, off);
    }
    rig.send(Update::Profile(profile(&rig.menu().replace("Broken", "Other"))));
    assert_eq!(rig.shown().await, off);
    for pressed in [true, false] {
        rig.send(Update::Feedback(Feedback::Press(pressed)));
        assert_eq!(rig.shown().await, off);
    }
    rig.step(0);
    assert_eq!(rig.shown().await, off);
    rig.view(None, None);
    assert_ne!(rig.shown().await, off);
    rig.send(Update::Switch(false));
    assert_eq!(rig.shown().await, off);
    rig.view(Some(0), None);
    assert_eq!(rig.shown().await, off, "not while it is switched off");
}

#[tokio::test]
async fn an_app_without_the_picture_shows_nothing_and_reads_no_value() {
    let rig = Rig::new(true);
    rig.shown().await;
    let shown = profile(&rig.menu());
    rig.send(Update::Profile(Arc::new(Profile { show: false, ..(*shown).clone() })));
    assert_eq!(rig.shown().await, json!({"enabled": false}));
    rig.view(None, Some(1));
    assert_eq!(rig.shown().await, json!({"enabled": false}));
    assert_eq!(rig.value_runs(), 0);
    rig.send(Update::Profile(shown));
    rig.view(None, None);
    assert_eq!(rig.shown().await, menu(None));
}

#[tokio::test]
async fn a_function_without_the_picture_shows_nothing_and_reads_no_value() {
    let rig = Rig::new(true);
    rig.shown().await;
    let mut hidden = (*profile(&rig.menu())).clone();
    hidden.functions[1].show = Some(false);
    hidden.quick = vec![hidden.functions[1].clone(), hidden.functions[0].clone()];
    rig.send(Update::Profile(Arc::new(hidden)));
    rig.view(None, None);
    assert_eq!(rig.shown().await, menu(None));
    let off = json!({"enabled": false});
    rig.view(Some(1), Some(1));
    assert_eq!(rig.shown().await, off);
    rig.send(Update::Feedback(Feedback::Press(true)));
    assert_eq!(rig.shown().await, off, "a press shows nothing either");
    rig.send(Update::Feedback(Feedback::Press(false)));
    assert_eq!(rig.shown().await, off);
    rig.view(Some(1), None);
    assert_eq!(rig.shown().await, menu(Some(1)), "the menu has it like the others");
    rig.send(Update::Feedback(Feedback::Quick(0)));
    assert_eq!(rig.shown().await, off, "with its key");
    rig.send(Update::Feedback(Feedback::Quick(1)));
    assert_eq!(rig.shown().await, function("Scroll", None, None));
    rig.view(None, Some(0));
    assert_eq!(rig.shown().await, function("Scroll", None, None));
    assert_eq!(rig.value_runs(), 0);
}

#[tokio::test]
async fn a_single_function_without_the_picture_does_not_flash() {
    let rig = Rig::new(true);
    assert_eq!(rig.shown().await, menu(None));
    let only = "[[default.function]]\ntitle = \"Only\"\nclockwise = { scroll = 1 }\n";
    rig.send(Update::Profile(profile(&format!("{only}show = false\n"))));
    assert_eq!(rig.shown().await, json!({"enabled": false}), "before the dial tells what is open");
    rig.send(Update::Profile(profile(only)));
    assert_eq!(rig.shown().await, function("Only", None, None));
}

#[tokio::test]
async fn the_display_learns_which_window_is_in_front() {
    let rig = Rig::new(true);
    assert_eq!(rig.shown().await, menu(None), "nothing is known yet");
    for is_settings in [false, true] {
        rig.send(Update::Front { is_settings });
        let mut expected = menu(None);
        expected["other_active"] = json!(!is_settings);
        assert_eq!(rig.shown().await, expected);
    }
    rig.view(None, Some(0));
    let mut expected = function("Scroll", None, None);
    expected["other_active"] = json!(false);
    assert_eq!(rig.shown().await, expected);
    rig.send(Update::Switch(false));
    assert_eq!(rig.shown().await, json!({"enabled": false}));
}

#[tokio::test]
async fn another_window_in_front_does_not_read_the_value_again() {
    let rig = Rig::new(true);
    rig.view(None, Some(1));
    while rig.shown().await["value"] != json!("40") {}
    let runs = rig.value_runs();
    rig.send(Update::Front { is_settings: true });
    let mut expected = function("Volume", Some("40"), Some("%"));
    expected["other_active"] = json!(false);
    assert_eq!(rig.shown().await, expected);
    assert_eq!(rig.value_runs(), runs);
    rig.step(1);
    assert_eq!(rig.shown().await, expected);
    assert_eq!(rig.value_runs(), runs + 1);
}

#[cfg(target_os = "linux")]
mod place {
    use std::os::unix::net::UnixDatagram;
    use std::path::PathBuf;

    use nix::unistd::getuid;
    use odial::display::MAX_MESSAGE;
    use odial::platform::link::ToDisplay;
    use tempfile::TempDir;

    pub struct Place {
        pub dir: TempDir,
        count: String,
        socket: PathBuf,
    }

    impl Place {
        pub fn new() -> Self {
            let dir = tempfile::tempdir().unwrap();
            let count = dir.path().join("count").display().to_string();
            let socket = dir.path().join("dial.sock");
            Self { dir, count, socket }
        }

        /// The file where value commands note their runs.
        pub fn count(&self) -> &str {
            &self.count
        }

        pub fn way(&self) -> ToDisplay {
            ToDisplay::new(self.socket.clone(), getuid().as_raw())
        }

        /// The same place, but odial expects somebody else there.
        pub fn way_to_another_user(&self) -> ToDisplay {
            ToDisplay::new(self.socket.clone(), getuid().as_raw() + 1)
        }

        pub fn listen(&self) -> Screen {
            // An earlier one may have left it behind.
            let _ = std::fs::remove_file(&self.socket);
            let socket = UnixDatagram::bind(&self.socket).unwrap();
            socket.set_nonblocking(true).unwrap();
            Screen(tokio::net::UnixDatagram::from_std(socket).unwrap())
        }
    }

    pub struct Screen(tokio::net::UnixDatagram);

    impl Screen {
        pub async fn receive(&self) -> Vec<u8> {
            let mut buffer = [0; 2 * MAX_MESSAGE];
            let length = self.0.recv(&mut buffer).await.unwrap();
            buffer[..length].to_vec()
        }
    }
}

#[cfg(target_os = "windows")]
mod place {
    use std::sync::atomic::{AtomicU32, Ordering};

    use odial::display::MAX_MESSAGE;
    use odial::platform::link::ToDisplay;
    use odial::windows::pipe::{Connection, Listener, Names, Program};
    use tempfile::TempDir;
    use tokio::net::windows::named_pipe::NamedPipeServer;
    use tokio::sync::Mutex;

    pub struct Place {
        _dir: TempDir,
        count: String,
        names: Names,
        others: Names,
    }

    impl Place {
        pub fn new() -> Self {
            static COUNT: AtomicU32 = AtomicU32::new(0);
            let dir = tempfile::tempdir().unwrap();
            let count = dir.path().join("count").display().to_string();
            let number = COUNT.fetch_add(1, Ordering::Relaxed);
            let prefix = format!("odial-test-feed-{}-{number}", std::process::id());
            let Names { session, user, .. } = Names::own().unwrap();
            // Both lead to the same pipe, but the second one expects another user there.
            let others = format!("other-display-{session}-{user}");
            let others = Names { prefix: prefix.clone(), session: 0, user: others };
            let names = Names { prefix: format!("{prefix}-display-0-other"), session, user };
            assert_eq!(names.path(Program::Display), others.path(Program::Display));
            Self { _dir: dir, count, names, others }
        }

        /// The file where value commands note their runs.
        pub fn count(&self) -> &str {
            &self.count
        }

        pub fn way(&self) -> ToDisplay {
            ToDisplay::new(self.names.clone())
        }

        /// The same place, but odial expects somebody else there.
        pub fn way_to_another_user(&self) -> ToDisplay {
            ToDisplay::new(self.others.clone())
        }

        pub fn listen(&self) -> Screen {
            Screen(Mutex::new((Listener::claim(&self.names, Program::Display).unwrap(), None)))
        }
    }

    pub struct Screen(Mutex<(Listener, Option<Connection<NamedPipeServer>>)>);

    impl Screen {
        /// Safe to cancel.
        pub async fn receive(&self) -> Vec<u8> {
            let (listener, connection) = &mut *self.0.lock().await;
            loop {
                let line = async {
                    match connection.as_mut() {
                        Some(connection) => connection.read().await.unwrap(),
                        None => std::future::pending().await,
                    }
                };
                tokio::select! {
                    // First what is left in the old one.
                    biased;
                    line = line => match line {
                        Some(line) => return line,
                        None => *connection = None,
                    },
                    next = listener.next() => {
                        *connection = Some(Connection::new(next.unwrap(), 2 * MAX_MESSAGE));
                    }
                }
            }
        }
    }
}
