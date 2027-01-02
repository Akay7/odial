//! Whether odial may act on Windows, with a pretended computer.

#![cfg(target_os = "windows")]

use std::io;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use odial::config::{Active, Config, Layout, Modifier, Profile};
use odial::daemon::{self, HeldKeys, Inputs, Machine, Presence, Standing, Touches};
use odial::dial::{Dial, Effect};
use odial::light::Lamp;
use odial::setup::Setup;
use odial::touch::{Point, Touch};
use odial::windows::asus::{self, ServiceState};
use odial::windows::presence::{Facts, NOBODY, Station, Watcher, why_away};
use odial::windows::{events, session, window};
use tokio::sync::{Notify, mpsc, watch};
use tokio::time::{Instant, timeout};
use windows::Win32::UI::Accessibility::NotifyWinEvent;
use windows::Win32::UI::WindowsAndMessaging::{
    EVENT_SYSTEM_FOREGROUND, GetDesktopWindow, GetForegroundWindow, OBJID_WINDOW, WM_APP,
    WM_WTSSESSION_CHANGE,
};

const LOCKED: &str = "the screen is locked";
const COVERED: &str = "Windows covers the desktop";
const ELSEWHERE: &str = "another session is at the computer's screen";
const PICTURE: &str = "Windows shows the lock picture";
/// As the PX13 tells it.
const LOCK_APP: &str = r"C:\Windows\SystemApps\Microsoft.LockApp_cw5n1h2txyewy\LockApp.exe";

fn at_the_screen() -> Facts {
    Facts {
        session: 1,
        at_the_screen: 1,
        is_unlocked: true,
        desktop: "Default".into(),
        input_desktop: Some("Default".into()),
        front: Some(r"C:\Program Files\Mozilla Firefox\firefox.exe".into()),
    }
}

#[test]
fn only_an_open_session_at_the_screen_may_act() {
    assert_eq!(why_away(&at_the_screen()), None);
    // Another user, and a remote session, whose number is never that of the screen.
    assert_eq!(why_away(&Facts { at_the_screen: 2, ..at_the_screen() }), Some(ELSEWHERE));
    // While Windows changes from one to the other. No session has this number.
    let nobody = Facts { at_the_screen: NOBODY, ..at_the_screen() };
    assert_eq!(why_away(&nobody), Some("nobody is at the screen"));
    assert_eq!(why_away(&Facts { session: NOBODY, ..nobody }), Some("nobody is at the screen"));
    // Also if Windows does not know.
    assert_eq!(why_away(&Facts { is_unlocked: false, ..at_the_screen() }), Some(LOCKED));
}

#[test]
fn a_covered_desktop_belongs_to_windows() {
    for input in [Some("Winlogon"), Some("Screen-saver"), Some(""), None] {
        let facts = Facts { input_desktop: input.map(Into::into), ..at_the_screen() };
        assert_eq!(why_away(&facts), Some(COVERED), "{input:?}");
    }
    // Windows does not care about case in these names.
    let facts = Facts { input_desktop: Some("default".into()), ..at_the_screen() };
    assert_eq!(why_away(&facts), None);
    // A locked screen has another desktop too, but the lock says more.
    let facts = Facts { is_unlocked: false, input_desktop: None, ..at_the_screen() };
    assert_eq!(why_away(&facts), Some(LOCKED));
}

/// After sleeping, Windows can show it and still say that the screen is not locked.
#[test]
fn the_lock_picture_counts_as_locked() {
    let with = |front: &str| Facts { front: Some(front.into()), ..at_the_screen() };
    // Windows does not care about case in paths, and can be on another drive.
    let small = LOCK_APP.to_lowercase().replace("c:", "d:");
    for picture in [LOCK_APP, &small] {
        assert_eq!(why_away(&with(picture)), Some(PICTURE), "{picture}");
    }
    let others = [
        r"C:\Tools\LockApp.exe",
        r"C:\Windows\SystemApps\Microsoft.LockApp_cw5n1h2txyewy\Other.exe",
        r"C:\Windows\SystemApps\Microsoft.LockApp_cw5n1h2txyewy\More\LockApp.exe",
        "LockApp.exe",
        "",
    ];
    for other in others {
        assert_eq!(why_away(&with(other)), None, "{other}");
    }
    // For a moment while windows change, or if the display is off.
    assert_eq!(why_away(&Facts { front: None, ..at_the_screen() }), None);
    // A lock that Windows knows about says more.
    assert_eq!(why_away(&Facts { is_unlocked: false, ..with(LOCK_APP) }), Some(LOCKED));
}

/// What the computer says, which a test can change.
struct Computer {
    asus: ServiceState,
    facts: Option<Facts>,
    times_asked: usize,
}

