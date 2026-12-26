//! Whether Shift, Ctrl or Alt is held on KDE Plasma. A small Wayland server of its own takes the
//! place of KWin: it only knows what this needs, and speaks the protocol byte by byte.

#![cfg(target_os = "linux")]

#[path = "shared/listener.rs"]
mod listener;

use std::io::{self, Write};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use odial::config::Modifier;
use odial::daemon::HeldKeys;
use odial::linux::modifiers::Modifiers;
use odial::modifiers::LASTING;
use tempfile::TempDir;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{UnixListener, UnixStream};
use tokio::time::{Instant, sleep, timeout};
use wayland_client::Connection;

const SHIFT: Option<Modifier> = Some(Modifier::Shift);
const CTRL: Option<Modifier> = Some(Modifier::Ctrl);

/// For everything that should happen soon.
const LIMIT: Duration = Duration::from_secs(10);
/// Long enough for what should not happen.
const MOMENT: Duration = Duration::from_millis(200);

// Numbers from the protocol
const ALT_KEY: u32 = 3;
const CTRL_KEY: u32 = 4;
const SHIFT_KEY: u32 = 5;
const META_KEY: u32 = 6;
const ALTGR_KEY: u32 = 7;
const UNLOCKED: u32 = 0;
const LATCHED: u32 = 1;
const LOCKED: u32 = 2;
const PRESSED: u32 = 3;

/// Built together with the settings window, the client uses the library of the system. A computer
/// that only builds may not have it.
fn has_library() -> bool {
    let (stream, _other) = std::os::unix::net::UnixStream::pair().unwrap();
    let has_library = Connection::from_socket(stream).is_ok();
    if !has_library {
        eprintln!("not tested, because libwayland-client is missing");
    }
    has_library
}

/// Listens where odial looks for KWin, as long as it exists.
struct Desktop {
    folder: TempDir,
    listener: Option<UnixListener>,
}

impl Desktop {
    fn new() -> Self {
        let mut desktop = Self { folder: tempfile::tempdir().unwrap(), listener: None };
        desktop.start();
        desktop
    }

    fn socket(&self) -> PathBuf {
        self.folder.path().join("wayland-7")
    }

    fn start(&mut self) {
        self.listener = Some(UnixListener::bind(self.socket()).unwrap());
    }

    fn stop(&mut self) {
        self.listener = None;
        std::fs::remove_file(self.socket()).unwrap();
    }

    async fn accept(&self) -> Client {
        let accepted = timeout(LIMIT, self.listener.as_ref().unwrap().accept()).await;
        Client { stream: accepted.expect("nobody connects").unwrap().0, keys: 0 }
    }

    async fn is_left_alone(&self) -> bool {
        timeout(MOMENT, self.listener.as_ref().unwrap().accept()).await.is_err()
    }
}

/// odial, as KWin sees it.
struct Client {
    stream: UnixStream,
    /// The number of the object that tells the keys.
    keys: u32,
}

/// A number or a text of a message.
enum Part<'t> {
    Number(u32),
    Text(&'t str),
}

impl Client {
    /// The object, the number of the request and its content.
    async fn request(&mut self) -> (u32, u32, Vec<u8>) {
        let reading = async {
            let object = self.stream.read_u32_le().await.expect("the connection has ended");
            let size_and_kind = self.stream.read_u32_le().await.unwrap();
            let mut content = vec![0; (size_and_kind >> 16) as usize - 8];
            self.stream.read_exact(&mut content).await.unwrap();
            (object, size_and_kind & 0xffff, content)
        };
        timeout(LIMIT, reading).await.expect("odial asks nothing")
    }

