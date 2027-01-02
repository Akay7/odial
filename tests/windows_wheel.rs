//! The button that stays down for the radial menu of an app or game on Windows, and what points in
//! it. Nothing is sent: the desk of these tests only writes down what would be.

#![cfg(target_os = "windows")]

use std::io;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use odial::config::{Aim, Key, Wheel};
use odial::dial::Grip;
use odial::windows::gamepad::Controls;
use odial::windows::output::MARK;
use odial::windows::wheel::{
    Area, Desk, Grips, View, WindowsDesk, in_pixels, takes_input, view_of,
};
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    INPUT, INPUT_KEYBOARD, KEYEVENTF_KEYUP, MOUSEEVENTF_ABSOLUTE, MOUSEEVENTF_MOVE,
    MOUSEEVENTF_VIRTUALDESK,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CURSOR_SHOWING, CURSORINFO, CreateWindowExW, DestroyWindow, GetCursorInfo, GetDesktopWindow,
    WS_EX_NOACTIVATE, WS_POPUP,
};
use windows::core::w;

const SCREEN: Area = Area { left: 0, top: 0, width: 1920, height: 1080 };
/// A window in the middle of one screen, whose program hides the cursor.
const GAME: View = View { screens: SCREEN, middle: (960.0, 540.0), scale: 1.0, cursor: None };

struct State {
    sent: Vec<String>,
    view: View,
    /// A prompt is in front.
    refuses: bool,
    /// A program of an administrator is in front.
    is_deaf: bool,
    /// It comes to the front right before the next event arrives.
    turns_deaf: bool,
    /// Windows does not tell what rights the program in front has.
    is_secret: bool,
    down: Vec<Key>,
    controller: Controller,
}

#[derive(Clone, Copy)]
enum Controller {
    NoDriver,
    /// It is still being added, if somebody wants it.
    Coming,
    Ready,
}

#[derive(Clone)]
struct TestDesk(Arc<Mutex<State>>);

impl Desk for TestDesk {
    fn send(&self, events: &[INPUT]) -> io::Result<()> {
        let mut state = self.0.lock().unwrap();
        if state.refuses {
            return Err(io::Error::other("a prompt is in front"));
        }
        state.is_deaf |= std::mem::take(&mut state.turns_deaf);
        if !state.is_deaf {
            let screens = state.view.screens;
            state.sent.extend(events.iter().map(|event| short(event, screens)));
        }
        Ok(())
    }

    fn view(&self) -> View {
        self.0.lock().unwrap().view
    }

    fn takes_input(&self) -> Option<bool> {
        let state = self.0.lock().unwrap();
        (!state.is_secret).then_some(!state.is_deaf)
    }

    fn is_down(&self, button: Key) -> bool {
        self.0.lock().unwrap().down.contains(&button)
    }

    fn has_driver(&self) -> bool {
        !matches!(self.0.lock().unwrap().controller, Controller::NoDriver)
    }

    fn want_controller(&self, wanted: bool) {
        let what = if wanted { "controller wanted" } else { "no controller" };
        self.0.lock().unwrap().sent.push(what.into());
    }

    fn has_controller(&self) -> bool {
        matches!(self.0.lock().unwrap().controller, Controller::Ready)
    }

    fn control(&self, controls: Controls) {
        self.0.lock().unwrap().sent.push(state(&controls));
    }
}

/// What a controller has, in short words: its buttons, and where the left and the right stick are.
fn state(controls: &Controls) -> String {
    let bytes = controls.bytes();
    let axis = |at: usize| i16::from_le_bytes([bytes[at], bytes[at + 1]]);
    let buttons = u16::from_le_bytes([bytes[0], bytes[1]]);
    let triggers = if bytes[2..4] == [0, 0] { "" } else { " trigger" };
    format!("{buttons:#x}{triggers} {},{} {},{}", axis(4), axis(6), axis(8), axis(10))
}

/// An event in short words: the scan code of a key, a button by its flags, a movement, or the
/// pixel where Windows puts the cursor.
fn short(event: &INPUT, screens: Area) -> String {
    if event.r#type == INPUT_KEYBOARD {
        // SAFETY: the type says that it is this one.
        let key = unsafe { event.Anonymous.ki };
        assert_eq!(key.dwExtraInfo, MARK);
        let sign = if key.dwFlags.contains(KEYEVENTF_KEYUP) { '-' } else { '+' };
        return format!("{sign}{:#x}", key.wScan);
    }
    // SAFETY: the type says that it is this one.
    let mouse = unsafe { event.Anonymous.mi };
    assert_eq!(mouse.dwExtraInfo, MARK);
    if !mouse.dwFlags.contains(MOUSEEVENTF_MOVE) {
        return format!("button {:#x} {}", mouse.dwFlags.0, mouse.mouseData);
    }
    if !mouse.dwFlags.contains(MOUSEEVENTF_ABSOLUTE) {
        return format!("by {},{}", mouse.dx, mouse.dy);
    }
    assert!(mouse.dwFlags.contains(MOUSEEVENTF_VIRTUALDESK), "only on the main screen");
    assert!((0..=65535).contains(&mouse.dx) && (0..=65535).contains(&mouse.dy), "{mouse:?}");
    // As it was measured.
    let pixel = |place: i32, side: i32| (i64::from(place) * i64::from(side) / 65536) as i32;
    let x = screens.left + pixel(mouse.dx, screens.width);
    format!("at {x},{}", screens.top + pixel(mouse.dy, screens.height))
}

