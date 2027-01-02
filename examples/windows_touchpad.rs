//! Tries what odial needs from a ProArt touchpad on Windows, with somebody's finger on it.
//!
//! `cargo run --example windows_touchpad -- MODE [SECONDS]`, with one of these modes:
//!
//! - `light` switches the light of the dial on and off, with both lengths that a report can have.
//! - `watch` prints touches, and what a mouse hook sees meanwhile.
//! - `hold` does the same, and the pointer stands still while a finger from the dial is down.
//! - `record` is like `watch`, and also prints when the driver of ASUS switches its own dial.
//! - `taps` is for how long the click of a tap takes, and whether a hook is there in time: it
//!   sets a new one when the first finger lands. It prints all presses and the first movement,
//!   how far the pointer had moved by then, and the time since the finger landed and left.
//!
//! Without a number, they end after 20 seconds.

#[cfg(target_os = "windows")]
fn main() -> anyhow::Result<()> {
    on_windows::main()
}

#[cfg(not(target_os = "windows"))]
fn main() {
    println!("This example is only for Windows.");
}

#[cfg(target_os = "windows")]
mod on_windows {
    use std::collections::BTreeMap;
    use std::ffi::c_void;
    use std::fs::OpenOptions;
    use std::os::windows::io::AsRawHandle;
    use std::sync::LazyLock;
    use std::sync::atomic::{AtomicBool, AtomicI32, AtomicU32, Ordering::Relaxed};
    use std::thread::sleep;
    use std::time::{Duration, Instant};
    use std::{io, slice};

    use anyhow::{Context, bail};
    use odial::config::{Config, Layout};
    use odial::light;
    use odial::windows::messages::{Kind, Message, MessageThread};
    use windows::Win32::Devices::HumanInterfaceDevice::{
        HIDP_CAPS, HIDP_VALUE_CAPS, HidD_SetFeature, HidP_GetCaps, HidP_GetUsageValue,
        HidP_GetUsages, HidP_GetValueCaps, HidP_Input, PHIDP_PREPARSED_DATA,
    };
    use windows::Win32::Foundation::{HANDLE, HWND, LPARAM, LRESULT, POINT, WPARAM};
    use windows::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows::Win32::System::Registry::{HKEY_LOCAL_MACHINE, RRF_RT_REG_DWORD, RegGetValueW};
    use windows::Win32::UI::Input::{
        GetRawInputData, GetRawInputDeviceInfoW, GetRawInputDeviceList, HRAWINPUT, RAWINPUT,
        RAWINPUTDEVICE, RAWINPUTDEVICELIST, RAWINPUTHEADER, RID_DEVICE_INFO, RID_INPUT,
        RIDEV_INPUTSINK, RIDI_DEVICEINFO, RIDI_DEVICENAME, RIDI_PREPARSEDDATA, RIM_TYPEHID,
        RegisterRawInputDevices,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        CallNextHookEx, GetCursorPos, HC_ACTION, HHOOK, MSLLHOOKSTRUCT, SetWindowsHookExW,
        UnhookWindowsHookEx, WH_MOUSE_LL, WM_INPUT, WM_MOUSEMOVE,
    };
    use windows::core::h;

    /// From the tables of the HID standard: pages, and what is on them.
    const GENERIC: u16 = 0x01;
    const X: u16 = 0x30;
    const Y: u16 = 0x31;
    const DIGITIZER: u16 = 0x0d;
    const TOUCHPAD: u16 = 0x05;
    const TIP: u16 = 0x42;
    const CONFIDENCE: u16 = 0x47;
    const CONTACT_ID: u16 = 0x51;
    const CONTACT_COUNT: u16 = 0x54;

    /// For the hook, which gets no data of its own.
    static HOLD: AtomicBool = AtomicBool::new(false);
    static MOVES: AtomicU32 = AtomicU32::new(0);
    static STOPPED: AtomicU32 = AtomicU32::new(0);
    /// For `taps`: when a finger landed first and left last, in milliseconds since the start,
    /// and where the pointer was when it landed.
    static TAPS: AtomicBool = AtomicBool::new(false);
    static START: LazyLock<Instant> = LazyLock::new(Instant::now);
    static LANDED: AtomicU32 = AtomicU32::new(0);
    static LEFT: AtomicU32 = AtomicU32::new(0);
    static POINTER: [AtomicI32; 2] = [AtomicI32::new(0), AtomicI32::new(0)];

