//! A controller that games take for a real one. Windows cannot add one itself, so this needs the
//! driver ViGEmBus, which the user installs. What it expects is from its public headers.

use std::collections::VecDeque;
use std::fs::{File, OpenOptions};
use std::io;
use std::os::windows::fs::OpenOptionsExt;
use std::os::windows::io::AsRawHandle;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use tracing::{info, warn};
use windows::Win32::Devices::DeviceAndDriverInstallation::{
    CM_GET_DEVICE_INTERFACE_LIST_PRESENT, CM_Get_Device_Interface_List_SizeW,
    CM_Get_Device_Interface_ListW, CR_SUCCESS,
};
use windows::Win32::Foundation::{
    ERROR_INVALID_PARAMETER, ERROR_IO_PENDING, HANDLE, WAIT_TIMEOUT, WIN32_ERROR,
};
use windows::Win32::Storage::FileSystem::FILE_FLAG_OVERLAPPED;
use windows::Win32::System::IO::{
    CancelIoEx, DeviceIoControl, GetOverlappedResult, GetOverlappedResultEx, OVERLAPPED,
};
use windows::Win32::System::Threading::CreateEventW;
use windows::core::{GUID, Owned, PCWSTR};

use crate::config::{Aim, Key};

/// How others find the driver.
const INTERFACE: GUID = GUID::from_u128(0x96e42b22_f5e9_42f8_b043_ed0f932f014f);
/// Of what the driver expects.
const VERSION: u32 = 1;

const PLUG_IN: u32 = request(0);
const UNPLUG: u32 = request(1);
const CHECK_VERSION: u32 = request(2);
const WAIT_READY: u32 = request(3);
const SUBMIT: u32 = request(0x201);

/// A wired controller for the Xbox 360, and what that says it is.
const XBOX_360: u32 = 0;
const VENDOR: u16 = 0x045e;
const PRODUCT: u16 = 0x028e;

/// Each controller has a number, also those that other programs add. So many are tried.
const NUMBERS: std::ops::RangeInclusive<u32> = 1..=64;
/// How long the driver may take for one thing, also if it has to be asked again. Windows installs
/// a new controller first.
const LIMIT: Duration = Duration::from_secs(30);
/// How long to wait before asking again.
const RETRY_DELAY: Duration = Duration::from_millis(5);

/// How far a stick goes.
const STICK: f64 = 32767.0;

/// `CTL_CODE` from the headers of Windows, for a bus and with a buffer that the driver reads.
const fn request(number: u32) -> u32 {
    const FILE_DEVICE_BUS_EXTENDER: u32 = 0x2a;
    const FILE_WRITE_DATA: u32 = 2;
    const FIRST: u32 = 0x801;
    FILE_DEVICE_BUS_EXTENDER << 16 | FILE_WRITE_DATA << 14 | (FIRST + number) << 2
}

/// What is held and pushed on the controller.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Controls {
    buttons: u16,
    /// Left and right.
    triggers: [u8; 2],
    /// To the right and up: first the left stick, then the right one.
    sticks: [i16; 4],
}

impl Controls {
    /// Other buttons than those of a controller do nothing.
    pub fn hold(&mut self, button: Key, down: bool) {
        let bits = match button {
            Key::BTN_TL2 => return self.triggers[0] = if down { u8::MAX } else { 0 },
            Key::BTN_TR2 => return self.triggers[1] = if down { u8::MAX } else { 0 },
            Key::BTN_DPAD_UP => 0x0001,
            Key::BTN_DPAD_DOWN => 0x0002,
            Key::BTN_DPAD_LEFT => 0x0004,
            Key::BTN_DPAD_RIGHT => 0x0008,
            Key::BTN_START => 0x0010,
            Key::BTN_SELECT => 0x0020,
            Key::BTN_THUMBL => 0x0040,
            Key::BTN_THUMBR => 0x0080,
            Key::BTN_TL => 0x0100,
            Key::BTN_TR => 0x0200,
            Key::BTN_MODE => 0x0400,
            Key::BTN_SOUTH => 0x1000,
            Key::BTN_EAST => 0x2000,
            // X and Y, as on Linux.
            Key::BTN_NORTH => 0x4000,
            Key::BTN_WEST => 0x8000,
            _ => 0,
        };
        if down {
            self.buttons |= bits;
        } else {
            self.buttons &= !bits;
        }
    }

    /// Pushes the stick of `aim`. 1 is all the way, to the right and down.
    pub fn push(&mut self, aim: Aim, (right, down): (f64, f64)) {
        let first = if aim == Aim::LeftStick { 0 } else { 2 };
        self.sticks[first] = (right * STICK).round() as i16;
        self.sticks[first + 1] = (-down * STICK).round() as i16;
    }

