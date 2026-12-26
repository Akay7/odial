//! The installed programs, from the Start menu.

use std::iter;
use std::sync::mpsc::{self, Receiver};
use std::thread;

use odial::windows::log;
use windows::Win32::Foundation::PROPERTYKEY;
use windows::Win32::Storage::EnhancedStorage::{PKEY_Link_Arguments, PKEY_Link_TargetParsingPath};
use windows::Win32::System::Com::{
    COINIT_APARTMENTTHREADED, CoInitializeEx, CoTaskMemFree, CoUninitialize,
};
use windows::Win32::UI::Shell::{
    BHID_EnumItems, FOLDERID_AppsFolder, IEnumShellItems, IShellItem, IShellItem2, KF_FLAG_DEFAULT,
    SHGetKnownFolderItem, SIGDN, SIGDN_NORMALDISPLAY, SIGDN_PARENTRELATIVEPARSING,
};
use windows::core::{Interface, PWSTR, Result};

use crate::applications::{Application, merged};
use crate::start_menu::{Entry, application};

pub use crate::start_menu::{pattern, place_of};

/// Starts to look for them. They come at once and with their names in the language of the user.
pub fn search() -> Receiver<Vec<Application>> {
    let (found, programs) = mpsc::channel();
    thread::spawn(move || {
        let entries = entries().unwrap_or_else(|error| {
            log::problem("odial-settings", format!("cannot read the Start menu: {error}"));
            Vec::new()
        });
        let programs = entries.iter().filter_map(|entry| application(&entry.as_entry()));
        // The window may be closed already.
        let _ = found.send(merged(programs.collect()));
    });
    programs
}

/// An `Entry` with its texts.
#[derive(Debug)]
pub struct Found {
    pub name: String,
    pub id: String,
    pub target: String,
    pub arguments: String,
}

impl Found {
    pub fn as_entry(&self) -> Entry<'_> {
        let Self { name, id, target, arguments } = self;
        Entry { name, id, target, arguments }
    }
}

/// Everything in the Start menu. Must be called on a thread that has not used COM before, because
/// this folder needs its own kind of it.
pub fn entries() -> Result<Vec<Found>> {
    // SAFETY: always allowed, and balanced below, when nothing of COM is left.
    unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) }.ok()?;
    let result = read();
    // SAFETY: as above.
    unsafe { CoUninitialize() };
    result
}

fn read() -> Result<Vec<Found>> {
    // SAFETY: the thread has COM.
    let items: IEnumShellItems = unsafe {
        let folder: IShellItem = SHGetKnownFolderItem(&FOLDERID_AppsFolder, KF_FLAG_DEFAULT, None)?;
        folder.BindToHandler(None, &BHID_EnumItems)?
    };
    let next = || {
        let mut item = [None];
        // SAFETY: there is room for one. At the end there is none.
        unsafe { items.Next(&mut item, None) }.ok()?;
        item.into_iter().next().flatten()
    };
    // One that cannot be read does not matter to the others.
    Ok(iter::from_fn(next).filter_map(|item: IShellItem| found(&item.cast().ok()?)).collect())
}

fn found(item: &IShellItem2) -> Option<Found> {
    Some(Found {
        name: name(item, SIGDN_NORMALDISPLAY)?,
        id: name(item, SIGDN_PARENTRELATIVEPARSING).unwrap_or_default(),
        target: property(item, &PKEY_Link_TargetParsingPath).unwrap_or_default(),
        arguments: property(item, &PKEY_Link_Arguments).unwrap_or_default(),
    })
}

fn name(item: &IShellItem2, kind: SIGDN) -> Option<String> {
    // SAFETY: the thread has COM.
    unsafe { item.GetDisplayName(kind) }.ok().map(text)
}

/// Fails if the entry does not have it.
fn property(item: &IShellItem2, key: &PROPERTYKEY) -> Option<String> {
    // SAFETY: the thread has COM.
    unsafe { item.GetString(key) }.ok().map(text)
}

fn text(from: PWSTR) -> String {
    // SAFETY: it is a text that belongs to whoever has asked for it, and is not used again.
    unsafe {
        let text = String::from_utf16_lossy(from.as_wide());
        CoTaskMemFree(Some(from.0.cast()));
        text
    }
}