fn wheel(hold: Key, aim: Aim) -> Wheel {
    Wheel { hold, aim, reach: 150.0, back: false }
}

struct Rig {
    state: Arc<Mutex<State>>,
    grips: Grips,
}

impl Rig {
    fn new(view: View) -> Self {
        let state = State {
            sent: vec![],
            view,
            refuses: false,
            is_deaf: false,
            turns_deaf: false,
            is_secret: false,
            down: vec![],
            controller: Controller::NoDriver,
        };
        let state = Arc::new(Mutex::new(state));
        Self { grips: Grips::new(TestDesk(state.clone())), state }
    }

    fn change(&self, change: impl FnOnce(&mut State)) {
        change(&mut self.state.lock().unwrap());
    }

    fn open(&mut self, hold: Key, aim: Aim) {
        self.grips.perform(Grip::Open(wheel(hold, aim)));
    }

    fn point(&mut self, degrees: f64) {
        self.grips.perform(Grip::Point(degrees));
    }

    fn close(&mut self) {
        self.grips.perform(Grip::Close);
    }

    /// What was sent since the last call.
    fn take(&self) -> Vec<String> {
        std::mem::take(&mut self.state.lock().unwrap().sent)
    }

    /// Where all movements lead together. Nothing else may have been sent.
    fn way(&self) -> (i32, i32) {
        let steps = self.take().into_iter().map(|event| {
            let (x, y) = event.strip_prefix("by ").expect(&event).split_once(',').unwrap();
            (x.parse::<i32>().unwrap(), y.parse::<i32>().unwrap())
        });
        steps.fold((0, 0), |way, step| (way.0 + step.0, way.1 + step.1))
    }
}

async fn wait(milliseconds: u64) {
    tokio::time::sleep(Duration::from_millis(milliseconds)).await;
}

// The button

#[tokio::test(start_paused = true)]
async fn a_key_or_a_button_of_the_mouse_is_held_until_the_lift() {
    for (hold, down, up) in [
        (Key::KEY_TAB, "+0xf", "-0xf"),
        (Key::KEY_LEFTALT, "+0x38", "-0x38"),
        (Key::BTN_LEFT, "button 0x2 0", "button 0x4 0"),
        (Key::BTN_RIGHT, "button 0x8 0", "button 0x10 0"),
        (Key::BTN_MIDDLE, "button 0x20 0", "button 0x40 0"),
        (Key::BTN_SIDE, "button 0x80 1", "button 0x100 1"),
        (Key::BTN_EXTRA, "button 0x80 2", "button 0x100 2"),
    ] {
        let mut rig = Rig::new(GAME);
        rig.open(hold, Aim::Cursor);
        wait(500).await;
        assert_eq!(rig.take(), [down], "{hold:?}");
        rig.close();
        assert_eq!(rig.take(), [up], "{hold:?}");
        // Nothing is held any more.
        rig.point(0.0);
        rig.close();
        wait(1000).await;
        assert!(rig.take().is_empty());
    }
}

#[tokio::test(start_paused = true)]
async fn another_wheel_releases_the_first() {
    let mut rig = Rig::new(GAME);
    rig.open(Key::KEY_TAB, Aim::Cursor);
    rig.open(Key::KEY_Q, Aim::Cursor);
    assert_eq!(rig.take(), ["+0xf", "-0xf", "+0x10"]);
}

#[tokio::test(start_paused = true)]
async fn what_windows_cannot_do_is_left_alone() {
    for (hold, aim) in [
        (Key::BTN_TL, Aim::RightStick),
        (Key::BTN_TL, Aim::Cursor),
        (Key::KEY_TAB, Aim::LeftStick),
        (Key::KEY_BRIGHTNESSUP, Aim::Cursor),
        (Key::KEY_FN, Aim::Cursor),
        (Key::BTN_TASK, Aim::Mouse),
    ] {
        let mut rig = Rig::new(GAME);
        assert!(rig.grips.does_nothing(&wheel(hold, aim)).is_some(), "{hold:?}");
        rig.open(hold, aim);
        rig.point(90.0);
        wait(300).await;
        rig.close();
        wait(1000).await;
        assert!(rig.take().is_empty(), "{hold:?} {aim:?}");
    }
    for hold in [Key::KEY_TAB, Key::KEY_VOLUMEUP, Key::BTN_MIDDLE, Key::BTN_EXTRA] {
        let grips = Rig::new(GAME).grips;
        assert_eq!(grips.does_nothing(&wheel(hold, Aim::Mouse)), None, "{hold:?}");
    }
}

