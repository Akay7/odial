//! KDE Plasma: the active window, and keeping the pointer still.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;
use std::{fs, io};

use tokio::sync::watch;
use tracing::warn;
use zbus::connection::Builder;
use zbus::fdo::RequestNameFlags;
use zbus::proxy::CacheProperties;
use zbus::{Connection, interface, proxy};

use super::link;
use crate::config::{Active, Need, Window};
use crate::preview::Preview;
use crate::setup::Setup;

pub const BUS_NAME: &str = "org.odial.Daemon";
/// The class of the settings window, which is its application id.
pub const SETTINGS_WINDOW: &str = "odial-settings";
const SCRIPT_NAME: &str = "odial-active-window";
const WINDOW_PATH: &str = "/org/odial/ActiveWindow";

/// Runs inside KWin. Numbers are sent as text because `callDBus` turns them into doubles.
///
/// It also keeps the settings window above others while it is active. Otherwise the dial, which
/// stays on the screen, could cover it. And it tells when all settings windows are minimised, or
/// not any more.
const SCRIPT: &str = r#"
let current = null;
function report() {
    callDBus("org.odial.Daemon", "/org/odial/ActiveWindow", "org.odial.ActiveWindow", "Update",
             current ? String(current.caption || "") : "",
             current ? String(current.pid || 0) : "0",
             current ? String(current.resourceClass || "") : "");
}
function isSettings(window) {
    return String(window.resourceClass) === "odial-settings";
}
function keepAbove(window, above) {
    if (window && isSettings(window)) {
        try { window.keepAbove = above; } catch (error) {}
    }
}
function activated(window) {
    if (current) {
        keepAbove(current, false);
        try { current.captionChanged.disconnect(report); } catch (error) {}
    }
    current = window;
    keepAbove(window, true);
    if (window) {
        window.captionChanged.connect(report);
    }
    report();
}
workspace.windowActivated.connect(activated);
activated(workspace.activeWindow);

// Not known yet, so that odial is told in any case. It may know something old.
let hidden = null;
function reportSettings() {
    // The other list still has a window that has just closed.
    const settings = workspace.windowList().filter(isSettings);
    const now = settings.length > 0 && settings.every(window => window.minimized);
    if (now !== hidden) {
        hidden = now;
        callDBus("org.odial.Daemon", "/org/odial/ActiveWindow", "org.odial.ActiveWindow", "HideSettings", now);
    }
}
function added(window) {
    if (isSettings(window)) {
        window.minimizedChanged.connect(reportSettings);
        reportSettings();
    }
}
workspace.windowAdded.connect(added);
workspace.windowRemoved.connect(reportSettings);
workspace.stackingOrder.forEach(added);
reportSettings();
"#;

const PLACE_NAME: &str = "odial-window-place";
/// Tells where the middle of the active window is and how large all screens are together. This is
/// a script of its own, because a window that is moved has much to tell, and few need it.
const PLACE_SCRIPT: &str = r#"
let current = null;
function report() {
    // Without the title bar.
    const place = current ? current.clientGeometry : null;
    const screens = workspace.virtualScreenSize;
    const numbers = place ? [place.x + place.width / 2, place.y + place.height / 2] : [];
    callDBus("org.odial.Daemon", "/org/odial/ActiveWindow", "org.odial.ActiveWindow", "Place",
             numbers.concat([screens.width, screens.height]).join(" "));
}
function activated(window) {
    if (current) {
        try { current.frameGeometryChanged.disconnect(report); } catch (error) {}
    }
    current = window;
    if (window) {
        window.frameGeometryChanged.connect(report);
    }
    report();
}
workspace.windowActivated.connect(activated);
workspace.virtualScreenSizeChanged.connect(report);
activated(workspace.activeWindow);
"#;

/// Brings the settings window to the front.
const RAISE_NAME: &str = "odial-raise-settings";
const RAISE_SCRIPT: &str = r#"
const settings = workspace.stackingOrder.filter(window => String(window.resourceClass) === "odial-settings").pop();
if (settings) {
    settings.minimized = false;
    workspace.activeWindow = settings;
}
"#;
/// KWin reads a script a moment after it is told to.
const RAISE_TIME: Duration = Duration::from_secs(1);

/// A KWin that hangs must not hang odial.
const CALL_TIMEOUT: Duration = Duration::from_secs(2);
const SCRIPT_RETRY_DELAY: Duration = Duration::from_secs(2);
const RETRY_DELAY: Duration = Duration::from_millis(250);
/// How often to try to give the touchpad back when the driver stops.
const LAST_TRIES: u32 = 10;
/// How often to try to switch the acceleration off after the first time.
const ACCELERATION_TRIES: u32 = 20;

