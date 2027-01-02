//! How the settings window and others reach odial. Every test has pipes of its own.

#![cfg(target_os = "windows")]

use std::io;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use odial::config::{Active, Config, Menu, Modifier, Profile, Window};
use odial::daemon::{self, Control, HeldKeys, Inputs, Machine, Presence, Standing, Touches};
use odial::dial::{Dial, Effect};
use odial::preview::{Current, Draft, Preview};
use odial::setup::{Setup, Sources};
use odial::touch::{Point, Touch};
use odial::windows::link::{self, Link, Reached};
use odial::windows::pipe::{self, Connection, Listener, Names, Program};
use odial::windows::requests::MAX_LENGTH;
use serde_json::{Value, json};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::windows::named_pipe::{NamedPipeClient, NamedPipeServer};
use tokio::sync::{Notify, mpsc, oneshot, watch};
use tokio::task::JoinHandle;
use tokio::time::{sleep, timeout};

const LIMIT: Duration = Duration::from_secs(10);
const KATE: &str =
    "[[app]]\nmatch = [\"kate\"]\n[[app.function]]\ntitle = \"Undo\"\nclockwise = { scroll = 1 }\n";
const NEW: &str = "[[default.function]]\ntitle = \"New\"\nclockwise = { scroll = 1 }\n";
const MISTAKE: &str = "[[app]]\nmatch = [\"x\"]\n";

fn names() -> Names {
    static COUNT: AtomicU32 = AtomicU32::new(0);
    let number = COUNT.fetch_add(1, Ordering::Relaxed);
    let prefix = format!("odial-test-link-{}-{number}", std::process::id());
    Names { prefix, ..Names::own().unwrap() }
}

fn window(class: &str, is_settings: bool) -> Active {
    let window = Window { class: class.into(), ..Default::default() };
    Active { window, is_settings, ..Default::default() }
}

async fn eventually(what: &str, condition: impl Fn() -> bool) {
    let waiting = async {
        while !condition() {
            sleep(Duration::from_millis(5)).await;
        }
    };
    timeout(LIMIT, waiting).await.unwrap_or_else(|_| panic!("never: {what}"));
}

/// An odial with a menu for Kate, which is the active window.
struct Rig {
    names: Names,
    link: Link,
    windows: watch::Sender<Active>,
    previews: watch::Receiver<Option<Preview>>,
}

impl Rig {
    fn new() -> Self {
        Self::at(names())
    }

    fn at(names: Names) -> Self {
        let setup = Setup::new(Config::parse(KATE).unwrap(), (0x2808, 0x0357), true).unwrap();
        let (windows, active) = watch::channel(window("org.kde.kate", false));
        let mut link = Link::listen(&names).unwrap();
        let previews = link.serve(watch::channel(Arc::new(setup)).1, active);
        Self { names, link, windows, previews }
    }

    async fn other(&self) -> Other {
        Other(Connection::new(pipe::connect(&self.names, Program::Odial).await.unwrap(), 100_000))
    }

    /// Of the preview: whether it has menus, and which one is chosen.
    fn shown(&self) -> Option<(bool, Menu)> {
        self.previews.borrow().as_ref().map(|preview| (preview.config.is_some(), preview.menu))
    }

    async fn asked(&mut self) -> Control {
        timeout(LIMIT, self.link.next()).await.expect("nothing was asked")
    }
}

/// Another program, which sees the messages as they are.
struct Other(Connection<NamedPipeClient>);

impl Other {
    async fn send(&mut self, message: Value) {
        self.0.write(&message).await.unwrap();
    }

    async fn read(&mut self) -> Value {
        let line = timeout(LIMIT, self.0.read()).await.expect("no answer").unwrap();
        serde_json::from_slice(&line.expect("the connection has ended")).unwrap()
    }

    async fn ask(&mut self, message: Value) -> Value {
        self.send(message).await;
        self.read().await
    }

