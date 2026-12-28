//! Media keys while Shift, Ctrl or Alt is held. A part of Plasma that is only pretended says which
//! actions belong to a key, and notes the ones that it carries out.

#![cfg(target_os = "linux")]

use std::collections::HashMap;
use std::os::unix::net::UnixStream;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use odial::config::{Key, Modifier};
use odial::linux::shortcuts::{PATIENCE, Shortcuts};
use tokio::sync::{Semaphore, watch};
use tokio::time::{sleep, timeout};
use zbus::connection::Builder;
use zbus::{Connection, Guid, OwnedObjectPath, interface};

/// For everything that should happen soon.
const LIMIT: Duration = Duration::from_secs(10);
/// Long enough for what should not happen.
const MOMENT: Duration = Duration::from_millis(200);
/// As in `kde::connect`, but shorter.
const CALL_TIMEOUT: Duration = Duration::from_secs(1);

// Numbers from qnamespace.h
const VOLUME_UP: i32 = 0x0100_0072;
const VOLUME_DOWN: i32 = 0x0100_0070;
const NEXT: i32 = 0x0100_0083;
const WITH_SHIFT: i32 = 0x0200_0000;
const WITH_CTRL: i32 = 0x0400_0000;
const WITH_ALT: i32 = 0x0800_0000;

/// A program that has shortcuts, but does not run.
const CLOSED: &str = "closed";

/// Each with its unique and its friendly name, then the keys now and by default.
type Info = (String, String, String, String, String, String, Vec<i32>, Vec<i32>);

#[derive(Default)]
struct Plasma {
    /// The components and the actions, also of programs that are not running.
    shortcuts: HashMap<i32, Vec<(&'static str, &'static str)>>,
    asked: Vec<i32>,
    refuses_questions: bool,
    refuses_actions: bool,
    /// What was carried out or pressed, in this order.
    done: Vec<String>,
}

type Shared = Arc<Mutex<Plasma>>;

struct Shortcut {
    plasma: Shared,
    /// Closed as long as Plasma hangs.
    answers: Arc<Semaphore>,
}

#[interface(name = "org.kde.KGlobalAccel")]
impl Shortcut {
    #[zbus(name = "getGlobalShortcutsByKey")]
    async fn by_key(&self, key: i32) -> zbus::fdo::Result<Vec<Info>> {
        let _permit = self.answers.acquire().await.unwrap();
        let mut plasma = self.plasma.lock().unwrap();
        plasma.asked.push(key);
        if plasma.refuses_questions {
            return Err(zbus::fdo::Error::Failed("starting".into()));
        }
        let found = plasma.shortcuts.get(&key).into_iter().flatten().map(|(component, action)| {
            let texts = [action, "Friendly", component, "Friendly", "default", "Default Context"];
            let [action, name, component, title, context, about] = texts.map(String::from);
            (action, name, component, title, context, about, vec![key], vec![])
        });
        Ok(found.collect())
    }

    #[zbus(name = "getComponent")]
    fn component(&self, name: &str) -> OwnedObjectPath {
        format!("/component/{name}").try_into().unwrap()
    }
}

