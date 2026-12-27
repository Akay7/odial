//! Keep this the only test here: the memory of a process belongs to all its tests.

#![cfg(target_os = "linux")]

use std::fs;

use odial::config::{Size, Style};
use odial::scheme::Scheme;
use odial_display::look::Look;
use odial_display::message::{Slice, View};
use odial_display::picture::Painter;

/// Memory in kB that belongs to this process alone and is not a file.
fn own_memory() -> u64 {
    let status = fs::read_to_string("/proc/self/status").unwrap();
    let line = status.lines().find(|line| line.starts_with("RssAnon:")).unwrap();
    line.split_whitespace().nth(1).unwrap().parse().unwrap()
}

#[test]
fn drawing_needs_little_memory() {
    if std::process::Command::new("fc-match").output().is_err() {
        eprintln!("skipped: no `fc-match`");
        return;
    }
    let before = own_memory();
    let painter = Painter::new();
    let slice = |title: &str| Slice { title: Some(title.into()), icon: None };
    for style in Style::ALL {
        let look = Look::of(style, Size::Normal, || Some(Scheme::BREEZE_DARK));
        for title in ["Volume", "Громкость", "音量", "العربية"] {
            let slices = vec![slice(title), slice("Zoom"), Slice::default()];
            painter.paint(
                &View::Menu { slices, selected: Some(0), keys: Vec::new(), key: None },
                &look,
                2.0,
            );
        }
    }
    let used = own_memory().saturating_sub(before);
    assert!(used < 7_000, "{used} kB");
}