    async fn show(&mut self, text: Option<&str>, menu: Option<usize>) -> Value {
        self.ask(json!({"type": "show", "text": text, "menu": menu})).await
    }

    async fn hears_nothing(&mut self) {
        let heard = timeout(Duration::from_millis(100), self.0.read()).await;
        assert!(heard.is_err(), "{heard:?}");
    }
}

fn done() -> Value {
    json!({"type": "done"})
}

// odial's end

#[tokio::test]
async fn a_window_learns_the_menu_of_the_window_used_last() {
    let rig = Rig::new();
    let mut other = rig.other().await;
    let open = || json!({"type": "open"});
    let current = |menu, class| {
        let window = json!({"class": class, "executable": "", "title": ""});
        json!({"type": "current", "menu": menu, "window": window})
    };
    assert_eq!(other.ask(open()).await, current(Some(0), "org.kde.kate"));
    rig.windows.send_replace(window("gimp", false));
    assert_eq!(rig.other().await.ask(open()).await, current(None, "gimp"));
}

#[tokio::test]
async fn odial_tells_whether_the_settings_are_in_front() {
    let rig = Rig::new();
    let mut other = rig.other().await;
    for active in [false, true] {
        rig.windows.send_replace(window("org.kde.kate", active));
        let answer = other.ask(json!({"type": "active"})).await;
        assert_eq!(answer, json!({"type": "active", "active": active}));
    }
}

#[tokio::test]
async fn a_preview_that_cannot_be_used_changes_nothing() {
    let rig = Rig::new();
    let mut other = rig.other().await;
    assert_eq!(other.show(Some(NEW), Some(3)).await, done());
    let config = Some(Config::parse(NEW).unwrap());
    let expected = Some(Preview { config, menu: Menu::App(3) });
    assert_eq!(*rig.previews.borrow(), expected);
    let answer = other.show(Some(MISTAKE), Some(0)).await;
    assert_eq!(answer["type"], "refused");
    assert!(answer["reason"].as_str().unwrap().contains("functions"), "{answer}");
    assert_eq!(*rig.previews.borrow(), expected);
    assert_eq!(other.show(None, None).await, done());
    assert_eq!(rig.shown(), Some((false, Menu::Others)));
    assert_eq!(other.show(Some(""), None).await, done(), "a file can be empty");
    assert_eq!(rig.shown(), Some((true, Menu::Others)));
}

#[tokio::test]
async fn a_preview_ends_with_its_window() {
    let rig = Rig::new();
    let (mut first, mut second) = (rig.other().await, rig.other().await);
    first.show(Some(NEW), None).await;
    second.show(None, Some(2)).await;
    assert_eq!(rig.shown(), Some((false, Menu::App(2))), "the second one takes over");
    drop(first);
    sleep(Duration::from_millis(100)).await;
    assert_eq!(rig.shown(), Some((false, Menu::App(2))), "the second one is still open");
    drop(second);
    eventually("no preview", || rig.shown().is_none()).await;
}

#[tokio::test]
async fn a_click_on_the_dial_reaches_all_settings_windows_and_nobody_else() {
    let rig = Rig::new();
    let (mut first, mut second) = (rig.other().await, rig.other().await);
    let mut click = rig.other().await;
    for window in [&mut first, &mut second] {
        window.ask(json!({"type": "open"})).await;
    }
    for (class, menu) in [("org.kde.kate", Some(0)), ("gimp", None)] {
        rig.windows.send_replace(window(class, true));
        assert_eq!(click.ask(json!({"type": "recall"})).await, done());
        for window in [&mut first, &mut second] {
            let used = json!({"class": class, "executable": "", "title": ""});
            let expected = json!({"type": "recalled", "menu": menu, "window": used});
            assert_eq!(window.read().await, expected);
        }
        click.hears_nothing().await;
    }
}

