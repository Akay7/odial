//! Decides what touches on the dial mean. Pure: touches and time in, effects out.

use std::sync::Arc;
use std::time::{Duration, Instant};

use crate::config::{Action, Function, Layout, Modifier, Profile, Settings, Wheel};
use crate::touch::{Point, Touch};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Direction {
    Clockwise,
    Counterclockwise,
}

/// Something the dial wants done.
#[derive(Debug, Clone, PartialEq)]
pub enum Effect {
    /// The dial was switched on or off.
    Switch(bool),
    /// Keep the pointer still while the finger is on the dial, or let it go.
    HoldPointer(bool),
    Run(Action),
    OpenSettings,
    Wheel(Grip),
    Feedback(Feedback),
}

/// What happens to the radial menu of an app or game.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Grip {
    /// Press its button and keep it down.
    Open(Wheel),
    /// In degrees clockwise from the top.
    Point(f64),
    /// Release the button. The game then takes what was last pointed at.
    Close,
}

/// What an on-screen dial needs to know. Numbers are indexes into the profile's functions.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Feedback {
    View {
        /// If it is the menu or a function of a group, its number in the profile. The other
        /// numbers then count in the group.
        group: Option<usize>,
        selected: Option<usize>,
        active: Option<usize>,
    },
    /// A function of `Profile::quick` is in use, because its key is held. The next `View` or
    /// `Closed` is what was there before.
    Quick(usize),
    /// The dial is on, but closed or hidden on the screen. A `View` or `Quick` opens it.
    Closed,
    Press(bool),
    /// The number counts in what the last `View` or `Quick` was about.
    Step {
        function: usize,
        direction: Direction,
    },
}

/// A finger resting on the edge of the centre button wobbles. A press tolerates leaving it by
/// this much of its radius...
const PRESS_MARGIN: f64 = 1.15;
/// ...and a turning finger is only over the button when it is this deep inside.
const TURN_MARGIN: f64 = 0.85;

/// How long the centre is held to open the settings.
const SETTINGS_TIME: Duration = Duration::from_secs(1);

/// How long the game gets to open its wheel. Before that, pointing would turn the view.
const WHEEL_TIME: Duration = Duration::from_millis(150);

/// How far a swipe goes, as a part of the way from its start to the centre of the touchpad...
const SWIPE_LENGTH: f64 = 0.2;
/// ...how far from that direction, in degrees...
const SWIPE_DEVIATION: f64 = 30.0;
/// ...how far below the horizontal at least, because moving the pointer along the top is common...
const SWIPE_DESCENT: f64 = 12.0;
/// ...and how long it may take.
const SWIPE_TIME: Duration = Duration::from_secs(1);

/// What the current touch is used for.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Contact {
    None,
    /// Started on the corner icon, which may become a swipe.
    Swipe {
        since: Instant,
        start: Point,
    },
    /// Started on the centre button and still on it.
    Button {
        since: Instant,
    },
    /// Turning, with the degrees collected towards the next step. Once a held key was used,
    /// nothing else happens without one: the user would not expect the rest of the way to select
    /// something, or to turn another function.
    Ring {
        last: Point,
        collected: f64,
        used_key: bool,
    },
    /// Holding a radial menu open.
    Wheel {
        since: Instant,
        /// Where the finger was last, outside of the centre.
        angle: f64,
        /// Whether the game was told a direction yet.
        points: bool,
    },
    /// Not, or no longer, operating the dial.
    Ignored,
}

pub struct Dial {
    settings: Settings,
    layout: Layout,
    /// The bottom right corner of the touchpad. The icon is at the top of that side.
    far_corner: Point,
    profile: Arc<Profile>,
    on: bool,
    /// See `follow`.
    is_switched_elsewhere: bool,
    contact: Contact,
    pointer_held: bool,
    last_touch: Option<Instant>,
    /// When the dial itself was last touched. Other touches move the pointer.
    last_use: Option<Instant>,
    /// Open on the screen. Only possible while it is on.
    shown: bool,
    /// Whether it was open before the current touch.
    shown_before: bool,
    /// The group whose functions are the menu now, or the main menu.
    group: Option<usize>,
    /// The menu entry under, or last under, the finger.
    selected: Option<usize>,
    /// The selection before the current touch, in case that turns out to be no dial touch.
    selected_before: Option<usize>,
    /// The function opened from the menu.
    opened: Option<usize>,
    /// The key that the user holds.
    key: Option<Modifier>,
    /// The function of `Profile::quick` that is in use, and on the screen. Everything above stays
    /// as it was before, also `shown`.
    quick: Option<usize>,
    /// The same before the current touch.
    quick_before: Option<usize>,
}

