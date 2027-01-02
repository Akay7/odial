//! Keys as the window reports them, as the configuration names them, and as people read them.

use iced::keyboard::key::{Code, Physical};
use odial::config::{Key, Wheel};

use crate::platform::{keys as platform, words};

/// `None` if the key is unknown.
pub fn name(key: Physical) -> Option<String> {
    let key = match key {
        Physical::Code(code) => kernel_key(code)?,
        Physical::Unidentified(code) => platform::from_native(code)?,
    };
    Some(key.name()).filter(|name| name.starts_with("KEY_")).map(Into::into)
}

fn kernel_key(code: Code) -> Option<Key> {
    // Most have the same name apart from the style.
    let text = format!("{code:?}");
    let name = match code {
        Code::Backquote => "GRAVE",
        Code::BracketLeft => "LEFTBRACE",
        Code::BracketRight => "RIGHTBRACE",
        Code::Period => "DOT",
        Code::Quote => "APOSTROPHE",
        Code::IntlBackslash => "102ND",
        Code::IntlRo => "RO",
        Code::IntlYen => "YEN",
        Code::ContextMenu => "COMPOSE",
        Code::Escape => "ESC",
        Code::PrintScreen => "SYSRQ",
        Code::Convert => "HENKAN",
        Code::NonConvert => "MUHENKAN",
        Code::KanaMode => "KATAKANAHIRAGANA",
        Code::Lang1 => "HANGEUL",
        Code::Lang2 => "HANJA",
        Code::NumpadAdd => "KPPLUS",
        Code::NumpadSubtract => "KPMINUS",
        Code::NumpadMultiply | Code::NumpadStar => "KPASTERISK",
        Code::NumpadDivide => "KPSLASH",
        Code::NumpadDecimal => "KPDOT",
        Code::NumpadComma => "KPCOMMA",
        Code::NumpadEnter => "KPENTER",
        Code::NumpadEqual => "KPEQUAL",
        Code::NumpadParenLeft => "KPLEFTPAREN",
        Code::NumpadParenRight => "KPRIGHTPAREN",
        Code::AudioVolumeDown => "VOLUMEDOWN",
        Code::AudioVolumeUp => "VOLUMEUP",
        Code::AudioVolumeMute => "MUTE",
        Code::MediaPlayPause => "PLAYPAUSE",
        Code::MediaStop => "STOPCD",
        Code::MediaTrackNext => "NEXTSONG",
        Code::MediaTrackPrevious => "PREVIOUSSONG",
        Code::MediaSelect => "MEDIA",
        Code::LaunchMail => "MAIL",
        Code::LaunchApp1 => "COMPUTER",
        Code::LaunchApp2 => "CALC",
        Code::BrowserBack => "BACK",
        Code::BrowserForward => "FORWARD",
        Code::BrowserRefresh => "REFRESH",
        Code::BrowserHome => "HOMEPAGE",
        Code::BrowserSearch => "SEARCH",
        Code::BrowserFavorites => "BOOKMARKS",
        Code::BrowserStop => "STOP",
        Code::Eject => "EJECTCD",
        _ => {
            let simple = ["Key", "Digit", "Arrow"].iter().find_map(|kind| text.strip_prefix(kind));
            let name = match simple {
                Some(name) => name.to_owned(),
                // `Numpad7` is `KP7`, and `ControlLeft` is `LEFTCTRL`.
                None => match text.strip_suffix("Left").map(|key| ("LEFT", key)) {
                    Some(side) => modifier(side),
                    None => match text.strip_suffix("Right").map(|key| ("RIGHT", key)) {
                        Some(side) => modifier(side),
                        None => text.replace("Numpad", "KP"),
                    },
                },
            };
            return format!("KEY_{}", name.to_uppercase()).parse().ok();
        }
    };
    format!("KEY_{name}").parse().ok()
}

fn modifier((side, key): (&str, &str)) -> String {
    let key = match key {
        "Control" => "CTRL",
        "Super" => "META",
        other => other,
    };
    format!("{side}{key}")
}

/// The buttons of a mouse, and those of an Xbox controller as they are called there. The ones for X
/// and Y are the other way round than their names in the kernel say, as its driver has them.
pub const BUTTONS: [(&str, &str); 25] = [
    ("BTN_MIDDLE", "Middle mouse button"),
    ("BTN_RIGHT", "Right mouse button"),
    ("BTN_LEFT", "Left mouse button"),
    ("BTN_SIDE", "Mouse button 4"),
    ("BTN_EXTRA", "Mouse button 5"),
    ("BTN_FORWARD", "Mouse button 6"),
    ("BTN_BACK", "Mouse button 7"),
    ("BTN_TASK", "Mouse button 8"),
    ("BTN_TL", "LB (Xbox controller)"),
    ("BTN_TR", "RB (Xbox controller)"),
    ("BTN_TL2", "LT (Xbox controller)"),
    ("BTN_TR2", "RT (Xbox controller)"),
    ("BTN_SOUTH", "A (Xbox controller)"),
    ("BTN_EAST", "B (Xbox controller)"),
    ("BTN_NORTH", "X (Xbox controller)"),
    ("BTN_WEST", "Y (Xbox controller)"),
    ("BTN_DPAD_UP", "D-pad up (Xbox controller)"),
    ("BTN_DPAD_DOWN", "D-pad down (Xbox controller)"),
    ("BTN_DPAD_LEFT", "D-pad left (Xbox controller)"),
    ("BTN_DPAD_RIGHT", "D-pad right (Xbox controller)"),
    ("BTN_THUMBL", "Left stick pressed (Xbox controller)"),
    ("BTN_THUMBR", "Right stick pressed (Xbox controller)"),
    ("BTN_SELECT", "View (Xbox controller)"),
    ("BTN_START", "Menu (Xbox controller)"),
    ("BTN_MODE", "Xbox button (Xbox controller)"),
];

