//! What the display needs from Windows. `linux` offers the same names to `main` and to the shared
//! modules.

pub(crate) mod fonts;
pub(crate) mod icons;
pub mod layers;
pub mod monitor;
pub mod overlay;
pub mod receiver;
pub mod screen;
pub mod started;

pub use overlay::{OwnArguments, is_for_the_user, run};
/// Here they come together with the pictures.
pub use receiver::Receiver as Requests;
