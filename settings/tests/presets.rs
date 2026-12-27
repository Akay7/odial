use std::path::Path;

use odial_settings::document::{Action, Document, Menu};
use odial_settings::presets;

#[test]
fn the_promised_functions_are_offered() {
    let presets = presets::all();
    let titles: Vec<_> = presets.iter().map(|function| function.title.as_str()).collect();
    assert_eq!(titles, ["Scroll", "Volume", "Brightness", "Zoom", "Undo and redo", "Switch tab"]);
    // The first three are those of the normal menu, with their values and icons.
    let built_in = Document::parse("").unwrap().functions(Menu::Normal);
    assert_eq!(presets[..3], built_in);
}

#[test]
fn turning_right_goes_forward() {
    let keys =
        |names: &[&str]| Some(Action::Keys(names.iter().map(|name| name.to_string()).collect()));
    let [zoom, undo, tab] = &presets::all()[3..] else { panic!() };
    assert_eq!(zoom.clockwise, keys(&["KEY_LEFTCTRL", "KEY_EQUAL"]));
    assert_eq!(zoom.counterclockwise, keys(&["KEY_LEFTCTRL", "KEY_MINUS"]));
    #[cfg(target_os = "linux")]
    assert_eq!(undo.clockwise, keys(&["KEY_LEFTCTRL", "KEY_LEFTSHIFT", "KEY_Z"]));
    #[cfg(target_os = "windows")]
    assert_eq!(undo.clockwise, keys(&["KEY_LEFTCTRL", "KEY_Y"]));
    assert_eq!(undo.counterclockwise, keys(&["KEY_LEFTCTRL", "KEY_Z"]));
    assert_eq!(tab.clockwise, keys(&["KEY_LEFTCTRL", "KEY_PAGEDOWN"]));
    assert_eq!(tab.counterclockwise, keys(&["KEY_LEFTCTRL", "KEY_PAGEUP"]));
}

#[test]
fn all_of_them_fit_into_one_menu() {
    let mut document = Document::parse("").unwrap();
    let app = document.add_app(&["firefox".into()]);
    for function in presets::all() {
        assert!(function.icon.is_some(), "{}", function.title);
        document.add_function(Menu::App(app), &function);
    }
    let again = Document::parse(&document.text().unwrap()).unwrap();
    assert_eq!(again.functions(Menu::App(app)), presets::all());
}

/// Those of the ready-made menus are checked in `layouts.rs`.
#[test]
fn every_function_has_an_icon_that_the_display_finds() {
    let icons = Path::new(env!("CARGO_MANIFEST_DIR")).join("../display/icons");
    for function in presets::all().into_iter().chain([presets::group("Programs")]) {
        let icon = function.icon.unwrap_or_else(|| panic!("{} has none", function.title));
        let path = Path::new(&icon);
        assert!(icons.join(path.file_name().unwrap()).is_file(), "{icon}");
        if cfg!(target_os = "windows") {
            assert_eq!(path.components().count(), 1, "{icon}");
        } else {
            assert!(path.starts_with("/usr/share/icons/breeze"), "{icon}");
        }
    }
}

/// So adding one never leads to a key twice in a menu, which odial would refuse.
#[test]
fn no_function_has_a_key() {
    assert!(presets::all().iter().all(|function| function.modifier.is_none()));
}
