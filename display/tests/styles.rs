//! What is true for every style, and what makes each of them. Angles are in degrees clockwise
//! from the top.

use std::fs;

use odial::config::{Size, Style};
use odial::scheme::{Scheme, Windows};
use odial_display::look::Look;
use odial_display::message::{Slice, View};
use odial_display::picture::{Painter, strips};
use resvg::tiny_skia::Pixmap;

/// These two have no fixed colours.
fn is_of_the_desktop(style: Style) -> bool {
    matches!(style, Style::Kde | Style::Windows)
}

fn look(style: Style) -> Look {
    Look::of(style, Size::Normal, || Some(Scheme::BREEZE_DARK))
}

fn paint(style: Style, view: &View) -> Pixmap {
    Painter::new().paint(view, &look(style), 2.0)
}

/// Four parts, of which the first ones have these titles.
fn menu(titles: &[&str], selected: Option<usize>) -> View {
    let titles = titles.iter().map(|title| Some((*title).into()));
    let titles = titles.chain(std::iter::repeat(None)).take(4);
    let slices = titles.map(|title| Slice { title, icon: None }).collect();
    View::Menu { slices, selected, keys: Vec::new(), key: None }
}

fn function(title: &str, value: Option<&str>) -> View {
    View::Function { title: title.into(), value: value.map(Into::into), unit: None, key: None }
}

/// The angle and the part of the radius of a pixel.
fn place(picture: &Pixmap, index: usize) -> (f64, f64) {
    let side = picture.width() as usize;
    let middle = side as f64 / 2.0;
    let (x, y) = ((index % side) as f64 + 0.5 - middle, (index / side) as f64 + 0.5 - middle);
    (x.atan2(-y).to_degrees().rem_euclid(360.0), x.hypot(y) / (middle * 220.0 / 236.0))
}

/// The pixels in which two pictures differ.
fn different(one: &Pixmap, other: &Pixmap) -> Vec<usize> {
    let pairs = one.pixels().iter().zip(other.pixels()).enumerate();
    pairs.filter(|(_, (one, other))| one != other).map(|(index, _)| index).collect()
}

/// The angles at which two pictures differ, between two parts of the radius.
fn differences(one: &Pixmap, other: &Pixmap, from: f64, to: f64) -> Vec<f64> {
    let places = different(one, other).into_iter().map(|index| place(one, index));
    places.filter(|(_, radius)| (from..to).contains(radius)).map(|(angle, _)| angle).collect()
}

fn at(picture: &Pixmap, angle: f64, radius: f64) -> [u8; 4] {
    let middle = f64::from(picture.width()) / 2.0;
    let (sin, cos) = angle.to_radians().sin_cos();
    let length = middle * 220.0 / 236.0 * radius;
    let pixel = picture.pixel((middle + length * sin) as u32, (middle - length * cos) as u32);
    let pixel = pixel.unwrap();
    [pixel.red(), pixel.green(), pixel.blue(), pixel.alpha()]
}

/// As the eye sees it, from 0 to 1.
fn brightness([red, green, blue]: [u8; 3]) -> f64 {
    let linear = |colour: u8| {
        let colour = f64::from(colour) / 255.0;
        if colour <= 0.04045 { colour / 12.92 } else { ((colour + 0.055) / 1.055).powf(2.4) }
    };
    0.2126 * linear(red) + 0.7152 * linear(green) + 0.0722 * linear(blue)
}

fn contrast(one: f64, other: f64) -> f64 {
    (one.max(other) + 0.05) / (one.min(other) + 0.05)
}

#[test]
fn the_selected_part_can_be_told_apart() {
    for style in Style::ALL {
        let nothing = paint(style, &menu(&[], None));
        for part in 0..4 {
            let selected = paint(style, &menu(&[], Some(part)));
            let angles = differences(&nothing, &selected, 0.66, 1.2);
            let inside = angles.iter().filter(|angle| (**angle / 90.0) as usize == part).count();
            assert!(inside > 500, "{style:?}: {inside} pixels of {part}");
            let start = 90.0 * part as f64;
            // The edge belongs to both.
            let is_near = |angle: f64| (angle - start - 45.0 + 540.0).rem_euclid(360.0) - 180.0;
            assert!(angles.iter().all(|angle| is_near(*angle).abs() < 47.0), "{style:?} {part}");
        }
    }
}

