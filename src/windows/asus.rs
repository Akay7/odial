//! The dial of ASUS. Its service shows a dial of its own, so odial pauses while that runs. The
//! driver of the touchpad switches a dial and the light, and odial goes along with that one.

use std::io;
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::sync::{Arc, mpsc};
use std::thread;
use std::time::Duration;

use tokio::sync::watch;
use tracing::{debug, info, warn};
use windows::Win32::Devices::DeviceAndDriverInstallation::{
    CM_GETIDLIST_DONOTGENERATE, CM_GETIDLIST_FILTER_PRESENT, CM_GETIDLIST_FILTER_SERVICE,
    CM_Get_Device_ID_List_SizeW, CM_Get_Device_ID_ListW, CR_SUCCESS,
};
use windows::Win32::Foundation::{
    ERROR_SERVICE_DOES_NOT_EXIST, HANDLE, WAIT_EVENT, WAIT_OBJECT_0, WAIT_TIMEOUT,
};
use windows::Win32::System::Registry::{
    HKEY, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_NOTIFY, KEY_QUERY_VALUE,
    REG_NOTIFY_CHANGE_LAST_SET, REG_NOTIFY_CHANGE_NAME, RRF_RT_REG_DWORD, RegGetValueW,
    RegNotifyChangeKeyValue, RegOpenKeyExW,
};
use windows::Win32::System::Services::{
    OpenSCManagerW, OpenServiceW, QueryServiceStatusEx, SC_MANAGER_CONNECT, SC_STATUS_PROCESS_INFO,
    SERVICE_QUERY_STATUS, SERVICE_STATUS_CURRENT_STATE, SERVICE_STATUS_PROCESS, SERVICE_STOPPED,
};
use windows::Win32::System::Threading::{CreateEventW, INFINITE, SetEvent, WaitForMultipleObjects};
use windows::core::{HSTRING, Owned, PCWSTR, w};

/// The one that reacts to the dial. `AsusDialPadService` belongs to the driver and may run.
pub const SERVICE: &str = "ASUSDialService";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ServiceState {
    Missing,
    Stopped,
    /// It runs, starts, stops or pauses.
    Active,
}

impl From<SERVICE_STATUS_CURRENT_STATE> for ServiceState {
    fn from(state: SERVICE_STATUS_CURRENT_STATE) -> Self {
        if state == SERVICE_STOPPED { Self::Stopped } else { Self::Active }
    }
}

/// Asks Windows about a service.
pub fn service(name: &str) -> io::Result<ServiceState> {
    let mut status = SERVICE_STATUS_PROCESS::default();
    // SAFETY: the text lives long enough. Both handles are new, and are closed at once: a
    // service that ASUS deletes for an update only goes when nobody has one any more.
    unsafe {
        let manager = OpenSCManagerW(PCWSTR::null(), PCWSTR::null(), SC_MANAGER_CONNECT)?;
        let manager = Owned::new(manager);
        let service = match OpenServiceW(*manager, &HSTRING::from(name), SERVICE_QUERY_STATUS) {
            Ok(service) => Owned::new(service),
            Err(error) if error.code() == ERROR_SERVICE_DOES_NOT_EXIST.to_hresult() => {
                return Ok(ServiceState::Missing);
            }
            Err(error) => return Err(error.into()),
        };
        // SAFETY: a status is only numbers, and lives longer than this view of its bytes.
        let bytes = std::slice::from_raw_parts_mut(
            (&raw mut status).cast::<u8>(),
            size_of::<SERVICE_STATUS_PROCESS>(),
        );
        QueryServiceStatusEx(*service, SC_STATUS_PROCESS_INFO, Some(bytes), &mut 0)?;
    }
    Ok(status.dwCurrentState.into())
}

/// Why odial has to wait, if it has to, from what Windows answers about `SERVICE`.
pub fn why_in_the_way(answer: io::Result<ServiceState>) -> Option<String> {
    match answer {
        Ok(ServiceState::Missing | ServiceState::Stopped) => None,
        Ok(ServiceState::Active) => Some(format!("the dial of ASUS runs (service {SERVICE})")),
        Err(error) => Some(format!("cannot tell whether the service {SERVICE} runs ({error})")),
    }
}