impl Dial {
    pub fn new(
        settings: Settings,
        layout: Layout,
        far_corner: Point,
        profile: Arc<Profile>,
    ) -> Self {
        Self {
            settings,
            layout,
            far_corner,
            profile,
            on: false,
            is_switched_elsewhere: false,
            contact: Contact::None,
            pointer_held: false,
            last_touch: None,
            last_use: None,
            shown: false,
            shown_before: false,
            group: None,
            selected: None,
            selected_before: None,
            opened: None,
            key: None,
            quick: None,
            quick_before: None,
        }
    }

    pub fn touch(&mut self, touch: Touch, now: Instant) -> Vec<Effect> {
        // Time may have run out before this touch without the caller's timer firing yet.
        let mut effects = self.tick(now);
        self.last_touch = Some(now);
        if self.pointer_held {
            self.last_use = Some(now);
        }
        match touch {
            Touch::Down(point) => self.start(point, now, &mut effects),
            Touch::Move(point) => self.slide(point, now, &mut effects),
            Touch::Up => self.end(true, &mut effects),
            Touch::Cancel => self.end(false, &mut effects),
        }
        effects
    }

    /// The key that the user holds from now on, if it is a single one. It is only used with a
    /// finger on the ring, because people also hold Shift while they type.
    pub fn hold_key(&mut self, key: Option<Modifier>) -> Vec<Effect> {
        let mut effects = Vec::new();
        self.key = key;
        let wanted = self.function_for_key();
        if let Contact::Ring { last, .. } = self.contact
            && wanted.is_some()
        {
            self.turn(last, &mut effects);
        }
        if self.quick != wanted {
            self.leave_quick(&mut effects);
        }
        effects
    }

    /// Whether `hold_key` makes a difference before a touch.
    pub fn uses_keys(&self) -> bool {
        self.on && !self.is_left_to_windows() && !self.profile.quick.is_empty()
    }

    /// Whether it makes one without a touch.
    pub fn waits_for_keys(&self) -> bool {
        let is_turning = matches!(self.contact, Contact::Ring { .. });
        self.uses_keys() && (is_turning || self.quick.is_some())
    }

    /// Does what is due by now. Call it at `deadline()`.
    pub fn tick(&mut self, now: Instant) -> Vec<Effect> {
        let mut effects = Vec::new();
        let is_due = |deadline: Option<Instant>| deadline.is_some_and(|deadline| now >= deadline);
        if is_due(self.switch_deadline()) {
            self.switch_off(&mut effects);
        } else if is_due(self.wheel_deadline()) {
            if let Contact::Wheel { angle, points, .. } = &mut self.contact {
                *points = true;
                effects.push(Effect::Wheel(Grip::Point(*angle)));
            }
        } else if is_due(self.settings_deadline()) {
            self.abandon_touch(&mut effects);
            effects.push(Effect::OpenSettings);
        } else if is_due(self.hide_deadline()) {
            self.hide(&mut effects);
        }
        effects
    }

    /// Whether the dial is about to hide or switch off only because nobody has touched it.
    pub fn is_unused(&self, now: Instant) -> bool {
        let deadlines = [self.switch_deadline(), self.hide_deadline()];
        deadlines.into_iter().flatten().any(|deadline| now >= deadline)
    }

    /// Counts the time without touches from now on.
    pub fn stay(&mut self, now: Instant) {
        self.last_touch = Some(now);
        self.last_use = Some(now);
    }

    /// When something happens if there are no touches until then.
    pub fn deadline(&self) -> Option<Instant> {
        let deadlines = [
            self.switch_deadline(),
            self.wheel_deadline(),
            self.settings_deadline(),
            self.hide_deadline(),
        ];
        deadlines.into_iter().flatten().min()
    }

    fn wheel_deadline(&self) -> Option<Instant> {
        let Contact::Wheel { since, points: false, .. } = self.contact else { return None };
        Some(since + WHEEL_TIME)
    }

    fn settings_deadline(&self) -> Option<Instant> {
        let Contact::Button { since } = self.contact else { return None };
        Some(since + SETTINGS_TIME)
    }