#[tokio::test]
async fn requests_to_reload_and_to_stop_arrive() {
    let mut rig = Rig::new();
    let mut other = rig.other().await;
    for (request, expected) in [("reload", Control::Reload), ("stop", Control::Stop)] {
        assert_eq!(other.ask(json!({"type": request})).await, done());
        assert_eq!(rig.asked().await, expected);
    }
    // Also if nobody waits for the answer.
    other.send(json!({"type": "reload"})).await;
    drop(other);
    assert_eq!(rig.asked().await, Control::Reload);
}

/// odial takes its name before it knows everything that it needs to answer.
#[tokio::test]
async fn a_request_during_the_start_is_not_lost() {
    let names = names();
    let mut link = Link::listen(&names).unwrap();
    let mut other =
        Other(Connection::new(pipe::connect(&names, Program::Odial).await.unwrap(), 1000));
    other.send(json!({"type": "stop"})).await;
    sleep(Duration::from_millis(50)).await;
    let setup = Setup::new(Config::parse(KATE).unwrap(), (0x2808, 0x0357), true).unwrap();
    link.serve(watch::channel(Arc::new(setup)).1, watch::channel(Active::default()).1);
    assert_eq!(timeout(LIMIT, link.next()).await.unwrap(), Control::Stop);
    assert_eq!(other.read().await, done());
}

#[tokio::test]
async fn what_odial_cannot_read_is_refused_and_the_connection_stays() {
    let rig = Rig::new();
    let mut pipe = pipe::connect(&rig.names, Program::Odial).await.unwrap();
    pipe.write_all(b"nonsense\n\xff\n\n{\"type\":\"start\"}\n").await.unwrap();
    let mut other = Other(Connection::new(pipe, 1000));
    for _ in 0..4 {
        let answer = other.read().await;
        assert_eq!(answer["type"], "refused", "{answer}");
    }
    assert_eq!(other.ask(json!({"type": "active"})).await["type"], "active");
}

#[tokio::test]
async fn a_request_that_is_too_long_ends_only_its_connection() {
    let rig = Rig::new();
    let mut other = rig.other().await;
    let mut pipe = pipe::connect(&rig.names, Program::Odial).await.unwrap();
    let sending = async {
        let part = [b'x'; 64 * 1024];
        for _ in 0..=MAX_LENGTH / part.len() + 2 {
            pipe.write_all(&part).await?;
        }
        pipe.read(&mut [0]).await
    };
    let result = timeout(LIMIT, sending).await.expect("it is still connected");
    assert!(!matches!(result, Ok(1)), "{result:?}");
    assert_eq!(other.ask(json!({"type": "active"})).await["type"], "active");
}

#[tokio::test]
async fn a_program_that_reads_no_answers_loses_its_connection() {
    let rig = Rig::new();
    let mut pipe = pipe::connect(&rig.names, Program::Odial).await.unwrap();
    let start = Instant::now();
    let flood = async {
        while pipe.write_all(&b"?\n".repeat(1000)).await.is_ok() {}
        start.elapsed()
    };
    let others = async {
        let mut answered = Vec::new();
        for _ in 0..10 {
            sleep(Duration::from_millis(50)).await;
            rig.other().await.ask(json!({"type": "active"})).await;
            answered.push(start.elapsed());
        }
        answered
    };
    let (lasted, answered) = tokio::join!(timeout(LIMIT, flood), others);
    let lasted = lasted.expect("it goes on");
    assert!(lasted >= Duration::from_secs(2));
    assert!(answered[0] < lasted, "others have to wait: {answered:?}, {lasted:?}");
}

#[tokio::test]
async fn there_is_only_one_odial() {
    let rig = Rig::new();
    let error = Link::listen(&rig.names).err().expect("two of them");
    assert_eq!(error.kind(), io::ErrorKind::AddrInUse);
    rig.link.close().await;
    Link::listen(&rig.names).unwrap();
}

// The settings window's end

