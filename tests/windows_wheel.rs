//! The button that stays down for the radial menu of an app or game on Windows, and what points in
//! it. Nothing is sent: the desk of these tests only writes down what would be.

#![cfg(target_os = "windows")]

#[path = "shared/job.rs"]
mod job;

use std::fs;
use std::io;
use std::os::windows::io::AsRawHandle;
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use job::Job;

use odial::config::{Aim, Key, Wheel};
use odial::dial::Grip;
use odial::windows::output::MARK;
use odial::windows::wheel::{
    Area, Desk, Grips, View, WindowsDesk, does_nothing, in_pixels, takes_input, view_of,
};
use windows::Win32::Foundation::{HANDLE, HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    INPUT, INPUT_KEYBOARD, KEYEVENTF_KEYUP, MOUSEEVENTF_ABSOLUTE, MOUSEEVENTF_MOVE,
    MOUSEEVENTF_VIRTUALDESK,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CURSOR_SHOWING, CURSORINFO, CreateWindowExW, DefWindowProcW, DestroyWindow, GetCursorInfo,
    GetDesktopWindow, RegisterClassW, WNDCLASSW, WS_EX_NOACTIVATE, WS_POPUP,
};
use windows::core::{PCWSTR, w};

const SCREEN: Area = Area { left: 0, top: 0, width: 1920, height: 1080 };
/// A window in the middle of one screen, whose program hides the cursor.
const GAME: View =
    View { screens: SCREEN, middle: (960.0, 540.0), bounds: None, scale: 1.0, cursor: None };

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
        assert!(does_nothing(&wheel(hold, aim)).is_some(), "{hold:?}");
        rig.open(hold, aim);
        rig.point(90.0);
        wait(300).await;
        rig.close();
        wait(1000).await;
        assert!(rig.take().is_empty(), "{hold:?} {aim:?}");
    }
    for hold in [Key::KEY_TAB, Key::KEY_VOLUMEUP, Key::BTN_MIDDLE, Key::BTN_EXTRA] {
        assert_eq!(does_nothing(&wheel(hold, Aim::Mouse)), None, "{hold:?}");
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
    wait(500).await;
    assert!(rig.take().is_empty(), "the user has left the screen");
    use_menu_at_cursor(&mut rig, 300).await;
    rig.take();
    tokio::time::advance(Duration::from_secs(2)).await;
    wait(500).await;
    assert!(rig.take().is_empty(), "odial was stopped, so they may have left");
}

// A menu close to the edge of the window

/// Blender as far as its round menus go. One that does not fit is moved into the window, and the
/// entry is the one in the direction from there.
struct Blender {
    window: Area,
    scale: f64,
    /// Of the menu, to the left, up, to the right and down from its middle.
    room: [f64; 4],
    cursor: (i32, i32),
    /// The middle of the menu, if it is open.
    menu: Option<(f64, f64)>,
    picked: Vec<Option<usize>>,
}

impl Blender {
    /// Measured in version 5.3.1.
    const VIEW: [f64; 4] = [208.0, 135.0, 212.0, 135.5];

    fn get(&mut self, event: &str) {
        if let Some(place) = event.strip_prefix("at ") {
            let (x, y) = place.split_once(',').unwrap();
            self.cursor = (x.parse().unwrap(), y.parse().unwrap());
        } else if event == "+0x29" {
            let inside = |place: i32, from: i32, side: i32, [before, after]: [f64; 2]| {
                let (from, to) = (f64::from(from), f64::from(from + side));
                // The left and the top win if there is no room at all.
                f64::from(place).min(to - after * self.scale).max(from + before * self.scale)
            };
            let Area { left, top, width, height } = self.window;
            let [to_left, up, to_right, down] = self.room;
            let x = inside(self.cursor.0, left, width, [to_left, to_right]);
            self.menu = Some((x, inside(self.cursor.1, top, height, [up, down])));
        } else {
            assert_eq!(event, "-0x29");
            let middle = self.menu.take().unwrap();
            let way = (f64::from(self.cursor.0) - middle.0, f64::from(self.cursor.1) - middle.1);
            // Closer than that, it takes none.
            let entry = (way.0.atan2(-way.1).to_degrees() / 45.0).round() as i32;
            let is_far = way.0.hypot(way.1) >= 12.0 * self.scale;
            self.picked.push(is_far.then_some(entry.rem_euclid(8) as usize));
        }
    }
}

/// How the finger points at each entry.
struct Touch {
    milliseconds: u64,
    reach: f64,
    /// By how many degrees it misses the middle of the entry.
    beside: f64,
}

const TOUCH: Touch = Touch { milliseconds: 300, reach: 150.0, beside: 0.0 };