    pub fn main() -> anyhow::Result<()> {
        let arguments: Vec<String> = std::env::args().skip(1).collect();
        let seconds = arguments.get(1).map_or(Ok(20), |text| text.parse());
        let end = Instant::now() + Duration::from_secs(seconds.context("not a number of seconds")?);
        let touchpad = Touchpad::find()?.context("no touchpad found")?;
        let Touchpad { vendor, product, path, .. } = &touchpad;
        let most = touchpad.contacts.len();
        println!("touchpad {vendor:04x}:{product:04x} for {most} fingers, at {path}");
        match arguments.first().map(String::as_str) {
            Some("light") => switch_light(path)?,
            Some("watch") => watch(touchpad, false, end, || {})?,
            Some("hold") => watch(touchpad, true, end, || {})?,
            Some("record") => {
                let mut last = None;
                watch(touchpad, false, end, move || {
                    let state = dial_of_asus();
                    if last.replace(state) != Some(state) {
                        println!("the dial in the driver of ASUS: {state:?}");
                    }
                })?;
            }
            Some("taps") => {
                TAPS.store(true, Relaxed);
                watch(touchpad, false, end, || {})?;
            }
            _ => bail!("which mode? light, watch, hold, record or taps"),
        }
        Ok(())
    }

    /// Runs `now_and_then` until the end.
    fn watch(
        touchpad: Touchpad,
        may_hold: bool,
        end: Instant,
        mut now_and_then: impl FnMut(),
    ) -> anyhow::Result<()> {
        let setup = move |window| {
            touchpad.listen(window)?;
            Ok(Fingers { touchpad, may_hold, down: BTreeMap::new(), hook: Hook::new()? })
        };
        let handle = |fingers: &mut Fingers, message: Message| {
            if message.id == WM_INPUT {
                fingers.read(message.lparam);
            }
            None
        };
        let _thread = MessageThread::start("touchpad", Kind::MessageOnly, setup, handle)?;
        println!("watching");
        while Instant::now() < end {
            now_and_then();
            sleep(Duration::from_millis(200));
        }
        Ok(())
    }

    fn switch_light(path: &str) -> anyhow::Result<()> {
        // Windows has the touchpad open for reading, and lets nobody else do that.
        let file = OpenOptions::new().write(true).open(path).context("cannot open it")?;
        for length in [5, 257] {
            for on in [true, false] {
                for report in light::reports(on) {
                    let mut padded = report.to_vec();
                    padded.resize(length, 0);
                    // SAFETY: the file is open, and the length is that of the buffer.
                    let done = unsafe {
                        let file = HANDLE(file.as_raw_handle());
                        HidD_SetFeature(file, padded.as_ptr().cast(), length as u32) != 0
                    };
                    let error = io::Error::last_os_error();
                    let result = if done { "works".into() } else { format!("fails: {error}") };
                    println!("on: {on}, {length} bytes, command {:#04x} {result}", report[3]);
                }
                sleep(Duration::from_secs(3));
            }
        }
        Ok(())
    }

    /// Whether the dial that is in the driver of ASUS is on, if there is that driver.
    fn dial_of_asus() -> Option<bool> {
        let key = h!(r"SYSTEM\CurrentControlSet\Services\AsusDialPadDrv\Parameters\AlgoParameters");
        let (mut value, mut size) = (0_u32, size_of::<u32>() as u32);
        let result = unsafe {
            // SAFETY: only a number of the size that is given is written.
            let to = Some((&raw mut value).cast());
            let (name, kind) = (h!("DIAL_PARAM_07"), RRF_RT_REG_DWORD);
            RegGetValueW(HKEY_LOCAL_MACHINE, key, name, kind, None, to, Some(&mut size))
        };
        result.is_ok().then_some(value != 0)
    }

    struct Touchpad {
        device: HANDLE,
        path: String,
        vendor: u16,
        product: u16,
        layout: Option<Layout>,
        /// How to read its reports, in a format that only Windows knows.
        description: Vec<u64>,
        /// The parts of a report that have one contact each.
        contacts: Vec<u16>,
    }

    // SAFETY: the handle is a number that Windows accepts on every thread.
    unsafe impl Send for Touchpad {}

