//! What the settings window has to do with a running odial, and what it does without one. Every
//! test has pipes of its own.

#![cfg(target_os = "windows")]

use std::io;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread::{self, JoinHandle, sleep};
use std::time::{Duration, Instant};

use odial::config::{Active, Config, Menu, Window};
use odial::preview::{Current, Draft};
use odial::setup::Setup;
use odial::windows::link::Link;
use odial::windows::pipe::{Connection, Listener, Names, Program};
use odial::windows::requests::{Answer, MAX_LENGTH, Request};
use odial_settings::windows::link::connect_to;
use odial_settings::windows::service::apply_with;
use tokio::runtime::Builder;
use tokio::sync::{oneshot, watch};

const LIMIT: Duration = Duration::from_secs(10);
/// How long the programs have for the start in the tests that wait for its end.
const SHORT: Duration = Duration::from_millis(300);

fn game() -> Window {
    Window { class: "game".into(), executable: r"C:\game.exe".into(), title: "Level 1".into() }
}

fn names() -> Names {
    static COUNT: AtomicU32 = AtomicU32::new(0);
    let number = COUNT.fetch_add(1, Ordering::Relaxed);
    let prefix = format!("odial-test-settings-{}-{number}", std::process::id());
    Names { prefix, ..Names::own().unwrap() }
}

/// Takes the place of odial or its display, and notes what it is asked. Ends when it is dropped.
struct StandIn {
    asked: Receiver<Request>,
    end: Option<oneshot::Sender<()>>,
    thread: Option<JoinHandle<()>>,
}

impl StandIn {
    fn new(names: &Names, program: Program) -> Self {
        let names = names.clone();
        let (ask, asked) = channel();
        let (end, ended) = oneshot::channel::<()>();
        let (ready, is_ready) = channel();
        let thread = thread::spawn(move || {
            let runtime = Builder::new_current_thread().enable_all().build().unwrap();
            runtime.block_on(async {
                let listener = Listener::claim(&names, program).unwrap();
                ready.send(()).unwrap();
                let serve = listener.serve(|_, pipe| {
                    let mut other = Connection::new(pipe, MAX_LENGTH);
                    let ask = ask.clone();
                    async move {
                        while let Ok(Some(line)) = other.read().await {
                            let request = serde_json::from_slice(&line).unwrap();
                            // The first menu of the file, and after a click on the dial the
                            // second one.
                            let answers = match request {
                                Request::Open => {
                                    vec![Answer::Current { menu: Menu::App(0), window: game() }]
                                }
                                Request::Show { .. } => {
                                    let (menu, window) = (Menu::App(1), Window::default());
                                    vec![Answer::Done, Answer::Recalled { menu, window }]
                                }
                                _ => vec![Answer::Done],
                            };
                            for answer in answers {
                                other.write(&answer).await.unwrap();
                            }
                            let _ = ask.send(request);
                        }
                    }
                });
                tokio::select! {
                    () = serve => {}
                    _ = ended => {}
                }
            });
        });
        is_ready.recv_timeout(LIMIT).expect("the stand-in does not start");
        Self { asked, end: Some(end), thread: Some(thread) }
    }

    fn asked(&self) -> Vec<Request> {
        self.asked.try_iter().collect()
    }
}

impl Drop for StandIn {
    fn drop(&mut self) {
        drop(self.end.take());
        let _ = self.thread.take().unwrap().join();
    }
}

fn never() -> io::Result<()> {
    panic!("nothing has to be started")
}

/// The function that starts odial, and whether it was called.
fn counted(calls: &Sender<()>, start: impl FnOnce()) -> impl FnOnce() -> io::Result<()> {
    move || {
        calls.send(()).unwrap();
        start();
        Ok(())
    }
}

#[test]
fn a_running_odial_reads_the_file_again() {
    let names = names();
    let [odial, display] = [Program::Odial, Program::Display].map(|p| StandIn::new(&names, p));
    assert_eq!(apply_with(&names, never, LIMIT), Ok(true));
    assert_eq!((odial.asked(), display.asked()), (vec![Request::Reload], vec![Request::Reload]));
}