/// What odial sends in Blender if the finger touches the dial at this entry and lifts again.
async fn events_of(view: View, touch: &Touch, entry: usize) -> Vec<String> {
    let mut rig = Rig::new(view);
    let wheel = wheel(Key::KEY_GRAVE, Aim::Mouse);
    rig.grips.perform(Grip::Open(Wheel { back: true, reach: touch.reach, ..wheel }));
    rig.point(entry as f64 * 45.0 + touch.beside);
    wait(touch.milliseconds).await;
    rig.close();
    wait(100).await;
    rig.take()
}

/// Opens the menu at places near all edges and corners, and in the middle, and takes each entry.
async fn pick_everywhere(blender: &mut Blender, screens: Area, touch: Touch) {
    let Area { left, top, width, height } = blender.window;
    let across = [0, 5, 120, width / 2, width - 90, width - 1];
    let down = [0, 3, 80, height / 2, height - 1];
    for cursor in across.iter().flat_map(|x| down.iter().map(|y| (left + *x, top + *y))) {
        for entry in 0..8 {
            let (bounds, scale) = (Some(blender.window), blender.scale);
            let view = View { screens, bounds, scale, cursor: Some(cursor), ..GAME };
            blender.cursor = cursor;
            events_of(view, &touch, entry).await.iter().for_each(|event| blender.get(event));
            let picked = blender.picked.pop().unwrap();
            assert_eq!(picked, Some(entry), "from {cursor:?} in {:?}", blender.window);
            assert_eq!(blender.cursor, cursor, "it is back");
        }
    }
}

fn blender(window: Area, scale: f64) -> Blender {
    let room = Blender::VIEW;
    Blender { window, scale, room, cursor: (0, 0), menu: None, picked: vec![] }
}

#[tokio::test(start_paused = true)]
async fn blender_takes_the_entry_of_the_finger_also_at_the_edge_of_its_window() {
    // That of the laptop that odial is for, with a scale of 200 %, alone and with a second one on the
    // left of it.
    let laptop = Area { width: 2880, height: 1800, ..SCREEN };
    let both = Area { left: -1920, width: 1920 + 2880, ..laptop };
    for (window, scale, screens) in [
        (SCREEN, 1.0, SCREEN),
        (Area { left: 300, top: 100, width: 1000, height: 700 }, 1.0, SCREEN),
        // The menu does not fit in there at all.
        (Area { left: 300, top: 100, width: 300, height: 200 }, 1.0, SCREEN),
        (laptop, 2.0, laptop),
        (Area { left: -1920, ..SCREEN }, 1.0, both),
    ] {
        pick_everywhere(&mut blender(window, scale), screens, TOUCH).await;
    }
}

#[tokio::test(start_paused = true)]
async fn the_finger_can_miss_the_middle_of_an_entry_of_blender() {
    for reach in [60.0, 150.0, 400.0, 2000.0] {
        for beside in [-18.0, 18.0] {
            let touch = Touch { reach, beside, ..TOUCH };
            pick_everywhere(&mut blender(SCREEN, 1.0), SCREEN, touch).await;
        }
    }
}

/// The finger can lift while the mouse is still on its way. It must not take the entry on the side
/// where the cursor was.
#[tokio::test(start_paused = true)]
async fn a_quick_touch_at_the_edge_takes_the_right_entry_too() {
    for milliseconds in [20, 50, 100] {
        let touch = Touch { milliseconds, ..TOUCH };
        pick_everywhere(&mut blender(SCREEN, 1.0), SCREEN, touch).await;
    }
}

/// The mouse cannot go on beyond the edge of the screen. Then no entry is better than another one.
#[tokio::test(start_paused = true)]
async fn a_window_that_is_partly_off_the_screen_takes_no_wrong_entry() {
    let window = |left, top| Area { left, top, width: 1000, height: 700 };
    for (window, cursor, is_close) in [
        (window(1400, 300), (1915, 600), true),
        (window(300, 900), (800, 1070), true),
        (window(-600, 300), (2, 600), true),
        (window(300, -300), (800, 3), true),
        (window(1400, 300), (1610, 600), false),
    ] {
        let mut blender = blender(window, 1.0);
        for entry in 0..8 {
            let view = View { bounds: Some(window), cursor: Some(cursor), ..GAME };
            blender.cursor = cursor;
            events_of(view, &TOUCH, entry).await.iter().for_each(|event| blender.get(event));
            let picked = blender.picked.pop().unwrap();
            let is_right = picked == Some(entry) || is_close && picked.is_none();
            assert!(is_right, "{picked:?} and not {entry} from {cursor:?} in {window:?}");
            assert_eq!(blender.cursor, cursor);
        }
    }
}

