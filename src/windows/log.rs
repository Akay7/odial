//! Where the log goes.
// STAND-IN: `connect-windows-programs` replaces it. It is the error output, which nobody sees
// unless odial was started in a terminal.

use std::io;

use tracing_subscriber::util::SubscriberInitExt;

use crate::log::{filter, subscriber};

/// Starts the log of this program, such as `odial`. See `log::subscriber` for `hide_touches`.
pub fn start(_program: &str, hide_touches: bool) {
    subscriber(filter(), hide_touches, io::stderr).init();
}