    impl Touchpad {
        fn find() -> anyhow::Result<Option<Self>> {
            let size = size_of::<RAWINPUTDEVICELIST>() as u32;
            let mut count = 0;
            // SAFETY: without a list, only the count is written.
            unsafe { GetRawInputDeviceList(None, &mut count, size) };
            let mut list = vec![RAWINPUTDEVICELIST::default(); count as usize];
            // SAFETY: the list has room for `count` devices.
            let found = unsafe { GetRawInputDeviceList(Some(list.as_mut_ptr()), &mut count, size) };
            if found == u32::MAX {
                return Err(io::Error::last_os_error().into());
            }
            for device in list.iter().take(found as usize).map(|entry| entry.hDevice) {
                let mut info = RID_DEVICE_INFO::default();
                let mut size = size_of::<RID_DEVICE_INFO>() as u32;
                info.cbSize = size;
                // SAFETY: `info` has the size that is given.
                unsafe {
                    let to = Some((&raw mut info).cast());
                    GetRawInputDeviceInfoW(Some(device), RIDI_DEVICEINFO, to, &mut size)
                };
                if info.dwType != RIM_TYPEHID {
                    continue;
                }
                // SAFETY: the type says that it is this one.
                let hid = unsafe { info.Anonymous.hid };
                if (hid.usUsagePage, hid.usUsage) == (DIGITIZER, TOUCHPAD) {
                    let id = (hid.dwVendorId as u16, hid.dwProductId as u16);
                    return Self::new(device, id).map(Some);
                }
            }
            Ok(None)
        }

        fn new(device: HANDLE, (vendor, product): (u16, u16)) -> anyhow::Result<Self> {
            let mut length = 0;
            // SAFETY: without a buffer, only the length is written, here in letters.
            unsafe { GetRawInputDeviceInfoW(Some(device), RIDI_DEVICENAME, None, &mut length) };
            let mut path = vec![0_u16; length as usize];
            // SAFETY: the buffer has room for that many letters.
            unsafe {
                let to = Some(path.as_mut_ptr().cast());
                GetRawInputDeviceInfoW(Some(device), RIDI_DEVICENAME, to, &mut length)
            };
            let path = String::from_utf16_lossy(&path).trim_end_matches('\0').to_owned();

            let mut length = 0;
            // SAFETY: as above, but in bytes.
            unsafe { GetRawInputDeviceInfoW(Some(device), RIDI_PREPARSEDDATA, None, &mut length) };
            let mut description = vec![0_u64; (length as usize).div_ceil(8)];
            // SAFETY: the buffer has room for that many bytes.
            unsafe {
                let to = Some(description.as_mut_ptr().cast());
                GetRawInputDeviceInfoW(Some(device), RIDI_PREPARSEDDATA, to, &mut length)
            };
            let layout = Config::parse("")?.layout_for(vendor, product, true);
            let contacts = contacts_in(&description).context("cannot read its description")?;
            Ok(Self { device, path, vendor, product, layout, description, contacts })
        }

        /// Asks for a copy of all reports, whichever program is active.
        fn listen(&self, window: HWND) -> io::Result<()> {
            let device = RAWINPUTDEVICE {
                usUsagePage: DIGITIZER,
                usUsage: TOUCHPAD,
                dwFlags: RIDEV_INPUTSINK,
                hwndTarget: window,
            };
            // SAFETY: the window exists, and belongs to this thread.
            unsafe { RegisterRawInputDevices(&[device], size_of::<RAWINPUTDEVICE>() as u32) }?;
            Ok(())
        }

        fn is_on_dial(&self, x: u32, y: u32) -> bool {
            self.layout.is_some_and(|layout| {
                let (x, y) = (f64::from(x) - layout.center_x, f64::from(y) - layout.center_y);
                x.hypot(y) <= layout.diameter / 2.0
            })
        }

        fn value(&self, page: u16, part: u16, usage: u16, report: &[u8]) -> Option<u32> {
            let (mut value, how) = (0, described(&self.description));
            // SAFETY: the description is the one of this touchpad, and lives long enough.
            let result = unsafe {
                HidP_GetUsageValue(HidP_Input, page, Some(part), usage, &mut value, how, report)
            };
            result.is_ok().then_some(value)
        }

