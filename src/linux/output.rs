//! Performs actions: keys and scrolling with a virtual device of the kernel, commands with `sh`.

use std::collections::HashSet;
use std::ffi::c_char;
use std::fs::{File, OpenOptions};
use std::io::{self, Write};
use std::os::fd::AsRawFd;
use std::process::{self, Stdio};
use std::sync::Arc;
use std::time::Duration;
use std::{ptr, slice};

use evdev::{BusType, EventType, InputEvent, RelativeAxisCode};
use nix::libc::{UINPUT_MAX_NAME_SIZE, input_event, input_id, uinput_setup};
use nix::sys::signal::{Signal, killpg};
use nix::unistd::Pid;
use tokio::process::Command;
use tokio::time::timeout;
use tracing::warn;

use super::desktop::Desktop;
use super::modifiers::Modifiers;
use super::shortcuts::Shortcuts;
use crate::config::{Action, Config, Key};
use crate::output::{keys_used, run_command};

/// What the kernel calls one wheel step in its high-resolution axis.
const FINE_STEPS: i32 = 120;

pub const UINPUT: &str = "/dev/uinput";
const DEVICE_NAME: &[u8] = b"odial DialPad";

mod ioctl {
    // UI_* from linux/uinput.h
    use nix::libc::uinput_setup;

    nix::ioctl_none!(dev_create, b'U', 1);
    nix::ioctl_none!(dev_destroy, b'U', 2);
    nix::ioctl_write_ptr!(dev_setup, b'U', 3, uinput_setup);
    nix::ioctl_write_int!(set_evbit, b'U', 100);
    nix::ioctl_write_int!(set_keybit, b'U', 101);
    nix::ioctl_write_int!(set_relbit, b'U', 102);
}

/// Opens `/dev/uinput`, for `Output`.
pub fn open() -> io::Result<File> {
    OpenOptions::new().read(true).write(true).open(UINPUT)
}

/// The virtual device. `evdev` could make one too, but only by opening `/dev/uinput` for each,
/// which odial may not do any more when the configuration changes.
pub struct Output {
    /// Shared with `shortcuts`, for the keys that mean nothing to the desktop.
    uinput: Arc<File>,
    /// Of the device, if there is one. The kernel does not let them change.
    keys: Option<HashSet<Key>>,
    /// Media keys while the user holds a key, if there is a desktop that odial knows.
    shortcuts: Option<Shortcuts>,
}

impl Output {
    /// Does not create the device yet.
    pub fn new(uinput: File) -> Self {
        Self { uinput: Arc::new(uinput), keys: None, shortcuts: None }
    }

    /// Lets the desktop carry out media keys while one of `keys` is held. Must be called within a
    /// Tokio runtime.
    pub fn follow(&mut self, keys: &Modifiers, desktop: &Desktop) {
        self.shortcuts = desktop.connection().map(|connection| {
            let uinput = self.uinput.clone();
            Shortcuts::new(connection, keys.key(), move |key| {
                if let Err(error) = press(&uinput, &[key]) {
                    warn!("cannot press {}: {error}", key.name());
                }
            })
        });
    }

    /// Makes sure that the device can send everything `config` uses. Another device takes its
    /// place only if a key is missing, because the desktop needs a moment to notice it.
    pub fn offer(&mut self, config: &Config) -> io::Result<()> {
        if self.keys.as_ref().is_some_and(|keys| can_send(keys, config)) {
            return Ok(());
        }
        if self.keys.take().is_some() {
            // SAFETY: the file is open, and nothing is passed.
            unsafe { ioctl::dev_destroy(self.uinput.as_raw_fd()) }?;
        }
        let keys = keys_used(config).into_iter().collect();
        self.create(&keys)?;
        self.keys = Some(keys);
        Ok(())
    }