#[derive(Clone)]
struct Pretended(Arc<Mutex<Computer>>);

impl Station for Pretended {
    fn dial_of_asus(&mut self) -> io::Result<ServiceState> {
        Ok(self.0.lock().unwrap().asus)
    }

    fn facts(&mut self) -> io::Result<Facts> {
        let mut computer = self.0.lock().unwrap();
        computer.times_asked += 1;
        computer.facts.clone().ok_or_else(|| io::Error::other("no answer"))
    }
}

fn pretend() -> (Pretended, Arc<Notify>, Watcher<Pretended>) {
    let computer =
        Computer { asus: ServiceState::Stopped, facts: Some(at_the_screen()), times_asked: 0 };
    let computer = Pretended(Arc::new(Mutex::new(computer)));
    let news = Arc::new(Notify::new());
    (computer.clone(), news.clone(), Watcher::new(computer, news))
}

fn away(reason: &str) -> Standing {
    Standing::Away(reason.into())
}

#[tokio::test(start_paused = true)]
async fn news_are_noticed_at_once() {
    let (computer, news, mut watcher) = pretend();
    assert_eq!(watcher.check().await.unwrap(), Standing::Here);
    computer.0.lock().unwrap().facts = Some(Facts { is_unlocked: false, ..at_the_screen() });
    // Also if they come while nobody waits.
    news.notify_one();
    let start = Instant::now();
    watcher.changed().await.unwrap();
    assert_eq!(start.elapsed(), Duration::ZERO);
    assert_eq!(watcher.check().await.unwrap(), away(LOCKED));
}

/// Nobody waits for long while the touchpad is used: every touch ends the waiting.
#[tokio::test(start_paused = true)]
async fn without_news_it_is_time_to_ask_after_two_seconds() {
    let (_computer, _news, mut watcher) = pretend();
    for _ in 0..3 {
        let start = Instant::now();
        while timeout(Duration::from_millis(10), watcher.changed()).await.is_err() {
            assert!(start.elapsed() < Duration::from_secs(60), "never");
        }
        let time = start.elapsed().as_millis();
        assert!((1950..=2050).contains(&time), "after {time} ms");
    }
}

/// odial goes on, because it asks again.
#[tokio::test(start_paused = true)]
async fn a_computer_that_does_not_answer_counts_as_away() {
    let (computer, _news, mut watcher) = pretend();
    computer.0.lock().unwrap().facts = None;
    let unknown = away("cannot tell who is at the screen (no answer)");
    // The log has it only once.
    for _ in 0..2 {
        assert_eq!(watcher.check().await.unwrap(), unknown);
    }
    computer.0.lock().unwrap().facts = Some(at_the_screen());
    assert_eq!(watcher.check().await.unwrap(), Standing::Here);
}

/// So locking the screen does not add lines to the log while the dial of ASUS runs.
#[tokio::test(start_paused = true)]
async fn the_dial_of_asus_is_asked_about_first() {
    let (computer, _news, mut watcher) = pretend();
    computer.0.lock().unwrap().asus = ServiceState::Active;
    computer.0.lock().unwrap().facts = None;
    let reason = asus::why_in_the_way(Ok(ServiceState::Active)).unwrap();
    assert_eq!(watcher.check().await.unwrap(), away(&reason));
    assert_eq!(computer.0.lock().unwrap().times_asked, 0);
    computer.0.lock().unwrap().asus = ServiceState::Missing;
    computer.0.lock().unwrap().facts = Some(at_the_screen());
    assert_eq!(watcher.check().await.unwrap(), Standing::Here);
}

/// Wherever the tests run. Only that there is an answer counts.
#[tokio::test]
async fn windows_itself_can_be_asked() {
    let mut computer = session::Computer::new(Arc::new(Notify::new())).unwrap();
    computer.dial_of_asus().unwrap();
    computer.facts().unwrap();
    let mut watcher = odial::windows::presence::connect().await.unwrap();
    watcher.check().await.unwrap();
}

