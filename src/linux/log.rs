//! Where the log goes: to the error output, which systemd passes on to the journal.

use std::io;

use tracing_subscriber::util::SubscriberInitExt;

use crate::log::{filter, subscriber};

/// Starts the log of this program, such as `odial`. See `log::subscriber` for `hide_touches`.
pub fn start(_program: &str, hide_touches: bool) {
    subscriber(filter(), hide_touches, io::stderr).init();
}