    fn switch_deadline(&self) -> Option<Instant> {
        let is_idle = self.on && !self.is_switched_elsewhere && self.contact == Contact::None;
        if is_idle { Some(self.last_touch? + self.settings.idle_timeout?) } else { None }
    }

    fn hide_deadline(&self) -> Option<Instant> {
        let is_unused = self.is_visible() && !self.pointer_held;
        if is_unused { Some(self.last_use? + self.settings.hide_after?) } else { None }
    }

    /// Replaces the functions, for example because another window became active.
    pub fn set_profile(&mut self, profile: Arc<Profile>) -> Vec<Effect> {
        let mut effects = Vec::new();
        if self.profile == profile {
            return effects;
        }
        self.profile = profile;
        self.leave_menu();
        self.abandon_touch(&mut effects);
        if let Contact::Ring { .. } = self.contact {
            self.contact = Contact::Ignored;
        }
        let was_visible = self.is_visible();
        self.quick = None;
        if was_visible {
            effects.push(self.view());
        }
        effects
    }

    /// Uses other settings and another layout from now on.
    pub fn configure(&mut self, settings: Settings, layout: Layout) -> Vec<Effect> {
        let mut effects = Vec::new();
        self.settings = settings;
        if self.layout != layout {
            self.layout = layout;
            // The finger is somewhere else on the new dial.
            self.ignore_touch(&mut effects);
        }
        effects
    }

    /// With a state, someone else switches the dial, such as the driver of the touchpad. The
    /// dial is then as they say, and neither its own swipe nor time switches it. Without one, it
    /// stays as it is and has its own swipe. It does not come to the screen by this.
    pub fn follow(&mut self, switch: Option<bool>) -> Vec<Effect> {
        let mut effects = Vec::new();
        let was_left = self.is_left_to_windows();
        self.is_switched_elsewhere = switch.is_some();
        if let Some(on) = switch {
            if let Contact::Swipe { .. } = self.contact {
                self.contact = Contact::Ignored;
            }
            if self.on != on {
                self.ignore_touch(&mut effects);
                if on {
                    self.switch_on(&mut effects);
                } else {
                    self.switch_off(&mut effects);
                }
            }
        }
        if self.is_left_to_windows() != was_left {
            // The touch was for the one that had the dial when it began.
            self.ignore_touch(&mut effects);
            let was_visible = self.is_visible();
            self.quick = None;
            if was_visible {
                effects.push(self.view());
            }
        }
        effects
    }

    /// Whether Windows has the dial now, because the user wants that for this app. It only has one
    /// while the driver of the touchpad switches it. What was on the screen is remembered.
    fn is_left_to_windows(&self) -> bool {
        self.is_switched_elsewhere && self.profile.windows_dial
    }

    /// `follow` for a change while odial runs. If the driver has switched its dial on, the user has
    /// swiped. If it has only just begun to switch, its dial may have been on for long.
    pub fn swiped(&mut self, switch: Option<bool>, now: Instant) -> Vec<Effect> {
        let was_off = self.is_switched_elsewhere && !self.on;
        let mut effects = self.follow(switch);
        if self.on && was_off {
            self.open(now, &mut effects);
        }
        effects
    }

    /// Leaves nothing held or lit. The dial can be used again afterwards.
    pub fn shut_down(&mut self) -> Vec<Effect> {
        let mut effects = Vec::new();
        self.abandon_touch(&mut effects);
        if self.on {
            self.switch_off(&mut effects);
        }
        self.contact = Contact::None;
        effects
    }

    fn switch_on(&mut self, effects: &mut Vec<Effect>) {
        self.on = true;
        effects.push(Effect::Switch(true));
    }

    /// Comes to the screen with the swipe that has switched it on, so that the user sees that.
    fn open(&mut self, now: Instant, effects: &mut Vec<Effect>) {
        self.shown = true;
        // The rest of that touch does not take it away again.
        self.shown_before = true;
        self.last_use = Some(now);
        effects.push(self.view());
    }

    fn switch_off(&mut self, effects: &mut Vec<Effect>) {
        self.on = false;
        self.shown = false;
        self.quick = None;
        self.leave_menu();
        self.release_pointer(effects);
        effects.push(Effect::Switch(false));
    }

    /// Back to the main menu, as it is when the dial opens.
    fn leave_menu(&mut self) {
        self.group = None;
        self.reset_menu();
    }

