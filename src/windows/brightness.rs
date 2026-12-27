//! The brightness of the built-in screen. Windows has no keys for it that a program could press,
//! so odial changes it with WMI.

use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Mutex, MutexGuard};
use std::time::{Duration, Instant};
use std::{io, iter, thread};

use tracing::{debug, trace, warn};
use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, CoCreateInstance, CoSetProxyBlanket, EOAC_NONE, RPC_C_AUTHN_LEVEL_CALL,
    RPC_C_IMP_LEVEL_IMPERSONATE,
};
use windows::Win32::System::Rpc::{RPC_C_AUTHN_WINNT, RPC_C_AUTHZ_NONE};
use windows::Win32::System::Variant::VARIANT;
use windows::Win32::System::Wmi::{
    IWbemClassObject, IWbemLocator, IWbemServices, WBEM_E_ACCESS_DENIED, WBEM_E_INVALID_CLASS,
    WBEM_E_NOT_FOUND, WBEM_E_NOT_SUPPORTED, WBEM_FLAG_FORWARD_ONLY, WBEM_FLAG_RETURN_IMMEDIATELY,
    WBEM_FLAG_RETURN_WBEM_COMPLETE, WBEM_S_TIMEDOUT, WBEMSTATUS, WbemLocator,
};
use windows::core::{BSTR, HRESULT, IUnknown, PCWSTR, Param, w};

use super::com::Com;

/// In percentage points, the same as Windows has for the volume.
const STEP: i32 = 2;
/// After this time without steps, somebody else may have changed the brightness.
const PAUSE: Duration = Duration::from_secs(1);
/// Far more than an answer takes, in milliseconds.
const PATIENCE: i32 = 2_000;

/// A screen whose brightness can be changed, in percent.
pub trait Screen {
    fn brightness(&mut self) -> io::Result<u8>;
    fn set_brightness(&mut self, percent: u8) -> io::Result<()>;
}

/// Carries out the steps of the dial. It has what was set last, and when. During a rotation that
/// counts more than what the screen says: Windows then also tells older values in between.
#[derive(Debug, Default)]
pub struct Level(Mutex<Option<(u8, Instant)>>);

/// The one of the built-in screen, for all threads.
static BUILT_IN: Level = Level(Mutex::new(None));

impl Level {
    /// What was set, unless somebody else may have changed it since.
    pub fn latest(&self, now: Instant) -> Option<u8> {
        let (percent, time) = (*self.state())?;
        (now.saturating_duration_since(time) < PAUSE).then_some(percent)
    }

    fn state(&self) -> MutexGuard<'_, Option<(u8, Instant)>> {
        self.0.lock().expect("nothing panics with it")
    }

    /// Carries out steps that have come until now, as one change.
    pub fn change(&self, steps: &[i32], now: Instant, screen: &mut impl Screen) -> io::Result<()> {
        let current = match self.latest(now) {
            Some(percent) => percent,
            None => screen.brightness()?,
        };
        let after = |percent: i32, step: &i32| (percent + step * STEP).clamp(0, 100);
        let percent = steps.iter().fold(current.into(), after) as u8;
        // Before the screen has it, which takes longer.
        *self.state() = Some((percent, now));
        if percent != current {
            trace!("brightness {percent}");
            screen.set_brightness(percent).inspect_err(|_| *self.state() = None)?;
        }
        Ok(())
    }
}

/// Carries out all steps until nobody can send more. All that wait are one change.
///
/// After a failure, the next steps connect again. The log has each reason once.
pub fn follow<S: Screen>(
    level: &Level,
    steps: Receiver<i32>,
    mut connect: impl FnMut() -> io::Result<S>,
) {
    let mut screen = None;
    let mut problem = String::new();
    while let Ok(first) = steps.recv() {
        let all: Vec<_> = iter::once(first).chain(steps.try_iter()).collect();
        let connected = screen.take().map_or_else(&mut connect, Ok);
        let result = connected.and_then(|mut connected| {
            level.change(&all, Instant::now(), &mut connected)?;
            Ok(connected)
        });
        match result {
            Ok(connected) => {
                screen = Some(connected);
                problem.clear();
            }
            Err(error) => {
                let reason = explain(error).to_string();
                if reason != problem {
                    warn!("cannot change the brightness: {reason}");
                    problem = reason;
                }
            }
        }
    }
}

/// Changes the brightness of the built-in screen on a thread of its own, because Windows needs
/// time for it. The thread starts with the first step.
#[derive(Default)]
pub struct Brightness {
    steps: Option<Sender<i32>>,
}

impl Brightness {
    /// Does not wait. Positive is brighter.
    pub fn step(&mut self, steps: i32) {
        let sender = self.steps.get_or_insert_with(|| {
            let (sender, receiver) = mpsc::channel();
            let run = || follow(&BUILT_IN, receiver, Panel::connect);
            if let Err(error) = thread::Builder::new().name("brightness".into()).spawn(run) {
                warn!("cannot change the brightness: {error}");
            }
            sender
        });
        if sender.send(steps).is_err() {
            debug!("nobody changes the brightness");
        }
    }
}

/// Of the built-in screen, in percent: what odial has just set, or else what Windows says.
pub fn current() -> io::Result<u8> {
    match BUILT_IN.latest(Instant::now()) {
        Some(percent) => Ok(percent),
        None => Panel::connect()?.brightness(),
    }
}

/// The built-in screen. If there are several, the first one that is on.
pub struct Panel {
    services: IWbemServices,
    // The last one, because the others need it.
    _com: Com,
}

