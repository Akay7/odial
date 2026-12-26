//! The ready-made functions.

use crate::document::{Action, Document, Function, Menu};

/// One of Breeze's actions. On Windows, the display brings an icon for each name that is used here.
fn action_icon(name: &str) -> Option<String> {
    let folder =
        if cfg!(target_os = "windows") { "" } else { "/usr/share/icons/breeze/actions/22/" };
    Some(format!("{folder}{name}.svg"))
}

/// Turning sends a shortcut. The names of the keys are without `KEY_`, and the icon is one of
/// Breeze's actions.
pub(crate) fn shortcuts(title: &str, icon: &str, right: &[&str], left: &[&str]) -> Function {
    let keys = |names: &[&str]| {
        Some(Action::Keys(names.iter().map(|name| format!("KEY_{name}")).collect()))
    };
    Function {
        title: title.into(),
        icon: action_icon(icon),
        threshold: Some(45.0),
        clockwise: keys(right),
        counterclockwise: keys(left),
        ..Default::default()
    }
}

/// An empty group.
pub fn group(title: &str) -> Function {
    Function {
        title: title.into(),
        icon: action_icon("view-list-icons"),
        functions: Some(Vec::new()),
        ..Default::default()
    }
}

/// In the order in which they are offered.
pub fn all() -> Vec<Function> {
    let mut presets =
        Document::parse("").expect("odial accepts an empty configuration").functions(Menu::Normal);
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