// The cursor

#[tokio::test(start_paused = true)]
async fn the_cursor_goes_around_the_middle_of_the_window() {
    let mut rig = Rig::new(GAME);
    rig.open(Key::KEY_TAB, Aim::Cursor);
    rig.take();
    rig.point(90.0);
    // First beside it: the cursor can be there from the last time, and a game waits for a movement.
    assert_eq!(rig.take(), ["at 1109,540", "at 1110,540"]);
    for (degrees, place) in [
        (0.0, "at 960,390"),
        (180.0, "at 960,690"),
        (270.0, "at 810,540"),
        (45.0, "at 1066,434"),
        (360.0, "at 960,390"),
    ] {
        rig.point(degrees);
        assert_eq!(rig.take(), [place], "{degrees}");
    }
    rig.close();
    wait(500).await;
    assert_eq!(rig.take(), ["-0xf"], "the cursor stays where it is");
}

#[tokio::test(start_paused = true)]
async fn the_cursor_is_exact_wherever_the_window_is() {
    // The second screen is to the left of the main one and higher.
    let screens = Area { left: -2560, top: -300, width: 2560 + 2880, height: 300 + 1800 };
    let mut rig = Rig::new(View { screens, middle: (-1280.0, 420.0), ..GAME });
    rig.open(Key::KEY_TAB, Aim::Cursor);
    for degrees in 0..360 {
        rig.point(f64::from(degrees));
        let (sin, cos) = f64::from(degrees).to_radians().sin_cos();
        let (x, y) = ((-1280.0 + 150.0 * sin).round(), (420.0 - 150.0 * cos).round());
        assert_eq!(rig.take().last().unwrap(), &format!("at {x},{y}"), "{degrees}");
    }
}

#[tokio::test(start_paused = true)]
async fn the_way_of_the_cursor_grows_with_the_scale_of_the_screen() {
    let mut rig = Rig::new(View { scale: 2.5, ..GAME });
    rig.open(Key::KEY_TAB, Aim::Cursor);
    rig.point(270.0);
    assert_eq!(rig.take().last().unwrap(), "at 585,540");
}

#[tokio::test(start_paused = true)]
async fn the_cursor_uses_the_place_that_the_window_has_by_then() {
    let mut rig = Rig::new(GAME);
    rig.open(Key::KEY_TAB, Aim::Cursor);
    rig.point(0.0);
    rig.change(|state| state.view.middle = (400.0, 400.0));
    rig.point(0.0);
    assert_eq!(rig.take().last().unwrap(), "at 400,250");
}

#[tokio::test(start_paused = true)]
async fn the_cursor_cannot_leave_the_screens() {
    let mut rig = Rig::new(View { middle: (20.0, 1070.0), ..GAME });
    rig.open(Key::KEY_TAB, Aim::Cursor);
    rig.take();
    rig.point(270.0);
    assert_eq!(rig.take(), ["at 1,1070", "at 0,1070"]);
    rig.point(180.0);
    assert_eq!(rig.take(), ["at 20,1079"]);
    rig.change(|state| state.view.middle = (1910.0, 0.0));
    rig.point(90.0);
    assert_eq!(rig.take(), ["at 1919,0"]);
}

// The mouse in a game that hides the cursor

#[tokio::test(start_paused = true)]
async fn a_game_gets_plain_movements_in_small_steps() {
    // The scale is only for what can be seen.
    let mut rig = Rig::new(View { scale: 2.5, ..GAME });
    rig.open(Key::BTN_MIDDLE, Aim::Mouse);
    rig.take();
    rig.point(90.0);
    wait(20).await;
    let first = rig.take();
    assert_eq!(first[0], "by 15,0");
    wait(300).await;
    assert_eq!(rig.way().0 + 15 * first.len() as i32, 150);
    for (step, pause) in [(10, 9), (40, 1), (90, 30)] {
        for degrees in (90..=360 + 90).step_by(step) {
            rig.point(f64::from(degrees));
            wait(pause).await;
        }
    }
    wait(300).await;
    assert_eq!(rig.way(), (0, 0), "it is where it was before the turns");
    rig.close();
    wait(500).await;
    assert_eq!(rig.take(), ["button 0x40 0"]);
}

