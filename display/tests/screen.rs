//! From the points in which places are counted to the pixels of a screen of Windows, and back.

#![cfg(target_os = "windows")]

use odial::config::{Display, Position};
use odial_display::drag::Drag;
use odial_display::picture::side_at;
use odial_display::place::{Place, room};
use odial_display::windows::screen::Screen;

/// The built-in screen of the PX13 with its taskbar, and one to the left of it.
const BUILT_IN: Screen = Screen { free: [0, 0, 2880, 1728], scale: 1.5 };
const LEFT: Screen = Screen { free: [-1920, -200, 0, 832], scale: 1.0 };

const SIZES: [u32; 2] = [236, 158];
const POSITIONS: [Position; 9] = [
    Position::Center,
    Position::Top,
    Position::Bottom,
    Position::Left,
    Position::Right,
    Position::TopLeft,
    Position::TopRight,
    Position::BottomLeft,
    Position::BottomRight,
];

/// Whether all of the dial is in the free area.
fn is_inside(screen: &Screen, (x, y): (i32, i32), side: u32) -> bool {
    let [left, top, right, bottom] = screen.free;
    x >= left && y >= top && x + side as i32 <= right && y + side as i32 <= bottom
}

#[test]
fn the_free_area_is_counted_in_whole_points() {
    assert_eq!(BUILT_IN.area(), (1920, 1152));
    assert_eq!(LEFT.area(), (1920, 1032));
    // Never more than there is.
    assert_eq!(Screen { free: [0, 0, 1366, 767], scale: 1.25 }.area(), (1092, 613));
}

#[test]
fn a_place_counts_from_the_corner_of_the_free_area() {
    let place = Place { x: 11, y: 20 };
    assert_eq!(BUILT_IN.corner(place, 354), (17, 30));
    assert_eq!(LEFT.corner(place, 236), (-1909, -180));
    let above = Screen { free: [100, -1031, 2020, -48], scale: 1.25 };
    assert_eq!(above.corner(place, 295), (114, -1006));
}

#[test]
fn no_position_leaves_the_free_area() {
    for scale in [1.0, 1.25, 1.5, 1.75, 2.0, 2.25] {
        // All remainders, so that rounding goes in every direction.
        for more in 0..8 {
            let free = [-1503, -7, 377 + more, 912 + more];
            let screen = Screen { free, scale };
            for size in SIZES {
                let side = side_at(size, scale);
                let room = room(screen.area(), size);
                for position in POSITIONS {
                    for margin in [0, 1, 40, 10_000] {
                        let display = Display { position, margin, ..Default::default() };
                        let place = Place::configured(&display, room);
                        let corner = screen.corner(place, side);
                        let what = format!("{corner:?}, {side} in {free:?}, {position:?}");
                        assert!(is_inside(&screen, corner, side), "{what} at {scale}");
                    }
                }
            }
        }
    }
}

#[test]
fn on_a_screen_that_is_too_small_the_dial_starts_in_the_corner() {
    let small = Screen { free: [-300, 50, 0, 250], scale: 1.5 };
    let place = Place::choose(Some(Place { x: 70, y: 9 }), &Display::default(), {
        room(small.area(), 236)
    });
    assert_eq!(small.corner(place, 354), (-300, 50));
    let empty = Screen { free: [5, 5, 5, 5], scale: 1.0 };
    assert_eq!(empty.corner(Place { x: 0, y: 0 }, 236), (5, 5));
}

#[test]
fn the_dial_can_be_dragged_from_corner_to_corner() {
    for screen in [BUILT_IN, LEFT, Screen { free: [-1501, 3, 402, 1001], scale: 1.25 }] {
        let [left, top, right, bottom] = screen.free;
        let side = side_at(236, screen.scale);
        let room = room(screen.area(), 236);
        let grip = (left + 100, top + 120);
        let mut drag = Drag::new(screen.from_corner(grip), Place { x: 0, y: 0 });
        let mut to =
            |mouse| screen.corner(drag.motion(screen.from_corner(mouse), room).unwrap(), side);

        // It follows the mouse to the pixel, apart from the rounding to points.
        let (x, y) = to((left + 100 + 333, top + 120 + 210));
        assert!((x - left - 333).abs() <= 1 && (y - top - 210).abs() <= 1, "{x} {y}");
        // And stops at the edges, also if the mouse goes on.
        let (x, y) = to((right + 500, bottom + 500));
        assert!((0..3).contains(&(right - x - side as i32)), "{x} in {screen:?}");
        assert!((0..3).contains(&(bottom - y - side as i32)), "{y} in {screen:?}");
        assert_eq!(to((left - 5000, top - 5000)), (left, top));
    }
}
