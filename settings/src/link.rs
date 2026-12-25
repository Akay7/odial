//! The connection to odial, on a thread of its own.

use std::path::Path;
use std::sync::mpsc;
use std::time::Duration;
use std::{io, thread};

use odial::kde;
use odial::preview::{self, Current, Draft};
use tokio::runtime::{Builder as Runtime, Runtime as Running};
use tokio::sync::{mpsc as later, watch};
use tokio::time::timeout;
use zbus::connection::Builder;

/// How long the window may wait for odial before it opens.
const PATIENCE: Duration = Duration::from_millis(500);
const RAISE_LIMIT: Duration = Duration::from_secs(5);

pub struct Link {
    /// The latest one goes to odial.
    pub drafts: watch::Sender<Option<Draft>>,
    /// For the app that was used last, if odial told it in time.
    pub opened: Option<Current>,
    /// What to change to, once for every click on the dial or hold of its centre.
    pub recalled: later::UnboundedReceiver<Current>,
}

impl Link {
    /// Without a preview.
    pub fn none() -> Self {
        let recalled = later::unbounded_channel().1;
        Self { drafts: watch::channel(None).0, opened: None, recalled }
    }
}

/// Starts to send every draft to odial.
pub fn connect() -> Link {
    let (drafts, receiver) = watch::channel(None);
    let (opened, current) = mpsc::channel();
    let (recall, recalled) = later::unbounded_channel();
    thread::spawn(move || {
        let sending = preview::send(
            Builder::session(),
            move |current| {
                // The window may not wait any more.
                let _ = opened.send(current);
            },
            move |current| {
                // The window may be closing.
                let _ = recall.send(current);
            },
            receiver,
        );
        // Without odial there is nothing to preview on.
        let _ = runtime().map(|runtime| runtime.block_on(sending));
    });
    Link { drafts, opened: current.recv_timeout(PATIENCE).ok(), recalled }
}

/// Brings the window that is already open to the front. The script for it goes to `path`.
pub fn raise(path: &Path) -> anyhow::Result<()> {
    let raising =
        async { timeout(RAISE_LIMIT, kde::raise_settings(Builder::session(), path)).await };
    Ok(runtime()?.block_on(raising)??)
}

fn runtime() -> io::Result<Running> {
    Runtime::new_current_thread().enable_all().build()
}
