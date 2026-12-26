use std::fs::File;
use std::io;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::Arc;
use std::time::Duration;

use anyhow::{Context, anyhow, bail};
use clap::Parser;
use nix::unistd::getuid;
use odial::config::{Active, Config, Profile};
use odial::daemon::{self, Machine};
use odial::dial::{Dial, Effect};
use odial::display::{self, Update};
use odial::files;
use odial::kde::{self, PointerHold, Reports};
use odial::light::Light;
use odial::log;
use odial::opener::Opener;
use odial::output::{self, Output};
use odial::privilege::with_granted_group;
use odial::session::{self, ActiveUser};
use odial::setup::{Setup, Sources, UnknownTouchpad};
use odial::touchpad::{self, TouchReader, Touchpad};
use tokio::signal::unix::{SignalKind, signal};
use tokio::sync::{mpsc, watch};
use tokio::task::JoinHandle;
use tokio::time::timeout;
use tracing::{info, warn};
use tracing_subscriber::EnvFilter;
use tracing_subscriber::util::SubscriberInitExt;
use zbus::Connection;
use zbus::connection::Builder;

/// For what only the user can fix, so systemd is told not to try again. `clap` uses it too.
const EXIT_USER: u8 = 2;
const EXIT_FAILURE: u8 = 1;

const CONNECT_TIMEOUT: Duration = Duration::from_secs(5);
/// Enough to read a value and send the last message to the display.
const DISPLAY_TIMEOUT: Duration = Duration::from_secs(1);

#[derive(Debug, thiserror::Error)]
enum UserError {
    #[error(
        "may not open {}. An administrator has to set odial up once for this computer, see \
         \"Install\" in its README. Then start the installed program, not a copy of it", .0.display()
    )]
    NoAccess(PathBuf),
    #[error("odial is already running")]
    AlreadyRunning,
}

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
}

