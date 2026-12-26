//! Icons are files, usually of Breeze.

use std::fs::{self, File};
use std::io::Read;

/// What the configuration calls an icon is its path.
pub(crate) fn open(icon: &str) -> Option<impl Read> {
    // Reading a device or a pipe could block or never end.
    if !fs::metadata(icon).ok()?.is_file() {
        return None;
    }
    File::open(icon).ok()
}
