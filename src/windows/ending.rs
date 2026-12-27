//! When Windows ends a program: its user signs out, the computer shuts down, or the terminal that
//! it runs in is closed.

use std::io;
use std::sync::mpsc;
use std::time::Duration;

use tokio::signal::windows::{self as console, CtrlBreak, CtrlC, CtrlClose};
use tokio::sync::mpsc as later;
use windows::Win32::Foundation::LRESULT;
use windows::Win32::UI::WindowsAndMessaging::{WM_ENDSESSION, WM_QUERYENDSESSION};

use super::messages::{Kind, Message, MessageThread};

/// After five seconds, Windows would ask the user what to do with the program.
const LIMIT: Duration = Duration::from_secs(3);

/// Tells it, and holds Windows up until it is dropped, but not for long.
pub struct Ending {
    interrupt: CtrlC,
    stop: CtrlBreak,
    close: CtrlClose,
    signing_out: later::UnboundedReceiver<()>,
    /// Its end lets Windows go on. It has to come before that of the thread, which waits for it.
    _busy: mpsc::Sender<()>,
    _thread: MessageThread,
}

impl Ending {
    /// Must be called within a Tokio runtime.
    pub fn watch() -> io::Result<Self> {
        let (tell, signing_out) = later::unbounded_channel();
        let (busy, finished) = mpsc::channel();
        // Windows does not tell console programs that have windows that the session ends, but it
        // tells their top-level windows.
        let setup = move |_| Ok((tell, finished));
        let thread = MessageThread::start("ending", Kind::TopLevel, setup, answer)?;
        Ok(Self {
            interrupt: console::ctrl_c()?,
            stop: console::ctrl_break()?,
            // Tokio does not let Windows go on here before the program has ended by itself.
            close: console::ctrl_close()?,
            signing_out,
            _busy: busy,
            _thread: thread,
        })
    }

    /// Waits for it. Safe to cancel.
    pub async fn next(&mut self) {
        tokio::select! {
            Some(()) = self.interrupt.recv() => {}
            Some(()) = self.stop.recv() => {}
            Some(()) = self.close.recv() => {}
            Some(()) = self.signing_out.recv() => {}
        }
    }
}

type Ends = (later::UnboundedSender<()>, mpsc::Receiver<()>);

fn answer((tell, finished): &mut Ends, message: Message) -> Option<LRESULT> {
    match message.id {
        // Another program can still object, so nothing has happened yet.
        WM_QUERYENDSESSION => Some(LRESULT(1)),
        WM_ENDSESSION => {
            if message.wparam.0 != 0 {
                let _ = tell.send(());
                // Windows may end the program as soon as this returns.
                let _ = finished.recv_timeout(LIMIT);
            }
            Some(LRESULT(0))
        }
        _ => None,
    }
}
