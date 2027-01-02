use std::io;
use std::path::Path;
use std::process::{Command, Output};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use odial::config::{Action, Active, Config, Layout, Menu, Modifier, Profile, Window};
use odial::daemon::{self, HeldKeys, Inputs, Machine, Presence, Standing, Touches};
use odial::dial::{Dial, Effect, Feedback, Grip};
use odial::light::Lamp;
use odial::setup::Setup;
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
/// Towards the centre of the touchpad.
const SWIPE: [Touch; 3] = [ICON, Touch::Move(Point { x: 2000.0, y: 1500.0 }), Touch::Up];
const BUTTON: Touch = Touch::Down(Point { x: 500.0, y: 500.0 });
const TOP: Touch = Touch::Down(Point { x: 500.0, y: 200.0 });
const CENTRE: Touch = Touch::Down(Point { x: 500.0, y: 500.0 });
/// 45 degrees clockwise from `TOP`.
const TURN: Touch = Touch::Move(Point { x: 712.0, y: 288.0 });

fn setup(text: &str) -> Arc<Setup> {
    Arc::new(Setup { config: Config::parse(text).unwrap(), layout: LAYOUT, chosen: None })
}

fn window(class: &str, is_settings: bool) -> Active {
    let window = Window { class: class.into(), ..Default::default() };
    Active { window, is_settings, are_settings_hidden: false }
}

fn standing(at_the_screen: bool) -> Standing {
    if at_the_screen { Standing::Here } else { away("someone else is at the screen") }
}

fn away(reason: &str) -> Standing {
    Standing::Away(reason.into())
}

struct Script(mpsc::UnboundedReceiver<io::Result<Vec<Touch>>>);

impl Touches for Script {
    async fn next(&mut self) -> io::Result<Vec<Touch>> {
        match self.0.recv().await {
            Some(touches) => touches,
            None => std::future::pending().await,
        }
    }
}

/// Who is at the screen, and the news about it, which can be late.
struct Seat {
    standing: Arc<Mutex<Standing>>,
    news: mpsc::UnboundedReceiver<()>,
}

impl Presence for Seat {
    async fn changed(&mut self) -> io::Result<()> {
        self.news.recv().await.ok_or_else(|| io::Error::other("nobody knows"))
    }

    async fn check(&mut self) -> io::Result<Standing> {
        Ok(self.standing.lock().unwrap().clone())
    }
}

/// A keyboard, as far as odial may ask about it.
#[derive(Default)]
struct Keyboard {
    held: Option<Modifier>,
    /// How often odial has asked.
    asked: usize,
    /// How often odial has begun to wait for news.
    waited: usize,
    /// What odial has said about its need for keys.
    needs: Vec<bool>,
    /// Whether the desktop tells keys.
    are_told: bool,
}

struct Keys {
    keyboard: Arc<Mutex<Keyboard>>,
    news: mpsc::UnboundedReceiver<()>,
}

impl HeldKeys for Keys {
    fn need(&mut self, needed: bool) {
        self.keyboard.lock().unwrap().needs.push(needed);
    }

    fn are_told(&self) -> bool {
        self.keyboard.lock().unwrap().are_told
    }

    fn held(&mut self) -> Option<Modifier> {
        let mut keyboard = self.keyboard.lock().unwrap();
        assert_eq!(keyboard.needs.last(), Some(&true), "no function has a key");
        keyboard.asked += 1;
        keyboard.held
    }

    async fn changed(&mut self) {
        self.keyboard.lock().unwrap().waited += 1;
        match self.news.recv().await {
            Some(()) => {}
            None => std::future::pending().await,
        }
    }
}

type SetLight = Box<dyn FnMut(bool) -> io::Result<()> + Send>;

#[derive(Default)]
struct Recorder {
    log: Arc<Mutex<Vec<String>>>,
    /// Only for the tests that are about it.
    light: Option<Lamp<SetLight>>,
    arrivals: Arc<AtomicUsize>,
    settings_open: Arc<AtomicBool>,
    fronts: Arc<Mutex<Vec<bool>>>,
    /// What was in the log when the user left.
    left: Arc<Mutex<Vec<String>>>,
    broken: bool,
    /// Also logs that the dial opens. Otherwise, touches of the dial would log it, too.
    tells_opening: bool,
}

impl Machine for Recorder {
    fn use_profile(&mut self, profile: &Arc<Profile>) {
        self.log.lock().unwrap().push(format!("profile {}", profile.functions[0].title));
    }

    fn use_config(&mut self, config: &Config) {
        self.log.lock().unwrap().push(format!("slices {}", config.settings.menu_slices));
    }

    fn renew(&mut self) -> io::Result<()> {
        assert_ne!(self.arrivals.load(Ordering::Relaxed), 0, "renewed before arriving");
        self.log.lock().unwrap().push("renew".into());
        Ok(())
    }

    fn arrive(&mut self) -> io::Result<()> {
        self.arrivals.fetch_add(1, Ordering::Relaxed);
        self.switch_light(false);
        Ok(())
    }

    fn leave(&mut self) -> io::Result<()> {
        *self.left.lock().unwrap() = self.log.lock().unwrap().clone();
        Ok(())
    }

    fn perform(&mut self, effect: Effect) -> io::Result<()> {
        assert_ne!(self.arrivals.load(Ordering::Relaxed), 0, "{effect:?} before arriving");
        if let Effect::Switch(on) = effect {
            self.switch_light(on);
        }
        let mut log = self.log.lock().unwrap();
        match effect {
            Effect::Switch(on) => log.push(format!("switch {on}")),
            Effect::HoldPointer(hold) => log.push(format!("hold {hold}")),
            Effect::Run(Action::Scroll(_)) if self.broken => return Err(io::Error::other("gone")),
            Effect::Run(Action::Scroll(steps)) => log.push(format!("scroll {steps}")),
            Effect::Feedback(Feedback::Closed) => log.push("closed".into()),
            Effect::Feedback(Feedback::Quick(index)) => log.push(format!("quick {index}")),
            Effect::Feedback(Feedback::View { selected: None, .. }) if self.tells_opening => {
                log.push("opened".into());
            }
            Effect::OpenSettings => log.push("settings".into()),
            Effect::Wheel(Grip::Open(wheel)) => log.push(format!("open {}", wheel.hold.name())),
            Effect::Wheel(Grip::Point(degrees)) => log.push(format!("point {degrees}")),
            Effect::Wheel(Grip::Close) => log.push("release".into()),
            _ => {}
        }
        Ok(())
    }

