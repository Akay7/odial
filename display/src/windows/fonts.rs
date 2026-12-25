//! Asks Windows for fonts.
// STAND-IN: `show-dial-on-windows` replaces it. No font is found, so the shared part looks at all
// that are installed.

use crate::fonts::Face;

/// The font for the letter that is closest to the one of the desktop.
pub(crate) fn find(_letter: char) -> Option<Face> {
    None
}
