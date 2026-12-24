//! Where the dial is, and how that is remembered.

use std::path::Path;
use std::{fs, io};

use odial::config::{Display, Position};

/// The top left corner of the dial, in points from the one of the area that panels leave free.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Place {
    pub x: i32,
    pub y: i32,
}

/// The place furthest to the right and to the bottom where all of a dial of that size is in the
/// area.
pub fn room(area: (i32, i32), size: u32) -> (i32, i32) {
    let along = |length: i32| (length - size as i32).max(0);
    (along(area.0), along(area.1))
}

/// `room` is the one for the size of the dial.
impl Place {
    pub fn configured(display: &Display, room: (i32, i32)) -> Self {
        use Position::*;

        let margin = i32::from(display.margin);
        let along = |last: i32, is_start: bool, is_end: bool| {
            if is_start {
                margin
            } else if is_end {
                last - margin
            } else {
                last / 2
            }
        };
        let position = display.position;
        Self {
            x: along(
                room.0,
                matches!(position, Left | TopLeft | BottomLeft),
                matches!(position, Right | TopRight | BottomRight),
            ),
            y: along(
                room.1,
                matches!(position, Top | TopLeft | TopRight),
                matches!(position, Bottom | BottomLeft | BottomRight),
            ),
        }
        .inside(room)
    }

    /// Where it was dragged to comes before the configured position.
    pub fn choose(dragged: Option<Self>, display: &Display, room: (i32, i32)) -> Self {
        dragged.unwrap_or_else(|| Self::configured(display, room)).inside(room)
    }

    /// The nearest place where all of the dial is in the area.
    pub fn inside(self, room: (i32, i32)) -> Self {
        Self { x: self.x.clamp(0, room.0), y: self.y.clamp(0, room.1) }
    }

    pub fn load(path: &Path) -> Option<Self> {
        let text = fs::read_to_string(path).ok()?;
        let numbers: Option<Vec<i32>> =
            text.split_whitespace().map(|number| number.parse().ok()).collect();
        match numbers?[..] {
            [x, y] => Some(Self { x, y }),
            _ => None,
        }
    }

    pub fn save(self, path: &Path) -> io::Result<()> {
        if let Some(folder) = path.parent() {
            fs::create_dir_all(folder)?;
        }
        fs::write(path, format!("{} {}\n", self.x, self.y))
    }
}
