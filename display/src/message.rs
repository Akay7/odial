//! What odial tells the display. Every message describes the whole picture.

use odial::config::Display;
use serde::Deserialize;
use serde_json::Value;

#[derive(Debug, Clone, PartialEq)]
pub enum View {
    Off,
    Menu {
        slices: Vec<Slice>,
        selected: Option<usize>,
        /// What can be held while nothing is selected, each key with the title of its function.
        keys: Vec<(String, String)>,
        /// The key of the selected function.
        key: Option<String>,
    },
    Pressed {
        title: Option<String>,
    },
    Function {
        title: String,
        value: Option<String>,
        unit: Option<String>,
        /// The one that is held to use it.
        key: Option<String>,
    },
}

impl View {
    /// Whether it puts the dial on the screen. odial does not know that the picture can be
    /// switched off, and sends the same messages.
    pub fn is_visible(&self, display: &Display) -> bool {
        display.show && *self != Self::Off
    }
}

/// Everything that odial tells at once.
#[derive(Debug, Clone, PartialEq)]
pub struct Message {
    pub view: View,
    /// Whether another window than the settings is active. Not every desktop tells it.
    pub other_active: Option<bool>,
}

/// One part of the menu's ring.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Slice {
    pub title: Option<String>,
    pub icon: Option<String>,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum Content {
    Menu {
        titles: Vec<Option<String>>,
        /// Empty if they did not fit into the message.
        icons: Vec<Option<String>>,
        selected: Option<usize>,
    },
    Pressed {
        #[serde(rename = "input")]
        _input: String,
        title: Option<String>,
    },
    Function {
        title: String,
        value: Option<String>,
        unit: Option<String>,
    },
}

#[derive(Deserialize)]
struct Envelope {
    enabled: bool,
    other_active: Option<bool>,
    /// See `View`. Without them, or if they make no sense, the rest is still worth showing.
    #[serde(default)]
    keys: Value,
    #[serde(default)]
    key: Value,
}

/// `None` if the message cannot be understood.
pub fn parse(text: &[u8]) -> Option<Message> {
    let Envelope { enabled, other_active, keys, key } = serde_json::from_slice(text).ok()?;
    if !enabled {
        return Some(Message { view: View::Off, other_active });
    }
    let is_there = |text: &String| !text.trim().is_empty();
    let mut keys: Vec<(String, String)> = serde_json::from_value(keys).unwrap_or_default();
    keys.retain(|(key, title)| is_there(key) && is_there(title));
    let key: Option<String> = serde_json::from_value(key).unwrap_or_default();
    let key = key.filter(is_there);
    let view = match serde_json::from_slice(text).ok()? {
        Content::Menu { titles, icons, selected } => {
            let icons = icons.into_iter().chain(std::iter::repeat(None));
            let slices = titles.into_iter().zip(icons);
            let slices = slices.map(|(title, icon)| Slice { title, icon }).collect();
            View::Menu { slices, selected, keys, key }
        }
        Content::Pressed { title, .. } => View::Pressed { title },
        Content::Function { title, value, unit } => View::Function { title, value, unit, key },
    };
    Some(Message { view, other_active })
}
