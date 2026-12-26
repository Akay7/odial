//! The connection to odial over its pipe, on a thread of its own.

use std::sync::mpsc;
use std::time::Duration;
use std::{io, thread};

use odial::windows::link;
use odial::windows::pipe::Names;
use tokio::runtime::{Builder as Runtime, Runtime as Running};
use tokio::sync::{mpsc as later, watch};

use super::only;
use crate::link::Link;

/// How long the window may wait for odial before it opens.
const PATIENCE: Duration = Duration::from_millis(500);

/// Starts to send every draft to odial.
pub fn connect() -> Link {
    // Without names, there is nothing to preview on.
    Names::own().map_or_else(|_| Link::none(), connect_to)
}

/// The same for an odial with these names.
pub fn connect_to(names: Names) -> Link {
    let (drafts, receiver) = watch::channel(None);
    let (opened, current) = mpsc::channel();
    let (recall, recalled) = later::unbounded_channel();
    thread::spawn(move || {
        let opened = move |current| {
            // The window may not wait any more.
            let _ = opened.send(current);
        };
        let recalled = move |current| {
            // The window may be closing.
            let _ = recall.send(current);
        };
        if let Ok(runtime) = runtime() {
            runtime.block_on(link::send(&names, opened, recalled, receiver));
        }
    });
    Link { drafts, opened: current.recv_timeout(PATIENCE).ok(), recalled }
}

/// Brings the window that is already open to the front, after a click on the dial. If the user has
/// worked with something else before, it changes to the menu for that.
pub fn raise() -> anyhow::Result<()> {
    let names = Names::own()?;
    let runtime = runtime()?;
    // odial may not run. Then nobody knows, and there is no menu to change to either.
    let was_active = runtime.block_on(link::is_active(&names)).unwrap_or(false);
    only::raise()?;
    if !was_active {
        let _ = runtime.block_on(link::recall(&names));
    }
    Ok(())
}

pub(super) fn runtime() -> io::Result<Running> {
    Runtime::new_current_thread().enable_all().build()
}
