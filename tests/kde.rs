#![cfg(target_os = "linux")]

use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use odial::config::{Active, Config, Menu, Window};
use odial::linux::kde::{self, Place, PointerHold};
use odial::linux::link;
use odial::preview::{Current, Draft, Preview};
use odial::setup::Setup;
use tempfile::TempDir;
use tokio::sync::watch;
use zbus::connection::Builder;
use zbus::{Connection, Guid, Message, interface};

const EVENT: &str = "/dev/input/event13";

/// What the fake KWin saw and how it behaves.
#[derive(Default)]
struct Kwin {
    enabled: bool,
    failures: usize,
    /// The next switch-off is carried out, but answered with an error.
    lose_answer: bool,
    refuse_script: bool,
    load_failures: usize,
    script: String,
    log: Vec<String>,
    /// The device is not there yet for so many calls.
    missing: usize,
    /// Nor does unloading a script work.
    unload_failures: usize,
}

type Shared = Arc<Mutex<Kwin>>;

struct Device(Shared);
struct Scripting(Shared);

#[interface(name = "org.kde.KWin.InputDevice")]
impl Device {
    #[zbus(property, name = "enabled")]
    fn enabled(&self) -> bool {
        self.0.lock().unwrap().enabled
    }

    #[zbus(property, name = "enabled")]
    fn set_enabled(&mut self, enabled: bool) -> zbus::fdo::Result<()> {
        let mut kwin = self.0.lock().unwrap();
        if kwin.failures > 0 {
            kwin.failures -= 1;
            return Err(zbus::fdo::Error::Failed("busy".into()));
        }
        kwin.enabled = enabled;
        kwin.log.push(format!("enabled={enabled}"));
        if std::mem::take(&mut kwin.lose_answer) {
            return Err(zbus::fdo::Error::Failed("late".into()));
        }
        Ok(())
    }
}

/// The virtual device of odial.
struct Mouse(Shared);

#[interface(name = "org.kde.KWin.InputDevice")]
impl Mouse {
    #[zbus(property, name = "pointerAccelerationProfileFlat")]
    fn is_flat(&self) -> bool {
        false
    }

    #[zbus(property, name = "pointerAccelerationProfileFlat")]
    fn set_is_flat(&mut self, flat: bool) -> zbus::fdo::Result<()> {
        let mut kwin = self.0.lock().unwrap();
        if kwin.missing > 0 {
            kwin.missing -= 1;
            return Err(zbus::fdo::Error::UnknownObject("no device".into()));
        }
        kwin.log.push(format!("flat={flat}"));
        Ok(())
    }
}

#[interface(name = "org.kde.kwin.Scripting")]
impl Scripting {
    #[zbus(name = "loadScript")]
    fn load_script(&self, path: &str, name: &str) -> zbus::fdo::Result<i32> {
        let mut kwin = self.0.lock().unwrap();
        if kwin.load_failures > 0 {
            kwin.load_failures -= 1;
            return Err(zbus::fdo::Error::Failed("starting".into()));
        }
        kwin.script = std::fs::read_to_string(path).unwrap();
        kwin.log.push(format!("load {name}"));
        Ok(if kwin.refuse_script { -1 } else { 7 })
    }

    #[zbus(name = "start")]
    fn start(&self) {
        self.0.lock().unwrap().log.push("start".into());
    }

    #[zbus(name = "unloadScript")]
    fn unload_script(&self, name: &str) -> zbus::fdo::Result<bool> {
        let mut kwin = self.0.lock().unwrap();
        kwin.log.push(format!("unload {name}"));
        if kwin.unload_failures > 0 {
            kwin.unload_failures -= 1;
            return Err(zbus::fdo::Error::Failed("busy".into()));
        }
        Ok(false)
    }
}

/// With a menu for Kate.
fn setups() -> watch::Receiver<Arc<Setup>> {
    let config = "[[app]]\nmatch = [\"kate\"]\n[[app.function]]\ntitle = \"Undo\"\nclockwise = { scroll = 1 }\n";
    let setup = Setup::new(Config::parse(config).unwrap(), (0x2808, 0x0357), true);
    watch::channel(Arc::new(setup.unwrap())).1
}

struct Rig {
    kwin: Shared,
    odial: Connection,
    server: Connection,
    windows: watch::Receiver<Active>,
    places: watch::Receiver<Option<Place>>,
    previews: watch::Receiver<Option<Preview>>,
    dir: TempDir,
}

