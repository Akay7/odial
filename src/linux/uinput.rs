//! Virtual devices of the kernel. `evdev` could make them too, but only by opening `/dev/uinput`
//! for each, which odial may not do any more when the configuration changes.

use std::ffi::{CStr, c_char};
use std::fs::{File, OpenOptions};
use std::io::{self, Write};
use std::os::fd::AsRawFd;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::{ptr, slice};

use evdev::{AbsoluteAxisCode, BusType, EventType, InputEvent, RelativeAxisCode};
use nix::libc::{
    UINPUT_MAX_NAME_SIZE, input_absinfo, input_event, input_id, uinput_abs_setup, uinput_setup,
};

use crate::config::Key;

pub const UINPUT: &str = "/dev/uinput";
/// Where the kernel shows what it knows about each virtual device.
const SYS_DEVICES: &str = "/sys/devices/virtual/input";

mod ioctl {
    // UI_* from linux/uinput.h
    use std::ffi::c_char;

    use nix::libc::{uinput_abs_setup, uinput_setup};

    nix::ioctl_none!(dev_create, b'U', 1);
    nix::ioctl_none!(dev_destroy, b'U', 2);
    nix::ioctl_write_ptr!(dev_setup, b'U', 3, uinput_setup);
    nix::ioctl_write_ptr!(abs_setup, b'U', 4, uinput_abs_setup);
    nix::ioctl_read_buf!(get_sysname, b'U', 44, c_char);
    nix::ioctl_write_int!(set_evbit, b'U', 100);
    nix::ioctl_write_int!(set_keybit, b'U', 101);
    nix::ioctl_write_int!(set_relbit, b'U', 102);
}

/// What a device looks like for other programs.
pub struct Description<'a> {
    pub name: &'a str,
    pub bus: BusType,
    pub vendor: u16,
    pub product: u16,
    pub version: u16,
    pub keys: Vec<Key>,
    pub relative: &'a [RelativeAxisCode],
    pub absolute: &'a [(AbsoluteAxisCode, Axis)],
}

/// An axis that says where it is.
#[derive(Debug, Clone, Copy)]
pub struct Axis {
    pub min: i32,
    pub max: i32,
    /// Smaller changes are noise.
    pub fuzz: i32,
    /// So far from the middle, it still counts as there.
    pub flat: i32,
}

/// An open `/dev/uinput`, which can be one device at a time. That ends with the last copy of the
/// file, also if odial is killed, and the kernel then releases what was held.
pub struct VirtualDevice {
    file: Arc<File>,
    exists: bool,
}

impl VirtualDevice {
    /// Opens `path`, which is `UINPUT`. There is no device yet.
    pub fn open(path: &Path) -> io::Result<Self> {
        let file = OpenOptions::new().read(true).write(true).open(path)?;
        Ok(Self { file: Arc::new(file), exists: false })
    }

    pub fn file(&self) -> Arc<File> {
        self.file.clone()
    }

    pub fn exists(&self) -> bool {
        self.exists
    }

    /// The device from before has to be gone.
    pub fn create(&mut self, description: &Description) -> io::Result<()> {
        let Description { name, bus, vendor, product, version, .. } = *description;
        let id = input_id { bustype: bus.0, vendor, product, version };
        let mut setup = uinput_setup { id, name: [0; UINPUT_MAX_NAME_SIZE], ff_effects_max: 0 };
        // The last one stays empty, as the end.
        for (to, from) in setup.name[..UINPUT_MAX_NAME_SIZE - 1].iter_mut().zip(name.bytes()) {
            *to = from as c_char;
        }
        let file = self.file.as_raw_fd();
        // SAFETY: the file is open, and the kernel only reads the structures, which have the types
        // that it expects. All others are passed as numbers.
        unsafe {
            if !description.keys.is_empty() {
                ioctl::set_evbit(file, EventType::KEY.0.into())?;
            }
            for key in &description.keys {
                ioctl::set_keybit(file, key.code().into())?;
            }
            if !description.relative.is_empty() {
                ioctl::set_evbit(file, EventType::RELATIVE.0.into())?;
            }
            for axis in description.relative {
                ioctl::set_relbit(file, axis.0.into())?;
            }
            if !description.absolute.is_empty() {
                ioctl::set_evbit(file, EventType::ABSOLUTE.0.into())?;
            }
            for (code, Axis { min, max, fuzz, flat }) in description.absolute {
                let absinfo = input_absinfo {
                    value: 0,
                    minimum: *min,
                    maximum: *max,
                    fuzz: *fuzz,
                    flat: *flat,
                    resolution: 0,
                };
                ioctl::abs_setup(file, &uinput_abs_setup { code: code.0, absinfo })?;
            }
            ioctl::dev_setup(file, &setup)?;
            ioctl::dev_create(file)?;
        }
        self.exists = true;
        Ok(())
    }

    /// Everything that it holds is released.
    pub fn destroy(&mut self) -> io::Result<()> {
        if std::mem::take(&mut self.exists) {
            // SAFETY: the file is open, and nothing is passed.
            unsafe { ioctl::dev_destroy(self.file.as_raw_fd()) }?;
        }
        Ok(())
    }

    /// Its name in `/dev/input`, such as `event13`.
    pub fn event(&self) -> io::Result<String> {
        let mut name: [c_char; 64] = [0; 64];
        // SAFETY: the file is open, and the kernel writes at most the length of the buffer, with a
        // zero at the end.
        let name = unsafe {
            ioctl::get_sysname(self.file.as_raw_fd(), &mut name)?;
            CStr::from_ptr(name.as_ptr())
        };
        let folder: PathBuf = [SYS_DEVICES, &name.to_string_lossy()].iter().collect();
        for entry in folder.read_dir()? {
            let name = entry?.file_name().to_string_lossy().into_owned();
            if name.starts_with("event") {
                return Ok(name);
            }
        }
        Err(io::Error::from(io::ErrorKind::NotFound))
    }
}

/// Sends the events with the device behind `uinput`, and marks them as belonging together.
pub fn emit(mut uinput: &File, events: &[InputEvent]) -> io::Result<()> {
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
