use std::sync::Arc;
use std::time::{Duration, Instant};

use odial::config::{Action, Aim, Config, Key, Layout, Modifier, Profile, Wheel};
use odial::dial::{Dial, Direction, Effect, Feedback, Grip};
use odial::touch::{Point, Touch};

const NOTHING: [bool; 0] = [];
const NO_SCROLL: [i32; 0] = [];
const FAR_CORNER: Point = Point { x: 4000.0, y: 2400.0 };
const CENTER: f64 = 500.0;
const RING: f64 = 300.0;
const ICON: Point = Point { x: 3900.0, y: 100.0 };
const ELSEWHERE: Point = Point { x: 2000.0, y: 1500.0 };
const BUTTON: Point = Point { x: CENTER, y: CENTER };

const LAYOUT: Layout = Layout {
    icon_width: 250.0,
    icon_height: 250.0,
    center_x: CENTER,
    center_y: CENTER,
    diameter: 900.0,
    button_diameter: 300.0,
};

/// Clockwise is +1, counterclockwise is -1.
const ONE: &str = r#"
[[default.function]]
title = "Wheel"
threshold = 30
clockwise = { scroll = 1 }
counterclockwise = { scroll = -1 }
press = { scroll = 50 }
"#;

const MENU: &str = r#"
[[default.function]]
title = "First"
threshold = 30
clockwise = { scroll = 1 }

[[default.function]]
title = "Second"
clockwise = { scroll = 2 }

[[default.function]]
title = "Third"
press = { scroll = 3 }
"#;

/// Cannot be turned, only run.
const PROGRAM: &str = "[[default.function]]\ntitle = \"Program\"\npress = { scroll = 7 }\n";

fn profile(text: &str) -> Arc<Profile> {
    Arc::new(Config::parse(text).unwrap().default)
}

/// A point on the ring, in degrees clockwise from the top.
fn at(degrees: f64) -> Point {
    at_radius(degrees, RING)
}

fn at_radius(degrees: f64, radius: f64) -> Point {
    let (sin, cos) = degrees.to_radians().sin_cos();
    Point { x: CENTER + radius * sin, y: CENTER - radius * cos }
}

struct Rig {
    dial: Dial,
    now: Instant,
}

impl Rig {
    fn off(functions: &str) -> Self {
        let mut settings = Config::parse(functions).unwrap().settings;
        // Otherwise it never switches off by itself.
        if !functions.contains("[settings]") {
            settings.idle_timeout = Some(Duration::from_secs(120));
        }
        Self {
            dial: Dial::new(settings, LAYOUT, FAR_CORNER, profile(functions)),
            now: Instant::now(),
        }
    }

    /// On, and closed again after the swipe has opened it.
    fn on(functions: &str) -> Self {
        let mut rig = Self::off(functions);
        rig.flick();
        assert!(closes(&rig.press()));
        rig
    }

    /// On, and opened by a touch that has ended. Nothing is selected.
    fn open(functions: &str) -> Self {
        let mut rig = Self::on(functions);
        rig.down(at(315.0));
        rig.up();
        rig
    }

    fn wait(&mut self, seconds: f64) -> Vec<Effect> {
        self.now += Duration::from_secs_f64(seconds);
        self.dial.tick(self.now)
    }

    fn touch(&mut self, touch: Touch) -> Vec<Effect> {
        self.now += Duration::from_millis(1);
        self.dial.touch(touch, self.now)
    }

    fn down(&mut self, point: Point) -> Vec<Effect> {
        self.touch(Touch::Down(point))
    }

    fn slide(&mut self, point: Point) -> Vec<Effect> {
        self.touch(Touch::Move(point))
    }

    fn up(&mut self) -> Vec<Effect> {
        self.touch(Touch::Up)
    }

    /// The shortest swipe.
    fn flick(&mut self) -> Vec<Effect> {
        let mut effects = self.down(ICON);
        effects.extend(self.slide(ELSEWHERE));
        effects.extend(self.up());
        effects
    }

    fn press(&mut self) -> Vec<Effect> {
        let mut effects = self.down(BUTTON);
        effects.extend(self.up());
        effects
    }

    /// Slides along the ring in small steps and returns the scroll steps that ran.
    fn turn(&mut self, from: f64, to: f64) -> Vec<i32> {
        let count = ((to - from).abs() / 5.0).ceil();
        let mut effects = Vec::new();
        for i in 1..=count as i32 {
            // The tiny overshoot keeps exact multiples clear of rounding errors.
            let end = to + (to - from).signum() * 0.01;
            effects.extend(self.slide(at(from + (end - from) * f64::from(i) / count)));
        }
        scrolls(&effects)
    }
}

fn scrolls(effects: &[Effect]) -> Vec<i32> {
    let scroll = |effect: &Effect| match effect {
        Effect::Run(Action::Scroll(steps)) => Some(*steps),
        _ => None,
    };
    effects.iter().filter_map(scroll).collect()
}

fn switches(effects: &[Effect]) -> Vec<bool> {
    let switch = |effect: &Effect| match effect {
        Effect::Switch(on) => Some(*on),
        _ => None,
    };
    effects.iter().filter_map(switch).collect()
}

fn holds(effects: &[Effect]) -> Vec<bool> {
    let hold = |effect: &Effect| match effect {
        Effect::HoldPointer(hold) => Some(*hold),
        _ => None,
    };
    effects.iter().filter_map(hold).collect()
}

fn views(effects: &[Effect]) -> Vec<(Option<usize>, Option<usize>)> {
    let view = |effect: &Effect| match effect {
        Effect::Feedback(Feedback::View { selected, active, .. }) => Some((*selected, *active)),
        _ => None,
    };
    effects.iter().filter_map(view).collect()
}

/// The group, the selected and the open function of each picture.
fn pictures(effects: &[Effect]) -> Vec<(Option<usize>, Option<usize>, Option<usize>)> {
    let picture = |effect: &Effect| match effect {
        Effect::Feedback(Feedback::View { group, selected, active }) => {
            Some((*group, *selected, *active))
        }
        _ => None,
    };
    effects.iter().filter_map(picture).collect()
}

fn closes(effects: &[Effect]) -> bool {
    effects.contains(&Effect::Feedback(Feedback::Closed))
}

// Corner icon

#[test]
fn holding_the_icon_does_nothing() {
    for mut rig in [Rig::off(ONE), Rig::on(&format!("[settings]\nidle_timeout = 0\n{ONE}"))] {
        assert_eq!(rig.down(ICON), []);
        assert_eq!(rig.dial.deadline(), None);
        assert_eq!(rig.wait(60.0), []);
        assert_eq!(rig.up(), []);
    }
}

// Swipe from the corner icon

/// A part of the way from the icon to the centre of the touchpad, turned by some degrees.
fn towards_centre(part: f64, turned: f64) -> Point {
    let (x, y) = (2000.0 - ICON.x, 1200.0 - ICON.y);
    let (sin, cos) = turned.to_radians().sin_cos();
    Point { x: ICON.x + part * (x * cos - y * sin), y: ICON.y + part * (x * sin + y * cos) }
}

/// Goes from the icon to part `to` of the way in 20 steps.
fn swipe(rig: &mut Rig, to: f64, turned: f64, seconds: f64) -> Vec<Effect> {
    let mut effects = rig.down(ICON);
    for step in 1..=20 {
        effects.extend(rig.wait(seconds / 20.0 - 0.001));
        effects.extend(rig.slide(towards_centre(to * f64::from(step) / 20.0, turned)));
    }
    effects
}

#[test]
fn a_swipe_from_the_icon_to_the_centre_switches_on_and_off() {
    let mut rig = Rig::off(ONE);
    for on in [true, false, true] {
        assert_eq!(switches(&swipe(&mut rig, 1.0, 0.0, 0.3)), [on]);
        assert_eq!(rig.up(), []);
        assert_eq!(rig.wait(4.0), []);
    }
}

#[test]
fn a_swipe_may_be_short_and_a_little_off_course() {
    for (to, turned, seconds) in
        [(0.22, 0.0, 0.2), (0.6, 15.0, 0.3), (0.6, -25.0, 0.3), (1.0, 0.0, 0.95), (0.22, 0.0, 0.9)]
    {
        let mut rig = Rig::off(ONE);
        assert_eq!(switches(&swipe(&mut rig, to, turned, seconds)), [true], "{to} {turned}");
    }
    // The touchpad may report only its start and end.
    let mut rig = Rig::off(ONE);
    rig.down(ICON);
    assert_eq!(switches(&rig.slide(ELSEWHERE)), [true]);
}

#[test]
fn other_movements_from_the_icon_are_no_swipe() {
    for (to, turned, seconds) in
        [(0.18, 0.0, 0.2), (1.0, 35.0, 0.3), (1.0, -35.0, 0.3), (0.3, 0.0, 3.0), (0.22, 0.0, 1.2)]
    {
        let mut rig = Rig::off(ONE);
        assert_eq!(swipe(&mut rig, to, turned, seconds), [], "{to} {turned} {seconds}");
        rig.up();
        assert_eq!(rig.wait(5.0), []);
    }
}

#[test]
fn turning_into_the_right_direction_later_is_no_swipe() {
    let mut rig = Rig::off(ONE);
    rig.down(ICON);
    // Along the right edge first, farther than a swipe has to be.
    assert_eq!(rig.slide(Point { x: 3900.0, y: 1800.0 }), []);
    assert_eq!(rig.slide(ELSEWHERE), []);
}

#[test]
fn a_second_finger_or_another_start_is_no_swipe() {
    let mut rig = Rig::off(ONE);
    rig.down(ICON);
    rig.slide(towards_centre(0.15, 0.0));
    assert_eq!(rig.touch(Touch::Cancel), []);
    rig.down(Point { x: 3700.0, y: 100.0 });
    assert_eq!(rig.slide(ICON), []);
    assert_eq!(rig.slide(ELSEWHERE), []);
}

#[test]
fn a_swipe_that_goes_on_to_the_dial_does_not_use_it() {
    let mut rig = Rig::off(MENU);
    assert_eq!(switches(&swipe(&mut rig, 0.5, 0.0, 0.2)), [true]);
    assert_eq!(rig.slide(at(45.0)), []);
    assert_eq!(rig.slide(BUTTON), []);
    assert_eq!(rig.up(), []);
    assert_eq!(views(&rig.down(at(135.0))), [(Some(1), None)]);
}

/// Seen from the icon, the centre is not far below the horizontal.
#[test]
fn moving_the_pointer_along_the_top_is_no_swipe() {
    let real = Point { x: 4010.0, y: 2443.0 };
    for (x, y) in [(3765.0, 5.0), (3765.0, 245.0), (3890.0, 120.0), (4010.0, 0.0), (4010.0, 245.0)]
    {
        for (down, expected) in
            [(-0.05, NOTHING.as_slice()), (0.0, &[]), (0.1, &[]), (0.17, &[]), (0.35, &[true])]
        {
            let settings = Config::parse(ONE).unwrap().settings;
            let mut dial = Dial::new(settings, LAYOUT, real, profile(ONE));
            let start = Instant::now();
            dial.touch(Touch::Down(Point { x, y }), start);
            let mut effects = Vec::new();
            for step in 1..=10 {
                let left = 100.0 * f64::from(step);
                let point = Point { x: x - left, y: y + left * down };
                let now = start + Duration::from_millis(20 * step as u64);
                effects.extend(dial.touch(Touch::Move(point), now));
            }
            assert_eq!(switches(&effects), expected, "from {x} {y}, {down} down");
        }
    }
}

#[test]
fn a_swipe_survives_a_profile_change_but_not_a_shutdown() {
    let mut rig = Rig::off(ONE);
    rig.down(ICON);
    rig.slide(towards_centre(0.15, 0.0));
    rig.dial.set_profile(profile(MENU));
    assert_eq!(switches(&rig.slide(towards_centre(0.3, 0.0))), [true]);
    let mut rig = Rig::off(ONE);
    rig.down(ICON);
    rig.slide(towards_centre(0.15, 0.0));
    rig.dial.shut_down();
    assert_eq!(rig.slide(towards_centre(0.3, 0.0)), []);
}

