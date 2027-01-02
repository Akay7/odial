//! odial: a DialPad driver for ASUS laptops.
//!
//! What it needs from the system is in `linux` and `windows`, which offer the same as `platform`.

pub mod config;
pub mod contacts;
pub mod daemon;
pub mod dial;
pub mod display;
pub mod files;
pub mod light;
#[cfg(target_os = "linux")]
pub mod linux;
pub mod log;
pub mod modifiers;
pub mod opener;
pub mod output;
pub mod preview;
pub mod restart;
pub mod scheme;
pub mod setup;
mod skip;
pub mod touch;
pub mod wheel;
#[cfg(target_os = "windows")]
pub mod windows;

#[cfg(target_os = "linux")]
pub use linux as platform;
#[cfg(target_os = "windows")]
pub use windows as platform;
