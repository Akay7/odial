//! Settings, touchpad layout and per-app functions, read from TOML.

use std::collections::HashSet;
use std::iter;
use std::ops::RangeInclusive;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use toml::de::DeTable;
use tracing::warn;

use crate::skip;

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
/// What `reach` can be.
pub const REACHES: RangeInclusive<f64> = 10.0..=2000.0;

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
    /// What odial does not know in the file and does without, with its line.
    pub ignored: Vec<String>,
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
    /// The functions for held keys, at most one for each: those above and in their groups that
    /// have a `modifier`, and for the other keys those of the default profile.
    pub quick: Vec<Function>,
    /// Whether the dial appears on the screen, if it does at all.
    pub show: bool,
    /// Whether the user wants the dial of Windows here, if there is one, and not that of odial.
    pub windows_dial: bool,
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
    /// While this key is held, turning uses the function without opening it.
    pub modifier: Option<Modifier>,
    /// Instead of actions: for the radial menu of an app or game.
    pub wheel: Option<Wheel>,
    /// Whether the dial is on the screen meanwhile, if it is for the profile.
    pub show: Option<bool>,
    /// Its own functions, if it is a group.
    #[serde(rename = "function")]
    pub functions: Option<Vec<Function>>,
}

/// A key that is held while turning. It does not matter on which side of the keyboard it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Modifier {
    Shift,
    Ctrl,
    Alt,
}

impl Modifier {
    pub const ALL: [Self; 3] = [Self::Shift, Self::Ctrl, Self::Alt];

    /// As in the configuration.
    pub fn name(self) -> &'static str {
        match self {
            Self::Shift => "shift",
            Self::Ctrl => "ctrl",
            Self::Alt => "alt",
        }
    }

    /// As it is printed on the key.
    pub fn label(self) -> &'static str {
        match self {
            Self::Shift => "Shift",
            Self::Ctrl => "Ctrl",
            Self::Alt => "Alt",
        }
    }
}

/// A button that is held as long as the finger is on the ring, and a way to point meanwhile.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(try_from = "RawWheel")]
pub struct Wheel {
    pub hold: Key,
    pub aim: Aim,
    /// How far the cursor or the mouse goes from the middle. Sticks have no use for it.
    pub reach: f64,
    /// Whether the mouse goes back after that, for apps that open the menu at the cursor.
    pub back: bool,
}

impl Wheel {
    /// The default of `reach`.
    pub const REACH: f64 = 150.0;
    /// The buttons of an Xbox controller, with its triggers and directions.
    pub const GAMEPAD: [Key; 17] = [
        Key::BTN_TL,
        Key::BTN_TR,
        Key::BTN_TL2,
        Key::BTN_TR2,
        Key::BTN_SOUTH,
        Key::BTN_EAST,
        Key::BTN_WEST,
        Key::BTN_NORTH,
        Key::BTN_DPAD_UP,
        Key::BTN_DPAD_DOWN,
        Key::BTN_DPAD_LEFT,
        Key::BTN_DPAD_RIGHT,
        Key::BTN_THUMBL,
        Key::BTN_THUMBR,
        Key::BTN_SELECT,
        Key::BTN_START,
        Key::BTN_MODE,
    ];

    pub fn holds_gamepad(&self) -> bool {
        Self::GAMEPAD.contains(&self.hold)
    }

    pub fn needs(&self, device: Need) -> bool {
        match device {
            Need::Cursor => self.aim == Aim::Cursor,
            Need::Mouse => self.aim == Aim::Mouse,
            Need::Gamepad => self.holds_gamepad() || self.aim.is_stick(),
        }
    }
}

/// What points in a wheel.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Aim {
    /// At an exact place.
    Cursor,
    /// By movements.
    Mouse,
    RightStick,
    LeftStick,
}

impl Aim {
    pub const ALL: [Self; 4] = [Self::Cursor, Self::Mouse, Self::RightStick, Self::LeftStick];

    /// The usual one for a button.
    pub fn of(hold: Key) -> Self {
        if Wheel::GAMEPAD.contains(&hold) { Self::RightStick } else { Self::Cursor }
    }

