//! What odial sends must arrive here as it was meant.

#![cfg(target_os = "linux")]

use std::sync::Arc;
use std::time::Duration;

use odial::config::{Config, Profile};
use odial::dial::Feedback;
use odial::display::{Update, feed};
use odial::linux::link::ToDisplay;
use odial_display::linux::receiver::Receiver;
use odial_display::message::View;
use tokio::sync::mpsc;

/// Sends the updates and returns what the display shows in the end.
async fn shown(profile: &str, updates: Vec<Update>) -> View {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("display.sock");
    let receiver = Receiver::bind(&path).unwrap();
    let profile: Profile = Config::parse(profile).unwrap().default;
    let (sender, queue) = mpsc::unbounded_channel();
    sender.send(Update::Profile(Arc::new(profile))).unwrap();
    for update in updates {
        sender.send(update).unwrap();
    }
    drop(sender);
    let user = nix::unistd::getuid().as_raw();
    let feed = feed(ToDisplay::new(path, user), 4, queue);
    tokio::time::timeout(Duration::from_secs(10), feed).await.unwrap();
    receiver.latest().unwrap().expect("nothing arrived")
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
            let View::Menu { slices, selected } = view else { panic!("{view:?}") };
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
    let (title, value, unit) = ("a } b".into(), Some("40".into()), Some("%".into()));
    let expected = View::Function { title, value, unit };
    assert_eq!(shown(profile, vec![on(), view(Some(0), Some(0))]).await, expected);
}