// The mouse in an app that shows the cursor

const APP: View = View { cursor: Some((300, 200)), ..GAME };

#[tokio::test(start_paused = true)]
async fn a_cursor_that_is_there_goes_around_its_place() {
    let mut rig = Rig::new(APP);
    rig.open(Key::KEY_Z, Aim::Mouse);
    assert_eq!(rig.take(), ["+0x2c"]);
    rig.point(90.0);
    wait(300).await;
    let places = rig.take();
    assert_eq!([&places[0], places.last().unwrap()], ["at 315,200", "at 450,200"]);
    // Where the cursor is meanwhile does not count.
    rig.change(|state| state.view.cursor = Some((450, 200)));
    rig.point(180.0);
    wait(300).await;
    assert_eq!(rig.take().last().unwrap(), "at 300,350");
    rig.close();
    wait(500).await;
    assert_eq!(rig.take(), ["-0x2c"]);
}

#[tokio::test(start_paused = true)]
async fn the_way_of_a_cursor_that_is_there_grows_with_the_scale() {
    let mut rig = Rig::new(View { scale: 2.0, ..APP });
    rig.open(Key::KEY_Z, Aim::Mouse);
    rig.point(90.0);
    wait(100).await;
    assert_eq!(rig.take().last().unwrap(), "at 600,200", "it has arrived in time");
}

#[tokio::test(start_paused = true)]
async fn how_the_mouse_moves_is_decided_with_the_first_movement() {
    let mut rig = Rig::new(APP);
    rig.open(Key::KEY_Z, Aim::Mouse);
    // The game hides the cursor when its menu opens.
    rig.change(|state| state.view.cursor = None);
    rig.take();
    rig.point(0.0);
    wait(300).await;
    assert_eq!(rig.way(), (0, -150));
    rig.change(|state| state.view.cursor = Some((5, 5)));
    rig.point(180.0);
    wait(300).await;
    assert_eq!(rig.way(), (0, 300));
}

// Going back

/// Points to the right for so long, and lifts.
async fn use_menu_at_cursor(rig: &mut Rig, milliseconds: u64) {
    let wheel = Wheel { back: true, ..wheel(Key::KEY_Z, Aim::Mouse) };
    rig.grips.perform(Grip::Open(wheel));
    if milliseconds > 0 {
        rig.point(90.0);
        wait(milliseconds).await;
    }
    rig.close();
}

#[tokio::test(start_paused = true)]
async fn the_mouse_comes_back_after_the_button() {
    for (view, back) in [(APP, "at 300,200"), (GAME, "by -150,0")] {
        let mut rig = Rig::new(view);
        use_menu_at_cursor(&mut rig, 300).await;
        assert_eq!(rig.take().last().unwrap(), "-0x2c");
        wait(50).await;
        assert!(rig.take().is_empty(), "the app still has to see where it points");
        wait(20).await;
        assert_eq!(rig.take(), [back]);
        wait(1000).await;
        assert!(rig.take().is_empty());
    }
}

/// Windows stops the cursor there, and movements would bring it too far back.
#[tokio::test(start_paused = true)]
async fn the_mouse_comes_back_exactly_from_the_edge() {
    let mut rig = Rig::new(View { cursor: Some((1900, 200)), ..APP });
    use_menu_at_cursor(&mut rig, 300).await;
    let sent = rig.take();
    assert!(sent.contains(&"at 1919,200".to_owned()), "{sent:?}");
    wait(100).await;
    assert_eq!(rig.take(), ["at 1900,200"]);
}

#[tokio::test(start_paused = true)]
async fn a_short_touch_moves_nothing_back() {
    let mut rig = Rig::new(APP);
    use_menu_at_cursor(&mut rig, 0).await;
    wait(500).await;
    assert_eq!(rig.take(), ["+0x2c", "-0x2c"]);
}

#[tokio::test(start_paused = true)]
async fn the_next_touch_finds_the_mouse_where_it_was() {
    let mut rig = Rig::new(GAME);
    use_menu_at_cursor(&mut rig, 300).await;
    rig.take();
    wait(30).await;
    rig.open(Key::KEY_Z, Aim::Mouse);
    assert_eq!(rig.take(), ["by -150,0", "+0x2c"]);
    wait(500).await;
    assert!(rig.take().is_empty(), "the time of the touch before does not count");
}

#[tokio::test(start_paused = true)]
async fn the_mouse_does_not_come_back_for_somebody_else() {
    let mut rig = Rig::new(APP);
    use_menu_at_cursor(&mut rig, 300).await;
    rig.take();
    rig.grips.leave();
    assert_eq!(rig.take(), ["no controller"]);
    wait(500).await;
    assert!(rig.take().is_empty(), "the user has left the screen");
    use_menu_at_cursor(&mut rig, 300).await;
    rig.take();
    tokio::time::advance(Duration::from_secs(2)).await;
    wait(500).await;
    assert!(rig.take().is_empty(), "odial was stopped, so they may have left");
}

