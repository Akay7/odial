//! What the programs say to each other, exactly as in the design of `connect-windows-programs`.

#![cfg(target_os = "windows")]

use std::fmt::Debug;

use odial::config::{Menu, Window};
use odial::windows::requests::{Answer, Request};
use serde::Serialize;
use serde::de::DeserializeOwned;

fn is<T: Serialize + DeserializeOwned + PartialEq + Debug>(message: T, text: &str) {
    assert_eq!(serde_json::to_string(&message).unwrap(), text);
    assert_eq!(serde_json::from_str::<T>(text).unwrap(), message);
}

#[test]
fn requests_have_their_text() {
    let show = |text: Option<&str>, menu| Request::Show { text: text.map(Into::into), menu };
    is(Request::Open, r#"{"type":"open"}"#);
    is(show(Some("a\nb"), Menu::App(2)), r#"{"type":"show","text":"a\nb","menu":2}"#);
    is(show(None, Menu::Others), r#"{"type":"show","text":null,"menu":null}"#);
    is(Request::Active, r#"{"type":"active"}"#);
    is(Request::Recall, r#"{"type":"recall"}"#);
    is(Request::Reload, r#"{"type":"reload"}"#);
    is(Request::Stop, r#"{"type":"stop"}"#);
    is(Request::Start, r#"{"type":"start"}"#);
}

#[test]
fn answers_have_their_text() {
    let window = || Window {
        class: "game Studio.Game".into(),
        executable: r"C:\game.exe".into(),
        title: "Level 1".into(),
    };
    is(
        Answer::Current { menu: Menu::App(2), window: window() },
        r#"{"type":"current","menu":2,"window":{"class":"game Studio.Game","executable":"C:\\game.exe","title":"Level 1"}}"#,
    );
    is(
        Answer::Current { menu: Menu::Others, window: Window::default() },
        r#"{"type":"current","menu":null,"window":{"class":"","executable":"","title":""}}"#,
    );
    is(Answer::Active { active: true }, r#"{"type":"active","active":true}"#);
    is(
        Answer::Recalled { menu: Menu::App(0), window: window() },
        r#"{"type":"recalled","menu":0,"window":{"class":"game Studio.Game","executable":"C:\\game.exe","title":"Level 1"}}"#,
    );
    is(Answer::Done, r#"{"type":"done"}"#);
    is(Answer::Refused { reason: "no".into() }, r#"{"type":"refused","reason":"no"}"#);
}

#[test]
fn what_is_not_among_them_is_not_understood() {
    for text in [
        r#"{"type":"dance"}"#,
        r#"{"type":"Open"}"#,
        r#"{"type":"show","text":null}"#,
        r#"{"type":"show","text":null,"menu":-1}"#,
        r#"{"enabled":false}"#,
        "",
    ] {
        assert!(serde_json::from_str::<Request>(text).is_err(), "{text}");
    }
}
