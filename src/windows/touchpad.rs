//! Finds the touchpad and follows the touches on it, with Raw Input. That gives a copy of all
//! reports, whichever program is active, and takes nothing from Windows.

use std::ffi::c_void;
use std::mem::{self, offset_of};
use std::time::Duration;
use std::{io, slice};

use tokio::sync::mpsc;
use tracing::debug;
use windows::Win32::Foundation::{ERROR_INSUFFICIENT_BUFFER, GetLastError, HANDLE, HWND, LPARAM};
use windows::Win32::System::SystemInformation::GetTickCount;
use windows::Win32::UI::Input::{
    GetRawInputData, GetRawInputDeviceInfoW, GetRawInputDeviceList, HRAWINPUT, RAWHID, RAWINPUT,
    RAWINPUTDEVICE, RAWINPUTDEVICE_FLAGS, RAWINPUTDEVICELIST, RAWINPUTHEADER, RID_DEVICE_INFO,
    RID_INPUT, RIDEV_DEVNOTIFY, RIDEV_INPUTSINK, RIDEV_REMOVE, RIDI_DEVICEINFO, RIDI_DEVICENAME,
    RIDI_PREPARSEDDATA, RIM_TYPEHID, RegisterRawInputDevices,
};
use windows::Win32::UI::WindowsAndMessaging::{
    GIDC_REMOVAL, GetMessageTime, KillTimer, SetTimer, WM_INPUT, WM_INPUT_DEVICE_CHANGE, WM_TIMER,
};

use super::messages::{Kind, Message, MessageThread};
use super::reports::{DIGITIZER, Description, TOUCHPAD};
use crate::contacts::Fingers;
use crate::daemon::Touches;
use crate::touch::{Point, Touch, is_from_asus};

/// Touches that waited longer were made while odial did not run.
const MAX_AGE: Duration = Duration::from_secs(1);
/// A finger that rests still makes reports, on the PX13 about every 4 ms. So without one for this
/// long none is down, even if nobody told of the lift. That happens when a program of the
/// administrator comes to the front.
const SILENCE: Duration = Duration::from_millis(250);
const SILENCE_TIMER: usize = 1;

/// A device that sends reports, such as a touchpad.
#[derive(Debug, Clone, PartialEq)]
pub struct Device {
    /// What Raw Input calls it as long as it is there. Not a `HANDLE`, so that other threads can
    /// use it too.
    pub handle: isize,
    /// For opening it, such as `\\?\HID#ASCF1A03&Col02#…`. The part after `HID#` is its id.
    pub path: String,
    pub vendor: u16,
    pub product: u16,
    /// What it is, by the tables of the HID standard.
    pub page: u16,
    pub usage: u16,
}

/// All devices that Raw Input has reports of.
pub fn list() -> io::Result<Vec<Device>> {
    let size = size_of::<RAWINPUTDEVICELIST>() as u32;
    let list = loop {
        let mut count = 0;
        // SAFETY: without a list, only the count is written.
        unsafe { GetRawInputDeviceList(None, &mut count, size) };
        let mut list = vec![RAWINPUTDEVICELIST::default(); count as usize];
        // SAFETY: the list has room for `count` devices.
        let found = unsafe { GetRawInputDeviceList(Some(list.as_mut_ptr()), &mut count, size) };
        if found != u32::MAX {
            list.truncate(found as usize);
            break list;
        }
        // SAFETY: always allowed. This error means that a device has come in between.
        if unsafe { GetLastError() } != ERROR_INSUFFICIENT_BUFFER {
            return Err(io::Error::last_os_error());
        }
    };
    let devices = list.iter().filter(|entry| entry.dwType == RIM_TYPEHID);
    // Devices can disappear while we look, so skip what cannot be read.
    Ok(devices.filter_map(|entry| Device::read(entry.hDevice)).collect())
}

/// Looks for the touchpad of an ASUS laptop. Touchscreens and mice have another usage.
pub fn choose(devices: Vec<Device>) -> Option<Device> {
    devices.into_iter().find(|device| {
        let id = device.path.split('#').nth(1).unwrap_or_default().to_uppercase();
        (device.page, device.usage) == (DIGITIZER, TOUCHPAD) && is_from_asus(&id)
    })
}