    /// As in the configuration.
    pub fn name(self) -> &'static str {
        match self {
            Self::Cursor => "cursor",
            Self::Mouse => "mouse",
            Self::RightStick => "right-stick",
            Self::LeftStick => "left-stick",
        }
    }

    pub fn is_stick(self) -> bool {
        matches!(self, Self::RightStick | Self::LeftStick)
    }
}

/// What a wheel can need beside the keys and the mouse of every configuration.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Need {
    Cursor,
    Mouse,
    Gamepad,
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
#[derive(Debug, Default, Clone, PartialEq, Serialize, Deserialize)]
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
    /// There are settings windows, but all are minimised.
    pub are_settings_hidden: bool,
}

impl Active {
    /// How it is when this window becomes active, or the settings window if there is none.
    pub fn after(&self, window: Option<Window>) -> Self {
        // The user sets up the dial there, for the window that they came from.
        let is_settings = window.is_none();
        let window = window.unwrap_or_else(|| self.window.clone());
        Self { window, is_settings, ..*self }
    }

    /// Whether the same program is in front. Only its title may be another one.
    pub fn is_same_program(&self, other: &Self) -> bool {
        self.is_settings == other.is_settings
            && self.window.class == other.window.class
            && self.window.executable == other.window.executable
    }
}

