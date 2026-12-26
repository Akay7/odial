use std::path::PathBuf;
use std::process::ExitCode;

use clap::Parser;
use odial::files;
use odial::platform::files::CONFIG_HELP;
use odial::platform::log;
use odial_display::platform::{self, Requests};
use odial_display::reload;

/// For what only the user can fix, so systemd is told not to try again. `clap` uses it too.
const EXIT_USER: u8 = 2;

/// On-screen dial for odial
#[derive(Parser)]
#[command(version)]
struct Arguments {
    #[arg(long, value_name = "FILE", help = CONFIG_HELP)]
    config: Option<PathBuf>,
    #[command(flatten)]
    own: platform::OwnArguments,
}

fn main() -> ExitCode {
    let arguments = Arguments::parse();
    // On Linux, the journal takes what is printed.
    #[cfg(target_os = "windows")]
    let _log = log::start("odial-display", false);
    // First, so that a request during the start is not missed.
    let requests = Requests::listen();
    let load = move || files::load_config(arguments.config.as_deref());
    let config = match load() {
        Ok(config) => config,
        Err(error) => {
            log::problem("odial-display", format_args!("{error:#}"));
            return ExitCode::from(EXIT_USER);
        }
    };
    reload::name_ignored(&config);
    match platform::run(arguments.own, config.display, requests, load) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            log::problem("odial-display", format_args!("{error:#}"));
            if platform::is_for_the_user(&error) {
                ExitCode::from(EXIT_USER)
            } else {
                ExitCode::FAILURE
            }
        }
    }
}
