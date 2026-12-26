//! What the window exchanges with odial.

use odial::preview::{Current, Draft};
use tokio::sync::{mpsc, watch};

pub struct Link {
    /// The latest one goes to odial.
    pub drafts: watch::Sender<Option<Draft>>,
    /// For the app that was used last, if odial told it in time.
    pub opened: Option<Current>,
    /// What to change to, once for every click on the dial or hold of its centre.
    pub recalled: mpsc::UnboundedReceiver<Current>,
}

impl Link {
    /// Without a preview.
    pub fn none() -> Self {
        let recalled = mpsc::unbounded_channel().1;
        Self { drafts: watch::channel(None).0, opened: None, recalled }
    }
}
