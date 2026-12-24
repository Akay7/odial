use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use odial::config::Window;
use odial::kde::{self, PointerHold};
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
    fn unload_script(&self, name: &str) -> bool {
        self.0.lock().unwrap().log.push(format!("unload {name}"));
        false
    }
}

struct Rig {
    kwin: Shared,
    odial: Connection,
    server: Connection,
    windows: watch::Receiver<Window>,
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
            .serve_at("/Scripting", Scripting(kwin.clone()))
            .build();
        let client = kde::connect(Builder::unix_stream(b).p2p());
        let (server, (odial, windows)) = tokio::try_join!(server, client).unwrap();
        Self { kwin, odial, server, windows, dir: tempfile::tempdir().unwrap() }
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
        let message = (caption, pid, class);
        let call = self.server.call_method(
            None::<&str>,
            "/org/odial/ActiveWindow",
            Some("org.odial.ActiveWindow"),
            "Update",
            &message,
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
    let window = rig.windows.borrow().clone();
    let executable = std::env::current_exe().unwrap().display().to_string();
    let expected = Window { class: "org.kde.kate".into(), executable, title: "notes.txt".into() };
    assert_eq!(window, expected);
}

#[tokio::test]
async fn missing_window_details_are_empty() {
    let rig = Rig::new().await;
    for pid in ["0", "-1", "4294967295", "", "../self"] {
        rig.report("t", pid, "c").await;
        let expected = Window { class: "c".into(), title: "t".into(), ..Default::default() };
        assert_eq!(*rig.windows.borrow(), expected, "pid {pid:?}");
    }
    rig.report("", "0", "").await;
    assert_eq!(*rig.windows.borrow(), Window::default());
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
    assert_eq!(*rig.windows.borrow(), Window::default(), "nothing was active before");

    rig.report("Start page", "0", "firefox").await;
    let firefox = rig.windows.borrow().clone();
    rig.report("odial settings", "0", kde::SETTINGS_WINDOW).await;
    assert_eq!(*rig.windows.borrow(), firefox);

    rig.report("Picture", "0", "gimp").await;
    rig.report("odial settings", "0", kde::SETTINGS_WINDOW).await;
    assert_eq!(rig.windows.borrow().class, "gimp");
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
    ] {
        assert!(script.contains(part), "{part}");
    }
    assert_eq!(kde::SETTINGS_WINDOW, "odial-settings");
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
        tokio::try_join!(silent, kde::connect(Builder::unix_stream(b).p2p())).unwrap();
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