// Letting go

#[tokio::test(start_paused = true)]
async fn a_release_that_windows_refuses_is_tried_again() {
    let mut rig = Rig::new(GAME);
    rig.open(Key::KEY_TAB, Aim::Cursor);
    rig.take();
    rig.change(|state| state.refuses = true);
    rig.close();
    wait(60_000).await;
    assert!(rig.take().is_empty());
    rig.change(|state| state.refuses = false);
    wait(300).await;
    assert_eq!(rig.take(), ["-0xf"]);
    wait(1000).await;
    assert!(rig.take().is_empty(), "once is enough");
}

/// Windows says that all is well, and drops it.
#[tokio::test(start_paused = true)]
async fn a_release_is_tried_again_after_a_program_of_an_administrator() {
    let mut rig = Rig::new(GAME);
    rig.open(Key::BTN_MIDDLE, Aim::Mouse);
    rig.take();
    rig.change(|state| state.is_deaf = true);
    rig.close();
    wait(60_000).await;
    rig.change(|state| state.is_deaf = false);
    wait(300).await;
    assert_eq!(rig.take(), ["button 0x40 0"]);
    wait(1000).await;
    assert!(rig.take().is_empty());
}

#[tokio::test(start_paused = true)]
async fn a_release_is_tried_again_if_such_a_program_comes_at_this_moment() {
    let mut rig = Rig::new(GAME);
    rig.open(Key::KEY_TAB, Aim::Cursor);
    rig.take();
    rig.change(|state| state.turns_deaf = true);
    rig.close();
    wait(1000).await;
    assert!(rig.take().is_empty());
    rig.change(|state| state.is_deaf = false);
    wait(300).await;
    assert_eq!(rig.take(), ["-0xf"]);
}

/// Such as a prompt that does not darken the screen. Windows drops the release, and does not say so.
#[tokio::test(start_paused = true)]
async fn a_release_is_tried_again_after_a_program_that_windows_tells_nothing_about() {
    let mut rig = Rig::new(GAME);
    rig.open(Key::KEY_TAB, Aim::Cursor);
    rig.take();
    rig.change(|state| (state.is_secret, state.is_deaf) = (true, true));
    rig.close();
    wait(60_000).await;
    assert!(rig.take().is_empty());
    rig.change(|state| {
        (state.is_secret, state.is_deaf, state.down) = (false, false, vec![Key::KEY_TAB]);
    });
    wait(300).await;
    assert_eq!(rig.take(), ["-0xf"]);
    wait(1000).await;
    assert!(rig.take().is_empty(), "once is enough");
}

/// Such as a game with protection. Later, the button belongs to the user.
#[tokio::test(start_paused = true)]
async fn a_release_that_has_probably_arrived_is_not_repeated() {
    let mut rig = Rig::new(GAME);
    rig.change(|state| state.is_secret = true);
    rig.open(Key::BTN_RIGHT, Aim::Cursor);
    rig.take();
    rig.close();
    assert_eq!(rig.take(), ["button 0x10 0"]);
    wait(60_000).await;
    rig.change(|state| state.is_secret = false);
    wait(1000).await;
    rig.change(|state| state.down = vec![Key::BTN_RIGHT]);
    wait(1000).await;
    assert!(rig.take().is_empty());
}

#[tokio::test(start_paused = true)]
async fn the_next_touch_is_not_ended_by_a_late_release() {
    let mut rig = Rig::new(GAME);
    rig.open(Key::KEY_TAB, Aim::Cursor);
    rig.change(|state| state.refuses = true);
    rig.close();
    rig.change(|state| state.refuses = false);
    rig.take();
    rig.open(Key::KEY_TAB, Aim::Cursor);
    wait(1000).await;
    assert_eq!(rig.take(), ["+0xf"]);
    // With another button, the first one still has to go up.
    rig.change(|state| state.refuses = true);
    rig.close();
    rig.change(|state| state.refuses = false);
    rig.open(Key::KEY_Q, Aim::Cursor);
    wait(1000).await;
    assert_eq!(rig.take(), ["+0x10", "-0xf"]);
}

#[tokio::test(start_paused = true)]
async fn a_button_that_is_down_from_before_is_released() {
    let mut rig = Rig::new(GAME);
    rig.change(|state| state.down = vec![Key::KEY_TAB, Key::KEY_A]);
    let wheels = [Key::KEY_TAB, Key::KEY_Q].map(|hold| wheel(hold, Aim::Cursor));
    rig.grips.release_all(wheels);
    wait(1000).await;
    assert_eq!(rig.take(), ["-0xf"]);
}

