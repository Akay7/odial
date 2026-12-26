//! The keys in the centre of the dial, as they are drawn. What they say is tested in
//! `src/picture/keys.rs`.

use std::ops::Range;

use odial::config::{Size, Style};
use odial::scheme::{Scheme, Windows, contrast};
use odial_display::look::Look;
use odial_display::message::{Slice, View};
use odial_display::picture::Painter;
use resvg::tiny_skia::Pixmap;

/// From the middle to the edge of the centre, where the dial is 236 wide.
const CENTRE: f64 = 70.0;

/// All styles in both sizes. The desktop has two, which are the same.
fn looks() -> Vec<(String, Look)> {
    let styles = Style::ALL.into_iter().filter(|style| *style != Style::Windows);
    let look = |style, size| {
        (format!("{style:?} {size:?}"), Look::of(style, size, || Some(Scheme::BREEZE_DARK)))
    };
    styles.flat_map(|style| Size::ALL.map(|size| look(style, size))).collect()
}

/// Without the label of `minimal`, so that only the keys and texts make a difference.
fn without_label(look: &Look) -> Look {
    Look { label: None, ..look.clone() }
}

fn menu(selected: Option<usize>, keys: &[(&str, &str)], key: Option<&str>) -> View {
    let slice = Slice { title: Some("Volume".into()), icon: None };
    let keys = keys.iter().map(|(key, title)| ((*key).into(), (*title).into())).collect();
    View::Menu { slices: vec![slice; 4], selected, keys, key: key.map(Into::into) }
}

fn function(value: Option<&str>, key: Option<&str>) -> View {
    let value = value.map(Into::into);
    View::Function { title: "Volume".into(), value, unit: None, key: key.map(Into::into) }
}

/// The places of the pixels in which two pictures differ, from the middle, where the dial is 236
/// wide.
fn differences(one: &Pixmap, other: &Pixmap) -> Vec<(f64, f64)> {
    let side = one.width() as usize;
    let place = |index: usize| (index as f64 + 0.5) * 236.0 / side as f64 - 118.0;
    let pairs = one.pixels().iter().zip(other.pixels()).enumerate();
    let changed = pairs.filter(|(_, (one, other))| one != other);
    changed.map(|(index, _)| (place(index % side), place(index / side))).collect()
}

/// The parts of a line that these places are in, if there is at least so much between them.
fn parts(places: impl Iterator<Item = f64>, between: f64) -> Vec<Range<f64>> {
    let mut places: Vec<f64> = places.collect();
    places.sort_by(f64::total_cmp);
    let mut parts: Vec<Range<f64>> = Vec::new();
    for place in places {
        match parts.last_mut() {
            Some(part) if place - part.end < between => part.end = place,
            _ => parts.push(place..place),
        }
    }
    parts
}

/// The lines of the list from the top, each with its parts from the left.
fn lines(with: &Pixmap, without: &Pixmap) -> Vec<(Range<f64>, Vec<Range<f64>>)> {
    let places = differences(with, without);
    let rows = parts(places.iter().map(|(_, y)| *y), 1.5);
    let line = |row: Range<f64>| {
        let places = places.iter().filter(|(_, y)| (row.start..=row.end).contains(y));
        // Less than between a key and its title, but more than between letters.
        let columns = parts(places.map(|(x, _)| *x), 4.0);
        (row, columns)
    };
    rows.into_iter().map(line).collect()
}

#[test]
fn keys_stay_inside_the_centre() {
    let (wide, high) = ("W".repeat(40), "漢".repeat(40));
    let lists = [
        vec![("Shift", wide.as_str())],
        vec![("Shift", "Volume"), ("Ctrl", high.as_str())],
        vec![("Shift", &wide), ("Ctrl", ""), ("Alt", &wide)],
    ];
    let mut views: Vec<_> = lists.iter().map(|keys| (menu(None, keys, None), 0)).collect();
    views.push((menu(Some(1), &[], Some("Shift")), 1));
    let value = Some("a value that is too long");
    views.push((function(value, Some("Shift")), 2));
    let without = [menu(None, &[], None), menu(Some(1), &[], None), function(value, None)];
    let painter = Painter::new();
    for (name, look) in looks() {
        let paint = |view: &View| painter.paint(view, &look, 1.5);
        let without = without.each_ref().map(paint);
        for (view, other) in &views {
            let places = differences(&paint(view), &without[*other]);
            assert!(places.len() > 200, "{name}: only {} pixels of {view:?}", places.len());
            let furthest = places.iter().map(|(x, y)| x.hypot(*y)).fold(0.0, f64::max);
            // The label of `minimal` is larger, and there is no line around it.
            let most = if look.label.is_some() { CENTRE + 1.0 } else { CENTRE - 2.5 };
            assert!(furthest < most, "{name}: {furthest:.1} from the middle for {view:?}");
        }
    }
}