/// Without that, nobody would notice the lock picture.
#[tokio::test]
async fn the_program_in_front_belongs_to_the_facts() {
    let mut computer = session::Computer::new(Arc::new(Notify::new())).unwrap();
    for _ in 0..20 {
        // SAFETY: always allowed.
        let in_front = || unsafe { GetForegroundWindow() };
        let before = in_front();
        let front = computer.facts().unwrap().front;
        let seen = (!before.is_invalid()).then(|| window::read(before));
        // An app from the Store is in a frame of another program, which `read` looks through.
        let is_framed = seen.as_ref().is_some_and(|seen| seen.kind == "ApplicationFrameWindow");
        if in_front() == before && !is_framed {
            let path = seen.map(|seen| seen.executable).filter(|path| !path.is_empty());
            assert_eq!(front, path);
            return;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    eprintln!("skipped: an app from the Store is in front, or the window changes all the time");
}

/// Sent here as Windows does it when the screen is locked or covered.
#[tokio::test]
async fn what_windows_tells_about_the_session_is_news() {
    let news = Arc::new(Notify::new());
    let thread = session::follow(news.clone()).unwrap();
    for message in [WM_WTSSESSION_CHANGE, events::NEWS, WM_WTSSESSION_CHANGE] {
        thread.post(message, 0, 0).unwrap();
        timeout(Duration::from_secs(5), news.notified()).await.expect("no news");
    }
    // Anything else is none. More than once, because a window can really come to the front meanwhile.
    for _ in 0..10 {
        thread.post(WM_APP, 0, 0).unwrap();
        if timeout(Duration::from_millis(200), news.notified()).await.is_err() {
            return;
        }
    }
    panic!("everything is news");
}

/// This is how odial learns at once that the lock picture has come or gone. Otherwise it only knows
/// when it asks again.
#[tokio::test]
async fn another_window_in_front_is_news() {
    let news = Arc::new(Notify::new());
    let _thread = session::follow(news.clone()).unwrap();
    // SAFETY: always allowed. Programs that listen for this look which window is in front, and
    // find the same one as before.
    unsafe {
        NotifyWinEvent(EVENT_SYSTEM_FOREGROUND, GetDesktopWindow(), OBJID_WINDOW.0, 0);
    }
    timeout(Duration::from_secs(5), news.notified()).await.expect("no news");
}

// The dial with all of this

const ICON: Touch = Touch::Down(Point { x: 3900.0, y: 100.0 });
/// Makes a swipe of it.
const MIDDLE: Touch = Touch::Move(Point { x: 2000.0, y: 1500.0 });
const TOP: Touch = Touch::Down(Point { x: 500.0, y: 200.0 });
/// 45 degrees clockwise from `TOP`.
const TURN: Touch = Touch::Move(Point { x: 712.0, y: 288.0 });

struct Script(mpsc::UnboundedReceiver<Touch>);

impl Touches for Script {
    async fn next(&mut self) -> io::Result<Vec<Touch>> {
        self.0.recv().await.map(|touch| vec![touch]).ok_or_else(|| io::Error::other("the end"))
    }
}

type Log = Arc<Mutex<Vec<String>>>;
type SetLight = Box<dyn FnMut(bool) -> io::Result<()> + Send>;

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

/// Writes down what it should do.
struct Recorder(Log, Lamp<SetLight>);

impl Recorder {
    fn note(&self, line: &str) {
        self.0.lock().unwrap().push(line.into());
    }
}

impl Machine for Recorder {
    fn use_profile(&mut self, _: &Arc<Profile>) {}

    fn arrive(&mut self) -> io::Result<()> {
        self.note("arrive");
        self.1.switch(false);
        Ok(())
    }

    fn use_config(&mut self, _: &Config) {}

    fn renew(&mut self) -> io::Result<()> {
        Ok(())
    }

    fn leave(&mut self) -> io::Result<()> {
        Ok(())
    }

    fn perform(&mut self, effect: Effect) -> io::Result<()> {
        match effect {
            Effect::Switch(on) => {
                self.1.switch(on);
                self.note(if on { "on" } else { "off" });
            }
            Effect::HoldPointer(hold) => self.note(if hold { "hold" } else { "release" }),
            Effect::Run(_) => self.note("run"),
            Effect::OpenSettings | Effect::Wheel(_) | Effect::Feedback(_) => {}
        }
        Ok(())
    }

    fn use_front(&mut self, _: bool) {}

    fn use_keys(&mut self, _: bool) {}

    fn is_settings_open(&mut self) -> bool {
        false
    }
}

struct Rig {
    computer: Pretended,
    touches: mpsc::UnboundedSender<Touch>,
    log: Log,
}

impl Rig {
    /// `switch` is the dial in the driver of the touchpad, if that has one.
    fn start(asus: ServiceState, switch: Option<bool>) -> Self {
        let (computer, _, mut watcher) = pretend();
        computer.0.lock().unwrap().asus = asus;
        let config =
            "[[default.function]]\ntitle = \"One\"\nthreshold = 30\nclockwise = { scroll = 1 }\n";
        let config = Config::parse(config).unwrap();
        let layout = Layout {
            icon_width: 250.0,
            icon_height: 250.0,
            center_x: 500.0,
            center_y: 500.0,
            diameter: 900.0,
            button_diameter: 300.0,
        };
        let far_corner = Point { x: 4000.0, y: 2400.0 };
        let profile = Arc::new(config.default.clone());
        let dial = Dial::new(config.settings.clone(), layout, far_corner, profile);
        let switch = watch::channel(switch).1;
        let inputs = Inputs {
            setups: watch::channel(Arc::new(Setup { config, layout, chosen: None })).1,
            windows: watch::channel(Active::default()).1,
            switch: switch.clone(),
        };
        let (touches, script) = mpsc::unbounded_channel();
        let log = Log::default();
        let light = {
            let log = log.clone();
            move |on| {
                log.lock().unwrap().push(format!("light {on}"));
                Ok(())
            }
        };
        let mut machine = Recorder(log.clone(), Lamp::new(Some(Box::new(light)), switch));
        tokio::spawn(async move {
            let mut touches = Script(script);
            let never = std::future::pending();
            daemon::operate(
                inputs,
                dial,
                &mut touches,
                &mut NoKeys,
                &mut watcher,
                &mut machine,
                never,
            )
            .await
        });
        Self { computer, touches, log }
    }

    /// The service starts or stops, which nobody tells.
    fn asus(&self, state: ServiceState) {
        self.computer.0.lock().unwrap().asus = state;
    }

    /// Touches, and waits for so many seconds.
    async fn touch(&self, touch: Touch, seconds: f64) -> Vec<String> {
        self.touches.send(touch).unwrap();
        self.wait(seconds).await
    }

    /// What happened until then.
    async fn wait(&self, seconds: f64) -> Vec<String> {
        tokio::time::sleep(Duration::from_secs_f64(seconds)).await;
        std::mem::take(&mut self.log.lock().unwrap())
    }

    async fn switch_on(&self) {
        self.touch(ICON, 0.1).await;
        assert_eq!(self.touch(MIDDLE, 0.1).await, ["light true", "on"]);
        self.touch(Touch::Up, 0.01).await;
    }
}

#[tokio::test(start_paused = true)]
async fn nothing_happens_if_the_dial_of_asus_runs_from_the_start() {
    for switch in [None, Some(true)] {
        let rig = Rig::start(ServiceState::Active, switch);
        for touch in [ICON, MIDDLE, Touch::Up, TOP, TURN, Touch::Up] {
            assert_eq!(rig.touch(touch, 0.5).await, [""; 0]);
        }
    }
}

#[tokio::test(start_paused = true)]
async fn the_dial_goes_when_that_of_asus_comes() {
    let rig = Rig::start(ServiceState::Stopped, None);
    assert_eq!(rig.wait(0.01).await, ["arrive", "light false"]);
    rig.switch_on().await;
    rig.asus(ServiceState::Active);
    assert_eq!(rig.wait(2.1).await, ["light false", "off"]);
    assert_eq!(rig.touch(TOP, 60.0).await, [""; 0]);

    // The driver switches the light, so it is not for odial.
    let rig = Rig::start(ServiceState::Missing, Some(true));
    assert_eq!(rig.wait(0.01).await, ["arrive", "on"]);
    rig.asus(ServiceState::Active);
    assert_eq!(rig.wait(2.1).await, ["off"]);
}

#[tokio::test(start_paused = true)]
async fn a_touch_before_the_service_was_noticed_does_nothing() {
    let rig = Rig::start(ServiceState::Stopped, None);
    rig.wait(0.01).await;
    rig.switch_on().await;
    rig.asus(ServiceState::Active);
    // Letting go of what was not held is harmless.
    assert_eq!(rig.touch(TOP, 0.01).await, ["release", "light false", "off"]);
    assert_eq!(rig.touch(TURN, 0.01).await, [""; 0]);
}

#[tokio::test(start_paused = true)]
async fn the_dial_works_once_that_of_asus_has_stopped() {
    let rig = Rig::start(ServiceState::Active, None);
    rig.wait(10.0).await;
    rig.asus(ServiceState::Stopped);
    assert_eq!(rig.wait(2.1).await, ["arrive", "light false"]);
    // A swipe towards the centre of the touchpad.
    assert_eq!(rig.touch(ICON, 0.1).await, [""; 0]);
    let to = Touch::Move(Point { x: 3000.0, y: 620.0 });
    assert_eq!(rig.touch(to, 0.1).await, ["light true", "on"]);
    rig.touch(Touch::Up, 0.01).await;
    assert_eq!(rig.touch(TOP, 0.01).await, ["hold"]);
    assert_eq!(rig.touch(TURN, 0.01).await, ["run"]);

    // With a driver that has a dial, odial has it at once.
    let rig = Rig::start(ServiceState::Active, Some(true));
    rig.wait(10.0).await;
    rig.asus(ServiceState::Stopped);
    assert_eq!(rig.wait(2.1).await, ["arrive", "on"]);
}
