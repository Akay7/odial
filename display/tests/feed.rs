//! What odial sends must arrive here as it was meant.

use std::sync::Arc;
use std::time::Duration;

use odial::config::{Config, Profile};
use odial::dial::Feedback;
use odial::display::{Update, feed};
use odial_display::message::View;
use tokio::sync::mpsc;
use tokio::time::{sleep, timeout};

use self::place::Place;

/// Sends the updates, which all wait before the first message, and returns what the display shows.
async fn shown(profile: &str, updates: Vec<Update>) -> View {
    let place = Place::new();
    let profile: Profile = Config::parse(profile).unwrap().default;
    let (sender, queue) = mpsc::unbounded_channel();
    sender.send(Update::Profile(Arc::new(profile))).unwrap();
    for update in updates {
        sender.send(update).unwrap();
    }
    let feed = tokio::spawn(feed(place.way(), 4, queue));
    let arriving = async {
        loop {
            match place.latest() {
                Some(view) => return view,
                None => sleep(Duration::from_millis(5)).await,
            }
        }
    };
    let view = timeout(Duration::from_secs(10), arriving).await.expect("nothing arrived");
    drop(sender);
    timeout(Duration::from_secs(10), feed).await.unwrap().unwrap();
    view
}

fn functions(count: usize, title: impl Fn(usize) -> String) -> String {
    let function = |index| {
        format!("[[default.function]]\ntitle = \"{}\"\npress = {{ scroll = 1 }}\n", title(index))
    };
    (0..count).map(function).collect()
}

fn view(selected: Option<usize>, active: Option<usize>) -> Update {
    Update::Feedback(Feedback::View { group: None, selected, active })
}

#[tokio::test]
async fn the_selection_arrives_however_similar_the_titles_are() {
    let long = "Увеличить ".repeat(80);
    let similar = [
        functions(4, |index| format!("F{index}")),
        functions(36, |index| format!("Switch to workspace number {index}")),
        functions(36, |index| format!("{long}{index}")),
    ];
    for profile in &similar {
        for wanted in [Some(0), Some(3), None] {
            let view = shown(profile, vec![Update::Switch(true), view(wanted, None)]).await;
            let View::Menu { slices, selected, .. } = view else { panic!("{view:?}") };
            assert!(slices.len() == 4 || slices.len() == 36);
            assert_eq!(selected, wanted);
        }
    }
}

#[tokio::test]
async fn every_kind_of_picture_arrives() {
    let profile = "[[default.function]]\ntitle = \"a } b\"\nclockwise = { scroll = 1 }\n\
                   value = \"echo 40\"\nunit = \"%\"\n[[default.function]]\ntitle = \"c\"\n\
                   press = { scroll = 1 }";
    let on = || Update::Switch(true);
    assert_eq!(shown(profile, vec![on(), Update::Switch(false)]).await, View::Off);
    let pressed = Update::Feedback(Feedback::Press(true));
    let expected = View::Pressed { title: Some("a } b".into()) };
    assert_eq!(shown(profile, vec![on(), view(Some(0), None), pressed]).await, expected);
    let value = Some("40".into());
    let (title, unit) = ("a } b".into(), Some("%".into()));
    let expected = View::Function { title, value, unit, key: None };
    let mut arrived = View::Off;
    // odial leaves the value out if the computer is too busy to give it in time.
    for _ in 0..5 {
        arrived = shown(profile, vec![on(), view(Some(0), Some(0))]).await;
        if arrived == expected {
            break;
        }
    }
    assert_eq!(arrived, expected);
}

#[cfg(target_os = "linux")]
mod place {
    use std::path::PathBuf;

    use odial::linux::link::ToDisplay;
    use odial_display::linux::receiver::Receiver;
    use odial_display::message::View;
    use tempfile::TempDir;

    pub struct Place {
        _dir: TempDir,
        socket: PathBuf,
        receiver: Receiver,
    }

    impl Place {
        pub fn new() -> Self {
            let dir = tempfile::tempdir().unwrap();
            let socket = dir.path().join("display.sock");
            let receiver = Receiver::bind(&socket).unwrap();
            Self { _dir: dir, socket, receiver }
        }

        pub fn way(&self) -> ToDisplay {
            ToDisplay::new(self.socket.clone(), nix::unistd::getuid().as_raw())
        }

        pub fn latest(&self) -> Option<View> {
            self.receiver.latest().unwrap().map(|message| message.view)
        }
    }
}

#[cfg(target_os = "windows")]
mod place {
    use std::sync::atomic::{AtomicU32, Ordering};

    use odial::windows::link::ToDisplay;
    use odial::windows::pipe::Names;
    use odial_display::message::View;
    use odial_display::windows::receiver::Receiver;

    pub struct Place {
        names: Names,
        receiver: Receiver,
    }

    impl Place {
        pub fn new() -> Self {
            static COUNT: AtomicU32 = AtomicU32::new(0);
            let number = COUNT.fetch_add(1, Ordering::Relaxed);
            let prefix = format!("odial-test-shown-{}-{number}", std::process::id());
            let names = Names { prefix, ..Names::own().unwrap() };
            let receiver = Receiver::listen_on(&names).unwrap();
            Self { names, receiver }
        }

        pub fn way(&self) -> ToDisplay {
            ToDisplay::new(self.names.clone())
        }

        pub fn latest(&self) -> Option<View> {
            self.receiver.take().view
        }
    }
}
