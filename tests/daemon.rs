use std::io;
use std::path::Path;
use std::process::{Command, Output};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use odial::config::{Action, Config, Layout, Profile, Window};
use odial::daemon::{self, Machine, Touches};
use odial::dial::{Dial, Effect};
use odial::touch::{Point, Touch};
use tokio::sync::{mpsc, oneshot, watch};

const CONFIG: &str = r#"
[[default.function]]
title = "Scroll"
threshold = 30
clockwise = { scroll = 1 }

[[app]]
match = ["kate"]
[[app.function]]
title = "Undo"
threshold = 30
clockwise = { scroll = 2 }
"#;

const LAYOUT: Layout = Layout {
    icon_width: 250.0,
    icon_height: 250.0,
    center_x: 500.0,
    center_y: 500.0,
    diameter: 900.0,
    button_diameter: 300.0,
};

const ICON: Touch = Touch::Down(Point { x: 3900.0, y: 100.0 });
const TOP: Touch = Touch::Down(Point { x: 500.0, y: 200.0 });
/// 45 degrees clockwise from `TOP`.
const TURN: Touch = Touch::Move(Point { x: 712.0, y: 288.0 });

struct Script(mpsc::UnboundedReceiver<io::Result<Vec<Touch>>>);

impl Touches for Script {
    async fn next(&mut self) -> io::Result<Vec<Touch>> {
        match self.0.recv().await {
            Some(touches) => touches,
            None => std::future::pending().await,
        }
    }
}

#[derive(Clone, Default)]
struct Recorder {
    log: Arc<Mutex<Vec<String>>>,
    broken: bool,
}

impl Machine for Recorder {
    fn use_profile(&mut self, profile: &Arc<Profile>) {
        self.log.lock().unwrap().push(format!("profile {}", profile.functions[0].title));
    }

    fn perform(&mut self, effect: Effect) -> io::Result<()> {
        let mut log = self.log.lock().unwrap();
        match effect {
            Effect::Switch(on) => log.push(format!("switch {on}")),
            Effect::HoldPointer(hold) => log.push(format!("hold {hold}")),
            Effect::Run(Action::Scroll(_)) if self.broken => return Err(io::Error::other("gone")),
            Effect::Run(Action::Scroll(steps)) => log.push(format!("scroll {steps}")),
            _ => {}
        }
        Ok(())
    }
}

struct Rig {
    touches: mpsc::UnboundedSender<io::Result<Vec<Touch>>>,
    windows: watch::Sender<Window>,
    stop: oneshot::Sender<()>,
    log: Arc<Mutex<Vec<String>>>,
    task: tokio::task::JoinHandle<io::Result<()>>,
}

impl Rig {
    fn start(broken: bool) -> Self {
        let config = Config::parse(CONFIG).unwrap();
        let (touches, script) = mpsc::unbounded_channel();
        let (windows, window) = watch::channel(Window::default());
        let (stop, stopped) = oneshot::channel::<()>();
        let mut machine = Recorder { broken, ..Default::default() };
        let log = machine.log.clone();
        let task = tokio::spawn(async move {
            let profile = Arc::new(config.default.clone());
            let dial = Dial::new(config.settings.clone(), LAYOUT, 4000.0, profile);
            let stop = async { drop(stopped.await) };
            daemon::operate(&config, dial, &mut Script(script), window, &mut machine, stop).await
        });
        Self { touches, windows, stop, log, task }
    }

    /// Sends touches and lets a little (paused) time pass, so that they are handled.
    async fn touch(&self, touches: &[Touch]) {
        self.touches.send(Ok(touches.to_vec())).unwrap();
        self.wait(0.01).await;
    }

    async fn wait(&self, seconds: f64) {
        tokio::time::sleep(Duration::from_secs_f64(seconds)).await;
    }

    async fn switch_on(&self) {
        self.touch(&[ICON]).await;
        self.wait(1.0).await;
        self.touch(&[Touch::Up]).await;
        assert_eq!(self.take_log(), ["profile Scroll", "switch true"]);
    }

    fn take_log(&self) -> Vec<String> {
        std::mem::take(&mut self.log.lock().unwrap())
    }
}

#[tokio::test(start_paused = true)]
async fn time_alone_switches_the_dial() {
    let rig = Rig::start(false);
    rig.touch(&[ICON]).await;
    rig.wait(0.9).await;
    assert_eq!(rig.take_log(), ["profile Scroll"]);
    rig.wait(0.1).await;
    assert_eq!(rig.take_log(), ["switch true"]);
    rig.touch(&[Touch::Up]).await;
    rig.wait(119.0).await;
    assert!(rig.take_log().is_empty());
    rig.wait(1.1).await;
    assert_eq!(rig.take_log(), ["switch false"]);
}