impl Device {
    fn read(handle: HANDLE) -> Option<Self> {
        let mut info = RID_DEVICE_INFO::default();
        let mut size = size_of::<RID_DEVICE_INFO>() as u32;
        info.cbSize = size;
        // SAFETY: `info` has the size that is given.
        let result = unsafe {
            let to = Some((&raw mut info).cast());
            GetRawInputDeviceInfoW(Some(handle), RIDI_DEVICEINFO, to, &mut size)
        };
        if result == u32::MAX || info.dwType != RIM_TYPEHID {
            return None;
        }
        // SAFETY: the type says that it is this one.
        let hid = unsafe { info.Anonymous.hid };

        let mut length = 0;
        // SAFETY: without a buffer, only the length is written, here in letters.
        unsafe { GetRawInputDeviceInfoW(Some(handle), RIDI_DEVICENAME, None, &mut length) };
        let mut path = vec![0_u16; length as usize];
        // SAFETY: the buffer has room for that many letters.
        let result = unsafe {
            let to = Some(path.as_mut_ptr().cast());
            GetRawInputDeviceInfoW(Some(handle), RIDI_DEVICENAME, to, &mut length)
        };
        if result == u32::MAX {
            return None;
        }
        Some(Self {
            handle: handle.0 as isize,
            path: String::from_utf16_lossy(&path).trim_end_matches('\0').to_owned(),
            vendor: hid.dwVendorId as u16,
            product: hid.dwProductId as u16,
            page: hid.usUsagePage,
            usage: hid.usUsage,
        })
    }

    /// Whether it is still connected, and the same one.
    fn is_there(&self) -> bool {
        Self::read(HANDLE(self.handle as *mut c_void)).as_ref() == Some(self)
    }

    /// What Windows knows about its reports, for `Description`.
    pub fn description(&self) -> io::Result<Vec<u8>> {
        let device = Some(HANDLE(self.handle as *mut c_void));
        let mut length = 0;
        // SAFETY: without a buffer, only the length is written.
        unsafe { GetRawInputDeviceInfoW(device, RIDI_PREPARSEDDATA, None, &mut length) };
        let mut data = vec![0_u8; length as usize];
        // SAFETY: the buffer has room for that many bytes.
        let result = unsafe {
            let to = Some(data.as_mut_ptr().cast());
            GetRawInputDeviceInfoW(device, RIDI_PREPARSEDDATA, to, &mut length)
        };
        if result == u32::MAX { Err(io::Error::last_os_error()) } else { Ok(data) }
    }
}

/// The clock that messages have their time from, in milliseconds.
fn now() -> u32 {
    // SAFETY: always allowed.
    unsafe { GetTickCount() }
}

/// Whether a message was sent too long before `now`. Both are milliseconds of the clock that
/// starts again after 49.7 days.
pub fn is_outdated(sent: i32, now: u32) -> bool {
    // Signed, because the message can also be a little newer than `now`.
    let age = now.wrapping_sub(sent as u32) as i32;
    age > MAX_AGE.as_millis() as i32
}

/// What a message about touches has.
#[derive(Debug, Clone)]
pub struct Input {
    /// `handle` of the device that it is from.
    pub device: isize,
    /// One or more reports.
    pub data: Vec<u8>,
    /// How long each of them is.
    pub size: usize,
}

/// Gets it for the `lparam` of the `WM_INPUT` that is being handled.
pub fn input(message: LPARAM) -> Option<Input> {
    let input = HRAWINPUT(message.0 as *mut c_void);
    let header = size_of::<RAWINPUTHEADER>() as u32;
    let mut length = 0;
    // SAFETY: without a buffer, only the length is written.
    unsafe { GetRawInputData(input, RID_INPUT, None, &mut length, header) };
    // Never too small for the structure, and not bytes, because of the alignment.
    let mut buffer = vec![0_u64; (length as usize).max(size_of::<RAWINPUT>()).div_ceil(8)];
    // SAFETY: the buffer has room for that many bytes.
    let read = unsafe {
        let to = Some(buffer.as_mut_ptr().cast());
        GetRawInputData(input, RID_INPUT, to, &mut length, header)
    };
    if read == u32::MAX || read == 0 {
        return None;
    }
    // SAFETY: the buffer is large enough and aligned for it, and every number is allowed there.
    let input = unsafe { &*buffer.as_ptr().cast::<RAWINPUT>() };
    if input.header.dwType != RIM_TYPEHID.0 {
        return None;
    }
    // SAFETY: the type says that it is this one.
    let hid = unsafe { &input.data.hid };
    let size = hid.dwSizeHid as usize;
    let start = offset_of!(RAWINPUT, data) + offset_of!(RAWHID, bRawData);
    let end = start.checked_add(size.checked_mul(hid.dwCount as usize)?)?;
    // SAFETY: these are the bytes of the buffer.
    let bytes = unsafe { slice::from_raw_parts(buffer.as_ptr().cast::<u8>(), read as usize) };
    let device = input.header.hDevice.0 as isize;
    Some(Input { device, data: bytes.get(start..end)?.to_vec(), size })
}

