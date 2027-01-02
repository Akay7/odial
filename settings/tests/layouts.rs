use std::collections::HashSet;
use std::path::Path;

use odial::config::{self, Aim, Key};
use odial_settings::document::{Action, Document, Function, Menu, Use, Wheel};
use odial_settings::layouts;

fn layout(class: &str) -> Vec<Function> {
    layouts::for_program(&[class.into()])
}

fn titles(class: &str) -> Vec<String> {
    layout(class).into_iter().map(|function| function.title).collect()
}

/// The classes that the packages of a program give its windows, and what its dial offers.
const PROGRAMS: &[(&[&str], &[&str])] = &[
    (&["firefox", "org.mozilla.firefox"], &["Scroll", "Switch tab", "Zoom", "Volume"]),
    (
        &[
            "google-chrome",
            "google-chrome-beta",
            "chrome",
            "com.google.Chrome",
            "chromium",
            "Chromium-browser",
            "chromium_chromium",
            "org.chromium.Chromium",
            "microsoft-edge",
            "Microsoft-edge-beta",
            "com.microsoft.Edge",
            "msedge",
        ],
        &["Scroll", "Switch tab", "Zoom", "Volume"],
    ),
    (
        &["thunderbird", "thunderbird-esr", "org.mozilla.Thunderbird"],
        &["Scroll", "Messages", "Switch tab", "Zoom"],
    ),
    (
        &["libreoffice-writer", "org.libreoffice.LibreOffice.writer"],
        &["Scroll", "Zoom", "Undo and redo", "Font size"],
    ),
    (
        &["libreoffice-calc", "org.libreoffice.LibreOffice.calc"],
        &["Scroll", "Switch sheet", "Zoom", "Undo and redo"],
    ),
    (
        &["libreoffice-impress", "org.libreoffice.LibreOffice.impress"],
        &["Change slide", "Zoom", "Undo and redo"],
    ),
    (&["Shotcut", "org.shotcut.Shotcut"], &["Frame by frame", "Zoom", "Undo and redo", "Volume"]),
    (
        &["Blender", "blender-5.1", "org.blender.Blender"],
        &["Frame by frame", "Keyframes", "Zoom", "Undo and redo", "Brush size", "View"],
    ),
    (&["kdenlive", "org.kde.kdenlive"], &["Frame by frame", "Cuts", "Zoom", "Undo and redo"]),
    (&["gimp", "org.gimp.GIMP"], &["Brush size", "Zoom", "Undo and redo", "Layers"]),
    (&["krita", "org.kde.krita"], &["Brush size", "Zoom", "Rotate canvas", "Undo and redo"]),
    (&["org.inkscape.Inkscape"], &["Zoom", "Rotate", "Scale", "Stacking order", "Undo and redo"]),
    (&["FreeCAD", "org.freecad.FreeCAD"], &["Zoom", "Rotate view", "Undo and redo"]),
    (
        &["Audacity", "Audacity4", "org.audacityteam.Audacity"],
        &["Move cursor", "Zoom", "Tracks", "Undo and redo"],
    ),
    (
        &["MuseScore4", "org.musescore.MuseScore", "mscore3"],
        &["Notes", "Measures", "Pitch", "Zoom", "Undo and redo"],
    ),
    (&["vlc", "org.videolan.VLC"], &["Seek", "Player volume", "Speed"]),
    (&["mpv", "io.mpv.Mpv"], &["Seek", "Frame by frame", "Player volume", "Speed"]),
    (&["okular", "org.kde.okular"], &["Scroll", "Page up and down", "Zoom", "Switch tab"]),
    (
        &[
            "com.microsoft.VSCode",
            "com.visualstudio.code",
            "VSCodium",
            "com.vscodium.codium",
            "com.visualstudio.CodeOSS",
            "code-oss",
            "Code",
            "code_code",
        ],
        &["Scroll", "Switch tab", "Zoom", "Problems"],
    ),
];

#[test]
fn every_package_of_a_known_program_gets_its_layout() {
    for (classes, expected) in PROGRAMS {
        for class in *classes {
            assert_eq!(titles(class), *expected, "{class}");
        }
    }
}

