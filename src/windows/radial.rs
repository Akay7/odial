//! Windows has a dial too: the touchpad driver of ASUS reports its own as one like the Surface
//! Dial. Windows scrolls with that, and opens a menu while it is pressed. This takes those
//! reports as long as odial's dial is on and in use, so that not both react.

use std::io;
use std::sync::{Arc, Once};
use std::time::{Duration, Instant};

use tokio::sync::{Notify, watch};
use tokio::time::sleep_until;
use tracing::{trace, warn};
use windows::Foundation::TypedEventHandler;
use windows::UI::Input::{RadialController, RadialControllerConfiguration};
use windows::Win32::Foundation::{HWND, LRESULT};
use windows::Win32::UI::Input::Radial::{
    IRadialControllerConfigurationInterop, IRadialControllerInterop,
};
use windows::Win32::UI::WindowsAndMessaging::{PBT_APMRESUMEAUTOMATIC, WM_APP, WM_POWERBROADCAST};
use windows::core::{Result, factory};

use super::com::Com;
use super::messages::{Kind, MessageThread};

/// How long Windows needs after another window has become active to decide who gets the dial.
pub const SETTLE: Duration = Duration::from_millis(100);
/// When to ask again after odial was not allowed to act although its dial is on.
pub const RETRY: Duration = Duration::from_secs(1);

const TAKE: u32 = WM_APP;
const GIVE_BACK: u32 = WM_APP + 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    /// Also if it is taken already: Windows may have given it to another window.
    Take,
    GiveBack,
}

/// Decides when to take the dial and when to give it back. Pure.
#[derive(Debug, Default)]
pub struct Plan {
    /// Whether odial's dial is on, and the app is not one that is to have the dial of Windows.
    is_on: bool,
    /// When Windows has decided about the last window that has come to the front.
    settled_at: Option<Instant>,
    take_at: Option<Instant>,
    /// Once more after `take_at`, because another window came later.
    again_at: Option<Instant>,
    give_back_at: Option<Instant>,
}

impl Plan {
    /// odial's dial, as the driver reports it, has gone on or off.
    pub fn switch(&mut self, is_on: bool, now: Instant) {
        self.is_on = is_on;
        if is_on {
            self.give_back_at = None;
            self.take(now);
        } else {
            (self.take_at, self.again_at) = (None, None);
            self.give_back_at = Some(now);
        }
    }

    /// A finger has landed on the dial. Windows does not always tell that it has given its dial to
    /// somebody else, and now it matters most.
    pub fn touch(&mut self, now: Instant) {
        if self.is_on {
            self.take(now);
        }
    }

    /// Another window may have come to the front.
    pub fn change_window(&mut self, now: Instant) {
        self.settled_at = Some(now + SETTLE);
        if self.is_on {
            // The first one is not put off, however many follow.
            let next = if self.take_at.is_none() { &mut self.take_at } else { &mut self.again_at };
            *next = self.settled_at;
        }
    }

    /// odial may not act. Either its dial goes off soon, or that was only for a moment.
    pub fn refuse(&mut self, now: Instant) {
        if self.is_on && self.take_at.is_none() {
            self.take_at = Some(now + RETRY);
        }
    }

    fn take(&mut self, now: Instant) {
        self.take_at = Some(now);
        self.again_at = self.settled_at.filter(|time| *time > now);
    }

    /// When there is something to do.
    pub fn next(&self) -> Option<Instant> {
        self.take_at.or(self.give_back_at)
    }

    /// What to do now.
    pub fn due(&mut self, now: Instant) -> Option<Step> {
        if self.take_at.take_if(|time| *time <= now).is_some() {
            self.take_at = self.again_at.take().filter(|time| *time > now);
            return Some(Step::Take);
        }
        self.give_back_at.take_if(|time| *time <= now).map(|_| Step::GiveBack)
    }
}

/// What the thread has. The dial goes before COM does.
struct Holder<Taken, Take> {
    take: Take,
    taken: Option<Taken>,
    /// Why it last failed. It can fail the same way with each touch.
    told: Option<String>,
    _com: Com,
}

impl<Taken, Take: FnMut(HWND) -> io::Result<Taken>> Holder<Taken, Take> {
    fn take(&mut self, window: HWND) {
        // The old one first, because giving back is for the whole program. And a new one each
        // time, because Windows often does not listen to an old one that asks again.
        self.taken = None;
        match (self.take)(window) {
            Ok(taken) => {
                trace!("took the dial from Windows");
                self.taken = Some(taken);
            }
            Err(error) => {
                let error = error.to_string();
                if self.told.as_ref() != Some(&error) {
                    warn!(
                        "Windows does not let odial take the dial, and reacts to it too: {error}"
                    );
                }
                self.told = Some(error);
            }
        }
    }
}

