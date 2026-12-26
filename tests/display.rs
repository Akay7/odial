use std::os::unix::net::UnixDatagram;
use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use odial::config::{Config, Profile};
use odial::dial::{Direction, Feedback};
use odial::display::{self, MAX_MESSAGE, Update};
use serde_json::{Value, json};
use tempfile::TempDir;
use tokio::sync::mpsc;
use tokio::task::JoinHandle;

const MENU: &str = r#"
[[default.function]]
title = "Scroll"
icon = "/scroll.svg"
clockwise = { scroll = 1 }

[[default.function]]
title = "Volume"
clockwise = { scroll = 1 }
value = "echo run >> $COUNT; echo 40"
unit = "%"

[[default.function]]
title = "Broken"
clockwise = { scroll = 1 }
value = "echo 13; exit 1"
"#;

fn profile(text: &str) -> Arc<Profile> {
    Arc::new(Config::parse(text).unwrap().default)
}

fn me() -> u32 {
    nix::unistd::getuid().as_raw()
}

struct Rig {
    updates: Option<mpsc::UnboundedSender<Update>>,
    screen: Option<tokio::net::UnixDatagram>,
    feed: JoinHandle<()>,
    dir: TempDir,
}

impl Rig {
    /// The dial is on and shows `MENU`.
    fn new(with_screen: bool) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("dial.sock");
        let screen = with_screen.then(|| listen(&path));
        let (updates, receiver) = mpsc::unbounded_channel();
        let feed = tokio::spawn(display::feed(path, me(), 4, receiver));
        let rig = Self { updates: Some(updates), screen, feed, dir };
        let count = rig.dir.path().join("count").display().to_string();
        rig.send(Update::Profile(profile(&MENU.replace("$COUNT", &count))));
        rig.send(Update::Switch(true));
        rig.view(None, None);
        rig
    }

    fn value_runs(&self) -> usize {
        let count = self.dir.path().join("count");
        std::fs::read_to_string(count).unwrap_or_default().lines().count()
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
        let mut buffer = [0; 2 * MAX_MESSAGE];
        let receive = self.screen.as_ref().unwrap().recv(&mut buffer);
        let received = tokio::time::timeout(Duration::from_secs(10), receive).await;
        let length = received.expect("no message").unwrap();
        buffer[..length].to_vec()
    }

    async fn shown(&self) -> Value {
        serde_json::from_slice(&self.raw().await).unwrap()
    }
}

fn listen(path: &Path) -> tokio::net::UnixDatagram {
    let socket = UnixDatagram::bind(path).unwrap();
    socket.set_nonblocking(true).unwrap();
    tokio::net::UnixDatagram::from_std(socket).unwrap()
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
    assert_eq!(rig.shown().await, function("Level", Some("7"), None));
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
    assert_eq!(rig.shown().await, function("Volume", Some("40"), Some("%")));
    rig.step(1);
    assert_eq!(rig.shown().await, function("Volume", Some("40"), Some("%")));
    assert_eq!(rig.value_runs(), 2);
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
async fn fast_rotation_shows_only_the_latest_state() {
    let rig = Rig::new(true);
    rig.view(None, Some(1));
    for _ in 0..50 {
        rig.step(1);
    }
    rig.view(Some(0), None);
    assert_eq!(rig.shown().await, menu(Some(0)));
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert_eq!(rig.value_runs(), 0, "a replaced state needs no value");
}

#[tokio::test]
async fn messages_are_not_sent_faster_than_the_display_reads() {
    let rig = Rig::new(true);
    let start = Instant::now();
    let mut messages = 0;
    while start.elapsed() < Duration::from_millis(500) {
        rig.step(0);
        tokio::time::sleep(Duration::from_millis(2)).await;
        while rig.screen.as_ref().unwrap().try_recv(&mut [0; 1024]).is_ok() {
            messages += 1;
        }
    }
    assert!((5..=11).contains(&messages), "{messages} messages in half a second");
}

#[tokio::test]
async fn a_hanging_value_command_is_stopped_with_its_children() {
    let rig = Rig::new(true);
    let pids = rig.dir.path().join("pids");
    rig.send(Update::Profile(profile(&format!(
        "[[default.function]]\ntitle = \"Slow\"\nclockwise = {{ scroll = 1 }}\n\
         value = \"sh -c 'echo $$ > {}; sleep 60' | cat\"",
        pids.display()
    ))));
    rig.view(None, Some(0));
    let start = Instant::now();
    assert_eq!(rig.shown().await, function("Slow", None, None));
    assert!(start.elapsed() < Duration::from_secs(2));
    let pid = std::fs::read_to_string(pids).unwrap();
    let process = Path::new("/proc").join(pid.trim()).join("stat");
    tokio::time::sleep(Duration::from_millis(100)).await;
    // Gone, or a zombie that init has yet to collect.
    let state = std::fs::read_to_string(process).unwrap_or(") Z".into());
    assert!(state.contains(") Z"), "still running: {state}");
}

#[tokio::test]
async fn without_a_screen_no_value_is_read() {
    let rig = Rig::new(false);
    rig.view(Some(1), Some(1));
    tokio::time::sleep(Duration::from_millis(200)).await;
    // A display that has ended leaves its socket behind.
    drop(UnixDatagram::bind(rig.dir.path().join("dial.sock")).unwrap());
    rig.step(1);
    tokio::time::sleep(Duration::from_millis(200)).await;
    assert_eq!(rig.value_runs(), 0);
}

#[tokio::test]
async fn a_display_that_stalls_still_learns_that_the_dial_is_off() {
    let rig = Rig::new(true);
    for i in 0..60 {
        rig.view(Some(i % 2), None);
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    rig.send(Update::Switch(false));
    let off = async { while rig.shown().await != json!({"enabled": false}) {} };
    tokio::time::timeout(Duration::from_secs(5), off).await.expect("the message was lost");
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
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("dial.sock");
    let screen = listen(&path);
    for (user, expected) in [(me() + 1, false), (me(), true)] {
        let (updates, receiver) = mpsc::unbounded_channel();
        let feed = tokio::spawn(display::feed(path.clone(), user, 4, receiver));
        updates.send(Update::Switch(false)).unwrap();
        drop(updates);
        feed.await.unwrap();
        assert_eq!(screen.try_recv(&mut [0; 1024]).is_ok(), expected);
    }
}

#[tokio::test]
async fn a_closed_dial_is_not_shown() {
    let rig = Rig::new(true);
    rig.view(None, Some(1));
    assert_eq!(rig.shown().await, function("Volume", Some("40"), Some("%")));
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
    rig.send(Update::Profile(profile(&MENU.replace("Broken", "Other"))));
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
    let count = rig.dir.path().join("count").display().to_string();
    let shown = profile(&MENU.replace("$COUNT", &count));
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