#[test]
fn a_single_part_is_the_whole_ring() {
    for style in Style::ALL {
        let menu = |selected| View::Menu {
            slices: vec![Slice::default()],
            selected,
            keys: Vec::new(),
            key: None,
        };
        let (nothing, selected) = (paint(style, &menu(None)), paint(style, &menu(Some(0))));
        let angles = differences(&nothing, &selected, 0.66, 1.2);
        for quarter in 0..4 {
            let inside = angles.iter().filter(|angle| (**angle / 90.0) as usize == quarter);
            assert!(inside.count() > 500, "{style:?}: quarter {quarter}");
        }
        let side = at(&selected, 90.0, 0.83);
        assert_eq!(at(&selected, 180.0, 0.83), side, "{style:?}: a line where no part ends");
    }
}

#[test]
fn the_functions_are_at_the_same_angles() {
    let dir = tempfile::tempdir().unwrap();
    let icon = dir.path().join("icon.svg");
    let square = r#"<svg xmlns="http://www.w3.org/2000/svg" width="8" height="8"><rect width="8" height="8"/></svg>"#;
    fs::write(&icon, square).unwrap();
    for style in Style::ALL {
        for part in 0..8 {
            let slices = |has_icon: bool| {
                let icon =
                    |index| (has_icon && index == part).then(|| icon.to_str().unwrap().into());
                (0..8)
                    .map(|index| Slice { title: Some(String::new()), icon: icon(index) })
                    .collect()
            };
            let without = paint(
                style,
                &View::Menu { slices: slices(false), selected: None, keys: Vec::new(), key: None },
            );
            let with = paint(
                style,
                &View::Menu { slices: slices(true), selected: None, keys: Vec::new(), key: None },
            );
            let angles = differences(&without, &with, 0.0, 1.0);
            assert!(!angles.is_empty(), "{style:?}");
            let middle = angles.iter().sum::<f64>() / angles.len() as f64;
            assert!((middle - 22.5 - 45.0 * part as f64).abs() < 1.5, "{style:?}: {middle}");
        }
    }
}

#[test]
fn the_views_can_be_told_apart() {
    for style in Style::ALL {
        let open = paint(style, &function("", None));
        let quarter = differences(&open, &paint(style, &function("", Some("25"))), 0.66, 1.2);
        let filled = quarter.iter().filter(|angle| (2.0..88.0).contains(*angle)).count();
        assert!(filled > 500, "{style:?}: {filled} pixels");
        assert!(quarter.iter().all(|angle| *angle < 92.0 || *angle > 358.0), "{style:?}");
        let pressed = paint(style, &View::Pressed { title: None });
        assert!(differences(&open, &pressed, 0.0, 0.7).len() > 500, "{style:?}");
        let title = paint(style, &function("Volume", None));
        assert!(differences(&open, &title, 0.0, 0.6).len() > 100, "{style:?}");
        let value = differences(&title, &paint(style, &function("Volume", Some("40"))), 0.0, 0.6);
        assert!(value.len() > 100, "{style:?}");
    }
}

/// How well a text can be read on what was there without it, or on its own edge.
fn text_contrast(with: &Pixmap, without: &Pixmap, in_ring: bool, over: u8, has_edge: bool) -> f64 {
    let shade = |picture: &Pixmap, index: usize| {
        let pixel = picture.pixels()[index];
        let clear = u32::from(over) * (255 - u32::from(pixel.alpha())) / 255;
        let mix = |colour: u8| (u32::from(colour) + clear) as u8;
        brightness([mix(pixel.red()), mix(pixel.green()), mix(pixel.blue())])
    };
    let range = |picture: &Pixmap| {
        let indexes = different(with, without).into_iter();
        let indexes = indexes.filter(|index| (place(with, *index).1 > 0.63) == in_ring);
        let shades = indexes.map(|index| shade(picture, index));
        shades.fold((1.0, 0.0), |(low, high): (f64, f64), shade| (low.min(shade), high.max(shade)))
    };
    let (text, behind) = (range(with), range(without));
    if has_edge {
        return contrast(text.0, text.1);
    }
    // The letters are lighter or darker than all that is behind them.
    contrast(text.1, behind.1).max(contrast(text.0, behind.0))
}

