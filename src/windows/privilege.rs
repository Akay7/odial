//! On Linux, the installed program has rights that it has to give up. On Windows it has none:
//! every program of a user may read the touchpad.

use std::io;

/// Calls `open`. The answer is always that there was no special right.
pub fn with_granted_group<T>(open: impl FnOnce() -> T) -> io::Result<(T, bool)> {
    Ok((open(), false))
}
