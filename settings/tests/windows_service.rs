//! What the window learns about the start of odial at sign-in on Windows.

#![cfg(target_os = "windows")]

use odial::windows::autostart::Entry;
use odial_settings::window::Start;
use odial_settings::windows::service::start;

#[test]
fn the_window_learns_who_has_switched_the_start_off() {
    let entry = |command: Option<&str>, approval: Option<u8>| Entry {
        command: command.map(Into::into),
        approval: approval.map(|state| vec![state, 0, 0, 0]),
    };
    let installed = Some(r#""C:\Program Files\odial\odial.exe" --autostart"#);
    for (entry, is_wanted, expected) in [
        (entry(installed, None), true, Some(Start::On)),
        (entry(installed, Some(2)), true, Some(Start::On)),
        (entry(installed, None), false, Some(Start::Off)),
        (entry(installed, Some(2)), false, Some(Start::Off)),
        (entry(installed, Some(3)), true, Some(Start::OffForAll)),
        // The own switch would change nothing.
        (entry(installed, Some(3)), false, Some(Start::OffForAll)),
        (entry(None, None), true, None),
        (entry(None, None), false, None),
        (entry(None, Some(3)), true, None),
    ] {
        assert_eq!(start(&entry, is_wanted), expected, "{entry:?} {is_wanted}");
    }
}
