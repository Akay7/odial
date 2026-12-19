//! The light that shows the dial on the touchpad.

use std::fs::{File, OpenOptions};
use std::io;
use std::os::fd::AsRawFd;
use std::path::Path;

const UNLOCK: u8 = 0x60;
const LOCK: u8 = 0x61;
const ACTIVATE: u8 = 0x01;
const DEACTIVATE: u8 = 0x00;

mod ioctl {
    // HIDIOCSFEATURE from linux/hidraw.h
    nix::ioctl_readwrite_buf!(set_feature, b'H', 0x06, u8);
}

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

/// The feature reports that switch the light. The first byte is the report id.
pub fn reports(on: bool) -> [[u8; 5]; 2] {
    let commands = if on { [UNLOCK, ACTIVATE] } else { [LOCK, DEACTIVATE] };
    commands.map(|command| [0x0d, 0x14, 0x03, command, 0xad])
}
