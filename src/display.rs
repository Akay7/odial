//! Tells the on-screen dial, `odial-display`, what to show. The messages come from
//! `dialpad_ui.py` of the Python project.
//!
//! Every message describes the whole picture, so it does not matter if the display misses
//! some or starts late, and only the newest state is worth sending.

use std::io;
use std::sync::Arc;
use std::time::Duration;

use serde_json::{Value, json};
use tokio::sync::mpsc;
use tokio::time::{Instant, sleep_until};
use tracing::{debug, trace};

use crate::config::{Function, Modifier, Profile};
use crate::dial::Feedback;
use crate::platform::link::ToDisplay;
use crate::platform::output;

/// More pictures than one in this time would not be seen. Less than the 16 ms that many screens
/// have for one, because Windows ends a pause up to 16 ms late.
const PACE: Duration = Duration::from_millis(12);
/// The longest message that the display reads.
pub const MAX_MESSAGE: usize = 16 * 1024;
/// Gives the desktop time to act on a step before the new value is read.
const SETTLE_TIME: Duration = Duration::from_millis(50);
/// A value that costs no program is shown at once instead, and read again for so long after the
/// last change.
const FOLLOW_TIME: Duration = Duration::from_millis(200);
/// A command that has not printed the value by then is ended.
const VALUE_LIMIT: Duration = Duration::from_millis(500);

#[derive(Debug)]
pub enum Update {
    Profile(Arc<Profile>),
    Switch(bool),
    /// The menu ring has at least this many slices.
    MenuSlices(usize),
    /// Which window is the active one.
    Front {
        is_settings: bool,
    },
    /// Whether the desktop tells which keys are held. Otherwise no function has one on the screen.
    KeysTold(bool),
    Feedback(Feedback),
}

/// Keeps the display up to date until the sender is gone.
pub async fn feed(
    display: ToDisplay,
    menu_slices: usize,
    updates: mpsc::UnboundedReceiver<Update>,
) {
    feed_within(VALUE_LIMIT, display, menu_slices, updates).await;
}

/// The same with another limit for the commands that print a value. On a busy computer, even the
/// shell can need longer than the usual one, and most tests are not about that.
pub async fn feed_within(
    value_limit: Duration,
    mut display: ToDisplay,
    menu_slices: usize,
    mut updates: mpsc::UnboundedReceiver<Update>,
) {
    let mut screen = Screen {
        value_limit,
        menu_slices,
        profile: None,
        on: false,
        open: false,
        pressed: false,
        group: None,
        selected: None,
        active: None,
        quick: None,
        other_active: None,
        are_keys_told: false,
        value: None,
    };
    while let Some(update) = updates.recv().await {
        screen.apply(update);
        let mut changed = Instant::now();
        loop {
            let start = Instant::now();
            while let Ok(update) = updates.try_recv() {
                screen.apply(update);
                changed = start;
            }
            let result = match display.reach() {
                Ok(()) => display.send(&encode(screen.message().await)).map(|()| screen.is_quick()),
                // Nobody is listening, which is fine.
                Err(error) => {
                    debug!("no on-screen dial at {error}");
                    Ok(false)
                }
            };
            // Reading a value counts, too.
            sleep_until(start + PACE).await;
            match result {
                // The display is behind. Try again, with what is true by then.
                Err(error) if error.kind() == io::ErrorKind::WouldBlock => {}
                Err(error) => {
                    debug!("the display missed a message: {error}");
                    break;
                }
                // The value may have been read before the desktop has acted on the last step.
                Ok(true) if start < changed + FOLLOW_TIME => {}
                Ok(_) => break,
            }
        }
    }
}

struct Screen {
    value_limit: Duration,
    menu_slices: usize,
    profile: Option<Arc<Profile>>,
    on: bool,
    /// Switched on alone does not show anything yet.
    open: bool,
    pressed: bool,
    group: Option<usize>,
    selected: Option<usize>,
    active: Option<usize>,
    /// The function for a held key, which is shown instead of what the three above say.
    quick: Option<usize>,
    /// Whether another window than the settings is active, if the desktop tells it.
    other_active: Option<bool>,
    are_keys_told: bool,
    /// What the open function's command has printed, until something may have changed it.
    value: Option<Option<String>>,
}

impl Screen {
    fn apply(&mut self, update: Update) {
        if !matches!(update, Update::Front { .. }) {
            self.value = None;
        }
        match update {
            Update::Profile(profile) => {
                self.profile = Some(profile);
                self.quick = None;
                self.group = None;
                self.selected = None;
                self.active = None;
            }
            Update::Switch(on) => {
                self.on = on;
                self.open = false;
            }
            Update::MenuSlices(slices) => self.menu_slices = slices,
            Update::KeysTold(are_told) => self.are_keys_told = are_told,
            Update::Front { is_settings } => self.other_active = Some(!is_settings),
            Update::Feedback(Feedback::View { group, selected, active }) => {
                self.group = group;
                self.open = true;
                self.selected = selected;
                self.active = active;
                self.quick = None;
            }
            Update::Feedback(Feedback::Quick(index)) => {
                self.open = true;
                self.quick = Some(index);
            }
            Update::Feedback(Feedback::Press(pressed)) => self.pressed = pressed,
            Update::Feedback(Feedback::Closed) => self.open = false,
            // Only its effect on the function's value is shown, and that is read every time.
            Update::Feedback(Feedback::Step { .. }) => {}
        }
    }

