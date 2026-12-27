use std::cell::RefCell;
use std::io;
use std::rc::Rc;

use odial::light::{self, Lamp};
use tokio::sync::watch;

#[test]
fn light_reports_match_the_hardware_protocol() {
    assert_eq!(
        light::reports(true),
        [[0x0d, 0x14, 0x03, 0x60, 0xad], [0x0d, 0x14, 0x03, 0x01, 0xad]]
    );
    assert_eq!(
        light::reports(false),
        [[0x0d, 0x14, 0x03, 0x61, 0xad], [0x0d, 0x14, 0x03, 0x00, 0xad]]
    );
}

#[test]
fn the_light_is_left_alone_while_someone_else_switches_it() {
    let asked = Rc::new(RefCell::new(Vec::new()));
    let set = {
        let asked = asked.clone();
        move |on| {
            asked.borrow_mut().push(on);
            Ok(())
        }
    };
    let (others, switch) = watch::channel(None);
    let mut lamp = Lamp::new(Some(set), switch);
    lamp.switch(true);
    lamp.switch(false);
    for on in [true, false] {
        others.send_replace(Some(on));
        lamp.switch(true);
        lamp.switch(false);
    }
    assert_eq!(asked.take(), [true, false]);
    others.send_replace(None);
    lamp.switch(true);
    // Nobody is there any more who could switch it.
    drop(others);
    lamp.switch(false);
    assert_eq!(asked.take(), [true, false]);
}

#[test]
fn a_light_that_fails_is_not_tried_again() {
    let tries = Rc::new(RefCell::new(0));
    let set = {
        let tries = tries.clone();
        move |_| {
            *tries.borrow_mut() += 1;
            Err(io::Error::other("broken"))
        }
    };
    let mut lamp = Lamp::new(Some(set), watch::channel(None).1);
    lamp.switch(true);
    lamp.switch(false);
    assert_eq!(*tries.borrow(), 1);
}