/// A settings window that sends its drafts.
struct Sending {
    drafts: watch::Sender<Option<Draft>>,
    opened: oneshot::Receiver<Current>,
    recalled: mpsc::UnboundedReceiver<Current>,
    task: JoinHandle<()>,
}

impl Sending {
    fn new(names: &Names, first: Option<Draft>) -> Self {
        let (drafts, receiver) = watch::channel(first);
        let (open, opened) = oneshot::channel();
        let (recall, recalled) = mpsc::unbounded_channel();
        let names = names.clone();
        let task = tokio::spawn(async move {
            let opened = move |current| open.send(current).unwrap();
            let recalled = move |current| recall.send(current).unwrap();
            link::send(&names, opened, recalled, receiver).await;
        });
        Self { drafts, opened, recalled, task }
    }

    fn draft(&self, text: Option<&str>, menu: Menu) {
        self.drafts.send_replace(Some(Draft { text: text.map(Into::into), menu }));
    }

    async fn close(self) {
        drop(self.drafts);
        timeout(LIMIT, self.task).await.expect("it goes on").unwrap();
    }
}

#[tokio::test]
async fn the_window_learns_the_menu_and_sends_its_drafts() {
    let rig = Rig::new();
    let mut sending = Sending::new(&rig.names, None);
    let from = |menu, class| Current { menu, window: window(class, false).window };
    let opened = timeout(LIMIT, &mut sending.opened).await.unwrap();
    assert_eq!(opened, Ok(from(Menu::App(0), "org.kde.kate")));
    assert_eq!(rig.shown(), None);
    sending.draft(Some(MISTAKE), Menu::Others);
    sending.draft(Some(NEW), Menu::App(0));
    let config = Some(Config::parse(NEW).unwrap());
    let expected = Some(Preview { config, menu: Menu::App(0) });
    eventually("the preview", || *rig.previews.borrow() == expected).await;
    sending.draft(Some(MISTAKE), Menu::Others);
    sleep(Duration::from_millis(50)).await;
    sending.draft(Some(""), Menu::Others);
    eventually("no menus at all", || rig.shown() == Some((true, Menu::Others))).await;
    sending.draft(None, Menu::Others);
    eventually("the file", || rig.shown() == Some((false, Menu::Others))).await;
    for (class, menu) in [("gimp", Menu::Others), ("org.kde.kate", Menu::App(0))] {
        rig.windows.send_replace(window(class, true));
        link::recall(&rig.names).await.unwrap();
        let recalled = timeout(LIMIT, sending.recalled.recv()).await.unwrap();
        assert_eq!(recalled, Some(from(menu, class)));
    }
    sending.close().await;
    eventually("no preview", || rig.shown().is_none()).await;
}

#[tokio::test]
async fn an_odial_that_starts_later_or_again_gets_the_draft() {
    let names = names();
    let mut sending =
        Sending::new(&names, Some(Draft { text: Some(NEW.into()), menu: Menu::App(2) }));
    let waited = timeout(Duration::from_secs(1), &mut sending.opened).await;
    assert!(waited.expect("the window waits in vain").is_err());
    for _ in 0..2 {
        let rig = Rig::at(names.clone());
        eventually("the draft", || rig.shown() == Some((true, Menu::App(2)))).await;
        rig.link.close().await;
    }
    sending.draft(None, Menu::Others);
    let rig = Rig::at(names.clone());
    eventually("the latest draft", || rig.shown() == Some((false, Menu::Others))).await;
    rig.link.close().await;
    sending.close().await;
}

/// Takes connections, but never says anything.
fn silent(names: &Names) -> JoinHandle<()> {
    let listener = Listener::claim(names, Program::Odial).unwrap();
    tokio::spawn(listener.serve(|_, pipe: NamedPipeServer| async move {
        std::future::pending::<()>().await;
        drop(pipe);
    }))
}

