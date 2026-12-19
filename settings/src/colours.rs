//! The colours of KDE, so that the window looks like the rest of the desktop.

use std::path::{Path, PathBuf};
use std::{env, fs};

use iced::theme::Palette;
use iced::widget::{button, container, pick_list, radio, rule, text_input};
use iced::{Border, Color, Theme, border, overlay};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Colours {
    /// Behind everything.
    pub window: Color,
    /// Behind lists and in text fields.
    pub view: Color,
    pub button: Color,
    pub text: Color,
    pub quiet_text: Color,
    pub selection: Color,
    pub selected_text: Color,
    /// Around what is used at the moment.
    pub focus: Color,
    pub negative: Color,
}

const fn rgb(red: u8, green: u8, blue: u8) -> Color {
    Color::from_rgb8(red, green, blue)
}

/// The colours that the user has chosen in KDE, if this is KDE and they can be read.
pub fn chosen() -> Option<Colours> {
    let desktop = env::var("XDG_CURRENT_DESKTOP").unwrap_or_default();
    if !desktop.split(':').any(|name| name == "KDE") {
        return None;
    }
    let variable = |name| env::var_os(name).filter(|value| !value.is_empty());
    let own = variable("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| Some(Path::new(&variable("HOME")?).join(".config")));
    let system = variable("XDG_CONFIG_DIRS").unwrap_or_else(|| "/etc/xdg".into());
    let files = own.into_iter().chain(env::split_paths(&system));
    let files: Vec<_> = files.map(|folder| folder.join("kdeglobals")).collect();
    let schemes = crate::applications::data_folders().into_iter();
    let schemes: Vec<_> = schemes.map(|folder| folder.join("color-schemes")).collect();
    kde(&files, &schemes)
}

/// The first of `files` that says something about colours counts. It has them itself, or names
/// a scheme in one of the `schemes` folders. `None` if anything is missing or wrong.
pub fn kde(files: &[PathBuf], schemes: &[PathBuf]) -> Option<Colours> {
    let mut texts = files.iter().filter_map(|file| fs::read_to_string(file).ok());
    texts.find_map(|text| {
        if text.lines().any(|line| line.trim().starts_with("[Colors:")) {
            return Some(read(&text));
        }
        let name = entry(&text, "General", "ColorScheme")?;
        if name.contains('/') {
            return Some(None);
        }
        let files = schemes.iter().map(|folder| folder.join(format!("{name}.colors")));
        let scheme = files.filter_map(|file| fs::read_to_string(file).ok()).next();
        Some(scheme.and_then(|text| read(&text)))
    })?
}

fn read(text: &str) -> Option<Colours> {
    let colour = |group: &str, key: &str| {
        let numbers = entry(text, &format!("Colors:{group}"), key)?.split(',');
        let numbers: Option<Vec<u8>> = numbers.map(|number| number.trim().parse().ok()).collect();
        match numbers?[..] {
            // The fourth is the opacity, which has no use here.
            [red, green, blue] | [red, green, blue, _] => Some(rgb(red, green, blue)),
            _ => None,
        }
    };
    Some(Colours {
        window: colour("Window", "BackgroundNormal")?,
        view: colour("View", "BackgroundNormal")?,
        button: colour("Button", "BackgroundNormal")?,
        text: colour("Window", "ForegroundNormal")?,
        quiet_text: colour("Window", "ForegroundInactive")?,
        selection: colour("Selection", "BackgroundNormal")?,
        selected_text: colour("Selection", "ForegroundNormal")?,
        focus: colour("Window", "DecorationFocus")?,
        negative: colour("Window", "ForegroundNegative")?,
    })
}

fn entry<'a>(text: &'a str, group: &str, key: &str) -> Option<&'a str> {
    let header = format!("[{group}]");
    let lines = text.lines().map(str::trim).skip_while(|line| *line != header).skip(1);
    let mut entries = lines.take_while(|line| !line.starts_with('['));
    entries.find_map(|line| {
        let (name, value) = line.split_once('=')?;
        (name.trim() == key).then(|| value.trim())
    })
}

/// How rounded things are in Breeze.
const RADIUS: f32 = 5.0;

impl Colours {
    pub const BREEZE_LIGHT: Self = Self {
        window: rgb(239, 240, 241),
        view: rgb(255, 255, 255),
        button: rgb(252, 252, 252),
        text: rgb(35, 38, 41),
        quiet_text: rgb(112, 125, 138),
        selection: rgb(61, 174, 233),
        selected_text: rgb(255, 255, 255),
        focus: rgb(61, 174, 233),
        negative: rgb(218, 68, 83),
    };