/// Files with them stay valid.
#[test]
fn the_earlier_settings_of_the_icon_do_nothing() {
    let mut rig = Rig::off(&format!("[settings]\nswipe = false\nactivation_time = 0.2\n{ONE}"));
    rig.down(ICON);
    assert_eq!(rig.wait(0.5), []);
    rig.up();
    assert_eq!(switches(&rig.flick()), [true]);
}

// Idle

#[test]
fn the_dial_switches_off_when_idle() {
    let mut rig = Rig::on(ONE);
    let lifted = rig.now;
    assert_eq!(rig.dial.deadline(), Some(lifted + Duration::from_secs(120)));
    assert_eq!(rig.wait(119.9), []);
    assert_eq!(switches(&rig.wait(0.1)), [false]);
    assert_eq!(rig.dial.deadline(), None);
}

#[test]
fn touching_postpones_the_idle_switch_off() {
    let mut rig = Rig::on(ONE);
    rig.wait(100.0);
    rig.down(ELSEWHERE);
    assert_eq!(rig.wait(500.0), []);
    rig.up();
    assert_eq!(rig.wait(119.0), []);
    assert_eq!(switches(&rig.wait(1.0)), [false]);
}

#[test]
fn zero_idle_timeout_means_never() {
    let mut rig = Rig::on(&format!("[settings]\nidle_timeout = 0\n{ONE}"));
    assert_eq!(rig.dial.deadline(), None);
    assert_eq!(rig.wait(1e6), []);
}

// Hiding when unused

const HIDDEN: [Effect; 1] = [Effect::Feedback(Feedback::Closed)];

#[test]
fn an_unused_dial_hides_and_switches_off_later() {
    for functions in [ONE, MENU] {
        let mut rig = Rig::open(functions);
        let lifted = rig.now;
        assert_eq!(rig.dial.deadline(), Some(lifted + Duration::from_secs(5)));
        assert_eq!(rig.wait(4.9), []);
        assert_eq!(rig.wait(0.1), HIDDEN);
        assert_eq!(rig.dial.deadline(), Some(lifted + Duration::from_secs(120)));
        assert_eq!(rig.wait(114.9), [], "only once");
        assert_eq!(switches(&rig.wait(0.1)), [false]);
    }
}

#[test]
fn a_dial_that_is_not_on_the_screen_does_not_hide() {
    let mut rig = Rig::on(MENU);
    assert_eq!(rig.wait(60.0), []);
    rig.press();
    assert!(closes(&rig.press()));
    assert_eq!(rig.wait(60.0), []);
}

#[test]
fn moving_the_pointer_does_not_keep_the_dial_on_the_screen() {
    let mut rig = Rig::open(MENU);
    rig.wait(3.0);
    assert_eq!(rig.down(ELSEWHERE), []);
    assert_eq!(rig.wait(1.0), []);
    assert_eq!(rig.wait(1.0), HIDDEN, "with the finger still moving the pointer");
    assert_eq!(rig.up(), []);
    // The idle time counts from that touch, as ever.
    assert_eq!(rig.wait(119.0), []);
    assert_eq!(switches(&rig.wait(1.0)), [false]);
}

#[test]
fn a_second_finger_elsewhere_does_not_bring_a_hidden_dial_back() {
    let mut rig = Rig::on(MENU);
    rig.down(at(200.0));
    rig.up();
    rig.wait(4.5);
    rig.down(ELSEWHERE);
    assert_eq!(rig.wait(0.5), HIDDEN);
    assert_eq!(rig.touch(Touch::Cancel), []);
}

#[test]
fn a_very_late_timer_switches_off_instead_of_hiding() {
    let mut rig = Rig::open(MENU);
    rig.now += Duration::from_secs(200);
    assert_eq!(switches(&rig.press()), [false]);
}

#[test]
fn a_finger_on_the_dial_keeps_it_on_the_screen() {
    for (functions, point) in [(ONE, at(0.0)), (MENU, at(45.0)), (MENU, BUTTON)] {
        let mut rig = Rig::open(functions);
        rig.down(point);
        if point == BUTTON {
            // That opens the settings.
            rig.wait(1.0);
        }
        assert_eq!(rig.dial.deadline(), None);
        assert_eq!(rig.wait(60.0), []);
        rig.touch(if point == BUTTON { Touch::Cancel } else { Touch::Up });
        assert_eq!(rig.wait(4.9), []);
        assert_eq!(rig.wait(0.1), HIDDEN);
    }
}

#[test]
fn a_finger_that_no_longer_turns_still_keeps_the_dial() {
    let mut rig = Rig::open(ONE);
    rig.down(at(0.0));
    rig.dial.set_profile(profile(MENU));
    assert_eq!(rig.wait(60.0), []);
    rig.up();
    assert_eq!(rig.wait(5.0), HIDDEN);
}

#[test]
fn one_press_leads_from_a_function_without_the_picture_to_the_menu() {
    let menu = format!(
        "{MENU}\n[[default.function]]\ntitle = \"Fourth\"\n\
                        clockwise = {{ scroll = 4 }}\nshow = false\n"
    );
    for hides in [false, true] {
        let mut rig = Rig::open(&menu);
        rig.down(at(315.0));
        rig.up();
        assert_eq!(views(&rig.press()).last(), Some(&(Some(3), Some(3))));
        assert_eq!(rig.wait(if hides { 5.0 } else { 1.0 }) == HIDDEN, hides);
        assert_eq!(views(&rig.press()).last(), Some(&(None, None)), "after it has hidden: {hides}");
    }
}

#[test]
fn the_swipe_works_while_the_dial_hides() {
    let mut rig = Rig::open(MENU);
    rig.wait(4.5);
    rig.down(ICON);
    assert_eq!(rig.wait(0.6), HIDDEN);
    assert_eq!(switches(&rig.slide(ELSEWHERE)), [false]);
}

#[test]
fn hiding_forgets_what_is_highlighted_in_the_menu() {
    let mut rig = Rig::on(MENU);
    rig.down(at(200.0));
    rig.up();
    assert_eq!(rig.wait(5.0), HIDDEN);
    let effects = rig.press();
    assert_eq!((scrolls(&effects), views(&effects)), (vec![], vec![(None, None)]));
    assert!(closes(&rig.press()));
}

/// The menu with its first function open, hidden.
fn hidden_function() -> Rig {
    let mut rig = Rig::on(MENU);
    rig.down(at(45.0));
    rig.up();
    rig.press();
    assert_eq!(rig.wait(5.0), HIDDEN);
    rig
}

#[test]
fn a_hidden_function_goes_on_turning() {
    let mut rig = hidden_function();
    assert_eq!(views(&rig.down(at(0.0))), [(Some(0), Some(0))]);
    assert_eq!(rig.turn(0.0, 60.0), [1, 1]);
}

#[test]
fn the_centre_only_shows_a_hidden_function() {
    let mut rig = hidden_function();
    let effects = rig.press();
    assert_eq!((views(&effects), closes(&effects)), (vec![(Some(0), Some(0))], false));
    assert_eq!(views(&rig.press()), [(None, None)], "back to the menu, as always");
    assert!(closes(&rig.press()));
}

#[test]
fn a_second_finger_does_not_lose_a_hidden_function() {
    let mut rig = hidden_function();
    rig.down(at(0.0));
    assert!(closes(&rig.touch(Touch::Cancel)));
    assert_eq!(views(&rig.down(at(0.0))), [(Some(0), Some(0))]);
}

#[test]
fn another_window_or_switching_off_ends_a_hidden_function() {
    let mut rig = hidden_function();
    assert_eq!(rig.dial.set_profile(profile(&MENU.replace("Third", "Other"))), []);
    assert_eq!(views(&rig.press()), [(None, None)]);
    let mut rig = hidden_function();
    rig.flick();
    assert_eq!(views(&rig.flick()), [(None, None)]);
}

#[test]
fn a_late_timer_still_hides_before_the_next_touch() {
    let mut rig = Rig::on(MENU);
    rig.down(at(200.0));
    rig.up();
    rig.now += Duration::from_secs(6);
    let effects = rig.press();
    assert_eq!(scrolls(&effects), NO_SCROLL, "the press only shows the menu");
    assert_eq!(views(&effects), [(None, None)]);
}

/// What the caller does while a settings window is open.
#[test]
fn a_dial_that_is_to_stay_starts_its_times_again() {
    for functions in [ONE, MENU] {
        let mut rig = Rig::open(functions);
        rig.now += Duration::from_secs(4);
        assert!(!rig.dial.is_unused(rig.now));
        rig.now += Duration::from_secs(1);
        assert!(rig.dial.is_unused(rig.now));
        rig.dial.stay(rig.now);
        assert!(!rig.dial.is_unused(rig.now));
        assert_eq!(rig.wait(4.9), []);
        assert_eq!(rig.wait(0.1), HIDDEN);
        assert_eq!(rig.wait(114.9), []);
        assert!(!rig.dial.is_unused(rig.now));
        rig.now += Duration::from_millis(100);
        assert!(rig.dial.is_unused(rig.now), "closed, but still on");
        rig.dial.stay(rig.now);
        assert_eq!(rig.wait(119.9), []);
        assert_eq!(switches(&rig.wait(0.1)), [false]);
    }
}

#[test]
fn staying_changes_nothing_else() {
    let mut rig = Rig::off(MENU);
    assert!(!rig.dial.is_unused(rig.now));
    rig.dial.stay(rig.now);
    assert_eq!(rig.dial.deadline(), None, "off stays off");

    // A finger on the dial is a use of its own.
    let mut rig = Rig::open(MENU);
    rig.down(at(45.0));
    rig.now += Duration::from_secs(300);
    assert!(!rig.dial.is_unused(rig.now));
    rig.dial.stay(rig.now);
    rig.up();
    assert_eq!(views(&rig.press()), [(Some(0), Some(0))], "the selection is still there");
}

#[test]
fn the_hiding_time_can_be_changed() {
    let mut rig = Rig::open(&format!("[settings]\nhide_after = 20\n{MENU}"));
    assert_eq!(rig.wait(19.9), []);
    assert_eq!(rig.wait(0.1), HIDDEN);
    let mut rig = Rig::open(&format!("[settings]\nhide_after = 0\nidle_timeout = 120\n{MENU}"));
    assert_eq!(rig.wait(119.9), []);
    assert_eq!(switches(&rig.wait(0.1)), [false]);
    // Longer than the idle time: the dial just switches off.
    let mut rig = Rig::open(&format!("[settings]\nhide_after = 300\nidle_timeout = 120\n{MENU}"));
    assert_eq!(rig.wait(120.0), [Effect::Switch(false)]);
}

// Holding the pointer

#[test]
fn the_pointer_is_held_during_dial_touches() {
    let mut rig = Rig::on(ONE);
    for end in [Touch::Up, Touch::Cancel] {
        assert_eq!(holds(&rig.down(at(0.0))), [true]);
        assert_eq!(holds(&rig.slide(ELSEWHERE)), NOTHING);
        assert_eq!(holds(&rig.touch(end)), [false]);
        assert_eq!(holds(&rig.down(BUTTON)), [true]);
        assert_eq!(holds(&rig.touch(end)), [false]);
    }
}

#[test]
fn touches_from_elsewhere_do_not_use_the_dial() {
    let mut rig = Rig::on(ONE);
    let mut effects = rig.down(ELSEWHERE);
    effects.extend(rig.slide(at(0.0)));
    assert_eq!(rig.turn(0.0, 360.0), NO_SCROLL);
    effects.extend(rig.slide(BUTTON));
    effects.extend(rig.up());
    assert_eq!(effects, []);
}