    fn use_front(&mut self, is_settings: bool) {
        self.fronts.lock().unwrap().push(is_settings);
    }

    fn use_keys(&mut self, are_told: bool) {
        self.log.lock().unwrap().push(format!("keys {are_told}"));
    }

    fn is_settings_open(&mut self) -> bool {
        self.settings_open.load(Ordering::Relaxed)
    }
}

impl Recorder {
    fn switch_light(&mut self, on: bool) {
        if let Some(light) = &mut self.light {
            light.switch(on);
        }
    }
}

struct Rig {
    touches: mpsc::UnboundedSender<io::Result<Vec<Touch>>>,
    windows: watch::Sender<Active>,
    setups: watch::Sender<Arc<Setup>>,
    /// What the driver of the touchpad says, if it switches the dial.
    switch: watch::Sender<Option<bool>>,
    standing: Arc<Mutex<Standing>>,
    news: mpsc::UnboundedSender<()>,
    keyboard: Arc<Mutex<Keyboard>>,
    key_news: mpsc::UnboundedSender<()>,
    arrivals: Arc<AtomicUsize>,
    settings_open: Arc<AtomicBool>,
    left: Arc<Mutex<Vec<String>>>,
    fronts: Arc<Mutex<Vec<bool>>>,
    stop: oneshot::Sender<()>,
    log: Arc<Mutex<Vec<String>>>,
    task: tokio::task::JoinHandle<io::Result<()>>,
}

impl Rig {
    fn start(broken: bool) -> Self {
        Self::start_at(broken, true)
    }

    fn start_at(broken: bool, at_the_screen: bool) -> Self {
        Self::start_in(Active::default(), broken, at_the_screen)
    }

    fn start_in(active: Active, broken: bool, at_the_screen: bool) -> Self {
        let machine = Recorder { broken, ..Default::default() };
        Self::start_as(standing(at_the_screen), active, watch::channel(None), machine)
    }

    /// With a light, and a driver that may switch it together with its own dial.
    fn with_driver(standing: Standing, switch: Option<bool>) -> Self {
        let (switch, switched) = watch::channel(switch);
        let mut machine = Recorder { tells_opening: true, ..Default::default() };
        let log = machine.log.clone();
        let set = move |on| {
            log.lock().unwrap().push(format!("light {on}"));
            Ok(())
        };
        machine.light = Some(Lamp::new(Some(Box::new(set)), switched.clone()));
        Self::start_as(standing, Active::default(), (switch, switched), machine)
    }

    fn start_as(
        standing: Standing,
        active: Active,
        (switch, switched): (watch::Sender<Option<bool>>, watch::Receiver<Option<bool>>),
        mut machine: Recorder,
    ) -> Self {
        let setup = setup(&format!("[settings]\nidle_timeout = 120\n{CONFIG}"));
        let config = setup.config.clone();
        let (setups, setup) = watch::channel(setup);
        let (touches, script) = mpsc::unbounded_channel();
        let (windows, active) = watch::channel(active);
        let standing = Arc::new(Mutex::new(standing));
        let (news, receiver) = mpsc::unbounded_channel();
        let mut seat = Seat { standing: standing.clone(), news: receiver };
        let (key_news, receiver) = mpsc::unbounded_channel();
        let keyboard = Arc::<Mutex<Keyboard>>::default();
        let mut keys = Keys { keyboard: keyboard.clone(), news: receiver };
        let (stop, stopped) = oneshot::channel::<()>();
        let (log, arrivals) = (machine.log.clone(), machine.arrivals.clone());
        let settings_open = machine.settings_open.clone();
        let fronts = machine.fronts.clone();
        let left = machine.left.clone();
        let task = tokio::spawn(async move {
            let profile = Arc::new(config.default.clone());
            let dial =
                Dial::new(config.settings.clone(), LAYOUT, Point { x: 4000.0, y: 2400.0 }, profile);
            let stop = async { drop(stopped.await) };
            let inputs = Inputs { setups: setup, windows: active, switch: switched };
            let mut touches = Script(script);
            daemon::operate(inputs, dial, &mut touches, &mut keys, &mut seat, &mut machine, stop)
                .await
        });
        Self {
            touches,
            windows,
            setups,
            switch,
            standing,
            news,
            keyboard,
            key_news,
            arrivals,
            settings_open,
            fronts,
            left,
            stop,
            log,
            task,
        }
    }

    /// Another user, or ours again. The news follows with `announce`.
    fn at_the_screen(&self, present: bool) {
        self.stand(standing(present));
    }

    fn stand(&self, standing: Standing) {
        *self.standing.lock().unwrap() = standing;
    }

    /// The driver of the touchpad has switched its dial, or no longer has one.
    async fn driver(&self, switch: Option<bool>) {
        self.switch.send_replace(switch);
        self.wait(0.01).await;
    }

    /// Holds or releases a key. Nobody tells odial.
    fn hold(&self, key: Option<Modifier>) {
        self.keyboard.lock().unwrap().held = key;
    }

    /// The same, and somebody does.
    async fn hold_with_news(&self, key: Option<Modifier>) {
        self.hold(key);
        self.key_news.send(()).unwrap();
        self.wait(0.01).await;
    }

    fn asked(&self) -> usize {
        self.keyboard.lock().unwrap().asked
    }

    /// The dial is on and closed, and has a function for Shift.
    async fn with_key() -> Self {
        let rig = Self::start(false);
        rig.switch_on().await;
        rig.reload(&with_key("default")).await;
        rig.take_log();
        rig
    }

    async fn announce(&self) {
        self.news.send(()).unwrap();
        self.wait(0.01).await;
    }

    /// Minimises the settings, or shows them again.
    async fn hide_settings(&self, hide: bool) {
        self.windows.send_modify(|active| active.are_settings_hidden = hide);
        self.wait(0.01).await;
    }

    async fn reload(&self, text: &str) {
        self.setups.send_replace(setup(text));
        self.wait(0.01).await;
    }

    fn arrivals(&self) -> usize {
        self.arrivals.load(Ordering::Relaxed)
    }

