use std::io;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::Arc;
use std::time::Duration;

use anyhow::Context;
use clap::Parser;
use odial::config::{Config, Profile};
use odial::daemon::{self, Control, Machine, UserError};
use odial::dial::{Dial, Effect};
use odial::display::{self, Update};
use odial::files;
use odial::platform::desktop::Desktop;
use odial::platform::devices::{Devices, Light};
use odial::platform::link::{Link, ToDisplay};
use odial::platform::output::Output;
use odial::platform::privilege::with_granted_group;
use odial::platform::{log, presence};
use odial::setup::{Setup, Sources, UnknownTouchpad};
use tokio::sync::{Notify, mpsc, watch};
use tokio::time::timeout;
use tracing::{info, warn};

/// For what only the user can fix, so systemd is told not to try again. `clap` uses it too.
const EXIT_USER: u8 = 2;
const EXIT_FAILURE: u8 = 1;

/// Enough to read a value and send the last message to the display.
const DISPLAY_TIMEOUT: Duration = Duration::from_secs(1);

/// DialPad driver for ASUS laptops on Linux
#[derive(Parser)]
#[command(version)]
struct Arguments {
    /// Configuration file [default: ~/.config/odial/config.toml]
    #[arg(long, value_name = "FILE")]
    config: Option<PathBuf>,
    /// Check the configuration and exit
    #[arg(long)]
    check: bool,
    /// Print the volume or the brightness in percent and exit
    #[cfg(target_os = "windows")]
    #[arg(long, value_name = "NAME", exclusive = true)]
    value: Option<odial::platform::value::Quantity>,
}

fn main() -> ExitCode {
    let arguments = Arguments::parse();
    #[cfg(target_os = "windows")]
    if let Some(quantity) = arguments.value {
        return print_value(quantity);
    }
    // Nothing else may happen with the group that the installed program has here: the
    // configuration, the environment and the desktop belong to the user.
    let opened = with_granted_group(|| (!arguments.check).then(Devices::open));
    let (devices, granted) = match opened {
        Ok(opened) => opened,
        Err(error) => {
            eprintln!("odial: cannot give up the group of the program file: {error}");
            return ExitCode::FAILURE;
        }
    };
    log::start("odial", granted);

    let config = match files::load_config(arguments.config.as_deref()) {
        Ok(config) => config,
        Err(error) => {
            eprintln!("odial: {error:#}");
            return ExitCode::from(EXIT_USER);
        }
    };
    let Some(devices) = devices else {
        println!("The configuration is valid.");
        return ExitCode::SUCCESS;
    };
    match devices.and_then(|devices| run(config, arguments.config.as_deref(), devices, granted)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("odial: {error:#}");
            ExitCode::from(exit_code(&error))
        }
    }
}