#[tokio::test(start_paused = true)]
async fn effects_are_carried_out_in_order() {
    let rig = Rig::start(false);
    rig.switch_on().await;
    rig.touch(&[TOP, TURN, Touch::Up]).await;
    assert_eq!(rig.take_log(), ["hold true", "scroll 1", "hold false"]);
}

#[tokio::test(start_paused = true)]
async fn the_functions_follow_the_window() {
    let rig = Rig::start(false);
    rig.switch_on().await;
    rig.windows.send_replace(Window { class: "org.kde.kate".into(), ..Default::default() });
    rig.wait(0.01).await;
    rig.touch(&[TOP, TURN, Touch::Up]).await;
    assert_eq!(rig.take_log(), ["profile Undo", "hold true", "scroll 2", "hold false"]);
    rig.windows.send_modify(|window| window.title = "other file".into());
    rig.wait(0.01).await;
    assert!(rig.take_log().is_empty(), "the same functions are not announced again");
}

#[tokio::test(start_paused = true)]
async fn the_dial_works_on_when_window_tracking_ends() {
    let rig = Rig::start(false);
    rig.switch_on().await;
    let Rig { touches, windows, stop: _stop, log, task: _task } = rig;
    drop(windows);
    touches.send(Ok(vec![TOP, TURN])).unwrap();
    tokio::time::sleep(Duration::from_millis(10)).await;
    assert_eq!(*log.lock().unwrap(), ["hold true", "scroll 1"]);
}

#[tokio::test(start_paused = true)]
async fn stopping_releases_everything() {
    let rig = Rig::start(false);
    rig.switch_on().await;
    rig.touch(&[TOP]).await;
    rig.take_log();
    rig.stop.send(()).unwrap();
    rig.task.await.unwrap().unwrap();
    assert_eq!(*rig.log.lock().unwrap(), ["hold false", "switch false"]);
}

#[tokio::test(start_paused = true)]
async fn losing_the_touchpad_releases_everything_and_is_an_error() {
    let rig = Rig::start(false);
    rig.switch_on().await;
    rig.touch(&[TOP]).await;
    rig.take_log();
    rig.touches.send(Err(io::Error::other("unplugged"))).unwrap();
    assert_eq!(rig.task.await.unwrap().unwrap_err().to_string(), "unplugged");
    assert_eq!(*rig.log.lock().unwrap(), ["hold false", "switch false"]);
}

#[tokio::test(start_paused = true)]
async fn losing_the_output_releases_everything_and_is_an_error() {
    let rig = Rig::start(true);
    rig.switch_on().await;
    rig.touch(&[TOP, TURN]).await;
    assert_eq!(rig.task.await.unwrap().unwrap_err().to_string(), "gone");
    assert_eq!(*rig.log.lock().unwrap(), ["hold true", "hold false", "switch false"]);
}

#[tokio::test(start_paused = true)]
async fn one_failed_effect_does_not_stop_the_others() {
    let rig = Rig::start(true);
    rig.switch_on().await;
    rig.touch(&[TOP, TURN, Touch::Up]).await;
    assert!(rig.task.await.unwrap().is_err());
    assert_eq!(*rig.log.lock().unwrap(), ["hold true", "hold false", "switch false"]);
}

// Command line

fn odial(home: &Path, arguments: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_odial"))
        .args(arguments)
        .env_clear()
        .env("HOME", home)
        .output()
        .unwrap()
}

#[test]
fn check_accepts_defaults_and_the_users_file() {
    let home = tempfile::tempdir().unwrap();
    assert!(odial(home.path(), &["--check"]).status.success());

    let directory = home.path().join(".config/odial");
    std::fs::create_dir_all(&directory).unwrap();
    std::fs::write(directory.join("config.toml"), "[settings]\nthreshold = 0").unwrap();
    let output = odial(home.path(), &["--check"]);
    let message = String::from_utf8_lossy(&output.stderr).into_owned();
    assert_eq!(output.status.code(), Some(2));
    assert!(message.contains("config.toml") && message.contains("threshold"), "{message}");
}

#[test]
fn check_rejects_a_missing_named_file() {
    let home = tempfile::tempdir().unwrap();
    let output = odial(home.path(), &["--check", "--config", "/nonexistent/my.toml"]);
    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains("/nonexistent/my.toml"));
}
