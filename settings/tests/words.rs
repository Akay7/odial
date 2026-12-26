//! What things are called on each system.

use std::fs;

use iced::{Settings, Size};
use iced_test::Simulator;
use iced_test::selector::Candidate;
use odial::config::Modifier;
use odial_settings::document::Menu;
use odial_settings::keys;
use odial_settings::platform::words;
use odial_settings::window::{Message, Window};

#[cfg(target_os = "windows")]
mod expected {
    pub const KEYS: [&str; 3] = ["Win + Tab", "Right Win", "PrtScn"];
    pub const ANSWERS: [&str; 3] = ["Save", "Don't save", "Cancel"];
    pub const QUESTION: &str = "Do you want to save your changes?";
    pub const PLACE: &str = "in the Start menu.";
    pub const COMMAND: &str = "notepad";
    pub const STYLE: &str = "Windows colours";
    pub const HELD_KEY: &str = "for a moment: hold it and turn, whatever the dial shows.";
    pub const CHOSEN_KEY: &str = "to return to what was open.";
}

#[cfg(target_os = "linux")]
mod expected {
    pub const KEYS: [&str; 3] = ["Meta + Tab", "Right Meta", "Print"];
    pub const ANSWERS: [&str; 3] = ["Save", "Discard", "Cancel"];
    pub const QUESTION: &str = "Do you want to save your changes or discard them?";
    pub const PLACE: &str = "in the program menu.";
    pub const COMMAND: &str = "konsole";
    pub const STYLE: &str = "KDE colours";
    pub const HELD_KEY: &str = "This needs KDE Plasma 6.6 or newer.";
    pub const CHOSEN_KEY: &str = "to return to what was open. This needs KDE Plasma 6.6 or newer.";
}

const FILE: &str = r#"
[[app]]
match = ["x"]
[[app.function]]
title = "a"
press = { keys = ["KEY_LEFTMETA", "KEY_TAB"] }
"#;

/// Everything that can be read in the window after these messages, from the top to the bottom.
fn texts(messages: Vec<Message>) -> Vec<String> {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config.toml");
    fs::write(&path, FILE).unwrap();
    let mut window = Window::new(path, Vec::new());
    for message in messages {
        window.update(message);
    }
    let mut texts = Vec::new();
    let mut ui = Simulator::with_size(Settings::default(), Size::new(900.0, 900.0), window.view());
    let collect = |candidate: Candidate<'_>| {
        if let Candidate::Text { content, .. } = candidate {
            texts.push(content.to_owned());
        }
        None::<()>
    };
    assert!(ui.find(collect).is_err());
    texts
}

#[test]
fn keys_have_the_names_that_are_printed_on_them() {
    let shortcuts: [&[&str]; 3] =
        [&["KEY_LEFTMETA", "KEY_TAB"], &["KEY_RIGHTMETA"], &["KEY_SYSRQ"]];
    let label = |names: &[&str]| {
        keys::label(&names.iter().map(|name| name.to_string()).collect::<Vec<_>>())
    };
    assert_eq!(shortcuts.map(label), expected::KEYS);
    let menu = texts(vec![Message::Choose(Menu::App(0))]);
    assert!(menu.contains(&format!("Press: {}", expected::KEYS[0])), "{menu:?}");
}

#[test]
fn the_question_is_the_one_of_the_desktop() {
    let messages = [Message::Choose(Menu::App(0)), Message::Delete(0), Message::CloseRequested];
    let dialog = texts(messages.into());
    let [.., question, first, second, third] = &dialog[..] else { panic!("{dialog:?}") };
    assert_eq!(question, expected::QUESTION);
    assert_eq!([first, second, third], expected::ANSWERS);
}

#[test]
fn hints_fit_the_system() {
    let dial = texts(vec![Message::OpenScreen]);
    assert!(dial.iter().any(|text| text.ends_with(expected::PLACE)), "{dial:?}");
    let function = texts(vec![Message::AddFunction, Message::OwnFunction]);
    assert!(function.iter().any(|text| text.ends_with(expected::HELD_KEY)), "{function:?}");
    let shift = Message::Modifier(Some(Modifier::Shift));
    let function = texts(vec![Message::AddFunction, Message::OwnFunction, shift]);
    assert!(function.iter().any(|text| text.ends_with(expected::CHOSEN_KEY)), "{function:?}");
    assert_eq!(words::EXAMPLE_COMMAND, expected::COMMAND);
    assert_eq!(words::DESKTOP_STYLE, expected::STYLE);
}
