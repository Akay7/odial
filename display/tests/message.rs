use odial_display::message::{Hiding, Message, Slice, View};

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

#[test]
fn messages_carry_the_number_of_touches() {
    let touches = |text: &str| odial_display::message::parse(text.as_bytes()).unwrap().touches;
    assert_eq!(touches(r#"{"enabled":true,"title":"a","value":null,"unit":null,"touches":7}"#), 7);
    assert_eq!(touches(r#"{"enabled":false}"#), 0);
}

#[test]
fn after_a_click_only_a_touch_brings_the_dial_back() {
    let message = |touches| Message { view: View::Pressed { title: None }, touches };
    let off = Message { view: View::Off, touches: 0 };
    let mut hiding = Hiding::default();
    assert!(hiding.allows(&message(3)));
    hiding.hide(3);
    assert!(!hiding.allows(&message(3)), "the menu of another window");
    assert!(!hiding.allows(&message(3)));
    assert!(hiding.allows(&message(4)));
    assert!(hiding.allows(&message(4)), "from now on as usual");
    // odial counts from the start again after a restart, which it tells with `Off`.
    hiding.hide(4);
    assert!(hiding.allows(&off));
    assert!(hiding.allows(&message(4)));
}
