//! What odial needs from Windows. `linux` offers the same names to `main` and to the shared
//! modules. The others are only for these, except `value`, which is for `main`.

pub mod asus;
pub mod autostart;
pub mod brightness;
pub mod com;
pub mod commands;
pub mod desktop;
pub mod devices;
pub mod ending;
pub mod events;
pub mod files;
pub mod gamepad;
pub mod keys;
pub mod link;
pub mod log;
pub mod messages;
pub mod modifiers;
pub mod output;
pub mod pipe;
pub mod pointer;
pub mod presence;
pub mod privilege;
pub mod queue;
pub mod radial;
pub mod reports;
pub mod requests;
pub mod scheme;
pub mod session;
pub mod settings;
pub mod started;
pub mod supervisor;
pub mod touchpad;
pub mod value;
pub mod wheel;
pub mod window;
