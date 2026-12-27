//! For tests that start programs in a folder of their own.

use std::fs;
use std::path::Path;

/// Puts a program there. A link needs no space, but only works on the same drive, and GitHub has
/// the folder for temporary files on another one.
pub fn put(program: &str, there: &Path) {
    if fs::hard_link(program, there).is_err() {
        fs::copy(program, there).unwrap();
    }
}
