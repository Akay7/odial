//! Performs actions: keys, scrolling and commands.

use std::io;
use std::process::Stdio;

use evdev::uinput::{VirtualDevice, VirtualDeviceBuilder};
use evdev::{AttributeSet, BusType, EventType, InputEvent, InputId, KeyCode, RelativeAxisCode};
use tokio::process::Command;
use tracing::warn;

use crate::config::{Action, Config};

/// What the kernel calls one wheel step in its high-resolution axis.
const FINE_STEPS: i32 = 120;

/// Opens `/dev/uinput`, for `Output`.
pub fn open() -> io::Result<VirtualDeviceBuilder<'static>> {
    VirtualDevice::builder()
}

pub struct Output {
    device: VirtualDevice,
}

impl Output {
    /// Creates the virtual device that can send everything `config` uses.
    pub fn new(uinput: VirtualDeviceBuilder, config: &Config) -> io::Result<Self> {
        // The button and X/Y are never sent. Without them udev takes the device for a mere
        // keyboard, and the desktop then ignores its scrolling.
        let keys: AttributeSet<_> =
            keys_used(config).into_iter().chain([KeyCode::BTN_LEFT]).collect();
        let axes: AttributeSet<_> = [
            RelativeAxisCode::REL_X,
            RelativeAxisCode::REL_Y,
            RelativeAxisCode::REL_WHEEL,
            RelativeAxisCode::REL_WHEEL_HI_RES,
        ]
        .into_iter()
        .collect();
        let device = uinput
            .name("odial DialPad")
            // Not the default, USB: the desktop may switch the touchpad off while an
            // external mouse is connected.
            .input_id(InputId::new(BusType::BUS_VIRTUAL, 0, 0, 1))
            .with_keys(&keys)?
            .with_relative_axes(&axes)?
            .build()?;
        Ok(Self { device })
    }

    /// An error means that the virtual device is broken. Must be called within a Tokio runtime.
    pub fn perform(&mut self, action: &Action) -> io::Result<()> {
        match action {
            Action::Keys(keys) => {
                // Send every frame even after an error, so that no key stays pressed.
                let results = key_frames(keys).into_iter().map(|frame| self.device.emit(&frame));
                results.fold(Ok(()), io::Result::and)
            }
            Action::Scroll(steps) => self.device.emit(&scroll_frame(*steps)),
            Action::Command(command) => {
                run_command(command);
                Ok(())
            }
        }
    }
}

/// Presses the keys in order, then releases them in reverse.
pub fn key_frames(keys: &[KeyCode]) -> Vec<Vec<InputEvent>> {
    let event = |key: &KeyCode, value| vec![InputEvent::new(EventType::KEY.0, key.0, value)];
    let presses = keys.iter().map(|key| event(key, 1));
    presses.chain(keys.iter().rev().map(|key| event(key, 0))).collect()
}

pub fn scroll_frame(steps: i32) -> Vec<InputEvent> {
    let event =
        |axis: RelativeAxisCode, value| InputEvent::new(EventType::RELATIVE.0, axis.0, value);
    vec![
        event(RelativeAxisCode::REL_WHEEL, steps),
        event(RelativeAxisCode::REL_WHEEL_HI_RES, steps * FINE_STEPS),
    ]
}

/// Every key the configuration can send; may contain duplicates.
pub fn keys_used(config: &Config) -> Vec<KeyCode> {
    let profiles = config.apps.iter().map(|app| &app.profile).chain([&config.default]);
    profiles
        .flat_map(|profile| &profile.functions)
        .flat_map(|function| std::iter::once(function).chain(function.functions.iter().flatten()))
        .flat_map(|function| [&function.clockwise, &function.counterclockwise, &function.press])
        .filter_map(|action| match action {
            Some(Action::Keys(keys)) => Some(keys),
            _ => None,
        })
        .flatten()
        .copied()
        .collect()
}

/// Starts a shell command without waiting for it. Problems are logged, because the dial can
/// go on without it. Must be called within a Tokio runtime.
pub fn run_command(command: &str) {
    let command = command.to_owned();
    let child = Command::new("sh").args(["-c", &command]).stdin(Stdio::null()).spawn();
    let mut child = match child {
        Ok(child) => child,
        Err(error) => return warn!("cannot start command {command:?}: {error}"),
    };
    tokio::spawn(async move {
        match child.wait().await {
            Ok(status) if status.success() => {}
            Ok(status) => warn!("command {command:?} failed: {status}"),
            Err(error) => warn!("command {command:?} got lost: {error}"),
        }
    });
}
