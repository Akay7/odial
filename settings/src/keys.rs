//! Keys as the window reports them, as the configuration names them, and as people read them.

use iced::keyboard::key::{Code, NativeCode, Physical};
use odial::config::Key;

/// `None` if the key is unknown.
pub fn name(key: Physical) -> Option<String> {
    /// Keys have other numbers in the desktop's protocol than in the kernel.
    const OFFSET: u32 = 8;

    let key = match key {
        Physical::Code(code) => kernel_key(code)?,
        Physical::Unidentified(NativeCode::Xkb(number)) => {
            let number = number.checked_sub(OFFSET).filter(|number| *number > 0)?;
            Key::from_code(number.try_into().ok()?)?
        }
        Physical::Unidentified(_) => return None,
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
        "LEFTMETA" => "Meta",
        "RIGHTMETA" => "Right Meta",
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
        "SYSRQ" => "Print",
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
