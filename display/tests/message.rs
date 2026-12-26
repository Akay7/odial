use odial::config::Display;
use odial_display::message::{Slice, View};

fn parse(text: &[u8]) -> Option<View> {
    odial_display::message::parse(text).map(|message| message.view)
}

fn slice(title: &str, icon: Option<&str>) -> Slice {
    Slice { title: Some(title.into()), icon: icon.map(Into::into) }
}

#[test]
fn all_messages_of_odial_are_understood() {
    let menu = |selected| View::Menu {
        slices: vec![slice("Scroll", Some("/s.svg")), slice("Volume", None), Slice::default()],
        selected,
        keys: Vec::new(),
        key: None,
    };
    for (text, expected) in [
        (r#"{"enabled":false}"#, View::Off),
        (
            r#"{"enabled":true,"titles":["Scroll","Volume",null],"icons":["/s.svg",null,null],"selected":null}"#,
            menu(None),
        ),
        (
            r#"{"enabled":true,"titles":["Scroll","Volume",null],"icons":["/s.svg",null,null],"selected":1}"#,
            menu(Some(1)),
        ),
        (
            r#"{"enabled":true,"input":"center","value":1,"title":"Scroll"}"#,
            View::Pressed { title: Some("Scroll".into()) },
        ),
        (
            r#"{"enabled":true,"input":"center","value":1,"title":null}"#,
            View::Pressed { title: None },
        ),
        (
            r#"{"enabled":true,"title":"Volume","value":"40","unit":"%"}"#,
            View::Function {
                title: "Volume".into(),
                value: Some("40".into()),
                unit: Some("%".into()),
                key: None,
            },
        ),
        (
            r#"{"enabled":true,"title":"Scroll","value":null,"unit":null}"#,
            View::Function { title: "Scroll".into(), value: None, unit: None, key: None },
        ),
    ] {
        assert_eq!(parse(text.as_bytes()), Some(expected), "{text}");
    }
}

#[test]
fn icons_left_out_of_a_large_menu_are_no_problem() {
    let text = br#"{"enabled":true,"titles":["A","B"],"icons":[],"selected":0}"#;
    let slices = vec![slice("A", None), slice("B", None)];
    assert_eq!(
        parse(text),
        Some(View::Menu { slices, selected: Some(0), keys: Vec::new(), key: None })
    );
}

#[test]
fn nonsense_is_not_understood() {
    for text in [&b""[..], b"{", b"[]", b"{}", b"\xff", br#"{"enabled":true}"#] {
        assert_eq!(parse(text), None);
    }
}

/// An older odial still sends the number of touches.
#[test]
fn additional_parts_do_not_matter() {
    let text = br#"{"enabled":true,"title":"a","value":null,"unit":null,"touches":7}"#;
    let expected = View::Function { title: "a".into(), value: None, unit: None, key: None };
    assert_eq!(parse(text), Some(expected));
}

#[test]
fn nothing_is_visible_while_the_picture_is_switched_off() {
    let on = Display::default();
    let off = Display { show: false, ..on };
    let menu = View::Menu { slices: Vec::new(), selected: None, keys: Vec::new(), key: None };
    let function = View::Function { title: "Volume".into(), value: None, unit: None, key: None };
    for view in [menu, function, View::Pressed { title: None }] {
        assert!(view.is_visible(&on), "{view:?}");
        assert!(!view.is_visible(&off), "{view:?}");
    }
    assert!(!View::Off.is_visible(&on));
}

#[test]
fn a_message_can_tell_that_another_window_is_active() {
    let other_active = |part: &str| {
        let text = format!(r#"{{"enabled":true,"titles":["A"],"icons":[],"selected":0{part}}}"#);
        odial_display::message::parse(text.as_bytes()).unwrap().other_active
    };
    assert_eq!(other_active(""), None, "an older odial");
    assert_eq!(other_active(r#","other_active":true"#), Some(true));
    assert_eq!(other_active(r#","other_active":false"#), Some(false));
}

/// A menu with this selection, and a function, with this at the end of their messages.
fn with(selected: &str, part: &str) -> [Option<View>; 2] {
    [
        format!(r#"{{"enabled":true,"titles":["A"],"icons":[],"selected":{selected}{part}}}"#),
        format!(r#"{{"enabled":true,"title":"A","value":null,"unit":null{part}}}"#),
    ]
    .map(|text| parse(text.as_bytes()))
}

fn menu(selected: Option<usize>, keys: &[(&str, &str)], key: Option<&str>) -> Option<View> {
    let keys = keys.iter().map(|(key, title)| (key.to_string(), title.to_string())).collect();
    let key = key.map(Into::into);
    Some(View::Menu { slices: vec![slice("A", None)], selected, keys, key })
}

fn function(key: Option<&str>) -> Option<View> {
    let key = key.map(Into::into);
    Some(View::Function { title: "A".into(), value: None, unit: None, key })
}

#[test]
fn a_message_can_name_keys() {
    let [shown, _] = with("null", r#","keys":[["Shift","Volume"],["Ctrl","Undo"]]"#);
    assert_eq!(shown, menu(None, &[("Shift", "Volume"), ("Ctrl", "Undo")], None));
    let [selected, used] = with("0", r#","key":"Shift""#);
    assert_eq!(selected, menu(Some(0), &[], Some("Shift")));
    assert_eq!(used, function(Some("Shift")));
    assert_eq!(with("null", ""), [menu(None, &[], None), function(None)], "an older odial");
}

/// Perhaps a later odial says more. The rest of the picture is worth more than the keys.
#[test]
fn keys_that_make_no_sense_are_none() {
    for part in [
        r#","key":null,"keys":null"#,
        r#","key":7,"keys":"Shift""#,
        r#","key":"","keys":[]"#,
        r#","key":" ","keys":[[" ","Volume"],["Shift",""]]"#,
        r#","key":["Shift"],"keys":["Shift","Volume"]"#,
        r#","key":{"name":"Shift"},"keys":[["Shift"]]"#,
        r#","keys":[["Shift","Volume",1]]"#,
        r#","keys":[["Shift",null]]"#,
        r#","keys":{"Shift":"Volume"}"#,
    ] {
        assert_eq!(with("null", part), [menu(None, &[], None), function(None)], "{part}");
    }
}