/// Follows one finger through the reports of a touchpad.
pub struct Reading {
    description: Description,
    fingers: Fingers,
}

impl Reading {
    pub fn new(description: Description) -> Self {
        Self { description, fingers: Fingers::new() }
    }

    /// `data` has reports of this `size`. If they are outdated, or one of them cannot be read,
    /// the fingers may be others now.
    pub fn read(&mut self, data: &[u8], size: usize, is_outdated: bool) -> Vec<Touch> {
        if is_outdated {
            return self.fingers.lose().into_iter().collect();
        }
        let mut touches = Vec::new();
        for bytes in data.chunks(size.max(1)) {
            match self.description.read(bytes) {
                Some(report) => touches.extend(self.fingers.report(report)),
                None => touches.extend(self.fingers.lose()),
            }
        }
        touches
    }

    /// No report has come for `SILENCE`.
    pub fn silence(&mut self) -> Vec<Touch> {
        self.fingers.silence().into_iter().collect()
    }
}

/// Leaves out touches that waited too long for the dial, because it did not run or was busy.
#[derive(Debug, Default)]
pub struct Backlog {
    /// Whether the dial has the start of a touch, and not yet its end.
    is_down: bool,
}

impl Backlog {
    /// Outdated touches only end the one that the dial has. What follows is left out until the
    /// next start.
    pub fn take(&mut self, touches: Vec<Touch>, are_outdated: bool) -> Vec<Touch> {
        if are_outdated {
            let was_down = mem::take(&mut self.is_down);
            return was_down.then_some(Touch::Cancel).into_iter().collect();
        }
        let mut belongs_to_a_start = |touch: &Touch| {
            let was_down = self.is_down;
            self.is_down = match touch {
                Touch::Down(_) => true,
                Touch::Move(_) => was_down,
                Touch::Up | Touch::Cancel => false,
            };
            was_down || self.is_down
        };
        touches.into_iter().filter(|touch| belongs_to_a_start(touch)).collect()
    }
}

/// Touches with the time of the message that they are from, or an error for good.
type Sent = io::Result<(i32, Vec<Touch>)>;

/// Reads touches from the real touchpad, without keeping them from Windows. Only one can do that
/// in a program at a time: Windows sends the reports to the window that has asked last.
pub struct TouchReader {
    touches: mpsc::UnboundedReceiver<Sent>,
    backlog: Backlog,
    far_corner: Point,
    thread: MessageThread,
}

impl TouchReader {
    /// Calls `before` when a finger lands, and only then passes the touch on.
    pub fn new(
        touchpad: &Device,
        description: Description,
        before: impl FnMut() + Send + 'static,
    ) -> io::Result<Self> {
        let reader = Self::with_source(touchpad, description, input, before)?;
        // From now on Windows tells of its removal, but not of one before.
        if touchpad.is_there() { Ok(reader) } else { Err(gone()) }
    }

    /// Reads the messages with `source`, so that tests can make them.
    pub fn with_source(
        touchpad: &Device,
        description: Description,
        mut source: impl FnMut(LPARAM) -> Option<Input> + Send + 'static,
        before: impl FnMut() + Send + 'static,
    ) -> io::Result<Self> {
        let far_corner = description.far_corner();
        let (sender, touches) = mpsc::unbounded_channel();
        let device = touchpad.handle;
        let setup = move |window| {
            let registration = Registration::new(window)?;
            // Without a report, nobody touches it at the start.
            wait_for_silence(window);
            let reading = Reading::new(description);
            Ok(Listener {
                device,
                reading,
                before: Box::new(before),
                touches: Some(sender),
                _registration: registration,
            })
        };
        let handle = move |listener: &mut Listener, message: Message| {
            match message.id {
                WM_INPUT => {
                    if let Some(input) = source(message.lparam) {
                        listener.read(message.window, &input);
                    }
                }
                WM_TIMER if message.wparam.0 == SILENCE_TIMER => listener.silence(message.window),
                WM_INPUT_DEVICE_CHANGE if message.wparam.0 == GIDC_REMOVAL as usize => {
                    listener.lose(message.lparam.0);
                }
                _ => {}
            }
            // Windows has to clean up after a `WM_INPUT`.
            None
        };
        let thread = MessageThread::start("touchpad", Kind::MessageOnly, setup, handle)?;
        Ok(Self { touches, backlog: Backlog::default(), far_corner, thread })
    }

