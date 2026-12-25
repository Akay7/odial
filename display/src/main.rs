use std::io;
use std::path::PathBuf;
use std::process::ExitCode;

use anyhow::Context;
use clap::Parser;
use odial::files;
use odial_display::overlay::{self, NoOverlays};
use odial_display::receiver::Receiver;
use odial_display::reload::{self, Requests};

/// For what only the user can fix, so systemd is told not to try again. `clap` uses it too.
const EXIT_USER: u8 = 2;

/// On-screen dial for odial
#[derive(Parser)]
#[command(version)]
struct Arguments {
    /// Configuration file [default: ~/.config/odial/config.toml]
    #[arg(long, value_name = "FILE")]
    config: Option<PathBuf>,
    /// Socket to listen on [default: odial-display.sock in the user's runtime directory]
    #[arg(long, value_name = "PATH")]
    socket: Option<PathBuf>,
}

fn main() -> ExitCode {
    let arguments = Arguments::parse();
    // First, so that a request during the start is not missed.
    let requests = Requests::listen();
    let load = move || files::load_config(arguments.config.as_deref());
    let config = match load() {
        Ok(config) => config,
        Err(error) => {
            eprintln!("odial-display: {error:#}");
            return ExitCode::from(EXIT_USER);
        }
    };
    reload::name_ignored(&config);
    let path = arguments.socket.unwrap_or_else(files::display_socket);
    let shown = Receiver::bind(&path)
        .with_context(|| format!("cannot listen on {}; is it already running?", path.display()))
        .and_then(|receiver| {
            let requests = requests.context("cannot listen to signals")?;
            overlay::run(receiver, config.display, requests, load)
        });
    match shown {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("odial-display: {error:#}");
            let running = error
                .downcast_ref::<io::Error>()
                .is_some_and(|error| error.kind() == io::ErrorKind::AddrInUse);
            if running || error.is::<NoOverlays>() {
                ExitCode::from(EXIT_USER)
            } else {
                ExitCode::FAILURE
            }
        }
    }
}