/// Starts the thread that has the dial, which `take` takes each time for the window of the
/// thread. Dropping what it returns gives the dial back. `news` is that of `follow`: it also gets
/// to know when the computer wakes up, because nobody knows who has the dial then.
pub fn start<Taken: 'static>(
    take: impl FnMut(HWND) -> io::Result<Taken> + Send + 'static,
    news: Arc<Notify>,
) -> io::Result<MessageThread> {
    let setup = |_| {
        let _com = Com::for_this_thread()?;
        Ok(Holder { take, taken: None, told: None, _com })
    };
    MessageThread::start("dial", Kind::TopLevel, setup, move |holder, message| {
        match message.id {
            TAKE => holder.take(message.window),
            GIVE_BACK => {
                trace!("Windows has its dial again");
                holder.taken = None;
            }
            WM_POWERBROADCAST if message.wparam.0 == PBT_APMRESUMEAUTOMATIC as usize => {
                news.notify_one();
                return None;
            }
            _ => return None,
        }
        Some(LRESULT(0))
    })
}

/// Has the dial of Windows while `dial`, that of odial, is on and in use, if `switch`, which is that of
/// `Dial::follow`, has a value: then there is the driver that reports it. When the sender of
/// `dial` or `touches` is gone, the thread ends and gives the dial back.
///
/// `news` tells that another window may have come to the front. It must do so also if that looks
/// like the one before, and not for a new title. `may_take` is asked each time before taking.
pub async fn follow(
    thread: MessageThread,
    mut dial: watch::Receiver<bool>,
    mut touches: watch::Receiver<bool>,
    mut switch: watch::Receiver<Option<bool>>,
    news: Arc<Notify>,
    mut may_take: impl FnMut() -> bool,
) {
    let mut plan = Plan::default();
    let (mut was_on, mut is_switch_told) = (false, true);
    loop {
        let next = plan.next();
        tokio::select! {
            () = news.notified() => plan.change_window(Instant::now()),
            changed = dial.changed() => {
                if changed.is_err() {
                    break;
                }
            }
            // The driver can come and go while the dial stays on.
            changed = switch.changed(), if is_switch_told => is_switch_told = changed.is_ok(),
            changed = touches.changed() => {
                if changed.is_err() {
                    break;
                }
                if *touches.borrow_and_update() {
                    plan.touch(Instant::now());
                }
            }
            () = async { sleep_until(next.unwrap_or_else(Instant::now).into()).await },
                if next.is_some() => {}
        }
        let is_on = *dial.borrow() && switch.borrow().is_some();
        if is_on != was_on {
            was_on = is_on;
            plan.switch(is_on, Instant::now());
        }
        match plan.due(Instant::now()) {
            Some(Step::Take) if may_take() => thread.deliver(TAKE, 0).await,
            Some(Step::Take) => {
                thread.deliver(GIVE_BACK, 0).await;
                plan.refuse(Instant::now());
            }
            Some(Step::GiveBack) => thread.deliver(GIVE_BACK, 0).await,
            None => {}
        }
    }
}

/// Gets what Windows would otherwise react to, as long as it exists. Only for a thread that
/// passes messages and has `Com::for_this_thread`.
pub struct WindowsDial {
    configuration: RadialControllerConfiguration,
    /// Windows only knows it as long as somebody has it.
    _controller: RadialController,
}

impl WindowsDial {
    /// Windows does not document which of these steps counts while another program is active.
    /// Together they do.
    pub fn take(window: HWND) -> io::Result<Self> {
        Ok(Self::try_take(window)?)
    }

    fn try_take(window: HWND) -> Result<Self> {
        // SAFETY: the window belongs to this thread.
        let (controller, configuration): (RadialController, RadialControllerConfiguration) = unsafe {
            let controllers = factory::<RadialController, IRadialControllerInterop>()?;
            let configurations =
                factory::<RadialControllerConfiguration, IRadialControllerConfigurationInterop>()?;
            (controllers.CreateForWindow(window)?, configurations.GetForWindow(window)?)
        };
        // From here on, dropping it undoes what has been done.
        let taken = Self { configuration, _controller: controller.clone() };
        controller.SetUseAutomaticHapticFeedback(false)?;
        // odial reads the fingers itself.
        controller.RotationChanged(&TypedEventHandler::new(|_, _| {
            trace!("Windows would have got a turn of the dial");
            Ok(())
        }))?;
        RadialControllerConfiguration::SetAppController(&controller)?;
        RadialControllerConfiguration::SetIsAppControllerEnabled(true)?;
        taken.configuration.SetActiveControllerWhenMenuIsSuppressed(&controller)?;
        taken.configuration.SetIsMenuSuppressed(true)?;
        Ok(taken)
    }
}

impl Drop for WindowsDial {
    fn drop(&mut self) {
        // Each of them, also if another one fails. Windows forgets the rest with the program.
        let results = [
            self.configuration.SetIsMenuSuppressed(false),
            self.configuration.SetActiveControllerWhenMenuIsSuppressed(None),
            RadialControllerConfiguration::SetIsAppControllerEnabled(false),
            RadialControllerConfiguration::SetAppController(None),
        ];
        if let Some(error) = results.into_iter().find_map(Result::err) {
            // It could be the same with each touch.
            static TOLD: Once = Once::new();
            TOLD.call_once(|| warn!("cannot give the dial back to Windows: {error}"));
        }
    }
}