    /// The function that turning uses.
    fn function<'p>(&self, profile: &'p Profile) -> Option<&'p Function> {
        match self.quick {
            Some(index) => profile.quick.get(index),
            // A new profile is here before the dial tells what is open in it.
            None if !profile.is_menu() => profile.functions.first(),
            None => profile.menu(self.group).get(self.active?),
        }
    }

    /// The profile, if anything of it is to be on the screen now.
    fn shown(&self) -> Option<&Arc<Profile>> {
        let profile = self.profile.as_ref().filter(|profile| profile.show)?;
        let is_shown = self.function(profile).is_none_or(Function::is_shown);
        (self.on && self.open && is_shown).then_some(profile)
    }

    /// Whether it shows a value that can be read often.
    fn is_quick(&self) -> bool {
        let Some(profile) = self.shown() else { return false };
        let command = self.function(profile).and_then(|function| function.value.as_ref());
        !self.pressed && command.is_some_and(|command| output::is_quick(command))
    }

    async fn message(&mut self) -> Value {
        let Some(profile) = self.shown().cloned() else {
            return json!({"enabled": false});
        };
        let mut message = self.picture(&profile).await;
        if let Some(other_active) = self.other_active {
            message["other_active"] = other_active.into();
        }
        message
    }

    async fn picture(&mut self, profile: &Profile) -> Value {
        let functions = profile.menu(self.group);
        let used = self.function(profile);
        if self.pressed {
            let pressed = used.or_else(|| functions.get(self.selected?));
            let title = pressed.map(|function| &function.title);
            return json!({"enabled": true, "input": "center", "value": 1, "title": title});
        }
        if let Some(function) = used {
            // The settings wait behind the dial for this message, so it must not take long.
            let value = match (&function.value, self.value.take()) {
                (_, Some(value)) => value,
                (Some(command), None) => read_value(command, self.value_limit).await,
                (None, None) => None,
            };
            // One that is read quickly is followed for a moment instead.
            let is_quick = function.value.as_deref().is_some_and(output::is_quick);
            self.value = (!is_quick).then(|| value.clone());
            let (title, unit) = (&function.title, &function.unit);
            // Its key is not named: whoever has opened it does not need that, or holds it already.
            return json!({"enabled": true, "title": title, "value": value, "unit": unit});
        }
        let padded = |text: fn(&Function) -> Option<&String>| -> Vec<_> {
            let slices = functions.len().max(self.menu_slices);
            functions.iter().map(text).chain(std::iter::repeat(None)).take(slices).collect()
        };
        let mut message = json!({
            "enabled": true,
            "titles": padded(|function| Some(&function.title)),
            "icons": padded(|function| function.icon.as_ref()),
            "selected": self.selected,
        });
        match self.selected.and_then(|index| functions.get(index)) {
            Some(function) => {
                if let Some(key) = self.key_of(function) {
                    message["key"] = key.into();
                }
            }
            None => {
                let keys = self.keys_of(profile);
                if !keys.is_empty() {
                    message["keys"] = json!(keys);
                }
            }
        }
        message
    }

    /// What is printed on the key of a function, if it has one that works.
    fn key_of(&self, function: &Function) -> Option<&'static str> {
        function.modifier.filter(|_| self.are_keys_told).map(Modifier::label)
    }

    /// The keys that work with this profile, each with the title of its function.
    fn keys_of<'p>(&self, profile: &'p Profile) -> Vec<(&'static str, &'p str)> {
        let find = |key| {
            let function = &profile.quick[profile.function_for(key)?];
            Some((self.key_of(function)?, function.title.as_str()))
        };
        Modifier::ALL.into_iter().filter_map(find).collect()
    }
}

/// Encodes a message and leaves out what does not fit.
fn encode(mut message: Value) -> Vec<u8> {
    let mut encoded = message.to_string();
    if encoded.len() > MAX_MESSAGE && message.get("icons").is_some() {
        message["icons"] = json!([]);
        encoded = message.to_string();
    }
    for length in [100, 40, 20] {
        if encoded.len() <= MAX_MESSAGE {
            break;
        }
        shorten(&mut message, length);
        encoded = message.to_string();
    }
    encoded.into_bytes()
}

/// Cuts every text in the message to `length` characters, which is more than the name of a key has.
fn shorten(value: &mut Value, length: usize) {
    match value {
        Value::String(text) => *text = text.chars().take(length).collect(),
        Value::Array(items) => items.iter_mut().for_each(|item| shorten(item, length)),
        Value::Object(fields) => fields.values_mut().for_each(|field| shorten(field, length)),
        _ => {}
    }
}

async fn read_value(command: &str, limit: Duration) -> Option<String> {
    if !output::is_quick(command) {
        tokio::time::sleep(SETTLE_TIME).await;
    }
    let output = match output::read(command, limit).await {
        Ok(output) if output.status.success() => output,
        Err(error) if error.kind() == io::ErrorKind::TimedOut => {
            debug!("value command {command:?} takes too long");
            return None;
        }
        result => {
            debug!("value command {command:?} failed: {result:?}");
            return None;
        }
    };
    let text = output::text(&output.stdout).trim().to_owned();
    trace!("{command:?} says {text:?}");
    (!text.is_empty()).then_some(text)
}
