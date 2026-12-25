//! What the settings window needs from Windows. `linux` offers the same names to `main`.

pub mod applications;
pub mod link;
pub mod service;
mod window;

pub use window::window_settings;