/// For the value commands of the configuration.
#[cfg(target_os = "windows")]
fn print_value(quantity: odial::platform::value::Quantity) -> ExitCode {
    match quantity.read() {
        Ok(percent) => {
            println!("{percent}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("odial: cannot read it: {error}");
            ExitCode::from(EXIT_FAILURE)
        }
    }
}

fn exit_code(error: &anyhow::Error) -> u8 {
    if error.is::<UserError>() || error.is::<UnknownTouchpad>() { EXIT_USER } else { EXIT_FAILURE }
}

/// `config` was read from the file `named`, or from the user's, and is read again on request.
/// `installed` means that this program can open devices that the user's others cannot.
#[tokio::main(flavor = "current_thread")]
async fn run(
    config: Config,
    named: Option<&Path>,
    devices: Devices,
    installed: bool,
) -> anyhow::Result<()> {
    // First, so that a request during the start also ends in a clean stop.
    let mut link = Link::open()?;

    // Otherwise any program could show odial a dial as large as the touchpad, and learn from
    // the dial's actions where the user touches it.
    let known_first = installed;
    let id = (devices.touchpad.vendor, devices.touchpad.product);
    let setup = Setup::new(config, id, known_first)?;
    let devices = devices.check(installed)?;
    let mut presence = presence::connect().await?;

    let (config, layout) = (setup.config.clone(), setup.layout);
    let (mut sources, setups) = Sources::new(setup);
    let desktop = Desktop::connect(&devices.touchpad, setups.clone()).await?;
    let (windows, pointer) = (desktop.windows.clone(), desktop.pointer.clone());

    let result = async {
        let mut previews = link.previews(&desktop, setups.clone())?;
        let (mut touches, output, light) = devices.start()?;
        let (display, updates) = mpsc::unbounded_channel();
        let feed = display::feed(ToDisplay::default(), config.settings.menu_slices, updates);
        let feed = tokio::spawn(feed);
        let settings = config.settings.clone();
        let profile = Arc::new(config.default.clone());
        let mut hardware = Hardware { config, output, light, pointer, display };

        let gesture = if settings.swipe {
            "swipe from the corner icon or hold it"
        } else {
            "hold the corner icon"
        };
        let dial = Dial::new(settings, layout, touches.far_corner(), profile);
        let stop = Notify::new();
        let updating = async {
            loop {
                tokio::select! {
                    control = link.next() => match control {
                        Control::Reload => sources.reload(Setup::load(named, id, known_first)),
                        Control::Stop => stop.notify_one(),
                    },
                    Ok(()) = previews.changed() => {
                        sources.show(previews.borrow_and_update().clone());
                    }
                }
            }
        };
        info!("ready; {gesture} to switch the dial on");
        let result = tokio::select! {
            result = daemon::operate(
                setups, dial, &mut touches, windows, &mut presence, &mut hardware, stop.notified(),
            ) => result,
            never = updating => never,
        };
        drop(hardware);
        let _ = timeout(DISPLAY_TIMEOUT, feed).await;
        result.context("the dial had to stop")
    }
    .await;
    desktop.close().await;
    link.close().await;
    result
}

struct Hardware {
    config: Config,
    output: Output,
    light: Option<Light>,
    pointer: Option<watch::Sender<bool>>,
    display: mpsc::UnboundedSender<Update>,
}

impl Hardware {
    fn switch_light(&mut self, on: bool) {
        if let Some(light) = &self.light
            && let Err(error) = light.set(on)
        {
            warn!("cannot switch the light, so the dial works without it: {error}");
            self.light = None;
        }
    }

    fn show(&self, update: Update) {
        // The feed only ends when this sender is gone.
        let _ = self.display.send(update);
    }
}

impl Machine for Hardware {
    fn use_profile(&mut self, profile: &Arc<Profile>) {
        self.show(Update::Profile(profile.clone()));
    }

    fn arrive(&mut self) -> io::Result<()> {
        // Not earlier, because the new device also shows up for whoever is at the screen.
        self.output.offer(&self.config)?;
        // They may still be on from a run that was killed.
        self.switch_light(false);
        self.show(Update::Switch(false));
        Ok(())
    }

    fn use_config(&mut self, config: &Config) {
        self.config = config.clone();
        self.show(Update::MenuSlices(config.settings.menu_slices));
    }

    fn renew(&mut self) -> io::Result<()> {
        self.output.offer(&self.config)
    }

    fn perform(&mut self, effect: Effect) -> io::Result<()> {
        match effect {
            Effect::Switch(on) => {
                self.switch_light(on);
                info!("dial {}", if on { "on" } else { "off" });
                self.show(Update::Switch(on));
            }
            Effect::HoldPointer(hold) => {
                if let Some(pointer) = &self.pointer {
                    pointer.send_replace(hold);
                }
            }
            Effect::Run(action) => self.output.perform(&action)?,
            Effect::Feedback(feedback) => self.show(Update::Feedback(feedback)),
        }
        Ok(())
    }

    fn is_settings_open(&mut self) -> bool {
        files::is_settings_open(&files::settings_lock())
    }
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use odial::linux::devices::cannot_open;
    use odial::linux::output;

    use super::*;

    #[test]
    fn missing_access_is_for_an_administrator_unless_odial_is_installed() {
        let denied = || io::Error::from(io::ErrorKind::PermissionDenied);
        let error = cannot_open(Path::new("/dev/input/event13"), denied(), false);
        let message = format!("{error:#}");
        assert!(message.contains("event13") && message.contains("administrator"), "{message}");
        assert_eq!(exit_code(&error), 2);
        assert_eq!(exit_code(&cannot_open(Path::new(output::UINPUT), denied(), true)), 1);
        let gone = io::Error::from(io::ErrorKind::NotFound);
        assert_eq!(exit_code(&cannot_open(Path::new(output::UINPUT), gone, false)), 1);
    }
}
