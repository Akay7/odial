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
            },
        ),
        (
            r#"{"enabled":true,"title":"Scroll","value":null,"unit":null}"#,
            View::Function { title: "Scroll".into(), value: None, unit: None },
        ),
    ] {
        assert_eq!(parse(text.as_bytes()), Some(expected), "{text}");
    }
}

#[test]
fn icons_left_out_of_a_large_menu_are_no_problem() {
    let text = br#"{"enabled":true,"titles":["A","B"],"icons":[],"selected":0}"#;
    let slices = vec![slice("A", None), slice("B", None)];
    assert_eq!(parse(text), Some(View::Menu { slices, selected: Some(0) }));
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
    let expected = View::Function { title: "a".into(), value: None, unit: None };
    assert_eq!(parse(text), Some(expected));
}

#[test]
fn nothing_is_visible_while_the_picture_is_switched_off() {
    let on = Display::default();
    let off = Display { show: false, ..on };
    let menu = View::Menu { slices: Vec::new(), selected: None };
    let function = View::Function { title: "Volume".into(), value: None, unit: None };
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
