//! Decides what touches on the dial mean. Pure: touches and time in, effects out.

use std::sync::Arc;
use std::time::Instant;

use crate::config::{Action, Layout, Profile, Settings};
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
    Feedback(Feedback),
}

/// What an on-screen dial needs to know. Numbers are indexes into the profile's functions.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Feedback {
    View { selected: Option<usize>, active: Option<usize> },
    Press(bool),
    Step { function: usize, direction: Direction },
}

/// A finger resting on the edge of the centre button wobbles. A press tolerates leaving it by
/// this much of its radius...
const PRESS_MARGIN: f64 = 1.15;
/// ...and a turning finger is only over the button when it is this deep inside.
const TURN_MARGIN: f64 = 0.85;

/// What the current touch is used for.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Contact {
    None,
    /// Started on the corner icon and still on it.
    Icon {
        since: Instant,
    },
    /// Started on the centre button and still on it.
    Button,
    /// Turning, with the degrees collected towards the next step.
    Ring {
        last: Point,
        collected: f64,
    },
    /// Not, or no longer, operating the dial.
    Ignored,
}

pub struct Dial {
    settings: Settings,
    layout: Layout,
    /// Horizontal size of the touchpad, to find the icon in its right corner.
    width: f64,
    profile: Arc<Profile>,
    on: bool,
    contact: Contact,
    pointer_held: bool,
    last_touch: Option<Instant>,
    /// The menu entry under, or last under, the finger.
    selected: Option<usize>,
    /// The selection before the current touch, in case that turns out to be no dial touch.
    selected_before: Option<usize>,
    /// The function opened from the menu.
    opened: Option<usize>,
}

impl Dial {
    pub fn new(settings: Settings, layout: Layout, width: f64, profile: Arc<Profile>) -> Self {
        Self {
            settings,
            layout,
            width,
            profile,
            on: false,
            contact: Contact::None,
            pointer_held: false,
            last_touch: None,
            selected: None,
            selected_before: None,
            opened: None,
        }
    }

    pub fn touch(&mut self, touch: Touch, now: Instant) -> Vec<Effect> {
        // Time may have run out before this touch without the caller's timer firing yet.
        let mut effects = self.tick(now);
        self.last_touch = Some(now);
        match touch {
            Touch::Down(point) => self.start(point, now, &mut effects),
            Touch::Move(point) => self.slide(point, &mut effects),
            Touch::Up => self.end(true, &mut effects),
            Touch::Cancel => self.end(false, &mut effects),
        }
        effects
    }

    /// Does what is due by now. Call it at `deadline()`.
    pub fn tick(&mut self, now: Instant) -> Vec<Effect> {
        let mut effects = Vec::new();
        if self.deadline().is_some_and(|deadline| now >= deadline) {
            if self.on {
                self.switch_off(&mut effects);
            } else {
                self.on = true;
                effects.push(Effect::Switch(true));
                effects.push(self.view());
            }
            if self.contact != Contact::None {
                self.contact = Contact::Ignored;
            }
        }
        effects
    }

    /// When something happens if there are no touches until then.
    pub fn deadline(&self) -> Option<Instant> {
        match self.contact {
            Contact::Icon { since } => Some(since + self.settings.activation_time),
            Contact::None if self.on => Some(self.last_touch? + self.settings.idle_timeout?),
            _ => None,
        }
    }

    /// Replaces the functions, for example because another window became active.
    pub fn set_profile(&mut self, profile: Arc<Profile>) -> Vec<Effect> {
        let mut effects = Vec::new();
        if self.profile == profile {
            return effects;
        }
        self.profile = profile;
        self.close_menu();
        self.abandon_press(&mut effects);
        if let Contact::Ring { .. } = self.contact {
            self.contact = Contact::Ignored;
        }
        if self.on {
            effects.push(self.view());
        }
        effects
    }

    /// Leaves nothing held or lit. The dial can be used again afterwards.
    pub fn shut_down(&mut self) -> Vec<Effect> {
        let mut effects = Vec::new();
        self.abandon_press(&mut effects);
        if self.on {
            self.switch_off(&mut effects);
        }
        self.contact = Contact::None;
        effects
    }

    fn switch_off(&mut self, effects: &mut Vec<Effect>) {
        self.on = false;
        self.close_menu();
        self.release_pointer(effects);
        effects.push(Effect::Switch(false));
    }