#[test]
fn nothing_happens_while_the_dial_is_off() {
    let mut rig = Rig::off(ONE);
    assert_eq!(rig.down(at(0.0)), []);
    assert_eq!(rig.turn(0.0, 360.0), NO_SCROLL);
    assert_eq!(rig.up(), []);
    assert_eq!(rig.press(), []);
}

// Rotation

#[test]
fn rotation_steps_carry_the_remainder() {
    let mut rig = Rig::on(ONE);
    rig.down(at(10.0));
    assert_eq!(rig.turn(10.0, 85.0), [1, 1]);
    assert_eq!(rig.turn(85.0, 100.0), [1]);
}

#[test]
fn rotation_works_both_ways_across_the_top() {
    let mut rig = Rig::on(ONE);
    rig.down(at(330.0));
    assert_eq!(rig.turn(330.0, 390.0), [1, 1]);
    rig.up();
    rig.down(at(30.0));
    assert_eq!(rig.turn(30.0, -30.0), [-1, -1]);
}

#[test]
fn an_exact_step_keeps_its_direction() {
    let mut rig = Rig::on(&ONE.replace("threshold = 30", "threshold = 90"));
    let (top, right) = (Point { x: CENTER, y: 200.0 }, Point { x: 800.0, y: CENTER });
    rig.down(right);
    assert_eq!(scrolls(&rig.slide(top)), [-1]);
    assert_eq!(scrolls(&rig.slide(right)), [1]);
}

#[test]
fn turning_back_undoes_collected_degrees() {
    let mut rig = Rig::on(ONE);
    rig.down(at(0.0));
    assert_eq!(rig.turn(0.0, 25.0), NO_SCROLL);
    assert_eq!(rig.turn(25.0, -25.0), NO_SCROLL);
    assert_eq!(rig.turn(-25.0, -31.0), [-1]);
}

#[test]
fn each_touch_starts_from_zero() {
    let mut rig = Rig::on(ONE);
    for _ in 0..5 {
        rig.down(at(0.0));
        assert_eq!(rig.turn(0.0, 25.0), NO_SCROLL);
        rig.up();
    }
}

#[test]
fn crossing_the_centre_is_not_rotation() {
    let mut rig = Rig::on(ONE);
    rig.down(at(0.0));
    rig.slide(BUTTON);
    assert_eq!(scrolls(&rig.slide(at(170.0))), NO_SCROLL);
    assert_eq!(rig.turn(170.0, 200.0), [1]);
    rig.slide(BUTTON);
    assert_eq!(scrolls(&rig.up()), NO_SCROLL, "sliding over the button is not a press");
}

#[test]
fn rotation_continues_outside_the_ring() {
    let mut rig = Rig::on(ONE);
    rig.down(at(90.0));
    rig.slide(at_radius(90.0, 480.0));
    assert_eq!(scrolls(&rig.slide(at_radius(121.0, 480.0))), [1]);
}

#[test]
fn a_missing_direction_is_silent() {
    let mut rig =
        Rig::on("[[default.function]]\ntitle = \"T\"\nthreshold = 30\nclockwise = { scroll = 1 }");
    rig.down(at(0.0));
    let effects = rig.slide(at(-40.0));
    assert_eq!(effects, []);
    assert_eq!(rig.turn(-40.0, 0.0), [1]);
}

#[test]
fn a_single_function_may_turn_only_one_way() {
    for (direction, to) in [("clockwise", 40.0), ("counterclockwise", -40.0)] {
        let function = format!("title = \"T\"\nthreshold = 30\n{direction} = {{ scroll = 1 }}");
        let mut rig = Rig::on(&format!("[[default.function]]\n{function}"));
        rig.down(at(0.0));
        assert_eq!(scrolls(&rig.slide(at(to))), [1], "{direction} works right away");
    }
}

#[test]
fn a_step_is_reported_for_display() {
    let mut rig = Rig::on(ONE);
    rig.down(at(0.0));
    let effects = rig.slide(at(31.0));
    let step = Feedback::Step { function: 0, direction: Direction::Clockwise };
    assert_eq!(effects, [Effect::Run(Action::Scroll(1)), Effect::Feedback(step)]);
}

// Menu

#[test]
fn touching_a_slice_selects_without_running() {
    let mut rig = Rig::on(MENU);
    assert_eq!(views(&rig.down(at(45.0))), [(Some(0), None)]);
    assert_eq!(views(&rig.slide(at(80.0))), [], "same slice");
    assert_eq!(views(&rig.slide(at(100.0))), [(Some(1), None)]);
    assert_eq!(views(&rig.slide(at(300.0))), [(None, None)], "fourth slice is empty");
    let effects = rig.slide(at(200.0));
    assert_eq!(
        effects,
        [Effect::Feedback(Feedback::View { group: None, selected: Some(2), active: None })]
    );
    assert_eq!(views(&rig.up()), [], "the selection stays");
}

#[test]
fn the_centre_goes_one_step_at_a_time() {
    let mut rig = Rig::on(MENU);
    rig.down(at(45.0));
    rig.up();
    let effects = rig.press();
    assert_eq!((views(&effects), closes(&effects)), (vec![(Some(0), Some(0))], false));
    rig.down(at(0.0));
    assert_eq!(rig.turn(0.0, 60.0), [1, 1]);
    rig.up();

    let effects = rig.press();
    assert_eq!((views(&effects), closes(&effects)), (vec![(None, None)], false), "the menu");
    let effects = rig.press();
    assert_eq!((views(&effects), closes(&effects)), (vec![], true), "out");
    assert_eq!(switches(&effects), NOTHING, "the light stays on");
    assert_eq!(views(&rig.press()), [(None, None)], "and in again");
}

#[test]
fn another_function_can_be_picked_after_going_back() {
    let mut rig = Rig::on(MENU);
    rig.down(at(45.0));
    rig.up();
    rig.press();
    rig.press();
    // Turning picks from the menu again, and runs nothing.
    assert_eq!(views(&rig.down(at(45.0))), [(Some(0), None)]);
    assert_eq!(rig.turn(45.0, 135.0), NO_SCROLL);
    rig.up();
    assert_eq!(views(&rig.press()), [(Some(1), Some(1))]);
}

#[test]
fn functions_without_a_threshold_use_the_setting() {
    let mut rig = Rig::on(MENU);
    rig.down(at(100.0));
    rig.up();
    rig.press();
    rig.down(at(0.0));
    assert_eq!(rig.turn(0.0, 89.0), NO_SCROLL);
    assert_eq!(rig.turn(89.0, 91.0), [2]);
}

#[test]
fn a_press_function_runs_once_and_the_next_press_closes() {
    let mut rig = Rig::on(MENU);
    for _ in 0..2 {
        rig.down(at(200.0));
        rig.up();
        let effects = rig.press();
        assert_eq!((scrolls(&effects), closes(&effects)), (vec![3], false));
        assert_eq!(views(&effects), [(None, None)], "the menu, with nothing highlighted");
    }
    let effects = rig.press();
    assert_eq!((scrolls(&effects), closes(&effects)), (vec![], true));
}

#[test]
fn a_single_press_function_is_a_menu() {
    let mut rig = Rig::on(PROGRAM);
    let effects = rig.press();
    assert_eq!((scrolls(&effects), views(&effects)), (vec![], vec![(None, None)]));
    let effects = rig.press();
    assert_eq!((scrolls(&effects), closes(&effects)), (vec![], true), "it can be closed");

    assert_eq!(views(&rig.down(at(45.0))), [(Some(0), None)]);
    assert_eq!(views(&rig.slide(at(135.0))), [(None, None)], "the other slices are empty");
    rig.slide(at(45.0));
    rig.up();
    let effects = rig.press();
    assert_eq!((scrolls(&effects), views(&effects)), (vec![7], vec![(None, None)]));
    assert!(closes(&rig.press()));
}

#[test]
fn pressing_without_a_selection_only_closes() {
    let mut rig = Rig::open(MENU);
    let effects = rig.press();
    assert_eq!((scrolls(&effects), views(&effects)), (vec![], vec![]));
    assert!(closes(&effects));
}

#[test]
fn more_functions_than_slices_share_the_ring() {
    let functions: String = (0..6)
        .map(|i| format!("[[default.function]]\ntitle = \"{i}\"\npress = {{ scroll = 1 }}\n"))
        .collect();
    let mut rig = Rig::on(&functions);
    assert_eq!(views(&rig.down(at(359.0))), [(Some(5), None)]);
}

// Groups

const GROUPS: &str = r#"
[[default.function]]
title = "First"
threshold = 30
clockwise = { scroll = 1 }

[[default.function]]
title = "Group"

[[default.function.function]]
title = "Turn"
threshold = 30
clockwise = { scroll = 10 }

[[default.function.function]]
title = "Press"
press = { scroll = 20 }

[[default.function]]
title = "Small group"

[[default.function.function]]
title = "Only"
threshold = 30
clockwise = { scroll = 30 }
"#;

/// Touches the ring and presses the centre.
fn choose(rig: &mut Rig, degrees: f64) -> Vec<Effect> {
    rig.down(at(degrees));
    rig.up();
    rig.press()
}

#[test]
fn a_group_is_entered_and_left_one_step_at_a_time() {
    let mut rig = Rig::on(GROUPS);
    let effects = choose(&mut rig, 135.0);
    assert_eq!(pictures(&effects), [(Some(1), None, None)], "nothing is highlighted in it yet");
    assert_eq!(scrolls(&effects), NO_SCROLL);
    assert_eq!(pictures(&rig.down(at(45.0))), [(Some(1), Some(0), None)]);
    assert_eq!(rig.turn(45.0, 80.0), NO_SCROLL);
    rig.up();
    assert_eq!(pictures(&rig.press()), [(Some(1), Some(0), Some(0))]);
    rig.down(at(0.0));
    assert_eq!(rig.turn(0.0, 60.0), [10, 10], "the function of the group");
    rig.up();

    assert_eq!(pictures(&rig.press()), [(Some(1), None, None)], "the group");
    assert_eq!(pictures(&rig.press()), [(None, None, None)], "the main menu");
    let effects = rig.press();
    assert_eq!((pictures(&effects), closes(&effects)), (vec![], true));
    assert_eq!(pictures(&rig.press()), [(None, None, None)]);
}

#[test]
fn the_slices_of_a_group_are_its_own() {
    let mut rig = Rig::on(GROUPS);
    choose(&mut rig, 135.0);
    assert_eq!(views(&rig.down(at(135.0))), [(Some(1), None)]);
    assert_eq!(views(&rig.slide(at(200.0))), [(None, None)], "the group has no third function");
    rig.up();
    assert_eq!(pictures(&rig.press()), [(None, None, None)], "so the centre goes back");
}

#[test]
fn a_press_function_runs_and_the_group_stays() {
    let mut rig = Rig::on(GROUPS);
    choose(&mut rig, 135.0);
    let effects = choose(&mut rig, 135.0);
    assert_eq!((scrolls(&effects), closes(&effects)), (vec![20], false));
    assert_eq!(pictures(&effects), [(Some(1), None, None)]);
    let effects = rig.press();
    assert_eq!((scrolls(&effects), pictures(&effects)), (vec![], vec![(None, None, None)]));
    assert!(closes(&rig.press()));
}

#[test]
fn a_group_with_one_function_is_a_menu() {
    let mut rig = Rig::on(GROUPS);
    choose(&mut rig, 200.0);
    assert_eq!(pictures(&rig.down(at(0.0))), [(Some(2), Some(0), None)]);
    assert_eq!(rig.turn(0.0, 80.0), NO_SCROLL);
    rig.up();
    rig.press();
    rig.down(at(0.0));
    assert_eq!(rig.turn(0.0, 30.0), [30]);
}

#[test]
fn a_single_group_is_a_menu() {
    let group = GROUPS.find("[[default.function]]\ntitle = \"Small").unwrap();
    let mut rig = Rig::on(&GROUPS[group..]);
    assert_eq!(pictures(&choose(&mut rig, 45.0)), [(Some(0), None, None)]);
    rig.press();
    assert!(closes(&rig.press()));
}

