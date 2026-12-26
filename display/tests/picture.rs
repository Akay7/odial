//! Looks at pixels of the drawn dial. Angles are in degrees clockwise from the top.

use odial::config::{Size, Style};
use odial_display::look::Look;
use odial_display::message::{Slice, View};
use odial_display::picture::{Painter, side_at, strips};
use resvg::tiny_skia::Pixmap;

const SIZE: u32 = 236;

fn classic() -> Look {
    Look::of(Style::Classic, Size::Normal, || None)
}

type Colour = [u8; 4];
const CLEAR: Colour = [0; 4];

/// In the middle of the ring, and inside the centre but beside its text.
const RING: f64 = 0.83;
const CENTRE: f64 = 0.52;

fn at(picture: &Pixmap, angle: f64, radius: f64) -> Colour {
    let middle = f64::from(picture.width()) / 2.0;
    let outer = middle * 220.0 / f64::from(SIZE);
    let (sin, cos) = angle.to_radians().sin_cos();
    let (x, y) = (middle + outer * radius * sin, middle - outer * radius * cos);
    let pixel = picture.pixel(x as u32, y as u32).unwrap();
    [pixel.red(), pixel.green(), pixel.blue(), pixel.alpha()]
}

fn paint(view: &View) -> Pixmap {
    Painter::new().paint(view, &classic(), 2.0)
}

fn menu(slices: &[(Option<&str>, Option<&str>)], selected: Option<usize>) -> View {
    let slice = |(title, icon): &(Option<&str>, Option<&str>)| Slice {
        title: title.map(Into::into),
        icon: icon.map(Into::into),
    };
    View::Menu { slices: slices.iter().map(slice).collect(), selected, keys: Vec::new(), key: None }
}

fn function(title: &str, value: Option<&str>) -> View {
    View::Function {
        title: title.into(),
        value: value.map(Into::into),
        unit: Some("%".into()),
        key: None,
    }
}

const EMPTY: (Option<&str>, Option<&str>) = (None, None);

/// How many pixels differ between two pictures within a fraction of the radius.
fn differences(a: &Pixmap, b: &Pixmap, from: f64, to: f64) -> usize {
    let middle = f64::from(a.width()) / 2.0;
    let outer = middle * 220.0 / f64::from(SIZE);
    let width = a.width() as usize;
    let inside = |index: usize| {
        let (x, y) = ((index % width) as f64 - middle, (index / width) as f64 - middle);
        (from..to).contains(&(x.hypot(y) / outer))
    };
    let pairs = a.pixels().iter().zip(b.pixels()).enumerate();
    pairs.filter(|(index, (a, b))| a != b && inside(*index)).count()
}

#[test]
fn the_picture_fits_the_scale_and_is_clear_around_the_dial() {
    let compact = Look::of(Style::Classic, Size::Compact, || None);
    for (look, scale, side) in [
        (classic(), 1.0, 236),
        (classic(), 1.25, 295),
        (classic(), 1.5, 354),
        (classic(), 2.0, 472),
        (classic(), 3.0, 708),
        (compact, 1.25, 198),
    ] {
        assert_eq!(side_at(look.size, scale), side);
        let picture = Painter::new().paint(&menu(&[EMPTY; 4], None), &look, scale);
        assert_eq!((picture.width(), picture.height()), (side, side), "at {scale}");
        assert_eq!(picture.pixel(0, 0).unwrap().alpha(), 0);
        assert_ne!(at(&picture, 45.0, RING), CLEAR);
    }
    let off = paint(&View::Off);
    assert!(off.pixels().iter().all(|pixel| pixel.alpha() == 0));
}

#[test]
fn the_selected_part_is_at_the_same_angles_at_every_scale() {
    // Beside the lines between the parts, which are soft.
    let angles = [2.0, 45.0, 88.0, 92.0, 135.0, 178.0, 182.0, 225.0, 268.0, 272.0, 315.0, 358.0];
    for scale in [1.0, 1.25, 1.5, 1.75, 2.0] {
        for selected in 0..4 {
            let paint =
                |selected| Painter::new().paint(&menu(&[EMPTY; 4], selected), &classic(), scale);
            let (nothing, picture) = (paint(None), paint(Some(selected)));
            for angle in angles {
                let differs = at(&picture, angle, RING) != at(&nothing, angle, RING);
                let is_inside = (angle / 90.0) as usize == selected;
                assert_eq!(differs, is_inside, "{angle} degrees, part {selected} at {scale}");
            }
        }
    }
}