/// So small that the middle of the menu would be outside of it.
#[tokio::test(start_paused = true)]
async fn the_mouse_also_stays_in_a_tiny_window_of_blender() {
    let window = Area { left: 300, top: 300, width: 200, height: 120 };
    for cursor in [(310, 310), (499, 419), (300, 300)] {
        for entry in 0..8 {
            let view = View { bounds: Some(window), cursor: Some(cursor), ..GAME };
            for event in events_of(view, &TOUCH, entry).await {
                let Some((x, y)) = event.strip_prefix("at ").and_then(|at| at.split_once(','))
                else {
                    continue;
                };
                let (x, y): (i32, i32) = (x.parse().unwrap(), y.parse().unwrap());
                let is_inside = (300..500).contains(&x) && (300..420).contains(&y);
                assert!(is_inside, "{event} from {cursor:?} to {entry}");
            }
        }
    }
}

/// Other menus of Blender are wider or narrower, and its preferences can make all of them larger or
/// smaller.
#[tokio::test(start_paused = true)]
async fn a_menu_of_another_size_works_at_the_edge_too() {
    for room in [
        [160.0, 135.0, 160.0, 135.0],
        [260.0, 135.0, 260.0, 135.0],
        Blender::VIEW.map(|room| room * 1.2),
        Blender::VIEW.map(|room| room / 1.2),
    ] {
        pick_everywhere(&mut Blender { room, ..blender(SCREEN, 1.0) }, SCREEN, TOUCH).await;
    }
}

/// The same with a real one, if `ODIAL_BLENDER` says where it is. Its window opens behind the others
/// for about 40 seconds, and it gets the events from a script, not from Windows.
#[tokio::test(start_paused = true)]
async fn a_real_blender_takes_the_entry_of_the_finger_too() {
    const VIEWS: [&str; 8] =
        ["Top", "Back", "Right", "View Selected", "Bottom", "View Camera", "Left", "Front"];
    let Some(program) = std::env::var_os("ODIAL_BLENDER") else {
        return eprintln!("not tried, because ODIAL_BLENDER is not set");
    };
    let folder = tempfile::tempdir().unwrap();
    let job = Job::new();
    let script = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/blender/view.py");
    let mut process = Command::new(program)
        .args(["--factory-startup", "--enable-event-simulate", "--no-window-focus"])
        .args(["--window-geometry", "60", "60", "1600", "1000", "--python", script, "--"])
        .arg(folder.path())
        // Without these, it would replace the last session of the user.
        .envs(["BLENDER_USER_RESOURCES", "TMP", "TEMP"].map(|name| (name, folder.path())))
        .stdout(Stdio::null())
        .spawn()
        .unwrap();
    job.add(HANDLE(process.as_raw_handle()));
    let mut read = |name: &str| {
        let (file, start) = (folder.path().join(name), Instant::now());
        while !file.exists() {
            assert!(start.elapsed() < Duration::from_secs(90), "Blender takes too long");
            assert_eq!(process.try_wait().unwrap(), None, "Blender has ended");
            std::thread::sleep(Duration::from_millis(50));
        }
        fs::read_to_string(file).unwrap()
    };

    let window = read("window");
    let [width, height, scale] =
        window.split(' ').map(|number| number.parse().unwrap()).collect::<Vec<f64>>()[..]
    else {
        panic!("{window}")
    };
    let area = Area { left: 0, top: 0, width: width as i32, height: height as i32 };
    let (mut uses, mut expected) = (vec![], vec![]);
    for x in [3, area.width / 2, area.width - 4] {
        for y in [3, area.height / 2, area.height - 4] {
            for (entry, name) in VIEWS.iter().enumerate() {
                let (bounds, cursor) = (Some(area), Some((x, y)));
                let view = View { screens: area, bounds, scale, cursor, ..GAME };
                let events = events_of(view, &TOUCH, entry).await;
                uses.push(format!("{x},{y};{}", events.join(";")));
                expected.push(format!("{x},{y}: {name}"));
            }
        }
    }
    // The whole file at once: Blender waits for it.
    fs::write(folder.path().join("new"), uses.join("\n")).unwrap();
    fs::rename(folder.path().join("new"), folder.path().join("events")).unwrap();
    let picked = read("picked");
    let places = expected.iter().map(|name| name.split(':').next().unwrap());
    let picked: Vec<_> =
        places.zip(picked.lines()).map(|(place, name)| format!("{place}: {name}")).collect();
    assert_eq!(picked, expected);
}