#[test]
fn hiding_in_a_group_goes_back_to_the_main_menu() {
    let mut rig = Rig::on(GROUPS);
    choose(&mut rig, 135.0);
    assert_eq!(rig.wait(5.0), HIDDEN);
    assert_eq!(pictures(&rig.press()), [(None, None, None)]);
}

#[test]
fn an_open_function_of_a_group_survives_hiding() {
    let mut rig = Rig::on(GROUPS);
    choose(&mut rig, 135.0);
    choose(&mut rig, 45.0);
    assert_eq!(rig.wait(5.0), HIDDEN);
    assert_eq!(pictures(&rig.down(at(0.0))), [(Some(1), Some(0), Some(0))]);
    assert_eq!(rig.turn(0.0, 30.0), [10]);
    rig.up();
    assert_eq!(pictures(&rig.press()), [(Some(1), None, None)], "back to the group");
}

#[test]
fn another_window_and_switching_off_leave_the_group() {
    let mut rig = Rig::on(GROUPS);
    choose(&mut rig, 135.0);
    let effects = rig.dial.set_profile(profile(&GROUPS.replace("First", "Other")));
    assert_eq!(pictures(&effects), [(None, None, None)]);
    choose(&mut rig, 135.0);
    rig.flick();
    assert_eq!(pictures(&rig.flick()), [(None, None, None)]);
}

// Centre press

#[test]
fn a_single_function_runs_its_press_action() {
    let pressed = |down| Effect::Feedback(Feedback::Press(down));
    let mut rig = Rig::open(ONE);
    let effects = rig.press();
    assert_eq!((scrolls(&effects), closes(&effects)), (vec![50], true));
    assert!(effects.contains(&pressed(true)) && effects.contains(&pressed(false)));
    // On a closed dial, the centre opens it first.
    let effects = rig.press();
    assert_eq!((scrolls(&effects), views(&effects)), (vec![], vec![(None, Some(0))]));
    assert_eq!(scrolls(&rig.press()), [50]);
}

#[test]
fn a_single_function_without_a_press_action_closes() {
    let mut rig = Rig::open(&ONE.replace("press =", "# press ="));
    let effects = rig.press();
    assert_eq!((scrolls(&effects), closes(&effects)), (vec![], true));
}

// Opening

/// So that the user sees that it is on.
#[test]
fn switching_on_opens_the_dial() {
    for (functions, active) in [(ONE, Some(0)), (MENU, None)] {
        let opened = Feedback::View { group: None, selected: None, active };
        let mut rig = Rig::off(functions);
        rig.down(ICON);
        assert_eq!(rig.slide(ELSEWHERE), [Effect::Switch(true), Effect::Feedback(opened)]);
        assert_eq!(rig.touch(Touch::Cancel), [], "a second finger does not close it again");
        assert_eq!(rig.wait(4.9), []);
        assert_eq!(rig.wait(0.2), HIDDEN);
        assert_eq!(switches(&rig.flick()), [false]);
        assert_eq!(rig.flick(), [Effect::Switch(true), Effect::Feedback(opened)]);
        assert!(closes(&rig.press()));
    }
}

#[test]
fn the_first_touch_of_the_ring_opens_the_dial() {
    let mut rig = Rig::on(MENU);
    assert_eq!(views(&rig.down(at(135.0))), [(Some(1), None)]);
    rig.up();
    let mut rig = Rig::on(MENU);
    assert_eq!(views(&rig.down(at(315.0))), [(None, None)], "also where there is no function");
    assert_eq!(views(&rig.slide(at(310.0))), []);
    let mut rig = Rig::on(ONE);
    assert_eq!(views(&rig.down(at(0.0))), [(None, Some(0))]);
    assert_eq!(rig.turn(0.0, 30.0), [1]);
    rig.up();
    assert_eq!(rig.slide(at(5.0)), [], "it is open already");
}

#[test]
fn pressing_the_centre_opens_the_dial() {
    let mut rig = Rig::on(MENU);
    assert_eq!(rig.down(BUTTON), [Effect::HoldPointer(true)], "not before the finger lifts");
    let opened = Effect::Feedback(Feedback::View { group: None, selected: None, active: None });
    assert_eq!(rig.up(), [opened, Effect::HoldPointer(false)]);
    // Nothing is highlighted yet, so the next press closes it again.
    assert!(closes(&rig.press()));
    // Pick, open, use, go back and close.
    rig.press();
    assert_eq!(views(&rig.down(at(45.0))), [(Some(0), None)]);
    rig.up();
    assert_eq!(views(&rig.press()), [(Some(0), Some(0))]);
    rig.down(at(0.0));
    assert_eq!(rig.turn(0.0, 30.0), [1]);
    rig.up();
    assert!(!closes(&rig.press()));
    assert!(closes(&rig.press()));
}

#[test]
fn only_a_press_of_the_centre_opens_the_dial() {
    let mut rig = Rig::on(MENU);
    rig.down(BUTTON);
    assert_eq!(rig.touch(Touch::Cancel), [Effect::HoldPointer(false)], "a second finger");
    rig.down(BUTTON);
    let opened = Feedback::View { group: None, selected: Some(0), active: None };
    assert_eq!(rig.slide(at(45.0)), [Effect::Feedback(opened)], "the ring opens it");
    assert_eq!(rig.up(), [Effect::HoldPointer(false)]);
    let mut rig = Rig::off(MENU);
    assert_eq!(rig.press(), []);
}

#[test]
fn only_the_centre_closes_an_open_dial() {
    let still_open = |rig: &mut Rig| {
        // A closed dial would open now, and tell that.
        assert_eq!(views(&rig.down(at(315.0))), []);
        rig.up();
    };
    let mut rig = Rig::open(MENU);
    rig.down(BUTTON);
    assert!(!closes(&rig.touch(Touch::Cancel)), "a second finger on the centre");
    still_open(&mut rig);
    rig.down(ELSEWHERE);
    rig.slide(Point { x: 2500.0, y: 1500.0 });
    rig.up();
    still_open(&mut rig);
    rig.down(ICON);
    rig.up();
    still_open(&mut rig);
}

#[test]
fn an_open_dial_switches_off_when_idle() {
    let mut rig = Rig::open(MENU);
    assert_eq!(switches(&rig.wait(119.0)), NOTHING);
    assert_eq!(switches(&rig.wait(2.0)), [false]);
}

#[test]
fn a_second_finger_closes_the_dial_even_after_a_profile_change() {
    let mut rig = Rig::on(MENU);
    rig.down(at(45.0));
    rig.dial.set_profile(profile(ONE));
    assert!(closes(&rig.touch(Touch::Cancel)));
}

#[test]
fn a_second_finger_closes_what_the_first_opened() {
    for functions in [ONE, MENU] {
        let mut rig = Rig::on(functions);
        rig.down(at(45.0));
        assert!(closes(&rig.touch(Touch::Cancel)));
        rig.down(at(45.0));
        rig.up();
        rig.down(at(45.0));
        assert!(!closes(&rig.touch(Touch::Cancel)), "it was open before");
    }
}

#[test]
fn leaving_or_cancelling_is_not_a_press() {
    let mut rig = Rig::open(ONE);
    rig.down(BUTTON);
    assert_eq!(rig.slide(at(0.0)), [Effect::Feedback(Feedback::Press(false))]);
    rig.slide(BUTTON);
    assert_eq!(scrolls(&rig.up()), NO_SCROLL);

    rig.down(BUTTON);
    assert_eq!(scrolls(&rig.touch(Touch::Cancel)), NO_SCROLL);
}

#[test]
fn a_rotation_may_start_on_the_button() {
    let mut rig = Rig::on(ONE);
    rig.down(BUTTON);
    assert_eq!(scrolls(&rig.slide(at(90.0))), NO_SCROLL);
    assert_eq!(rig.turn(90.0, 120.0), [1]);
}

// Profile changes and switching off

#[test]
fn a_new_profile_stops_the_current_touch() {
    let mut rig = Rig::on(ONE);
    rig.down(at(0.0));
    let effects = rig.dial.set_profile(profile(MENU));
    assert_eq!(
        effects,
        [Effect::Feedback(Feedback::View { group: None, selected: None, active: None })]
    );
    assert_eq!(rig.turn(0.0, 360.0), NO_SCROLL);
    assert_eq!(holds(&rig.up()), [false]);
    assert_eq!(views(&rig.down(at(45.0))), [(Some(0), None)]);
}

#[test]
fn a_new_profile_cancels_a_press() {
    let mut rig = Rig::open(ONE);
    rig.down(BUTTON);
    let effects = rig.dial.set_profile(profile(&ONE.replace("50", "60")));
    assert!(effects.contains(&Effect::Feedback(Feedback::Press(false))));
    assert_eq!(scrolls(&rig.up()), NO_SCROLL);
}

#[test]
fn the_same_profile_changes_nothing() {
    let mut rig = Rig::on(ONE);
    rig.down(at(0.0));
    assert_eq!(rig.dial.set_profile(profile(ONE)), []);
    assert_eq!(rig.turn(0.0, 30.0), [1]);
}

fn configure(rig: &mut Rig, settings: &str, layout: Layout) -> Vec<Effect> {
    let settings = Config::parse(&format!("[settings]\n{settings}")).unwrap().settings;
    rig.dial.configure(settings, layout)
}

/// Half as large, at the same place.
const SMALL: Layout = Layout { diameter: 450.0, button_diameter: 150.0, ..LAYOUT };

#[test]
fn new_settings_apply_at_once_and_leave_the_dial_as_it_is() {
    let mut rig = Rig::open(ONE);
    assert_eq!(configure(&mut rig, "hide_after = 2\nidle_timeout = 10", LAYOUT), []);
    assert_eq!(rig.wait(1.9), []);
    assert_eq!(rig.wait(0.2), [Effect::Feedback(Feedback::Closed)]);
    assert_eq!(switches(&rig.wait(8.0)), [false]);
}

#[test]
fn new_settings_do_not_interrupt_a_turn() {
    let mut rig = Rig::on(ONE);
    rig.down(at(0.0));
    assert_eq!(configure(&mut rig, "hide_after = 9", LAYOUT), []);
    assert_eq!(rig.turn(0.0, 30.0), [1]);
}

#[test]
fn a_new_layout_moves_the_dial_and_ends_the_current_touch() {
    let mut rig = Rig::open(ONE);
    rig.down(at(0.0));
    assert_eq!(configure(&mut rig, "", SMALL), []);
    assert_eq!(rig.turn(0.0, 360.0), NO_SCROLL);
    assert_eq!(holds(&rig.up()), [false]);
    assert_eq!(rig.down(at(0.0)), [], "outside of the small dial");
    rig.up();
    assert_eq!(holds(&rig.down(at_radius(0.0, 150.0))), [true]);
}

#[test]
fn a_new_layout_cancels_a_press_and_a_swipe() {
    let mut rig = Rig::open(ONE);
    rig.down(BUTTON);
    let effects = configure(&mut rig, "", SMALL);
    assert_eq!(effects, [Effect::Feedback(Feedback::Press(false))]);
    assert_eq!(scrolls(&rig.up()), NO_SCROLL);

    let mut rig = Rig::off(ONE);
    rig.down(ICON);
    assert_eq!(configure(&mut rig, "", SMALL), []);
    assert_eq!(rig.slide(ELSEWHERE), []);
    rig.up();
    assert_eq!(switches(&rig.flick()), [true]);
}

#[test]
fn switching_off_forgets_the_open_function() {
    let mut rig = Rig::on(MENU);
    rig.down(at(45.0));
    rig.up();
    rig.press();
    rig.flick();
    assert_eq!(views(&rig.flick()), [(None, None)]);
}