#[test]
fn other_programs_have_no_layout() {
    for class in [
        "org.kde.kate",
        "codeblocks",
        "libreoffice-startcenter",
        // A game.
        "chromium-bsu",
        "net.sourceforge.chromium-bsu",
        // Websites that Chrome has installed as programs.
        "chrome-ejbcphenbnagpnbanlhagiidobkfiblk-Default",
        "com.google.Chrome.flextop.chrome-ejbcphenbnagpnbanlhagiidobkfiblk-Default",
        // The same of Edge, on Linux and on Windows, and the parts of other programs that it shows.
        "msedge-_ejbcphenbnagpnbanlhagiidobkfiblk-Default",
        "MSEdge._crx_ejbcphenbnagpnbanlhagiidob",
        "msedgewebview2",
        "",
    ] {
        assert_eq!(titles(class), [""; 0], "{class}");
    }
    assert_eq!(layouts::for_program(&[]), []);
}

#[test]
fn all_layouts_can_be_saved_together() {
    let mut document = Document::parse("").unwrap();
    for (classes, _) in PROGRAMS {
        let app = document.add_app(&[classes[0].into()]);
        for function in layout(classes[0]) {
            document.add_function(Menu::App(app), &function);
        }
    }
    let again = Document::parse(&document.text().unwrap()).unwrap();
    for (app, (classes, _)) in PROGRAMS.iter().enumerate() {
        assert_eq!(again.functions(Menu::App(app)), layout(classes[0]), "{}", classes[0]);
    }
}

/// Whether its icon is one that the display finds. The files in `display/icons` stand for those of
/// Breeze, so every name has one there, also if it is only used on Linux.
fn has_icon(function: &Function) -> bool {
    let icon = Path::new(function.icon.as_deref().unwrap_or_default());
    let is_known = icon.file_name().is_some_and(|name| {
        let ours = Path::new(env!("CARGO_MANIFEST_DIR")).join("../display/icons").join(name);
        ours.is_file()
    });
    let is_name = icon.components().count() == 1;
    let is_from_breeze = icon.starts_with("/usr/share/icons/breeze");
    is_known && if cfg!(target_os = "windows") { is_name } else { is_from_breeze }
}

#[test]
fn every_function_can_be_used_and_has_an_icon() {
    for (classes, _) in PROGRAMS {
        for function in layout(classes[0]) {
            let name = format!("{} in {}", function.title, classes[0]);
            assert!(has_icon(&function), "{name}: {:?}", function.icon);
            if function.used_for() != Some(Use::Wheel) {
                assert!(function.clockwise.is_some(), "{name}");
                assert!(function.counterclockwise.is_some(), "{name}");
                assert_ne!(function.clockwise, function.counterclockwise, "{name}");
            }
            assert_eq!(function.press, None, "{name}");
            // So adding an app never leads to a key twice in its menu.
            assert_eq!(function.modifier, None, "{name}");
        }
    }
}

/// A letter or digit alone would end up in the text that the user is writing.
#[test]
fn no_function_types_text() {
    for (classes, _) in PROGRAMS {
        for function in layout(classes[0]) {
            let actions = [&function.clockwise, &function.counterclockwise].into_iter().flatten();
            let shortcuts = actions.filter_map(|action| match action {
                Action::Keys(keys) => Some(keys.clone()),
                _ => None,
            });
            let held = function.wheel.iter().map(|wheel| vec![wheel.hold.clone()]);
            for keys in shortcuts.chain(held) {
                let typed = |key: &String| {
                    key.strip_prefix("KEY_").is_some_and(|name| name.chars().count() == 1)
                };
                let modifiers = HashSet::from(["KEY_LEFTCTRL", "KEY_LEFTALT"]);
                let is_shortcut = keys.iter().any(|key| modifiers.contains(key.as_str()));
                assert!(is_shortcut || !keys.iter().any(typed), "{keys:?} in {}", classes[0]);
            }
        }
    }
}