    /// The window that gets the messages.
    pub fn window(&self) -> HWND {
        self.thread.window()
    }

    /// The largest position, at the bottom right.
    pub fn far_corner(&self) -> Point {
        self.far_corner
    }
}

impl Touches for TouchReader {
    /// After an error the current touch is lost without a `Touch::Cancel`, and there are only
    /// errors. Shut the dial down and open a new reader.
    async fn next(&mut self) -> io::Result<Vec<Touch>> {
        loop {
            let (sent, touches) = self.touches.recv().await.unwrap_or_else(|| Err(gone()))?;
            let touches = self.backlog.take(touches, is_outdated(sent, now()));
            if !touches.is_empty() {
                return Ok(touches);
            }
        }
    }
}

fn gone() -> io::Error {
    io::Error::new(io::ErrorKind::NotConnected, "the touchpad is gone")
}

/// What the thread of a `TouchReader` has.
struct Listener {
    device: isize,
    reading: Reading,
    /// See `TouchReader::new`.
    before: Box<dyn FnMut()>,
    /// Nothing after an error.
    touches: Option<mpsc::UnboundedSender<Sent>>,
    _registration: Registration,
}

impl Listener {
    fn read(&mut self, window: HWND, input: &Input) {
        // Without a report it says nothing about the fingers, so the silence goes on.
        if input.device != self.device || input.data.is_empty() {
            return;
        }
        // SAFETY: always allowed. It is about the message that this thread has taken last.
        let sent = unsafe { GetMessageTime() };
        let touches = self.reading.read(&input.data, input.size, is_outdated(sent, now()));
        self.send(sent, touches);
        wait_for_silence(window);
    }

    fn silence(&mut self, window: HWND) {
        // SAFETY: the timer belongs to this window. It would go on otherwise.
        if let Err(error) = unsafe { KillTimer(Some(window), SILENCE_TIMER) } {
            debug!("cannot stop the timer of the touchpad: {error}");
        }
        let touches = self.reading.silence();
        self.send(now() as i32, touches);
    }

    fn send(&mut self, sent: i32, touches: Vec<Touch>) {
        if touches.iter().any(|touch| matches!(touch, Touch::Down(_))) {
            (self.before)();
        }
        if let Some(sender) = self.touches.as_ref().filter(|_| !touches.is_empty()) {
            // The reader is just being dropped if nobody takes them.
            let _ = sender.send(Ok((sent, touches)));
        }
    }

    /// Windows has removed this device.
    fn lose(&mut self, device: isize) {
        if device == self.device
            && let Some(sender) = self.touches.take()
        {
            let _ = sender.send(Err(gone()));
        }
    }
}

/// Starts to wait anew. `WM_TIMER` only comes when no other message waits, so a busy computer
/// does not look like silence.
fn wait_for_silence(window: HWND) {
    // SAFETY: the window belongs to this thread, and there is no function to call.
    if unsafe { SetTimer(Some(window), SILENCE_TIMER, SILENCE.as_millis() as u32, None) } == 0 {
        debug!("no timer for the touchpad: {}", io::Error::last_os_error());
    }
}

/// Asks Windows for the reports of all touchpads as long as it exists.
struct Registration;

impl Registration {
    fn new(window: HWND) -> io::Result<Self> {
        register(RIDEV_INPUTSINK | RIDEV_DEVNOTIFY, window)?;
        Ok(Self)
    }
}

impl Drop for Registration {
    fn drop(&mut self) {
        // It wants no window for that.
        if let Err(error) = register(RIDEV_REMOVE, HWND::default()) {
            debug!("cannot stop the reports of the touchpad: {error}");
        }
    }
}

fn register(flags: RAWINPUTDEVICE_FLAGS, window: HWND) -> io::Result<()> {
    let devices = [RAWINPUTDEVICE {
        usUsagePage: DIGITIZER,
        usUsage: TOUCHPAD,
        dwFlags: flags,
        hwndTarget: window,
    }];
    // SAFETY: the size is the one of the structure, and the window belongs to this thread.
    Ok(unsafe { RegisterRawInputDevices(&devices, size_of::<RAWINPUTDEVICE>() as u32) }?)
}