    /// Sends touches and lets a little (paused) time pass, so that they are handled.
    async fn touch(&self, touches: &[Touch]) {
        self.touches.send(Ok(touches.to_vec())).unwrap();
        self.wait(0.01).await;
    }

    async fn wait(&self, seconds: f64) {
        tokio::time::sleep(Duration::from_secs_f64(seconds)).await;
    }

    /// And closes the dial that the swipe has opened.
    async fn switch_on(&self) {
        self.touch(&SWIPE).await;
        assert_eq!(self.take_log(), ["profile Scroll", "switch true"]);
        self.touch(&[BUTTON, Touch::Up]).await;
        assert_eq!(self.take_log(), ["hold true", "closed", "hold false"]);
    }

    fn take_log(&self) -> Vec<String> {
        std::mem::take(&mut self.log.lock().unwrap())
    }
}

#[tokio::test(start_paused = true)]
async fn time_alone_hides_the_dial_and_switches_it_off() {
    let rig = Rig::start(false);
    rig.touch(&SWIPE).await;
    rig.wait(4.9).await;
    assert_eq!(rig.take_log(), ["profile Scroll", "switch true"]);
    rig.wait(0.2).await;
    assert_eq!(rig.take_log(), ["closed"]);
    rig.wait(114.0).await;
    assert!(rig.take_log().is_empty());
    rig.wait(1.0).await;
    assert_eq!(rig.take_log(), ["switch false"]);
}

#[tokio::test(start_paused = true)]
async fn time_alone_opens_the_settings_for_a_held_centre() {
    let rig = Rig::start(false);
    rig.switch_on().await;
    rig.touch(&[CENTRE]).await;
    rig.wait(0.9).await;
    assert_eq!(rig.take_log(), ["hold true"]);
    rig.wait(0.1).await;
    assert_eq!(rig.take_log(), ["settings"]);
    rig.touch(&[Touch::Up]).await;
    assert_eq!(rig.take_log(), ["hold false"]);
}

#[tokio::test(start_paused = true)]
async fn the_settings_of_an_absent_user_do_not_open() {
    let rig = Rig::start(false);
    rig.switch_on().await;
    rig.touch(&[CENTRE]).await;
    rig.at_the_screen(false);
    rig.wait(2.0).await;
    assert!(!rig.take_log().contains(&"settings".into()));
}

#[tokio::test(start_paused = true)]
async fn it_is_only_told_when_the_settings_come_to_the_front_or_leave_it() {
    let rig = Rig::start(false);
    rig.wait(0.01).await;
    assert!(rig.fronts.lock().unwrap().is_empty(), "the desktop has not told anything");
    for active in [
        window("kate", false),
        window("firefox", false),
        window("firefox", true),
        window("firefox", false),
    ] {
        rig.windows.send_replace(active);
        rig.wait(0.01).await;
    }
    assert_eq!(*rig.fronts.lock().unwrap(), [false, true, false]);

    let rig = Rig::start_in(window("kate", false), false, true);
    rig.wait(0.01).await;
    assert_eq!(*rig.fronts.lock().unwrap(), [false], "it was known before the start");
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
    rig.windows.send_replace(window("org.kde.kate", false));
    rig.wait(0.01).await;
    rig.touch(&[TOP, TURN, Touch::Up]).await;
    assert_eq!(rig.take_log(), ["profile Undo", "hold true", "scroll 2", "hold false"]);
    rig.windows.send_modify(|active| active.window.title = "other file".into());
    rig.wait(0.01).await;
    assert!(rig.take_log().is_empty(), "the same functions are not announced again");
}

#[tokio::test(start_paused = true)]
async fn the_dial_has_the_menu_that_is_chosen_in_the_settings() {
    let rig = Rig::start(false);
    let choose = async |menu| {
        let setup = Setup { chosen: Some(menu), ..(*setup(CONFIG)).clone() };
        rig.setups.send_replace(Arc::new(setup));
        rig.wait(0.01).await;
    };
    let profiles = || {
        let log = rig.take_log();
        log.into_iter().filter(|line| line.starts_with("profile")).collect::<Vec<_>>()
    };
    rig.switch_on().await;
    choose(Menu::App(0)).await;
    assert_eq!(profiles(), [""; 0], "the settings are not active yet");
    rig.windows.send_replace(window("firefox", true));
    rig.wait(0.01).await;
    assert_eq!(profiles(), ["profile Undo"]);
    choose(Menu::Others).await;
    assert_eq!(profiles(), ["profile Scroll"]);
    rig.windows.send_replace(window("org.kde.kate", false));
    rig.wait(0.01).await;
    assert_eq!(profiles(), ["profile Undo"], "back at work");
    rig.windows.send_replace(window("org.kde.kate", true));
    rig.wait(0.01).await;
    assert_eq!(profiles(), ["profile Scroll"], "back in the settings");
    choose(Menu::App(7)).await;
    assert_eq!(profiles(), [""; 0], "an app that is not there has the menu for all others");
    rig.setups.send_replace(setup(CONFIG));
    rig.wait(0.01).await;
    assert_eq!(profiles(), ["profile Undo"], "without a preview, that of the window before");
}