    pub const BREEZE_DARK: Self = Self {
        window: rgb(32, 35, 38),
        view: rgb(20, 22, 24),
        button: rgb(41, 44, 48),
        text: rgb(252, 252, 252),
        quiet_text: rgb(161, 169, 177),
        selection: rgb(61, 174, 233),
        selected_text: rgb(252, 252, 252),
        focus: rgb(61, 174, 233),
        negative: rgb(218, 68, 83),
    };

    /// For everything without a style below.
    pub fn theme(&self) -> Theme {
        let palette = Palette {
            background: self.window,
            text: self.text,
            primary: self.selection,
            success: self.focus,
            warning: self.negative,
            danger: self.negative,
        };
        Theme::custom("KDE", palette)
    }

    /// Lines between and around things. KDE mixes them in the same way.
    fn line(&self) -> Color {
        mix(self.window, self.text, 0.25)
    }

    fn border(&self, colour: Color) -> Border {
        border::rounded(RADIUS).width(1).color(colour)
    }

    pub fn button(&self, status: button::Status) -> button::Style {
        let (background, edge) = match status {
            button::Status::Active | button::Status::Disabled => (self.button, self.line()),
            button::Status::Hovered => (self.button, self.focus),
            button::Status::Pressed => (mix(self.button, self.focus, 0.35), self.focus),
        };
        let opacity = if status == button::Status::Disabled { 0.4 } else { 1.0 };
        button::Style {
            background: Some(background.into()),
            text_color: self.text.scale_alpha(opacity),
            border: self.border(edge.scale_alpha(opacity)),
            ..Default::default()
        }
    }

    /// For the main thing to do, which KDE tints with the colour of the focus.
    pub fn main_button(&self, status: button::Status) -> button::Style {
        let normal = self.button(status);
        match status {
            button::Status::Active | button::Status::Hovered => button::Style {
                background: Some(mix(self.button, self.focus, 0.25).into()),
                border: self.border(self.focus),
                ..normal
            },
            button::Status::Pressed | button::Status::Disabled => normal,
        }
    }

    /// For what takes something away.
    pub fn negative_button(&self, status: button::Status) -> button::Style {
        button::Style { text_color: self.negative, ..self.button(status) }
    }

    /// For an entry in a list.
    pub fn entry(&self, is_chosen: bool, status: button::Status) -> button::Style {
        let background = match status {
            _ if is_chosen => Some(self.selection),
            button::Status::Hovered | button::Status::Pressed => Some(self.focus.scale_alpha(0.25)),
            button::Status::Active | button::Status::Disabled => None,
        };
        button::Style {
            background: background.map(Into::into),
            text_color: if is_chosen { self.selected_text } else { self.text },
            border: border::rounded(RADIUS),
            ..Default::default()
        }
    }

    /// Behind a list, or around one thing in it.
    pub fn view(&self) -> container::Style {
        container::background(self.view).border(self.border(self.line()))
    }

    pub fn rule(&self) -> rule::Style {
        rule::Style {
            color: self.line(),
            radius: 0.0.into(),
            fill_mode: rule::FillMode::Full,
            snap: true,
        }
    }

    pub fn field(&self, status: text_input::Status) -> text_input::Style {
        let edge = match status {
            text_input::Status::Active | text_input::Status::Disabled => self.line(),
            text_input::Status::Hovered | text_input::Status::Focused { .. } => self.focus,
        };
        text_input::Style {
            background: self.view.into(),
            border: self.border(edge),
            icon: self.text,
            placeholder: self.quiet_text,
            value: self.text,
            selection: self.selection,
        }
    }

    pub fn choice(&self, status: pick_list::Status) -> pick_list::Style {
        let edge = match status {
            pick_list::Status::Active => self.line(),
            pick_list::Status::Hovered | pick_list::Status::Opened { .. } => self.focus,
        };
        pick_list::Style {
            text_color: self.text,
            placeholder_color: self.quiet_text,
            handle_color: self.text,
            background: self.button.into(),
            border: self.border(edge),
        }
    }

    /// The list that a choice opens.
    pub fn menu(&self) -> overlay::menu::Style {
        overlay::menu::Style {
            background: self.view.into(),
            border: self.border(self.line()),
            text_color: self.text,
            selected_text_color: self.selected_text,
            selected_background: self.selection.into(),
            shadow: Default::default(),
        }
    }

    pub fn radio(&self, status: radio::Status) -> radio::Style {
        let is_used = match status {
            radio::Status::Active { is_selected } => is_selected,
            radio::Status::Hovered { .. } => true,
        };
        radio::Style {
            background: self.button.into(),
            dot_color: self.focus,
            border_width: 1.0,
            border_color: if is_used { self.focus } else { self.line() },
            text_color: Some(self.text),
        }
    }
}

fn mix(one: Color, other: Color, part: f32) -> Color {
    let mix = |one: f32, other: f32| one + (other - one) * part;
    Color::from_rgb(mix(one.r, other.r), mix(one.g, other.g), mix(one.b, other.b))
}
