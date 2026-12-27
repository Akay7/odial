//! For tests that read what is logged.

use std::sync::LazyLock;

use tracing::Dispatch;
use tracing_subscriber::Registry;

/// Has to be called before a test listens to the log. As long as there is only one listener,
/// `tracing` asks the thread that comes first to a line whether somebody listens there, and
/// remembers a no for all threads. That can be the thread of another test, which does not listen.
/// So there is always a second listener, which does nothing.
pub fn keep_another() {
    static ANOTHER: LazyLock<Dispatch> = LazyLock::new(|| Dispatch::new(Registry::default()));
    LazyLock::force(&ANOTHER);
}
