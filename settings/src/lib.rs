//! The settings window of odial: the dial menu of each application.
//!
//! What it needs from the system is in `linux` and `windows`, which offer the same as `platform`.

/// What the window is called everywhere. The entries in the program menus and `build.rs` have it too.
pub const NAME: &str = "odial settings";

pub mod applications;
pub mod colours;
pub mod document;
pub mod file;
pub mod keys;
pub mod layouts;
pub mod link;
#[cfg(target_os = "linux")]
pub mod linux;
pub mod presets;
pub mod start_menu;
pub mod window;
#[cfg(target_os = "windows")]
pub mod windows;

#[cfg(target_os = "linux")]
pub use linux as platform;
#[cfg(target_os = "windows")]
pub use windows as platform;