#[test]
fn shutting_down_releases_everything() {
    let mut rig = Rig::on(ONE);
    rig.down(at(0.0));
    assert_eq!(rig.dial.shut_down(), [Effect::HoldPointer(false), Effect::Switch(false)]);
    assert_eq!(rig.dial.shut_down(), []);
    assert_eq!(rig.up(), []);
}

// Found in review: rules that other tests did not pin down, and how it feels to use

#[test]
fn large_movements_lose_no_degrees() {
    let mut rig = Rig::on(ONE);
    rig.down(at(0.0));
    assert_eq!(scrolls(&rig.slide(at(50.0))), [1]);
    assert_eq!(scrolls(&rig.slide(at(61.0))), [1]);
    assert_eq!(scrolls(&rig.slide(at(151.0))), [1, 1, 1]);
}

#[test]
fn another_menu_starts_without_selection_or_open_function() {
    let mut rig = Rig::on(MENU);
    rig.down(at(45.0));
    rig.up();
    rig.press();
    let effects = rig.dial.set_profile(profile(&MENU.replace("Third", "Other")));
    assert_eq!(views(&effects), [(None, None)]);
    assert_eq!(views(&rig.press()), []);
}

#[test]
fn a_finger_resting_on_the_dial_or_icon_is_not_idle() {
    let mut rig = Rig::on(ONE);
    rig.down(at(0.0));
    assert_eq!(rig.wait(500.0), []);

    let mut rig = Rig::on(ONE);
    rig.down(ICON);
    assert_eq!(rig.wait(500.0), []);
}

#[test]
fn the_dial_ends_at_its_circle_and_the_icon_at_its_corner() {
    let mut rig = Rig::on(ONE);
    assert_eq!(holds(&rig.down(at_radius(90.0, 449.0))), [true]);
    rig.up();
    assert_eq!(holds(&rig.down(at_radius(90.0, 451.0))), NOTHING);
    rig.up();

    for (x, y, expected) in
        [(3900.0, 251.0, NOTHING.as_slice()), (3749.0, 100.0, &[]), (3751.0, 249.0, &[true])]
    {
        let mut rig = Rig::off(ONE);
        rig.down(Point { x, y });
        assert_eq!(switches(&rig.slide(ELSEWHERE)), expected, "from {x} {y}");
    }
}

#[test]
fn degrees_survive_a_detour_over_the_centre() {
    let mut rig = Rig::on(ONE);
    rig.down(at(0.0));
    rig.slide(at(20.0));
    rig.slide(BUTTON);
    rig.slide(at(90.0));
    assert_eq!(scrolls(&rig.slide(at(101.0))), [1]);
}

#[test]
fn a_fast_swipe_across_the_centre_is_not_rotation() {
    let mut rig = Rig::on(ONE);
    rig.down(at_radius(268.0, 200.0));
    assert_eq!(scrolls(&rig.slide(at_radius(87.0, 200.0))), NO_SCROLL);
    assert_eq!(scrolls(&rig.slide(at_radius(118.0, 200.0))), [1]);
}

#[test]
fn a_press_may_wobble_over_the_edge_of_the_button() {
    let mut rig = Rig::on(MENU);
    rig.down(at(45.0));
    rig.up();
    rig.down(at_radius(200.0, 145.0));
    assert_eq!(rig.slide(at_radius(200.0, 160.0)), []);
    assert_eq!(views(&rig.up()), [(Some(0), Some(0))]);
}

#[test]
fn turning_close_to_the_button_counts_every_degree() {
    let mut rig = Rig::on(ONE);
    rig.down(at_radius(0.0, 152.0));
    let mut steps = Vec::new();
    for i in 1..=37 {
        let radius = if i % 2 == 0 { 152.0 } else { 140.0 };
        steps.extend(scrolls(&rig.slide(at_radius(f64::from(i) * 10.0, radius))));
    }
    assert_eq!(steps, [1; 12]);
}

#[test]
fn scrolling_over_the_menu_keeps_the_earlier_selection() {
    let mut rig = Rig::on(MENU);
    rig.down(at(45.0));
    rig.up();
    assert_eq!(views(&rig.down(at(180.0))), [(Some(2), None)]);
    assert_eq!(views(&rig.touch(Touch::Cancel)), [(Some(0), None)]);
}

#[test]
fn shutting_down_ends_a_press_and_an_icon_touch() {
    let mut rig = Rig::open(ONE);
    rig.down(BUTTON);
    assert!(rig.dial.shut_down().contains(&Effect::Feedback(Feedback::Press(false))));

    let mut rig = Rig::off(ONE);
    rig.down(ICON);
    rig.dial.shut_down();
    assert_eq!(rig.slide(ELSEWHERE), []);
}

// Someone else switches the dial, such as the driver of the touchpad

#[test]
fn the_dial_follows_a_switch_of_someone_else() {
    let mut rig = Rig::off(ONE);
    assert_eq!(rig.dial.follow(Some(false)), []);
    assert_eq!(rig.dial.follow(Some(true)), [Effect::Switch(true)]);
    assert_eq!(rig.dial.follow(Some(true)), [], "it is on already");
    rig.down(at(0.0));
    assert_eq!(rig.turn(0.0, 60.0), [1, 1]);
    rig.up();
    assert_eq!(rig.dial.follow(Some(false)), [Effect::Switch(false)]);
    rig.down(at(0.0));
    assert_eq!(rig.turn(0.0, 60.0), NO_SCROLL);
}

#[test]
fn the_icon_does_nothing_while_someone_else_switches() {
    for on in [false, true] {
        let mut rig = Rig::off(ONE);
        rig.dial.follow(Some(on));
        assert_eq!(rig.down(ICON), []);
        assert_eq!(rig.dial.deadline(), None);
        assert_eq!(rig.wait(5.0), []);
        assert_eq!(rig.up(), []);
        assert_eq!(swipe(&mut rig, 1.0, 0.0, 0.3), []);
        assert_eq!(rig.up(), []);
    }
}

/// A swipe can end on the dial, which goes on meanwhile.
#[test]
fn the_swipe_that_someone_else_acts_on_does_not_use_the_dial() {
    let mut rig = Rig::off(ONE);
    rig.dial.follow(Some(false));
    rig.down(ICON);
    rig.dial.swiped(Some(true), rig.now);
    assert_eq!(rig.slide(at(0.0)), []);
    assert_eq!(rig.turn(0.0, 90.0), NO_SCROLL);
    assert_eq!(rig.touch(Touch::Cancel), [], "a second finger does not close it again");
}

#[test]
fn there_is_no_idle_time_while_someone_else_switches() {
    let mut rig = Rig::off(ONE);
    rig.dial.follow(Some(true));
    rig.down(at(0.0));
    rig.up();
    let effects = rig.wait(6000.0);
    assert!(closes(&effects), "it still leaves the screen");
    assert_eq!(switches(&effects), NOTHING);
    assert_eq!(rig.dial.deadline(), None);
}

#[test]
fn switching_off_from_elsewhere_ends_what_the_finger_does() {
    let off = [Effect::HoldPointer(false), Effect::Switch(false)];
    let mut rig = Rig::off(ONE);
    rig.dial.follow(Some(true));
    rig.down(at(0.0));
    rig.turn(0.0, 20.0);
    assert_eq!(rig.dial.follow(Some(false)), off);
    assert_eq!(rig.turn(20.0, 90.0), NO_SCROLL);
    assert_eq!(rig.up(), []);

    let mut rig = Rig::off(ONE);
    rig.dial.follow(Some(true));
    rig.press();
    rig.down(BUTTON);
    let effects = rig.dial.follow(Some(false));
    assert_eq!(effects[0], Effect::Feedback(Feedback::Press(false)));
    assert_eq!(effects[1..], off);
    assert_eq!(rig.up(), [], "the press does not count");

    // On again with the finger still there, which has to touch the dial anew.
    rig.dial.follow(Some(true));
    rig.down(at(0.0));
    rig.dial.follow(Some(false));
    assert_eq!(rig.dial.follow(Some(true)), [Effect::Switch(true)]);
    assert_eq!(rig.turn(0.0, 90.0), NO_SCROLL);
}

#[test]
fn a_touch_of_the_icon_does_not_outlive_the_own_gestures() {
    for slides in [false, true] {
        let mut rig = Rig::off(ONE);
        rig.down(ICON);
        if slides {
            rig.slide(towards_centre(0.15, 0.0));
        }
        assert_eq!(rig.dial.follow(Some(false)), []);
        assert_eq!(rig.slide(towards_centre(0.5, 0.0)), []);
        assert_eq!(rig.wait(5.0), []);
    }
}

#[test]
fn the_own_gestures_and_the_idle_time_can_come_back() {
    let mut rig = Rig::off(ONE);
    rig.dial.follow(Some(true));
    assert_eq!(rig.dial.follow(None), [], "it stays as it is");
    assert_eq!(switches(&rig.flick()), [false]);
    assert_eq!(switches(&swipe(&mut rig, 1.0, 0.0, 0.3)), [true]);
    rig.up();
    assert_eq!(switches(&rig.wait(120.0)), [false]);
}

/// The user has just swiped, and sees that the dial is there.
#[test]
fn a_change_of_that_switch_opens_the_menu_on_the_screen() {
    let mut rig = Rig::off(MENU);
    let menu = Feedback::View { group: None, selected: None, active: None };
    let opened = [Effect::Switch(true), Effect::Feedback(menu)];
    rig.dial.follow(Some(false));
    assert_eq!(rig.dial.swiped(Some(true), rig.now), opened);
    assert_eq!(rig.wait(4.9), []);
    assert_eq!(rig.wait(0.1), HIDDEN, "nobody has used it");
    assert_eq!(rig.dial.swiped(Some(true), rig.now), [], "no change");
    assert_eq!(rig.dial.swiped(Some(false), rig.now), [Effect::Switch(false)]);
    assert_eq!(rig.dial.swiped(Some(true), rig.now), opened, "each time");
    assert_eq!(rig.dial.swiped(None, rig.now), [], "the driver is gone");
    // It comes back, for example after an update, and nobody has swiped.
    rig.flick();
    assert_eq!(rig.dial.swiped(Some(true), rig.now), [Effect::Switch(true)]);
}

#[test]
fn after_shutting_down_the_dial_follows_anew() {
    let mut rig = Rig::off(ONE);
    rig.dial.follow(Some(true));
    assert_eq!(rig.dial.shut_down(), [Effect::Switch(false)]);
    assert_eq!(rig.dial.follow(Some(true)), [Effect::Switch(true)]);
}

// Holding the centre

fn opens_settings(effects: &[Effect]) -> usize {
    effects.iter().filter(|effect| **effect == Effect::OpenSettings).count()
}

#[test]
fn holding_the_centre_opens_the_settings_once() {
    let mut rig = Rig::open(ONE);
    rig.down(BUTTON);
    assert_eq!(rig.wait(0.99), []);
    assert_eq!(rig.dial.deadline(), Some(rig.now + Duration::from_millis(10)));
    let effects = rig.wait(0.01);
    assert_eq!(effects, [Effect::Feedback(Feedback::Press(false)), Effect::OpenSettings]);
    assert_eq!(rig.wait(5.0), []);
    assert_eq!(rig.up(), [Effect::HoldPointer(false)], "it is no press");
    assert_eq!(scrolls(&rig.press()), [50], "the next one is");
}

#[test]
fn a_dial_whose_centre_is_held_is_in_use() {
    let mut rig = Rig::open(ONE);
    rig.down(BUTTON);
    rig.now += Duration::from_secs(2);
    assert!(!rig.dial.is_unused(rig.now));
}

#[test]
fn a_late_timer_still_counts_the_held_centre() {
    let mut rig = Rig::open(ONE);
    rig.down(BUTTON);
    rig.now += Duration::from_secs(2);
    let effects = rig.up();
    assert_eq!((opens_settings(&effects), scrolls(&effects)), (1, vec![]));
}

