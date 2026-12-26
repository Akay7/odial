//! The screen that the dial is on. Places are counted in points, as on Linux, but Windows counts
//! everything in pixels.

use crate::place::Place;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Screen {
    /// What the taskbar leaves free, in pixels: left, top, right and bottom. Screens to the left of
    /// the main one or above it have negative numbers.
    pub free: [i32; 4],
    /// The number of pixels per point, such as 1.5.
    pub scale: f64,
}

impl Screen {
    /// The free area in points.
    pub fn area(&self) -> (i32, i32) {
        let [left, top, right, bottom] = self.free;
        // Never more than there is.
        let points = |pixels: i32| (f64::from(pixels) / self.scale).floor() as i32;
        (points(right - left), points(bottom - top))
    }

    /// The top left corner of a dial at `place` that is `side` pixels wide.
    pub fn corner(&self, place: Place, side: u32) -> (i32, i32) {
        let [left, top, right, bottom] = self.free;
        let along = |points: i32, first: i32, end: i32| {
            let pixel = first + (f64::from(points) * self.scale).round() as i32;
            // Place and size are rounded on their own, which can be one pixel too much.
            pixel.min(end - side as i32).max(first)
        };
        (along(place.x, left, right), along(place.y, top, bottom))
    }

    /// Where a pixel is, in points from the corner of the free area.
    pub fn from_corner(&self, (x, y): (i32, i32)) -> (f64, f64) {
        let [left, top, ..] = self.free;
        (f64::from(x - left) / self.scale, f64::from(y - top) / self.scale)
    }
}