#[test]
fn the_selected_slice_stands_out() {
    let plain = at(&paint(&menu(&[EMPTY; 4], None)), 45.0, RING);
    for selected in 0..4 {
        let picture = paint(&menu(&[EMPTY; 4], Some(selected)));
        for slice in 0..4 {
            let colour = at(&picture, 45.0 + 90.0 * slice as f64, RING);
            assert_eq!(colour != plain, slice == selected, "{slice} of {selected}");
        }
    }
}

#[test]
fn the_value_fills_the_ring_clockwise_from_the_top() {
    let angles = [5.0, 85.0, 95.0, 175.0, 185.0, 265.0, 275.0, 355.0];
    let empty = at(&paint(&function("", None)), 5.0, RING);
    for (value, filled) in [
        ("0", 0),
        ("25", 2),
        ("50.0", 4),
        ("75", 6),
        ("100", 8),
        ("140", 8),
        ("-5", 0),
        ("muted", 0),
        ("NaN", 0),
        ("inf", 0),
    ] {
        let picture = paint(&function("", Some(value)));
        let seen: Vec<_> = angles.iter().map(|angle| at(&picture, *angle, RING) != empty).collect();
        let expected: Vec<_> = (0..8).map(|index| index < filled).collect();
        assert_eq!(seen, expected, "{value}");
    }
}

#[test]
fn a_pressed_centre_stands_out() {
    let released = paint(&function("", None));
    let pressed = paint(&View::Pressed { title: None });
    assert_ne!(at(&released, 0.0, CENTRE), at(&pressed, 0.0, CENTRE));
}

#[test]
fn texts_are_shown_in_the_centre() {
    let nothing = paint(&function("", None));
    for view in [function("Volume", None), function("", Some("40"))] {
        assert!(differences(&nothing, &paint(&view), 0.0, 0.6) > 100);
    }
    let (first, second) = (paint(&function("", Some("40"))), paint(&function("", Some("41"))));
    assert!(differences(&first, &second, 0.0, 0.6) > 10);
    let selected = |title| paint(&menu(&[(Some(title), None), EMPTY], Some(0)));
    assert!(differences(&selected("AAA"), &selected("BBB"), 0.0, 0.6) > 10);
}

#[test]
fn texts_stay_inside_the_centre_however_long() {
    let long = "A very long title that nobody can read at this size ".repeat(4);
    let (short, long) = (paint(&function("", None)), paint(&function(&long, Some(&long))));
    assert!(differences(&short, &long, 0.0, 0.64) > 100);
    assert_eq!(differences(&short, &long, 0.66, 2.0), 0);
}

#[test]
fn special_characters_are_text() {
    let nothing = paint(&function("", None));
    for title in ["<b>", "a & b", "\"q\" 'q'", "]]>", "\u{0}\u{1b}x", "Громкость"] {
        let picture = paint(&function(title, None));
        assert!(differences(&nothing, &picture, 0.0, 0.6) > 20, "{title:?}");
    }
}