#[test]
fn what_is_missing_is_started() {
    let names = names();
    let _odial = StandIn::new(&names, Program::Odial);
    let (calls, called) = channel();
    assert_eq!(apply_with(&names, counted(&calls, || {}), LIMIT), Ok(true));
    assert_eq!(called.try_iter().count(), 1, "the display was missing");

    // Now odial itself, which needs a moment.
    let names = self::names();
    let (started, later) = channel();
    let start = || {
        let names = names.clone();
        thread::spawn(move || {
            sleep(Duration::from_millis(200));
            started.send(StandIn::new(&names, Program::Odial)).unwrap();
        });
    };
    assert_eq!(apply_with(&names, counted(&calls, start), LIMIT), Ok(true));
    assert_eq!(called.try_iter().count(), 1);
    let _odial = later.recv_timeout(LIMIT).unwrap();
}

#[test]
fn an_odial_that_does_not_start_is_a_problem() {
    let start = Instant::now();
    let error = apply_with(&names(), || Ok(()), SHORT).unwrap_err();
    assert!(error.contains(r"%LOCALAPPDATA%\odial"), "where the reason is: {error}");
    assert!(start.elapsed() >= SHORT);
    let refuse = || Err(io::Error::new(io::ErrorKind::NotFound, "no such program"));
    let error = apply_with(&names(), refuse, LIMIT).unwrap_err();
    assert!(error.contains("cannot start odial") && error.contains("no such program"), "{error}");
}

#[test]
fn a_draft_gets_to_odial() {
    let names = names();
    let odial = StandIn::new(&names, Program::Odial);
    let mut link = connect_to(names);
    let begins = Current { menu: Menu::App(0), window: game() };
    assert_eq!(link.opened, Some(begins), "what to begin with");
    assert_eq!(odial.asked.recv_timeout(LIMIT), Ok(Request::Open));
    let draft = Draft { text: Some("a file".into()), menu: Menu::App(3) };
    link.drafts.send(Some(draft)).unwrap();
    let shown = Request::Show { text: Some("a file".into()), menu: Menu::App(3) };
    assert_eq!(odial.asked.recv_timeout(LIMIT), Ok(shown));
    let clicked = Current { menu: Menu::App(1), window: Window::default() };
    assert_eq!(link.recalled.blocking_recv(), Some(clicked), "after a click on the dial");
}

#[test]
fn without_odial_the_window_does_not_wait_for_long() {
    let start = Instant::now();
    let link = connect_to(names());
    assert_eq!(link.opened, None);
    assert!(start.elapsed() < Duration::from_secs(2), "{:?}", start.elapsed());
    // A draft is no problem. It may get to an odial that starts later.
    link.drafts.send_replace(Some(Draft { text: None, menu: Menu::Others }));
}

/// The dial has a change before it is saved. Here, odial itself is at the other end.
#[test]
fn odial_previews_a_draft() {
    let menu = |title: &str| {
        format!(
            "[[app]]\nmatch = [\"kate\"]\n[[app.function]]\ntitle = \"{title}\"\n\
             clockwise = {{ scroll = 1 }}\n"
        )
    };
    let setup = Setup::new(Config::parse(&menu("Saved")).unwrap(), (0x2808, 0x0357), true);
    let (_setups, setups) = watch::channel(Arc::new(setup.unwrap()));
    let (_windows, windows) = watch::channel(Active::default());
    let names = names();
    let (serve, serving) = channel();
    let (_end, ended) = oneshot::channel::<()>();
    let served = names.clone();
    thread::spawn(move || {
        let runtime = Builder::new_current_thread().enable_all().build().unwrap();
        runtime.block_on(async {
            let mut odial = Link::listen(&served).unwrap();
            serve.send(odial.serve(setups, windows)).unwrap();
            let _ = ended.await;
        });
    });
    let previews = serving.recv_timeout(LIMIT).unwrap();

    let link = connect_to(names);
    assert_eq!(link.opened, Some(Current::default()), "no app was used");
    let draft = Draft { text: Some(menu("New")), menu: Menu::App(0) };
    link.drafts.send(Some(draft)).unwrap();
    let start = Instant::now();
    loop {
        let shown = previews.borrow().as_ref().and_then(|preview| {
            let apps = &preview.config.as_ref()?.apps;
            Some((preview.menu, apps[0].profile.functions[0].title.clone()))
        });
        if shown == Some((Menu::App(0), "New".into())) {
            break;
        }
        assert!(start.elapsed() < LIMIT, "{shown:?}");
        sleep(Duration::from_millis(5));
    }
}