    /// Nothing is selected or open in the menu any more.
    fn reset_menu(&mut self) {
        self.selected = None;
        self.selected_before = None;
        self.opened = None;
    }

    /// Ends a wheel, because the program that it was for is not in front any more.
    pub fn close_wheel(&mut self) -> Vec<Effect> {
        let mut effects = Vec::new();
        if let Contact::Wheel { .. } = self.contact {
            self.abandon_touch(&mut effects);
        }
        effects
    }

    /// Ends a press or a wheel. The rest of the touch does nothing.
    fn abandon_touch(&mut self, effects: &mut Vec<Effect>) {
        match self.contact {
            Contact::Button { .. } => self.show_press(false, effects),
            Contact::Wheel { .. } => effects.push(Effect::Wheel(Grip::Close)),
            _ => return,
        }
        self.contact = Contact::Ignored;
    }

    /// Ends whatever the touch does. Its rest does nothing.
    fn ignore_touch(&mut self, effects: &mut Vec<Effect>) {
        self.abandon_touch(effects);
        if self.contact != Contact::None {
            self.contact = Contact::Ignored;
        }
    }

    fn show_press(&self, pressed: bool, effects: &mut Vec<Effect>) {
        if self.shown {
            effects.push(Effect::Feedback(Feedback::Press(pressed)));
        }
    }

    fn close(&mut self, effects: &mut Vec<Effect>) {
        self.leave_menu();
        self.hide(effects);
    }

    /// Leaves the screen, but keeps an open function for the next touch.
    fn hide(&mut self, effects: &mut Vec<Effect>) {
        if self.opened.is_none() {
            self.leave_menu();
        }
        if self.is_visible() {
            self.shown = false;
            self.quick = None;
            effects.push(self.view());
        }
    }

    /// Goes back to what was there before the key was used.
    fn leave_quick(&mut self, effects: &mut Vec<Effect>) {
        if self.quick.take().is_some() {
            effects.push(self.view());
        }
    }

    fn release_pointer(&mut self, effects: &mut Vec<Effect>) {
        if std::mem::take(&mut self.pointer_held) {
            effects.push(Effect::HoldPointer(false));
        }
    }

    fn start(&mut self, point: Point, now: Instant, effects: &mut Vec<Effect>) {
        self.selected_before = self.selected;
        self.shown_before = self.shown;
        self.quick_before = self.quick;
        self.contact = if self.on_icon(point) {
            if self.is_switched_elsewhere {
                Contact::Ignored
            } else {
                Contact::Swipe { since: now, start: point }
            }
        } else if self.on && self.radius(point) <= self.layout.diameter / 2.0 {
            self.pointer_held = true;
            effects.push(Effect::HoldPointer(true));
            if self.is_left_to_windows() {
                // Windows scrolls what is below the pointer.
                Contact::Ignored
            } else if self.radius(point) < self.button_radius() {
                // The centre is not for turning, so it is about what was there before.
                self.leave_quick(effects);
                self.show_press(true, effects);
                Contact::Button { since: now }
            } else {
                self.start_ring(point, now, effects)
            }
        } else {
            Contact::Ignored
        };
        self.turn(point, effects);
    }

    /// The finger has come to the ring.
    fn start_ring(&mut self, point: Point, now: Instant, effects: &mut Vec<Effect>) -> Contact {
        let active = self.active().and_then(|index| self.functions().get(index));
        let Some(wheel) = active.and_then(|function| function.wheel) else {
            return Contact::Ring { last: point, collected: 0.0, used_key: false };
        };
        if !std::mem::replace(&mut self.shown, true) {
            effects.push(self.view());
        }
        effects.push(Effect::Wheel(Grip::Open(wheel)));
        Contact::Wheel { since: now, angle: self.angle(point), points: false }
    }

    /// Follows the finger with an open wheel. So close to the middle, there is no direction.
    fn point(&mut self, point: Point, effects: &mut Vec<Effect>) {
        let is_on_centre = self.radius(point) < self.button_radius() * TURN_MARGIN;
        let to = self.angle(point);
        if let Contact::Wheel { angle, points, .. } = &mut self.contact
            && !is_on_centre
            && std::mem::replace(angle, to) != to
            && *points
        {
            effects.push(Effect::Wheel(Grip::Point(to)));
        }
    }