#[tokio::test(start_paused = true)]
async fn a_button_from_before_is_also_released_in_a_game_with_protection() {
    let mut rig = Rig::new(GAME);
    rig.change(|state| (state.is_secret, state.down) = (true, vec![Key::KEY_TAB]));
    rig.grips.release_all([Key::KEY_TAB, Key::BTN_RIGHT].map(|hold| wheel(hold, Aim::Cursor)));
    rig.change(|state| state.down.clear());
    wait(1000).await;
    assert_eq!(rig.take(), ["-0xf"]);
    rig.change(|state| state.is_secret = false);
    wait(1000).await;
    assert!(rig.take().is_empty());
}

#[tokio::test(start_paused = true)]
async fn a_button_from_before_is_released_when_windows_tells_about_it() {
    let mut rig = Rig::new(GAME);
    // With a program of an administrator in front, no key seems to be down.
    rig.change(|state| state.is_deaf = true);
    rig.grips.release_all([wheel(Key::KEY_TAB, Aim::Cursor), wheel(Key::KEY_Q, Aim::Cursor)]);
    wait(1000).await;
    rig.change(|state| (state.is_deaf, state.down) = (false, vec![Key::KEY_TAB]));
    wait(1000).await;
    assert_eq!(rig.take(), ["-0xf"]);
}

/// Windows has one button for both names.
#[tokio::test(start_paused = true)]
async fn a_late_release_does_not_end_the_same_button_with_another_name() {
    for (first, second) in [(Key::BTN_SIDE, Key::BTN_BACK), (Key::BTN_FORWARD, Key::BTN_EXTRA)] {
        let mut rig = Rig::new(GAME);
        rig.open(first, Aim::Cursor);
        rig.change(|state| state.refuses = true);
        rig.close();
        rig.change(|state| state.refuses = false);
        rig.take();
        rig.open(second, Aim::Cursor);
        wait(1000).await;
        assert_eq!(rig.take().len(), 1, "{second:?}");
    }
}

/// Nothing can be tried again by then.
#[tokio::test(start_paused = true)]
async fn the_end_of_odial_releases_what_is_held() {
    let mut rig = Rig::new(GAME);
    rig.open(Key::KEY_TAB, Aim::Cursor);
    let state = rig.state.clone();
    drop(rig);
    assert_eq!(state.lock().unwrap().sent, ["+0xf", "-0xf"]);

    let mut rig = Rig::new(GAME);
    rig.open(Key::KEY_TAB, Aim::Cursor);
    rig.change(|state| state.refuses = true);
    rig.close();
    rig.change(|state| (state.refuses, state.down) = (false, vec![Key::KEY_TAB]));
    let state = rig.state.clone();
    drop(rig);
    assert_eq!(state.lock().unwrap().sent, ["+0xf", "-0xf"]);

    let mut rig = Rig::new(GAME);
    rig.open(Key::KEY_TAB, Aim::Cursor);
    rig.close();
    let state = rig.state.clone();
    drop(rig);
    assert_eq!(state.lock().unwrap().sent, ["+0xf", "-0xf"], "once is enough");
}

#[tokio::test(start_paused = true)]
async fn what_windows_cannot_hold_is_not_released_either() {
    let mut rig = Rig::new(GAME);
    rig.change(|state| state.down = vec![Key::KEY_TAB, Key::BTN_TL, Key::KEY_BRIGHTNESSUP]);
    rig.grips.release_all([
        wheel(Key::BTN_TL, Aim::RightStick),
        wheel(Key::KEY_BRIGHTNESSUP, Aim::Cursor),
        // The driver can have been there when odial was killed.
        wheel(Key::KEY_TAB, Aim::RightStick),
    ]);
    wait(1000).await;
    assert_eq!(rig.take(), ["-0xf"]);
}

// A controller

/// With a driver whose controller is ready.
fn rig_with_controller() -> Rig {
    let rig = Rig::new(GAME);
    rig.change(|state| state.controller = Controller::Ready);
    rig
}

#[tokio::test(start_paused = true)]
async fn the_stick_goes_back_after_the_button() {
    let mut rig = rig_with_controller();
    rig.open(Key::BTN_TL, Aim::RightStick);
    assert_eq!(rig.take(), ["0x100 0,0 0,0"]);
    rig.point(90.0);
    rig.point(0.0);
    assert_eq!(rig.take(), ["0x100 0,0 32767,0", "0x100 0,0 0,32767"]);
    rig.close();
    assert_eq!(rig.take(), ["0x0 0,0 0,32767"]);
    wait(50).await;
    assert!(rig.take().is_empty(), "the game still has to see where it points");
    wait(20).await;
    assert_eq!(rig.take(), ["0x0 0,0 0,0"]);
    wait(1000).await;
    assert!(rig.take().is_empty());
}

