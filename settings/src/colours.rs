//! The colours of KDE, so that the window looks like the rest of the desktop.

use iced::theme::Palette;
use iced::widget::{button, container, pick_list, radio, rule, text_input, toggler};
use iced::{Border, Color, Shadow, Theme, Vector, border, overlay};
use odial::scheme::{Rgb, Scheme};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Colours {
    /// Behind everything.
    pub window: Color,
    /// Behind lists and in text fields.
    pub view: Color,
    pub button: Color,
    pub button_text: Color,
    pub text: Color,
    pub quiet_text: Color,
    pub selection: Color,
    pub selected_text: Color,
    /// Around what is used at the moment.
    pub focus: Color,
    pub negative: Color,
}

const fn colour([red, green, blue]: Rgb) -> Color {
    Color::from_rgb8(red, green, blue)
}

/// How rounded things are in Breeze.
const RADIUS: f32 = 5.0;

impl Colours {
    pub const BREEZE_LIGHT: Self = Self::of(Scheme::BREEZE_LIGHT);
    pub const BREEZE_DARK: Self = Self::of(Scheme::BREEZE_DARK);

    pub const fn of(scheme: Scheme) -> Self {
        Self {
            window: colour(scheme.window),
            view: colour(scheme.view),
            button: colour(scheme.button),
            button_text: colour(scheme.button_text),
            text: colour(scheme.text),
            quiet_text: colour(scheme.quiet_text),
            selection: colour(scheme.selection),
            selected_text: colour(scheme.selected_text),
            focus: colour(scheme.focus),
            negative: colour(scheme.negative),
        }
    }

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
            text_color: self.button_text.scale_alpha(opacity),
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

    /// For one of several things, of which one is chosen.
    pub fn option(&self, is_chosen: bool, status: button::Status) -> button::Style {
        let normal = self.button(status);
        if !is_chosen {
            return normal;
        }
        let opacity = if status == button::Status::Disabled { 0.4 } else { 1.0 };
        button::Style {
            background: Some(self.selection.scale_alpha(opacity).into()),
            text_color: self.selected_text,
            ..normal
        }
    }

    /// Behind a list, or around one thing in it.
    pub fn view(&self) -> container::Style {
        container::background(self.view).border(self.border(self.line()))
    }

    /// A dialog above the page, like those of Breeze.
    pub fn dialog(&self) -> container::Style {
        let shadow = Shadow {
            color: Color::BLACK.scale_alpha(0.3),
            offset: Vector::new(0.0, 1.0),
            blur_radius: 2.0 * RADIUS,
        };
        self.view().shadow(shadow)
    }

    /// Over the page behind a dialog.
    pub fn shade(&self) -> container::Style {
        container::background(Color::BLACK.scale_alpha(0.3))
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
            text_color: self.button_text,
            placeholder_color: self.quiet_text,
            handle_color: self.button_text,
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

    pub fn switch(&self, status: toggler::Status) -> toggler::Style {
        let (is_on, is_used, opacity) = match status {
            toggler::Status::Active { is_toggled } => (is_toggled, false, 1.0),
            toggler::Status::Hovered { is_toggled } => (is_toggled, true, 1.0),
            toggler::Status::Disabled { is_toggled } => (is_toggled, false, 0.4),
        };
        let background = if is_on { mix(self.button, self.focus, 0.5) } else { self.button };
        let edge = if is_on || is_used { self.focus } else { self.line() };
        toggler::Style {
            background: background.scale_alpha(opacity).into(),
            background_border_width: 1.0,
            background_border_color: edge.scale_alpha(opacity),
            foreground: self.view.into(),
            foreground_border_width: 1.0,
            foreground_border_color: edge.scale_alpha(opacity),
            text_color: Some(self.text.scale_alpha(opacity)),
            border_radius: None,
            padding_ratio: 0.1,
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
