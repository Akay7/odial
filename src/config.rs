//! Settings, touchpad layout and per-app functions, read from TOML.

use std::collections::HashSet;
use std::time::Duration;

use serde::Deserialize;
use serde::de::IgnoredAny;

pub use key::Key;

mod key;

/// The shipped example, which is also the source of the built-in default profile.
#[cfg(not(target_os = "windows"))]
pub const DEFAULT_CONFIG: &str = include_str!("../config/default.toml");
#[cfg(target_os = "windows")]
pub const DEFAULT_CONFIG: &str = include_str!("../config/default-windows.toml");

/// The default of `hide_after`, in seconds.
pub const HIDE_AFTER: f64 = 5.0;

const MAX_MARGIN: u16 = 1000;
const MAX_MENU_SLICES: usize = 36;
/// Wheel steps per action.
const MAX_SCROLL: i32 = 100;

/// Supported touchpads (vendor, product): those of the ProArt P16 and PX13, which share one
/// layout. `dist/70-odial.rules` must list the same ones.
pub const KNOWN_TOUCHPADS: &[(u16, u16)] =
    &[(0x2808, 0x0220), (0x2808, 0x0234), (0x2808, 0x0357), (0x093a, 0x3013), (0x093a, 0x3014)];

const PROART_LAYOUT: Layout = Layout {
    icon_width: 250.0,
    icon_height: 250.0,
    center_x: 586.0,
    center_y: 573.0,
    diameter: 919.0,
    button_diameter: 364.0,
};

#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    #[error(transparent)]
    Syntax(#[from] toml::de::Error),
    #[error("{0}")]
    Invalid(String),
}

fn invalid<T>(message: impl Into<String>) -> Result<T, ConfigError> {
    Err(ConfigError::Invalid(message.into()))
}

#[derive(Debug, Clone, PartialEq)]
pub struct Config {
    pub settings: Settings,
    pub layout: Option<Layout>,
    pub display: Display,
    pub apps: Vec<App>,
    /// Used when no app matches the active window.
    pub default: Profile,
}

/// The dial on the screen.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Display {
    /// Without it, only the picture is missing: the dial on the touchpad works.
    pub show: bool,
    pub style: Style,
    pub size: Size,
    pub position: Position,
    /// Distance from the edges of the screen, or from the panels there, in points.
    pub margin: u16,
}

impl Default for Display {
    fn default() -> Self {
        Self {
            show: true,
            style: if cfg!(target_os = "windows") { Style::Windows } else { Style::Classic },
            size: Size::Normal,
            position: Position::Center,
            margin: 40,
        }
    }
}

/// How large the dial on the screen is, in every style.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Size {
    Normal,
    Compact,
}

impl Size {
    pub const ALL: [Self; 2] = [Self::Normal, Self::Compact];

    /// As in the configuration.
    pub fn name(self) -> &'static str {
        match self {
            Self::Normal => "normal",
            Self::Compact => "compact",
        }
    }
}

/// How the dial on the screen looks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Style {
    Classic,
    Dusk,
    /// With the colours that the user has chosen for the desktop.
    Kde,
    /// The same. Every system accepts both names, so that a file works on all of them.
    Windows,
    Light,
    Minimal,
}

impl Style {
    /// All names, for reading a configuration.
    pub const ALL: [Self; 6] =
        [Self::Classic, Self::Dusk, Self::Kde, Self::Windows, Self::Light, Self::Minimal];

    /// The usual name for the colours of the desktop on this system.
    pub const DESKTOP: Self = if cfg!(target_os = "windows") { Self::Windows } else { Self::Kde };

    /// Those that differ, to choose from.
    pub const LOOKS: [Self; 5] =
        [Self::Classic, Self::Dusk, Self::DESKTOP, Self::Light, Self::Minimal];