#[tokio::test(start_paused = true)]
async fn the_next_touch_finds_the_stick_in_its_middle() {
    let mut rig = rig_with_controller();
    rig.open(Key::BTN_TL2, Aim::LeftStick);
    rig.point(180.0);
    rig.close();
    let sent = ["0x0 trigger 0,0 0,0", "0x0 trigger 0,-32767 0,0", "0x0 0,-32767 0,0"];
    assert_eq!(rig.take(), sent);
    wait(30).await;
    rig.open(Key::BTN_TL, Aim::RightStick);
    assert_eq!(rig.take(), ["0x0 0,0 0,0", "0x100 0,0 0,0"]);
    wait(500).await;
    assert!(rig.take().is_empty(), "the time of the touch before does not count");
}

/// Somebody else has the mouse by then, but the stick is odial's own.
#[tokio::test(start_paused = true)]
async fn the_stick_also_goes_back_late() {
    let mut rig = rig_with_controller();
    rig.open(Key::BTN_TL, Aim::RightStick);
    rig.point(90.0);
    rig.close();
    rig.take();
    tokio::time::advance(Duration::from_secs(2)).await;
    wait(100).await;
    assert_eq!(rig.take(), ["0x0 0,0 0,0"]);
}

#[tokio::test(start_paused = true)]
async fn a_short_touch_leaves_the_stick_alone() {
    let mut rig = rig_with_controller();
    rig.open(Key::BTN_TL, Aim::RightStick);
    rig.close();
    wait(500).await;
    assert_eq!(rig.take(), ["0x100 0,0 0,0", "0x0 0,0 0,0"]);
}

#[tokio::test(start_paused = true)]
async fn a_key_goes_with_a_stick_and_a_button_of_a_controller_with_the_cursor() {
    let mut rig = rig_with_controller();
    rig.open(Key::KEY_Q, Aim::LeftStick);
    rig.point(270.0);
    rig.close();
    wait(100).await;
    assert_eq!(rig.take(), ["+0x10", "0x0 -32767,0 0,0", "-0x10", "0x0 0,0 0,0"]);
    rig.open(Key::BTN_TR, Aim::Cursor);
    rig.point(0.0);
    rig.close();
    wait(500).await;
    let sent = ["0x200 0,0 0,0", "at 959,390", "at 960,390", "0x0 0,0 0,0"];
    assert_eq!(rig.take(), sent);
}

#[tokio::test(start_paused = true)]
async fn a_controller_that_is_not_there_yet_is_left_alone() {
    let mut rig = Rig::new(GAME);
    rig.change(|state| state.controller = Controller::Coming);
    for (hold, aim) in [(Key::BTN_TL, Aim::RightStick), (Key::KEY_TAB, Aim::LeftStick)] {
        assert_eq!(rig.grips.does_nothing(&wheel(hold, aim)), None);
        rig.open(hold, aim);
        // The rest of this touch does nothing either.
        rig.change(|state| state.controller = Controller::Ready);
        rig.point(90.0);
        rig.close();
        wait(500).await;
        assert!(rig.take().is_empty(), "{hold:?}");
        rig.open(hold, aim);
        assert_eq!(rig.take().len(), 1, "the next one works");
        rig.close();
        rig.take();
        rig.change(|state| state.controller = Controller::Coming);
    }
}

#[tokio::test(start_paused = true)]
async fn everything_is_released_before_the_controller_goes() {
    for (hold, aim) in [(Key::BTN_TL, Aim::Cursor), (Key::KEY_TAB, Aim::RightStick)] {
        let mut rig = rig_with_controller();
        rig.grips.want_controller(true);
        rig.open(hold, aim);
        rig.take();
        rig.grips.want_controller(false);
        let sent = rig.take();
        let release = if hold == Key::KEY_TAB { "-0xf" } else { "0x0 0,0 0,0" };
        assert_eq!(sent, [release, "no controller"]);
        rig.point(90.0);
        rig.close();
        wait(500).await;
        assert!(rig.take().is_empty(), "the rest of the touch does nothing");
    }
    // A wheel without it goes on.
    let mut rig = rig_with_controller();
    rig.open(Key::KEY_TAB, Aim::Cursor);
    rig.take();
    rig.grips.want_controller(false);
    assert_eq!(rig.take(), ["no controller"]);
    rig.close();
    assert_eq!(rig.take(), ["-0xf"]);
}

#[tokio::test(start_paused = true)]
async fn the_mouse_comes_back_without_the_controller() {
    let mut rig = Rig::new(GAME);
    use_menu_at_cursor(&mut rig, 300).await;
    rig.take();
    rig.grips.want_controller(false);
    wait(500).await;
    assert_eq!(rig.take(), ["no controller", "by -150,0"]);
}

