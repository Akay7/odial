//! What things are called on Linux, and in the dialogs of KDE.

pub const META_KEY: &str = "Meta";
pub const RIGHT_META_KEY: &str = "Right Meta";
pub const PRINT_KEY: &str = "Print";

/// The question about changes that are not saved, and the answer that leaves them behind.
pub const ASKS: &str = "Do you want to save your changes or discard them?";
pub const DISCARD: &str = "Discard";

/// Where the user finds the window.
pub const PLACE: &str = "in the program menu";
/// A program that everybody has.
pub const EXAMPLE_COMMAND: &str = "konsole";
/// The style of the dial with the colours of the desktop.
pub const DESKTOP_STYLE: &str = "KDE colours";

/// Below the keys Shift, Ctrl and Alt of a function that has none of them.
pub const HELD_KEY: &str = "Choose a key: hold it and turn to use this function. This needs KDE \
                            Plasma 6.6 or newer.";
/// Behind what a chosen key does, for whoever only sees that.
pub const KEYS_NEED: &str = " This needs KDE Plasma 6.6 or newer.";

/// Nothing keeps shortcuts for itself: the window gets every key while it is active.
pub const KEPT_SHORTCUT: Option<&str> = None;

/// Buttons of the mouse that do not exist here.
pub const MISSING_BUTTONS: &[&str] = &[];
/// Whether odial can add a controller for radial menus.
pub const HAS_CONTROLLER: bool = true;
/// Whether the system has a dial of its own, which an app can have instead of that of odial.
pub const HAS_OWN_DIAL: bool = false;