#[test]
fn each_key_is_after_its_title() {
    let painter = Painter::new();
    let keys = [("Shift", "Volume"), ("Ctrl", "Vertical scrolling"), ("Alt", "V")];
    for (name, look) in looks() {
        let look = without_label(&look);
        let paint = |keys| painter.paint(&menu(None, keys, None), &look, 2.0);
        let without = paint(&[]);
        for count in 1..=3 {
            let lines = lines(&paint(&keys[..count]), &without);
            let mut lines: Vec<_> = lines.into_iter().map(|(_, columns)| columns).collect();
            if !(count == 3 && look.size < 200) {
                assert_eq!(lines.len(), count + 1, "{name}: no words above {count} keys");
                let words = lines.remove(0);
                let (start, end) = (words[0].start, words[words.len() - 1].end);
                assert!((start + end).abs() < 4.0, "{name}: {start} to {end} in the middle");
            }
            assert_eq!(lines.len(), count, "{name}");
            for line in &lines {
                let (key, title) = (&line[line.len() - 1], &line[0]);
                let first = &lines[0];
                assert!((36.0..41.0).contains(&(key.end - key.start)), "{name}: {key:?}");
                assert!(title.end < key.start, "{name}: {title:?} before {key:?}");
                assert!((key.start - first[first.len() - 1].start).abs() < 0.5, "{name}: {key:?}");
                assert!((title.start - first[0].start).abs() < 1.5, "{name}: {title:?}");
            }
        }
    }
}

#[test]
fn a_key_does_not_move_the_title() {
    let painter = Painter::new();
    for (name, look) in looks() {
        let look = without_label(&look);
        let change = |with: &View, without: &View| {
            let [with, without] = [with, without].map(|view| painter.paint(view, &look, 2.0));
            let rows = parts(differences(&with, &without).into_iter().map(|(_, y)| y), 1.5);
            assert_eq!(rows.len(), 1, "{name}: {rows:?}");
            rows[0].clone()
        };
        let below = change(&menu(Some(1), &[], Some("Alt")), &menu(Some(1), &[], None));
        assert!(below.start > 12.0, "{name}: {below:?} below the title");
        for (value, end) in [(None, 9.0), (Some("40"), 20.0)] {
            let below = change(&function(value, Some("Alt")), &function(value, None));
            assert!(below.start > end, "{name}: {below:?} below the last text");
        }
    }
}

#[test]
fn a_value_is_in_the_middle_of_the_dial() {
    let painter = Painter::new();
    for (name, look) in looks() {
        let look = without_label(&look);
        for key in [None, Some("Shift")] {
            let paint = |value| painter.paint(&function(Some(value), key), &look, 2.0);
            let places = differences(&paint("40"), &paint(""));
            let (x, y): (Vec<f64>, Vec<f64>) =
                places.into_iter().filter(|(x, y)| x.hypot(*y) < 60.0).unzip();
            for places in [x, y] {
                let part = &parts(places.into_iter(), 100.0)[0];
                let off = (part.start + part.end) / 2.0;
                assert!(off.abs() < 1.0, "{name} with {key:?}: {off} from the middle, {part:?}");
            }
        }
    }
}