// The real Windows. This only asks, and has windows that nobody sees.

/// A window of this test without a frame, in pixels. It never comes to the screen.
struct Hidden(HWND);

impl Hidden {
    fn new(left: i32, top: i32, width: i32, height: i32) -> Self {
        let window = in_pixels(|| {
            // SAFETY: the class is one of Windows, and the texts live for ever.
            unsafe {
                CreateWindowExW(
                    WS_EX_NOACTIVATE,
                    w!("STATIC"),
                    None,
                    WS_POPUP,
                    left,
                    top,
                    width,
                    height,
                    None,
                    None,
                    None,
                    None,
                )
            }
        });
        Self(window.unwrap())
    }
}

impl Drop for Hidden {
    fn drop(&mut self) {
        // SAFETY: it belongs to this thread.
        unsafe { DestroyWindow(self.0) }.unwrap();
    }
}

#[test]
fn windows_tells_the_place_of_a_window() {
    let screens = WindowsDesk::default().view().screens;
    for (left, top, width, height) in [(100, 200, 300, 100), (0, 0, 640, 480), (40, 30, 201, 55)] {
        let window = Hidden::new(left, top, width, height);
        let view = view_of(window.0);
        let middle = (f64::from(left + width / 2), f64::from(top + height / 2));
        let (x, y) = (view.middle.0 - middle.0, view.middle.1 - middle.1);
        assert!((0.0..=0.5).contains(&x) && (0.0..=0.5).contains(&y), "{view:?}");
        assert_eq!(view.screens, screens);
    }
    // One that is gone, or none at all.
    let main = view_of(HWND::default());
    assert!(main.middle.0 >= 320.0 && main.middle.1 >= 240.0, "{main:?}");
}

/// 2.5 on the laptop that odial is for.
#[test]
fn windows_tells_the_scale_of_a_window() {
    let window = Hidden::new(10, 10, 200, 100);
    // SAFETY: only takes a window.
    let dots = in_pixels(|| unsafe { GetDpiForWindow(window.0) });
    assert!(dots >= 96, "{dots}");
    assert_eq!(view_of(window.0).scale, f64::from(dots) / 96.0);
}

#[test]
fn windows_tells_where_a_cursor_is_that_can_be_seen() {
    let ask = || {
        let mut info = CURSORINFO { cbSize: size_of::<CURSORINFO>() as u32, ..Default::default() };
        // SAFETY: it has the size that it says.
        in_pixels(|| unsafe { GetCursorInfo(&mut info) }).ok()?;
        let is_there = info.flags == CURSOR_SHOWING && !info.hCursor.is_invalid();
        is_there.then_some((info.ptScreenPos.x, info.ptScreenPos.y))
    };
    // Somebody can move the mouse meanwhile, or hide the cursor by typing.
    for _ in 0..1000 {
        let before = ask();
        let cursor = WindowsDesk::default().view().cursor;
        if before == ask() {
            return assert!(before.is_none() || cursor == before, "{cursor:?} {before:?}");
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    panic!("the mouse never stands still");
}

#[test]
fn windows_tells_whether_a_program_takes_input() {
    let own = Hidden::new(0, 0, 10, 10);
    assert_eq!(takes_input(own.0), Some(true), "this program has the same rights");
    // It belongs to Windows itself. Only an administrator can be told more about that.
    // SAFETY: always allowed.
    let desktop = unsafe { GetDesktopWindow() };
    assert_ne!(takes_input(desktop), Some(true));
    assert_eq!(takes_input(HWND::default()), None, "as while a prompt is in front");
}

#[test]
fn windows_tells_where_the_window_and_the_cursor_are() {
    let desk = WindowsDesk::default();
    let View { screens, middle, scale, cursor } = desk.view();
    println!("{screens:?} {middle:?} {scale} {cursor:?}");
    assert!(screens.width >= 640 && screens.height >= 480);
    assert!((1.0..=5.0).contains(&scale), "{scale}");
    let is_inside = |(x, y): (f64, f64)| {
        (0.0..=f64::from(screens.width)).contains(&(x - f64::from(screens.left)))
            && (0.0..=f64::from(screens.height)).contains(&(y - f64::from(screens.top)))
    };
    assert!(is_inside(middle));
    assert!(cursor.is_none_or(|(x, y)| is_inside((x.into(), y.into()))));
    // Nobody can hold this one.
    assert!(!desk.is_down(Key::KEY_F24));
    println!("takes input: {:?}", desk.takes_input());
    // Nobody has asked for one.
    assert!(!desk.has_controller());
    println!("driver for a controller: {}", desk.has_driver());
}
