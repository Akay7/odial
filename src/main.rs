use std::io;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::Arc;
use std::time::Duration;

use anyhow::Context;
use clap::Parser;
use odial::config::{Config, Profile};
use odial::daemon::{self, Control, Inputs, Machine, UserError};
use odial::dial::{Dial, Effect};
use odial::display::{self, Update};
use odial::files;
use odial::light::Lamp;
use odial::opener::Opener;
use odial::platform::commands::{ABOUT, Commands};
use odial::platform::desktop::Desktop;
use odial::platform::devices::{Devices, Light};
use odial::platform::files::CONFIG_HELP;
use odial::platform::link::{Link, ToDisplay};
use odial::platform::modifiers::Modifiers;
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

#[derive(Parser)]
#[command(version, about = ABOUT)]
struct Arguments {
    #[arg(long, value_name = "FILE", help = CONFIG_HELP)]
    config: Option<PathBuf>,
    /// Check the configuration and exit
    #[arg(long)]
    check: bool,
    #[command(flatten)]
    commands: Commands,
}

fn main() -> ExitCode {
    let arguments = Arguments::parse();
    if let Some(status) = arguments.commands.run() {
        return status;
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
    let named = arguments.config.as_deref();
    let Some(devices) = devices else { return finish(check(named)) };
    let _log = log::start("odial", granted);
    finish(run(named, devices, granted))
}

fn finish(result: anyhow::Result<()>) -> ExitCode {
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            log::problem("odial", format_args!("{error:#}"));
            ExitCode::from(exit_code(&error))
        }
    }
}

fn check(named: Option<&Path>) -> anyhow::Result<()> {
    for note in load(named)?.ignored {
        eprintln!("odial: ignoring a part of the configuration, {note}");
    }
    println!("The configuration is valid.");
    Ok(())
}

/// Reads the file `named`, or that of the user.
fn load(named: Option<&Path>) -> Result<Config, UserError> {
    files::load_config(named).map_err(UserError::Configuration)
}

fn exit_code(error: &anyhow::Error) -> u8 {
    if error.is::<UserError>() || error.is::<UnknownTouchpad>() { EXIT_USER } else { EXIT_FAILURE }
}