#[test]
fn holding_the_centre_leaves_the_dial_as_it_is() {
    let hold = |rig: &mut Rig| {
        rig.down(BUTTON);
        let mut effects = rig.wait(1.0);
        effects.extend(rig.slide(at(45.0)));
        effects.extend(rig.up());
        effects
    };
    // Something is selected, and could be run.
    let mut rig = Rig::open(MENU);
    rig.down(at(225.0));
    rig.up();
    let effects = hold(&mut rig);
    assert_eq!((opens_settings(&effects), scrolls(&effects)), (1, vec![]));
    assert_eq!(views(&effects), []);
    assert_eq!(scrolls(&rig.press()), [3], "it is still selected");

    // It is closed.
    let mut rig = Rig::on(MENU);
    let effects = hold(&mut rig);
    assert_eq!(opens_settings(&effects), 1);
    assert_eq!(views(&effects), []);
    assert_eq!(views(&rig.press()), [(None, None)], "the press opens it");
}

#[test]
fn other_touches_of_the_centre_do_not_open_the_settings() {
    let mut off = Rig::off(MENU);
    off.down(BUTTON);
    assert_eq!(off.wait(2.0), []);

    let ways: [fn(&mut Rig); 5] = [
        |rig| drop(rig.slide(at(0.0))),
        |rig| drop(rig.touch(Touch::Cancel)),
        |rig| drop(rig.up()),
        |rig| drop(rig.dial.set_profile(profile(ONE))),
        |rig| drop(rig.dial.shut_down()),
    ];
    for (number, end) in ways.into_iter().enumerate() {
        let mut rig = Rig::open(MENU);
        rig.down(BUTTON);
        rig.wait(0.9);
        end(&mut rig);
        assert_eq!(opens_settings(&rig.wait(1.0)), 0, "{number}");
    }
    let mut rig = Rig::open(MENU);
    rig.down(at(0.0));
    rig.slide(BUTTON);
    assert_eq!(opens_settings(&rig.wait(2.0)), 0, "it came from the ring");

    let mut rig = Rig::open(MENU);
    rig.down(BUTTON);
    rig.slide(at_radius(90.0, 160.0));
    assert_eq!(opens_settings(&rig.wait(1.0)), 1, "a finger wobbles");
}

// Turning while a key is held

/// Volume is the function for Shift, and Zoom the one for Ctrl.
const KEYS: &str = r#"
[[default.function]]
title = "Scroll"
threshold = 30
clockwise = { scroll = 1 }

[[default.function]]
title = "Volume"
threshold = 10
modifier = "shift"
clockwise = { scroll = 2 }
counterclockwise = { scroll = -2 }

[[default.function]]
title = "Run"
press = { scroll = 3 }

[[default.function]]
title = "More"

[[default.function.function]]
title = "Zoom"
modifier = "ctrl"
clockwise = { scroll = 4 }
"#;

const SHIFT: Option<Modifier> = Some(Modifier::Shift);
const CTRL: Option<Modifier> = Some(Modifier::Ctrl);
const VOLUME: Effect = Effect::Feedback(Feedback::Quick(0));
const ZOOM: Effect = Effect::Feedback(Feedback::Quick(1));

fn view(selected: Option<usize>, active: Option<usize>) -> Effect {
    Effect::Feedback(Feedback::View { group: None, selected, active })
}

impl Rig {
    /// On, with the first function selected in the menu.
    fn with_menu() -> Self {
        let mut rig = Self::on(KEYS);
        rig.down(at(45.0));
        rig.up();
        rig
    }

    /// The same, but the function is open.
    fn with_scroll() -> Self {
        let mut rig = Self::with_menu();
        assert_eq!(views(&rig.press()), [(Some(0), Some(0))]);
        rig
    }
}

#[test]
fn a_held_key_turns_its_function_from_the_menu() {
    let mut rig = Rig::with_menu();
    assert_eq!(rig.dial.hold_key(SHIFT), [], "the key alone does nothing");
    assert_eq!(rig.down(at(100.0)), [Effect::HoldPointer(true), VOLUME]);
    assert_eq!(rig.turn(100.0, 125.0), [2, 2], "with its own threshold");
    assert_eq!(rig.turn(125.0, 100.0), [-2, -2]);
    assert_eq!(rig.up(), [Effect::HoldPointer(false)]);
    assert_eq!(rig.dial.hold_key(None), [view(Some(0), None)], "nothing else is selected");
}

#[test]
fn a_step_with_a_key_is_reported_for_its_function() {
    let mut rig = Rig::with_menu();
    rig.dial.hold_key(CTRL);
    assert_eq!(rig.down(at(0.0)), [Effect::HoldPointer(true), ZOOM]);
    rig.slide(at(60.0));
    let step = Feedback::Step { function: 1, direction: Direction::Clockwise };
    let expected = [Effect::Run(Action::Scroll(4)), Effect::Feedback(step)];
    assert_eq!(rig.slide(at(91.0)), expected, "with the threshold of the settings");
}

#[test]
fn a_held_key_comes_before_an_open_function() {
    let mut rig = Rig::with_scroll();
    rig.dial.hold_key(SHIFT);
    rig.down(at(0.0));
    assert_eq!(rig.turn(0.0, 30.0), [2, 2, 2]);
    rig.up();
    assert_eq!(rig.dial.hold_key(None), [view(Some(0), Some(0))]);
    rig.down(at(0.0));
    assert_eq!(rig.turn(0.0, 30.0), [1], "it is still open");
}

#[test]
fn a_held_key_also_comes_before_a_single_function() {
    let app = "[[app]]\nmatch = [\"a\"]\n[[app.function]]\ntitle = \"T\"\nthreshold = 30\nclockwise = { scroll = 9 }\n";
    let mut rig = Rig::on(KEYS);
    let config = Config::parse(&format!("{KEYS}{app}")).unwrap();
    rig.dial.set_profile(Arc::new(config.apps[0].profile.clone()));
    rig.dial.hold_key(SHIFT);
    rig.down(at(0.0));
    assert_eq!(rig.turn(0.0, 30.0), [2, 2, 2], "it is from the menu for all others");
    rig.up();
    rig.dial.hold_key(None);
    rig.down(at(0.0));
    assert_eq!(rig.turn(0.0, 30.0), [9]);
}

#[test]
fn a_held_key_opens_and_closes_a_closed_dial() {
    let mut rig = Rig::on(KEYS);
    assert_eq!(rig.dial.hold_key(SHIFT), []);
    assert_eq!(rig.down(at(0.0)), [Effect::HoldPointer(true), VOLUME]);
    assert_eq!(rig.turn(0.0, 10.0), [2], "from the first step on");
    rig.up();
    assert_eq!(rig.dial.hold_key(None), HIDDEN);
    assert_eq!(rig.dial.hold_key(SHIFT), []);
    assert_eq!(rig.dial.hold_key(None), []);
}

#[test]
fn a_key_pressed_during_a_touch_starts_from_zero() {
    let mut rig = Rig::with_scroll();
    rig.down(at(0.0));
    assert_eq!(rig.turn(0.0, 25.0), NO_SCROLL);
    assert_eq!(rig.dial.hold_key(SHIFT), [VOLUME], "the finger is on the ring");
    assert_eq!(rig.turn(25.0, 34.0), NO_SCROLL, "what was collected is for the other one");
    assert_eq!(rig.turn(34.0, 36.0), [2]);
}

#[test]
fn a_key_pressed_during_a_touch_ends_the_selecting() {
    let mut rig = Rig::with_menu();
    assert_eq!(rig.down(at(225.0)), [Effect::HoldPointer(true), view(Some(2), None)]);
    assert_eq!(rig.dial.hold_key(SHIFT), [VOLUME]);
    assert_eq!(rig.turn(225.0, 245.0), [2, 2]);
    assert_eq!(rig.dial.hold_key(None), [view(Some(2), None)]);
}

#[test]
fn a_key_without_a_function_changes_nothing() {
    for held in [None, Some(Modifier::Alt)] {
        let mut rig = Rig::with_menu();
        assert_eq!(rig.dial.hold_key(held), []);
        assert_eq!(rig.down(at(225.0)), [Effect::HoldPointer(true), view(Some(2), None)]);
        rig.up();
        rig.down(at(45.0));
        rig.up();
        rig.press();
        rig.down(at(0.0));
        assert_eq!(rig.turn(0.0, 30.0), [1], "{held:?}");
        assert_eq!(rig.dial.hold_key(None), []);
        assert_eq!(rig.turn(30.0, 60.0), [1], "the touch goes on");
    }
}

#[test]
fn a_touch_that_has_used_a_key_does_nothing_without_it() {
    let selects = vec![view(Some(2), None)];
    for (start, next) in [
        (Rig::with_menu as fn() -> Rig, selects.clone()),
        (Rig::with_scroll, vec![]),
        (|| Rig::on(KEYS), selects),
    ] {
        let mut rig = start();
        rig.dial.hold_key(SHIFT);
        rig.down(at(0.0));
        assert_eq!(rig.turn(0.0, 15.0), [2]);
        assert_eq!(rig.dial.hold_key(None).len(), 1, "back to what was there");
        for angle in 3..60 {
            assert_eq!(rig.slide(at(f64::from(angle * 5))), []);
        }
        // With the key again, the same touch goes on, but without what was collected.
        assert_eq!(rig.dial.hold_key(SHIFT), [VOLUME]);
        assert_eq!(rig.turn(295.0, 304.0), NO_SCROLL);
        assert_eq!(rig.turn(304.0, 306.0), [2]);
        rig.dial.hold_key(None);
        assert_eq!(rig.up(), [Effect::HoldPointer(false)]);
        assert_eq!(rig.down(at(225.0))[1..], next, "the next touch is as always");
    }
}

#[test]
fn a_function_for_a_key_stays_while_the_finger_lifts() {
    let mut rig = Rig::with_menu();
    rig.dial.hold_key(SHIFT);
    rig.down(at(0.0));
    assert_eq!(rig.turn(0.0, 10.0), [2]);
    assert_eq!(rig.up(), [Effect::HoldPointer(false)]);
    assert_eq!(rig.down(at(200.0)), [Effect::HoldPointer(true)], "it is still on the screen");
    assert_eq!(rig.turn(200.0, 210.0), [2]);
}

#[test]
fn another_key_brings_its_own_function() {
    let mut rig = Rig::with_menu();
    rig.dial.hold_key(SHIFT);
    rig.down(at(0.0));
    rig.turn(0.0, 5.0);
    assert_eq!(rig.dial.hold_key(CTRL), [ZOOM]);
    assert_eq!(rig.turn(5.0, 94.0), NO_SCROLL);
    assert_eq!(rig.turn(94.0, 96.0), [4]);
    rig.up();
    // Without a finger, it is only that the first one is released.
    assert_eq!(rig.dial.hold_key(SHIFT), [view(Some(0), None)]);
}

#[test]
fn a_dial_shown_for_a_key_hides_after_the_usual_time() {
    for start in [Rig::with_menu, Rig::with_scroll, || Rig::on(KEYS)] {
        let mut rig = start();
        rig.dial.hold_key(SHIFT);
        rig.down(at(0.0));
        assert_eq!(rig.wait(60.0), [], "a finger is on it");
        rig.up();
        assert_eq!(rig.dial.deadline(), Some(rig.now + Duration::from_secs(5)));
        assert_eq!(rig.wait(4.9), []);
        assert_eq!(rig.wait(0.1), HIDDEN, "while the key is still held");
        assert_eq!(rig.dial.hold_key(None), []);
        assert_eq!(rig.dial.hold_key(SHIFT), []);
        assert_eq!(rig.down(at(0.0))[1..], [VOLUME], "the next touch brings it back");
    }
}

