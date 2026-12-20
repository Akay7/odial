use iced::keyboard::key::{Code, NativeCode, Physical};
use odial::config::Config;
use odial_settings::keys::{Recorder, label, name};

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
    // Others arrive with the number of the key, which is 8 higher than the kernel's.
    let calculator = Physical::Unidentified(NativeCode::Xkb(140 + 8));
    assert_eq!(name(calculator).as_deref(), Some("KEY_CALC"));
    assert_eq!(name(Physical::Unidentified(NativeCode::Unidentified)), None);
    assert_eq!(name(Physical::Unidentified(NativeCode::Xkb(3))), None);
    assert_eq!(name(Physical::Unidentified(NativeCode::Xkb(60_000))), None);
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
        "Right Alt + Meta + Page Down"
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