    /// As in the configuration.
    pub fn name(self) -> &'static str {
        match self {
            Self::Classic => "classic",
            Self::Dusk => "dusk",
            Self::Kde => "kde",
            Self::Windows => "windows",
            Self::Light => "light",
            Self::Minimal => "minimal",
        }
    }

    /// The one of `LOOKS` that looks the same.
    pub fn look(self) -> Self {
        match self {
            Self::Kde | Self::Windows => Self::DESKTOP,
            other => other,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Position {
    Center,
    Top,
    Bottom,
    Left,
    Right,
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Settings {
    /// Time without touch before the dial switches off; `None` means never.
    pub idle_timeout: Option<Duration>,
    /// Time without a touch of the dial before it leaves the screen; `None` means never.
    pub hide_after: Option<Duration>,
    /// Degrees of rotation per step, unless a function sets its own.
    pub threshold: f64,
    /// The menu ring is divided into at least this many slices.
    pub menu_slices: usize,
}

/// Where the corner icon and the dial are, in touchpad units.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Layout {
    pub icon_width: f64,
    pub icon_height: f64,
    pub center_x: f64,
    pub center_y: f64,
    pub diameter: f64,
    pub button_diameter: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct App {
    /// What `fits` says about the window class and executable, in lower case.
    pub patterns: Vec<String>,
    /// Lowercase text to find in the window title.
    pub titles: Vec<String>,
    pub profile: Profile,
}

/// A non-empty list of functions. They form a menu, or a single one is active right away.
#[derive(Debug, Clone, PartialEq)]
pub struct Profile {
    pub functions: Vec<Function>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Function {
    pub title: String,
    pub icon: Option<String>,
    pub threshold: Option<f64>,
    pub clockwise: Option<Action>,
    pub counterclockwise: Option<Action>,
    pub press: Option<Action>,
    /// Shell command that prints the current value for the on-screen dial.
    pub value: Option<String>,
    pub unit: Option<String>,
    /// Its own functions, if it is a group.
    #[serde(rename = "function")]
    pub functions: Option<Vec<Function>>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(try_from = "RawAction")]
pub enum Action {
    Keys(Vec<Key>),
    /// Wheel steps; positive scrolls up.
    Scroll(i32),
    Command(String),
}

/// The active window, as far as the desktop reports it.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Window {
    pub class: String,
    pub executable: String,
    pub title: String,
}

/// Where the user works.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Active {
    /// Never the settings window. While that is the active one, this is the one before.
    pub window: Window,
    pub is_settings: bool,
}

impl Active {
    /// How it is when this window becomes active, or the settings window if there is none.
    pub fn after(&self, window: Option<Window>) -> Self {
        // The user sets up the dial there, for the window that they came from.
        let is_settings = window.is_none();
        Self { window: window.unwrap_or_else(|| self.window.clone()), is_settings }
    }
}

/// Whose functions: an application of the configuration, by its place, or all others.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Menu {
    Others,
    App(usize),
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawConfig {
    #[serde(default)]
    settings: RawSettings,
    layout: Option<Layout>,
    #[serde(default)]
    display: Display,
    #[serde(default, rename = "app")]
    apps: Vec<RawApp>,
    default: Option<RawProfile>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, default)]
struct RawSettings {
    idle_timeout: f64,
    hide_after: f64,
    threshold: f64,
    menu_slices: usize,
    /// These two belonged to holding the corner icon. Older files still have them.
    #[serde(rename = "activation_time")]
    _activation_time: IgnoredAny,
    #[serde(rename = "swipe")]
    _swipe: IgnoredAny,
}

impl Default for RawSettings {
    fn default() -> Self {
        Self {
            idle_timeout: 0.0,
            hide_after: HIDE_AFTER,
            threshold: 90.0,
            menu_slices: 4,
            _activation_time: IgnoredAny,
            _swipe: IgnoredAny,
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawApp {
    #[serde(default, rename = "match")]
    patterns: Vec<String>,
    #[serde(default, rename = "title")]
    titles: Vec<String>,
    #[serde(default, rename = "function")]
    functions: Vec<Function>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawProfile {
    #[serde(default, rename = "function")]
    functions: Vec<Function>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawAction {
    keys: Option<Vec<String>>,
    scroll: Option<i32>,
    command: Option<String>,
}

impl TryFrom<RawAction> for Action {
    type Error = String;

    fn try_from(raw: RawAction) -> Result<Self, String> {
        match (raw.keys, raw.scroll, raw.command) {
            (Some(names), None, None) if !names.is_empty() => {
                names.iter().map(|name| parse_key(name)).collect::<Result<_, _>>().map(Action::Keys)
            }
            (None, Some(steps), None) if steps != 0 => {
                if (-MAX_SCROLL..=MAX_SCROLL).contains(&steps) {
                    Ok(Action::Scroll(steps))
                } else {
                    Err(format!("`scroll` must be between -{MAX_SCROLL} and {MAX_SCROLL}"))
                }
            }
            (None, None, Some(command)) if !command.trim().is_empty() => {
                Ok(Action::Command(command))
            }
            _ => Err("an action needs exactly one non-empty `keys`, `scroll` or `command`".into()),
        }
    }
}

/// Only keys and mouse buttons: others, such as `BTN_TOUCH`, would make the desktop take
/// the virtual device for a touchpad or joystick.
fn parse_key(name: &str) -> Result<Key, String> {
    let key: Key = name.parse().map_err(|_| format!("unknown key `{name}`"))?;
    let is_mouse_button = (Key::BTN_LEFT.code()..=Key::BTN_TASK.code()).contains(&key.code());
    if is_mouse_button || name.starts_with("KEY_") && key != Key::KEY_RESERVED {
        Ok(key)
    } else {
        Err(format!("`{name}` is not a key or mouse button"))
    }
}

impl Config {
    pub fn parse(text: &str) -> Result<Self, ConfigError> {
        let raw: RawConfig = toml::from_str(text)?;
        let default = match raw.default {
            Some(profile) => profile,
            None => toml::from_str::<RawConfig>(DEFAULT_CONFIG)?
                .default
                .expect("the built-in configuration has a default profile"),
        };
        if let Some(layout) = &raw.layout {
            layout.validate()?;
        }
        if raw.display.margin > MAX_MARGIN {
            return invalid(format!("`margin` must be at most {MAX_MARGIN}"));
        }
        Ok(Self {
            settings: raw.settings.try_into()?,
            layout: raw.layout,
            display: raw.display,
            apps: raw.apps.into_iter().map(App::try_from).collect::<Result<_, _>>()?,
            default: Profile::new(default.functions, "the default profile")?,
        })
    }

    pub fn menu_for(&self, window: &Window) -> Menu {
        let class = window.class.to_lowercase();
        let executable = window.executable.to_lowercase();
        let title = window.title.to_lowercase();
        let place = self.apps.iter().position(|app| {
            app.patterns.iter().any(|pattern| fits(pattern, &class, &executable))
                || app.titles.iter().any(|t| title.contains(t))
        });
        place.map_or(Menu::Others, Menu::App)
    }

    /// The functions of a menu. An application that is not there has those of all others.
    pub fn profile(&self, menu: Menu) -> &Profile {
        let app = match menu {
            Menu::Others => None,
            Menu::App(index) => self.apps.get(index),
        };
        app.map_or(&self.default, |app| &app.profile)
    }

    pub fn profile_for(&self, window: &Window) -> &Profile {
        self.profile(self.menu_for(window))
    }

    /// The same settings with the menus of another configuration.
    pub fn with_menus_of(&self, other: &Self) -> Self {
        Self { apps: other.apps.clone(), default: other.default.clone(), ..self.clone() }
    }

    /// The configured layout or the one known for this touchpad. If there are both, the known
    /// one is only used if `known_first` is set.
    pub fn layout_for(&self, vendor: u16, product: u16, known_first: bool) -> Option<Layout> {
        let known = KNOWN_TOUCHPADS.contains(&(vendor, product)).then_some(PROART_LAYOUT);
        if known_first { known.or(self.layout) } else { self.layout.or(known) }
    }
}

impl TryFrom<RawSettings> for Settings {
    type Error = ConfigError;

    fn try_from(raw: RawSettings) -> Result<Self, ConfigError> {
        let zero_is_never =
            |name, seconds| duration(name, seconds).map(|time| (seconds != 0.0).then_some(time));
        if !(1..=MAX_MENU_SLICES).contains(&raw.menu_slices) {
            return invalid(format!("`menu_slices` must be between 1 and {MAX_MENU_SLICES}"));
        }
        Ok(Self {
            idle_timeout: zero_is_never("idle_timeout", raw.idle_timeout)?,
            hide_after: zero_is_never("hide_after", raw.hide_after)?,
            threshold: threshold(raw.threshold)?,
            menu_slices: raw.menu_slices,
        })
    }
}

impl Layout {
    fn validate(&self) -> Result<(), ConfigError> {
        for (name, value) in [
            ("icon_width", self.icon_width),
            ("icon_height", self.icon_height),
            ("center_x", self.center_x),
            ("center_y", self.center_y),
            ("diameter", self.diameter),
            ("button_diameter", self.button_diameter),
        ] {
            positive(name, value)?;
        }
        if self.button_diameter >= self.diameter {
            return invalid("`button_diameter` must be smaller than `diameter`");
        }
        Ok(())
    }
}

/// Whether a pattern from `match` fits a window. All three are in lower case. It is looked for
/// everywhere, or it is a whole name after `=`: the class, the file of the program with or without
/// `.exe`, or the application id, which is behind the name of the program on Windows.
pub fn fits(pattern: &str, class: &str, executable: &str) -> bool {
    let Some(name) = pattern.strip_prefix('=') else {
        return class.contains(pattern) || executable.contains(pattern);
    };
    let name = name.trim_start();
    let file = executable.rsplit(['/', '\\']).next().unwrap_or_default();
    let program = file.strip_suffix(".exe").unwrap_or(file);
    let id = class.strip_prefix(program).and_then(|rest| rest.strip_prefix(' '));
    !name.is_empty() && ([class, file, program].contains(&name) || id == Some(name))
}

impl TryFrom<RawApp> for App {
    type Error = ConfigError;

    fn try_from(raw: RawApp) -> Result<Self, ConfigError> {
        let mut all = raw.patterns.iter().chain(&raw.titles).peekable();
        if all.peek().is_none() {
            return invalid("an [[app]] entry needs `match` or `title`");
        }
        // In a title, the sign for a whole name has no meaning.
        let is_nothing = |pattern: &String| pattern.trim() == "=";
        if all.any(|pattern| pattern.trim().is_empty()) || raw.patterns.iter().any(is_nothing) {
            return invalid(
                "an [[app]] entry has an empty `match` or `title`, which would match every window",
            );
        }
        let name = format!("app {:?}", raw.patterns.first().or(raw.titles.first()).unwrap());
        let lowercase = |list: Vec<String>| list.iter().map(|p| p.trim().to_lowercase()).collect();
        Ok(Self {
            patterns: lowercase(raw.patterns),
            titles: lowercase(raw.titles),
            profile: Profile::new(raw.functions, &name)?,
        })
    }
}

impl Profile {
    /// Whether a function has to be picked first. A single one that turns is always active.
    pub fn is_menu(&self) -> bool {
        self.functions.len() > 1 || !self.functions.iter().any(Function::turns)
    }

    /// The functions of a group, or those of the main menu.
    pub fn menu(&self, group: Option<usize>) -> &[Function] {
        let group = group.and_then(|index| self.functions.get(index)?.functions.as_deref());
        group.unwrap_or(&self.functions)
    }

    fn new(functions: Vec<Function>, owner: &str) -> Result<Self, ConfigError> {
        check_list(&functions, owner)?;
        let profile = Self { functions };
        let is_menu = profile.is_menu();
        for function in &profile.functions {
            let title = &function.title;
            match &function.functions {
                Some(functions) => {
                    let group = format!("the group `{title}` of {owner}");
                    function.check_group(&group)?;
                    check_list(functions, &group)?;
                    functions.iter().try_for_each(|function| function.check(true, &group))?;
                }
                None => function.check(is_menu, owner)?,
            }
        }
        Ok(profile)
    }
}

/// What is true for the functions of a profile and for those of a group.
fn check_list(functions: &[Function], owner: &str) -> Result<(), ConfigError> {
    if functions.is_empty() || functions.len() > MAX_MENU_SLICES {
        return invalid(format!("{owner} needs between 1 and {MAX_MENU_SLICES} functions"));
    }
    let mut titles = HashSet::new();
    for function in functions {
        let title = function.title.as_str();
        if title.trim().is_empty() {
            return invalid(format!("{owner} has a function without a title"));
        }
        if !titles.insert(title) {
            return invalid(format!("{owner} has two functions called `{title}`"));
        }
    }
    Ok(())
}

impl Function {
    pub fn is_group(&self) -> bool {
        self.functions.is_some()
    }

    fn turns(&self) -> bool {
        self.clockwise.is_some() || self.counterclockwise.is_some()
    }

    fn check_group(&self, name: &str) -> Result<(), ConfigError> {
        let has_more = self.turns()
            || self.press.is_some()
            || self.threshold.is_some()
            || self.value.is_some()
            || self.unit.is_some();
        if has_more {
            return invalid(format!("{name} can only have a title, an icon and functions"));
        }
        Ok(())
    }

    /// For one that is not a group.
    fn check(&self, in_menu: bool, owner: &str) -> Result<(), ConfigError> {
        self.validate(in_menu)
            .or_else(|problem| invalid(format!("function `{}` of {owner}: {problem}", self.title)))
    }

    fn validate(&self, in_menu: bool) -> Result<(), ConfigError> {
        if self.is_group() {
            return invalid("a group cannot contain another group");
        }
        if let Some(value) = self.threshold {
            threshold(value)?;
        }
        match (self.turns(), self.press.is_some()) {
            (false, false) => invalid("it needs `clockwise`, `counterclockwise` or `press`"),
            (true, true) if in_menu => invalid(
                "in a menu a press opens the function, so it cannot have `press` as well as rotation",
            ),
            _ => Ok(()),
        }
    }
}

fn threshold(degrees: f64) -> Result<f64, ConfigError> {
    if (1.0..=360.0).contains(&degrees) {
        Ok(degrees)
    } else {
        invalid(format!("`threshold` must be between 1 and 360 degrees, not {degrees}"))
    }
}

fn positive(name: &str, value: f64) -> Result<f64, ConfigError> {
    if value.is_finite() && value > 0.0 {
        Ok(value)
    } else {
        invalid(format!("`{name}` must be a number greater than 0, not {value}"))
    }
}

fn duration(name: &str, seconds: f64) -> Result<Duration, ConfigError> {
    // One year keeps later arithmetic on clock values far from overflow.
    const MAX: f64 = 365.0 * 24.0 * 3600.0;
    if (0.0..=MAX).contains(&seconds) {
        Ok(Duration::from_secs_f64(seconds))
    } else {
        invalid(format!("`{name}` must be between 0 and {MAX} seconds, not {seconds}"))
    }
}
