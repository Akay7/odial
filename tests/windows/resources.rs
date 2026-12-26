//! What Windows shows about a program: its name, its version and its icon.

use std::fs;
use std::path::Path;

/// Checks a program of odial that was built just now. `root` is the folder of the workspace.
pub fn check(program: &str, name: &str, root: &str) {
    let content = fs::read(program).unwrap();
    for (entry, expected) in [
        // The Task Manager and the startup apps show it as the name.
        ("FileDescription", name),
        ("ProductName", "odial"),
        ("CompanyName", "odial"),
        ("FileVersion", env!("CARGO_PKG_VERSION")),
        ("ProductVersion", env!("CARGO_PKG_VERSION")),
    ] {
        assert_eq!(text(&content, entry).as_deref(), Some(expected), "{entry}");
    }
    let icon = fs::read(Path::new(root).join("dist/odial.ico")).unwrap();
    let pictures = pictures(&icon);
    assert!(pictures.len() > 1);
    for (size, picture) in pictures {
        let is_there = content.windows(picture.len()).any(|part| part == picture);
        assert!(is_there, "no icon with {size} pixels");
    }
}

/// The value of an entry in the version information, which has both as UTF-16.
fn text(content: &[u8], entry: &str) -> Option<String> {
    let key: Vec<u8> = format!("{entry}\0").encode_utf16().flat_map(u16::to_le_bytes).collect();
    let start = content.windows(key.len()).position(|part| part == key)? + key.len();
    let units = content[start..].chunks_exact(2).map(|unit| u16::from_le_bytes([unit[0], unit[1]]));
    // Zeros fill the space up to the value, and one ends it.
    let value: Vec<_> = units.skip_while(|unit| *unit == 0).take_while(|unit| *unit != 0).collect();
    Some(String::from_utf16_lossy(&value))
}

/// The pictures in an icon file with their sizes.
fn pictures(icon: &[u8]) -> Vec<(u32, &[u8])> {
    let number = |at: usize, length: usize| {
        icon[at..at + length].iter().rev().fold(0, |sum, byte| sum << 8 | *byte as usize)
    };
    let entries = (0..number(4, 2)).map(|index| 6 + 16 * index);
    let picture = |entry: usize| {
        let (length, start) = (number(entry + 8, 4), number(entry + 12, 4));
        // 0 stands for 256.
        ((icon[entry] as u32 + 255) % 256 + 1, &icon[start..start + length])
    };
    entries.map(picture).collect()
}