    /// As the driver reads them.
    pub fn bytes(&self) -> [u8; 12] {
        let mut bytes = [0; 12];
        bytes[..2].copy_from_slice(&self.buttons.to_le_bytes());
        bytes[2..4].copy_from_slice(&self.triggers);
        for (to, axis) in bytes[4..].as_chunks_mut().0.iter_mut().zip(self.sticks) {
            *to = axis.to_le_bytes();
        }
        bytes
    }
}

/// The driver. The tests have another one.
pub trait Bus {
    /// Sends a request and waits until the driver has done it.
    fn control(&self, code: u32, input: &[u8]) -> io::Result<()>;
}

/// The controller. It is there until this is dropped, or until odial ends in any way.
pub struct Gamepad {
    changes: Sender<Controls>,
    is_ready: Arc<AtomicBool>,
    thread: JoinHandle<()>,
}

impl Gamepad {
    /// Begins to add it, and does not wait for that.
    pub fn add() -> io::Result<Self> {
        Self::add_with(LIMIT, || {
            let path = driver().ok_or_else(|| io::Error::other("the driver is gone"))?;
            // So that a request can be given up.
            let mut options = OpenOptions::new();
            options.read(true).write(true).custom_flags(FILE_FLAG_OVERLAPPED.0);
            Ok(Driver { file: options.open(path)?, limit: LIMIT })
        })
    }

    /// The same with another driver, which is asked again for so long.
    pub fn add_with<B: Bus>(
        limit: Duration,
        open: impl FnOnce() -> io::Result<B> + Send + 'static,
    ) -> io::Result<Self> {
        let (changes, all) = mpsc::channel();
        let is_ready = Arc::new(AtomicBool::new(false));
        let ready = is_ready.clone();
        let run = move || {
            if let Err(error) = open().and_then(|bus| serve(&bus, &all, &ready, limit)) {
                warn!("no controller for radial menus: {error}");
            }
            ready.store(false, Ordering::Relaxed);
        };
        let thread = thread::Builder::new().name("gamepad".into()).spawn(run)?;
        Ok(Self { changes, is_ready, thread })
    }

    /// Whether games can see it by now.
    pub fn is_ready(&self) -> bool {
        self.is_ready.load(Ordering::Relaxed)
    }

    /// Whether it could not be added, or is gone.
    pub fn has_ended(&self) -> bool {
        self.thread.is_finished()
    }

    pub fn set(&self, controls: Controls) {
        // It only fails after the end, which the log has.
        let _ = self.changes.send(controls);
    }
}

/// Lets there be a controller while it is wanted. One that has failed gets another chance, for
/// example after the driver was installed.
pub fn keep(gamepad: &mut Option<Gamepad>, is_wanted: bool, add: impl FnOnce() -> Option<Gamepad>) {
    gamepad.take_if(|gamepad| !is_wanted || gamepad.has_ended());
    if is_wanted && gamepad.is_none() {
        *gamepad = add();
    }
}

/// Adds a controller, passes the changes on, and removes it when no more can come.
fn serve(
    bus: &impl Bus,
    changes: &Receiver<Controls>,
    is_ready: &AtomicBool,
    limit: Duration,
) -> io::Result<()> {
    bus.control(CHECK_VERSION, &message(&[VERSION]))?;
    let number = plug_in(bus)?;
    let result = wait_for(bus, number, changes, limit).and_then(|is_there| {
        if !is_there {
            return Ok(());
        }
        is_ready.store(true, Ordering::Relaxed);
        info!("there is a virtual controller for radial menus");
        pass_on(bus, number, changes, limit)
    });
    let removed = bus.control(UNPLUG, &message(&[number]));
    result.and(removed)
}

/// Says which number the controller has.
fn plug_in(bus: &impl Bus) -> io::Result<u32> {
    let ids = u32::from(PRODUCT) << 16 | u32::from(VENDOR);
    let mut last = io::Error::other("no number is free");
    for number in NUMBERS {
        match bus.control(PLUG_IN, &message(&[number, XBOX_360, ids])) {
            Ok(()) => return Ok(number),
            // It does not work at all. Trying the other numbers would take very long.
            Err(error) if error.raw_os_error() == Some(WAIT_TIMEOUT.0 as i32) => return Err(error),
            Err(error) => last = error,
        }
    }
    Err(last)
}

