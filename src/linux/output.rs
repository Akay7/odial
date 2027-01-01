//! Performs actions: keys and scrolling with a virtual device of the kernel, commands with `sh`.
//! Radial menus have two more devices.

use std::collections::HashSet;
use std::fs::File;
use std::io;
use std::path::Path;
use std::process::{self, Stdio};
use std::time::Duration;

use evdev::{BusType, EventType, InputEvent, RelativeAxisCode};
use nix::sys::signal::{Signal, killpg};
use nix::unistd::Pid;
use tokio::process::Command;
use tokio::task::JoinHandle;
use tokio::time::timeout;
use tracing::warn;
use zbus::Connection;

use super::desktop::Desktop;
use super::kde;
use super::modifiers::Modifiers;
use super::shortcuts::Shortcuts;
pub use super::uinput::UINPUT;
use super::uinput::{Description, VirtualDevice, emit};
use super::wheel::{CURSOR_AXES, Device, GAMEPAD_AXES, Grips, gamepad_buttons};
use crate::config::{Action, Config, Key, Need};
use crate::dial::Grip;
use crate::output::{keys_used, run_command};

/// What the kernel calls one wheel step in its high-resolution axis.
const FINE_STEPS: i32 = 120;

/// Opens `/dev/uinput` for every device that odial may need, because it may not do so later.
pub fn open() -> io::Result<Uinput> {
    Uinput::open(Path::new(UINPUT))
}

/// For the devices of `Output`. None of them exists yet.
pub struct Uinput {
    keys: VirtualDevice,
    cursor: VirtualDevice,
    gamepad: VirtualDevice,
}

impl Uinput {
    pub fn open(path: &Path) -> io::Result<Self> {
        let open = || VirtualDevice::open(path);
        Ok(Self { keys: open()?, cursor: open()?, gamepad: open()? })
    }
}

/// The virtual devices, and what is done with them.
pub struct Output {
    devices: Uinput,
    /// Of the device for them, if there is one. The kernel does not let them change.
    keys: Option<HashSet<Key>>,
    /// Media keys while the user holds a key, if there is a desktop that odial knows.
    shortcuts: Option<Shortcuts>,
    grips: Grips,
    /// To the desktop, if odial knows it.
    connection: Option<Connection>,
    /// Keeps the mouse from being accelerated.
    steadying: Option<JoinHandle<()>>,
}

impl Output {
    /// Does not create a device yet.
    pub fn new(devices: Uinput) -> Self {
        let [keys, cursor, gamepad] =
            [&devices.keys, &devices.cursor, &devices.gamepad].map(VirtualDevice::file);
        let grips = Grips::new(move |device, events| {
            let file = match device {
                Device::Keys => &keys,
                Device::Cursor => &cursor,
                Device::Gamepad => &gamepad,
            };
            emit(file, events)
        });
        Self { devices, keys: None, shortcuts: None, grips, connection: None, steadying: None }
    }

    /// Lets the desktop carry out media keys while one of `keys` is held, and tell where the active
    /// window is. Must be called within a Tokio runtime.
    pub fn follow(&mut self, keys: &Modifiers, desktop: &Desktop) {
        self.grips.follow(desktop.places.clone());
        self.connection = desktop.connection().cloned();
        self.shortcuts = desktop.connection().map(|connection| {
            let uinput = self.devices.keys.file();
            Shortcuts::new(connection, keys.key(), move |key| {
                if let Err(error) = press(&uinput, &[key]) {
                    warn!("cannot press {}: {error}", key.name());
                }
            })
        });
    }

    /// Makes sure that the devices can send everything `config` uses. Another device for keys takes
    /// the place of the one before only if a key is missing, because the desktop needs a moment to
    /// notice it. Must be called within a Tokio runtime.
    pub fn offer(&mut self, config: &Config) -> io::Result<()> {
        let has_keys = self.keys.as_ref().is_some_and(|keys| can_send(keys, config));
        let Uinput { cursor, gamepad, .. } = &self.devices;
        let is_going = |device: &VirtualDevice, need| device.exists() && !config.needs(need);
        if !has_keys || is_going(cursor, Need::Cursor) || is_going(gamepad, Need::Gamepad) {
            // As long as the device is there that holds its button.
            self.grips.close()?;
        }
        if !has_keys {
            // The desktop would miss a movement back of a device that it has just got.
            self.grips.forget(Device::Keys);
            self.keys = None;
            self.devices.keys.destroy()?;
            let keys: HashSet<_> = keys_used(config).into_iter().collect();
            self.devices.keys.create(&describe_keyboard(&keys))?;
            self.keys = Some(keys);
        }
        offer_if(config.needs(Need::Cursor), &mut self.devices.cursor, describe_cursor)?;
        if !config.needs(Need::Gamepad) {
            self.grips.forget(Device::Gamepad);
        }
        offer_if(config.needs(Need::Gamepad), &mut self.devices.gamepad, describe_gamepad)?;
        if let Some(steadying) = self.steadying.take() {
            steadying.abort();
        }
        if config.needs(Need::Mouse) {
            self.steady_mouse();
        }
        Ok(())
    }

