//! The ready-made functions.

use crate::document::{Action, Document, Function, Menu};

/// In the order in which they are offered.
pub fn all() -> Vec<Function> {
    let mut presets =
        Document::parse("").expect("odial accepts an empty configuration").functions(Menu::Normal);
    let shortcuts = |title: &str, icon: &str, right: &[&str], left: &[&str]| {
        let keys = |names: &[&str]| {
            Some(Action::Keys(names.iter().map(|name| format!("KEY_{name}")).collect()))
        };
        Function {
            title: title.into(),
            icon: Some(format!("/usr/share/icons/breeze/actions/22/{icon}.svg")),
            threshold: Some(45.0),
            clockwise: keys(right),
            counterclockwise: keys(left),
            ..Default::default()
        }
    };
    presets.extend([
        shortcuts("Zoom", "zoom-in", &["LEFTCTRL", "EQUAL"], &["LEFTCTRL", "MINUS"]),
        shortcuts(
            "Undo and redo",
            "edit-undo",
            &["LEFTCTRL", "LEFTSHIFT", "Z"],
            &["LEFTCTRL", "Z"],
        ),
        shortcuts(
            "Switch tab",
            "tab-duplicate",
            &["LEFTCTRL", "PAGEDOWN"],
            &["LEFTCTRL", "PAGEUP"],
        ),
    ]);
    presets
}