impl Rig {
    async fn new() -> Self {
        let kwin = Shared::default();
        kwin.lock().unwrap().enabled = true;
        let (a, b) = UnixStream::pair().unwrap();
        let guid = Guid::generate();
        let server = Builder::unix_stream(a)
            .server(guid)
            .p2p()
            .serve_at("/org/kde/KWin/InputDevice/event13", Device(kwin.clone()))
            .serve_at("/org/kde/KWin/InputDevice/event20", Mouse(kwin.clone()))
            .serve_at("/Scripting", Scripting(kwin.clone()))
            .build();
        let client = kde::connect(Builder::unix_stream(b).p2p(), setups());
        let (server, (odial, reports)) = tokio::try_join!(server, client).unwrap();
        let kde::Reports { windows, places, previews } = reports;
        Self { kwin, odial, server, windows, places, previews, dir: tempfile::tempdir().unwrap() }
    }

    fn marker(&self) -> PathBuf {
        self.dir.path().join("state/pointer-held")
    }

    async fn hold(&self) -> PointerHold {
        PointerHold::new(&self.odial, Path::new(EVENT), self.marker()).await.unwrap()
    }

    fn enabled(&self) -> bool {
        self.kwin.lock().unwrap().enabled
    }

    fn log(&self) -> Vec<String> {
        self.kwin.lock().unwrap().log.clone()
    }

    async fn report(&self, caption: &str, pid: &str, class: &str) {
        self.call("Update", &(caption, pid, class)).await;
    }

    async fn call(
        &self,
        method: &str,
        message: &(impl serde::Serialize + zbus::zvariant::DynamicType),
    ) {
        let call = self.server.call_method(
            None::<&str>,
            "/org/odial/ActiveWindow",
            Some("org.odial.ActiveWindow"),
            method,
            message,
        );
        tokio::time::timeout(Duration::from_secs(5), call).await.expect("no answer").unwrap();
    }
}

