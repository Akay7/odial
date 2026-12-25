//! Finds the touchpad and follows the touches on it.

use std::fs::{self, File, OpenOptions};
use std::io;
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use evdev::raw_stream::RawDevice;
use evdev::{AbsoluteAxisCode, EventType, InputEvent, KeyCode, SynchronizationCode};
use nix::libc::O_NONBLOCK;
use tokio::io::Interest;
use tokio::io::unix::AsyncFd;

use super::touch::{PadState, TouchTracker};
use crate::daemon::Touches;
use crate::touch::{Point, Touch};

/// Touches that waited longer were made while odial did not run, perhaps by another user.
const MAX_AGE: Duration = Duration::from_secs(1);

pub const SYS_CLASS_INPUT: &str = "/sys/class/input";

/// How the kernel names the touchpads in ASUS laptops, by maker.
const NAME_PREFIXES: [&str; 7] = ["ASUE", "ELAN", "ASUP", "ASUF", "ASCE", "ASCF", "ASCP"];
/// ELAN touchscreens, which also register a "Touchpad".
const TOUCHSCREENS: [&str; 2] = ["ELAN9008", "ELAN9009"];

#[derive(Debug, Clone, PartialEq)]
pub struct Touchpad {
    pub name: String,
    pub vendor: u16,
    pub product: u16,
    /// Input device, such as `/dev/input/event13`.
    pub event: PathBuf,
    /// Raw HID device, such as `/dev/hidraw2`, needed for the light.
    pub hidraw: Option<PathBuf>,
}

/// Looks for the ASUS touchpad in `sys_class_input`, normally `SYS_CLASS_INPUT`.
pub fn find(sys_class_input: &Path) -> io::Result<Option<Touchpad>> {
    for entry in fs::read_dir(sys_class_input)? {
        let entry = entry?;
        let event = entry.file_name();
        if !event.to_string_lossy().starts_with("event") {
            continue;
        }
        let device = entry.path().join("device");
        // Devices can disappear while we look, so skip what cannot be read.
        let Ok(name) = fs::read_to_string(device.join("name")) else { continue };
        let name = name.trim();
        if !is_asus_touchpad(name) {
            continue;
        }
        let (Some(vendor), Some(product)) =
            (read_hex(&device.join("id/vendor")), read_hex(&device.join("id/product")))
        else {
            continue;
        };
        return Ok(Some(Touchpad {
            name: name.to_owned(),
            vendor,
            product,
            event: Path::new("/dev/input").join(event),
            hidraw: first_entry(&device.join("device/hidraw"))
                .map(|hidraw| Path::new("/dev").join(hidraw)),
        }));
    }
    Ok(None)
}

fn is_asus_touchpad(name: &str) -> bool {
    name.ends_with("Touchpad")
        && NAME_PREFIXES.iter().any(|prefix| name.starts_with(prefix))
        && !TOUCHSCREENS.iter().any(|touchscreen| name.starts_with(touchscreen))
}

fn read_hex(path: &Path) -> Option<u16> {
    u16::from_str_radix(fs::read_to_string(path).ok()?.trim(), 16).ok()
}

fn first_entry(directory: &Path) -> Option<std::ffi::OsString> {
    Some(fs::read_dir(directory).ok()?.next()?.ok()?.file_name())
}

/// Turns a batch of events into touches. If events were dropped, or are from before `oldest`,
/// the batch is outdated; it is discarded and the tracker continues from what `read_state`
/// returns.
pub fn follow(
    tracker: &mut TouchTracker,
    events: impl Iterator<Item = InputEvent>,
    oldest: SystemTime,
    read_state: impl FnOnce() -> io::Result<PadState>,
) -> io::Result<Vec<Touch>> {
    let mut touches = Vec::new();
    for event in events {
        let outdated = event.timestamp() < oldest;
        let event = if outdated { dropped() } else { event };
        touches.extend(tracker.handle(event));
        if tracker.lost_events() {
            tracker.resync(read_state()?);
            break;
        }
    }
    Ok(touches)
}

/// What the kernel sends when it had to drop events.
fn dropped() -> InputEvent {
    InputEvent::new(EventType::SYNCHRONIZATION.0, SynchronizationCode::SYN_DROPPED.0, 0)
}

/// Opens an input device so that `TouchReader` can read it.
pub fn open(path: &Path) -> io::Result<File> {
    OpenOptions::new().read(true).custom_flags(O_NONBLOCK).open(path)
}

/// Reads touches from the real touchpad, without keeping them from the desktop.
pub struct TouchReader {
    device: AsyncFd<RawDevice>,
    tracker: TouchTracker,
    far_corner: Point,
}

impl TouchReader {
    /// `file` is the touchpad's input device. Must be called within a Tokio runtime.
    pub fn new(file: File) -> io::Result<Self> {
        let device = RawDevice::from_fd(file.into())?;
        let axes = device.get_abs_state()?;
        let largest = |axis: AbsoluteAxisCode| f64::from(axes[usize::from(axis.0)].maximum);
        let far_corner =
            Point { x: largest(AbsoluteAxisCode::ABS_X), y: largest(AbsoluteAxisCode::ABS_Y) };
        let tracker = TouchTracker::new(read_state(&device)?);
        // SAFETY: `RawDevice` owns its file descriptor and keeps the same one until it is
        // dropped, and nothing here replaces the device inside the `AsyncFd`.
        let device = unsafe { AsyncFd::register_with_interest(device, Interest::READABLE) }?;
        Ok(Self { device, tracker, far_corner })
    }

    /// The largest position, at the bottom right.
    pub fn far_corner(&self) -> Point {
        self.far_corner
    }

    /// Waits for the next batch of touches, which may be empty. Safe to cancel.
    ///
    /// After an error the current touch is lost without a `Touch::Cancel`, and calling this
    /// again will likely fail at once. Shut the dial down and open a new reader.
    pub async fn next(&mut self) -> io::Result<Vec<Touch>> {
        loop {
            let mut ready = self.device.readable_mut().await?;
            let events = ready.try_io(|device| {
                device.get_mut().fetch_events().map(|events| events.collect::<Vec<_>>())
            });
            if let Ok(events) = events {
                let device = self.device.get_ref();
                let oldest = SystemTime::now() - MAX_AGE;
                return follow(&mut self.tracker, events?.into_iter(), oldest, || {
                    read_state(device)
                });
            }
        }
    }
}

impl Touches for TouchReader {
    async fn next(&mut self) -> io::Result<Vec<Touch>> {
        self.next().await
    }
}

fn read_state(device: &RawDevice) -> io::Result<PadState> {
    let touched = device.get_key_state()?.contains(KeyCode::BTN_TOUCH);
    let axes = device.get_abs_state()?;
    let value = |axis: AbsoluteAxisCode| f64::from(axes[usize::from(axis.0)].value);
    let position = Point { x: value(AbsoluteAxisCode::ABS_X), y: value(AbsoluteAxisCode::ABS_Y) };
    Ok(PadState { touched, position })
}