/// Title, value, pressed centre and selected part.
fn check_texts(painter: &Painter, look: &Look, name: &str) {
    // Large, so that the letters have pixels without a trace of what is behind.
    let paint = |view: &View| painter.paint(view, look, 5.0);
    let pressed = |title: &str| View::Pressed { title: Some(title.into()) };
    for (what, with, without, in_ring) in [
        ("title", function("HHH", None), function("", None), false),
        ("value", function("", Some("HHH")), function("", Some("")), false),
        ("pressed", pressed("HHH"), pressed(""), false),
        ("selected", menu(&["HHH"], Some(0)), menu(&[""], Some(0)), true),
    ] {
        let (with, without) = (paint(&with), paint(&without));
        for over in [0, 255] {
            let contrast = text_contrast(&with, &without, in_ring, over, look.outline.is_some());
            assert!(contrast >= 4.5, "{name} over {over}: {contrast:.2} for {what}");
        }
    }
}

#[test]
fn text_is_readable_in_every_style_with_fixed_colours() {
    let painter = Painter::new();
    for style in Style::ALL.into_iter().filter(|style| !is_of_the_desktop(*style)) {
        check_texts(&painter, &look(style), &format!("{style:?}"));
    }
}

#[test]
fn dusk_has_shades_and_depth() {
    let picture = paint(Style::Dusk, &menu(&["", "", ""], None));
    let shade = |angle, radius| {
        let [red, green, blue, _] = at(&picture, angle, radius);
        brightness([red, green, blue])
    };
    let (top, bottom, empty) = (shade(45.0, 0.9), shade(135.0, 0.9), shade(315.0, 0.9));
    assert!(top > bottom && bottom > empty, "{top} {bottom} {empty}");
    assert!(shade(135.0, 0.69) < shade(135.0, 0.9), "a shadow on the ring");
    assert_ne!(at(&picture, 0.0, 0.5), at(&picture, 180.0, 0.5), "a gradient");
}

#[test]
fn a_mark_in_dusk_points_to_the_selected_part() {
    let nothing = paint(Style::Dusk, &menu(&[], None));
    let angles = differences(&nothing, &paint(Style::Dusk, &menu(&[], Some(1))), 0.5, 0.62);
    assert!(angles.len() > 50, "{}", angles.len());
    assert!(angles.iter().all(|angle| (angle - 135.0).abs() < 25.0));
    let middle = angles.iter().sum::<f64>() / angles.len() as f64;
    assert!((middle - 135.0).abs() < 1.0, "{middle}");
}

#[test]
fn the_kde_style_has_the_colours_of_the_scheme() {
    let scheme = Scheme { selection: [128, 0, 128], ..Scheme::BREEZE_DARK };
    let own = Look::of(Style::Kde, Size::Normal, || Some(scheme));
    let picture = Painter::new().paint(&menu(&[], Some(0)), &own, 2.0);
    let is = |angle, radius, [red, green, blue]: [u8; 3]| {
        assert_eq!(at(&picture, angle, radius), [red, green, blue, 255], "at {angle}");
    };
    is(45.0, 0.83, scheme.selection);
    is(135.0, 0.83, scheme.window);
    is(135.0, 0.4, scheme.view);
    assert_ne!(own, look(Style::Kde));
    let light = Look::of(Style::Kde, Size::Normal, || Some(Scheme::BREEZE_LIGHT));
    assert_eq!(Look::of(Style::Kde, Size::Normal, || None), light, "if the scheme cannot be read");
}

#[test]
fn kde_and_windows_are_two_names_for_the_colours_of_the_desktop() {
    for size in Size::ALL {
        for scheme in [Some(Scheme::BREEZE_DARK), Some(Scheme::windows(None)), None] {
            let of = |style| Look::of(style, size, || scheme);
            assert_eq!(of(Style::Kde), of(Style::Windows));
        }
    }
}

#[test]
fn lines_are_as_strong_as_the_scheme_says() {
    let lines = |scheme: Scheme| {
        let look = Look::of(Style::DESKTOP, Size::Normal, || Some(scheme));
        [look.part_line, look.rim, look.pressed_rim].map(|line| {
            let line = line.unwrap();
            assert_eq!((line.colour, line.width), (scheme.text, 1.0));
            line.opacity
        })
    };
    assert_eq!(lines(Scheme::BREEZE_LIGHT), [0.25; 3]);
    assert_eq!(lines(Scheme::BREEZE_DARK), [0.25; 3], "as before there was Windows");
    assert_eq!(lines(Scheme { line: 1.0, ..Scheme::BREEZE_DARK }), [1.0; 3]);
    let windows = Scheme::windows(None);
    assert_eq!(lines(windows), [windows.line; 3]);
}