async fn eventually(what: &str, mut check: impl FnMut() -> bool) {
    for _ in 0..500 {
        if check() {
            return;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    panic!("never happened: {what}");
}

// Active window

#[tokio::test]
async fn the_reported_window_is_available() {
    let rig = Rig::new().await;
    rig.report("notes.txt", &std::process::id().to_string(), "org.kde.kate").await;
    let window = rig.windows.borrow().window.clone();
    let executable = std::env::current_exe().unwrap().display().to_string();
    let expected = Window { class: "org.kde.kate".into(), executable, title: "notes.txt".into() };
    assert_eq!(window, expected);
}

#[tokio::test]
async fn a_program_that_was_replaced_keeps_its_path() {
    let rig = Rig::new().await;
    let path = rig.dir.path().join("game");
    std::fs::copy("/usr/bin/sleep", &path).unwrap();
    let mut game = std::process::Command::new(&path).arg("30").spawn().unwrap();
    std::fs::remove_file(&path).unwrap();
    rig.report("", &game.id().to_string(), "").await;
    let executable = rig.windows.borrow().window.executable.clone();
    game.kill().unwrap();
    game.wait().unwrap();
    assert_eq!(PathBuf::from(executable), path);
}

#[tokio::test]
async fn missing_window_details_are_empty() {
    let rig = Rig::new().await;
    for pid in ["0", "-1", "4294967295", "", "../self"] {
        rig.report("t", pid, "c").await;
        let expected = Window { class: "c".into(), title: "t".into(), ..Default::default() };
        assert_eq!(rig.windows.borrow().window, expected, "pid {pid:?}");
    }
    rig.report("", "0", "").await;
    assert_eq!(rig.windows.borrow().window, Window::default());
}

#[tokio::test]
async fn the_script_replaces_an_old_one_and_is_cleaned_up() {
    let rig = Rig::new().await;
    let path = rig.dir.path().join("script.js");
    kde::load_script(&rig.odial, &path).await.unwrap();
    let name = "odial-active-window";
    assert_eq!(rig.log(), [format!("unload {name}"), format!("load {name}"), "start".into()]);

    kde::unload_script(&rig.odial, &path).await.unwrap();
    assert_eq!(rig.log().last(), Some(&format!("unload {name}")));
    assert!(!path.exists());
}

#[tokio::test]
async fn a_refused_script_is_an_error() {
    let rig = Rig::new().await;
    rig.kwin.lock().unwrap().refuse_script = true;
    assert!(kde::load_script(&rig.odial, &rig.dir.path().join("script.js")).await.is_err());
}

#[tokio::test]
async fn the_settings_window_does_not_count_as_the_active_one() {
    let rig = Rig::new().await;
    rig.report("odial settings", "0", kde::SETTINGS_WINDOW).await;
    assert_eq!(rig.windows.borrow().window, Window::default(), "nothing was active before");
    assert!(rig.windows.borrow().is_settings);

    rig.report("Start page", "0", "firefox").await;
    let firefox = rig.windows.borrow().window.clone();
    assert!(!rig.windows.borrow().is_settings);
    rig.report("odial settings", "0", kde::SETTINGS_WINDOW).await;
    let expected = Active { window: firefox, is_settings: true, are_settings_hidden: false };
    assert_eq!(*rig.windows.borrow(), expected);

    rig.report("Picture", "0", "gimp").await;
    rig.report("odial settings", "0", kde::SETTINGS_WINDOW).await;
    assert_eq!(rig.windows.borrow().window.class, "gimp");
}

#[tokio::test]
async fn hidden_settings_are_reported_beside_the_window() {
    let mut rig = Rig::new().await;
    rig.report("Start page", "0", "firefox").await;
    let firefox = rig.windows.borrow_and_update().clone();
    assert!(!firefox.are_settings_hidden, "nothing was reported");

    rig.call("HideSettings", &(true,)).await;
    assert_eq!(*rig.windows.borrow(), Active { are_settings_hidden: true, ..firefox.clone() });
    assert!(rig.windows.has_changed().unwrap());
    rig.report("Picture", "0", "gimp").await;
    assert!(rig.windows.borrow().are_settings_hidden, "another window does not change it");

    rig.report("Start page", "0", "firefox").await;
    rig.call("HideSettings", &(false,)).await;
    assert_eq!(*rig.windows.borrow_and_update(), firefox);
    rig.call("HideSettings", &(false,)).await;
    assert!(!rig.windows.has_changed().unwrap(), "it is the same as before");
}

#[tokio::test]
async fn the_script_has_the_parts_that_raise_the_settings() {
    let rig = Rig::new().await;
    kde::load_script(&rig.odial, &rig.dir.path().join("script.js")).await.unwrap();
    let script = rig.kwin.lock().unwrap().script.clone();
    for part in [
        r#"String(window.resourceClass) === "odial-settings""#,
        "keepAbove(current, false)",
        "keepAbove(window, true)",
        r#""HideSettings""#,
        "minimizedChanged.connect(reportSettings)",
    ] {
        assert!(script.contains(part), "{part}");
    }
    assert_eq!(kde::SETTINGS_WINDOW, "odial-settings");
}

#[tokio::test]
async fn a_script_raises_the_settings_and_is_removed() {
    let rig = Rig::new().await;
    let (a, b) = UnixStream::pair().unwrap();
    let kwin = Builder::unix_stream(a).server(Guid::generate()).p2p();
    let kwin = kwin.serve_at("/Scripting", Scripting(rig.kwin.clone())).build();
    let path = rig.dir.path().join("raise.js");
    let raise = kde::raise_settings(Builder::unix_stream(b).p2p(), &path);
    let (_kwin, ()) = tokio::try_join!(kwin, raise).unwrap();
    let name = "odial-raise-settings";
    let unload = format!("unload {name}");
    assert_eq!(rig.log(), [unload.clone(), format!("load {name}"), "start".into(), unload]);
    let script = rig.kwin.lock().unwrap().script.clone();
    for part in ["=== \"odial-settings\"", "minimized = false", "workspace.activeWindow ="] {
        assert!(script.contains(part), "{part}");
    }
    assert!(!path.exists());
}

#[tokio::test]
async fn the_menu_is_only_changed_with_a_window_that_was_raised() {
    struct Odial(Shared, bool);
    #[interface(name = "org.odial.Settings")]
    impl Odial {
        fn is_active(&self) -> bool {
            self.1
        }
        fn recall(&self) {
            self.0.lock().unwrap().log.push("recall".into());
        }
    }

    // Whether the settings are in front already, and whether KWin takes the script.
    for (is_active, refuse_script, is_recalled) in
        [(false, false, true), (true, false, false), (false, true, false)]
    {
        let rig = Rig::new().await;
        rig.kwin.lock().unwrap().refuse_script = refuse_script;
        let (a, b) = UnixStream::pair().unwrap();
        let bus = Builder::unix_stream(a).server(Guid::generate()).p2p();
        let bus = bus.serve_at("/Scripting", Scripting(rig.kwin.clone()));
        let bus = bus.serve_at("/org/odial/Settings", Odial(rig.kwin.clone(), is_active));
        let bus = tokio::spawn(bus.build());
        let path = rig.dir.path().join("raise.js");
        let raised = kde::raise_settings(Builder::unix_stream(b).p2p(), &path).await;
        assert_eq!(raised.is_err(), refuse_script);
        let _bus = bus.await.unwrap().unwrap();
        let log = rig.log();
        assert_eq!(log.contains(&"recall".into()), is_recalled, "{log:?}");
    }
}

#[tokio::test]
async fn odial_tells_whether_the_settings_are_in_front() {
    let rig = Rig::new().await;
    for (class, expected) in [("gimp", false), (kde::SETTINGS_WINDOW, true)] {
        rig.report("", "0", class).await;
        let (path, name) = ("/org/odial/Settings", Some("org.odial.Settings"));
        let answer = rig.server.call_method(None::<&str>, path, name, "IsActive", &()).await;
        assert_eq!(answer.unwrap().body().deserialize::<bool>().unwrap(), expected);
    }
}

// Settings window

const NEW: &str = "[[default.function]]\ntitle = \"New\"\nclockwise = { scroll = 1 }\n";

impl Rig {
    async fn show(&self, text: &str, menu: i32) -> zbus::Result<Message> {
        let path = "/org/odial/Settings";
        let name = Some("org.odial.Settings");
        let body = (text, menu);
        let call = self.server.call_method(None::<&str>, path, name, "Show", &body);
        tokio::time::timeout(Duration::from_secs(5), call).await.expect("no answer")
    }

    /// As from a program with this name on the bus.
    async fn show_as(&self, sender: &str, text: &str) {
        let message = Message::method_call("/org/odial/Settings", "Show");
        let message = message.interface("org.odial.Settings").sender(sender);
        self.server.send(&message.build(&(text, 0)).unwrap()).await.unwrap();
    }

    async fn leaves(&self, name: &str) {
        let signal =
            Message::signal("/org/freedesktop/DBus", "org.freedesktop.DBus", "NameOwnerChanged")
                .sender("org.freedesktop.DBus")
                .build(&(name, name, ""))
                .unwrap();
        self.server.send(&signal).await.unwrap();
    }
}

#[tokio::test]
async fn a_preview_that_cannot_be_used_changes_nothing() {
    let rig = Rig::new().await;
    rig.show(NEW, 3).await.unwrap();
    let config = Some(Config::parse(NEW).unwrap());
    let expected = Some(Preview { config, menu: Menu::App(3) });
    assert_eq!(*rig.previews.borrow(), expected);
    let error = rig.show("[[app]]\nmatch = [\"x\"]\n", 0).await.unwrap_err().to_string();
    assert!(error.contains("functions"), "{error}");
    assert_eq!(*rig.previews.borrow(), expected);
    rig.show("", -1).await.unwrap();
    assert_eq!(*rig.previews.borrow(), Some(Preview { config: None, menu: Menu::Others }));
}

#[tokio::test]
async fn a_preview_ends_with_its_window() {
    let rig = Rig::new().await;
    let menus = || rig.previews.borrow().as_ref().map(|preview| preview.config.is_some());
    rig.show_as(":1.7", NEW).await;
    eventually("the preview", || menus() == Some(true)).await;
    rig.show_as(":1.8", "").await;
    eventually("that of another window", || menus() == Some(false)).await;
    // Until odial listens for it.
    tokio::time::sleep(Duration::from_millis(100)).await;
    rig.leaves(":1.7").await;
    tokio::time::sleep(Duration::from_millis(100)).await;
    assert_eq!(menus(), Some(false), "the other one is still open");
    rig.leaves(":1.8").await;
    eventually("no preview", || menus().is_none()).await;
}

#[tokio::test]
async fn the_window_learns_the_menu_and_sends_its_drafts() {
    let desktop = Rig::new().await;
    desktop.report("notes.txt", "0", "org.kde.kate").await;
    desktop.report("odial settings", "0", kde::SETTINGS_WINDOW).await;
    let (a, b) = UnixStream::pair().unwrap();
    let odial = Builder::unix_stream(a).server(Guid::generate()).p2p();
    let (odial, previews) = link::serve(odial, setups(), desktop.windows.clone());
    let (drafts, receiver) = watch::channel(None);
    let opened = Arc::new(Mutex::new(None));
    let tell = opened.clone();
    let (recall, mut recalled) = tokio::sync::mpsc::unbounded_channel();
    let window = link::send(
        Builder::unix_stream(b).p2p(),
        move |menu| *tell.lock().unwrap() = Some(menu),
        move |menu| recall.send(menu).unwrap(),
        receiver,
    );
    let window = tokio::spawn(window);
    let odial = odial.build().await.unwrap();
    let current = |menu| {
        let (class, title) = ("org.kde.kate".into(), "notes.txt".into());
        Current { menu, window: Window { class, title, ..Window::default() } }
    };
    eventually("the menu", || *opened.lock().unwrap() == Some(current(Menu::App(0)))).await;
    assert!(previews.borrow().is_none());
    drafts.send_replace(Some(Draft { text: Some("[mistake".into()), menu: Menu::Others }));
    drafts.send_replace(Some(Draft { text: Some(NEW.into()), menu: Menu::App(0) }));
    let config = Some(Config::parse(NEW).unwrap());
    let expected = Some(Preview { config, menu: Menu::App(0) });
    eventually("the preview", || *previews.borrow() == expected).await;
    drafts.send_replace(Some(Draft { text: Some(String::new()), menu: Menu::Others }));
    let empty = Some(Preview { config: Some(Config::parse("").unwrap()), menu: Menu::Others });
    eventually("no menus at all", || *previews.borrow() == empty).await;
    drafts.send_replace(Some(Draft { text: None, menu: Menu::Others }));
    let file = Some(Preview { config: None, menu: Menu::Others });
    eventually("the file", || *previews.borrow() == file).await;
    let (path, name) = ("/org/odial/Settings", "org.odial.Settings");
    for (number, menu) in [(-1, Menu::Others), (0, Menu::App(0))] {
        odial.emit_signal(None::<&str>, path, name, "Recalled", &(number,)).await.unwrap();
        assert_eq!(recalled.recv().await, Some(current(menu)));
    }
    drop(drafts);
    window.await.unwrap().unwrap();
}

#[tokio::test]
async fn odial_tells_the_window_the_current_menu_when_asked() {
    use futures_util::StreamExt;

    let rig = Rig::new().await;
    let mut messages = zbus::MessageStream::from(&rig.server);
    let (path, name) = ("/org/odial/Settings", Some("org.odial.Settings"));
    for (class, menu) in [("org.kde.kate", 0), ("gimp", -1)] {
        rig.report("", "0", class).await;
        rig.report("odial settings", "0", kde::SETTINGS_WINDOW).await;
        rig.server.call_method(None::<&str>, path, name, "Recall", &()).await.unwrap();
        let told = async {
            loop {
                let message = messages.next().await.unwrap().unwrap();
                if message.header().member().is_some_and(|member| member == "Recalled") {
                    return message.body().deserialize::<i32>().unwrap();
                }
            }
        };
        let told = tokio::time::timeout(Duration::from_secs(5), told).await;
        assert_eq!(told.expect("nothing was told"), menu, "{class}");
    }
}

#[tokio::test]
async fn odial_tells_the_window_that_was_used_last() {
    let rig = Rig::new().await;
    let ask = async || {
        let (path, name) = ("/org/odial/Settings", Some("org.odial.Settings"));
        let call = rig.server.call_method(None::<&str>, path, name, "Window", &());
        let answer = tokio::time::timeout(Duration::from_secs(5), call).await;
        answer.expect("no answer").unwrap().body().deserialize::<(String, String, String)>()
    };
    assert_eq!(ask().await.unwrap(), Default::default());
    rig.report("Blue Estate", &std::process::id().to_string(), "steam_app_123").await;
    rig.report("odial settings", "0", kde::SETTINGS_WINDOW).await;
    let (class, executable, title) = ask().await.unwrap();
    assert_eq!((class.as_str(), title.as_str()), ("steam_app_123", "Blue Estate"));
    assert_eq!(PathBuf::from(executable), std::env::current_exe().unwrap());
}

#[tokio::test]
async fn an_odial_that_does_not_tell_the_window_still_tells_the_menu() {
    struct Older;
    #[interface(name = "org.odial.Settings")]
    impl Older {
        fn current(&self) -> i32 {
            2
        }
    }

    let (a, b) = UnixStream::pair().unwrap();
    let server = Builder::unix_stream(a).server(Guid::generate()).p2p();
    let server = server.serve_at("/org/odial/Settings", Older).build();
    let (_drafts, receiver) = watch::channel(None);
    let (opened, current) = tokio::sync::oneshot::channel();
    let tell = move |current| opened.send(current).unwrap();
    tokio::spawn(link::send(Builder::unix_stream(b).p2p(), tell, |_| {}, receiver));
    let _server = server.await.unwrap();
    let current = tokio::time::timeout(Duration::from_secs(1), current).await.unwrap();
    assert_eq!(current, Ok(Current { menu: Menu::App(2), window: Window::default() }));
}

#[tokio::test]
async fn an_odial_that_starts_later_gets_the_draft() {
    struct Odial(Arc<Mutex<Vec<String>>>);
    #[interface(name = "org.odial.Settings")]
    impl Odial {
        fn show(&self, text: &str, menu: i32) {
            self.0.lock().unwrap().push(format!("{} {menu}", text.trim()));
        }
    }

    let (a, b) = UnixStream::pair().unwrap();
    // With another object, so that it answers calls to missing ones, like a bus.
    let server = Builder::unix_stream(a).server(Guid::generate()).p2p();
    let server = server.serve_at("/Scripting", Scripting(Shared::default())).build();
    let draft = Draft { text: Some("draft".into()), menu: Menu::App(2) };
    let (_drafts, receiver) = watch::channel(Some(draft));
    let (opened, menu) = tokio::sync::oneshot::channel();
    let tell = move |menu| opened.send(menu).unwrap();
    tokio::spawn(link::send(Builder::unix_stream(b).p2p(), tell, |_| {}, receiver));
    let server = server.await.unwrap();
    let waited = tokio::time::timeout(Duration::from_secs(1), menu).await;
    assert!(waited.expect("the window waits in vain").is_err());

    // Until the first draft has been sent in vain.
    tokio::time::sleep(Duration::from_millis(200)).await;
    let log = Arc::new(Mutex::new(Vec::new()));
    server.object_server().at("/org/odial/Settings", Odial(log.clone())).await.unwrap();
    for count in 1..=2 {
        let signal =
            Message::signal("/org/freedesktop/DBus", "org.freedesktop.DBus", "NameOwnerChanged")
                .sender("org.freedesktop.DBus")
                .build(&(kde::BUS_NAME, "", ":1.9"))
                .unwrap();
        server.send(&signal).await.unwrap();
        eventually("the draft", || log.lock().unwrap().len() == count).await;
    }
    assert_eq!(*log.lock().unwrap(), ["draft 2", "draft 2"]);
}

// Holding the pointer

#[tokio::test]
async fn the_touchpad_is_off_only_while_held() {
    let rig = Rig::new().await;
    let mut hold = rig.hold().await;
    hold.set(true).await.unwrap();
    assert!(!rig.enabled());
    assert!(rig.marker().exists());
    hold.set(true).await.unwrap();
    hold.set(false).await.unwrap();
    assert!(rig.enabled());
    assert!(!rig.marker().exists());
    hold.set(false).await.unwrap();
    assert_eq!(rig.log(), ["enabled=false", "enabled=true"]);
}

#[tokio::test]
async fn a_touchpad_switched_off_by_the_user_stays_off() {
    let rig = Rig::new().await;
    rig.kwin.lock().unwrap().enabled = false;
    let mut hold = rig.hold().await;
    hold.set(true).await.unwrap();
    assert!(!rig.marker().exists());
    hold.set(false).await.unwrap();
    assert!(!rig.enabled());
}

#[tokio::test]
async fn the_next_start_recovers_from_a_crash() {
    let rig = Rig::new().await;
    let mut crashed = rig.hold().await;
    crashed.set(true).await.unwrap();
    drop(crashed);
    assert!(!rig.enabled());

    rig.hold().await.recover().await.unwrap();
    assert!(rig.enabled());
    assert!(!rig.marker().exists());
}

#[tokio::test]
async fn a_normal_start_leaves_the_setting_alone() {
    let rig = Rig::new().await;
    rig.kwin.lock().unwrap().enabled = false;
    rig.hold().await.recover().await.unwrap();
    assert!(rig.log().is_empty());
}

#[tokio::test]
async fn a_failed_recovery_keeps_the_record() {
    let rig = Rig::new().await;
    rig.hold().await.set(true).await.unwrap();
    rig.kwin.lock().unwrap().failures = 1;
    assert!(rig.hold().await.recover().await.is_err());
    assert!(rig.marker().exists());
}

#[tokio::test]
async fn without_a_record_the_touchpad_is_not_switched_off() {
    let rig = Rig::new().await;
    std::fs::write(rig.dir.path().join("state"), "a file where a directory is needed").unwrap();
    assert!(rig.hold().await.set(true).await.is_err());
    assert!(rig.enabled());
}

#[tokio::test]
async fn the_latest_request_wins_and_stopping_releases() {
    let rig = Rig::new().await;
    let (wanted, requests) = watch::channel(false);
    let task = tokio::spawn(rig.hold().await.follow(requests));
    wanted.send(true).unwrap();
    eventually("held", || !rig.enabled()).await;
    wanted.send(false).unwrap();
    eventually("released", || rig.enabled()).await;
    wanted.send(true).unwrap();
    eventually("held again", || !rig.enabled()).await;
    drop(wanted);
    task.await.unwrap();
    assert!(rig.enabled());
    assert!(!rig.marker().exists());
}

#[tokio::test]
async fn a_failed_release_is_tried_again() {
    let rig = Rig::new().await;
    let (wanted, requests) = watch::channel(true);
    let task = tokio::spawn(rig.hold().await.follow(requests));
    eventually("held", || !rig.enabled()).await;
    rig.kwin.lock().unwrap().failures = 2;
    wanted.send(false).unwrap();
    eventually("released after failures", || rig.enabled()).await;
    drop(wanted);
    task.await.unwrap();
}

#[tokio::test]
async fn a_silent_kwin_is_an_error_and_not_a_hang() {
    let (a, b) = UnixStream::pair().unwrap();
    let silent = Builder::unix_stream(a).server(Guid::generate()).p2p().build();
    let (_silent, (odial, _)) =
        tokio::try_join!(silent, kde::connect(Builder::unix_stream(b).p2p(), setups())).unwrap();
    let dir = tempfile::tempdir().unwrap();
    let mut hold = PointerHold::new(&odial, Path::new(EVENT), dir.path().join("m")).await.unwrap();
    let result = tokio::time::timeout(Duration::from_secs(10), hold.set(true)).await;
    assert!(result.expect("hung").is_err());
}

// Found in review

#[tokio::test]
async fn the_script_reports_where_odial_listens_and_follows_titles() {
    let rig = Rig::new().await;
    kde::load_script(&rig.odial, &rig.dir.path().join("script.js")).await.unwrap();
    let script = rig.kwin.lock().unwrap().script.clone();
    for part in [
        r#"callDBus("org.odial.Daemon", "/org/odial/ActiveWindow", "org.odial.ActiveWindow", "Update","#,
        "workspace.windowActivated.connect(activated)",
        "window.captionChanged.connect(report)",
        "activated(workspace.activeWindow)",
    ] {
        assert!(script.contains(part), "{part}");
    }
    assert_eq!(kde::BUS_NAME, "org.odial.Daemon");
}

fn count(rig: &Rig, entry: &str) -> usize {
    rig.log().iter().filter(|line| *line == entry).count()
}

#[tokio::test]
async fn the_script_is_loaded_again_when_kwin_restarts() {
    let rig = Rig::new().await;
    let (odial, path) = (rig.odial.clone(), rig.dir.path().join("script.js"));
    tokio::spawn(async move { kde::keep_script_loaded(&odial, &path).await });
    eventually("started", || count(&rig, "start") == 1).await;
    for (old, new) in [(":1.5", ""), ("", ":1.6")] {
        let signal =
            Message::signal("/org/freedesktop/DBus", "org.freedesktop.DBus", "NameOwnerChanged")
                .sender("org.freedesktop.DBus")
                .build(&("org.kde.KWin", old, new))
                .unwrap();
        rig.server.send(&signal).await.unwrap();
    }
    eventually("started again", || count(&rig, "start") == 2).await;
}

#[tokio::test]
async fn loading_the_script_is_tried_again() {
    let rig = Rig::new().await;
    rig.kwin.lock().unwrap().load_failures = 1;
    let (odial, path) = (rig.odial.clone(), rig.dir.path().join("script.js"));
    tokio::spawn(async move { kde::keep_script_loaded(&odial, &path).await });
    eventually("started after a failure", || count(&rig, "start") == 1).await;
}

#[tokio::test]
async fn stopping_keeps_trying_to_release() {
    let rig = Rig::new().await;
    let (wanted, requests) = watch::channel(true);
    let task = tokio::spawn(rig.hold().await.follow(requests));
    eventually("held", || !rig.enabled()).await;
    rig.kwin.lock().unwrap().failures = 3;
    drop(wanted);
    task.await.unwrap();
    assert!(rig.enabled());
}

#[tokio::test]
async fn a_hold_with_a_lost_answer_is_still_released() {
    let rig = Rig::new().await;
    rig.kwin.lock().unwrap().lose_answer = true;
    let mut hold = rig.hold().await;
    assert!(hold.set(true).await.is_err());
    assert!(!rig.enabled());
    hold.set(false).await.unwrap();
    assert!(rig.enabled());
}

#[tokio::test]
async fn removing_the_record_is_tried_again() {
    use std::os::unix::fs::PermissionsExt;
    let rig = Rig::new().await;
    let mut hold = rig.hold().await;
    hold.set(true).await.unwrap();
    let state = rig.marker().parent().unwrap().to_owned();
    let permit = |mode| std::fs::set_permissions(&state, PermissionsExt::from_mode(mode)).unwrap();
    permit(0o500);
    let result = hold.set(false).await;
    permit(0o700);
    assert!(result.is_err());
    assert!(rig.enabled());
    hold.set(false).await.unwrap();
    assert!(!rig.marker().exists());
}

// Radial menu

#[tokio::test]
async fn the_place_of_the_window_is_available() {
    let rig = Rig::new().await;
    assert_eq!(*rig.places.borrow(), None);
    let screens = (3360.0, 1080.0);
    rig.call("Place", &("2400 540.5 3360 1080",)).await;
    assert_eq!(*rig.places.borrow(), Some(Place { middle: (2400.0, 540.5), screens }));
    // No window is active.
    rig.call("Place", &("3360 1080",)).await;
    assert_eq!(*rig.places.borrow(), Some(Place { middle: (1680.0, 540.0), screens }));
    for unusable in ["", "undefined undefined", "1 2 NaN 4", "1 2 0 0", "1 2 3"] {
        rig.call("Place", &("2400 540 3360 1080",)).await;
        rig.call("Place", &(unusable,)).await;
        assert_eq!(*rig.places.borrow(), None, "{unusable:?}");
    }
}

#[tokio::test]
async fn windows_only_tell_their_place_while_a_wheel_needs_it() {
    fn setup(aim: &str) -> Arc<Setup> {
        let wheel = format!("wheel = {{ hold = \"KEY_TAB\", aim = \"{aim}\" }}");
        let config = format!("[[default.function]]\ntitle = \"W\"\n{wheel}\n");
        let config = Config::parse(&config).unwrap();
        Arc::new(Setup::new(config, (0x2808, 0x0357), true).unwrap())
    }

    let rig = Rig::new().await;
    let path = rig.dir.path().join("place.js");
    let (setups, receiver) = watch::channel(setup("mouse"));
    let task = tokio::spawn({
        let (odial, path) = (rig.odial.clone(), path.clone());
        async move { kde::keep_place_known(&odial, &path, receiver).await }
    });
    let load = "load odial-window-place";
    let unload = "unload odial-window-place";
    tokio::time::sleep(Duration::from_millis(100)).await;
    assert_eq!(rig.log(), [""; 0], "the mouse does not need it");

    setups.send_replace(setup("cursor"));
    eventually("loaded", || rig.log().ends_with(&["start".into()])).await;
    assert_eq!(rig.log(), [unload, load, "start"]);
    let script = rig.kwin.lock().unwrap().script.clone();
    for part in [
        kde::BUS_NAME,
        "/org/odial/ActiveWindow",
        "org.odial.ActiveWindow",
        "\"Place\"",
        "windowActivated.connect",
        "frameGeometryChanged.connect",
        "virtualScreenSizeChanged.connect",
    ] {
        assert!(script.contains(part), "{part}");
    }
    setups.send_replace(setup("cursor"));
    tokio::time::sleep(Duration::from_millis(100)).await;
    assert_eq!(count(&rig, load), 1, "nothing has changed");

    // A KWin that is busy just then does not end it for good.
    rig.kwin.lock().unwrap().unload_failures = 1;
    setups.send_replace(setup("right-stick"));
    eventually("told to unload", || rig.log().last().unwrap() == unload).await;
    setups.send_replace(setup("cursor"));
    eventually("loaded after a failure", || count(&rig, load) == 2).await;
    eventually("started", || rig.log().last().unwrap() == "start").await;

    setups.send_replace(setup("right-stick"));
    eventually("unloaded", || rig.log().last().unwrap() == unload).await;
    assert!(!path.exists());
    setups.send_replace(setup("cursor"));
    eventually("loaded again", || count(&rig, load) == 3).await;
    drop(setups);
    let ended = tokio::time::timeout(Duration::from_secs(5), task).await;
    ended.expect("it goes on without configurations").unwrap().unwrap();
}

#[tokio::test]
async fn the_acceleration_is_switched_off_once_kwin_knows_the_device() {
    let rig = Rig::new().await;
    rig.kwin.lock().unwrap().missing = 2;
    kde::switch_acceleration_off(&rig.odial, "event20").await.unwrap();
    assert_eq!(rig.log(), ["flat=true"]);
}

#[tokio::test]
async fn a_device_that_never_comes_is_an_error() {
    let rig = Rig::new().await;
    let trying = kde::switch_acceleration_off(&rig.odial, "event99");
    let result = tokio::time::timeout(Duration::from_secs(15), trying).await;
    assert!(result.expect("it tries for ever").is_err());
    assert_eq!(rig.log(), [""; 0], "nor is it done for another one");
}
