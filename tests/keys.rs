use odial::config::{Config, Key};
use odial::output::keys_used;

#[test]
fn keys_have_the_names_and_numbers_of_the_configuration() {
    for (name, code) in [("KEY_ESC", 1), ("KEY_VOLUMEUP", 115), ("BTN_LEFT", 272)] {
        let key: Key = name.parse().unwrap();
        assert_eq!((key.name(), key.code()), (name, code));
        assert_eq!(Key::from_code(code), Some(key));
        assert_eq!(format!("{key:?}"), name, "as in the log");
    }
    assert_eq!(Key::KEY_ESC.name(), "KEY_ESC");
    for unknown in ["", "ESC", "key_esc", "KEY_FOOBAR"] {
        assert!(unknown.parse::<Key>().is_err(), "{unknown}");
    }
    assert_eq!(Key::from_code(60_000), None);
}

#[test]
fn a_second_name_is_the_same_key() {
    for (second, first) in
        [("KEY_ROTATE_DISPLAY", "KEY_DIRECTION"), ("KEY_FULL_SCREEN", "KEY_ZOOM")]
    {
        assert_eq!(second.parse(), Ok(first.parse::<Key>().unwrap()));
        assert_eq!(second.parse::<Key>().unwrap().name(), first);
    }
}

/// So that `linux::output` sends what the configuration names.
#[cfg(target_os = "linux")]
#[test]
fn the_table_is_the_one_of_the_kernel() {
    use evdev::KeyCode;

    for code in 0..=u16::MAX {
        let theirs = format!("{:?}", KeyCode(code));
        match Key::from_code(code) {
            Some(key) => {
                assert_eq!((key.name(), key.code()), (theirs.as_str(), code));
                assert_eq!(theirs.parse(), Ok(key));
            }
            None => assert!(theirs.starts_with("unknown key"), "{theirs} is missing"),
        }
    }
    for name in ["KEY_ROTATE_DISPLAY", "KEY_FULL_SCREEN"] {
        assert_eq!(name.parse::<Key>().unwrap().code(), name.parse::<KeyCode>().unwrap().0);
    }
}

#[test]
fn keys_of_every_profile_and_action_are_offered() {
    let config = Config::parse(
        r#"
        [[default.function]]
        title = "A"
        clockwise = { keys = ["KEY_A"] }
        counterclockwise = { keys = ["KEY_B", "KEY_A"] }
        [[app]]
        match = ["x"]
        [[app.function]]
        title = "C"
        press = { keys = ["KEY_C"] }
        [[app.function]]
        title = "Group"
        [[app.function.function]]
        title = "D"
        clockwise = { keys = ["KEY_D"] }
        "#,
    )
    .unwrap();
    let mut keys = keys_used(&config);
    keys.sort_by_key(|key| key.code());
    keys.dedup();
    let mut expected = [Key::KEY_A, Key::KEY_B, Key::KEY_C, Key::KEY_D];
    expected.sort_by_key(|key| key.code());
    assert_eq!(keys, expected);
}
