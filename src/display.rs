//! Tells the on-screen dial, `odial-display`, what to show. The messages come from
//! `dialpad_ui.py` of the Python project.
//!
//! Every message describes the whole picture, so it does not matter if the display misses
//! some or starts late, and only the newest state is worth sending.

use std::fs;
use std::io;
use std::os::unix::fs::MetadataExt;
use std::os::unix::net::UnixDatagram;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::Arc;
use std::time::Duration;

use nix::sys::signal::{Signal, killpg};
use nix::unistd::Pid;
use serde_json::{Value, json};
use tokio::process::Command;
use tokio::sync::mpsc;
use tracing::debug;

use crate::config::{Function, Profile};
use crate::dial::Feedback;

/// More pictures than one in this time would not be seen.
const PACE: Duration = Duration::from_millis(50);
/// The longest message that the display reads.
pub const MAX_MESSAGE: usize = 16 * 1024;
/// Gives the desktop time to act on a step before the new value is read.
const SETTLE_TIME: Duration = Duration::from_millis(50);
const VALUE_TIMEOUT: Duration = Duration::from_millis(500);

#[derive(Debug)]
pub enum Update {
    Profile(Arc<Profile>),
    Switch(bool),
    Feedback(Feedback),
}

/// Keeps the display at `socket` up to date until the sender is gone. It only counts if it
/// belongs to `user`.
pub async fn feed(
    socket: PathBuf,
    user: u32,
    menu_slices: usize,
    mut updates: mpsc::UnboundedReceiver<Update>,
) {
    let mut screen = Screen {
        menu_slices,
        profile: None,
        on: false,
        open: false,
        pressed: false,
        group: None,
        selected: None,
        active: None,
        touches: 0,
        has_new_profile: false,
    };
    while let Some(update) = updates.recv().await {
        screen.apply(update);
        loop {
            while let Ok(update) = updates.try_recv() {
                screen.apply(update);
            }
            let result = match connect(&socket, user) {
                Ok(display) => display.send(&encode(screen.message().await)).map(drop),
                // Nobody is listening, which is fine.
                Err(error) => {
                    debug!("no on-screen dial at {}: {error}", socket.display());
                    Ok(())
                }
            };
            tokio::time::sleep(PACE).await;
            match result {
                // The display is behind. Try again, with what is true by then.
                Err(error) if error.kind() == io::ErrorKind::WouldBlock => {}
                Err(error) => {
                    debug!("the display missed a message: {error}");
                    break;
                }
                Ok(()) => break,
            }
        }
    }
}

/// Fails if no program of `user` is listening, even if one has left its socket behind.
fn connect(socket: &Path, user: u32) -> io::Result<UnixDatagram> {
    if fs::metadata(socket)?.uid() != user {
        return Err(io::Error::other("it belongs to another user"));
    }
    let display = UnixDatagram::unbound()?;
    display.set_nonblocking(true)?;
    display.connect(socket)?;
    Ok(display)
}

struct Screen {
    menu_slices: usize,
    profile: Option<Arc<Profile>>,
    on: bool,
    /// Switched on alone does not show anything yet.
    open: bool,
    pressed: bool,
    group: Option<usize>,
    selected: Option<usize>,
    active: Option<usize>,
    /// How often the user has done something on the dial.
    touches: u64,
    /// The next view comes from that, if the dial is open, and not from a touch.
    has_new_profile: bool,
}

impl Screen {
    fn apply(&mut self, update: Update) {
        match &update {
            // What a new profile causes: a press that ends early, and then the new menu.
            Update::Feedback(Feedback::Press(false)) if self.has_new_profile => {}
            Update::Feedback(Feedback::View { .. }) if self.has_new_profile => {
                self.has_new_profile = false;
            }
            Update::Feedback(_) => self.touches += 1,
            Update::Profile(_) | Update::Switch(_) => {}
        }
        match update {
            Update::Profile(profile) => {
                self.profile = Some(profile);
                self.has_new_profile = self.open;
                self.group = None;
                self.selected = None;
                self.active = None;
            }
            Update::Switch(on) => {
                self.on = on;
                self.open = false;
            }
            Update::Feedback(Feedback::View { group, selected, active }) => {
                self.group = group;
                self.open = true;
                self.selected = selected;
                self.active = active;
            }
            Update::Feedback(Feedback::Press(pressed)) => self.pressed = pressed,
            Update::Feedback(Feedback::Closed) => self.open = false,
            // Only its effect on the function's value is shown, and that is read every time.
            Update::Feedback(Feedback::Step { .. }) => {}
        }
    }

    async fn message(&self) -> Value {
        let mut message = self.picture().await;
        if message["enabled"] == true {
            message["touches"] = self.touches.into();
        }
        message
    }

    async fn picture(&self) -> Value {
        let Some(profile) = self.profile.as_ref().filter(|_| self.on && self.open) else {
            return json!({"enabled": false});
        };
        let functions = profile.menu(self.group);
        let function = |index: Option<usize>| index.and_then(|index| functions.get(index));
        let title = |function: Option<&Function>| function.map(|function| function.title.clone());
        if self.pressed {
            let title = title(function(self.active.or(self.selected)));
            return json!({"enabled": true, "input": "center", "value": 1, "title": title});
        }
        if let Some(function) = function(self.active) {
            let value = match &function.value {
                Some(command) => read_value(command).await,
                None => None,
            };
            let (title, unit) = (&function.title, &function.unit);
            return json!({"enabled": true, "title": title, "value": value, "unit": unit});
        }
        let padded = |text: fn(&Function) -> Option<&String>| -> Vec<_> {
            let slices = functions.len().max(self.menu_slices);
            functions.iter().map(text).chain(std::iter::repeat(None)).take(slices).collect()
        };
        json!({
            "enabled": true,
            "titles": padded(|function| Some(&function.title)),
            "icons": padded(|function| function.icon.as_ref()),
            "selected": self.selected,
        })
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

/// Cuts every text in the message to `length` characters.
fn shorten(value: &mut Value, length: usize) {
    match value {
        Value::String(text) => *text = text.chars().take(length).collect(),
        Value::Array(items) => items.iter_mut().for_each(|item| shorten(item, length)),
        Value::Object(fields) => fields.values_mut().for_each(|field| shorten(field, length)),
        _ => {}
    }
}

async fn read_value(command: &str) -> Option<String> {
    tokio::time::sleep(SETTLE_TIME).await;
    let child = Command::new("sh")
        .args(["-c", command])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .process_group(0)
        .spawn();
    let child = match child {
        Ok(child) => child,
        Err(error) => {
            debug!("cannot start value command {command:?}: {error}");
            return None;
        }
    };
    let group = child.id().and_then(|id| i32::try_from(id).ok()).map(Pid::from_raw);
    let output = match tokio::time::timeout(VALUE_TIMEOUT, child.wait_with_output()).await {
        Ok(Ok(output)) if output.status.success() => output,
        Ok(result) => {
            debug!("value command {command:?} failed: {result:?}");
            return None;
        }
        Err(_) => {
            debug!("value command {command:?} takes too long");
            if let Some(group) = group {
                let _ = killpg(group, Signal::SIGKILL);
            }
            return None;
        }
    };
    let text = String::from_utf8_lossy(&output.stdout).trim().to_owned();
    (!text.is_empty()).then_some(text)
}