    fn slide(&mut self, point: Point, now: Instant, effects: &mut Vec<Effect>) {
        match self.contact {
            Contact::Swipe { .. } => self.swipe(point, now, effects),
            Contact::Button { .. } if self.radius(point) > self.button_radius() * PRESS_MARGIN => {
                self.show_press(false, effects);
                self.contact = self.start_ring(point, now, effects);
            }
            Contact::Wheel { .. } => self.point(point, effects),
            _ => {}
        }
        self.turn(point, effects);
    }

    /// Decides once the finger is far enough from where it started.
    fn swipe(&mut self, point: Point, now: Instant, effects: &mut Vec<Effect>) {
        let Contact::Swipe { since, start } = self.contact else { return };
        let way = (point.x - start.x, point.y - start.y);
        let to_centre = (self.far_corner.x / 2.0 - start.x, self.far_corner.y / 2.0 - start.y);
        if way.0.hypot(way.1) < to_centre.0.hypot(to_centre.1) * SWIPE_LENGTH {
            return;
        }
        self.contact = Contact::Ignored;
        let direction = |(x, y): (f64, f64)| y.atan2(x).to_degrees();
        let deviation = shortest_turn(direction(to_centre), direction(way));
        let descent = way.1.atan2(way.0.abs()).to_degrees();
        if deviation.abs() <= SWIPE_DEVIATION
            && descent >= SWIPE_DESCENT
            && now - since <= SWIPE_TIME
        {
            if self.on {
                self.switch_off(effects);
            } else {
                self.switch_on(effects);
                self.open(now, effects);
            }
        }
    }

    fn end(&mut self, lifted: bool, effects: &mut Vec<Effect>) {
        if let Contact::Button { .. } = self.contact {
            self.show_press(false, effects);
            if lifted {
                self.press(effects);
            }
        } else {
            // Only matters for a wheel here.
            self.abandon_touch(effects);
            if !lifted {
                self.take_back(effects);
            }
        }
        self.contact = Contact::None;
        self.release_pointer(effects);
    }

    /// Another finger has joined, so the touch of the ring was not for the dial.
    fn take_back(&mut self, effects: &mut Vec<Effect>) {
        // A function for a key that was there before the touch stays.
        let was_new = self.quick != self.quick_before && self.quick.take().is_some();
        if self.shown && !self.shown_before {
            self.hide(effects);
        } else if was_new || self.selected != self.selected_before {
            self.selected = self.selected_before;
            effects.push(self.view());
        }
    }

    /// Goes one step: opens the dial, opens or runs what is selected in the menu, or goes back.
    /// The way back leads from an open function over its group to the main menu, and then
    /// closes the dial.
    fn press(&mut self, effects: &mut Vec<Effect>) {
        let was_shown = std::mem::replace(&mut self.shown, true);
        let opened = self.opened.and_then(|index| self.functions().get(index));
        // Showing one again that is not on the screen would look as if nothing had happened.
        if !was_shown && opened.is_none_or(Function::is_shown) {
            effects.push(self.view());
            return;
        }
        if !self.profile.is_menu() {
            self.run_press_action(0, effects);
            self.close(effects);
        } else if self.opened.is_some() {
            self.reset_menu();
            effects.push(self.view());
        } else if let Some(index) = self.selected {
            if self.functions()[index].is_group() {
                self.group = Some(index);
                self.reset_menu();
            } else if self.run_press_action(index, effects) {
                // So that the next press goes back instead of running it again.
                self.reset_menu();
            } else {
                self.opened = Some(index);
            }
            effects.push(self.view());
        } else if self.group.is_some() {
            self.leave_menu();
            effects.push(self.view());
        } else {
            self.close(effects);
        }
    }

    /// Tells whether the function has one.
    fn run_press_action(&self, index: usize, effects: &mut Vec<Effect>) -> bool {
        let action = self.functions()[index].press.clone();
        let has_one = action.is_some();
        effects.extend(action.map(Effect::Run));
        has_one
    }