/// Waits until games can see it. It says no if nobody wants it any more.
fn wait_for(
    bus: &impl Bus,
    number: u32,
    changes: &Receiver<Controls>,
    limit: Duration,
) -> io::Result<bool> {
    let start = Instant::now();
    loop {
        match bus.control(WAIT_READY, &message(&[number])) {
            Ok(()) => return Ok(true),
            // Versions before 1.17 do not know this.
            Err(error) if error.raw_os_error() == Some(ERROR_INVALID_PARAMETER.0 as i32) => {
                return Ok(true);
            }
            Err(error) if start.elapsed() > limit => return Err(error),
            // The driver itself only waits for a second.
            Err(_) => {}
        }
        // Nothing can be held by now.
        if changes.recv_timeout(RETRY_DELAY) == Err(RecvTimeoutError::Disconnected) {
            return Ok(false);
        }
    }
}

/// Sends each change, in order, until nobody wants the controller any more.
fn pass_on(
    bus: &impl Bus,
    number: u32,
    changes: &Receiver<Controls>,
    limit: Duration,
) -> io::Result<()> {
    while let Ok(change) = changes.recv() {
        let mut waiting = VecDeque::from([change]);
        let mut start = Instant::now();
        while let Some(change) = waiting.front() {
            let [a, b, c] = words(change.bytes());
            match bus.control(SUBMIT, &message(&[number, a, b, c])) {
                Ok(()) => {
                    waiting.pop_front();
                    start = Instant::now();
                    continue;
                }
                Err(error) if start.elapsed() > limit => return Err(error),
                // The driver has dropped it, because Windows has not asked for the last one yet.
                Err(_) => {}
            }
            match changes.recv_timeout(RETRY_DELAY) {
                Ok(next) => waiting.push_back(next),
                Err(RecvTimeoutError::Timeout) => {}
                // Without the controller, nothing is held either.
                Err(RecvTimeoutError::Disconnected) => return Ok(()),
            }
        }
    }
    Ok(())
}

/// Every request begins with its length.
fn message(numbers: &[u32]) -> Vec<u8> {
    let length = (numbers.len() as u32 + 1) * 4;
    [&[length], numbers].concat().iter().flat_map(|number| number.to_le_bytes()).collect()
}

fn words(bytes: [u8; 12]) -> [u32; 3] {
    [0, 4, 8].map(|at| u32::from_le_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]]))
}

/// Whether the driver is installed and running.
pub fn has_driver() -> bool {
    driver().is_some()
}

/// The path of the driver.
fn driver() -> Option<String> {
    let which = CM_GET_DEVICE_INTERFACE_LIST_PRESENT;
    let mut length = 0;
    // SAFETY: only the length is written.
    let result = unsafe {
        CM_Get_Device_Interface_List_SizeW(&mut length, &INTERFACE, PCWSTR::null(), which)
    };
    if result != CR_SUCCESS {
        return None;
    }
    let mut list = vec![0; length as usize];
    // SAFETY: the list has the length that Windows gets.
    let result =
        unsafe { CM_Get_Device_Interface_ListW(&INTERFACE, PCWSTR::null(), &mut list, which) };
    // The paths end with a zero each. An empty one ends the list.
    let first = list.split(|&letter| letter == 0).next()?;
    (result == CR_SUCCESS && !first.is_empty()).then(|| String::from_utf16_lossy(first))
}

/// The real one.
pub struct Driver {
    /// Opened with `FILE_FLAG_OVERLAPPED`.
    pub file: File,
    /// How long a request may take.
    pub limit: Duration,
}

/// With the number that Windows has for it, and not as `windows` packs it.
fn plain(error: windows::core::Error) -> io::Error {
    match WIN32_ERROR::from_error(&error) {
        Some(number) => io::Error::from_raw_os_error(number.0 as i32),
        None => error.into(),
    }
}

impl Bus for Driver {
    fn control(&self, code: u32, input: &[u8]) -> io::Result<()> {
        let driver = HANDLE(self.file.as_raw_handle());
        let mut done = 0;
        // SAFETY: the event is new, and only closed by its owner. The driver is open. It uses
        // `input` and `request` until the request has ended, and this waits for that in any case.
        unsafe {
            let event = Owned::new(CreateEventW(None, true, false, PCWSTR::null())?);
            let mut request = OVERLAPPED { hEvent: *event, ..Default::default() };
            let (from, length) = (Some(input.as_ptr().cast()), input.len() as u32);
            let started =
                DeviceIoControl(driver, code, from, length, None, 0, None, Some(&mut request));
            match started {
                Err(error) if error.code() != ERROR_IO_PENDING.to_hresult() => {
                    return Err(plain(error));
                }
                _ => {}
            }
            let limit = self.limit.as_millis() as u32;
            let result = GetOverlappedResultEx(driver, &request, &mut done, limit, false);
            if let Err(error) = result {
                // It has failed, or it is still going on.
                if CancelIoEx(driver, Some(&request)).is_ok() {
                    let _ = GetOverlappedResult(driver, &request, &mut done, true);
                }
                return Err(plain(error));
            }
        }
        Ok(())
    }
}