struct Component(&'static str, Shared);

#[interface(name = "org.kde.kglobalaccel.Component")]
impl Component {
    #[zbus(name = "isActive")]
    fn is_active(&self) -> bool {
        self.0 != CLOSED
    }

    #[zbus(name = "invokeShortcut")]
    fn invoke(&self, action: &str, context: &str) -> zbus::fdo::Result<()> {
        let mut plasma = self.1.lock().unwrap();
        plasma.done.push(format!("{}/{action} in {context}", self.0));
        if plasma.refuses_actions {
            return Err(zbus::fdo::Error::Failed("too late".into()));
        }
        Ok(())
    }
}

struct Rig {
    plasma: Shared,
    answers: Arc<Semaphore>,
    held: watch::Sender<Option<Modifier>>,
    shortcuts: Shortcuts,
    _server: Connection,
}

impl Rig {
    /// With the usual shortcuts for the volume.
    async fn new() -> Self {
        let plasma = Shared::default();
        plasma.lock().unwrap().shortcuts = HashMap::from([
            (VOLUME_UP, vec![("kmix", "increase_volume")]),
            (VOLUME_DOWN, vec![("kmix", "decrease_volume")]),
            (VOLUME_UP | WITH_SHIFT, vec![("kmix", "increase_volume_small")]),
        ]);
        let answers = Arc::new(Semaphore::new(1));
        let (ours, theirs) = UnixStream::pair().unwrap();
        let shortcut = Shortcut { plasma: plasma.clone(), answers: answers.clone() };
        let server = Builder::unix_stream(theirs)
            .server(Guid::generate())
            .p2p()
            .serve_at("/kglobalaccel", shortcut)
            .serve_at("/component/kmix", Component("kmix", plasma.clone()))
            .serve_at("/component/kwin", Component("kwin", plasma.clone()))
            .serve_at("/component/closed", Component(CLOSED, plasma.clone()));
        let client = Builder::unix_stream(ours).p2p().method_timeout(CALL_TIMEOUT);
        let (server, client) = tokio::try_join!(server.build(), client.build()).unwrap();
        let (held, receiver) = watch::channel(None);
        let shortcuts = Shortcuts::new(&client, receiver, {
            let plasma = plasma.clone();
            move |key: Key| plasma.lock().unwrap().done.push(format!("pressed {}", key.name()))
        });
        Self { plasma, answers, held, shortcuts, _server: server }
    }

    fn hold(&self, key: Modifier) {
        self.held.send_replace(Some(key));
    }

    /// Whether Plasma, or the task that asks it, takes care of the key.
    fn turn(&self, key: Key) -> bool {
        self.shortcuts.take(&[key])
    }

    /// Waits until this many things have happened, and a little longer for one too many.
    async fn done(&self, count: usize) -> Vec<String> {
        let enough = async {
            while self.plasma.lock().unwrap().done.len() < count {
                sleep(Duration::from_millis(5)).await;
            }
        };
        let _ = timeout(LIMIT, enough).await;
        sleep(MOMENT).await;
        self.plasma.lock().unwrap().done.clone()
    }
}

#[tokio::test]
async fn the_volume_changes_with_each_held_key() {
    for (key, with, action) in [
        (Modifier::Ctrl, WITH_CTRL, "increase_volume"),
        (Modifier::Alt, WITH_ALT, "increase_volume"),
        (Modifier::Shift, WITH_SHIFT, "increase_volume_small"),
    ] {
        let rig = Rig::new().await;
        rig.hold(key);
        assert!(rig.turn(Key::KEY_VOLUMEUP));
        assert_eq!(rig.done(1).await, [format!("kmix/{action} in default")]);
        assert_eq!(rig.plasma.lock().unwrap().asked[0], VOLUME_UP | with);
    }
}

#[tokio::test]
async fn an_own_shortcut_with_the_held_key_comes_first() {
    let rig = Rig::new().await;
    let own = vec![("kwin", "Overview")];
    rig.plasma.lock().unwrap().shortcuts.insert(VOLUME_UP | WITH_CTRL, own);
    rig.hold(Modifier::Ctrl);
    assert!(rig.turn(Key::KEY_VOLUMEUP));
    assert_eq!(rig.done(1).await, ["kwin/Overview in default"]);
}

#[tokio::test]
async fn fast_steps_keep_their_order() {
    let rig = Rig::new().await;
    rig.hold(Modifier::Ctrl);
    let keys = [Key::KEY_VOLUMEUP, Key::KEY_VOLUMEUP, Key::KEY_VOLUMEDOWN, Key::KEY_NEXTSONG];
    assert!(keys.iter().all(|key| rig.turn(*key)));
    let (up, down) = ("kmix/increase_volume in default", "kmix/decrease_volume in default");
    assert_eq!(rig.done(4).await, [up, up, down, "pressed KEY_NEXTSONG"]);
}

#[tokio::test]
async fn without_a_held_key_nobody_is_asked() {
    let rig = Rig::new().await;
    assert!(!rig.turn(Key::KEY_VOLUMEUP));
    rig.hold(Modifier::Ctrl);
    rig.held.send_replace(None);
    assert!(!rig.turn(Key::KEY_VOLUMEUP));
    assert_eq!(rig.done(0).await, [""; 0]);
    assert_eq!(rig.plasma.lock().unwrap().asked, [0; 0]);
}

#[tokio::test]
async fn other_keys_and_whole_shortcuts_stay_with_the_application() {
    let rig = Rig::new().await;
    rig.hold(Modifier::Ctrl);
    assert!(!rig.turn(Key::KEY_Z));
    assert!(!rig.shortcuts.take(&[Key::KEY_LEFTCTRL, Key::KEY_VOLUMEUP]));
    assert!(!rig.shortcuts.take(&[]));
    assert_eq!(rig.done(0).await, [""; 0]);
    assert_eq!(rig.plasma.lock().unwrap().asked, [0; 0]);
}

#[tokio::test]
async fn a_key_is_pressed_if_plasma_does_not_say_what_it_does() {
    let rig = Rig::new().await;
    rig.plasma.lock().unwrap().refuses_questions = true;
    rig.hold(Modifier::Ctrl);
    assert!(rig.turn(Key::KEY_VOLUMEUP));
    assert_eq!(rig.done(1).await, ["pressed KEY_VOLUMEUP"]);
}

/// It may have happened nevertheless.
#[tokio::test]
async fn a_failed_action_is_not_repeated_with_the_key() {
    let rig = Rig::new().await;
    rig.plasma.lock().unwrap().refuses_actions = true;
    rig.hold(Modifier::Ctrl);
    assert!(rig.turn(Key::KEY_VOLUMEUP));
    assert_eq!(rig.done(1).await, ["kmix/increase_volume in default"]);
}

/// Plasma would only call a program that is not there.
#[tokio::test]
async fn a_program_that_does_not_run_has_no_shortcuts() {
    let rig = Rig::new().await;
    let closed = (CLOSED, "Louder");
    {
        let mut plasma = rig.plasma.lock().unwrap();
        plasma.shortcuts.insert(VOLUME_UP | WITH_CTRL, vec![closed]);
        plasma.shortcuts.insert(VOLUME_DOWN | WITH_CTRL, vec![closed, ("kwin", "Overview")]);
        plasma.shortcuts.insert(NEXT, vec![closed]);
    }
    rig.hold(Modifier::Ctrl);
    for key in [Key::KEY_VOLUMEUP, Key::KEY_VOLUMEDOWN, Key::KEY_NEXTSONG] {
        assert!(rig.turn(key));
    }
    let done =
        ["kmix/increase_volume in default", "kwin/Overview in default", "pressed KEY_NEXTSONG"];
    assert_eq!(rig.done(3).await, done);
}

/// Someone else may be at the screen by then.
#[tokio::test]
async fn steps_that_waited_too_long_are_left_out() {
    let rig = Rig::new().await;
    let hanging = rig.answers.acquire().await.unwrap();
    rig.hold(Modifier::Ctrl);
    for _ in 0..100 {
        assert!(rig.turn(Key::KEY_VOLUMEUP));
    }
    // Neither carried out nor pressed, also not after the time limit of the connection.
    sleep(CALL_TIMEOUT + PATIENCE).await;
    assert_eq!(rig.done(0).await, [""; 0]);
    drop(hanging);
    assert_eq!(rig.done(0).await, [""; 0]);
    // It works again at once.
    assert!(rig.turn(Key::KEY_VOLUMEUP));
    assert_eq!(rig.done(1).await, ["kmix/increase_volume in default"]);
}

/// The numbers are written down twice on purpose.
#[tokio::test]
async fn all_media_keys_are_known() {
    let rig = Rig::new().await;
    rig.hold(Modifier::Ctrl);
    let keys = [
        (Key::KEY_MUTE, 0x71),
        (Key::KEY_VOLUMEDOWN, 0x70),
        (Key::KEY_VOLUMEUP, 0x72),
        (Key::KEY_MICMUTE, 0x113),
        (Key::KEY_PLAYPAUSE, 0x80),
        (Key::KEY_PLAYCD, 0x80),
        (Key::KEY_PLAY, 0x80),
        (Key::KEY_STOPCD, 0x81),
        (Key::KEY_PREVIOUSSONG, 0x82),
        (Key::KEY_NEXTSONG, 0x83),
        (Key::KEY_PAUSECD, 0x85),
        (Key::KEY_REWIND, 0xc5),
        (Key::KEY_FASTFORWARD, 0x102),
        (Key::KEY_BRIGHTNESSUP, 0xb2),
        (Key::KEY_BRIGHTNESSDOWN, 0xb3),
        (Key::KEY_KBDILLUMTOGGLE, 0xb4),
        (Key::KEY_KBDILLUMUP, 0xb5),
        (Key::KEY_KBDILLUMDOWN, 0xb6),
    ];
    for (count, (key, number)) in keys.into_iter().enumerate() {
        assert!(rig.turn(key), "{key:?}");
        let answered = async {
            while rig.plasma.lock().unwrap().done.len() <= count {
                sleep(Duration::from_millis(5)).await;
            }
        };
        timeout(LIMIT, answered).await.unwrap();
        let first = std::mem::take(&mut rig.plasma.lock().unwrap().asked)[0];
        assert_eq!(first, 0x0100_0000 | number | WITH_CTRL, "{key:?}");
    }
}
