//! Every script that an installed font can draw must be visible.

use std::process::Command;

use odial::config::{Size, Style};
use odial_display::look::Look;
use odial_display::message::View;
use odial_display::picture::Painter;

fn drawn(painter: &Painter, title: &str) -> usize {
    let view = |title: &str| View::Function { title: title.into(), value: None, unit: None };
    let look = Look::of(Style::Classic, Size::Normal, || None);
    let paint = |title| painter.paint(&view(title), &look, 2);
    let (empty, full) = (paint(""), paint(title));
    empty.pixels().iter().zip(full.pixels()).filter(|(one, other)| one != other).count()
}

/// Whether fontconfig knows several fonts with the letter. With only one, it may be one that
/// has no outlines, which is nothing we could improve.
fn has_fonts(letter: char) -> bool {
    let pattern = format!(":charset={:x}", u32::from(letter));
    let list = Command::new("fc-list").arg(pattern).output();
    list.is_ok_and(|output| output.stdout.split(|byte| *byte == b'\n').count() > 3)
}

#[test]
fn titles_in_all_scripts_are_visible() {
    let painter = Painter::new();
    let volume = drawn(&painter, "Volume");
    assert!(volume > 100);
    for word in [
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
    ] {
        if !word.chars().all(has_fonts) {
            eprintln!("skipped: too few fonts for {word}");
            continue;
        }
        assert!(drawn(&painter, word) > 10, "{word} is invisible");
        let both = drawn(&painter, &format!("Volume {word}"));
        assert!(both > 100, "{word} makes the rest of the title disappear");
    }
}
