//! The dial on Wayland, and what reaches the display on Linux. `windows` offers the same names to
//! `main` and to the shared modules.

pub(crate) mod fonts;
pub(crate) mod icons;
pub mod overlay;
pub mod receiver;
pub mod requests;
pub mod started;

use std::io;
use std::path::PathBuf;

use anyhow::Context;
use odial::config::{Config, Display};
use odial::linux::files;

use self::overlay::NoOverlays;
use self::receiver::Receiver;
pub use self::requests::Requests;

#[derive(clap::Args)]
pub struct OwnArguments {
    /// Socket to listen on [default: odial-display.sock in the user's runtime directory]
    #[arg(long, value_name = "PATH")]
    socket: Option<PathBuf>,
}

/// Shows what odial sends. Uses `load` when `requests` ask for the configuration to be read
/// again. Only returns with an error.
pub fn run(
    arguments: OwnArguments,
    configured: Display,
    requests: io::Result<Requests>,
    load: impl Fn() -> anyhow::Result<Config> + 'static,
) -> anyhow::Result<()> {
    let path = arguments.socket.unwrap_or_else(files::display_socket);
    let receiver = Receiver::bind(&path)
        .with_context(|| format!("cannot listen on {}; is it already running?", path.display()))?;
    let requests = requests.context("cannot listen to signals")?;
    overlay::run(receiver, configured, requests, load)
}

/// Whether only the user can help, so that trying again does not.
pub fn is_for_the_user(error: &anyhow::Error) -> bool {
    let running = error
        .downcast_ref::<io::Error>()
        .is_some_and(|error| error.kind() == io::ErrorKind::AddrInUse);
    running || error.is::<NoOverlays>()
}