#[tokio::test]
async fn an_odial_that_does_not_answer_is_given_up() {
    let names = names();
    let odial = silent(&names);
    let start = Instant::now();
    let mut sending = Sending::new(&names, None);
    let asking = timeout(LIMIT, link::is_active(&names));
    let (asked, opened) = tokio::join!(asking, timeout(LIMIT, &mut sending.opened));
    assert_eq!(asked.expect("for ever").unwrap_err().kind(), io::ErrorKind::TimedOut);
    assert!(opened.expect("the window waits in vain").is_err());
    let waited = start.elapsed();
    assert!(waited >= Duration::from_secs(2) && waited < Duration::from_secs(4), "{waited:?}");
    odial.abort();
    sending.close().await;
}

#[tokio::test]
async fn others_can_ask_odial() {
    let rig = Rig::new();
    for active in [false, true] {
        rig.windows.send_replace(window("gimp", active));
        assert_eq!(link::is_active(&rig.names).await.unwrap(), active);
    }
    let nobody = names();
    assert_eq!(link::is_active(&nobody).await.unwrap_err().kind(), io::ErrorKind::NotFound);
    assert_eq!(link::recall(&nobody).await.unwrap_err().kind(), io::ErrorKind::NotFound);
}

#[tokio::test]
async fn reloading_tells_who_was_reached() {
    let names = names();
    let reached = |odial, display| Reached { odial, display };
    assert_eq!(link::reload(&names).await.unwrap(), reached(false, false));
    let display = Listener::claim(&names, Program::Display).unwrap();
    let display = tokio::spawn(display.serve(|_, pipe| async move {
        let mut display = Connection::new(pipe, 1000);
        while let Ok(Some(line)) = display.read().await {
            assert_eq!(line, br#"{"type":"reload"}"#);
            display.write(&done()).await.unwrap();
        }
    }));
    assert_eq!(link::reload(&names).await.unwrap(), reached(false, true));
    let mut rig = Rig::at(names.clone());
    assert_eq!(link::reload(&names).await.unwrap(), reached(true, true));
    assert_eq!(rig.asked().await, Control::Reload);
    display.abort();
    let _ = display.await;
    eventually("the display has ended", || {
        let again = pipe::try_connect(&names, Program::Display);
        again.is_err_and(|error| error.kind() == io::ErrorKind::NotFound)
    })
    .await;
    assert_eq!(link::reload(&names).await.unwrap(), reached(true, false));
}

// With the dial

struct Script(mpsc::UnboundedReceiver<Vec<Touch>>);

impl Touches for Script {
    async fn next(&mut self) -> io::Result<Vec<Touch>> {
        self.0.recv().await.ok_or_else(|| io::Error::other("gone"))
    }
}

/// No function here has a key.
struct NoKeys;

impl HeldKeys for NoKeys {
    fn need(&mut self, _: bool) {}

    fn are_told(&self) -> bool {
        false
    }

    fn held(&mut self) -> Option<Modifier> {
        None
    }

    async fn changed(&mut self) {
        std::future::pending().await
    }
}

struct AlwaysHere;

impl Presence for AlwaysHere {
    async fn changed(&mut self) -> io::Result<()> {
        std::future::pending().await
    }

    async fn check(&mut self) -> io::Result<Standing> {
        Ok(Standing::Here)
    }
}

#[derive(Clone, Default)]
struct Recorder(Arc<Mutex<Vec<String>>>);

impl Recorder {
    fn note(&self, text: impl Into<String>) {
        self.0.lock().unwrap().push(text.into());
    }

    async fn becomes(&self, expected: &[&str]) {
        eventually(&format!("{expected:?}"), || *self.0.lock().unwrap() == expected).await;
        self.0.lock().unwrap().clear();
    }
}

impl Machine for Recorder {
    fn use_profile(&mut self, profile: &Arc<Profile>) {
        self.note(&profile.functions[0].title);
    }

    fn use_config(&mut self, _: &Config) {}

    fn renew(&mut self) -> io::Result<()> {
        Ok(())
    }

    fn arrive(&mut self) -> io::Result<()> {
        Ok(())
    }

    fn leave(&mut self) -> io::Result<()> {
        Ok(())
    }

    fn perform(&mut self, effect: Effect) -> io::Result<()> {
        match effect {
            Effect::Switch(on) => self.note(format!("switch {on}")),
            Effect::HoldPointer(hold) => self.note(format!("hold {hold}")),
            _ => {}
        }
        Ok(())
    }

    fn use_front(&mut self, _: bool) {}

    fn use_keys(&mut self, _: bool) {}

    fn is_settings_open(&mut self) -> bool {
        false
    }
}

/// In the same way as in `main`.
#[tokio::test]
async fn the_dial_follows_the_requests() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("config.toml");
    let write = |title: &str| {
        let function = format!("title = \"{title}\"\nclockwise = {{ scroll = 1 }}");
        std::fs::write(&file, format!("[[default.function]]\n{function}\n")).unwrap();
    };
    write("Old");
    let touchpad = (0x2808, 0x0357);
    let setup = Setup::load(Some(&file), touchpad, false).unwrap();
    let (config, layout) = (setup.config.clone(), setup.layout);
    let (mut sources, setups) = Sources::new(setup);

    let names = names();
    let mut link = Link::listen(&names).unwrap();
    let active = watch::channel(Active::default()).1;
    let mut previews = link.serve(setups.clone(), active.clone());
    let recorder = Recorder::default();
    let mut machine = recorder.clone();
    let (touch, touches) = mpsc::unbounded_channel();
    let path = file.clone();
    let odial = tokio::spawn(async move {
        let stop = Notify::new();
        let updating = async {
            loop {
                tokio::select! {
                    control = link.next() => match control {
                        Control::Reload => sources.reload(Setup::load(Some(&path), touchpad, false)),
                        Control::Stop => stop.notify_one(),
                    },
                    Ok(()) = previews.changed() => {
                        sources.show(previews.borrow_and_update().clone());
                    }
                }
            }
        };
        let (corner, profile) = (Point { x: 4010.0, y: 2443.0 }, Arc::new(config.default.clone()));
        let dial = Dial::new(config.settings.clone(), layout, corner, profile);
        let (mut touches, mut keys, mut presence) = (Script(touches), NoKeys, AlwaysHere);
        let (_switch, switch) = watch::channel(None);
        let inputs = Inputs { setups, windows: active, switch };
        let result = tokio::select! {
            result = daemon::operate(
                inputs, dial, &mut touches, &mut keys, &mut presence, &mut machine,
                stop.notified(),
            ) => result,
            never = updating => never,
        };
        link.close().await;
        result
    });

    let (icon, ring) = (Point { x: 3900.0, y: 100.0 }, Point { x: 586.0, y: 273.0 });
    let middle = Point { x: 2000.0, y: 1200.0 };
    touch.send(vec![Touch::Down(icon), Touch::Move(middle), Touch::Up]).unwrap();
    recorder.becomes(&["Old", "switch true"]).await;
    write("New");
    assert!(link::reload(&names).await.unwrap().odial);
    recorder.becomes(&["New"]).await;
    std::fs::write(&file, MISTAKE).unwrap();
    assert!(link::reload(&names).await.unwrap().odial);
    sleep(Duration::from_millis(100)).await;
    recorder.becomes(&[]).await;
    touch.send(vec![Touch::Down(ring)]).unwrap();
    recorder.becomes(&["hold true"]).await;
    let mut other =
        Other(Connection::new(pipe::connect(&names, Program::Odial).await.unwrap(), 1000));
    assert_eq!(other.ask(json!({"type": "stop"})).await, done());
    recorder.becomes(&["hold false", "switch false"]).await;
    timeout(LIMIT, odial).await.expect("it goes on").unwrap().unwrap();
    Listener::claim(&names, Program::Odial).expect("the name is free");
}