#[test]
fn an_open_function_survives_hiding_with_a_key() {
    let mut rig = Rig::with_scroll();
    rig.dial.hold_key(SHIFT);
    rig.down(at(0.0));
    rig.up();
    assert_eq!(rig.wait(5.0), HIDDEN);
    rig.dial.hold_key(None);
    rig.down(at(0.0));
    assert_eq!(rig.turn(0.0, 30.0), [1]);
}

#[test]
fn another_profile_ends_the_use_of_a_key() {
    // On the screen, with and without a finger. The key is still held.
    for touches in [true, false] {
        for (start, back) in [
            (Rig::with_menu as fn() -> Rig, view(None, None)),
            (|| Rig::on(KEYS), HIDDEN[0].clone()),
        ] {
            let mut rig = start();
            rig.dial.hold_key(SHIFT);
            rig.down(at(0.0));
            if !touches {
                rig.up();
            }
            let other = KEYS.replace("scroll = 2 }", "scroll = 7 }");
            assert_eq!(rig.dial.set_profile(profile(&other)), [back]);
            assert_eq!(rig.turn(0.0, 30.0), NO_SCROLL);
            assert_eq!(rig.dial.hold_key(None), []);
            rig.dial.hold_key(SHIFT);
            assert_eq!(rig.turn(30.0, 60.0), NO_SCROLL);
            rig.up();
            assert_eq!(rig.down(at(0.0))[1..], [VOLUME]);
            assert_eq!(rig.turn(0.0, 10.0), [7]);
        }
    }
}

#[test]
fn another_finger_takes_back_what_a_key_has_brought() {
    // It has begun with this touch.
    for (start, back) in [
        (Rig::with_menu as fn() -> Rig, view(Some(0), None)),
        (Rig::with_scroll, view(Some(0), Some(0))),
        (|| Rig::on(KEYS), HIDDEN[0].clone()),
    ] {
        let mut rig = start();
        rig.dial.hold_key(SHIFT);
        rig.down(at(100.0));
        assert_eq!(rig.touch(Touch::Cancel), [back, Effect::HoldPointer(false)]);
        assert_eq!(rig.dial.hold_key(None), []);
    }
    // It was there before.
    let mut rig = Rig::with_menu();
    rig.dial.hold_key(SHIFT);
    rig.down(at(100.0));
    rig.up();
    rig.down(at(100.0));
    assert_eq!(rig.touch(Touch::Cancel), [Effect::HoldPointer(false)]);
    assert_eq!(rig.dial.hold_key(None), [view(Some(0), None)]);
}

#[test]
fn another_finger_also_takes_back_what_came_before_the_key() {
    let mut rig = Rig::with_menu();
    rig.down(at(225.0));
    rig.dial.hold_key(SHIFT);
    assert_eq!(rig.touch(Touch::Cancel), [view(Some(0), None), Effect::HoldPointer(false)]);

    let mut rig = Rig::on(KEYS);
    rig.down(at(225.0));
    rig.dial.hold_key(SHIFT);
    assert_eq!(rig.touch(Touch::Cancel), [HIDDEN[0].clone(), Effect::HoldPointer(false)]);
    assert_eq!(rig.dial.hold_key(None), []);
}

#[test]
fn switching_off_ends_the_use_of_a_key() {
    let ways: [fn(&mut Rig) -> Vec<Effect>; 3] = [
        Rig::flick,
        |rig| rig.wait(120.0),
        |rig| {
            rig.down(at(0.0));
            rig.dial.shut_down()
        },
    ];
    for end in ways {
        let mut rig = Rig::off(&format!("[settings]\nhide_after = 0\nidle_timeout = 120\n{KEYS}"));
        rig.flick();
        rig.dial.hold_key(SHIFT);
        rig.down(at(0.0));
        rig.up();
        assert_eq!(switches(&end(&mut rig)), [false]);
        assert_eq!(rig.dial.hold_key(None), []);
        rig.dial.hold_key(SHIFT);
        assert_eq!(rig.down(at(0.0)), [], "it is off");
    }
}

#[test]
fn the_centre_works_as_without_a_key() {
    let press = Effect::Feedback(Feedback::Press(true));
    let release = Effect::Feedback(Feedback::Press(false));
    let mut rig = Rig::with_menu();
    rig.dial.hold_key(SHIFT);
    rig.down(at(100.0));
    rig.up();
    let down = [Effect::HoldPointer(true), view(Some(0), None), press.clone()];
    assert_eq!(rig.down(BUTTON), down, "it is about the menu");
    assert_eq!(rig.up(), [release, view(Some(0), Some(0)), Effect::HoldPointer(false)]);
    assert_eq!(rig.down(at(100.0))[1..], [VOLUME], "the key is still held");
    rig.up();
    rig.press();
    assert_eq!(views(&rig.press()), []);
    assert_eq!(rig.down(at(100.0))[1..], [VOLUME], "the second press has closed the dial");
    rig.up();
    assert_eq!(rig.down(BUTTON)[1..], HIDDEN);
    assert_eq!(rig.up(), [view(None, None), Effect::HoldPointer(false)], "a press opens it");
}

#[test]
fn a_finger_that_comes_from_the_centre_uses_the_key() {
    let mut rig = Rig::with_menu();
    rig.dial.hold_key(SHIFT);
    rig.down(BUTTON);
    rig.slide(at(0.0));
    assert_eq!(rig.turn(0.0, 10.0), [2]);
    // Over the centre again, where it does not turn.
    rig.dial.hold_key(None);
    rig.slide(BUTTON);
    assert_eq!(rig.dial.hold_key(SHIFT), []);
}

#[test]
fn holding_the_centre_with_a_key_opens_the_settings() {
    let mut rig = Rig::with_menu();
    rig.dial.hold_key(SHIFT);
    rig.down(at(100.0));
    rig.up();
    rig.down(BUTTON);
    assert_eq!(opens_settings(&rig.wait(1.0)), 1);
    assert_eq!(rig.turn(0.0, 30.0), NO_SCROLL, "the rest of that touch does nothing");
    assert_eq!(rig.dial.hold_key(None), []);
    rig.up();
    assert_eq!(views(&rig.press()), [(Some(0), Some(0))], "the function is still selected");
}

#[test]
fn the_dial_says_when_it_goes_by_keys() {
    let mut rig = Rig::off(KEYS);
    assert!(!rig.dial.uses_keys() && !rig.dial.waits_for_keys(), "it is off");
    rig.flick();
    assert!(rig.dial.uses_keys() && !rig.dial.waits_for_keys());
    rig.down(at(0.0));
    assert!(rig.dial.waits_for_keys(), "a finger is on the ring");
    rig.up();
    assert!(!rig.dial.waits_for_keys());
    rig.dial.hold_key(SHIFT);
    assert!(!rig.dial.waits_for_keys());
    rig.down(at(0.0));
    rig.up();
    assert!(rig.dial.waits_for_keys(), "it is on the screen for a key");
    rig.wait(5.0);
    assert!(rig.dial.uses_keys() && !rig.dial.waits_for_keys());

    let mut rig = Rig::open(MENU);
    rig.down(at(0.0));
    assert!(!rig.dial.uses_keys() && !rig.dial.waits_for_keys(), "no function has one");
}

// Radial menu

const WEAPONS: &str = "[[default.function]]\ntitle = \"Weapons\"\nwheel = { hold = \"KEY_TAB\" }\n";

/// A menu of a wheel and something to turn, and a function for a key.
const GAME: &str = r#"
[[default.function]]
title = "Weapons"
wheel = { hold = "KEY_LEFTALT" }

[[default.function]]
title = "Zoom"
threshold = 30
clockwise = { scroll = 1 }
modifier = "alt"
"#;

fn grips(effects: &[Effect]) -> Vec<Grip> {
    let grip = |effect: &Effect| match effect {
        Effect::Wheel(grip) => Some(*grip),
        _ => None,
    };
    effects.iter().filter_map(grip).collect()
}

fn opened(hold: Key) -> Grip {
    Grip::Open(Wheel { hold, aim: Aim::Cursor, reach: Wheel::REACH, back: false })
}

fn points_at(effects: &[Effect], degrees: f64) -> bool {
    matches!(grips(effects)[..], [Grip::Point(angle)] if (angle - degrees).abs() < 0.01)
}

/// A wheel that is open and points to the right.
fn rig_with_open_wheel() -> Rig {
    let mut rig = Rig::on(WEAPONS);
    rig.down(at(90.0));
    assert!(points_at(&rig.wait(0.15), 90.0));
    rig
}

/// The wheel of `GAME`, opened from the menu, which is on the screen.
fn rig_with_wheel_from_menu() -> Rig {
    let mut rig = Rig::on(GAME);
    rig.down(at(45.0));
    rig.up();
    let view = Feedback::View { group: None, selected: Some(0), active: Some(0) };
    assert!(rig.press().contains(&Effect::Feedback(view)));
    rig
}

#[test]
fn a_touch_holds_the_wheel_open_and_points_until_the_lift() {
    let mut rig = Rig::on(WEAPONS);
    assert_eq!(
        rig.down(at(0.0)),
        [
            Effect::HoldPointer(true),
            Effect::Feedback(Feedback::View { group: None, selected: None, active: Some(0) }),
            Effect::Wheel(opened(Key::KEY_TAB))
        ]
    );
    assert_eq!(rig.slide(at(45.0)), [], "too early to point");
    assert!(points_at(&rig.wait(0.15), 45.0), "where the finger is by now");
    assert!(points_at(&rig.slide(at(90.0)), 90.0));
    assert_eq!(rig.slide(at(90.0)), [], "nothing new");
    assert_eq!(rig.up(), [Effect::Wheel(Grip::Close), Effect::HoldPointer(false)]);
    assert_eq!(rig.wait(1.0), []);
}

#[test]
fn a_short_touch_only_taps_the_button_of_the_wheel() {
    let mut rig = Rig::on(WEAPONS);
    rig.down(at(90.0));
    assert_eq!(rig.wait(0.148), []);
    assert_eq!(grips(&rig.up()), [Grip::Close]);
    assert_eq!(rig.wait(0.1), []);
    // A little later, without the timer in between.
    rig.down(at(90.0));
    rig.now += Duration::from_millis(150);
    assert_eq!(grips(&rig.up()), [Grip::Point(90.0), Grip::Close]);
}

#[test]
fn the_dial_says_when_a_wheel_begins_to_point() {
    let mut rig = Rig::on(WEAPONS);
    rig.down(at(90.0));
    assert_eq!(rig.dial.deadline(), Some(rig.now + Duration::from_millis(150)));
    rig.wait(0.15);
    assert_eq!(rig.dial.deadline(), None);
}

#[test]
fn over_the_centre_the_last_direction_stays() {
    let mut rig = rig_with_open_wheel();
    for radius in [120.0, 0.0] {
        assert_eq!(rig.slide(at_radius(270.0, radius)), []);
    }
    assert!(points_at(&rig.slide(at(270.0)), 270.0));
    // Also outside of the dial.
    assert!(points_at(&rig.slide(at_radius(200.0, 900.0)), 200.0));
}

#[test]
fn a_finger_that_comes_from_the_centre_opens_the_wheel() {
    let mut rig = Rig::on(WEAPONS);
    rig.down(BUTTON);
    rig.wait(0.5);
    assert_eq!(grips(&rig.slide(at(180.0))), [opened(Key::KEY_TAB)]);
    assert!(points_at(&rig.wait(0.15), 180.0));
    assert_eq!(opens_settings(&rig.wait(2.0)), 0);
    assert_eq!(grips(&rig.up()), [Grip::Close]);
}

#[test]
fn another_finger_closes_the_wheel() {
    let mut rig = rig_with_open_wheel();
    let closed = Effect::Feedback(Feedback::Closed);
    let expected = [Effect::Wheel(Grip::Close), closed, Effect::HoldPointer(false)];
    assert_eq!(rig.touch(Touch::Cancel), expected);
    assert_eq!(rig.slide(at(180.0)), []);
    assert_eq!(grips(&rig.down(at(0.0))), [opened(Key::KEY_TAB)]);
}