/// `tests/windows_colours.rs` of odial has many more accent colours, but no pictures.
#[test]
fn text_is_readable_with_the_colours_of_windows() {
    let (light, dark) = ([0xff, 0xf9, 0xb0], [0x16, 0x16, 0x16]);
    let painter = Painter::new();
    // The unusual ones: a dark colour in the dark mode, and a light one in the light mode.
    for (foreground, accent_light, accent_dark) in [([255; 3], dark, light), ([0; 3], dark, light)]
    {
        let mode = Windows::Mode { foreground, accent_light, accent_dark };
        let look = Look::of(Style::Windows, Size::Normal, || Some(Scheme::windows(Some(mode))));
        check_texts(&painter, &look, &format!("{mode:02x?}"));
    }
}

#[test]
fn only_the_colours_of_the_desktop_need_a_scheme() {
    for style in Style::ALL.into_iter().filter(|style| !is_of_the_desktop(*style)) {
        Look::of(style, Size::Normal, || panic!("{style:?} has its own colours"));
    }
}

#[test]
fn every_style_can_be_compact() {
    for style in Style::ALL {
        let normal = look(style);
        let compact = Look::of(style, Size::Compact, || Some(Scheme::BREEZE_DARK));
        assert_eq!(normal.size, 236);
        assert!(compact.size.abs_diff(236 * 2 / 3) <= 1, "{style:?}: {}", compact.size);
        let paint = |look: &Look, selected| Painter::new().paint(&menu(&[], selected), look, 2.0);
        let (nothing, selected) = (paint(&compact, None), paint(&compact, Some(1)));
        assert_eq!((nothing.width(), nothing.height()), (2 * compact.size, 2 * compact.size));
        let angles = differences(&nothing, &selected, 0.66, 1.2);
        assert!(angles.len() > 200, "{style:?}: {}", angles.len());
        assert!(angles.iter().all(|angle| (88.0..182.0).contains(angle)), "{style:?}");
        let same = Look { size: normal.size, text_scale: normal.text_scale, ..compact };
        assert_eq!(same, normal, "{style:?} has the same colours and parts");
    }
}

#[test]
fn clicks_reach_only_the_circle() {
    for size in Size::ALL {
        let size = Look::of(Style::Classic, size, || None).size;
        let middle = f64::from(size) / 2.0;
        let radius = middle * 220.0 / 236.0;
        let mut area = 0;
        for [left, top, width, height] in strips(size) {
            area += width * height;
            for (x, y) in [(left, top), (left + width, top + height)] {
                let distance = (f64::from(x) - middle).hypot(f64::from(y) - middle);
                assert!(distance < radius + 4.0, "{size}: {x} {y}");
            }
        }
        let circle = std::f64::consts::PI * radius * radius;
        assert!((f64::from(area) / circle - 1.0).abs() < 0.02, "{size}: {area}");
    }
}

#[test]
fn minimal_has_nothing_between_the_ring_and_the_title() {
    let empty = paint(Style::Minimal, &menu(&[], None));
    let clear = |angle, radius| at(&empty, angle, radius) == [0; 4];
    for angle in (0..360).step_by(15) {
        assert!([0.0, 0.3, 0.6, 0.8].iter().all(|radius| clear(f64::from(angle), *radius)));
    }
    assert!(!clear(45.0, 0.98) || !clear(45.0, 0.95), "the ring");
}

#[test]
fn minimal_has_a_label_as_wide_as_the_name() {
    let width = |view: &View| {
        let picture = paint(Style::Minimal, view);
        let is_label = |radius: &i32| at(&picture, 90.0, f64::from(*radius) / 100.0)[3] > 100;
        // Up to the edge of the centre.
        (0..60).filter(is_label).count()
    };
    let name = |name: &str| width(&function(name, None));
    assert_eq!(name(""), 0);
    assert!((5..30).contains(&name("I")), "{}", name("I"));
    assert!(name("Volume") > name("I") + 10);
    assert!(name("Volume") < 50, "the window is visible beside it");
    let selected = width(&menu(&["Volume"], Some(0)));
    assert_eq!(selected, name("Volume"));
    let label = at(&paint(Style::Minimal, &function("", Some("40"))), 0.0, 0.17);
    assert!((130..180).contains(&label[3]), "half transparent above the value: {label:?}");
}
