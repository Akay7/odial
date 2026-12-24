//! Where the dial is, and how that is remembered.

use std::path::Path;
use std::{fs, io};

use odial::config::{Display, Position};

use crate::picture::SIZE;

/// The top left corner of the dial, in points from the one of the area that panels leave free.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Place {
    pub x: i32,
    pub y: i32,
}

impl Place {
    pub fn configured(display: &Display, area: (i32, i32)) -> Self {
        use Position::*;

        let margin = i32::from(display.margin);
        let along = |length: i32, is_start: bool, is_end: bool| {
            let last = length - SIZE as i32;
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
                area.0,
                matches!(position, Left | TopLeft | BottomLeft),
                matches!(position, Right | TopRight | BottomRight),
            ),
            y: along(
                area.1,
                matches!(position, Top | TopLeft | TopRight),
                matches!(position, Bottom | BottomLeft | BottomRight),
            ),
        }
        .inside(area)
    }

    /// Where it was dragged to comes before the configured position.
    pub fn choose(dragged: Option<Self>, display: &Display, area: (i32, i32)) -> Self {
        dragged.unwrap_or_else(|| Self::configured(display, area)).inside(area)
    }

    /// The nearest place where all of the dial is in the area.
    pub fn inside(self, area: (i32, i32)) -> Self {
        let within = |from: i32, length: i32| from.clamp(0, (length - SIZE as i32).max(0));
        Self { x: within(self.x, area.0), y: within(self.y, area.1) }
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
