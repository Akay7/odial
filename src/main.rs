use std::env;
use std::fs::File;
use std::io;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::Arc;
use std::time::Duration;

use anyhow::{Context, anyhow, bail};
use clap::Parser;
use evdev::uinput::VirtualDeviceBuilder;
use nix::unistd::getuid;
use odial::config::{Config, Profile, Window};
use odial::daemon::{self, Machine};
use odial::dial::{Dial, Effect};
use odial::display::{self, Update};
use odial::kde::{self, PointerHold};
use odial::light::Light;
use odial::log;
use odial::output::{self, Output};
use odial::privilege::with_granted_group;
use odial::session::{self, ActiveUser};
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

const UINPUT: &str = "/dev/uinput";

const CONNECT_TIMEOUT: Duration = Duration::from_secs(5);
/// Enough to read a value and send the last message to the display.
const DISPLAY_TIMEOUT: Duration = Duration::from_secs(1);

#[derive(Debug, thiserror::Error)]
enum UserError {
    #[error("the touchpad {0:04x}:{1:04x} is not known; describe it in the [layout] section")]
    UnknownTouchpad(u16, u16),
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

    let config = match load_config(arguments.config) {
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
    match devices.and_then(|devices| run(&config, devices, granted)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("odial: {error:#}");
            ExitCode::from(exit_code(&error))
        }
    }
}

