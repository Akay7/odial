//! Every script that an installed font can draw must be visible.

use odial::config::{Size, Style};
use odial_display::look::Look;
use odial_display::message::View;
use odial_display::picture::Painter;

fn drawn(painter: &Painter, title: &str) -> usize {
    let view =
        |title: &str| View::Function { title: title.into(), value: None, unit: None, key: None };
    let look = Look::of(Style::Classic, Size::Normal, || None);
    let paint = |title| painter.paint(&view(title), &look, 2.0);
    let (empty, full) = (paint(""), paint(title));
    empty.pixels().iter().zip(full.pixels()).filter(|(one, other)| one != other).count()
}

/// Whether fontconfig knows several fonts with the letter. With only one, it may be one that
/// has no outlines, which is nothing we could improve.
#[cfg(target_os = "linux")]
fn has_fonts(letter: char) -> bool {
    let pattern = format!(":charset={:x}", u32::from(letter));
    let list = std::process::Command::new("fc-list").arg(pattern).output();
    list.is_ok_and(|output| output.stdout.split(|byte| *byte == b'\n').count() > 3)
}

/// Whether any family of fonts that Windows knows has the letter.
#[cfg(target_os = "windows")]
fn has_fonts(letter: char) -> bool {
    use windows::Win32::Graphics::DirectWrite::*;

    // SAFETY: only questions, about objects that live until the end.
    unsafe {
        let factory: IDWriteFactory = DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED).unwrap();
        let mut fonts = None;
        factory.GetSystemFontCollection(&mut fonts, false).unwrap();
        let fonts = fonts.unwrap();
        (0..fonts.GetFontFamilyCount()).any(|index| {
            let family = fonts.GetFontFamily(index).unwrap();
            let font = family.GetFont(0).unwrap();
            font.HasCharacter(letter.into()).unwrap().as_bool()
        })
    }
}

const WORDS: [&str; 13] = [
    "Громкость",
    "音量",
    "볼륨",
    "العربية",
    "עוצמה",
    "ระดับ",
    "हिन्दी",
    "Ձայն",
    "ხმა",
    "আয়তন",
    "∑∫",
    "→",
    "■",
];

/// Not used yet, never a letter, and for private use.
const MISSING: [char; 3] = ['\u{378}', '\u{1ffff}', '\u{10fff0}'];

#[test]
fn titles_in_all_scripts_are_visible() {
    let painter = Painter::new();
    let volume = drawn(&painter, "Volume");
    assert!(volume > 100);
    for word in WORDS {
        if !word.chars().all(has_fonts) {
            eprintln!("skipped: too few fonts for {word}");
            continue;
        }
        assert!(drawn(&painter, word) > 10, "{word} is invisible");
        let both = drawn(&painter, &format!("Volume {word}"));
        assert!(both > 100, "{word} makes the rest of the title disappear");
    }
}

/// One of them must not make the whole title disappear.
#[test]
fn letters_without_a_font_are_left_out() {
    let painter = Painter::new();
    let volume = drawn(&painter, "Volume");
    for letter in MISSING {
        for title in [format!("Volume{letter}"), format!("{letter}Volume")] {
            let both = drawn(&painter, &title);
            assert!(both > volume / 2, "{both} of {volume} for {letter:?}");
        }
    }
}

/// A font shows a box for letters that it does not have, so being visible is not enough. The
/// last ones are in the font for symbols.
#[cfg(target_os = "windows")]
#[test]
fn letters_that_windows_has_are_not_boxes() {
    let look = Look::of(Style::Classic, Size::Normal, || None);
    let painter = Painter::new();
    let picture = |title: String| {
        painter
            .paint(&View::Function { title, value: None, unit: None, key: None }, &look, 2.0)
            .take()
    };
    let box_only = picture(MISSING[0].into());
    for letter in WORDS.concat().chars().chain("⇧⌘⏯♪✓★⟳⬈".chars()).filter(|own| has_fonts(*own))
    {
        assert!(picture(letter.into()) != box_only, "{letter} is a box");
    }
}