#[proxy(
    interface = "org.kde.kwin.Scripting",
    default_service = "org.kde.KWin",
    default_path = "/Scripting"
)]
trait Scripting {
    #[zbus(name = "loadScript")]
    fn load_script(&self, path: &str, name: &str) -> zbus::Result<i32>;
    #[zbus(name = "unloadScript")]
    fn unload_script(&self, name: &str) -> zbus::Result<bool>;
    /// Runs every loaded script that is not running yet.
    #[zbus(name = "start")]
    fn start(&self) -> zbus::Result<()>;
}

#[proxy(interface = "org.kde.KWin.InputDevice", default_service = "org.kde.KWin")]
trait InputDevice {
    #[zbus(property, name = "enabled")]
    fn enabled(&self) -> zbus::Result<bool>;
    #[zbus(property, name = "enabled")]
    fn set_enabled(&self, enabled: bool) -> zbus::Result<()>;
    #[zbus(property, name = "pointerAccelerationProfileFlat")]
    fn set_acceleration_off(&self, off: bool) -> zbus::Result<()>;
}

/// Where the active window is, in the units of the desktop.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Place {
    /// Of the window, seen from the top left corner of all screens together.
    pub middle: (f64, f64),
    /// The size of all screens together.
    pub screens: (f64, f64),
}

impl Place {
    /// Without a window, it is the middle of all screens.
    fn parse(text: &str) -> Option<Self> {
        let numbers: Result<Vec<f64>, _> = text.split(' ').map(str::parse).collect();
        let (middle, screens) = match numbers.ok()?[..] {
            [x, y, width, height] => ((x, y), (width, height)),
            [width, height] => ((width / 2.0, height / 2.0), (width, height)),
            _ => return None,
        };
        let is_usable = [middle.0, middle.1, screens.0, screens.1].into_iter().all(f64::is_finite)
            && screens.0 > 0.0
            && screens.1 > 0.0;
        is_usable.then_some(Self { middle, screens })
    }
}

struct ActiveWindow {
    active: watch::Sender<Active>,
    place: watch::Sender<Option<Place>>,
}

// Not spawned, so that reports are handled in the order they arrive.
#[interface(name = "org.odial.ActiveWindow", spawn = false)]
impl ActiveWindow {
    fn update(&self, caption: String, pid: &str, class: String) {
        let is_settings = class == SETTINGS_WINDOW;
        let window =
            (!is_settings).then(|| Window { class, executable: executable(pid), title: caption });
        self.active.send_if_modified(|current| {
            let new = current.after(window);
            let changed = *current != new;
            *current = new;
            changed
        });
    }

    /// Whether every settings window is minimised.
    fn hide_settings(&self, hidden: bool) {
        self.active.send_if_modified(|current| {
            std::mem::replace(&mut current.are_settings_hidden, hidden) != hidden
        });
    }

    /// The middle of the active window, if there is one, and the size of all screens.
    fn place(&self, numbers: &str) {
        self.place.send_replace(Place::parse(numbers));
    }
}

/// The path of a process's executable, or nothing if it is gone or not ours to see.
fn executable(pid: &str) -> String {
    match pid.parse::<u32>() {
        Ok(pid) => fs::read_link(format!("/proc/{pid}/exe"))
            .map(|path| {
                let path = path.to_string_lossy();
                // Linux adds this if the file was replaced meanwhile, such as by an update.
                path.strip_suffix(" (deleted)").unwrap_or(&path).to_owned()
            })
            .unwrap_or_default(),
        Err(_) => String::new(),
    }
}

/// What arrives over D-Bus.
pub struct Reports {
    pub windows: watch::Receiver<Active>,
    /// Only while `keep_place_known` is at work.
    pub places: watch::Receiver<Option<Place>>,
    pub previews: watch::Receiver<Option<Preview>>,
}

/// Connects to D-Bus and offers the interfaces that the KWin script and the settings window
/// report to.
///
/// They are part of the builder because `zbus` would otherwise start to listen a moment
/// later, and could miss the first report.
pub async fn connect(
    builder: Builder<'_>,
    setups: watch::Receiver<Arc<Setup>>,
) -> zbus::Result<(Connection, Reports)> {
    let (active, windows) = watch::channel(Active::default());
    let (place, places) = watch::channel(None);
    let builder = builder.serve_at(WINDOW_PATH, ActiveWindow { active, place });
    let (builder, previews) = link::serve(builder, setups, windows.clone());
    let connection = builder.method_timeout(CALL_TIMEOUT).build().await?;
    Ok((connection, Reports { windows, places, previews }))
}

