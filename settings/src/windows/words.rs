//! What things are called on Windows.

pub const META_KEY: &str = "Win";
pub const RIGHT_META_KEY: &str = "Right Win";
pub const PRINT_KEY: &str = "PrtScn";

/// The question about changes that are not saved, and the answer that leaves them behind.
pub const ASKS: &str = "Do you want to save your changes?";
pub const DISCARD: &str = "Don't save";

/// Where the user finds the window.
pub const PLACE: &str = "in the Start menu";
/// A program that everybody has.
pub const EXAMPLE_COMMAND: &str = "notepad";
/// The style of the dial with the colours of the desktop.
pub const DESKTOP_STYLE: &str = "Windows colours";

/// Below the keys Shift, Ctrl and Alt of a function that has none of them.
pub const HELD_KEY: &str = "Choose a key to use this function for a moment: hold it and turn, \
                            whatever the dial shows.";
/// Behind what a chosen key does.
pub const KEYS_NEED: &str = "";

/// Windows carries out many shortcuts with the Windows key itself, and PrtScn, so the window only
/// sees a part of them. This is said instead of recording that part.
pub const KEPT_SHORTCUT: Option<&str> =
    Some("Windows keeps this shortcut for itself. Write it into the file, as the README shows.");

/// Buttons of the mouse that do not exist here. Two of them would be the fourth and fifth again.
pub const MISSING_BUTTONS: &[&str] = &["BTN_FORWARD", "BTN_BACK", "BTN_TASK"];
/// Behind a radial menu that needs a controller, and on the page for it.
pub const CONTROLLER_NEEDS: &str = ", needs the driver ViGEmBus";
pub const CONTROLLER_NOTE: Option<&str> = Some(
    "A controller needs the driver ViGEmBus, which does not come with odial. The README says more \
     about it.",
);
