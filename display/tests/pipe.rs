//! What odial and others send to the display on Windows. Every test has a pipe of its own.

#![cfg(target_os = "windows")]

use std::io;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc;
use std::time::{Duration, Instant};

use odial::display::MAX_MESSAGE;
use odial::windows::pipe::{self, Connection, Names, Program};
use odial_display::message::View;
use odial_display::windows::receiver::{Arrived, Receiver};
use serde_json::{Value, json};
use tokio::net::windows::named_pipe::NamedPipeClient;
use tokio::time::{sleep, timeout};

const LIMIT: Duration = Duration::from_secs(10);

fn names() -> Names {
    static COUNT: AtomicU32 = AtomicU32::new(0);
    let number = COUNT.fetch_add(1, Ordering::Relaxed);
    let prefix = format!("odial-test-display-{}-{number}", std::process::id());
    Names { prefix, ..Names::own().unwrap() }
}

struct Odial(Connection<NamedPipeClient>);

impl Odial {
    async fn new(names: &Names) -> Self {
        let pipe = pipe::connect(names, Program::Display).await.unwrap();
        Self(Connection::new(pipe, 1000))
    }

    async fn send(&mut self, message: Value) {
        self.0.write(&message).await.unwrap();
    }

    async fn ask(&mut self, message: Value) {
        self.send(message).await;
        let answer = timeout(LIMIT, self.0.read()).await.expect("no answer").unwrap();
        assert_eq!(answer.as_deref(), Some(&br#"{"type":"done"}"#[..]));
    }
}

fn pressed(title: &str) -> Value {
    json!({"enabled": true, "input": "center", "value": 1, "title": title})
}

fn view(title: &str) -> Arrived {
    Arrived { view: Some(View::Pressed { title: Some(title.into()) }), ..Default::default() }
}

/// Puts together what arrives until it is as expected.
async fn becomes(receiver: &Receiver, expected: Arrived) {
    let start = Instant::now();
    let mut all = Arrived::default();
    while all != expected {
        assert!(start.elapsed() < LIMIT, "only {all:?} has arrived");
        sleep(Duration::from_millis(5)).await;
        let new = receiver.take();
        all.view = new.view.or(all.view);
        all.reload |= new.reload;
        all.stop |= new.stop;
    }
    assert_eq!(receiver.take(), Arrived::default(), "everything arrives once");
}

#[tokio::test]
async fn the_last_understandable_picture_counts() {
    let names = names();
    let receiver = Receiver::listen_on(&names).unwrap();
    assert_eq!(receiver.take(), Arrived::default());
    let mut odial = Odial::new(&names).await;
    for message in [json!({"enabled": false}), pressed("a"), json!("nonsense"), json!({})] {
        odial.send(message).await;
    }
    // Its answer comes after all of them.
    odial.ask(json!({"type": "reload"})).await;
    assert_eq!(receiver.take(), Arrived { reload: true, ..view("a") });
    assert_eq!(receiver.take(), Arrived::default());
}

#[tokio::test]
async fn requests_arrive() {
    let names = names();
    let receiver = Receiver::listen_on(&names).unwrap();
    let mut odial = Odial::new(&names).await;
    odial.ask(json!({"type": "reload"})).await;
    becomes(&receiver, Arrived { reload: true, ..Default::default() }).await;
    odial.ask(json!({"type": "stop"})).await;
    becomes(&receiver, Arrived { stop: true, ..Default::default() }).await;
}

/// Also if it has crashed.
#[tokio::test]
async fn the_dial_leaves_the_screen_with_odial() {
    let names = names();
    let receiver = Receiver::listen_on(&names).unwrap();
    let off = || Arrived { view: Some(View::Off), ..Default::default() };
    let mut first = Odial::new(&names).await;
    first.send(pressed("first")).await;
    becomes(&receiver, view("first")).await;
    // Such as `odial --reload`.
    Odial::new(&names).await.ask(json!({"type": "reload"})).await;
    sleep(Duration::from_millis(100)).await;
    becomes(&receiver, Arrived { reload: true, ..Default::default() }).await;
    let mut second = Odial::new(&names).await;
    second.send(pressed("second")).await;
    becomes(&receiver, view("second")).await;
    drop(first);
    sleep(Duration::from_millis(100)).await;
    assert_eq!(receiver.take(), Arrived::default(), "the picture is from the second one");
    drop(second);
    becomes(&receiver, off()).await;
}

#[tokio::test]
async fn whoever_waits_is_woken() {
    let names = names();
    let receiver = Receiver::listen_on(&names).unwrap();
    let mut odial = Odial::new(&names).await;
    odial.ask(json!({"type": "reload"})).await;
    let (wake, woken) = mpsc::channel();
    receiver.wake_with(move || wake.send(()).unwrap());
    woken.try_recv().expect("something has arrived already");
    assert!(receiver.take().reload);
    // odial gets its answer first, so the receiver may only now wake whoever waits for this.
    sleep(Duration::from_millis(100)).await;
    while woken.try_recv().is_ok() {}
    assert_eq!(receiver.take(), Arrived::default());
    odial.send(pressed("a")).await;
    // The receiver has a thread of its own.
    woken.recv_timeout(LIMIT).unwrap();
    assert_eq!(receiver.take(), view("a"));
    odial.send(json!("nonsense")).await;
    assert!(woken.recv_timeout(Duration::from_millis(100)).is_err());
    drop(odial);
    // Tokio needs this thread to close the connection.
    let waiting = async {
        while woken.try_recv().is_err() {
            sleep(Duration::from_millis(5)).await;
        }
    };
    timeout(LIMIT, waiting).await.expect("the end of the connection");
}

#[tokio::test]
async fn a_picture_has_a_greatest_length() {
    let names = names();
    let receiver = Receiver::listen_on(&names).unwrap();
    let empty = pressed("").to_string().len();
    let mut odial = Odial::new(&names).await;
    let fits = "x".repeat(MAX_MESSAGE - empty);
    odial.send(pressed(&fits)).await;
    becomes(&receiver, view(&fits)).await;
    odial.send(pressed(&(fits + "x"))).await;
    let end = timeout(LIMIT, odial.0.read()).await.expect("it is still connected");
    assert!(!matches!(end, Ok(Some(_))), "{end:?}");
}

#[tokio::test]
async fn there_is_only_one_display_until_it_ends() {
    let names = names();
    let first = Receiver::listen_on(&names).unwrap();
    let error = Receiver::listen_on(&names).err().expect("two of them");
    assert_eq!(error.kind(), io::ErrorKind::AddrInUse);
    // Still connected afterwards.
    let mut odial = Odial::new(&names).await;
    odial.ask(json!({"type": "reload"})).await;
    drop(first);
    let second = Receiver::listen_on(&names).expect("the name is free at once");
    Odial::new(&names).await.ask(json!({"type": "stop"})).await;
    assert!(second.take().stop);
}
