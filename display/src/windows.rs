//! What the display needs from Windows. `linux` offers the same names to `main` and to the shared
//! modules.

pub(crate) mod fonts;
mod overlay;
pub mod receiver;

pub use overlay::{OwnArguments, is_for_the_user, run};
/// Here they come together with the pictures.
pub use receiver::Receiver as Requests;
