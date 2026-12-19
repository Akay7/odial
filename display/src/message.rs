//! What odial tells the display. Every message describes the whole picture.

use serde::Deserialize;

#[derive(Debug, Clone, PartialEq)]
pub struct Message {
    pub view: View,
    /// Changes whenever the user does something on the dial, and only then.
    pub touches: u64,
}

#[derive(Debug, Clone, PartialEq)]
pub enum View {
    Off,
    Menu { slices: Vec<Slice>, selected: Option<usize> },
    Pressed { title: Option<String> },
    Function { title: String, value: Option<String>, unit: Option<String> },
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
    #[serde(default)]
    touches: u64,
}

/// `None` if the message cannot be understood.
pub fn parse(text: &[u8]) -> Option<Message> {
    let Envelope { enabled, touches } = serde_json::from_slice(text).ok()?;
    if !enabled {
        return Some(Message { view: View::Off, touches });
    }
    let view = match serde_json::from_slice(text).ok()? {
        Content::Menu { titles, icons, selected } => {
            let icons = icons.into_iter().chain(std::iter::repeat(None));
            let slices = titles.into_iter().zip(icons);
            let slices = slices.map(|(title, icon)| Slice { title, icon }).collect();
            View::Menu { slices, selected }
        }
        Content::Pressed { title, .. } => View::Pressed { title },
        Content::Function { title, value, unit } => View::Function { title, value, unit },
    };
    Some(Message { view, touches })
}

/// Keeps the dial away after a click has opened the settings on top of which it would lie.
#[derive(Debug, Default)]
pub struct Hiding(Option<u64>);

impl Hiding {
    /// Until the user touches the dial again. `touches` is the number in the last message.
    pub fn hide(&mut self, touches: u64) {
        self.0 = Some(touches);
    }

    pub fn allows(&mut self, message: &Message) -> bool {
        let is_hidden = message.view != View::Off && self.0 == Some(message.touches);
        if !is_hidden {
            self.0 = None;
        }
        !is_hidden
    }
}
