use iced::keyboard::key::{Code, NativeCode, Physical};
use odial::config::Config;
use odial_settings::keys::{Recorder, is_kept_part, label, name};
use odial_settings::platform::words;

fn key(code: Code) -> Physical {
    Physical::Code(code)
}

#[test]
fn keys_have_the_names_of_the_configuration() {
    for (code, expected) in [
        (Code::KeyZ, "KEY_Z"),
        (Code::Digit0, "KEY_0"),
        (Code::ControlLeft, "KEY_LEFTCTRL"),
        (Code::ControlRight, "KEY_RIGHTCTRL"),
        (Code::ShiftLeft, "KEY_LEFTSHIFT"),
        (Code::AltRight, "KEY_RIGHTALT"),
        (Code::SuperLeft, "KEY_LEFTMETA"),
        (Code::Equal, "KEY_EQUAL"),
        (Code::BracketLeft, "KEY_LEFTBRACE"),
        (Code::Backquote, "KEY_GRAVE"),
        (Code::IntlBackslash, "KEY_102ND"),
        (Code::PageDown, "KEY_PAGEDOWN"),
        (Code::ArrowLeft, "KEY_LEFT"),
        (Code::NumpadAdd, "KEY_KPPLUS"),
        (Code::NumpadEnter, "KEY_KPENTER"),
        (Code::F24, "KEY_F24"),
        (Code::AudioVolumeMute, "KEY_MUTE"),
        (Code::Escape, "KEY_ESC"),
        (Code::Enter, "KEY_ENTER"),
    ] {
        assert_eq!(name(key(code)).as_deref(), Some(expected), "{code:?}");
    }
    assert_eq!(name(Physical::Unidentified(NativeCode::Unidentified)), None);
}

/// They arrive with the number of the key, which is 8 higher than the kernel's.
#[cfg(target_os = "linux")]
#[test]
fn keys_without_a_name_have_a_number() {
    let name = |number| name(Physical::Unidentified(NativeCode::Xkb(number)));
    assert_eq!(name(140 + 8).as_deref(), Some("KEY_CALC"));
    assert_eq!(name(3), None);
    assert_eq!(name(60_000), None);
}

/// They arrive with their scan code. The first byte is 0xE0 for those that keyboards got later.
#[cfg(target_os = "windows")]
#[test]
fn keys_without_a_name_have_a_scan_code() {
    let name = |code| name(Physical::Unidentified(NativeCode::Windows(code)));
    assert_eq!(name(0xe05f).as_deref(), Some("KEY_SLEEP"));
    assert_eq!(name(0xe05e), None, "the power key, which odial cannot press");
    assert_eq!(name(0xe0ff), None);
    assert_eq!(name(0), None);
}

#[test]
fn odial_accepts_every_name() {
    use Code::*;
    let codes = [
        KeyA,
        KeyQ,
        Digit9,
        Minus,
        Comma,
        Period,
        Slash,
        Semicolon,
        Quote,
        Backslash,
        Space,
        Tab,
        Backspace,
        CapsLock,
        ContextMenu,
        Delete,
        Insert,
        Home,
        End,
        PageUp,
        ArrowUp,
        ArrowDown,
        ArrowRight,
        NumLock,
        Numpad0,
        Numpad9,
        NumpadDecimal,
        NumpadDivide,
        NumpadMultiply,
        NumpadSubtract,
        PrintScreen,
        ScrollLock,
        Pause,
        F1,
        F13,
        MediaPlayPause,
        MediaTrackNext,
        BrowserBack,
        AudioVolumeUp,
        IntlRo,
        IntlYen,
        SuperRight,
        ShiftRight,
        AltLeft,
    ];
    for code in codes {
        let name = name(key(code)).unwrap_or_else(|| panic!("{code:?} has no name"));
        let text =
            format!("[[default.function]]\ntitle = \"a\"\npress = {{ keys = [\"{name}\"] }}");
        assert!(Config::parse(&text).is_ok(), "{name}");
    }
}

#[test]
fn shortcuts_are_readable() {
    let label =
        |names: &[&str]| label(&names.iter().map(|name| name.to_string()).collect::<Vec<_>>());
    assert_eq!(label(&["KEY_LEFTCTRL", "KEY_LEFTSHIFT", "KEY_Z"]), "Ctrl + Shift + Z");
    assert_eq!(
        label(&["KEY_RIGHTALT", "KEY_LEFTMETA", "KEY_PAGEDOWN"]),
        format!("Right Alt + {} + Page Down", words::META_KEY)
    );
    assert_eq!(label(&["KEY_LEFTCTRL", "KEY_EQUAL"]), "Ctrl + =");
    assert_eq!(label(&["KEY_VOLUMEUP"]), "Volume up");
    assert_eq!(label(&["KEY_CALC"]), "Calc");
    assert_eq!(label(&[]), "");
}