#[test]
fn whatever_ends_a_touch_closes_the_wheel() {
    let same = profile(WEAPONS);
    let elsewhere = Layout { center_x: 600.0, ..LAYOUT };
    let settings = Config::parse(WEAPONS).unwrap().settings;
    for (what, change) in [
        (
            "other functions",
            Box::new(|dial: &mut Dial| dial.set_profile(profile(ONE)))
                as Box<dyn Fn(&mut Dial) -> Vec<Effect>>,
        ),
        ("another layout", Box::new(move |dial| dial.configure(settings.clone(), elsewhere))),
        ("the driver", Box::new(|dial| dial.follow(Some(false)))),
        ("the end", Box::new(Dial::shut_down)),
    ] {
        let mut rig = rig_with_open_wheel();
        assert_eq!(rig.dial.set_profile(same.clone()), [], "nothing has changed");
        assert_eq!(grips(&change(&mut rig.dial)), [Grip::Close], "{what}");
        assert_eq!(grips(&rig.slide(at(180.0))), [], "{what}");
        assert_eq!(grips(&rig.wait(1.0)), [], "{what}");
        assert_eq!(grips(&rig.up()), [], "{what}");
    }
}

#[test]
fn a_wheel_that_ends_early_does_not_point() {
    let mut rig = Rig::on(WEAPONS);
    rig.down(at(90.0));
    assert_eq!(grips(&rig.dial.set_profile(profile(ONE))), [Grip::Close]);
    assert_eq!(grips(&rig.wait(0.2)), []);
}

#[test]
fn a_wheel_has_the_dial_on_the_screen_like_other_functions() {
    let view = Effect::Feedback(Feedback::View { group: None, selected: None, active: Some(0) });
    let pictures = |effects: &[Effect]| {
        let is_picture = |effect: &&Effect| matches!(effect, Effect::Feedback(_));
        effects.iter().filter(is_picture).cloned().collect::<Vec<_>>()
    };
    // The swipe has brought it there, and it stays.
    let mut rig = Rig::off(WEAPONS);
    assert!(pictures(&rig.flick()).contains(&view));
    let effects = rig.down(at(90.0));
    assert!(pictures(&effects).is_empty() && grips(&effects) == [opened(Key::KEY_TAB)]);
    assert!(pictures(&rig.wait(0.15)).is_empty());
    assert!(pictures(&rig.up()).is_empty());
    // It has left after a while, and comes back.
    assert_eq!(pictures(&rig.wait(5.0)), [Effect::Feedback(Feedback::Closed)]);
    let effects = rig.down(at(90.0));
    assert_eq!(pictures(&effects), [view]);
    assert_eq!(grips(&effects), [opened(Key::KEY_TAB)]);
}

#[test]
fn another_finger_takes_the_dial_back_that_a_wheel_has_brought() {
    let mut rig = Rig::on(WEAPONS);
    assert!(!closes(&rig.down(at(0.0))));
    let effects = rig.touch(Touch::Cancel);
    assert!(closes(&effects) && grips(&effects) == [Grip::Close]);
    // One that was there before stays.
    rig.down(at(0.0));
    rig.up();
    rig.down(at(0.0));
    assert!(!closes(&rig.touch(Touch::Cancel)));
}

#[test]
fn a_wheel_in_a_menu_is_opened_like_other_functions() {
    let mut rig = rig_with_wheel_from_menu();
    let effects = rig.down(at(180.0));
    assert!(!closes(&effects) && grips(&effects) == [opened(Key::KEY_LEFTALT)]);
    rig.up();
    // It stays open for the next touch.
    assert_eq!(grips(&rig.down(at(180.0))), [opened(Key::KEY_LEFTALT)]);
    rig.up();
    let menu = Feedback::View { group: None, selected: None, active: None };
    assert!(rig.press().contains(&Effect::Feedback(menu)));
    assert_eq!(grips(&rig.down(at(300.0))), [], "the menu turns no wheel");
}

#[test]
fn a_wheel_comes_before_functions_for_held_keys() {
    let mut rig = rig_with_wheel_from_menu();
    assert_eq!(grips(&rig.down(at(0.0))), [opened(Key::KEY_LEFTALT)]);
    // The desktop tells of the key that the wheel itself holds.
    assert_eq!(rig.dial.hold_key(Some(Modifier::Alt)), []);
    assert!(!rig.dial.waits_for_keys());
    rig.wait(0.15);
    assert!(points_at(&rig.slide(at(90.0)), 90.0));
    assert_eq!(grips(&rig.up()), [Grip::Close]);
    // That the key is up can be told late.
    assert_eq!(grips(&rig.down(at(0.0))), [opened(Key::KEY_LEFTALT)]);
    rig.up();
    assert_eq!(rig.dial.hold_key(None), []);
}

#[test]
fn a_wheel_takes_the_place_of_a_function_for_a_key() {
    let mut rig = Rig::on(GAME);
    rig.dial.hold_key(Some(Modifier::Alt));
    rig.down(at(0.0));
    rig.slide(at(20.0));
    rig.up();
    let mut effects = rig.dial.set_profile(profile(WEAPONS));
    effects.extend(rig.down(at(0.0)));
    let view = Feedback::View { group: None, selected: None, active: Some(0) };
    let mut pictures = effects.iter().filter(|effect| matches!(effect, Effect::Feedback(_)));
    assert_eq!(pictures.next_back(), Some(&Effect::Feedback(view)));
    assert_eq!(grips(&effects), [opened(Key::KEY_TAB)]);
}

#[test]
fn holding_the_centre_still_opens_the_settings_with_a_wheel() {
    let mut rig = Rig::on(WEAPONS);
    rig.down(BUTTON);
    assert_eq!(opens_settings(&rig.wait(1.0)), 1);
    assert_eq!(grips(&rig.slide(at(90.0))), []);
}

// An app with the dial of Windows

/// The same functions for an app that has it. The keys of all others count there, too.
fn left_to_windows(functions: &str) -> Arc<Profile> {
    let functions = functions.replace("[[default.function", "[[app.function");
    let app = format!("[[app]]\nmatch = [\"paint\"]\nwindows_dial = true\n{functions}");
    Arc::new(Config::parse(&format!("{KEYS}{app}")).unwrap().apps[0].profile.clone())
}

impl Rig {
    /// The driver of the touchpad has switched the dial on.
    fn followed(functions: &str) -> Self {
        let mut rig = Self::off(functions);
        rig.dial.follow(Some(true));
        rig
    }
}

#[test]
fn a_touch_only_holds_the_pointer_if_windows_has_the_dial() {
    for functions in [ONE, MENU, PROGRAM, KEYS, WEAPONS] {
        let mut rig = Rig::followed(MENU);
        assert_eq!(rig.dial.set_profile(left_to_windows(functions)), []);
        assert!(!rig.dial.uses_keys());
        for key in [None, SHIFT] {
            rig.dial.hold_key(key);
            assert_eq!(rig.down(at(0.0)), [Effect::HoldPointer(true)]);
            for degrees in (10..=720).step_by(10) {
                assert_eq!(rig.slide(at(f64::from(degrees))), [], "{functions}");
            }
            assert_eq!(rig.slide(BUTTON), []);
            assert!(!rig.dial.waits_for_keys());
            assert_eq!(rig.up(), [Effect::HoldPointer(false)]);
            assert_eq!(rig.press(), [Effect::HoldPointer(true), Effect::HoldPointer(false)]);
            rig.down(BUTTON);
            assert_eq!(rig.dial.deadline(), None, "the settings do not open");
            assert_eq!(rig.wait(5.0), []);
            assert_eq!(rig.touch(Touch::Cancel), [Effect::HoldPointer(false)]);
        }
    }
}

#[test]
fn the_dial_is_not_on_the_screen_while_windows_has_it() {
    let mut rig = Rig::followed(MENU);
    rig.down(at(315.0));
    rig.up();
    assert_eq!(rig.dial.set_profile(left_to_windows(ONE)), HIDDEN);
    rig.press();
    assert_eq!(rig.dial.set_profile(profile(MENU)), [view(None, None)], "it is there again");
    // Also if the swipe has switched it on there.
    let mut rig = Rig::off(MENU);
    rig.dial.follow(Some(false));
    rig.dial.set_profile(left_to_windows(ONE));
    let mut on = vec![Effect::Switch(true)];
    on.extend(HIDDEN);
    assert_eq!(rig.dial.swiped(Some(true), rig.now), on);
    assert_eq!(rig.dial.set_profile(profile(MENU)), [view(None, None)]);
}

#[test]
fn a_function_for_a_key_ends_when_windows_gets_the_dial() {
    let mut rig = Rig::followed(KEYS);
    rig.dial.hold_key(SHIFT);
    assert_eq!(rig.down(at(0.0)), [Effect::HoldPointer(true), VOLUME]);
    assert_eq!(rig.dial.set_profile(left_to_windows(ONE)), HIDDEN);
    assert_eq!(rig.turn(0.0, 90.0), NO_SCROLL);
    assert_eq!(rig.up(), [Effect::HoldPointer(false)]);
    assert_eq!(rig.dial.hold_key(None), []);
}

#[test]
fn what_a_touch_does_ends_when_windows_gets_the_dial() {
    for (functions, start) in [(MENU, at(0.0)), (MENU, BUTTON), (WEAPONS, at(0.0))] {
        let mut rig = Rig::followed(functions);
        rig.down(at(0.0));
        rig.up();
        rig.down(start);
        let effects = rig.dial.set_profile(left_to_windows(ONE));
        assert!(closes(&effects), "{effects:?}");
        let released = Effect::Feedback(Feedback::Press(false));
        assert_eq!(effects.contains(&released), start == BUTTON);
        assert_eq!(grips(&effects).len(), usize::from(functions == WEAPONS));
        assert_eq!(rig.turn(0.0, 90.0), NO_SCROLL);
        assert_eq!(rig.wait(2.0), []);
        assert_eq!(rig.up(), [Effect::HoldPointer(false)], "the pointer stays still until then");
    }
}

/// As on Linux. Then Windows has no dial that somebody could use.
#[test]
fn nobody_gets_the_dial_if_odial_switches_it_itself() {
    let mut rig = Rig::on(MENU);
    rig.dial.set_profile(left_to_windows(ONE));
    rig.down(at(0.0));
    assert_eq!(rig.turn(0.0, 90.0), [1, 1, 1]);
    rig.up();
    rig.down(BUTTON);
    assert_eq!(opens_settings(&rig.wait(1.0)), 1);
}

#[test]
fn a_function_for_a_key_does_not_come_back_with_the_dial() {
    for (mut rig, before) in [(Rig::on(KEYS), vec![]), (Rig::open(KEYS), vec![view(None, None)])] {
        rig.dial.set_profile(left_to_windows(KEYS));
        rig.dial.hold_key(SHIFT);
        assert_eq!(rig.down(at(0.0)), [Effect::HoldPointer(true), VOLUME]);
        assert_eq!(rig.dial.follow(Some(true)), HIDDEN);
        rig.up();
        assert_eq!(rig.dial.follow(None), before, "closed or open, as before the key");
    }
}

/// It can come and go while odial runs.
#[test]
fn windows_gets_the_dial_when_its_driver_comes() {
    let mut rig = Rig::on(MENU);
    rig.dial.set_profile(left_to_windows(ONE));
    rig.down(at(0.0));
    assert_eq!(rig.dial.follow(Some(true)), HIDDEN);
    assert_eq!(rig.turn(0.0, 90.0), NO_SCROLL);
    rig.up();
    rig.down(at(0.0));
    assert_eq!(rig.dial.follow(None), [view(None, Some(0))]);
    assert_eq!(rig.turn(0.0, 90.0), NO_SCROLL, "this touch was for Windows");
    rig.up();
    rig.down(at(0.0));
    assert_eq!(rig.turn(0.0, 90.0), [1, 1, 1]);
}