    fn close_menu(&mut self) {
        self.selected = None;
        self.selected_before = None;
        self.opened = None;
    }

    fn abandon_press(&mut self, effects: &mut Vec<Effect>) {
        if self.contact == Contact::Button {
            effects.push(Effect::Feedback(Feedback::Press(false)));
            self.contact = Contact::Ignored;
        }
    }

    fn release_pointer(&mut self, effects: &mut Vec<Effect>) {
        if std::mem::take(&mut self.pointer_held) {
            effects.push(Effect::HoldPointer(false));
        }
    }

    fn start(&mut self, point: Point, now: Instant, effects: &mut Vec<Effect>) {
        self.selected_before = self.selected;
        self.contact = if self.on_icon(point) {
            Contact::Icon { since: now }
        } else if self.on && self.radius(point) <= self.layout.diameter / 2.0 {
            self.pointer_held = true;
            effects.push(Effect::HoldPointer(true));
            if self.radius(point) < self.button_radius() {
                effects.push(Effect::Feedback(Feedback::Press(true)));
                Contact::Button
            } else {
                Contact::Ring { last: point, collected: 0.0 }
            }
        } else {
            Contact::Ignored
        };
        self.turn(point, effects);
    }

    fn slide(&mut self, point: Point, effects: &mut Vec<Effect>) {
        match self.contact {
            Contact::Icon { .. } if !self.on_icon(point) => self.contact = Contact::Ignored,
            Contact::Button if self.radius(point) > self.button_radius() * PRESS_MARGIN => {
                effects.push(Effect::Feedback(Feedback::Press(false)));
                self.contact = Contact::Ring { last: point, collected: 0.0 };
            }
            _ => {}
        }
        self.turn(point, effects);
    }

    fn end(&mut self, lifted: bool, effects: &mut Vec<Effect>) {
        if self.contact == Contact::Button {
            effects.push(Effect::Feedback(Feedback::Press(false)));
            if lifted {
                self.press(effects);
            }
        } else if !lifted && self.selected != self.selected_before {
            self.selected = self.selected_before;
            effects.push(self.view());
        }
        self.contact = Contact::None;
        self.release_pointer(effects);
    }

    fn press(&mut self, effects: &mut Vec<Effect>) {
        if self.opened.take().is_some() {
            effects.push(self.view());
            return;
        }
        let Some(index) = self.active().or(self.selected) else { return };
        if let Some(action) = &self.profile.functions[index].press {
            effects.push(Effect::Run(action.clone()));
        } else if self.is_menu() {
            self.opened = Some(index);
            effects.push(self.view());
        }
    }

    /// Follows the finger on the ring: picks from the menu or collects rotation.
    fn turn(&mut self, point: Point, effects: &mut Vec<Effect>) {
        let Contact::Ring { last, mut collected } = self.contact else { return };
        let centre = self.button_radius() * TURN_MARGIN;
        match self.active() {
            None if self.radius(point) >= centre => self.select(self.angle(point), effects),
            // Passing the centre swings the angle around without any turning.
            Some(index) if self.closest_radius(last, point) >= centre => {
                collected += shortest_turn(self.angle(last), self.angle(point));
                self.run_steps(index, &mut collected, effects);
            }
            _ => {}
        }
        self.contact = Contact::Ring { last: point, collected };
    }

    fn select(&mut self, angle: f64, effects: &mut Vec<Effect>) {
        let functions = self.profile.functions.len();
        let slices = functions.max(self.settings.menu_slices);
        let slice = (angle / 360.0 * slices as f64) as usize;
        let selected = (slice < functions).then_some(slice);
        if selected != self.selected {
            self.selected = selected;
            effects.push(self.view());
        }
    }

    fn run_steps(&self, index: usize, collected: &mut f64, effects: &mut Vec<Effect>) {
        let function = &self.profile.functions[index];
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

    fn view(&self) -> Effect {
        Effect::Feedback(Feedback::View { selected: self.selected, active: self.active() })
    }

    fn is_menu(&self) -> bool {
        self.profile.functions.len() > 1
    }

    /// The function that rotation controls.
    fn active(&self) -> Option<usize> {
        if self.is_menu() { self.opened } else { Some(0) }
    }

    fn on_icon(&self, point: Point) -> bool {
        point.x >= self.width - self.layout.icon_width && point.y <= self.layout.icon_height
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