        /// The fingers on the touchpad: number, position, and whether Windows takes it as meant.
        fn fingers(&self, report: &mut [u8]) -> Vec<(u32, (u32, u32), bool)> {
            let count = self.value(DIGITIZER, 0, CONTACT_COUNT, report).unwrap_or(0) as usize;
            let mut fingers = Vec::new();
            for part in self.contacts.iter().copied().take(count) {
                let mut states = [0_u16; 8];
                let (mut length, how) = (states.len() as u32, described(&self.description));
                // SAFETY: as in `value`, and `states` has the length that is given.
                let result = unsafe {
                    let to = states.as_mut_ptr();
                    HidP_GetUsages(HidP_Input, DIGITIZER, Some(part), to, &mut length, how, report)
                };
                let states = if result.is_ok() { &states[..length as usize] } else { &[] };
                let value = |page, usage| self.value(page, part, usage, report);
                if states.contains(&TIP)
                    && let Some(id) = value(DIGITIZER, CONTACT_ID)
                    && let (Some(x), Some(y)) = (value(GENERIC, X), value(GENERIC, Y))
                {
                    fingers.push((id, (x, y), states.contains(&CONFIDENCE)));
                }
            }
            fingers
        }
    }

    fn described(description: &[u64]) -> PHIDP_PREPARSED_DATA {
        PHIDP_PREPARSED_DATA(description.as_ptr() as isize)
    }

    fn contacts_in(description: &[u64]) -> io::Result<Vec<u16>> {
        let how = described(description);
        let mut sizes = HIDP_CAPS::default();
        // SAFETY: the description comes from Windows, and lives long enough.
        unsafe { HidP_GetCaps(how, &mut sizes) }.ok()?;
        let mut count = sizes.NumberInputValueCaps;
        let mut values = vec![HIDP_VALUE_CAPS::default(); usize::from(count)];
        // SAFETY: the list has room for `count` values.
        unsafe { HidP_GetValueCaps(HidP_Input, values.as_mut_ptr(), &mut count, how) }.ok()?;
        let has_id = |value: &&HIDP_VALUE_CAPS| {
            // SAFETY: a value that is no range has this one.
            let usage = || unsafe { value.Anonymous.NotRange.Usage };
            value.UsagePage == DIGITIZER && value.IsRange == 0 && usage() == CONTACT_ID
        };
        Ok(values.iter().filter(has_id).map(|value| value.LinkCollection).collect())
    }

    /// Follows the fingers on the touchpad.
    struct Fingers {
        touchpad: Touchpad,
        may_hold: bool,
        /// All positions of each finger that is down.
        down: BTreeMap<u32, Vec<(u32, u32)>>,
        hook: Hook,
    }

    impl Fingers {
        /// `input` is from a `WM_INPUT`.
        fn read(&mut self, input: LPARAM) {
            let input = HRAWINPUT(input.0 as *mut c_void);
            let header = size_of::<RAWINPUTHEADER>() as u32;
            let mut length = 0;
            // SAFETY: without a buffer, only the length is written.
            unsafe { GetRawInputData(input, RID_INPUT, None, &mut length, header) };
            let mut buffer = vec![0_u64; (length as usize).div_ceil(8)];
            // SAFETY: the buffer has room for that many bytes.
            let read = unsafe {
                let to = Some(buffer.as_mut_ptr().cast());
                GetRawInputData(input, RID_INPUT, to, &mut length, header)
            };
            if read != length || (length as usize) < size_of::<RAWINPUT>() {
                return;
            }
            // SAFETY: Windows has filled in one, and the buffer has the right alignment.
            let input = unsafe { &*buffer.as_ptr().cast::<RAWINPUT>() };
            if input.header.hDevice != self.touchpad.device {
                return;
            }
            // SAFETY: a touchpad sends reports of this kind, and says how long they are.
            let (size, reports) = unsafe {
                let hid = &input.data.hid;
                let size = hid.dwSizeHid as usize;
                let first = (&raw const hid.bRawData).cast::<u8>();
                let end = buffer.as_ptr().cast::<u8>().add(length as usize);
                let room = end.offset_from(first) as usize;
                (size, slice::from_raw_parts(first, room.min(size * hid.dwCount as usize)))
            };
            for report in reports.chunks_exact(size.max(1)) {
                self.follow(&mut report.to_vec());
            }
        }

