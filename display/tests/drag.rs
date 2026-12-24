use std::fs;

use odial::config::{Display, Position};
use odial_display::drag::Drag;
use odial_display::place::{Place, room};

const AREA: (i32, i32) = (1440, 856);
const SIZE: u32 = 236;

/// How far the dial can go in the usual area.
fn free() -> (i32, i32) {
    room(AREA, SIZE)
}

#[test]
fn a_press_without_movement_is_a_click() {
    let place = Place { x: 600, y: 300 };
    let mut drag = Drag::new((650.0, 360.0), place);
    assert!(drag.is_click());
    // A hand is never perfectly still.
    assert_eq!(drag.motion((653.0, 358.0), free()), None);
    assert!(drag.is_click());
    assert_eq!(drag.motion((660.0, 360.0), free()), Some(Place { x: 610, y: 300 }));
    assert!(!drag.is_click());
    let back = drag.motion((650.0, 360.0), free());
    assert_eq!(back, Some(place), "once it moves, small ways count, too");
    assert!(!drag.is_click());
}

#[test]
fn the_dial_is_always_exactly_under_the_mouse() {
    let mut drag = Drag::new((650.0, 360.0), Place { x: 600, y: 300 });
    for step in 1..300 {
        let mouse = (650.0 + f64::from(step) * 1.7, 360.0 - f64::from(step) * 0.6);
        if let Some(place) = drag.motion(mouse, free()) {
            let off = (mouse.0 - f64::from(place.x) - 50.0, mouse.1 - f64::from(place.y) - 60.0);
            assert!(off.0.abs() <= 0.5 && off.1.abs() <= 0.5, "{off:?} after {step} steps");
        }
    }
}

#[test]
fn the_dial_stops_at_the_edges_and_comes_back_with_the_mouse() {
    let mut drag = Drag::new((650.0, 360.0), Place { x: 600, y: 300 });
    let size = SIZE as i32;
    assert_eq!(drag.motion((0.0, 0.0), free()), Some(Place { x: 0, y: 0 }));
    let corner = Place { x: AREA.0 - size, y: AREA.1 - size };
    assert_eq!(drag.motion((9999.0, 9999.0), free()), Some(corner));
    assert_eq!(drag.motion((651.0, 361.0), free()), Some(Place { x: 601, y: 301 }));
}

#[test]
fn a_place_outside_is_moved_inside() {
    let size = SIZE as i32;
    let place = Place { x: 100, y: 100 };
    assert_eq!(place.inside(free()), place);
    assert_eq!(Place { x: 5000, y: -3 }.inside(free()), Place { x: AREA.0 - size, y: 0 });
    let far = Place { x: i32::MAX, y: i32::MIN };
    assert_eq!(far.inside(free()), Place { x: AREA.0 - size, y: 0 });
    assert_eq!(place.inside(room((100, 100), SIZE)), Place { x: 0, y: 0 }, "a tiny screen");
}

#[test]
fn it_starts_where_the_configuration_puts_it() {
    let size = SIZE as i32;
    let start = |position| {
        Place::configured(&Display { position, margin: 40, ..Default::default() }, free())
    };
    let (middle_x, middle_y) = ((AREA.0 - size) / 2, (AREA.1 - size) / 2);
    let (right, bottom) = (AREA.0 - size - 40, AREA.1 - size - 40);
    for (position, x, y) in [
        (Position::Center, middle_x, middle_y),
        (Position::Top, middle_x, 40),
        (Position::Bottom, middle_x, bottom),
        (Position::Left, 40, middle_y),
        (Position::Right, right, middle_y),
        (Position::TopLeft, 40, 40),
        (Position::TopRight, right, 40),
        (Position::BottomLeft, 40, bottom),
        (Position::BottomRight, right, bottom),
    ] {
        assert_eq!(start(position), Place { x, y }, "{position:?}");
    }
    let wide = Display { position: Position::Right, margin: 1000, ..Default::default() };
    assert_eq!(Place::configured(&wide, room((800, 600), SIZE)).x, 0);
}

#[test]
fn the_place_is_remembered() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("odial/display-place");
    assert_eq!(Place::load(&path), None);
    let place = Place { x: 12, y: 345 };
    place.save(&path).unwrap();
    assert_eq!(Place::load(&path), Some(place));
    for nonsense in ["", "12", "a b", "1 2 3", "99999999999 1"] {
        fs::write(&path, nonsense).unwrap();
        assert_eq!(Place::load(&path), None, "{nonsense:?}");
    }
}

#[test]
fn a_new_position_is_only_for_a_dial_that_was_not_dragged() {
    let corner = Display { position: Position::BottomRight, ..Default::default() };
    let dragged = Place { x: 7, y: 9 };
    assert_eq!(Place::choose(Some(dragged), &corner, free()), dragged);
    assert_eq!(Place::choose(None, &corner, free()), Place::configured(&corner, free()));
}

#[test]
fn each_size_uses_the_whole_area() {
    let small = room(AREA, 100);
    assert_eq!(small, (AREA.0 - 100, AREA.1 - 100));
    let corner = Display { position: Position::BottomRight, margin: 40, ..Default::default() };
    let place = Place::configured(&corner, small);
    assert_eq!(place, Place { x: AREA.0 - 140, y: AREA.1 - 140 });
    let mut drag = Drag::new((650.0, 360.0), Place { x: 600, y: 300 });
    let edge = drag.motion((9999.0, 9999.0), small).unwrap();
    assert_eq!(edge, Place { x: AREA.0 - 100, y: AREA.1 - 100 });
    // A larger dial that was dragged there as a small one is still completely in the area.
    let large = Place::choose(Some(edge), &corner, free());
    assert_eq!(large, Place { x: AREA.0 - 236, y: AREA.1 - 236 });
}