    /// Follows the finger on the ring: picks from the menu or collects rotation.
    fn turn(&mut self, point: Point, effects: &mut Vec<Effect>) {
        let Contact::Ring { last, mut collected, mut used_key } = self.contact else { return };
        let centre = self.button_radius() * TURN_MARGIN;
        // Passing the centre swings the angle around without any turning.
        let is_turning = self.closest_radius(last, point) >= centre;
        let way = shortest_turn(self.angle(last), self.angle(point));
        match (self.function_for_key(), self.active()) {
            (Some(index), _) if is_turning => {
                used_key = true;
                if self.quick.replace(index) != Some(index) {
                    // What was collected is for another function.
                    collected = 0.0;
                    effects.push(self.view());
                }
                collected += way;
                self.run_steps(&self.profile.quick[index], index, &mut collected, effects);
            }
            (None, None) if !used_key && self.radius(point) >= centre => {
                let changed = self.select(self.angle(point));
                if !std::mem::replace(&mut self.shown, true) || changed {
                    effects.push(self.view());
                }
            }
            (None, Some(index)) if !used_key && is_turning => {
                if !std::mem::replace(&mut self.shown, true) {
                    effects.push(self.view());
                }
                collected += way;
                self.run_steps(&self.functions()[index], index, &mut collected, effects);
            }
            _ => {}
        }
        self.contact = Contact::Ring { last: point, collected, used_key };
    }

    /// Tells whether the selection has changed.
    fn select(&mut self, angle: f64) -> bool {
        let functions = self.functions().len();
        let slices = functions.max(self.settings.menu_slices);
        let slice = (angle / 360.0 * slices as f64) as usize;
        let selected = (slice < functions).then_some(slice);
        std::mem::replace(&mut self.selected, selected) != selected
    }

    /// `index` is the number of the function for the display.
    fn run_steps(
        &self,
        function: &Function,
        index: usize,
        collected: &mut f64,
        effects: &mut Vec<Effect>,
    ) {
        let threshold = function.threshold.unwrap_or(self.settings.threshold);
        while collected.abs() >= threshold {
            let (direction, action) = if *collected > 0.0 {
                (Direction::Clockwise, &function.clockwise)
            } else {
                (Direction::Counterclockwise, &function.counterclockwise)
            };
            *collected -= threshold.copysign(*collected);
            if let Some(action) = action {
                effects.push(Effect::Run(action.clone()));
                effects.push(Effect::Feedback(Feedback::Step { function: index, direction }));
            }
        }
    }

    /// What is on the screen now.
    fn view(&self) -> Effect {
        Effect::Feedback(match self.quick {
            _ if self.is_left_to_windows() => Feedback::Closed,
            Some(index) => Feedback::Quick(index),
            None if !self.shown => Feedback::Closed,
            None => {
                Feedback::View { group: self.group, selected: self.selected, active: self.active() }
            }
        })
    }

    fn is_visible(&self) -> bool {
        self.shown || self.quick.is_some()
    }

    /// The one that turning would use now, by its place in `Profile::quick`.
    fn function_for_key(&self) -> Option<usize> {
        self.profile.function_for(self.key?)
    }

    /// Those of the current menu.
    fn functions(&self) -> &[Function] {
        self.profile.menu(self.group)
    }

    /// The function that rotation controls.
    fn active(&self) -> Option<usize> {
        if self.profile.is_menu() { self.opened } else { Some(0) }
    }

    fn on_icon(&self, point: Point) -> bool {
        point.x >= self.far_corner.x - self.layout.icon_width && point.y <= self.layout.icon_height
    }

    fn button_radius(&self) -> f64 {
        self.layout.button_diameter / 2.0
    }

    fn radius(&self, point: Point) -> f64 {
        (point.x - self.layout.center_x).hypot(point.y - self.layout.center_y)
    }

    /// How close the straight way from one point to another comes to the centre.
    fn closest_radius(&self, from: Point, to: Point) -> f64 {
        let (dx, dy) = (to.x - from.x, to.y - from.y);
        let length_squared = dx * dx + dy * dy;
        if length_squared == 0.0 {
            return self.radius(to);
        }
        let towards_centre =
            (self.layout.center_x - from.x) * dx + (self.layout.center_y - from.y) * dy;
        let along = (towards_centre / length_squared).clamp(0.0, 1.0);
        self.radius(Point { x: from.x + along * dx, y: from.y + along * dy })
    }

    /// Degrees clockwise from the top, from 0 up to but not including 360.
    fn angle(&self, point: Point) -> f64 {
        let (dx, dy) = (point.x - self.layout.center_x, point.y - self.layout.center_y);
        let angle = dx.atan2(-dy).to_degrees();
        if angle < 0.0 { (angle + 360.0) % 360.0 } else { angle }
    }
}

/// The turn from one angle to another, at most half a circle either way.
fn shortest_turn(from: f64, to: f64) -> f64 {
    (to - from + 540.0).rem_euclid(360.0) - 180.0
}