/// The buttons that a list shows for a radial menu: what is chosen now, also a key, and all that
/// there are on this system.
pub fn buttons_for(chosen: Option<&str>) -> Vec<&str> {
    let is_there = |name: &&str| {
        !words::MISSING_BUTTONS.contains(name) && (words::HAS_CONTROLLER || !is_of_controller(name))
    };
    let listed: Vec<_> = BUTTONS.iter().map(|(name, _)| *name).filter(is_there).collect();
    let other = chosen.filter(|chosen| !listed.contains(chosen));
    other.into_iter().chain(listed).collect()
}

/// Whether this is a button of a controller.
pub fn is_of_controller(name: &str) -> bool {
    name.parse().is_ok_and(|button| Wheel::GAMEPAD.contains(&button))
}

/// Of a key or a button.
pub fn button_label(name: &str) -> String {
    let button = BUTTONS.iter().find(|(button, _)| *button == name);
    button.map_or_else(|| key_label(name), |(_, label)| (*label).to_owned())
}

/// Such as "Ctrl + Shift + Z".
pub fn label(names: &[String]) -> String {
    names.iter().map(|name| key_label(name)).collect::<Vec<_>>().join(" + ")
}

fn key_label(name: &str) -> String {
    let name = name.strip_prefix("KEY_").unwrap_or(name);
    let known = match name {
        "LEFTCTRL" => "Ctrl",
        "RIGHTCTRL" => "Right Ctrl",
        "LEFTSHIFT" => "Shift",
        "RIGHTSHIFT" => "Right Shift",
        "LEFTALT" => "Alt",
        "RIGHTALT" => "Right Alt",
        "LEFTMETA" => words::META_KEY,
        "RIGHTMETA" => words::RIGHT_META_KEY,
        "PAGEUP" => "Page Up",
        "PAGEDOWN" => "Page Down",
        "VOLUMEUP" => "Volume up",
        "VOLUMEDOWN" => "Volume down",
        "BRIGHTNESSUP" => "Brightness up",
        "BRIGHTNESSDOWN" => "Brightness down",
        "PLAYPAUSE" => "Play/pause",
        "NEXTSONG" => "Next track",
        "PREVIOUSSONG" => "Previous track",
        "CAPSLOCK" => "Caps Lock",
        "SYSRQ" => words::PRINT_KEY,
        "COMPOSE" => "Menu",
        "EQUAL" => "=",
        "MINUS" => "-",
        "COMMA" => ",",
        "DOT" => ".",
        "SLASH" => "/",
        "BACKSLASH" => "\\",
        "SEMICOLON" => ";",
        "APOSTROPHE" => "'",
        "GRAVE" => "`",
        "LEFTBRACE" => "[",
        "RIGHTBRACE" => "]",
        "KPPLUS" => "Num +",
        "KPMINUS" => "Num -",
        "KPASTERISK" => "Num *",
        "KPSLASH" => "Num /",
        _ => {
            if let Some(key) = name.strip_prefix("KP") {
                return format!("Num {}", key_label(key));
            }
            let mut letters = name.chars();
            let first = letters.next().map(String::from).unwrap_or_default();
            return first + &letters.as_str().to_lowercase();
        }
    };
    known.to_owned()
}

const META_KEYS: [&str; 2] = ["KEY_LEFTMETA", "KEY_RIGHTMETA"];
const OTHER_MODIFIERS: [&str; 6] = [
    "KEY_LEFTCTRL",
    "KEY_RIGHTCTRL",
    "KEY_LEFTSHIFT",
    "KEY_RIGHTSHIFT",
    "KEY_LEFTALT",
    "KEY_RIGHTALT",
];

/// Whether these keys can be a part of a shortcut that the system carries out itself: modifiers
/// with the Windows key. It does not show the others then. See `words::KEPT_SHORTCUT`.
pub fn is_kept_part(names: &[String]) -> bool {
    let is_meta = |name: &String| META_KEYS.contains(&name.as_str());
    let is_modifier = |name: &String| is_meta(name) || OTHER_MODIFIERS.contains(&name.as_str());
    names.iter().any(is_meta) && names.iter().all(is_modifier)
}

/// Collects the keys of a shortcut while they are held.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Recorder {
    keys: Vec<String>,
    held: Vec<String>,
}

impl Recorder {
    pub fn keys(&self) -> &[String] {
        &self.keys
    }

    /// Whether the Windows key is held now.
    pub fn holds_meta(&self) -> bool {
        self.held.iter().any(|name| META_KEYS.contains(&name.as_str()))
    }

    /// Whether this is the end of PrtScn without its beginning. More of it Windows does not show.
    pub fn is_end_of_print(&self, key: Physical) -> bool {
        const PRINT: &str = "KEY_SYSRQ";
        name(key).is_some_and(|name| name == PRINT) && !self.keys.iter().any(|key| key == PRINT)
    }

    pub fn press(&mut self, key: Physical) {
        let Some(name) = name(key) else { return };
        for list in [&mut self.keys, &mut self.held] {
            if !list.contains(&name) {
                list.push(name.clone());
            }
        }
    }

    /// Returns the shortcut when the last key is released.
    pub fn release(&mut self, key: Physical) -> Option<Vec<String>> {
        let name = name(key)?;
        self.held.retain(|held| *held != name);
        if self.keys.is_empty() || !self.held.is_empty() {
            return None;
        }
        Some(std::mem::take(&mut self.keys))
    }
}
