#![cfg(target_os = "linux")]

use std::os::unix::net::UnixDatagram;

use odial_display::linux::receiver::Receiver;
use odial_display::message::View;

fn latest(receiver: &Receiver) -> Option<View> {
    receiver.latest().unwrap().map(|message| message.view)
}

const OFF: &[u8] = br#"{"enabled":false}"#;
const PRESSED: &[u8] = br#"{"enabled":true,"input":"center","value":1,"title":null}"#;

#[test]
fn the_last_understandable_message_counts() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("display.sock");
    let receiver = Receiver::bind(&path).unwrap();
    let odial = UnixDatagram::unbound().unwrap();
    assert_eq!(latest(&receiver), None);
    for message in [OFF, PRESSED, b"nonsense"] {
        odial.send_to(message, &path).unwrap();
    }
    assert_eq!(latest(&receiver), Some(View::Pressed { title: None }));
    assert_eq!(latest(&receiver), None);
    odial.send_to(b"nonsense", &path).unwrap();
    assert_eq!(latest(&receiver), None);
}

#[test]
fn a_socket_left_behind_is_replaced() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("display.sock");
    drop(UnixDatagram::bind(&path).unwrap());
    let receiver = Receiver::bind(&path).unwrap();
    UnixDatagram::unbound().unwrap().send_to(OFF, &path).unwrap();
    assert_eq!(latest(&receiver), Some(View::Off));
}

#[test]
fn a_running_display_keeps_its_socket() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("display.sock");
    let first = Receiver::bind(&path).unwrap();
    assert!(Receiver::bind(&path).is_err());
    UnixDatagram::unbound().unwrap().send_to(OFF, &path).unwrap();
    assert_eq!(latest(&first), Some(View::Off));
}

#[test]
fn other_files_are_not_touched() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("display.sock");
    std::fs::write(&path, "mine").unwrap();
    assert!(Receiver::bind(&path).is_err());
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "mine");
}
