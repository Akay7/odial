//! The devices of the kernel: the touchpad, its light, and `/dev/uinput` for the output.

use std::fs::{File, OpenOptions};
use std::io;
use std::os::fd::AsRawFd;
use std::path::Path;

use anyhow::{Context, anyhow};
use tracing::{info, warn};

use super::desktop::Desktop;
use super::output::{self, Output, Uinput};
use super::touchpad;
pub use super::touchpad::{TouchReader, Touchpad};
use crate::daemon::UserError;
use crate::light::reports;

/// The devices, opened before anything is known about the configuration. Errors wait until it
/// is clear that they matter.
pub struct Devices {
    pub touchpad: Touchpad,
    events: io::Result<File>,
    uinput: io::Result<Uinput>,
    light: Option<io::Result<Light>>,
}

impl Devices {
    pub fn open() -> anyhow::Result<Self> {
        let touchpad = touchpad::find(Path::new(touchpad::SYS_CLASS_INPUT))?
            .context("no ASUS touchpad found")?;
        Ok(Self {
            events: touchpad::open(&touchpad.event),
            uinput: output::open(),
            light: touchpad.hidraw.as_deref().map(Light::open),
            touchpad,
        })
    }

    /// Fails if odial cannot do without what is missing. `installed` means that this program
    /// can open devices that the user's others cannot.
    pub fn check(self, installed: bool) -> anyhow::Result<Usable> {
        let Self { touchpad, events, uinput, light } = self;
        let events = events.map_err(|error| cannot_open(&touchpad.event, error, installed))?;
        let uinput =
            uinput.map_err(|error| cannot_open(Path::new(output::UINPUT), error, installed))?;
        info!("using {} at {}", touchpad.name, touchpad.event.display());
        Ok(Usable { touchpad, events, uinput, light })
    }
}

/// Devices that are enough for the dial.
pub struct Usable {
    pub touchpad: Touchpad,
    events: File,
    uinput: Uinput,
    light: Option<io::Result<Light>>,
}

impl Usable {
    /// Must be called within a Tokio runtime.
    pub fn start(self, _desktop: &Desktop) -> anyhow::Result<(TouchReader, Output, Option<Light>)> {
        let touches = TouchReader::new(self.events)
            .with_context(|| format!("cannot read {}", self.touchpad.event.display()))?;
        Ok((touches, Output::new(self.uinput), usable_light(self.light)))
    }
}

pub fn cannot_open(path: &Path, error: io::Error, installed: bool) -> anyhow::Error {
    match error.kind() {
        io::ErrorKind::PermissionDenied if !installed => UserError::NoAccess(path.into()).into(),
        // With the group, access may only be late: a device that has just come back first
        // belongs to root. So this is worth trying again.
        _ => anyhow!(error).context(format!("cannot open {}", path.display())),
    }
}

fn usable_light(light: Option<io::Result<Light>>) -> Option<Light> {
    let Some(light) = light else {
        warn!("the touchpad has no hidraw device, so the dial works without its light");
        return None;
    };
    light
        .inspect_err(|error| {
            warn!("cannot open the light (hidraw), so the dial works without it: {error}")
        })
        .ok()
}

mod ioctl {
    // HIDIOCSFEATURE from linux/hidraw.h
    nix::ioctl_readwrite_buf!(set_feature, b'H', 0x06, u8);
}

/// The light that shows the dial on the touchpad.
pub struct Light(File);

impl Light {
    /// `path` is the touchpad's hidraw device.
    pub fn open(path: &Path) -> io::Result<Self> {
        OpenOptions::new().read(true).write(true).open(path).map(Self)
    }

    pub fn set(&self, on: bool) -> io::Result<()> {
        for mut report in reports(on) {
            // SAFETY: the file descriptor is open, and the kernel only accesses the buffer
            // within the length that the macro takes from the slice.
            unsafe { ioctl::set_feature(self.0.as_raw_fd(), &mut report) }?;
        }
        Ok(())
    }
}