fn main() -> ExitCode {
    let arguments = Arguments::parse();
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
    let filter = EnvFilter::try_from_env("ODIAL_LOG").unwrap_or_else(|_| "odial=info".into());
    log::subscriber(filter, granted, io::stderr).init();

    let config = match files::load_config(arguments.config.as_deref()) {
        Ok(config) => config,
        Err(error) => {
            eprintln!("odial: {error:#}");
            return ExitCode::from(EXIT_USER);
        }
    };
    config.warn_of_ignored();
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

fn exit_code(error: &anyhow::Error) -> u8 {
    if error.is::<UserError>() || error.is::<UnknownTouchpad>() { EXIT_USER } else { EXIT_FAILURE }
}

fn cannot_open(path: &Path, error: io::Error, installed: bool) -> anyhow::Error {
    match error.kind() {
        io::ErrorKind::PermissionDenied if !installed => UserError::NoAccess(path.into()).into(),
        // With the group, access may only be late: a device that has just come back first
        // belongs to root. So this is worth trying again.
        _ => anyhow!(error).context(format!("cannot open {}", path.display())),
    }
}

/// The devices, opened before anything is known about the configuration. Errors wait until it
/// is clear that they matter.
struct Devices {
    touchpad: Touchpad,
    events: io::Result<File>,
    uinput: io::Result<File>,
    light: Option<io::Result<Light>>,
}

impl Devices {
    fn open() -> anyhow::Result<Self> {
        let touchpad = touchpad::find(Path::new(touchpad::SYS_CLASS_INPUT))?
            .context("no ASUS touchpad found")?;
        Ok(Self {
            events: touchpad::open(&touchpad.event),
            uinput: output::open(),
            light: touchpad.hidraw.as_deref().map(Light::open),
            touchpad,
        })
    }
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
    // First, so that a signal during the start also ends in a clean stop.
    let mut terminate = signal(SignalKind::terminate())?;
    let mut interrupt = signal(SignalKind::interrupt())?;
    let mut hangup = signal(SignalKind::hangup())?;
    let mut reload = signal(SignalKind::user_defined1())?;
    let stop = async {
        tokio::select! {
            _ = terminate.recv() => {}
            _ = interrupt.recv() => {}
            _ = hangup.recv() => {}
        }
    };

    let Devices { touchpad, events, uinput, light } = devices;
    // Otherwise any program could show odial a dial as large as the touchpad, and learn from
    // the dial's actions where the user touches it.
    let known_first = installed;
    let id = (touchpad.vendor, touchpad.product);
    let setup = Setup::new(config, id, known_first)?;
    let events = events.map_err(|error| cannot_open(&touchpad.event, error, installed))?;
    let uinput =
        uinput.map_err(|error| cannot_open(Path::new(output::UINPUT), error, installed))?;
    info!("using {} at {}", touchpad.name, touchpad.event.display());

    let user = getuid().as_raw();
    let presence = async {
        let login_manager = session::connect(session::system_bus()).await?;
        ActiveUser::new(&login_manager, user).await
    };
    let mut presence = timeout(CONNECT_TIMEOUT, presence)
        .await
        .context("the login manager does not answer")?
        .context("cannot ask the login manager who is at the screen")?;

    let (config, layout) = (setup.config.clone(), setup.layout);
    let (mut sources, setups) = Sources::new(setup);
    let desktop = match Desktop::connect(&touchpad.event, setups.clone()).await {
        Ok(desktop) => Some(desktop),
        Err(zbus::Error::NameTaken) => bail!(UserError::AlreadyRunning),
        Err(error) => {
            warn!(
                "no KDE, so there are no functions per application, and the pointer moves while the dial turns: {error}"
            );
            None
        }
    };
    let (windows, mut previews) = match &desktop {
        Some(Desktop { reports, .. }) => (reports.windows.clone(), reports.previews.clone()),
        None => (watch::channel(Active::default()).1, watch::channel(None).1),
    };
    let pointer = desktop.as_ref().map(|desktop| desktop.pointer.clone());

    let result = async {
        let mut reader = TouchReader::new(events)
            .with_context(|| format!("cannot read {}", touchpad.event.display()))?;
        let (display, updates) = mpsc::unbounded_channel();
        let feed =
            display::feed(files::display_socket(), user, config.settings.menu_slices, updates);
        let feed = tokio::spawn(feed);
        let light = usable_light(light);
        let settings = config.settings.clone();
        let profile = Arc::new(config.default.clone());
        let output = Output::new(uinput);
        let mut hardware =
            Hardware { config, output, light, pointer, display, settings: Opener::default() };

        let gesture = if settings.swipe {
            "swipe from the corner icon or hold it"
        } else {
            "hold the corner icon"
        };
        let dial = Dial::new(settings, layout, reader.far_corner(), profile);
        let updating = async {
            loop {
                tokio::select! {
                    Some(()) = reload.recv() => {
                        sources.reload(Setup::load(named, id, known_first));
                    }
                    Ok(()) = previews.changed() => {
                        sources.show(previews.borrow_and_update().clone());
                    }
                    else => std::future::pending().await,
                }
            }
        };
        info!("ready; {gesture} to switch the dial on");
        let result = tokio::select! {
            result = daemon::operate(
                setups, dial, &mut reader, windows, &mut presence, &mut hardware, stop,
            ) => result,
            never = updating => never,
        };
        drop(hardware);
        let _ = timeout(DISPLAY_TIMEOUT, feed).await;
        result.context("the dial had to stop")
    }
    .await;
    if let Some(desktop) = desktop {
        desktop.close().await;
    }
    result
}

fn usable_light(light: Option<io::Result<Light>>) -> Option<Light> {
    let Some(light) = light else {
        warn!("the touchpad has no hidraw device, so the dial works without its light");
        return None;
    };
    light
        .inspect_err(|error| {
            warn!("cannot open the light (hidraw), so the dial works without it: {error}")
        })
        .ok()
}

/// The connection to KDE and the tasks that use it.
struct Desktop {
    connection: Connection,
    reports: Reports,
    pointer: watch::Sender<bool>,
    pointer_task: JoinHandle<()>,
    script: PathBuf,
    script_task: JoinHandle<()>,
}

impl Desktop {
    async fn connect(event: &Path, setups: watch::Receiver<Arc<Setup>>) -> zbus::Result<Self> {
        let connecting = async {
            let (connection, reports) = kde::connect(Builder::session(), setups).await?;
            kde::claim_name(&connection).await?;
            zbus::Result::Ok((connection, reports))
        };
        let (connection, reports) = timeout(CONNECT_TIMEOUT, connecting)
            .await
            .map_err(|_| zbus::Error::Failure("the session bus does not answer".into()))??;

        let state = files::user_directory("XDG_STATE_HOME", ".local/state")
            .map_err(|error| zbus::Error::Failure(error.to_string()))?;
        let mut hold = PointerHold::new(&connection, event, state.join("pointer-held")).await?;
        if let Err(error) = hold.recover().await {
            warn!("cannot give the touchpad back after an earlier crash: {error}");
        }
        let (pointer, wanted) = watch::channel(false);
        let pointer_task = tokio::spawn(hold.follow(wanted));

        let script = files::runtime_directory().join("odial-active-window.js");
        let script_task = tokio::spawn({
            let (connection, script) = (connection.clone(), script.clone());
            async move {
                if let Err(error) = kde::keep_script_loaded(&connection, &script).await {
                    warn!("no longer following the active window: {error}");
                }
            }
        });
        Ok(Self { connection, reports, pointer, pointer_task, script, script_task })
    }

    /// Gives the pointer back and removes the script from KWin.
    async fn close(self) {
        drop(self.pointer);
        if let Err(error) = self.pointer_task.await {
            warn!("holding the pointer failed: {error}");
        }
        self.script_task.abort();
        if let Err(error) = kde::unload_script(&self.connection, &self.script).await {
            warn!("cannot remove the script from KWin: {error}");
        }
    }
}

struct Hardware {
    config: Config,
    output: Output,
    light: Option<Light>,
    pointer: Option<watch::Sender<bool>>,
    display: mpsc::UnboundedSender<Update>,
    settings: Opener,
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

    fn is_settings_open(&mut self) -> bool {
        self.settings.is_open()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_settings_do_not_stop_the_dial() {
        let missing = tempfile::tempdir().unwrap();
        let mut hardware = Hardware {
            config: Config::parse("").unwrap(),
            output: Output::new(File::open("/dev/null").unwrap()),
            light: None,
            pointer: None,
            display: mpsc::unbounded_channel().0,
            settings: Opener::new(missing.path().join("missing"), missing.path().join("lock")),
        };
        assert!(hardware.perform(Effect::OpenSettings).is_ok());
    }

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