/// Whose functions: an application of the configuration, by its place, or all others.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum Menu {
    #[default]
    Others,
    App(usize),
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct RawConfig {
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
pub(crate) struct RawSettings {
    idle_timeout: f64,
    hide_after: f64,
    threshold: f64,
    menu_slices: usize,
}

impl Default for RawSettings {
    fn default() -> Self {
        Self { idle_timeout: 0.0, hide_after: HIDE_AFTER, threshold: 90.0, menu_slices: 4 }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct RawApp {
    /// For people. It is only checked here.
    name: Option<String>,
    #[serde(default, rename = "match")]
    patterns: Vec<String>,
    #[serde(default, rename = "title")]
    titles: Vec<String>,
    show: Option<bool>,
    #[serde(default)]
    windows_dial: bool,
    #[serde(default, rename = "function")]
    functions: Vec<Function>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct RawProfile {
    #[serde(default, rename = "function")]
    functions: Vec<Function>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct RawAction {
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

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct RawWheel {
    hold: String,
    aim: Option<Aim>,
    reach: Option<f64>,
    back: Option<bool>,
}

impl TryFrom<RawWheel> for Wheel {
    type Error = String;

    fn try_from(raw: RawWheel) -> Result<Self, String> {
        let gamepad = raw.hold.parse().ok().filter(|key| Self::GAMEPAD.contains(key));
        let hold = gamepad.map_or_else(|| parse_key(&raw.hold), Ok)?;
        let aim = raw.aim.unwrap_or(Aim::of(hold));
        if aim.is_stick() && raw.reach.is_some() {
            return Err("a stick is always pushed all the way, so it has no `reach`".into());
        }
        if aim != Aim::Mouse && raw.back.is_some() {
            return Err("only the mouse goes back, so `back` needs `aim = \"mouse\"`".into());
        }
        let reach = raw.reach.unwrap_or(Self::REACH);
        if !REACHES.contains(&reach) {
            let (min, max) = (REACHES.start(), REACHES.end());
            return Err(format!("`reach` must be between {min} and {max}, not {reach}"));
        }
        Ok(Self { hold, aim, reach, back: raw.back.unwrap_or_default() })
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

/// Whether a pattern stands for a class or an executable. Both are in lower case. A number at
/// its end has to be a whole one: 12 is not in 123.
pub fn is_in(pattern: &str, text: &str) -> bool {
    let starts_with_digit = |text: &str| text.starts_with(|first: char| first.is_ascii_digit());
    if !pattern.ends_with(|last: char| last.is_ascii_digit()) {
        return text.contains(pattern);
    }
    // Every place, also those that overlap.
    text.char_indices().any(|(place, _)| {
        text[place..].strip_prefix(pattern).is_some_and(|rest| !starts_with_digit(rest))
    })
}

impl Window {
    #[must_use]
    pub fn to_lowercase(&self) -> Self {
        Self {
            class: self.class.to_lowercase(),
            executable: self.executable.to_lowercase(),
            title: self.title.to_lowercase(),
        }
    }

    /// Whether an entry with these patterns is for this window. Everything is in lower case.
    pub fn fits(&self, patterns: &[String], titles: &[String]) -> bool {
        patterns.iter().any(|pattern| fits(pattern, &self.class, &self.executable))
            || titles.iter().any(|title| self.title.contains(title))
    }
}

impl Config {
    /// Those of all profiles.
    pub fn functions(&self) -> impl Iterator<Item = &Function> {
        let profiles = self.apps.iter().map(|app| &app.profile).chain([&self.default]);
        profiles.flat_map(Profile::all)
    }

    /// Whether a wheel needs the device.
    pub fn needs(&self, device: Need) -> bool {
        self.functions().filter_map(|function| function.wheel).any(|wheel| wheel.needs(device))
    }

    pub fn parse(text: &str) -> Result<Self, ConfigError> {
        let mut table = DeTable::parse(text)?;
        let skipped = skip::skip(text, table.get_mut());
        let raw =
            RawConfig::deserialize(toml::Deserializer::from(table)).map_err(|mut error| {
                // For the line in the message.
                error.set_input(Some(text));
                error
            })?;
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
        let default = Profile::new(default.functions, true, "the default profile")?;
        let apps = raw.apps.into_iter().map(|app| App::new(app, &default));
        let mut apps: Vec<_> = apps.collect::<Result<_, _>>()?;
        apps.iter_mut().for_each(|app| app.profile.add_keys_of(&default));
        // The settings window names an application by its place in the file. One that is left out
        // is for no window, and has the functions of all others.
        for place in skipped.apps {
            let nothing = App { patterns: vec![], titles: vec![], profile: default.clone() };
            apps.insert(place, nothing);
        }
        Ok(Self {
            settings: raw.settings.try_into()?,
            layout: raw.layout,
            display: raw.display,
            apps,
            default,
            ignored: skipped.notes,
        })
    }

    /// Logs what odial does without.
    pub fn warn_of_ignored(&self) {
        self.ignored.iter().for_each(|note| warn!("ignoring a part of the configuration, {note}"));
    }

    pub fn menu_for(&self, window: &Window) -> Menu {
        let window = window.to_lowercase();
        let place = self.apps.iter().position(|app| window.fits(&app.patterns, &app.titles));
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

    /// Whether a function in any of the menus is for a held key.
    pub fn uses_keys(&self) -> bool {
        let profiles = self.apps.iter().map(|app| &app.profile).chain([&self.default]);
        profiles.into_iter().any(|profile| !profile.quick.is_empty())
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
        return is_in(pattern, class) || is_in(pattern, executable);
    };
    let name = name.trim_start();
    let file = executable.rsplit(['/', '\\']).next().unwrap_or_default();
    let program = file.strip_suffix(".exe").unwrap_or(file);
    let id = class.strip_prefix(program).and_then(|rest| rest.strip_prefix(' '));
    !name.is_empty() && ([class, file, program].contains(&name) || id == Some(name))
}

impl App {
    fn new(raw: RawApp, default: &Profile) -> Result<Self, ConfigError> {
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
        if raw.name.is_some_and(|name| name.trim().is_empty()) {
            return invalid("an [[app]] entry has an empty `name`");
        }
        let name = format!("app {:?}", raw.patterns.first().or(raw.titles.first()).unwrap());
        let lowercase = |list: Vec<String>| list.iter().map(|p| p.trim().to_lowercase()).collect();
        let show = raw.show.unwrap_or(true);
        // Where Windows has no dial, such an app is then like one without an entry.
        let profile = if raw.windows_dial && raw.functions.is_empty() {
            Profile { show, ..default.clone() }
        } else {
            Profile::new(raw.functions, show, &name)?
        };
        Ok(Self {
            patterns: lowercase(raw.patterns),
            titles: lowercase(raw.titles),
            profile: Profile { windows_dial: raw.windows_dial, ..profile },
        })
    }
}

impl Profile {
    /// Whether a function has to be picked first. A single one for the ring is always active.
    pub fn is_menu(&self) -> bool {
        let is_for_ring = |function: &Function| function.turns() || function.wheel.is_some();
        self.functions.len() > 1 || !self.functions.iter().any(is_for_ring)
    }

    /// The functions of a group, or those of the main menu.
    pub fn menu(&self, group: Option<usize>) -> &[Function] {
        let group = group.and_then(|index| self.functions.get(index)?.functions.as_deref());
        group.unwrap_or(&self.functions)
    }

    /// The functions of the menu, each followed by its own if it is a group.
    pub fn all(&self) -> impl Iterator<Item = &Function> {
        self.functions
            .iter()
            .flat_map(|function| iter::once(function).chain(function.functions.iter().flatten()))
    }

    /// The function for a held key, by its place in `quick`.
    pub fn function_for(&self, modifier: Modifier) -> Option<usize> {
        self.quick.iter().position(|function| function.modifier == Some(modifier))
    }

    fn add_keys_of(&mut self, default: &Self) {
        for function in &default.quick {
            if function.modifier.is_some_and(|key| self.function_for(key).is_none()) {
                self.quick.push(function.clone());
            }
        }
    }

    fn new(functions: Vec<Function>, show: bool, owner: &str) -> Result<Self, ConfigError> {
        check_list(&functions, owner)?;
        let mut profile = Self { functions, quick: Vec::new(), show, windows_dial: false };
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
        profile.quick = profile.find_keys(owner)?;
        Ok(profile)
    }

    /// Its own functions that have a key.
    fn find_keys(&self, owner: &str) -> Result<Vec<Function>, ConfigError> {
        let mut found: Vec<Function> = Vec::new();
        for function in self.all() {
            let Some(modifier) = function.modifier else { continue };
            if let Some(other) = found.iter().find(|other| other.modifier == Some(modifier)) {
                return invalid(format!(
                    "`{}` and `{}` of {owner} have the same modifier, `{}`",
                    other.title,
                    function.title,
                    modifier.name()
                ));
            }
            found.push(function.clone());
        }
        Ok(found)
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

    pub fn is_shown(&self) -> bool {
        self.show.unwrap_or(true)
    }

    fn check_group(&self, name: &str) -> Result<(), ConfigError> {
        let has_more = self.turns()
            || self.press.is_some()
            || self.threshold.is_some()
            || self.value.is_some()
            || self.unit.is_some()
            || self.modifier.is_some()
            || self.wheel.is_some()
            || self.show.is_some();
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

    fn check_wheel(&self) -> Result<(), ConfigError> {
        let others = [
            ("clockwise", self.clockwise.is_some()),
            ("counterclockwise", self.counterclockwise.is_some()),
            ("press", self.press.is_some()),
            ("threshold", self.threshold.is_some()),
            ("value", self.value.is_some()),
            ("unit", self.unit.is_some()),
            ("modifier", self.modifier.is_some()),
        ];
        match others.into_iter().find(|(_, is_there)| *is_there) {
            Some((name, _)) => invalid(format!("`{name}` does not fit beside `wheel`")),
            None => Ok(()),
        }
    }

    fn validate(&self, in_menu: bool) -> Result<(), ConfigError> {
        if self.is_group() {
            return invalid("a group cannot contain another group");
        }
        if self.wheel.is_some() {
            return self.check_wheel();
        }
        if let Some(value) = self.threshold {
            threshold(value)?;
        }
        match (self.turns(), self.press.is_some()) {
            (false, false) => {
                invalid("it needs `clockwise`, `counterclockwise`, `press` or `wheel`")
            }
            (false, true) if self.modifier.is_some() => {
                invalid("`modifier` is for turning, so it needs `clockwise` or `counterclockwise`")
            }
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