#[test]
fn icons_are_drawn_in_one_colour_or_replaced_by_the_title() {
    let dir = tempfile::tempdir().unwrap();
    let file = |name: &str, text: &str| {
        let path = dir.path().join(name);
        std::fs::write(&path, text).unwrap();
        path.to_str().unwrap().to_owned()
    };
    let square = |colour| {
        format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="16" height="16"><rect width="16" height="16" fill="{colour}"/></svg>"#
        )
    };
    let (red, blue) = (file("red.svg", &square("red")), file("blue.svg", &square("blue")));
    let broken = file("broken.svg", "<svg");
    let no_icon = paint(&menu(&[EMPTY; 4], None));
    let with = |title, icon: &str| paint(&menu(&[(title, Some(icon)), EMPTY, EMPTY, EMPTY], None));
    assert_ne!(at(&with(None, &red), 45.0, RING), at(&no_icon, 45.0, RING));
    assert_eq!(with(None, &red).data(), with(None, &blue).data());
    // With an icon, the title is not in the ring.
    assert_eq!(with(Some("Title"), &red).data(), with(None, &red).data());

    let title = paint(&menu(&[(Some("Title"), None), EMPTY, EMPTY, EMPTY], None));
    assert!(differences(&title, &no_icon, 0.66, 1.0) > 20);
    let other = file("other.svg", &square("red"));
    let image = |target: &str| {
        format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" width="16" height="16"><image xlink:href="{target}" width="16" height="16"/></svg>"#
        )
    };
    let refers_to_file = file("file.svg", &image(&other));
    let empty =
        file("empty.svg", r#"<svg xmlns="http://www.w3.org/2000/svg" width="16" height="16"/>"#);
    let large = file("large.svg", &format!("{}<!--{}-->", square("red"), "x".repeat(70_000)));
    // It would never end to read what these refer to.
    #[cfg(target_os = "linux")]
    let pipes = {
        let pipe = dir.path().join("pipe");
        nix::unistd::mkfifo(&pipe, nix::sys::stat::Mode::S_IRWXU).unwrap();
        let pipe = pipe.to_str().unwrap().to_owned();
        [file("refers.svg", &image(&pipe)), pipe]
    };
    #[cfg(not(target_os = "linux"))]
    let pipes: [String; 0] = [];
    let files = [
        broken.as_str(),
        "/nonexistent.svg",
        "",
        "/dev/null",
        "folder",
        &refers_to_file,
        &empty,
        &large,
    ];
    for unusable in files.into_iter().chain(pipes.iter().map(String::as_str)) {
        assert_eq!(with(Some("Title"), unusable).data(), title.data(), "{unusable}");
    }
}

#[test]
fn the_largest_menu_is_drawn() {
    let slices = vec![(Some("Function"), None); 36];
    let picture = paint(&menu(&slices, Some(35)));
    assert_ne!(at(&picture, 355.0, RING), at(&paint(&menu(&[EMPTY; 36], None)), 355.0, RING));
}

#[test]
fn a_full_ring_has_no_gap() {
    let picture = paint(&function("", Some("100")));
    let colour = at(&picture, 180.0, RING);
    for tenth in -20..=20 {
        assert_eq!(at(&picture, f64::from(tenth) / 10.0, 0.95), colour, "{tenth}");
    }
}

#[test]
fn only_numbers_have_a_unit() {
    let with = |value: &str, unit: Option<&str>| {
        paint(&View::Function {
            title: "Volume".into(),
            value: Some(value.into()),
            unit: unit.map(Into::into),
            key: None,
        })
    };
    for text in ["muted", "inf", "NaN"] {
        assert_eq!(with(text, Some("%")).data(), with(text, None).data());
    }
    assert_ne!(with("40", Some("%")).data(), with("40", None).data());
}

#[test]
fn almost_full_is_not_full() {
    let empty = at(&paint(&function("", None)), 359.0, RING);
    assert_eq!(at(&paint(&function("", Some("99.5"))), 359.0, RING), empty);
}

#[test]
fn nothing_is_drawn_outside_the_dial() {
    let wide = "W漢".repeat(20);
    let picture = paint(&menu(&[(Some(wide.as_str()), None); 4], Some(1)));
    let round = paint(&menu(&[EMPTY; 4], Some(1)));
    assert_eq!(differences(&picture, &round, 1.01, 2.0), 0);
}

#[test]
fn lines_of_a_value_are_kept_apart() {
    let picture = |value: &str| paint(&function("", Some(value)));
    assert_eq!(picture("40\n41").data(), picture("40 41").data());
}

#[test]
fn the_dial_takes_clicks_and_its_corners_do_not() {
    let strips = strips(SIZE);
    let takes = |x: f64, y: f64| {
        strips.iter().any(|strip| {
            let [left, top, width, height] = strip.map(f64::from);
            (left..left + width).contains(&x) && (top..top + height).contains(&y)
        })
    };
    let middle = f64::from(SIZE) / 2.0;
    for degrees in (0..360).step_by(5) {
        let (sin, cos) = f64::from(degrees).to_radians().sin_cos();
        assert!(takes(middle + 106.0 * sin, middle + 106.0 * cos), "{degrees} degrees, inside");
        assert!(!takes(middle + 114.0 * sin, middle + 114.0 * cos), "{degrees} degrees, outside");
    }
    assert!(takes(middle, middle) && !takes(1.0, 1.0));
    assert!(strips.len() <= 64, "{}", strips.len());
}