    fn create(&self, keys: &HashSet<Key>) -> io::Result<()> {
        // The button and X/Y are never sent. Without them udev takes the device for a mere
        // keyboard, and the desktop then ignores its scrolling.
        let keys = keys.iter().chain([&Key::BTN_LEFT]);
        let axes = [
            RelativeAxisCode::REL_X,
            RelativeAxisCode::REL_Y,
            RelativeAxisCode::REL_WHEEL,
            RelativeAxisCode::REL_WHEEL_HI_RES,
        ];
        // Not USB: the desktop may switch the touchpad off while an external mouse is connected.
        let id = input_id { bustype: BusType::BUS_VIRTUAL.0, vendor: 0, product: 0, version: 1 };
        let mut setup = uinput_setup { id, name: [0; UINPUT_MAX_NAME_SIZE], ff_effects_max: 0 };
        for (to, from) in setup.name.iter_mut().zip(DEVICE_NAME) {
            *to = *from as c_char;
        }
        let file = self.uinput.as_raw_fd();
        // SAFETY: the file is open, and the kernel only reads `setup`, which has the type that
        // it expects. All others are passed as numbers.
        unsafe {
            for kind in [EventType::KEY, EventType::RELATIVE] {
                ioctl::set_evbit(file, kind.0.into())?;
            }
            for key in keys {
                ioctl::set_keybit(file, key.code().into())?;
            }
            for axis in axes {
                ioctl::set_relbit(file, axis.0.into())?;
            }
            ioctl::dev_setup(file, &setup)?;
            ioctl::dev_create(file)?;
        }
        Ok(())
    }

    /// An error means that the virtual device is broken. Must be called within a Tokio runtime.
    pub fn perform(&mut self, action: &Action) -> io::Result<()> {
        match action {
            Action::Keys(keys) => {
                if self.shortcuts.as_ref().is_some_and(|shortcuts| shortcuts.take(keys)) {
                    return Ok(());
                }
                press(&self.uinput, keys)
            }
            Action::Scroll(steps) => emit(&self.uinput, &scroll_frame(*steps)),
            Action::Command(command) => {
                run_command(command);
                Ok(())
            }
        }
    }
}

/// Presses and releases the keys with the device behind `uinput`.
fn press(uinput: &File, keys: &[Key]) -> io::Result<()> {
    // Send every frame even after an error, so that no key stays pressed.
    let results = key_frames(keys).into_iter().map(|frame| emit(uinput, &frame));
    results.fold(Ok(()), io::Result::and)
}

/// Sends the events and marks them as belonging together.
fn emit(mut uinput: &File, events: &[InputEvent]) -> io::Result<()> {
    let end = InputEvent::new(EventType::SYNCHRONIZATION.0, 0, 0);
    for event in events.iter().chain([&end]) {
        let raw: &input_event = event.as_ref();
        // SAFETY: the structure is plain numbers without gaps, and lives long enough.
        let bytes = unsafe {
            slice::from_raw_parts(ptr::from_ref(raw).cast::<u8>(), size_of::<input_event>())
        };
        uinput.write_all(bytes)?;
    }
    Ok(())
}

/// Presses the keys in order, then releases them in reverse.
pub fn key_frames(keys: &[Key]) -> Vec<Vec<InputEvent>> {
    let event = |key: &Key, value| vec![InputEvent::new(EventType::KEY.0, key.code(), value)];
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

/// Whether a device with these keys is enough for the configuration.
pub fn can_send(keys: &HashSet<Key>, config: &Config) -> bool {
    keys_used(config).iter().all(|key| keys.contains(key))
}

/// A command for the shell of the system.
pub fn shell(command: &str) -> Command {
    let mut shell = Command::new("sh");
    shell.args(["-c", command]);
    shell
}

/// What a program has written.
pub fn text(written: &[u8]) -> String {
    String::from_utf8_lossy(written).into_owned()
}

/// Whether `read` answers this command itself. Here it always starts a program.
pub fn is_quick(_command: &str) -> bool {
    false
}

/// Runs a shell command and waits for its end, but not longer than `limit`: then it is ended
/// with everything that it has started, and the error is `TimedOut`.
pub async fn read(command: &str, limit: Duration) -> io::Result<process::Output> {
    let child = shell(command)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .process_group(0)
        .spawn()?;
    let group = child.id().and_then(|id| i32::try_from(id).ok()).map(Pid::from_raw);
    match timeout(limit, child.wait_with_output()).await {
        Ok(output) => output,
        Err(late) => {
            if let Some(group) = group {
                let _ = killpg(group, Signal::SIGKILL);
            }
            Err(late.into())
        }
    }
}