#[test]
fn keys_and_words_can_be_read() {
    let painter = Painter::new();
    // Unusual ones, too: dark text on a light accent colour, and strong lines.
    let unusual =
        Windows::Mode { foreground: [0; 3], accent_light: [0x16; 3], accent_dark: [0xff; 3] };
    let schemes = [Scheme::BREEZE_DARK, Scheme::BREEZE_LIGHT, Scheme::windows(Some(unusual))];
    let desktops = schemes.map(|scheme| Look::of(Style::DESKTOP, Size::Normal, || Some(scheme)));
    let own = [Style::Classic, Style::Dusk, Style::Minimal, Style::Light];
    let own = own.map(|style| Look::of(style, Size::Normal, || None));
    for look in own.into_iter().chain(desktops) {
        let name = format!("{:?} on {:?}", look.title, look.centre);
        let look = without_label(&look);
        // Large, so that the letters have pixels without a trace of what is behind.
        let paint = |view: &View| painter.paint(view, &look, 4.0);
        let scale = f64::from(look.size) * 4.0 / 236.0;
        let check = |what: &str, picture: &Pixmap, x: Range<f64>, y: Range<f64>| {
            let pixels = |part: Range<f64>| {
                ((118.0 + part.start) * scale) as u32..((118.0 + part.end) * scale) as u32
            };
            for over in [0_u8, 255] {
                let colour = |x, y| {
                    let pixel = picture.pixel(x, y).unwrap();
                    let clear = u32::from(over) * (255 - u32::from(pixel.alpha())) / 255;
                    [pixel.red(), pixel.green(), pixel.blue()]
                        .map(|colour| (u32::from(colour) + clear) as u8)
                };
                let there = pixels(y.clone()).flat_map(|y| pixels(x.clone()).map(move |x| (x, y)));
                let colours: Vec<[u8; 3]> = there.map(|(x, y)| colour(x, y)).collect();
                // The first one is behind the letters. Letters with an edge are read on that.
                let behind = if look.outline.is_some() { [0; 3] } else { colours[0] };
                let best = colours.iter().map(|colour| contrast(*colour, behind));
                let best = best.fold(1.0, f64::max);
                assert!(best >= 4.5, "{name} over {over}: {best:.2} for {what}");
            }
        };
        let picture = paint(&menu(None, &[("HHH", "HHH"); 3], None));
        let lines = lines(&picture, &paint(&menu(None, &[], None)));
        // The lowest one, because the centre of some styles gets lighter there.
        let [(words, _), _, _, (row, columns)] = &lines[..] else { panic!("{name}: {lines:?}") };
        check("words above", &picture, -40.0..40.0, words.start - 1.0..words.end);
        let (title, key) = (&columns[0], &columns[columns.len() - 1]);
        let inside = row.start + 3.0..row.end - 3.0;
        check("a key in the list", &picture, key.start + 4.0..key.end - 4.0, inside.clone());
        check("a title in the list", &picture, title.start - 1.0..title.end, inside);

        let picture = paint(&menu(Some(1), &[], Some("HHH")));
        check("words below", &picture, -40.0..-4.0, 20.0..32.0);
        check("the key of a selection", &picture, 8.0..34.0, 21.0..30.0);
        let picture = paint(&function(None, Some("HHH")));
        check("the key that is held", &picture, -14.0..14.0, 21.0..30.0);
    }
}

/// Wherever a key is on the centre, and not only where the ones of today are.
#[test]
fn keys_are_only_filled_and_words_transparent_as_far_as_the_contrast_allows() {
    // Hardly more than what is needed, even without any of this
    let weak = Scheme { text: [0x76; 3], view: [0xff; 3], ..Scheme::BREEZE_LIGHT };
    let weak = Look::of(Style::DESKTOP, Size::Normal, || Some(weak));
    assert_eq!((weak.key_filling(), weak.words()), (0.0, 1.0));
    for (name, look) in looks() {
        let (filling, words) = (look.key_filling(), look.words());
        let Some(centre) = look.centre else {
            assert!(filling > 0.0 && words == 1.0, "{name}");
            continue;
        };
        for behind in [centre.top, centre.bottom] {
            let title = |strength: f64| {
                let part = |index| f64::from(look.title[index]) * strength;
                let other = |index: usize| f64::from(behind[index]) * (1.0 - strength);
                std::array::from_fn(|index| (part(index) + other(index)).round() as u8)
            };
            let (key, words) =
                (contrast(look.title, title(filling)), contrast(title(words), behind));
            assert!(key >= 4.5 && words >= 4.5, "{name}: {key:.2} and {words:.2}");
        }
    }
    let dark = Look::of(Style::Classic, Size::Normal, || None);
    assert!(dark.key_filling() > 0.1 && dark.words() < 0.8, "there is enough");
}

#[test]
fn minimal_has_its_label_behind_the_keys() {
    let painter = Painter::new();
    for size in Size::ALL {
        let look = Look::of(Style::Minimal, size, || None);
        let places = |with: &View, without: &View| {
            let [with, without] = [with, without].map(|view| painter.paint(view, &look, 2.0));
            differences(&with, &without)
        };
        let list = menu(None, &[("Shift", "Volume"), ("Ctrl", "Undo")], None);
        let keys = {
            let look = without_label(&look);
            let paint = |view: &View| painter.paint(view, &look, 2.0);
            differences(&paint(&list), &paint(&menu(None, &[], None)))
        };
        let label = places(&list, &menu(None, &[], None));
        let edge = |places: &[(f64, f64)]| {
            let inside = |part: fn(&(f64, f64)) -> f64| {
                let (low, high) = (f64::INFINITY, f64::NEG_INFINITY);
                places
                    .iter()
                    .map(part)
                    .fold((low, high), |(low, high), place| (low.min(place), high.max(place)))
            };
            (inside(|(x, _)| *x), inside(|(_, y)| *y))
        };
        let ((left, right), (top, bottom)) = edge(&label);
        let ((first, last), (highest, lowest)) = edge(&keys);
        for space in [first - left, right - last, highest - top, bottom - lowest] {
            assert!((3.0..16.0).contains(&space), "{size:?}: {space} around the keys");
        }
        assert!(label.len() as f64 > keys.len() as f64 * 1.5, "{size:?}: it is filled");
    }
}
