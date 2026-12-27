//! odial's view of who is at the screen, with a fake login manager.

#![cfg(target_os = "linux")]

use std::os::unix::net::UnixStream;
use std::time::Duration;

use odial::daemon::{Presence, Standing};
use odial::linux::session::{self, ActiveUser};
use zbus::connection::Builder;
use zbus::{Connection, Guid, interface};
use zbus::{ObjectPath, OwnedObjectPath};

const SEAT: &str = "/org/freedesktop/login1/seat/seat0";
const ME: u32 = 1000;
const OTHER: u32 = 1001;

/// The active session, if any.
struct Seat(Option<&'static str>);
struct Session(u32);

fn path(session: &str) -> OwnedObjectPath {
    ObjectPath::try_from(format!("/org/freedesktop/login1/session/{session}")).unwrap().into()
}

#[interface(name = "org.freedesktop.login1.Seat")]
impl Seat {
    #[zbus(property)]
    fn active_session(&self) -> (String, OwnedObjectPath) {
        match self.0 {
            Some(session) => (session.to_owned(), path(session)),
            None => (String::new(), ObjectPath::try_from("/").unwrap().into()),
        }
    }
}

#[interface(name = "org.freedesktop.login1.Session")]
impl Session {
    #[zbus(property)]
    fn user(&self) -> (u32, OwnedObjectPath) {
        (self.0, ObjectPath::try_from("/org/freedesktop/login1/user/x").unwrap().into())
    }
}

/// Sessions `a` and `b` are mine, `c` is someone else's, `gone` has just ended.
async fn start(active: Option<&'static str>) -> (Connection, ActiveUser) {
    let (a, b) = UnixStream::pair().unwrap();
    let server = Builder::unix_stream(a)
        .server(Guid::generate())
        .p2p()
        .serve_at(SEAT, Seat(active))
        .serve_at(path("a"), Session(ME))
        .serve_at(path("b"), Session(ME))
        .serve_at(path("c"), Session(OTHER))
        .build();
    let client = session::connect(Builder::unix_stream(b).p2p());
    let (server, client) = tokio::try_join!(server, client).unwrap();
    (server, ActiveUser::new(&client, ME).await.unwrap())
}

async fn is_here(user: &mut ActiveUser) -> bool {
    match within(user.check()).await.unwrap() {
        Standing::Here => true,
        Standing::Away(reason) => {
            assert_eq!(reason, "someone else is at the screen");
            false
        }
    }
}

async fn within<T>(future: impl Future<Output = T>) -> T {
    tokio::time::timeout(Duration::from_secs(10), future).await.expect("nothing happened")
}

#[tokio::test]
async fn only_the_own_user_at_the_screen_counts() {
    for (active, expected) in
        [(Some("a"), true), (Some("c"), false), (None, false), (Some("gone"), false)]
    {
        let (_server, mut user) = start(active).await;
        assert_eq!(is_here(&mut user).await, expected, "{active:?}");
    }
}

#[tokio::test]
async fn switching_users_is_announced_and_asked() {
    let (server, mut user) = start(Some("a")).await;
    for (session, expected) in
        [(Some("c"), false), (Some("b"), true), (None, false), (Some("a"), true)]
    {
        let seat = server.object_server().interface::<_, Seat>(SEAT).await.unwrap();
        let mut state = seat.get_mut().await;
        state.0 = session;
        drop(state);
        // True at once, even before it is announced.
        assert_eq!(is_here(&mut user).await, expected, "{session:?}");
        seat.get().await.active_session_changed(seat.signal_emitter()).await.unwrap();
        within(user.changed()).await.unwrap();
    }
}

#[tokio::test]
async fn losing_the_login_manager_is_an_error() {
    for checked_before in [false, true] {
        let (server, mut user) = start(Some("a")).await;
        if checked_before {
            assert!(is_here(&mut user).await);
            // Nothing is on its way any more when the connection ends.
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
        server.close().await.unwrap();
        let lost = async {
            loop {
                if let Err(error) = user.changed().await {
                    return error;
                }
            }
        };
        assert!(within(lost).await.to_string().contains("at the screen"));
        assert!(within(user.check()).await.is_err());
    }
}