#[tokio::test(start_paused = true)]
async fn the_dial_works_on_when_window_tracking_ends() {
    let rig = Rig::start(false);
    rig.switch_on().await;
    let Rig { touches, windows, stop: _stop, log, task: _task, news: _news, .. } = rig;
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

#[tokio::test(start_paused = true)]
async fn another_user_at_the_screen_pauses_the_dial() {
    let rig = Rig::start(false);
    rig.switch_on().await;
    rig.touch(&[TOP]).await;
    rig.take_log();
    rig.at_the_screen(false);
    rig.announce().await;
    assert_eq!(rig.take_log(), ["hold false", "switch false"]);

    // Neither what the other user does nor time has an effect.
    rig.touch(&[TURN, Touch::Up]).await;
    rig.touch(&SWIPE).await;
    rig.touch(&SWIPE[..1]).await;
    rig.wait(500.0).await;
    assert!(rig.take_log().is_empty());

    // A finger that is still down belongs to the other user's touch.
    rig.at_the_screen(true);
    rig.announce().await;
    rig.touch(&SWIPE[1..]).await;
    assert!(rig.take_log().is_empty());
    assert_eq!(rig.arrivals(), 2);
    rig.touch(&SWIPE).await;
    assert_eq!(rig.take_log(), ["switch true"]);
}

/// A user can stop their odial, let someone else come to the screen and let it go on. It then
/// sees that person's touches before the news that its user has left.
#[tokio::test(start_paused = true)]
async fn touches_before_late_news_do_nothing() {
    let rig = Rig::start(false);
    rig.switch_on().await;
    rig.at_the_screen(false);
    rig.touch(&[TOP, TURN, Touch::Up]).await;
    assert_eq!(rig.take_log(), ["hold false", "switch false"]);
    rig.touch(&SWIPE).await;
    rig.wait(5.0).await;
    rig.announce().await;
    assert!(rig.take_log().is_empty());
}

#[tokio::test(start_paused = true)]
async fn a_swipe_before_late_news_does_nothing() {
    let rig = Rig::start(false);
    rig.wait(0.01).await;
    rig.take_log();
    rig.touch(&SWIPE[..1]).await;
    rig.at_the_screen(false);
    rig.touch(&SWIPE[1..]).await;
    assert!(!rig.take_log().contains(&"switch true".to_owned()));
}

/// What the dial gives back must not get lost with the rest.
#[tokio::test(start_paused = true)]
async fn the_light_goes_off_when_the_user_left_at_that_moment() {
    let rig = Rig::start(false);
    rig.switch_on().await;
    rig.at_the_screen(false);
    rig.wait(130.0).await;
    assert_eq!(rig.take_log(), ["switch false"]);
}

#[tokio::test(start_paused = true)]
async fn a_dial_started_for_an_absent_user_does_nothing() {
    let rig = Rig::start_at(false, false);
    rig.touch(&SWIPE).await;
    rig.touch(&[TOP, TURN, Touch::Up]).await;
    assert_eq!(rig.take_log(), ["profile Scroll"]);
    assert_eq!(rig.arrivals(), 0);
    rig.at_the_screen(true);
    rig.announce().await;
    assert_eq!(rig.arrivals(), 1);
}

#[tokio::test(start_paused = true)]
async fn not_knowing_who_is_at_the_screen_ends_the_dial() {
    let rig = Rig::start(false);
    rig.switch_on().await;
    drop(rig.news);
    let ended = tokio::time::timeout(Duration::from_secs(10), rig.task).await.expect("goes on");
    assert_eq!(ended.unwrap().unwrap_err().to_string(), "nobody knows");
    assert_eq!(*rig.log.lock().unwrap(), ["switch false"]);
}

#[tokio::test(start_paused = true)]
async fn a_reload_changes_the_functions_and_leaves_the_dial_on() {
    let rig = Rig::start(false);
    rig.switch_on().await;
    rig.reload(&CONFIG.replace("Scroll", "New").replace("scroll = 1", "scroll = 5")).await;
    assert_eq!(rig.take_log(), ["slices 4", "profile New", "renew"]);
    rig.touch(&[TOP, TURN, Touch::Up]).await;
    assert_eq!(rig.take_log(), ["hold true", "scroll 5", "hold false"]);
}

#[tokio::test(start_paused = true)]
async fn a_reload_for_another_application_does_not_interrupt_a_turn() {
    let rig = Rig::start(false);
    rig.switch_on().await;
    rig.touch(&[TOP]).await;
    rig.take_log();
    rig.reload(&CONFIG.replace("scroll = 2", "scroll = 6")).await;
    assert_eq!(rig.take_log(), ["slices 4", "renew"]);
    rig.touch(&[TURN, Touch::Up]).await;
    assert_eq!(rig.take_log(), ["scroll 1", "hold false"]);
    rig.windows.send_replace(window("org.kde.kate", false));
    rig.wait(0.01).await;
    rig.touch(&[TOP, TURN, Touch::Up]).await;
    assert_eq!(rig.take_log(), ["profile Undo", "hold true", "scroll 6", "hold false"]);
}

#[tokio::test(start_paused = true)]
async fn a_reload_changes_the_settings() {
    let rig = Rig::start(false);
    rig.switch_on().await;
    rig.reload(&format!("[settings]\nidle_timeout = 10\nmenu_slices = 6\n{CONFIG}")).await;
    assert_eq!(rig.take_log(), ["slices 6", "renew"]);
    rig.wait(10.0).await;
    assert_eq!(rig.take_log(), ["switch false"]);
}

/// Before the dial has run for the first time, so its settings and keys are still the old ones.
#[tokio::test(start_paused = true)]
async fn a_reload_during_the_start_is_used_completely() {
    let rig = Rig::start(false);
    let text = CONFIG.replace("Scroll", "New");
    rig.reload(&format!("[settings]\nidle_timeout = 10\nmenu_slices = 6\n{text}")).await;
    assert_eq!(rig.take_log(), ["profile New", "slices 6", "renew"]);
    rig.touch(&SWIPE).await;
    assert_eq!(rig.take_log(), ["switch true"]);
    rig.wait(10.0).await;
    assert_eq!(rig.take_log(), ["closed", "switch false"]);
}

/// Also if the news that the user has left is late.
#[tokio::test(start_paused = true)]
async fn a_reload_touches_no_device_while_another_user_is_at_the_screen() {
    let rig = Rig::start(false);
    rig.wait(0.01).await;
    rig.take_log();
    rig.at_the_screen(false);
    rig.reload(&CONFIG.replace("scroll = 1", "scroll = 5")).await;
    assert_eq!(rig.take_log(), ["slices 4", "profile Scroll"]);
    assert_eq!(rig.arrivals(), 1);
    rig.at_the_screen(true);
    rig.announce().await;
    assert_eq!(rig.arrivals(), 2);
    assert!(rig.take_log().is_empty(), "arriving is enough");
}

#[tokio::test(start_paused = true)]
async fn the_dial_works_on_when_nobody_can_reload_any_more() {
    let rig = Rig::start(false);
    rig.switch_on().await;
    let Rig { touches, windows: _windows, setups, stop: _stop, log, news: _news, .. } = rig;
    drop(setups);
    touches.send(Ok(vec![TOP, TURN])).unwrap();
    tokio::time::sleep(Duration::from_millis(10)).await;
    assert_eq!(*log.lock().unwrap(), ["hold true", "scroll 1"]);
}

#[tokio::test(start_paused = true)]
async fn the_dial_stays_while_the_settings_are_open() {
    let rig = Rig::start(false);
    rig.switch_on().await;
    rig.touch(&[TOP, Touch::Up]).await;
    rig.take_log();
    rig.settings_open.store(true, Ordering::Relaxed);
    rig.wait(600.0).await;
    assert!(rig.take_log().is_empty());

    rig.settings_open.store(false, Ordering::Relaxed);
    rig.wait(5.1).await;
    assert_eq!(rig.take_log(), ["closed"]);
    rig.wait(120.0).await;
    assert_eq!(rig.take_log(), ["switch false"]);
}

#[tokio::test(start_paused = true)]
async fn the_dial_goes_as_usual_while_the_settings_are_hidden() {
    let rig = Rig::start(false);
    rig.switch_on().await;
    rig.touch(&[TOP, Touch::Up]).await;
    rig.settings_open.store(true, Ordering::Relaxed);
    // Shortly before the time would start again.
    rig.wait(19.0).await;
    rig.take_log();
    rig.hide_settings(true).await;
    rig.wait(4.9).await;
    assert_eq!(rig.take_log(), [""; 0], "it counts from the moment of hiding");
    rig.wait(0.2).await;
    assert_eq!(rig.take_log(), ["closed"]);

    rig.touch(&[TOP, Touch::Up]).await;
    rig.take_log();
    rig.wait(4.0).await;
    // Another window or title does not count as hiding.
    rig.windows.send_modify(|active| active.window.title = "other".into());
    rig.wait(1.1).await;
    assert_eq!(rig.take_log(), ["closed"], "it counts from the last touch");
    rig.wait(120.0).await;
    assert_eq!(rig.take_log(), ["switch false"]);
}

#[tokio::test(start_paused = true)]
async fn settings_that_were_hidden_before_the_start_do_not_keep_the_dial() {
    let hidden = Active { are_settings_hidden: true, ..Default::default() };
    let rig = Rig::start_in(hidden, false, true);
    rig.settings_open.store(true, Ordering::Relaxed);
    rig.switch_on().await;
    rig.touch(&[TOP, Touch::Up]).await;
    rig.take_log();
    rig.wait(5.1).await;
    assert_eq!(rig.take_log(), ["closed"]);
}

#[tokio::test(start_paused = true)]
async fn a_late_touch_does_not_keep_the_dial_with_hidden_settings() {
    let rig = Rig::start(false);
    rig.switch_on().await;
    rig.settings_open.store(true, Ordering::Relaxed);
    rig.hide_settings(true).await;
    rig.touch(&[TOP, Touch::Up]).await;
    rig.take_log();
    // Without a pause for the loop in between.
    rig.touches.send(Ok(vec![TOP, Touch::Up])).unwrap();
    tokio::time::advance(Duration::from_secs(130)).await;
    rig.wait(0.01).await;
    let log = rig.take_log();
    assert!(log.contains(&"switch false".into()), "{log:?}");
}

#[tokio::test(start_paused = true)]
async fn a_touch_has_the_functions_of_the_window_that_came_before_it() {
    let rig = Rig::start(false);
    rig.switch_on().await;
    // The loop picks one of two things that are ready by chance.
    for _ in 0..50 {
        for (class, steps) in [("org.kde.kate", "scroll 2"), ("firefox", "scroll 1")] {
            rig.windows.send_replace(window(class, false));
            rig.touch(&[TOP, TURN, Touch::Up]).await;
            let log = rig.take_log();
            assert_eq!(log[1..], ["hold true", steps, "hold false"], "{log:?}");
        }
    }
}

/// The user has begun with the menu that was there. So the touch must not go on with another one.
#[tokio::test(start_paused = true)]
async fn a_window_that_comes_during_a_touch_counts_from_the_next_one() {
    let rig = Rig::start(false);
    rig.switch_on().await;
    rig.touch(&[TOP]).await;
    rig.windows.send_replace(window("org.kde.kate", false));
    rig.wait(0.01).await;
    rig.touch(&[TURN, Touch::Up]).await;
    assert_eq!(rig.take_log(), ["hold true", "profile Undo", "hold false"]);
    rig.touch(&[TOP, TURN, Touch::Up]).await;
    assert_eq!(rig.take_log(), ["hold true", "scroll 2", "hold false"]);
}

/// The settings end while they are hidden: the menus and the windows change at the same time.
#[tokio::test(start_paused = true)]
async fn a_reload_does_not_hide_news_about_the_windows() {
    let rig = Rig::start(false);
    rig.switch_on().await;
    rig.settings_open.store(true, Ordering::Relaxed);
    // The loop picks one of two things that are ready by chance.
    for _ in 0..50 {
        for hide in [true, false] {
            rig.touch(&[TOP, Touch::Up]).await;
            rig.take_log();
            rig.setups.send_replace(setup(CONFIG));
            rig.hide_settings(hide).await;
            rig.wait(6.0).await;
            assert_eq!(rig.take_log().contains(&"closed".into()), hide);
        }
    }
}

#[tokio::test(start_paused = true)]
async fn the_dial_stays_again_when_the_settings_are_shown() {
    let rig = Rig::start(false);
    rig.switch_on().await;
    rig.touch(&[TOP, Touch::Up]).await;
    rig.take_log();
    rig.settings_open.store(true, Ordering::Relaxed);
    rig.hide_settings(true).await;
    rig.wait(4.0).await;
    rig.hide_settings(false).await;
    rig.wait(600.0).await;
    assert_eq!(rig.take_log(), [""; 0]);
}

#[tokio::test(start_paused = true)]
async fn a_dial_that_never_hides_stays_with_hidden_settings() {
    let rig = Rig::start(false);
    rig.reload(&format!("[settings]\nhide_after = 0\nidle_timeout = 0\n{CONFIG}")).await;
    rig.touch(&[ICON]).await;
    rig.wait(1.0).await;
    rig.touch(&[Touch::Up]).await;
    rig.touch(&[TOP, Touch::Up]).await;
    rig.take_log();
    rig.settings_open.store(true, Ordering::Relaxed);
    rig.hide_settings(true).await;
    rig.wait(600.0).await;
    assert_eq!(rig.take_log(), [""; 0]);
}

#[tokio::test(start_paused = true)]
async fn the_swipe_works_while_the_settings_are_open() {
    let rig = Rig::start(false);
    rig.settings_open.store(true, Ordering::Relaxed);
    rig.switch_on().await;
    rig.touch(&SWIPE).await;
    assert_eq!(rig.take_log(), ["switch false"]);
}

/// The timer and a touch can be due at the same moment, above all after a delay.
#[tokio::test(start_paused = true)]
async fn a_late_touch_does_not_close_the_dial_either() {
    let rig = Rig::start(false);
    rig.switch_on().await;
    rig.touch(&[TOP, Touch::Up]).await;
    rig.take_log();
    rig.settings_open.store(true, Ordering::Relaxed);
    for _ in 0..50 {
        // Without a pause for the loop in between.
        tokio::time::advance(Duration::from_secs(130)).await;
        rig.touch(&[TOP, Touch::Up]).await;
        assert_eq!(rig.take_log(), ["hold true", "hold false"]);
    }
}

#[tokio::test(start_paused = true)]
async fn another_reason_during_a_pause_changes_nothing() {
    let rig = Rig::start(false);
    rig.switch_on().await;
    rig.stand(away("the screen is locked"));
    rig.announce().await;
    assert_eq!(rig.take_log(), ["switch false"]);
    rig.stand(away("the ASUS dial runs"));
    rig.announce().await;
    rig.touch(&[TOP, TURN, Touch::Up]).await;
    assert!(rig.take_log().is_empty());
    assert_eq!(rig.arrivals(), 1);
    rig.at_the_screen(true);
    rig.announce().await;
    assert_eq!(rig.arrivals(), 2);
}

#[tokio::test(start_paused = true)]
async fn stopping_during_a_pause_touches_nothing() {
    for switch in [None, Some(true)] {
        let rig = Rig::with_driver(away("the screen is locked"), switch);
        rig.wait(1.0).await;
        rig.stop.send(()).unwrap();
        rig.task.await.unwrap().unwrap();
        assert_eq!(*rig.log.lock().unwrap(), ["profile Scroll"]);
        assert_eq!(rig.arrivals.load(Ordering::Relaxed), 0);
    }
}

// A driver of the touchpad that has a dial of its own

#[tokio::test(start_paused = true)]
async fn the_dial_is_on_from_the_start_if_that_of_the_driver_is() {
    let rig = Rig::with_driver(Standing::Here, Some(true));
    rig.touch(&[TOP, TURN, Touch::Up]).await;
    let expected =
        ["profile Scroll", "switch true", "hold true", "opened", "scroll 1", "hold false"];
    assert_eq!(rig.take_log(), expected);

    let rig = Rig::with_driver(Standing::Here, Some(false));
    rig.touch(&[TOP, TURN, Touch::Up]).await;
    assert_eq!(rig.take_log(), ["profile Scroll"]);
}

/// Only a swipe opens it, and not signing in or unlocking.
#[tokio::test(start_paused = true)]
async fn a_dial_that_is_already_on_does_not_come_to_the_screen_by_itself() {
    let rig = Rig::with_driver(Standing::Here, Some(true));
    rig.wait(10.0).await;
    assert_eq!(rig.take_log(), ["profile Scroll", "switch true"]);
    rig.at_the_screen(false);
    rig.announce().await;
    rig.at_the_screen(true);
    rig.announce().await;
    rig.wait(10.0).await;
    assert_eq!(rig.take_log(), ["switch false", "switch true"]);
}

#[tokio::test(start_paused = true)]
async fn the_dial_goes_along_with_that_of_the_driver_and_leaves_the_light_alone() {
    let rig = Rig::with_driver(Standing::Here, Some(false));
    rig.wait(0.01).await;
    rig.take_log();
    rig.driver(Some(true)).await;
    assert_eq!(rig.take_log(), ["switch true", "opened"]);
    // Neither odial's own swipe nor time does anything.
    rig.touch(&SWIPE).await;
    rig.wait(600.0).await;
    assert_eq!(rig.take_log(), ["closed"], "the swipe has opened it on the screen");
    rig.touch(&[TOP]).await;
    assert_eq!(rig.take_log(), ["hold true", "opened"]);
    rig.driver(Some(false)).await;
    assert_eq!(rig.take_log(), ["hold false", "switch false"]);
    rig.driver(Some(true)).await;
    rig.take_log();
    rig.stop.send(()).unwrap();
    rig.task.await.unwrap().unwrap();
    assert_eq!(*rig.log.lock().unwrap(), ["switch false"], "also at the end");
}

#[tokio::test(start_paused = true)]
async fn after_a_pause_the_dial_is_as_that_of_the_driver() {
    let rig = Rig::with_driver(Standing::Here, Some(true));
    rig.wait(0.01).await;
    rig.take_log();
    for (at_the_end, expected) in [(true, &["switch true"][..]), (false, &[])] {
        rig.at_the_screen(false);
        rig.announce().await;
        assert_eq!(rig.take_log(), ["switch false"]);
        // Whoever is there now may switch it as they like.
        for on in [false, true, at_the_end] {
            rig.driver(Some(on)).await;
        }
        assert!(rig.take_log().is_empty());
        rig.at_the_screen(true);
        rig.announce().await;
        assert_eq!(rig.take_log(), expected);
    }
}

#[tokio::test(start_paused = true)]
async fn without_such_a_driver_the_dial_has_its_own_gestures_and_light() {
    let rig = Rig::with_driver(Standing::Here, None);
    rig.wait(0.01).await;
    assert_eq!(rig.take_log(), ["profile Scroll", "light false"], "may be on from a crash");
    rig.touch(&SWIPE).await;
    assert_eq!(rig.take_log(), ["light true", "switch true", "opened"]);
    // The light goes off although odial may not act any more.
    rig.stand(away("the ASUS dial runs"));
    rig.announce().await;
    assert_eq!(rig.take_log(), ["light false", "switch false"]);
}

/// The driver has just begun or ended to do that, for example after an update.
#[tokio::test(start_paused = true)]
async fn the_one_who_switches_the_dial_can_change() {
    let rig = Rig::with_driver(Standing::Here, Some(true));
    rig.wait(0.01).await;
    rig.take_log();
    rig.driver(None).await;
    assert!(rig.take_log().is_empty());
    rig.touch(&SWIPE).await;
    assert_eq!(rig.take_log(), ["light false", "switch false"]);
    rig.driver(Some(true)).await;
    assert_eq!(rig.take_log(), ["switch true"]);
}

// Command line

/// Windows: instead of `odial` at the beginning of the names of pipes.
fn pipes() -> String {
    format!("odial-test-check-{}", std::process::id())
}

fn odial(home: &Path, arguments: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_odial"))
        .args(arguments)
        .env_clear()
        .env("HOME", home)
        // Windows: the same folder as on Linux.
        .env("APPDATA", home.join(".config"))
        .env("ODIAL_PIPES", pipes())
        .output()
        .unwrap()
}

#[tokio::test]
async fn check_accepts_defaults_and_the_users_file() {
    let home = tempfile::tempdir().unwrap();
    // If it did more than checking, it would end here and leave the touchpad alone.
    #[cfg(target_os = "windows")]
    let _taken = {
        use odial::windows::pipe::{Listener, Names, Program};
        let names = Names { prefix: pipes(), ..Names::own().unwrap() };
        Listener::claim(&names, Program::Odial).unwrap()
    };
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
fn the_help_is_about_this_system() {
    let home = tempfile::tempdir().unwrap();
    let help = String::from_utf8(odial(home.path(), &["--help"]).stdout).unwrap();
    let (system, file) = if cfg!(target_os = "windows") {
        ("Windows", r"%APPDATA%\odial\config.toml")
    } else {
        ("Linux", "~/.config/odial/config.toml")
    };
    assert!(help.starts_with(&format!("DialPad driver for ASUS laptops on {system}\n")), "{help}");
    assert!(help.contains(&format!("Configuration file [default: {file}]\n")), "{help}");
}

#[test]
fn check_names_what_is_skipped() {
    let home = tempfile::tempdir().unwrap();
    let file = home.path().join("my.toml");
    std::fs::write(&file, "[settings]\nthreshhold = 30").unwrap();
    let output = odial(home.path(), &["--check", "--config", file.to_str().unwrap()]);
    let message = String::from_utf8_lossy(&output.stderr).into_owned();
    assert!(output.status.success(), "{message}");
    assert!(message.contains("line 2") && message.contains("threshhold"), "{message}");
}

#[test]
fn check_rejects_a_missing_named_file() {
    let home = tempfile::tempdir().unwrap();
    let output = odial(home.path(), &["--check", "--config", "/nonexistent/my.toml"]);
    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains("/nonexistent/my.toml"));
}

// Held keys

const SHIFT: Option<Modifier> = Some(Modifier::Shift);

/// `CONFIG` with a function for Shift in the menu for all others or in that of the application.
fn with_key(owner: &str) -> String {
    let volume =
        "title = \"Volume\"\nthreshold = 20\nmodifier = \"shift\"\nclockwise = { scroll = 7 }";
    format!("{CONFIG}\n[[{owner}.function]]\n{volume}\n")
}

#[tokio::test(start_paused = true)]
async fn the_keys_are_asked_for_before_each_group_of_touches() {
    let rig = Rig::with_key().await;
    rig.hold(SHIFT);
    rig.touch(&[TOP, TURN]).await;
    assert_eq!(rig.take_log(), ["hold true", "quick 0", "scroll 7", "scroll 7"]);
    assert_eq!(rig.asked(), 1);
    rig.hold(None);
    rig.touch(&[Touch::Move(Point { x: 800.0, y: 500.0 }), Touch::Up]).await;
    assert_eq!(rig.take_log(), ["closed", "hold false"], "it was released before");
    assert_eq!(rig.asked(), 2);
}

#[tokio::test(start_paused = true)]
async fn a_key_released_without_a_touch_brings_back_what_was_there() {
    for finger_stays in [true, false] {
        let rig = Rig::with_key().await;
        rig.hold(SHIFT);
        rig.touch(if finger_stays { &[TOP] } else { &[TOP, Touch::Up] }).await;
        assert_eq!(rig.take_log()[..2], ["hold true", "quick 0"]);
        rig.hold_with_news(None).await;
        assert_eq!(rig.take_log(), ["closed"]);
    }
}

#[tokio::test(start_paused = true)]
async fn a_key_pressed_with_a_resting_finger_is_noticed() {
    let rig = Rig::with_key().await;
    rig.touch(&[TOP]).await;
    assert_eq!(rig.take_log(), ["hold true"]);
    rig.hold_with_news(SHIFT).await;
    assert_eq!(rig.take_log(), ["quick 0"]);
}

#[tokio::test(start_paused = true)]
async fn typing_with_shift_does_nothing() {
    let rig = Rig::with_key().await;
    // What was reported last is there for whoever waits next.
    for key in [SHIFT, None, SHIFT, None] {
        rig.hold_with_news(key).await;
    }
    let keyboard = rig.keyboard.lock().unwrap();
    assert_eq!((keyboard.asked, keyboard.waited), (0, 0));
    drop(keyboard);
    assert!(rig.take_log().is_empty());
}

#[tokio::test(start_paused = true)]
async fn nobody_asks_for_keys_without_a_function_for_them() {
    let rig = Rig::start(false);
    rig.switch_on().await;
    rig.hold(SHIFT);
    rig.touch(&[TOP, TURN, Touch::Up]).await;
    assert_eq!(rig.take_log(), ["hold true", "scroll 1", "hold false"]);
    let use_of = |rig: &Rig| {
        let keyboard = rig.keyboard.lock().unwrap();
        (keyboard.asked, keyboard.waited, keyboard.needs.clone())
    };
    assert_eq!(use_of(&rig), (0, 0, vec![false]));

    // Only another application has one.
    rig.reload(&with_key("app")).await;
    rig.touch(&[TOP, TURN, Touch::Up]).await;
    assert_eq!(use_of(&rig), (0, 0, vec![false, true]));
    rig.windows.send_replace(window("kate", false));
    rig.wait(0.01).await;
    rig.take_log();
    rig.touch(&[TOP, TURN, Touch::Up]).await;
    let expected = ["hold true", "quick 0", "scroll 7", "scroll 7", "hold false"];
    assert_eq!(rig.take_log(), expected);

    // And none again.
    let (asked, waited, _) = use_of(&rig);
    rig.reload(CONFIG).await;
    rig.touch(&[TOP, TURN, Touch::Up]).await;
    assert_eq!(use_of(&rig), (asked, waited, vec![false, true, false]));
}

#[tokio::test(start_paused = true)]
async fn nobody_asks_for_keys_while_the_dial_is_off_or_the_user_away() {
    let rig = Rig::with_key().await;
    rig.touch(&SWIPE).await;
    assert_eq!(rig.take_log(), ["switch false"]);
    let asked = rig.asked();
    rig.touch(&[TOP, TURN, Touch::Up]).await;
    rig.touch(&SWIPE).await;
    assert_eq!(rig.take_log(), ["switch true"]);
    rig.at_the_screen(false);
    rig.announce().await;
    rig.touch(&[TOP, TURN, Touch::Up]).await;
    assert_eq!(rig.asked(), asked);
}

/// Whoever draws the menu has to know it before the menu comes. It is late, as on Linux, where the
/// connection to KWin only begins with odial.
#[tokio::test(start_paused = true)]
async fn whether_the_desktop_tells_the_keys_is_passed_on_before_the_first_menu() {
    let machine = Recorder { tells_opening: true, ..Default::default() };
    let rig = Rig::start_as(Standing::Here, Active::default(), watch::channel(None), machine);
    let tell = |are_told| rig.keyboard.lock().unwrap().are_told = are_told;
    rig.wait(0.01).await;
    assert_eq!(rig.take_log(), ["profile Scroll"], "nothing is known yet");
    tell(true);
    rig.touch(&SWIPE).await;
    assert_eq!(rig.take_log(), ["keys true", "switch true", "opened"]);
    rig.touch(&[TOP, Touch::Up]).await;
    assert_eq!(rig.take_log(), ["hold true", "hold false"], "only changes are passed on");

    // KWin has ended. The menu that is there stays as it is until something happens.
    tell(false);
    rig.wait(0.01).await;
    assert!(rig.take_log().is_empty());
    rig.touch(&SWIPE).await;
    assert_eq!(rig.take_log(), ["keys false", "switch false"]);
    tell(true);
    rig.touch(&SWIPE).await;
    assert_eq!(rig.take_log(), ["keys true", "switch true", "opened"]);
}

// Radial menu

const WHEEL: &str = "[[default.function]]\ntitle = \"Scroll\"\nwheel = { hold = \"KEY_TAB\" }\n";

/// The wheel is open and points up.
async fn rig_with_open_wheel() -> Rig {
    let rig = Rig::start(false);
    rig.switch_on().await;
    rig.reload(WHEEL).await;
    rig.take_log();
    rig.touch(&[TOP]).await;
    assert_eq!(rig.take_log(), ["hold true", "open KEY_TAB"]);
    rig.wait(0.15).await;
    assert_eq!(rig.take_log(), ["point 0"]);
    rig
}

#[tokio::test(start_paused = true)]
async fn a_wheel_closes_when_the_user_leaves() {
    let rig = rig_with_open_wheel().await;
    rig.at_the_screen(false);
    rig.announce().await;
    assert_eq!(rig.take_log(), ["release", "hold false", "switch false"]);
    assert_eq!(rig.left.lock().unwrap().len(), 3, "only then the gamepad can go");
    rig.touch(&[TURN, Touch::Up]).await;
    assert!(rig.take_log().is_empty());
}

#[tokio::test(start_paused = true)]
async fn a_wheel_does_not_open_or_point_for_someone_else() {
    // The news that the user has left comes late.
    let rig = rig_with_open_wheel().await;
    rig.at_the_screen(false);
    rig.touch(&[TURN]).await;
    assert_eq!(rig.take_log(), ["release", "hold false", "switch false"]);
    assert_eq!(rig.left.lock().unwrap().len(), 3, "only then the gamepad can go");
}

#[tokio::test(start_paused = true)]
async fn a_lift_releases_the_button_even_if_the_user_has_just_left() {
    let rig = rig_with_open_wheel().await;
    rig.at_the_screen(false);
    rig.touch(&[Touch::Up]).await;
    assert_eq!(rig.take_log(), ["release", "hold false", "switch false"]);
    assert_eq!(rig.left.lock().unwrap().len(), 3, "only then the gamepad can go");
}

#[tokio::test(start_paused = true)]
async fn a_wheel_closes_with_another_window_and_for_the_rest_of_the_touch() {
    let rig = Rig::start(false);
    rig.switch_on().await;
    let game = WHEEL.replace("default.", "app.");
    rig.reload(&format!("{CONFIG}[[app]]\nmatch = [\"game\"]\n{game}")).await;
    rig.windows.send_replace(window("game", false));
    rig.wait(0.01).await;
    rig.touch(&[TOP]).await;
    rig.wait(0.2).await;
    rig.take_log();
    rig.windows.send_replace(window("org.kde.kate", false));
    rig.wait(0.01).await;
    assert_eq!(rig.take_log(), ["profile Undo", "release"]);
    rig.touch(&[TURN, Touch::Up]).await;
    assert_eq!(rig.take_log(), ["hold false"]);
}

/// A program without a menu of its own has the same functions as the one before.
#[tokio::test(start_paused = true)]
async fn a_wheel_closes_with_another_program_that_has_the_same_functions() {
    let rig = rig_with_open_wheel().await;
    let mut game = window("game", false);
    rig.windows.send_replace(game.clone());
    rig.wait(0.01).await;
    assert_eq!(rig.take_log(), ["release"]);
    rig.touch(&[TURN]).await;
    rig.wait(0.2).await;
    assert!(rig.take_log().is_empty(), "the rest of the touch does nothing");
    rig.touch(&[Touch::Up]).await;
    rig.touch(&[TOP]).await;
    rig.wait(0.2).await;
    rig.take_log();
    // Many games have news in their title.
    game.window.title = "Level 2".into();
    rig.windows.send_replace(game.clone());
    rig.wait(0.01).await;
    assert!(rig.take_log().is_empty(), "it is the same program");
    game.is_settings = true;
    rig.windows.send_replace(game);
    rig.wait(0.01).await;
    assert!(rig.take_log().contains(&"release".to_string()));
}

#[tokio::test(start_paused = true)]
async fn a_wheel_closes_when_odial_stops() {
    let rig = rig_with_open_wheel().await;
    rig.stop.send(()).unwrap();
    rig.task.await.unwrap().unwrap();
    let log = std::mem::take(&mut *rig.log.lock().unwrap());
    assert_eq!(log, ["release", "hold false", "switch false"]);
}
