//! Reports of a PX13, for the tests. They are made by hand and NOT recorded: only the
//! description in `px13-description.bin` is from the real touchpad. The order, the marks and the
//! times are like those that were seen there, see the design of `read-windows-touchpad`.

use windows::Win32::Devices::HumanInterfaceDevice::{
    HidP_InitializeReportForID, HidP_Input, HidP_SetUsageValue, HidP_SetUsages,
    PHIDP_PREPARSED_DATA,
};

/// How the touchpad describes its reports. See `odial::windows::reports::Description`.
pub const DESCRIPTION: &[u8] = include_bytes!("px13-description.bin");

const REPORT: u8 = 4;
const LENGTH: usize = 48;
/// The parts of the report with one contact each.
const CONTACTS: [u16; 5] = [1, 2, 3, 4, 5];
/// The touchpad counts in steps of 0.1 ms, and reports about every 4 ms while touched.
pub const TICKS: u32 = 40;

#[derive(Clone, Copy)]
pub struct Finger {
    pub id: u32,
    pub x: u32,
    pub y: u32,
    /// False when it has just lifted.
    pub is_down: bool,
    /// The touchpad marks fingers that it takes for a palm or the like.
    pub is_meant: bool,
}

impl Finger {
    pub fn at(x: u32, y: u32) -> Self {
        Self { id: 0, x, y, is_down: true, is_meant: true }
    }
}

/// The bytes of a report with these fingers.
pub fn report(scan_time: u32, fingers: &[Finger]) -> Vec<u8> {
    report_of(fingers.len() as u32, scan_time, fingers)
}

/// The same with another count than there are fingers.
// `HidP_SetUsages` does write to the report, although the crate `windows` says otherwise.
#[allow(clippy::unnecessary_mut_passed)]
pub fn report_of(count: u32, scan_time: u32, fingers: &[Finger]) -> Vec<u8> {
    let mut data = vec![0_u64; DESCRIPTION.len().div_ceil(8)];
    // SAFETY: the list has room for all bytes.
    unsafe {
        let to = data.as_mut_ptr().cast();
        std::ptr::copy_nonoverlapping(DESCRIPTION.as_ptr(), to, DESCRIPTION.len());
    }
    let how = PHIDP_PREPARSED_DATA(data.as_ptr() as isize);
    let mut bytes = vec![0; LENGTH];
    // SAFETY: the description is a real one, and lives as long as `data`. This is the same for
    // all calls here.
    unsafe { HidP_InitializeReportForID(HidP_Input, REPORT, how, &mut bytes) }.ok().unwrap();
    let mut set = |part, page, usage, value| {
        // SAFETY: as above.
        unsafe { HidP_SetUsageValue(HidP_Input, page, Some(part), usage, value, how, &mut bytes) }
            .ok()
            .unwrap();
    };
    set(0, 0x0d, 0x54, count);
    set(0, 0x0d, 0x56, scan_time);
    for (part, finger) in CONTACTS.into_iter().zip(fingers) {
        set(part, 0x0d, 0x51, finger.id);
        set(part, 0x01, 0x30, finger.x);
        set(part, 0x01, 0x31, finger.y);
    }
    for (part, finger) in CONTACTS.into_iter().zip(fingers) {
        for (usage, is_set) in [(0x42, finger.is_down), (0x47, finger.is_meant)] {
            if is_set {
                let (mut usages, mut count) = ([usage], 1);
                // SAFETY: as above, and `usages` has as many as `count` says.
                unsafe {
                    let list = usages.as_mut_ptr();
                    let part = Some(part);
                    HidP_SetUsages(HidP_Input, 0x0d, part, list, &mut count, how, &mut bytes)
                }
                .ok()
                .unwrap();
            }
        }
    }
    bytes
}