/// Uses the configuration in the file `named`, or in the user's, and reads it again on request.
/// `installed` means that this program can open devices that the user's others cannot.
#[tokio::main(flavor = "current_thread")]
async fn run(
    named: Option<&Path>,
    devices: anyhow::Result<Devices>,
    installed: bool,
) -> anyhow::Result<()> {
    // First, so that a request during the start also ends in a clean stop, and one to reload does
    // not come between reading the file and this.
    let mut link = Link::open()?;
    let config = load(named)?;
    config.warn_of_ignored();
    let devices = devices?;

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
    let wants_dial = desktop.dial.clone();
    let switch = desktop.switch.clone();

    let result = async {
        let mut previews = link.previews(&desktop, setups.clone())?;
        let (mut touches, mut output, light) = devices.start(&desktop)?;
        let mut keys = Modifiers::new();
        output.follow(&keys, &desktop);
        let (display, updates) = mpsc::unbounded_channel();
        let feed = display::feed(ToDisplay::default(), config.settings.menu_slices, updates);
        let feed = tokio::spawn(feed);
        let settings = config.settings.clone();
        let profile = Arc::new(config.default.clone());
        let light = Lamp::new(light.map(set), switch.clone());
        let opener = Opener::default();
        let mut hardware = Hardware {
            config,
            output,
            light,
            wants_dial,
            is_on: false,
            leaves_dial: false,
            pointer,
            display,
            settings: opener,
        };

        let switching = if switch.borrow().is_some() {
            "the driver of the touchpad switches the dial"
        } else {
            "swipe from the corner icon to switch the dial on"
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
        info!("ready; {switching}");
        let inputs = Inputs { setups, windows, switch };
        let result = tokio::select! {
            result = daemon::operate(
                inputs, dial, &mut touches, &mut keys, &mut presence, &mut hardware,
                stop.notified(),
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

struct Hardware<Set> {
    config: Config,
    output: Output,
    light: Lamp<Set>,
    /// Part of the desktop, like `pointer`.
    wants_dial: Option<watch::Sender<bool>>,
    /// Whether the dial is on, and whether the active app is to have that of Windows.
    is_on: bool,
    leaves_dial: bool,
    pointer: Option<watch::Sender<bool>>,
    display: mpsc::UnboundedSender<Update>,
    settings: Opener,
}

fn set(light: Light) -> impl FnMut(bool) -> io::Result<()> {
    move |on| light.set(on)
}

impl<Set> Hardware<Set> {
    fn show(&self, update: Update) {
        // The feed only ends when this sender is gone.
        let _ = self.display.send(update);
    }

    fn tell_desktop(&self) {
        if let Some(wants_dial) = &self.wants_dial {
            wants_dial.send_replace(self.is_on && !self.leaves_dial);
        }
    }
}

impl<Set: FnMut(bool) -> io::Result<()>> Machine for Hardware<Set> {
    fn use_profile(&mut self, profile: &Arc<Profile>) {
        self.leaves_dial = profile.windows_dial;
        self.tell_desktop();
        self.show(Update::Profile(profile.clone()));
    }

    fn arrive(&mut self) -> io::Result<()> {
        // Not earlier, because the new device also shows up for whoever is at the screen.
        self.output.offer(&self.config)?;
        // They may still be on from a run that was killed.
        self.light.switch(false);
        self.show(Update::Switch(false));
        Ok(())
    }

    fn leave(&mut self) -> io::Result<()> {
        self.output.withdraw()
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
                self.light.switch(on);
                self.is_on = on;
                self.tell_desktop();
                info!("dial {}", if on { "on" } else { "off" });
                self.show(Update::Switch(on));
            }
            Effect::HoldPointer(hold) => {
                if let Some(pointer) = &self.pointer {
                    pointer.send_replace(hold);
                }
            }
            Effect::Run(action) => self.output.perform(&action)?,
            Effect::Wheel(grip) => self.output.grip(grip)?,
            Effect::OpenSettings => {
                if let Err(error) = self.settings.open() {
                    warn!("{error}");
                }
            }
            Effect::Feedback(feedback) => self.show(Update::Feedback(feedback)),
        }
        Ok(())
    }

    fn use_front(&mut self, is_settings: bool) {
        self.show(Update::Front { is_settings });
    }

    fn use_keys(&mut self, are_told: bool) {
        self.show(Update::KeysTold(are_told));
    }

    fn is_settings_open(&mut self) -> bool {
        self.settings.is_open()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_only_the_user_can_fix_has_its_own_status() {
        assert_eq!(exit_code(&UserError::AlreadyRunning.into()), 2);
        let missing = load(Some(Path::new("/nonexistent/my.toml"))).unwrap_err().into();
        assert_eq!(exit_code(&missing), 2);
        assert!(format!("{missing:#}").starts_with("cannot read /nonexistent/my.toml: "));
        assert_eq!(exit_code(&io::Error::other("lost").into()), 1);
    }

    type Switch = fn(bool) -> io::Result<()>;

    /// Without devices, and with settings that are not in this folder.
    fn hardware(folder: &Path, display: mpsc::UnboundedSender<Update>) -> Hardware<Switch> {
        #[cfg(target_os = "linux")]
        let output = {
            let nothing = Path::new("/dev/null");
            Output::new(odial::linux::output::Uinput::open(nothing).unwrap())
        };
        #[cfg(target_os = "windows")]
        let output = Output::new();
        Hardware {
            config: Config::parse("").unwrap(),
            output,
            light: Lamp::new(None::<Switch>, watch::channel(None).1),
            wants_dial: None,
            is_on: false,
            leaves_dial: false,
            pointer: None,
            display,
            settings: Opener::new(folder.join("missing"), folder.join("lock")),
        }
    }

    #[test]
    fn missing_settings_do_not_stop_the_dial() {
        let folder = tempfile::tempdir().unwrap();
        let mut hardware = hardware(folder.path(), mpsc::unbounded_channel().0);
        assert!(hardware.perform(Effect::OpenSettings).is_ok());
    }

    #[test]
    fn the_desktop_learns_whether_the_dial_is_on() {
        let folder = tempfile::tempdir().unwrap();
        let mut hardware = hardware(folder.path(), mpsc::unbounded_channel().0);
        let (wants_dial, is_on) = watch::channel(false);
        hardware.wants_dial = Some(wants_dial);
        for on in [true, false] {
            hardware.perform(Effect::Switch(on)).unwrap();
            assert_eq!(*is_on.borrow(), on);
        }
    }

    #[test]
    fn the_desktop_learns_when_windows_may_have_the_dial() {
        let folder = tempfile::tempdir().unwrap();
        let mut hardware = hardware(folder.path(), mpsc::unbounded_channel().0);
        let (wants_dial, is_wanted) = watch::channel(false);
        hardware.wants_dial = Some(wants_dial);
        let other = Arc::new(Config::parse("").unwrap().default);
        let left = Arc::new(Profile { windows_dial: true, ..(*other).clone() });
        hardware.use_profile(&left);
        hardware.perform(Effect::Switch(true)).unwrap();
        assert!(!*is_wanted.borrow());
        hardware.use_profile(&other);
        assert!(*is_wanted.borrow());
        hardware.use_profile(&left);
        assert!(!*is_wanted.borrow(), "at once, without another effect");
        hardware.perform(Effect::Switch(false)).unwrap();
        hardware.use_profile(&other);
        assert!(!*is_wanted.borrow(), "the dial is off");
    }

    #[test]
    fn the_display_learns_whether_keys_are_told() {
        let (sender, mut updates) = mpsc::unbounded_channel();
        let folder = tempfile::tempdir().unwrap();
        let mut hardware = hardware(folder.path(), sender);
        for are_told in [true, false] {
            hardware.use_keys(are_told);
            let update = updates.try_recv();
            assert!(matches!(update, Ok(Update::KeysTold(told)) if told == are_told), "{update:?}");
        }
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn missing_access_is_for_an_administrator_unless_odial_is_installed() {
        use odial::linux::devices::cannot_open;
        use odial::linux::output;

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