/// The same file is for both systems, and only Linux has controllers.
#[test]
fn every_radial_menu_works_on_both_systems() {
    let mut count = 0;
    for (classes, _) in PROGRAMS {
        for wheel in layout(classes[0]).into_iter().filter_map(|function| function.wheel) {
            let hold: Key = wheel.hold.parse().unwrap();
            assert!(!config::Wheel::GAMEPAD.contains(&hold), "{hold:?} in {}", classes[0]);
            let aim = wheel.aim.unwrap();
            assert!(!aim.is_stick(), "{}", classes[0]);
            #[cfg(target_os = "windows")]
            {
                let (reach, back) = (config::Wheel::REACH, false);
                let wheel = config::Wheel { hold, aim, reach, back };
                assert_eq!(odial::windows::wheel::does_nothing(&wheel), None, "{}", classes[0]);
            }
            count += 1;
        }
    }
    assert!(count > 0);
}

/// `blender_default.py`: `ACCENT_GRAVE` opens it at the cursor, and Blender shows what is chosen.
#[test]
fn blender_opens_its_view_menu() {
    let view = layout("blender").pop().unwrap();
    let hold = "KEY_GRAVE".into();
    let wheel = Wheel { hold, aim: Some(Aim::Mouse), reach: None, back: Some(true) };
    assert_eq!((view.title.as_str(), &view.wheel), ("View", &Some(wheel)));
    assert_eq!(view.show, Some(false), "the dial would cover the menu");
    assert_eq!((view.threshold, view.press), (None, None), "odial refuses these beside it");
}

#[test]
fn a_menu_for_blender_from_before_stays_until_it_is_reset() {
    let mut document = Document::parse("").unwrap();
    let app = Menu::App(document.add_app(&["blender".into()]));
    let before = layout("blender").into_iter().filter(|function| function.title != "View");
    before.for_each(|function| document.add_function(app, &function));
    let file = document.text().unwrap();

    let mut document = Document::parse(&file).unwrap();
    assert_eq!((document.functions(app).len(), document.text().unwrap()), (5, file));
    assert_ne!(document.default_functions(app), document.functions(app));
    document.reset(app);
    assert_eq!(document.functions(app), layout("blender"));
    assert_eq!(document.default_function(app, "View"), layout("blender").pop());
}

#[test]
fn what_several_programs_have_in_common_is_the_same() {
    let built_in = Document::parse("").unwrap().functions(Menu::Normal);
    for (classes, _) in PROGRAMS {
        for function in layout(classes[0]) {
            if function.title == "Scroll" || function.title == "Volume" {
                assert!(built_in.contains(&function), "{} in {}", function.title, classes[0]);
            }
        }
    }
}