/// Why odial has to wait now, if it has to.
pub fn in_the_way() -> Option<String> {
    why_in_the_way(service(SERVICE))
}

/// The driver, which is a service for Windows too, and where it has its settings.
const DRIVER: PCWSTR = w!("AsusDialPadDrv");
const PARAMETERS: &str = r"SYSTEM\CurrentControlSet\Services\AsusDialPadDrv\Parameters";

/// How often to look for a dial that is not there.
const RETRY: Duration = Duration::from_secs(5);

/// The part of the registry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Hive {
    Computer,
    User,
}

/// For `Dial::follow`: whether the dial in the driver of the touchpad is on, or nothing if that
/// driver has none, so that odial switches its dial itself.
///
/// Must be called within a Tokio runtime. The thread for it ends when all receivers are gone.
pub fn switch() -> watch::Receiver<Option<bool>> {
    switch_in(Hive::Computer, PARAMETERS, is_driver_used).unwrap_or_else(|error| {
        warn!("cannot go along with the dial in the driver of the touchpad: {error}");
        watch::channel(None).1
    })
}

/// The same with settings elsewhere. `is_used` says whether the touchpad has this driver.
pub fn switch_in(
    hive: Hive,
    path: &str,
    is_used: impl Fn() -> bool + Send + 'static,
) -> io::Result<watch::Receiver<Option<bool>>> {
    let (reports, mut switch) = watch::channel(None);
    let reports = Arc::new(reports);
    let changed = event()?;
    let stop = Arc::new(event()?);
    let mut settings = Settings { hive, path: path.into(), key: None };
    let (started, start) = mpsc::channel();
    let run = {
        let (reports, stop) = (reports.clone(), stop.clone());
        // Only for the first time, when `main` says who switches the dial.
        let mut started = Some(started);
        let mut will_tell = false;
        move || loop {
            // Before reading, so that no change is missed. Once for each change, because each
            // time adds to what Windows keeps.
            will_tell = will_tell || settings.tell(&changed);
            let state = settings.dial().filter(|_| is_used());
            let mut before = None;
            reports.send_if_modified(|current| {
                before = std::mem::replace(current, state);
                before != state
            });
            if let Some(started) = started.take() {
                let _ = started.send(());
            } else if before.is_some() != state.is_some() {
                let who = if state.is_some() { "the driver of the touchpad" } else { "odial" };
                info!("now {who} switches the dial");
            }
            // Nobody tells about a new key, or that the touchpad has got the driver.
            match wait(&stop, &changed, if state.is_some() { None } else { Some(RETRY) }) {
                CHANGED => will_tell = false,
                WAIT_TIMEOUT => {}
                // An error too, because it would come at once again and again.
                _ => break,
            }
        }
    };
    thread::Builder::new().name("dial of asus".into()).spawn(run)?;
    // Ends the thread also if the runtime ends first.
    let end = SetOnDrop(stop);
    tokio::spawn(async move {
        let _end = end;
        reports.closed().await;
    });
    // It fails if the thread has ended, and then there is no state.
    let _ = start.recv();
    switch.mark_unchanged();
    Ok(switch)
}

/// Where the driver has its settings. Ordinary users may only read them.
struct Settings {
    hive: Hive,
    path: HSTRING,
    /// Open as long as it exists.
    key: Option<Owned<HKEY>>,
}

// SAFETY: a key can be used on every thread, by one at a time.
unsafe impl Send for Settings {}

impl Settings {
    /// Lets Windows set the event with the next change. Tells whether there are settings.
    fn tell(&mut self, changed: &OwnedHandle) -> bool {
        // It fails if the key was removed, and there can be a new one already.
        for _ in 0..2 {
            if self.key.is_none() {
                self.key = self.open();
            }
            let Some(key) = &self.key else { return false };
            // SAFETY: the key and the event are open.
            let result = unsafe {
                let what = REG_NOTIFY_CHANGE_NAME | REG_NOTIFY_CHANGE_LAST_SET;
                RegNotifyChangeKeyValue(**key, true, what, Some(handle(changed)), true)
            };
            if result.is_ok() {
                return true;
            }
            self.key = None;
        }
        false
    }