        fn follow(&mut self, report: &mut [u8]) {
            let fingers = self.touchpad.fingers(report);
            for (id, (x, y), is_meant) in &fingers {
                if self.down.is_empty() {
                    let on_dial = self.touchpad.is_on_dial(*x, *y);
                    HOLD.store(self.may_hold && on_dial, Relaxed);
                    MOVES.store(0, Relaxed);
                    STOPPED.store(0, Relaxed);
                    if TAPS.load(Relaxed) {
                        let at = pointer();
                        POINTER[0].store(at.x, Relaxed);
                        POINTER[1].store(at.y, Relaxed);
                        LANDED.store(now(), Relaxed);
                        match Hook::new() {
                            Ok(hook) => self.hook = hook,
                            Err(error) => println!("no new hook: {error}"),
                        }
                    }
                    println!("the first finger, on the dial: {on_dial}");
                }
                let positions = self.down.entry(*id).or_default();
                if positions.is_empty() {
                    println!("finger {id} down at {x},{y}, meant: {is_meant}");
                }
                positions.push((*x, *y));
            }
            self.down.retain(|id, positions| {
                let stays = fingers.iter().any(|(other, ..)| other == id);
                if !stays {
                    let range = |along: fn(&(u32, u32)) -> u32| {
                        let all = || positions.iter().map(along);
                        (all().min().unwrap_or(0), all().max().unwrap_or(0))
                    };
                    let (x, y, count) = (range(|at| at.0), range(|at| at.1), positions.len());
                    let (moves, stopped) = (MOVES.load(Relaxed), STOPPED.load(Relaxed));
                    println!(
                        "finger {id} up, x {x:?}, y {y:?}, {count} positions; {moves} movements of \
                         the pointer, {stopped} events stopped"
                    );
                }
                stays
            });
            if self.down.is_empty() {
                HOLD.store(false, Relaxed);
                LEFT.store(now(), Relaxed);
            }
        }
    }

    /// Sees everything that a mouse or the touchpad does, before the programs do.
    struct Hook(HHOOK);

    impl Hook {
        fn new() -> io::Result<Self> {
            // SAFETY: `on_mouse` has the signature that Windows expects, and lives for ever.
            let hook = unsafe {
                let program = GetModuleHandleW(None)?;
                SetWindowsHookExW(WH_MOUSE_LL, Some(on_mouse), Some(program.into()), 0)
            };
            Ok(Self(hook?))
        }
    }

    impl Drop for Hook {
        fn drop(&mut self) {
            // SAFETY: it was set by this thread. Without it the mouse is slower for a moment, until
            // Windows notices that the program has ended.
            let _ = unsafe { UnhookWindowsHookEx(self.0) };
        }
    }

    /// Milliseconds since the start.
    fn now() -> u32 {
        START.elapsed().as_millis() as u32
    }

    fn pointer() -> POINT {
        let mut at = POINT::default();
        // SAFETY: only the position is written. Without one, it stays 0.
        let _ = unsafe { GetCursorPos(&mut at) };
        at
    }

    extern "system" fn on_mouse(code: i32, kind: WPARAM, event: LPARAM) -> LRESULT {
        if code == HC_ACTION as i32 {
            let is_move = kind.0 == WM_MOUSEMOVE as usize;
            let is_first = is_move && MOVES.fetch_add(1, Relaxed) == 0;
            if !is_move || is_first && TAPS.load(Relaxed) {
                // SAFETY: with this code, Windows passes such an event.
                let event = unsafe { &*(event.0 as *const MSLLHOOKSTRUCT) };
                println!("mouse event {:#x}, flags {:#x}", kind.0, event.flags);
            }
            if TAPS.load(Relaxed) && (!is_move || is_first) {
                let since = |time: &AtomicU32| now().saturating_sub(time.load(Relaxed));
                let at = pointer();
                println!(
                    "  {} ms after a finger landed and {} ms after the last one left; the pointer \
                     had moved by {},{}",
                    since(&LANDED),
                    since(&LEFT),
                    at.x - POINTER[0].load(Relaxed),
                    at.y - POINTER[1].load(Relaxed),
                );
            }
            if HOLD.load(Relaxed) {
                STOPPED.fetch_add(1, Relaxed);
                return LRESULT(1);
            }
        }
        // SAFETY: these are the arguments that Windows has passed.
        unsafe { CallNextHookEx(None, code, kind, event) }
    }
}