/// Where a program differs from the others, or where right and left are easily mixed up.
#[test]
fn turning_right_goes_forward() {
    // In the programs that follow the system.
    let redo = if cfg!(target_os = "windows") { "Ctrl + Y" } else { "Ctrl + Shift + Z" };
    for (class, title, right, left) in [
        ("firefox", "Switch tab", "Ctrl + Page Down", "Ctrl + Page Up"),
        ("firefox", "Zoom", "Ctrl + Num +", "Ctrl + Num -"),
        ("thunderbird", "Messages", "Down", "Up"),
        ("thunderbird", "Zoom", "Ctrl + Num +", "Ctrl + Num -"),
        ("libreoffice-writer", "Zoom", "Ctrl + Shift + Page Up", "Ctrl + Shift + Page Down"),
        ("libreoffice-writer", "Undo and redo", redo, "Ctrl + Z"),
        ("libreoffice-writer", "Font size", "Ctrl + ]", "Ctrl + ["),
        ("libreoffice-calc", "Switch sheet", "Ctrl + Page Down", "Ctrl + Page Up"),
        ("libreoffice-impress", "Change slide", "Page Down", "Page Up"),
        ("shotcut", "Frame by frame", "Right", "Left"),
        ("shotcut", "Zoom", "Num +", "Num -"),
        ("blender", "Keyframes", "Down", "Up"),
        ("blender", "Brush size", "]", "["),
        ("kdenlive", "Cuts", "Alt + Right", "Alt + Left"),
        ("kdenlive", "Zoom", "Ctrl + Num +", "Ctrl + Num -"),
        ("gimp", "Undo and redo", "Ctrl + Y", "Ctrl + Z"),
        ("gimp", "Layers", "Page Up", "Page Down"),
        ("krita", "Rotate canvas", "Ctrl + ]", "Ctrl + ["),
        ("krita", "Undo and redo", "Ctrl + Shift + Z", "Ctrl + Z"),
        ("inkscape", "Rotate", "]", "["),
        ("inkscape", "Scale", ".", ","),
        ("inkscape", "Stacking order", "Page Up", "Page Down"),
        ("freecad", "Rotate view", "Shift + Right", "Shift + Left"),
        ("audacity", "Move cursor", "Right", "Left"),
        ("audacity", "Zoom", "Ctrl + 1", "Ctrl + 3"),
        ("audacity", "Tracks", "Down", "Up"),
        ("musescore", "Notes", "Right", "Left"),
        ("musescore", "Measures", "Ctrl + Right", "Ctrl + Left"),
        ("musescore", "Pitch", "Up", "Down"),
        ("vlc", "Seek", "Alt + Right", "Alt + Left"),
        ("vlc", "Player volume", "Ctrl + Up", "Ctrl + Down"),
        ("vlc", "Speed", "Num +", "Num -"),
        ("mpv", "Seek", "Right", "Left"),
        ("mpv", "Player volume", "Num *", "Num /"),
        ("mpv", "Speed", "]", "["),
        ("okular", "Page up and down", "Page Down", "Page Up"),
        ("mpv", "Frame by frame", ".", ","),
        ("vscode", "Problems", "F8", "Shift + F8"),
    ] {
        let function = layout(class).into_iter().find(|function| function.title == title);
        let function = function.unwrap_or_else(|| panic!("no {title} in {class}"));
        let label = |action| match action {
            Some(Action::Keys(keys)) => odial_settings::keys::label(&keys),
            other => panic!("{other:?}"),
        };
        assert_eq!(label(function.clockwise), right, "{title} in {class}");
        assert_eq!(label(function.counterclockwise), left, "{title} in {class}");
    }
}

/// FreeCAD turns the view by a quarter per step, and Thunderbird marks every message that it
/// shows as read.
#[test]
fn some_functions_need_a_larger_turn() {
    for (class, title) in [("freecad", "Rotate view"), ("thunderbird", "Messages")] {
        let function = layout(class).into_iter().find(|function| function.title == title);
        assert_eq!(function.unwrap().threshold, Some(90.0), "{title}");
    }
}

/// Many programs for Windows redo with Ctrl + Y, and some with nothing else. The names are those of
/// their programs there.
#[test]
#[cfg(target_os = "windows")]
fn every_program_on_windows_redoes_with_a_shortcut_that_it_has() {
    let y = ["KEY_LEFTCTRL", "KEY_Y"].map(String::from).to_vec();
    let shift_z = ["KEY_LEFTCTRL", "KEY_LEFTSHIFT", "KEY_Z"].map(String::from).to_vec();
    for (class, redo) in [
        ("TheDocumentFoundation.LibreOffice.Writer", &y),
        ("TheDocumentFoundation.LibreOffice.Calc", &y),
        ("TheDocumentFoundation.LibreOffice.Impress", &y),
        ("shotcut", &y),
        ("blender", &shift_z),
        ("kdenlive", &shift_z),
        ("gimp", &y),
        ("krita", &shift_z),
        ("inkscape", &y),
        ("FreeCAD", &y),
        ("Audacity", &y),
        ("Audacity4", &shift_z),
        ("MuseScore4", &y),
    ] {
        let function = layout(class).into_iter().find(|function| function.title == "Undo and redo");
        let function = function.unwrap_or_else(|| panic!("nothing for {class}"));
        assert_eq!(function.clockwise, Some(Action::Keys(redo.clone())), "{class}");
    }
}