#[tokio::test(start_paused = true)]
async fn the_mouse_first_goes_to_the_middle_of_a_menu_that_was_moved() {
    for (cursor, middle, last) in [
        ((500, 400), None, "at 650,400"),
        ((3, 400), Some("at 210,400"), "at 360,400"),
        ((990, 790), Some("at 790,665"), "at 940,665"),
    ] {
        let bounds = Some(Area { left: 0, top: 0, width: 1000, height: 800 });
        let mut rig = Rig::new(View { bounds, cursor: Some(cursor), ..GAME });
        // It is there too if the cursor shall not come back.
        rig.open(Key::KEY_Z, Aim::Mouse);
        assert_eq!(rig.take(), ["+0x2c"], "Blender has to see the place of the cursor");
        rig.point(90.0);
        assert_eq!(rig.take(), middle.as_slice());
        wait(300).await;
        rig.close();
        wait(300).await;
        let sent = rig.take();
        assert_eq!(sent[sent.len() - 2..], [last, "-0x2c"]);
    }
}

/// Blender hears nothing of a cursor outside.
#[tokio::test(start_paused = true)]
async fn the_mouse_stays_in_the_window_of_blender() {
    let bounds = Some(Area { left: 400, top: 300, width: 1000, height: 600 });
    for (degrees, last) in [(0.0, "at 800,300"), (180.0, "at 800,899")] {
        let cursor = Some((800, if degrees == 0.0 { 310 } else { 890 }));
        let mut rig = Rig::new(View { bounds, cursor, ..GAME });
        rig.open(Key::KEY_Z, Aim::Mouse);
        rig.point(degrees);
        wait(300).await;
        assert_eq!(rig.take().last().unwrap(), last);
    }
}

/// The app in front can be another one by then, such as that of a message.
#[tokio::test(start_paused = true)]
async fn a_cursor_outside_of_the_window_is_not_moved_into_it() {
    let bounds = Some(Area { left: 800, top: 400, width: 1000, height: 600 });
    let mut rig = Rig::new(View { bounds, ..APP });
    rig.open(Key::KEY_Z, Aim::Mouse);
    rig.point(90.0);
    wait(300).await;
    assert_eq!(rig.take()[1], "at 315,200");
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
        // odial never holds this one, so it belongs to the user.
        wheel(Key::KEY_TAB, Aim::RightStick),
    ]);
    wait(1000).await;
    assert!(rig.take().is_empty());
}

// The real Windows. This only asks, and has windows that nobody sees.

/// A window of this test without a frame, in pixels. It never comes to the screen.
struct Hidden(HWND);

impl Hidden {
    fn new(left: i32, top: i32, width: i32, height: i32) -> Self {
        Self::of(w!("STATIC"), left, top, width, height)
    }

    fn of(class: PCWSTR, left: i32, top: i32, width: i32, height: i32) -> Self {
        let window = in_pixels(|| {
            // SAFETY: the class exists, and the texts live for ever.
            unsafe {
                CreateWindowExW(
                    WS_EX_NOACTIVATE,
                    class,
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
    let screens = WindowsDesk.view().screens;
    for (left, top, width, height) in [(100, 200, 300, 100), (0, 0, 640, 480), (40, 30, 201, 55)] {
        let window = Hidden::new(left, top, width, height);
        let view = view_of(window.0);
        let middle = (f64::from(left + width / 2), f64::from(top + height / 2));
        let (x, y) = (view.middle.0 - middle.0, view.middle.1 - middle.1);
        assert!((0.0..=0.5).contains(&x) && (0.0..=0.5).contains(&y), "{view:?}");
        assert_eq!(view.screens, screens);
        assert_eq!(view.bounds, None, "only Blender moves its menus");
    }
    // One that is gone, or none at all.
    let main = view_of(HWND::default());
    assert!(main.middle.0 >= 320.0 && main.middle.1 >= 240.0, "{main:?}");
    assert_eq!(main.bounds, None);
}

#[test]
fn a_window_of_blender_is_known_by_its_class() {
    let class = w!("GHOST_WindowClass");
    let kind = WNDCLASSW { lpfnWndProc: Some(handle), lpszClassName: class, ..Default::default() };
    // SAFETY: the name lives for ever, and the class is gone with this program.
    assert_ne!(unsafe { RegisterClassW(&kind) }, 0);
    let window = Hidden::of(class, 100, 200, 300, 100);
    let bounds = Area { left: 100, top: 200, width: 300, height: 100 };
    assert_eq!(view_of(window.0).bounds, Some(bounds));
}

extern "system" fn handle(window: HWND, message: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    // SAFETY: these come from Windows.
    unsafe { DefWindowProcW(window, message, w, l) }
}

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
        let cursor = WindowsDesk.view().cursor;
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
    let desk = WindowsDesk;
    let View { screens, middle, bounds: _, scale, cursor } = desk.view();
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
}