fn exit_code(error: &anyhow::Error) -> u8 {
    if error.is::<UserError>() { EXIT_USER } else { EXIT_FAILURE }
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
    uinput: io::Result<VirtualDeviceBuilder<'static>>,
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

/// Reads the named file, or the user's file if there is one, or else uses the defaults.
fn load_config(named: Option<PathBuf>) -> anyhow::Result<Config> {
    let (path, required) = match named {
        Some(path) => (path, true),
        None => (user_directory("XDG_CONFIG_HOME", ".config")?.join("config.toml"), false),
    };
    let text = match std::fs::read_to_string(&path) {
        Err(error) if error.kind() == io::ErrorKind::NotFound && !required => String::new(),
        text => text.with_context(|| format!("cannot read {}", path.display()))?,
    };
    Config::parse(&text).with_context(|| format!("{} is invalid", path.display()))
}

/// odial's directory below an XDG base directory or its default in the home directory.
fn user_directory(variable: &str, default: &str) -> anyhow::Result<PathBuf> {
    let base = match env::var_os(variable).map(PathBuf::from).filter(|path| path.is_absolute()) {
        Some(base) => base,
        None => PathBuf::from(env::var_os("HOME").context("HOME is not set")?).join(default),
    };
    Ok(base.join("odial"))
}

/// `installed` means that this program can open devices that the user's others cannot.
#[tokio::main(flavor = "current_thread")]
async fn run(config: &Config, devices: Devices, installed: bool) -> anyhow::Result<()> {
    // First, so that a signal during the start also ends in a clean stop.
    let mut terminate = signal(SignalKind::terminate())?;
    let mut interrupt = signal(SignalKind::interrupt())?;
    let mut hangup = signal(SignalKind::hangup())?;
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
    let Some(layout) = config.layout_for(touchpad.vendor, touchpad.product, installed) else {
        bail!(UserError::UnknownTouchpad(touchpad.vendor, touchpad.product));
    };
    if config.layout.is_some_and(|configured| configured != layout) {
        warn!("ignoring the [layout] section, because an installed odial knows this touchpad");
    }
    let events = events.map_err(|error| cannot_open(&touchpad.event, error, installed))?;
    let uinput = uinput.map_err(|error| cannot_open(Path::new(UINPUT), error, installed))?;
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

    let desktop = match Desktop::connect(&touchpad.event).await {
        Ok(desktop) => Some(desktop),
        Err(zbus::Error::NameTaken) => bail!(UserError::AlreadyRunning),
        Err(error) => {
            warn!(
                "no KDE, so there are no functions per application, and the pointer moves while the dial turns: {error}"
            );
            None
        }
    };
    let windows = match &desktop {
        Some(desktop) => desktop.windows.clone(),
        None => watch::channel(Window::default()).1,
    };
    let pointer = desktop.as_ref().map(|desktop| desktop.pointer.clone());

    let result = async {
        let mut reader = TouchReader::new(events)
            .with_context(|| format!("cannot read {}", touchpad.event.display()))?;
        let (display, updates) = mpsc::unbounded_channel();
        let feed =
            display::feed(display::SOCKET.into(), user, config.settings.menu_slices, updates);
        let feed = tokio::spawn(feed);
        let light = usable_light(light);
        let mut hardware =
            Hardware { config, uinput: Some(uinput), output: None, light, pointer, display };

        let profile = Arc::new(config.default.clone());
        let dial = Dial::new(config.settings.clone(), layout, reader.width(), profile);
        info!("ready; hold the corner icon to switch the dial on");
        let result =
            daemon::operate(config, dial, &mut reader, windows, &mut presence, &mut hardware, stop)
                .await;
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
    windows: watch::Receiver<Window>,
    pointer: watch::Sender<bool>,
    pointer_task: JoinHandle<()>,
    script: PathBuf,
    script_task: JoinHandle<()>,
}

impl Desktop {
    async fn connect(event: &Path) -> zbus::Result<Self> {
        let connecting = async {
            let (connection, windows) = kde::connect(Builder::session()).await?;
            kde::claim_name(&connection).await?;
            zbus::Result::Ok((connection, windows))
        };
        let (connection, windows) = timeout(CONNECT_TIMEOUT, connecting)
            .await
            .map_err(|_| zbus::Error::Failure("the session bus does not answer".into()))??;

        let state = user_directory("XDG_STATE_HOME", ".local/state")
            .map_err(|error| zbus::Error::Failure(error.to_string()))?;
        let mut hold = PointerHold::new(&connection, event, state.join("pointer-held")).await?;
        if let Err(error) = hold.recover().await {
            warn!("cannot give the touchpad back after an earlier crash: {error}");
        }
        let (pointer, wanted) = watch::channel(false);
        let pointer_task = tokio::spawn(hold.follow(wanted));

        let runtime = env::var_os("XDG_RUNTIME_DIR").map_or_else(env::temp_dir, PathBuf::from);
        let script = runtime.join("odial-active-window.js");
        let script_task = tokio::spawn({
            let (connection, script) = (connection.clone(), script.clone());
            async move {
                if let Err(error) = kde::keep_script_loaded(&connection, &script).await {
                    warn!("no longer following the active window: {error}");
                }
            }
        });
        Ok(Self { connection, windows, pointer, pointer_task, script, script_task })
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

struct Hardware<'a> {
    config: &'a Config,
    /// Until there is an `output`.
    uinput: Option<VirtualDeviceBuilder<'static>>,
    output: Option<Output>,
    light: Option<Light>,
    pointer: Option<watch::Sender<bool>>,
    display: mpsc::UnboundedSender<Update>,
}

impl Hardware<'_> {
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

impl Machine for Hardware<'_> {
    fn use_profile(&mut self, profile: &Arc<Profile>) {
        self.show(Update::Profile(profile.clone()));
    }

    fn arrive(&mut self) -> io::Result<()> {
        // Not earlier, because the new device also shows up for whoever is at the screen.
        if let Some(uinput) = self.uinput.take() {
            self.output = Some(Output::new(uinput, self.config)?);
        }
        // They may still be on from a run that was killed.
        self.switch_light(false);
        self.show(Update::Switch(false));
        Ok(())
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
            Effect::Run(action) => {
                if let Some(output) = &mut self.output {
                    output.perform(&action)?;
                }
            }
            Effect::Feedback(feedback) => self.show(Update::Feedback(feedback)),
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_access_is_for_an_administrator_unless_odial_is_installed() {
        let denied = || io::Error::from(io::ErrorKind::PermissionDenied);
        let error = cannot_open(Path::new("/dev/input/event13"), denied(), false);
        let message = format!("{error:#}");
        assert!(message.contains("event13") && message.contains("administrator"), "{message}");
        assert_eq!(exit_code(&error), 2);
        assert_eq!(exit_code(&cannot_open(Path::new(UINPUT), denied(), true)), 1);
        let gone = io::Error::from(io::ErrorKind::NotFound);
        assert_eq!(exit_code(&cannot_open(Path::new(UINPUT), gone, false)), 1);
    }
}
