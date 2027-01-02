//! The devices: the touchpad and its light. Every program of the user can use them, so there is
//! no access to gain or to give up.

use std::fs::{File, OpenOptions};
use std::io;
use std::os::windows::io::AsRawHandle;
use std::path::Path;

use anyhow::Context;
use tracing::{info, warn};
use windows::Win32::Devices::HumanInterfaceDevice::HidD_SetFeature;
use windows::Win32::Foundation::HANDLE;

use super::desktop::Desktop;
use super::output::Output;
use super::reports::Description;
use super::touchpad;
pub use super::touchpad::{Device as Touchpad, TouchReader};
use crate::light::reports;

/// The devices, opened before anything is known about the configuration. Errors wait until it
/// is clear that they matter.
pub struct Devices {
    pub touchpad: Touchpad,
    description: io::Result<Description>,
}

impl Devices {
    pub fn open() -> anyhow::Result<Self> {
        let devices = touchpad::list().context("cannot look for the touchpad")?;
        let touchpad = touchpad::choose(devices).context("no ASUS touchpad found")?;
        let description = touchpad.description().and_then(|data| Description::new(&data));
        Ok(Self { touchpad, description })
    }

    /// Fails if odial cannot do without what is missing.
    pub fn check(self, _installed: bool) -> anyhow::Result<Usable> {
        let Self { touchpad, description } = self;
        let description = description.context("cannot find out how the touchpad reports")?;
        let light = Light::open(Path::new(&touchpad.path), description.feature_length());
        info!("using {:04x}:{:04x} at {}", touchpad.vendor, touchpad.product, touchpad.path);
        Ok(Usable { touchpad, description, light })
    }
}

/// Devices that are enough for the dial.
pub struct Usable {
    pub touchpad: Touchpad,
    description: Description,
    light: io::Result<Light>,
}

impl Usable {
    /// Must be called within a Tokio runtime.
    pub fn start(self, desktop: &Desktop) -> anyhow::Result<(TouchReader, Output, Option<Light>)> {
        let touches = TouchReader::new(&self.touchpad, self.description, desktop.looker())
            .context("cannot read the touchpad")?;
        let light = self.light.inspect_err(|error| {
            warn!("cannot open the light, so the dial works without it: {error}");
        });
        Ok((touches, Output::new(), light.ok()))
    }
}

/// The light that shows the dial on the touchpad.
pub struct Light {
    file: File,
    /// Of every report that is sent to it.
    length: usize,
}

impl Light {
    /// `path` is the one of the touchpad, and `length` is `Description::feature_length`.
    pub fn open(path: &Path, length: usize) -> io::Result<Self> {
        // Windows has the touchpad open for reading, and lets nobody else do that.
        Ok(Self { file: OpenOptions::new().write(true).open(path)?, length })
    }

    pub fn set(&self, on: bool) -> io::Result<()> {
        for report in light_reports(on, self.length) {
            // SAFETY: the file is open, and the length is the one of the buffer.
            let is_done = unsafe {
                let file = HANDLE(self.file.as_raw_handle());
                HidD_SetFeature(file, report.as_ptr().cast(), report.len() as u32) != 0
            };
            if !is_done {
                return Err(io::Error::last_os_error());
            }
        }
        Ok(())
    }
}

/// The reports of `light::reports`, filled up with zeros. Windows wants all feature reports of a
/// device to be as long as the longest one.
pub fn light_reports(on: bool, length: usize) -> [Vec<u8>; 2] {
    reports(on).map(|report| {
        let mut bytes = report.to_vec();
        bytes.resize(length.max(report.len()), 0);
        bytes
    })
}
