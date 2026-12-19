//! Tells dragging from clicking, and where the dial goes.

use crate::place::Place;

/// Less than this is the tremble of a hand, in points.
const THRESHOLD: f64 = 6.0;

/// Lasts from pressing the button until it is released. The mouse is measured on the sheet
/// behind the dial, which does not move.
#[derive(Debug)]
pub struct Drag {
    /// Where the button was pressed.
    start: (f64, f64),
    /// From the corner of the dial to the mouse.
    grip: (f64, f64),
    has_moved: bool,
}

impl Drag {
    pub fn new(mouse: (f64, f64), dial: Place) -> Self {
        let grip = (mouse.0 - f64::from(dial.x), mouse.1 - f64::from(dial.y));
        Self { start: mouse, grip, has_moved: false }
    }

    /// Where the dial belongs now, in a sheet of the size `area`.
    pub fn motion(&mut self, mouse: (f64, f64), area: (i32, i32)) -> Option<Place> {
        let way = (mouse.0 - self.start.0).hypot(mouse.1 - self.start.1);
        self.has_moved |= way >= THRESHOLD;
        let place = Place {
            x: (mouse.0 - self.grip.0).round() as i32,
            y: (mouse.1 - self.grip.1).round() as i32,
        };
        self.has_moved.then(|| place.inside(area))
    }

    pub fn is_click(&self) -> bool {
        !self.has_moved
    }
}
