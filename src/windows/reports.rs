//! Reads the reports of a touchpad, as the standard for HID devices describes them.

use std::io;

use windows::Win32::Devices::HumanInterfaceDevice::{
    HIDP_CAPS, HIDP_VALUE_CAPS, HidP_GetCaps, HidP_GetUsageValue, HidP_GetUsages,
    HidP_GetValueCaps, HidP_Input, PHIDP_PREPARSED_DATA,
};

use crate::contacts::{Contact, Report};
use crate::touch::Point;

/// From the tables of the standard: pages, and what is on them.
const GENERIC: u16 = 0x01;
const X: u16 = 0x30;
const Y: u16 = 0x31;
pub const DIGITIZER: u16 = 0x0d;
pub const TOUCHPAD: u16 = 0x05;
const TIP: u16 = 0x42;
const CONTACT_ID: u16 = 0x51;
const CONTACT_COUNT: u16 = 0x54;
const SCAN_TIME: u16 = 0x56;

/// What is not in the part for one contact.
const WHOLE: u16 = 0;
/// More than a contact has.
const MOST_STATES: usize = 16;

/// Says where everything is in the reports of a touchpad, in a format that only Windows knows.
pub struct Description {
    /// Not bytes, because of the alignment.
    data: Vec<u64>,
    /// The parts of a report that have one contact each, in order.
    contacts: Vec<u16>,
    far_corner: Point,
    feature_length: usize,
}

impl Description {
    /// `data` is what Windows gives for `RIDI_PREPARSEDDATA`.
    pub fn new(data: &[u8]) -> io::Result<Self> {
        let unusable = || io::Error::new(io::ErrorKind::InvalidData, "not a usable description");
        if data.is_empty() {
            return Err(unusable());
        }
        let number = |bytes: &[u8]| {
            let mut number = [0; 8];
            number[..bytes.len()].copy_from_slice(bytes);
            u64::from_ne_bytes(number)
        };
        let data: Vec<_> = data.chunks(8).map(number).collect();

        let mut sizes = HIDP_CAPS::default();
        // SAFETY: Windows checks whether the data is a description, and it lives long enough.
        unsafe { HidP_GetCaps(described(&data), &mut sizes) }.ok()?;
        let mut count = sizes.NumberInputValueCaps;
        let mut values = vec![HIDP_VALUE_CAPS::default(); usize::from(count)];
        // SAFETY: the list has room for `count` values.
        unsafe { HidP_GetValueCaps(HidP_Input, values.as_mut_ptr(), &mut count, described(&data)) }
            .ok()?;

        let all = |page, usage| {
            let is_wanted = move |value: &&HIDP_VALUE_CAPS| {
                // SAFETY: a value that is no range has this one.
                let own = || unsafe { value.Anonymous.NotRange.Usage };
                value.UsagePage == page && value.IsRange == 0 && own() == usage
            };
            values.iter().filter(is_wanted)
        };
        let contacts: Vec<_> =
            all(DIGITIZER, CONTACT_ID).map(|value| value.LinkCollection).collect();
        let largest = |usage| all(GENERIC, usage).map(|value| value.LogicalMax).max();
        let (Some(x), Some(y), false) = (largest(X), largest(Y), contacts.is_empty()) else {
            return Err(unusable());
        };
        let far_corner = Point { x: x.into(), y: y.into() };
        Ok(Self {
            data,
            contacts,
            far_corner,
            feature_length: sizes.FeatureReportByteLength.into(),
        })
    }

    /// The largest position, at the bottom right.
    pub fn far_corner(&self) -> Point {
        self.far_corner
    }

    /// How many bytes Windows wants for a feature report, whichever it is.
    pub fn feature_length(&self) -> usize {
        self.feature_length
    }

    /// Reads the bytes of one report. There is nothing for one that is not about touches.
    ///
    /// Whether the touchpad takes a contact as meant (its "confidence") does not matter: it says
    /// no to every touch that begins at the corner icon.
    pub fn read(&self, bytes: &[u8]) -> Option<Report> {
        let mut bytes = bytes.to_vec();
        let count = self.value(WHOLE, DIGITIZER, CONTACT_COUNT, &bytes)?;
        let scan_time = self.value(WHOLE, DIGITIZER, SCAN_TIME, &bytes)?;
        let contact = |part| {
            let (x, y) =
                (self.value(part, GENERIC, X, &bytes)?, self.value(part, GENERIC, Y, &bytes)?);
            let id = self.value(part, DIGITIZER, CONTACT_ID, &bytes)?;
            let position = Point { x: x.into(), y: y.into() };
            Some(Contact { id, position, is_down: self.is_down(part, &mut bytes)? })
        };
        let contacts = self.contacts.iter().copied().map(contact).collect::<Option<_>>()?;
        Some(Report { count: count as usize, scan_time, contacts })
    }

    fn value(&self, part: u16, page: u16, usage: u16, report: &[u8]) -> Option<u32> {
        let (mut value, how) = (0, described(&self.data));
        // SAFETY: the description is one, see `new`, and lives long enough.
        let result = unsafe {
            HidP_GetUsageValue(HidP_Input, page, Some(part), usage, &mut value, how, report)
        };
        result.is_ok().then_some(value)
    }

    /// Whether the finger touches the touchpad.
    fn is_down(&self, part: u16, report: &mut [u8]) -> Option<bool> {
        let mut states = [0; MOST_STATES];
        let (mut count, how) = (states.len() as u32, described(&self.data));
        // SAFETY: as in `value`, and the list has room for `count` states.
        let result = unsafe {
            let to = states.as_mut_ptr();
            HidP_GetUsages(HidP_Input, DIGITIZER, Some(part), to, &mut count, how, report)
        };
        result.is_ok().then(|| states.iter().take(count as usize).any(|state| *state == TIP))
    }
}

fn described(data: &[u64]) -> PHIDP_PREPARSED_DATA {
    PHIDP_PREPARSED_DATA(data.as_ptr() as isize)
}
