//! What the display needs from Windows. `linux` offers the same names to `main` and to the shared
//! modules.

pub(crate) mod fonts;
mod overlay;

pub use overlay::{OwnArguments, Requests, is_for_the_user, run};
