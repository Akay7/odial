//! Draws odial's dial on the screen.
//!
//! What it needs from the system is in `linux` and `windows`, which offer the same as `platform`.

pub mod drag;
pub mod fonts;
#[cfg(target_os = "linux")]
pub mod linux;
pub mod look;
pub mod message;
pub mod picture;
pub mod place;
pub mod reload;
pub mod settings;
#[cfg(target_os = "windows")]
pub mod windows;

#[cfg(target_os = "linux")]
pub use linux as platform;
#[cfg(target_os = "windows")]
pub use windows as platform;