    /// The user has left the screen. The mouse and a gamepad would be there for whoever comes.
    pub fn withdraw(&mut self) -> io::Result<()> {
        self.grips.forget(Device::Keys);
        self.grips.forget(Device::Gamepad);
        self.devices.gamepad.destroy()
    }

    /// Lets the desktop move the cursor exactly as far as this mouse says. Otherwise, it goes too
    /// far if it is fast, and does not come back to where it was.
    fn steady_mouse(&mut self) {
        const DRIFT: &str = "so the mouse may miss the direction in a radial menu";
        let Some(connection) = self.connection.clone() else {
            return warn!("no KDE, {DRIFT}");
        };
        let event = match self.devices.keys.event() {
            Ok(event) => event,
            Err(error) => return warn!("cannot find the virtual mouse, {DRIFT}: {error}"),
        };
        self.steadying = Some(tokio::spawn(async move {
            if let Err(error) = kde::switch_acceleration_off(&connection, &event).await {
                warn!("cannot switch the acceleration off, {DRIFT}: {error}");
            }
        }));
    }

    /// Holds a button for a radial menu and points in it. Must be called within a Tokio runtime.
    pub fn grip(&mut self, grip: Grip) -> io::Result<()> {
        self.grips.perform(grip)
    }

    /// An error means that the virtual device is broken. Must be called within a Tokio runtime.
    pub fn perform(&mut self, action: &Action) -> io::Result<()> {
        match action {
            Action::Keys(keys) => {
                if self.shortcuts.as_ref().is_some_and(|shortcuts| shortcuts.take(keys)) {
                    return Ok(());
                }
                press(&self.devices.keys.file(), keys)
            }
            Action::Scroll(steps) => emit(&self.devices.keys.file(), &scroll_frame(*steps)),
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

/// Creates or removes the device, if that is not done yet.
fn offer_if(
    needed: bool,
    device: &mut VirtualDevice,
    description: impl Fn() -> Description<'static>,
) -> io::Result<()> {
    match needed {
        true if !device.exists() => device.create(&description()),
        true => Ok(()),
        false => device.destroy(),
    }
}

/// The device for keys, scrolling and movements.
fn describe_keyboard(keys: &HashSet<Key>) -> Description<'static> {
    Description {
        name: "odial DialPad",
        // Not USB: the desktop may switch the touchpad off while an external mouse is connected.
        bus: BusType::BUS_VIRTUAL,
        vendor: 0,
        product: 0,
        version: 1,
        // Without the button and X/Y, udev takes the device for a mere keyboard, and the desktop
        // then ignores its scrolling.
        keys: keys.iter().copied().chain([Key::BTN_LEFT]).collect(),
        relative: &[
            RelativeAxisCode::REL_X,
            RelativeAxisCode::REL_Y,
            RelativeAxisCode::REL_WHEEL,
            RelativeAxisCode::REL_WHEEL_HI_RES,
        ],
        absolute: &[],
    }
}

/// A mouse that says where it is, like those of virtual machines. It needs the button to be one.
fn describe_cursor() -> Description<'static> {
    Description {
        name: "odial cursor",
        bus: BusType::BUS_VIRTUAL,
        vendor: 0,
        product: 0,
        version: 1,
        keys: vec![Key::BTN_LEFT],
        relative: &[],
        absolute: &CURSOR_AXES,
    }
}

/// With the numbers of an Xbox 360 controller, because every game knows the places of its buttons.
fn describe_gamepad() -> Description<'static> {
    Description {
        name: "odial gamepad",
        bus: BusType::BUS_USB,
        vendor: 0x045e,
        product: 0x028e,
        version: 0x0114,
        keys: gamepad_buttons(),
        relative: &[],
        absolute: &GAMEPAD_AXES,
    }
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