    async fn send(&mut self, object: u32, kind: u32, parts: &[Part<'_>]) {
        let message = message(object, kind, parts);
        self.stream.write_all(&message).await.unwrap();
    }

    /// Answers the first questions: what there is, and that this was all. With a version, the
    /// protocol for the keys is there.
    async fn greet(&mut self, version: Option<u32>) -> u32 {
        let (display, get_registry, content) = self.request().await;
        assert_eq!((display, get_registry), (1, 1));
        let registry = number(&content, 0);
        self.send(registry, 0, &[Part::Number(1), Part::Text("wl_compositor"), Part::Number(6)])
            .await;
        if let Some(version) = version {
            let name = Part::Text("org_kde_kwin_keystate");
            self.send(registry, 0, &[Part::Number(9), name, Part::Number(version)]).await;
        }
        let (display, sync, content) = self.request().await;
        assert_eq!((display, sync), (1, 0));
        let callback = number(&content, 0);
        self.send(callback, 0, &[Part::Number(0)]).await;
        self.send(1, 1, &[Part::Number(callback)]).await;
        registry
    }

    /// The same for a KWin that tells the keys. None is pressed yet.
    async fn greet_with_keys(&mut self) {
        let registry = self.greet(Some(5)).await;
        let (object, bind, content) = self.request().await;
        assert_eq!((object, bind, number(&content, 0)), (registry, 0, 9));
        // The name of the interface comes between, then its version and the number of the object.
        assert_eq!(number(&content, content.len() - 8), 5);
        self.keys = number(&content, content.len() - 4);
        let (object, fetch, _) = self.request().await;
        assert_eq!((object, fetch), (self.keys, 0));
        self.report(&[]).await;
    }

    /// The states of all keys, like KWin sends them for each change. Those that are not in the
    /// list are not pressed.
    async fn report(&mut self, states: &[(u32, u32)]) {
        // With the locks, which come first and last.
        let all = [2, ALT_KEY, SHIFT_KEY, CTRL_KEY, META_KEY, ALTGR_KEY, 0, 1];
        let state = |key| states.iter().find(|entry| entry.0 == key).map_or(UNLOCKED, |e| e.1);
        let reports: Vec<u8> = all
            .iter()
            .flat_map(|key| message(self.keys, 0, &[Part::Number(*key), Part::Number(state(*key))]))
            .collect();
        self.stream.write_all(&reports).await.unwrap();
    }

    /// Whether odial closes the connection, after everything that it has sent before.
    async fn is_left(&mut self) -> bool {
        let mut rest = Vec::new();
        timeout(LIMIT, self.stream.read_to_end(&mut rest)).await.is_ok()
    }
}

fn message(object: u32, kind: u32, parts: &[Part]) -> Vec<u8> {
    let mut content = Vec::new();
    for part in parts {
        match part {
            Part::Number(number) => content.extend(number.to_le_bytes()),
            Part::Text(text) => {
                // Its length and itself with a zero at the end, filled up to whole numbers.
                content.extend((text.len() as u32 + 1).to_le_bytes());
                content.extend(text.as_bytes());
                content.push(0);
                content.resize(content.len().next_multiple_of(4), 0);
            }
        }
    }
    let size = content.len() as u32 + 8;
    let head = [object.to_le_bytes(), (size << 16 | kind).to_le_bytes()];
    [head.concat(), content].concat()
}

fn number(content: &[u8], place: usize) -> u32 {
    u32::from_le_bytes(content[place..place + 4].try_into().unwrap())
}

/// Waits until this key counts as held.
async fn becomes(modifiers: &mut Modifiers, expected: Option<Modifier>) {
    let waiting = async {
        while modifiers.held() != expected {
            modifiers.changed().await;
        }
    };
    let what = format!("{expected:?} never comes");
    timeout(LIMIT, waiting).await.expect(&what);
}

/// Waits until odial knows whether the desktop tells keys.
async fn becomes_told(modifiers: &Modifiers, expected: bool) {
    let waiting = async {
        while modifiers.are_told() != expected {
            sleep(Duration::from_millis(5)).await;
        }
    };
    timeout(LIMIT, waiting).await.expect("it never changes");
}

/// Whether nothing changes for a moment.
async fn is_quiet(modifiers: &mut Modifiers) -> bool {
    modifiers.held();
    timeout(MOMENT, modifiers.changed()).await.is_err()
}

#[tokio::test]
async fn the_keys_that_kwin_reports_as_pressed_count() {
    if !has_library() {
        return;
    }
    let desktop = Desktop::new();
    let mut modifiers = Modifiers::at(desktop.socket());
    modifiers.need(true);
    let mut client = desktop.accept().await;
    client.greet_with_keys().await;
    assert!(is_quiet(&mut modifiers).await);
    assert_eq!(modifiers.held(), None);
    for (key, expected) in
        [(SHIFT_KEY, SHIFT), (CTRL_KEY, CTRL), (ALT_KEY, Some(Modifier::Alt)), (SHIFT_KEY, SHIFT)]
    {
        client.report(&[(key, PRESSED)]).await;
        becomes(&mut modifiers, expected).await;
        client.report(&[]).await;
        becomes(&mut modifiers, None).await;
    }
    for others in [
        vec![(SHIFT_KEY, LOCKED)],
        vec![(CTRL_KEY, LATCHED)],
        vec![(CTRL_KEY, PRESSED), (SHIFT_KEY, PRESSED)],
        vec![(META_KEY, PRESSED), (ALTGR_KEY, PRESSED), (0, LOCKED)],
    ] {
        client.report(&others).await;
        assert!(is_quiet(&mut modifiers).await, "{others:?}");
    }
}

#[tokio::test]
async fn kwin_is_only_asked_while_that_is_needed() {
    if !has_library() {
        return;
    }
    let desktop = Desktop::new();
    let mut modifiers = Modifiers::at(desktop.socket());
    assert!(desktop.is_left_alone().await);
    modifiers.need(false);
    assert!(desktop.is_left_alone().await);
    for _ in 0..2 {
        modifiers.need(true);
        let mut client = desktop.accept().await;
        client.greet_with_keys().await;
        client.report(&[(SHIFT_KEY, PRESSED)]).await;
        becomes(&mut modifiers, SHIFT).await;
        modifiers.need(true);
        assert!(desktop.is_left_alone().await, "one connection is enough");
        modifiers.need(false);
        assert!(client.is_left().await);
        becomes(&mut modifiers, None).await;
    }
    modifiers.need(true);
    let mut client = desktop.accept().await;
    client.greet_with_keys().await;
    drop(modifiers);
    assert!(client.is_left().await, "nobody can ask any more");
}

/// odial presses them for an action, and KWin does not say on which keyboard a key is.
#[tokio::test]
async fn keys_that_are_released_at_once_do_not_count() {
    if !has_library() {
        return;
    }
    let desktop = Desktop::new();
    let mut modifiers = Modifiers::at(desktop.socket());
    modifiers.need(true);
    let mut client = desktop.accept().await;
    client.greet_with_keys().await;
    client.report(&[(SHIFT_KEY, PRESSED)]).await;
    for _ in 0..5 {
        becomes(&mut modifiers, SHIFT).await;
        let mut longest = Duration::ZERO;
        for _ in 0..50 {
            let start = Instant::now();
            client.report(&[(SHIFT_KEY, PRESSED), (CTRL_KEY, PRESSED)]).await;
            sleep(Duration::from_millis(1)).await;
            client.report(&[(SHIFT_KEY, PRESSED)]).await;
            longest = longest.max(start.elapsed());
            sleep(Duration::from_millis(5)).await;
        }
        let has_changed = timeout(MOMENT, modifiers.changed()).await.is_ok();
        // A busy computer may have pressed one for longer.
        if longest < LASTING / 2 {
            assert!(!has_changed, "now it is {:?}", modifiers.held());
            return;
        }
    }
    panic!("this computer is too slow to press a key for a moment");
}

#[tokio::test]
async fn an_older_desktop_is_named_once_and_waited_for() {
    if !has_library() {
        return;
    }
    let log = Log::default();
    let _guard = log.start();
    // Before 6.3, KWin only knew the locks, and up to 6.5 it did not offer that to odial.
    for version in [Some(4), Some(1), None] {
        let mut desktop = Desktop::new();
        let mut modifiers = Modifiers::at(desktop.socket());
        modifiers.need(true);
        let mut client = desktop.accept().await;
        client.greet(version).await;
        assert!(is_quiet(&mut modifiers).await);
        assert_eq!(modifiers.held(), None);
        assert!(desktop.is_left_alone().await, "it asks only once");
        let written = log.take();
        assert_eq!(written.matches("does not tell which keys are held").count(), 1, "{written}");
        assert!(written.contains("6.6"), "{written}");

        // It ends, and a newer one takes its place.
        desktop.stop();
        drop(client);
        sleep(MOMENT).await;
        desktop.start();
        let mut client = desktop.accept().await;
        client.greet_with_keys().await;
        client.report(&[(CTRL_KEY, PRESSED)]).await;
        becomes(&mut modifiers, CTRL).await;
        assert_eq!(log.take(), "");
    }
}

#[tokio::test]
async fn the_keys_work_again_when_kwin_is_back() {
    if !has_library() {
        return;
    }
    let log = Log::default();
    let _guard = log.start();
    let mut desktop = Desktop::new();
    let mut modifiers = Modifiers::at(desktop.socket());
    modifiers.need(true);
    for _ in 0..2 {
        let mut client = desktop.accept().await;
        client.greet_with_keys().await;
        client.report(&[(SHIFT_KEY, PRESSED)]).await;
        becomes(&mut modifiers, SHIFT).await;
        desktop.stop();
        drop(client);
        becomes(&mut modifiers, None).await;
        // It tries in vain at least once.
        sleep(Duration::from_millis(700)).await;
        desktop.start();
    }
    assert_eq!(log.take(), "", "it has worked, so this is nothing to worry about");
}

/// The dial on the screen only names keys that work.
#[tokio::test]
async fn whether_kwin_tells_the_keys_is_known() {
    if !has_library() {
        return;
    }
    let mut desktop = Desktop::new();
    let mut modifiers = Modifiers::at(desktop.socket());
    assert!(!modifiers.are_told(), "nobody has asked KWin");
    modifiers.need(true);
    for version in [Some(4), Some(1), None] {
        let mut client = desktop.accept().await;
        client.greet(version).await;
        sleep(MOMENT).await;
        assert!(!modifiers.are_told(), "version {version:?}");
        desktop.stop();
        drop(client);
        sleep(MOMENT).await;
        desktop.start();
    }
    let mut client = desktop.accept().await;
    client.greet_with_keys().await;
    becomes_told(&modifiers, true).await;
    desktop.stop();
    drop(client);
    becomes_told(&modifiers, false).await;
    desktop.start();
    let mut client = desktop.accept().await;
    client.greet_with_keys().await;
    becomes_told(&modifiers, true).await;
    modifiers.need(false);
    becomes_told(&modifiers, false).await;
}

#[tokio::test]
async fn a_missing_desktop_is_named_once() {
    let log = Log::default();
    let _guard = log.start();
    let mut desktop = Desktop::new();
    desktop.stop();
    let mut modifiers = Modifiers::at(desktop.socket());
    modifiers.need(true);
    // Three tries
    sleep(Duration::from_millis(1700)).await;
    assert_eq!(modifiers.held(), None);
    assert!(!modifiers.are_told());
    let written = log.take();
    assert_eq!(written.matches("cannot ask the desktop").count(), 1, "{written}");
    let socket = desktop.socket();
    for part in ["Plasma 6.6", "Wayland", socket.to_str().unwrap()] {
        assert!(written.contains(part), "{part}: {written}");
    }
    assert_eq!(written.lines().count(), 1, "{written}");
}

/// Warnings of the tasks in this thread, which are all of a test.
#[derive(Clone, Default)]
struct Log(Arc<Mutex<Vec<u8>>>);

impl Log {
    fn start(&self) -> tracing::subscriber::DefaultGuard {
        let writer = self.clone();
        let subscriber = tracing_subscriber::fmt()
            .with_ansi(false)
            .with_max_level(tracing::Level::WARN)
            .with_writer(move || writer.clone())
            .finish();
        listener::keep_another();
        tracing::subscriber::set_default(subscriber)
    }

    fn take(&self) -> String {
        String::from_utf8(std::mem::take(&mut self.0.lock().unwrap())).unwrap()
    }
}

impl Write for Log {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0.lock().unwrap().extend(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}