/// Takes odial's name on the bus. Fails with `NameTaken` if another instance has it.
pub async fn claim_name(connection: &Connection) -> zbus::Result<()> {
    // By default, `zbus` would take the name away from the other instance.
    let flags = RequestNameFlags::DO_NOT_QUEUE;
    connection.request_name_with_flags(BUS_NAME, flags).await.map(drop)
}

/// Writes the KWin script to `path` and starts it, replacing one left by an earlier run.
pub async fn load_script(connection: &Connection, path: &Path) -> zbus::Result<()> {
    run_script(connection, path, SCRIPT_NAME, SCRIPT).await
}

/// Makes an open settings window visible and active, with the menu for the window used before
/// unless it was the active one already. The script for it goes to `path`.
pub async fn raise_settings(builder: Builder<'_>, path: &Path) -> zbus::Result<()> {
    let connection = builder.method_timeout(CALL_TIMEOUT).build().await?;
    // Before the script changes it.
    let was_active = link::is_active(&connection).await;
    let raised = async {
        run_script(&connection, path, RAISE_NAME, RAISE_SCRIPT).await?;
        if let Ok(false) = was_active {
            // Only the menu in the window would be missing.
            let _ = link::recall(&connection).await;
        }
        tokio::time::sleep(RAISE_TIME).await;
        ScriptingProxy::new(&connection).await?.unload_script(RAISE_NAME).await
    };
    let raised = raised.await;
    remove_if_present(path)?;
    raised.map(drop)
}

async fn run_script(
    connection: &Connection,
    path: &Path,
    name: &str,
    script: &str,
) -> zbus::Result<()> {
    fs::write(path, script)?;
    let scripting = ScriptingProxy::new(connection).await?;
    scripting.unload_script(name).await?;
    let id = scripting.load_script(&path.to_string_lossy(), name).await?;
    if id < 0 {
        return Err(zbus::Error::Failure("KWin refused the window script".into()));
    }
    // Not `run` on `/Scripting/Script{id}`: KWin reuses ids, so that can be another script.
    scripting.start().await
}

pub async fn unload_script(connection: &Connection, path: &Path) -> zbus::Result<()> {
    remove_script(connection, path, SCRIPT_NAME).await
}

async fn remove_script(connection: &Connection, path: &Path, name: &str) -> zbus::Result<()> {
    let unloaded = ScriptingProxy::new(connection).await?.unload_script(name).await;
    remove_if_present(path)?;
    unloaded.map(drop)
}

/// Loads the script now and whenever KWin starts again. Only returns with an error.
pub async fn keep_script_loaded(connection: &Connection, path: &Path) -> zbus::Result<()> {
    const PROBLEM: &str = "cannot follow the active window yet, using the default functions";
    keep_loaded(connection, path, SCRIPT_NAME, SCRIPT, PROBLEM).await
}

/// Lets KWin tell where the active window is, as long as a wheel of the configuration needs that.
/// The script for it goes to `path`. Ends with the configurations.
pub async fn keep_place_known(
    connection: &Connection,
    path: &Path,
    mut setups: watch::Receiver<Arc<Setup>>,
) -> zbus::Result<()> {
    const PROBLEM: &str =
        "cannot learn where windows are yet, so a radial menu uses the middle of the screen";
    let needs_place = |setup: &Arc<Setup>| setup.config.needs(Need::Cursor);
    while setups.wait_for(needs_place).await.is_ok() {
        let gone = tokio::select! {
            result = keep_loaded(connection, path, PLACE_NAME, PLACE_SCRIPT, PROBLEM) => return result,
            gone = setups.wait_for(|setup| !needs_place(setup)) => gone.is_err(),
        };
        if gone {
            break;
        }
        if let Err(error) = forget_place(connection, path).await {
            // It only tells too much until then. The next time, or the end of odial, removes it.
            warn!("cannot remove the script for windows from KWin yet: {error}");
        }
    }
    Ok(())
}

/// Removes the script of `keep_place_known`.
pub async fn forget_place(connection: &Connection, path: &Path) -> zbus::Result<()> {
    remove_script(connection, path, PLACE_NAME).await
}

async fn keep_loaded(
    connection: &Connection,
    path: &Path,
    name: &str,
    script: &str,
    problem: &str,
) -> zbus::Result<()> {
    use futures_util::StreamExt;

    let scripting = ScriptingProxy::new(connection).await?;
    let mut owners = scripting.inner().receive_owner_changed().await?;
    let mut warned = false;
    loop {
        let loaded = run_script(connection, path, name, script).await;
        if let Err(error) = &loaded
            && !std::mem::replace(&mut warned, true)
        {
            warn!("{problem}: {error}");
        }
        // Wait until KWin has a new owner; `None` means that it went away.
        let restarted = async {
            while owners.next().await.ok_or(zbus::Error::InterfaceNotFound)?.is_none() {}
            zbus::Result::Ok(())
        };
        match loaded {
            Ok(()) => {
                warned = false;
                restarted.await?;
            }
            Err(_) => {
                if let Ok(result) = tokio::time::timeout(SCRIPT_RETRY_DELAY, restarted).await {
                    result?;
                }
            }
        }
    }
}

