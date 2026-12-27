//! Asks fontconfig for fonts.

use std::process::Command;

use crate::fonts::Face;

/// The font for the letter that is closest to the desktop's `sans-serif`. `None` also without
/// fontconfig.
pub(crate) fn find(letter: char) -> Option<Face> {
    let pattern = format!("sans-serif:charset={:x}", u32::from(letter));
    let format = "--format=%{index} %{file}\n";
    let output = Command::new("fc-match").args(["--sort", format, &pattern]).output().ok()?;
    let text = String::from_utf8(output.stdout).ok()?;
    let mut faces = text.lines().filter_map(|line| {
        let (index, path) = line.split_once(' ')?;
        // The upper half numbers the variants of a variable font.
        Some(Face { path: path.into(), index: index.parse::<u32>().ok()? & 0xffff })
    });
    faces.find(|face| face.draws(letter))
}