    fn open(&self) -> Option<Owned<HKEY>> {
        let hive = match self.hive {
            Hive::Computer => HKEY_LOCAL_MACHINE,
            Hive::User => HKEY_CURRENT_USER,
        };
        let mut key = HKEY::default();
        // SAFETY: the text lives long enough. The key is new, and only closed by its owner.
        unsafe {
            let rights = KEY_QUERY_VALUE | KEY_NOTIFY;
            RegOpenKeyExW(hive, &self.path, None, rights, &mut key).ok().ok()?;
            Some(Owned::new(key))
        }
    }

    /// Whether the dial is on, or nothing if there is none.
    fn dial(&self) -> Option<bool> {
        let is_there = self.number(w!("MainParameters"), w!("DIAL"))? != 0;
        let is_on = self.number(w!("AlgoParameters"), w!("DIAL_PARAM_07"))? != 0;
        is_there.then_some(is_on)
    }

    fn number(&self, part: PCWSTR, name: PCWSTR) -> Option<u32> {
        let key = self.key.as_ref()?;
        let (mut value, mut size) = (0_u32, size_of::<u32>() as u32);
        // SAFETY: only a number of the size that is given is written.
        let result = unsafe {
            let to = Some((&raw mut value).cast());
            RegGetValueW(**key, part, name, RRF_RT_REG_DWORD, None, to, Some(&mut size))
        };
        result.is_ok().then_some(value)
    }
}

/// Whether a device that is there now has the driver.
fn is_driver_used() -> bool {
    // Without the last one, Windows would make a device for a driver that has none.
    let which =
        CM_GETIDLIST_FILTER_SERVICE | CM_GETIDLIST_FILTER_PRESENT | CM_GETIDLIST_DONOTGENERATE;
    let mut length = 0;
    // SAFETY: only the length is written.
    if unsafe { CM_Get_Device_ID_List_SizeW(&mut length, DRIVER, which) } != CR_SUCCESS {
        return false;
    }
    let mut list = vec![0; length as usize];
    // SAFETY: the list has the length that Windows gets.
    let result = unsafe { CM_Get_Device_ID_ListW(DRIVER, &mut list, which) };
    // The names end with a zero each. An empty one ends the list.
    result == CR_SUCCESS && list.first().is_some_and(|&letter| letter != 0)
}

/// An event that is only for one who waits, and starts unset.
fn event() -> io::Result<OwnedHandle> {
    // SAFETY: the handle is new, and only closed by its owner.
    unsafe {
        let event = CreateEventW(None, false, false, PCWSTR::null())?;
        Ok(OwnedHandle::from_raw_handle(event.0))
    }
}

fn handle(event: &OwnedHandle) -> HANDLE {
    HANDLE(event.as_raw_handle())
}

/// What `wait` returns for its second event.
const CHANGED: WAIT_EVENT = WAIT_EVENT(WAIT_OBJECT_0.0 + 1);

/// Waits for one of the events, but not longer than `limit`.
fn wait(stop: &OwnedHandle, changed: &OwnedHandle, limit: Option<Duration>) -> WAIT_EVENT {
    let limit = limit.map_or(INFINITE, |limit| limit.as_millis() as u32);
    // SAFETY: both events are open.
    unsafe { WaitForMultipleObjects(&[handle(stop), handle(changed)], false, limit) }
}

struct SetOnDrop(Arc<OwnedHandle>);

impl Drop for SetOnDrop {
    fn drop(&mut self) {
        // SAFETY: the event is open.
        if let Err(error) = unsafe { SetEvent(handle(&self.0)) } {
            debug!("cannot end the thread for the dial of ASUS: {error}");
        }
    }
}