/// Tells KWin to move the cursor exactly as far as the mouse says, however fast that is. Only for
/// the device with this `event`, such as `event13`. KWin may not have noticed a new one yet.
pub async fn switch_acceleration_off(connection: &Connection, event: &str) -> zbus::Result<()> {
    let device = input_device(connection, event).await?;
    let mut tries = 0;
    loop {
        match device.set_acceleration_off(true).await {
            Ok(()) => return Ok(()),
            Err(error) if tries == ACCELERATION_TRIES => return Err(error),
            Err(_) => tries += 1,
        }
        tokio::time::sleep(RETRY_DELAY).await;
    }
}

/// What KWin has for a file in `/dev/input`.
async fn input_device(
    connection: &Connection,
    event: &str,
) -> zbus::Result<InputDeviceProxy<'static>> {
    InputDeviceProxy::builder(connection)
        .path(format!("/org/kde/KWin/InputDevice/{event}"))
        .cache_properties(CacheProperties::No)
        .build()
        .await
}

/// Keeps the pointer still by switching the touchpad off in KWin. odial reads the touchpad
/// itself, so it still sees the touches.
pub struct PointerHold {
    device: InputDeviceProxy<'static>,
    /// Exists while we have the touchpad switched off. KWin saves that setting, so without
    /// this record a crash could cost the user the touchpad even after a reboot.
    marker: PathBuf,
    /// The touchpad is off because of us, or may be.
    held: bool,
    /// The marker exists. It can outlive `held` if removing it fails.
    marked: bool,
}

impl PointerHold {
    /// `event` is the touchpad's input device, such as `/dev/input/event13`.
    pub async fn new(connection: &Connection, event: &Path, marker: PathBuf) -> zbus::Result<Self> {
        let name = event.file_name().unwrap_or_default().to_string_lossy();
        let device = input_device(connection, &name).await?;
        Ok(Self { device, marker, held: false, marked: false })
    }

    /// Gives the touchpad back if an earlier run died while holding it.
    pub async fn recover(&mut self) -> zbus::Result<()> {
        self.marked = self.marker.try_exists()?;
        self.held = self.marked;
        self.set(false).await
    }

    pub async fn set(&mut self, hold: bool) -> zbus::Result<()> {
        if hold && !self.held {
            if !self.device.enabled().await? {
                // The user switched the touchpad off, so it is not ours to switch on later.
                return Ok(());
            }
            if let Some(directory) = self.marker.parent() {
                fs::create_dir_all(directory)?;
            }
            fs::write(&self.marker, "")?;
            self.marked = true;
            // From here on it may be off, even if the call fails without an answer.
            self.held = true;
            self.device.set_enabled(false).await?;
        } else if !hold {
            if self.held {
                self.device.set_enabled(true).await?;
                self.held = false;
            }
            if self.marked {
                remove_if_present(&self.marker)?;
                self.marked = false;
            }
        }
        Ok(())
    }

    /// Does what was last requested until the sender is gone, then releases the touchpad.
    pub async fn follow(mut self, mut wanted: watch::Receiver<bool>) {
        let mut failures = 0;
        loop {
            let hold = *wanted.borrow_and_update();
            let changed = match self.set(hold).await {
                Ok(()) => {
                    failures = 0;
                    wanted.changed().await
                }
                Err(error) if hold => {
                    warn!("cannot hold the pointer: {error}");
                    wanted.changed().await
                }
                Err(error) => {
                    if failures == 0 {
                        warn!("cannot give the touchpad back completely, trying again: {error}");
                    }
                    // KWin may not know the device while another user is at the screen.
                    let delay = RETRY_DELAY * 2_u32.pow(failures.min(4));
                    failures += 1;
                    let retry = tokio::time::timeout(delay, wanted.changed()).await;
                    retry.unwrap_or(Ok(()))
                }
            };
            if changed.is_err() {
                break;
            }
        }
        for _ in 0..LAST_TRIES {
            match self.set(false).await {
                Ok(()) => return,
                Err(error) => warn!("cannot give the touchpad back completely: {error}"),
            }
            tokio::time::sleep(RETRY_DELAY).await;
        }
    }
}

fn remove_if_present(path: &Path) -> io::Result<()> {
    match fs::remove_file(path) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
        _ => Ok(()),
    }
}
