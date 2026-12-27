//! The name, the version and the icon of the program on Windows.

#![cfg(target_os = "windows")]

#[path = "../../tests/windows/resources.rs"]
mod resources;

#[test]
fn windows_shows_a_name_a_version_and_an_icon() {
    resources::check(env!("CARGO_BIN_EXE_odial-settings"), odial_settings::NAME, "..");
}