#[test]
fn a_shortcut_ends_when_all_keys_are_released() {
    let mut recorder = Recorder::default();
    for code in [Code::ControlLeft, Code::ShiftLeft, Code::KeyZ] {
        recorder.press(key(code));
        recorder.press(key(code)); // the key repeats
    }
    assert_eq!(recorder.keys(), ["KEY_LEFTCTRL", "KEY_LEFTSHIFT", "KEY_Z"]);
    assert_eq!(recorder.release(key(Code::KeyZ)), None);
    assert_eq!(recorder.release(key(Code::ControlLeft)), None);
    let keys = recorder.release(key(Code::ShiftLeft)).unwrap();
    assert_eq!(keys, ["KEY_LEFTCTRL", "KEY_LEFTSHIFT", "KEY_Z"]);
    assert_eq!(recorder, Recorder::default(), "ready for the next one");
}

#[test]
fn keys_from_before_the_recording_do_not_count() {
    let mut recorder = Recorder::default();
    // Enter started the recording and is released now.
    assert_eq!(recorder.release(key(Code::Enter)), None);
    recorder.press(Physical::Unidentified(NativeCode::Unidentified));
    assert_eq!(recorder.release(Physical::Unidentified(NativeCode::Unidentified)), None);
    recorder.press(key(Code::Escape));
    assert_eq!(recorder.release(key(Code::Escape)).unwrap(), ["KEY_ESC"]);
}

#[test]
fn keys_of_the_number_pad_have_readable_names() {
    let label = |name: &str| odial_settings::keys::label(&[name.to_string()]);
    for (name, expected) in [
        ("KEY_KPPLUS", "Num +"),
        ("KEY_KPMINUS", "Num -"),
        ("KEY_KPASTERISK", "Num *"),
        ("KEY_KPSLASH", "Num /"),
        ("KEY_KP7", "Num 7"),
        ("KEY_KPENTER", "Num Enter"),
    ] {
        assert_eq!(label(name), expected);
    }
}

/// A system that carries out a shortcut with the Windows key itself only shows its first keys.
#[test]
fn modifiers_with_the_windows_key_can_be_a_part_of_a_shortcut() {
    let is_kept_part = |names: &[&str]| {
        is_kept_part(&names.iter().map(|name| name.to_string()).collect::<Vec<_>>())
    };
    for part in [
        &["KEY_LEFTMETA"] as &[&str],
        &["KEY_RIGHTMETA"],
        &["KEY_LEFTMETA", "KEY_LEFTSHIFT"],
        &["KEY_LEFTCTRL", "KEY_RIGHTALT", "KEY_LEFTMETA"],
    ] {
        assert!(is_kept_part(part), "{part:?}");
    }
    for whole in [
        &[] as &[&str],
        &["KEY_LEFTCTRL", "KEY_LEFTSHIFT"],
        &["KEY_LEFTMETA", "KEY_F13"],
        &["KEY_LEFTCTRL", "KEY_C"],
    ] {
        assert!(!is_kept_part(whole), "{whole:?}");
    }
}

#[test]
fn a_recording_knows_whether_the_windows_key_is_held() {
    let mut recorder = Recorder::default();
    recorder.press(key(Code::SuperLeft));
    recorder.press(key(Code::F13));
    assert!(recorder.holds_meta());
    recorder.release(key(Code::SuperLeft));
    assert!(!recorder.holds_meta());
}

#[test]
fn every_button_in_the_list_can_open_a_wheel() {
    let mut labels = std::collections::HashSet::new();
    for (name, label) in odial_settings::keys::BUTTONS {
        let config =
            format!("[[default.function]]\ntitle = \"W\"\nwheel = {{ hold = \"{name}\" }}");
        let config =
            odial::config::Config::parse(&config).unwrap_or_else(|e| panic!("{name}: {e}"));
        let wheel = config.default.functions[0].wheel.unwrap();
        assert_eq!(wheel.holds_gamepad(), label.ends_with(" (Xbox controller)"), "{label}");
        assert!(labels.insert(label), "{label} is there twice");
    }
    assert_eq!(labels.len(), 8 + odial::config::Wheel::GAMEPAD.len());
}