impl Panel {
    pub fn connect() -> io::Result<Self> {
        let com = Com::start()?;
        let (folder, none) = (BSTR::from(r"root\WMI"), BSTR::new());
        // SAFETY: this thread may use COM as long as `com` exists.
        let services = unsafe {
            let locator: IWbemLocator = CoCreateInstance(&WbemLocator, None, CLSCTX_INPROC_SERVER)?;
            locator.ConnectServer(&folder, &none, &none, &none, 0, &none, None)?
        };
        act_as_the_user(&services)?;
        Ok(Self { services, _com: com })
    }

    /// The first object of this class that belongs to a screen that is on.
    fn find(&self, class: &str) -> io::Result<IWbemClassObject> {
        let query = BSTR::from(format!("SELECT * FROM {class} WHERE Active = TRUE"));
        let mut found = [None];
        // SAFETY: the list has room for the one object that is asked for.
        unsafe {
            let how = WBEM_FLAG_FORWARD_ONLY | WBEM_FLAG_RETURN_IMMEDIATELY;
            let objects = self.services.ExecQuery(&BSTR::from("WQL"), &query, how, None)?;
            act_as_the_user(&objects)?;
            let result = objects.Next(PATIENCE, &mut found, &mut 0);
            let [object] = found;
            first(result, object)
        }
    }

    /// What Windows gets for a change: which object, and the arguments of its method.
    pub fn request(&self, percent: u8) -> io::Result<(BSTR, IWbemClassObject)> {
        const CLASS: &str = "WmiMonitorBrightnessMethods";
        let path = BSTR::try_from(&get(&self.find(CLASS)?, w!("__PATH"))?)?;
        let (mut class, mut arguments) = (None, None);
        // SAFETY: the objects are written to variables that live long enough.
        unsafe {
            let how = WBEM_FLAG_RETURN_WBEM_COMPLETE;
            self.services.GetObject(&BSTR::from(CLASS), how, None, Some(&mut class), None)?;
            let class = class.ok_or_else(incomplete)?;
            class.GetMethod(METHOD, 0, &mut arguments, &mut None)?;
            let arguments = arguments.ok_or_else(incomplete)?.SpawnInstance(0)?;
            // In seconds. At once, because the next step may already wait.
            arguments.Put(w!("Timeout"), 0, &VARIANT::from(0_i32), 0)?;
            arguments.Put(w!("Brightness"), 0, &VARIANT::from(percent), 0)?;
            Ok((path, arguments))
        }
    }
}

/// The answer of Windows when it was asked for the first object.
pub fn first<T>(result: HRESULT, object: Option<T>) -> io::Result<T> {
    // Windows does not count it as an error.
    if result.0 == WBEM_S_TIMEDOUT.0 {
        return Err(io::Error::new(io::ErrorKind::TimedOut, "Windows does not answer in time"));
    }
    result.ok()?;
    object.ok_or_else(|| {
        io::Error::new(io::ErrorKind::NotFound, "there is no built-in screen that is on")
    })
}

const METHOD: PCWSTR = w!("WmiSetBrightness");

impl Screen for Panel {
    fn brightness(&mut self) -> io::Result<u8> {
        let percent = get(&self.find("WmiMonitorBrightness")?, w!("CurrentBrightness"))?;
        u8::try_from(u32::try_from(&percent)?).map_err(|_| incomplete())
    }

    fn set_brightness(&mut self, percent: u8) -> io::Result<()> {
        let (path, arguments) = self.request(percent)?;
        // SAFETY: the texts and the arguments live long enough, and no answer is wanted.
        unsafe {
            let (method, how) = (BSTR::from_wide(METHOD.as_wide()), WBEM_FLAG_RETURN_WBEM_COMPLETE);
            self.services.ExecMethod(&path, &method, how, None, &arguments, None, None)?;
        }
        Ok(())
    }
}

fn get(object: &IWbemClassObject, property: PCWSTR) -> io::Result<VARIANT> {
    let mut value = VARIANT::default();
    // SAFETY: the name lives for ever, and the value is written to a variable of its own.
    unsafe { object.Get(property, 0, &mut value, None, None) }?;
    Ok(value)
}

/// Lets WMI act with the rights of the user, which it wants for each of its objects. It counts for
/// the very interface that is passed, so it must not become another one before.
fn act_as_the_user(object: impl Param<IUnknown>) -> io::Result<()> {
    // SAFETY: only numbers besides the object.
    unsafe {
        CoSetProxyBlanket(
            object,
            RPC_C_AUTHN_WINNT,
            RPC_C_AUTHZ_NONE,
            None,
            RPC_C_AUTHN_LEVEL_CALL,
            RPC_C_IMP_LEVEL_IMPERSONATE,
            None,
            EOAC_NONE,
        )?;
    }
    Ok(())
}

/// The reason of a failure in words. Windows itself has none for those of WMI.
pub fn explain(error: io::Error) -> io::Error {
    let code = error.raw_os_error().unwrap_or_default();
    let (kind, reason) = match WBEMSTATUS(code) {
        WBEM_E_NOT_FOUND | WBEM_E_NOT_SUPPORTED | WBEM_E_INVALID_CLASS => {
            let reason = "there is no built-in screen whose brightness can be changed";
            (io::ErrorKind::NotFound, reason.to_owned())
        }
        WBEM_E_ACCESS_DENIED => {
            (io::ErrorKind::PermissionDenied, "Windows does not allow it".to_owned())
        }
        _ if code as u32 >> 12 == 0x80041 => {
            (io::ErrorKind::Other, format!("error {code:#010x} of WMI"))
        }
        _ => return error,
    };
    io::Error::new(kind, reason)
}

fn incomplete() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, "the answer of Windows is not complete")
}
