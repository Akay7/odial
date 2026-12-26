//! Controls that look like those of Windows 11. The colours are those of WinUI, with its opacities
//! in percent, see `Common_themeresources_any.xaml` there.

use iced::widget::text::Shaping;
use iced::widget::{button, container, pick_list, radio, rule, scrollable, text_input, toggler};
use iced::{Border, Color, Font, Shadow, Vector, border, overlay};

use super::{Colours, mix};

/// How rounded controls are, and what is above the others: dialogs and lists that open.
const RADIUS: f32 = 4.0;
const OUTER_RADIUS: f32 = 8.0;

/// The contrast that a text needs.
const READABLE: f32 = 4.5;

#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Mode {
    Light,
    Dark,
    /// The user has chosen every colour, so nothing is mixed: something half transparent could
    /// not be seen.
    Contrast,
}

/// The colours, and what they are used for on Windows.
pub(super) struct Look<'a> {
    pub colours: &'a Colours,
    pub mode: Mode,
}

const fn grey(brightness: u8) -> Color {
    Color::from_rgb8(brightness, brightness, brightness)
}

fn part(colour: Color, percent: f32) -> Color {
    colour.scale_alpha(percent / 100.0)
}

impl Look<'_> {
    /// Black in light mode and white in dark mode, both in percent.
    fn shade_of(&self, light: f32, dark: f32) -> Color {
        match self.mode {
            Mode::Light => part(Color::BLACK, light),
            Mode::Dark => part(Color::WHITE, dark),
            Mode::Contrast => self.colours.text,
        }
    }

    /// Around controls and cards, and between parts.
    fn line(&self) -> Color {
        self.shade_of(6.0, 7.0)
    }

    /// Around a switch or choice that is off.
    fn strong_line(&self) -> Color {
        self.shade_of(45.0, 55.0)
    }

    fn unavailable_text(&self) -> Color {
        match self.mode {
            Mode::Contrast => self.colours.quiet_text,
            _ => self.shade_of(36.0, 36.0),
        }
    }

    fn border(&self, colour: Color) -> Border {
        border::rounded(RADIUS).width(1).color(colour)
    }

    /// What controls are filled with.
    fn fill(&self, status: button::Status) -> Color {
        use button::Status::{Active, Disabled, Hovered, Pressed};

        match (self.mode, status) {
            (Mode::Light, Active) => part(Color::WHITE, 70.0),
            (Mode::Light, Hovered) => part(grey(0xf9), 50.0),
            (Mode::Light, Pressed | Disabled) => part(grey(0xf9), 30.0),
            (Mode::Dark, Active) => part(Color::WHITE, 6.0),
            (Mode::Dark, Hovered) => part(Color::WHITE, 8.0),
            (Mode::Dark, Pressed) => part(Color::WHITE, 3.0),
            (Mode::Dark, Disabled) => part(Color::WHITE, 4.0),
            (Mode::Contrast, Active | Disabled) => self.colours.button,
            (Mode::Contrast, Hovered | Pressed) => self.colours.selected_text,
        }
    }

    pub fn button(&self, status: button::Status) -> button::Style {
        let text = match (self.mode, status) {
            (_, button::Status::Disabled) => self.unavailable_text(),
            (Mode::Contrast, button::Status::Hovered | button::Status::Pressed) => {
                self.colours.selection
            }
            _ => self.colours.button_text,
        };
        let line = if self.mode == Mode::Contrast { text } else { self.line() };
        button::Style {
            background: Some(self.fill(status).into()),
            text_color: text,
            border: self.border(line),
            ..Default::default()
        }
    }

    pub fn main_button(&self, status: button::Status) -> button::Style {
        if self.mode == Mode::Contrast && status != button::Status::Active {
            return self.button(status);
        }
        self.accent_button(status)
    }

    fn accent_button(&self, status: button::Status) -> button::Style {
        let (background, text) = self.accented(status);
        button::Style {
            background: Some(background.into()),
            text_color: text,
            border: border::rounded(RADIUS),
            ..Default::default()
        }
    }

    pub fn option(&self, is_chosen: bool, status: button::Status) -> button::Style {
        // The main button looks like the others then, but this one has to show what is chosen.
        if is_chosen && self.mode == Mode::Contrast && status == button::Status::Disabled {
            return self.accent_button(status);
        }
        if is_chosen { self.main_button(status) } else { self.button(status) }
    }

    /// The colour of the main thing or of what is on, and of what is on top of it.
    fn accented(&self, status: button::Status) -> (Color, Color) {
        use button::Status::{Active, Disabled, Hovered, Pressed};

        let on_top = self.colours.selected_text;
        match (self.mode, status) {
            (Mode::Light, Disabled) => (part(Color::BLACK, 22.0), Color::WHITE),
            (Mode::Dark, Disabled) => (part(Color::WHITE, 16.0), part(Color::WHITE, 53.0)),
            (Mode::Contrast, Disabled) => (self.colours.quiet_text, self.colours.window),
            (Mode::Contrast, _) | (_, Active) => (self.colours.selection, on_top),
            (_, Hovered) => (self.used_accent(), on_top),
            (_, Pressed) => (part(self.colours.selection, 80.0), on_top),
        }
    }

    /// The accent colour under the pointer, a little fainter. If the text on it could not be read
    /// then, it stays as it is. That only happens if it is neither light nor dark.
    fn used_accent(&self) -> Color {
        let Colours { selection, selected_text, window, view, .. } = *self.colours;
        let is_readable = |behind| {
            let seen = mix(behind, selection, 0.9);
            selected_text.relative_contrast(seen) >= READABLE
        };
        let is_fainter = [window, view].into_iter().all(is_readable);
        part(selection, if is_fainter { 90.0 } else { 100.0 })
    }

    pub fn entry(&self, is_chosen: bool, status: button::Status) -> button::Style {
        let colours = self.colours;
        let is_pressed = status == button::Status::Pressed;
        let is_marked = is_chosen || is_pressed || status == button::Status::Hovered;
        let (background, text) = match self.mode {
            _ if !is_marked => (None, colours.text),
            Mode::Contrast => (Some(colours.selection), colours.selected_text),
            _ if is_pressed => (Some(self.shade_of(2.4, 4.0)), colours.text),
            _ => (Some(self.shade_of(3.5, 6.0)), colours.text),
        };
        button::Style {
            background: background.map(Into::into),
            text_color: text,
            border: border::rounded(RADIUS),
            ..Default::default()
        }
    }

    pub fn bar(&self) -> container::Style {
        let colour = match self.mode {
            Mode::Contrast => self.colours.selected_text,
            _ => self.colours.selection,
        };
        container::background(colour).border(border::rounded(1.5))
    }

    pub fn view(&self) -> container::Style {
        container::background(self.colours.view).border(self.border(self.line()))
    }

    pub fn dialog(&self) -> container::Style {
        let shadow = Shadow {
            color: part(Color::BLACK, 25.0),
            offset: Vector::new(0.0, 8.0),
            blur_radius: 24.0,
        };
        let border = border::rounded(OUTER_RADIUS).width(1).color(self.line());
        container::background(self.colours.window).border(border).shadow(shadow)
    }

    /// It is inside of the line around the dialog.
    pub fn dialog_text(&self) -> container::Style {
        let corners = border::top(OUTER_RADIUS - 1.0);
        container::background(self.colours.view).border(border::rounded(corners))
    }

    /// From the font of icons that Windows has.
    pub fn handle(&self) -> pick_list::Handle<Font> {
        pick_list::Handle::Static(pick_list::Icon {
            font: Font::with_name("Segoe Fluent Icons"),
            code_point: '\u{e70d}',
            size: Some(10.into()),
            line_height: Default::default(),
            shaping: Shaping::Basic,
        })
    }

    pub fn warning(&self) -> container::Style {
        let background = match self.mode {
            Mode::Light => Color::from_rgb8(0xff, 0xf4, 0xce),
            Mode::Dark => Color::from_rgb8(0x43, 0x35, 0x19),
            Mode::Contrast => self.colours.window,
        };
        container::background(background).border(self.border(self.line()))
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
        let colours = self.colours;
        let (fill, line) = match status {
            text_input::Status::Active => (button::Status::Active, self.line()),
            text_input::Status::Hovered => (button::Status::Hovered, self.line()),
            text_input::Status::Focused { .. } => (button::Status::Active, colours.focus),
            text_input::Status::Disabled => (button::Status::Disabled, self.line()),
        };
        let background = if self.mode == Mode::Contrast { colours.view } else { self.fill(fill) };
        let is_available = status != text_input::Status::Disabled;
        text_input::Style {
            background: background.into(),
            border: self.border(line),
            icon: colours.text,
            placeholder: colours.quiet_text,
            value: if is_available { colours.text } else { self.unavailable_text() },
            // The text keeps its own colour there.
            selection: part(colours.selection, 40.0),
        }
    }

    pub fn choice(&self, status: pick_list::Status) -> pick_list::Style {
        let status = match status {
            pick_list::Status::Active => button::Status::Active,
            pick_list::Status::Hovered => button::Status::Hovered,
            pick_list::Status::Opened { .. } => button::Status::Pressed,
        };
        let button = self.button(status);
        pick_list::Style {
            text_color: button.text_color,
            placeholder_color: self.colours.quiet_text,
            handle_color: button.text_color,
            background: self.fill(status).into(),
            border: button.border,
        }
    }

    pub fn menu(&self) -> overlay::menu::Style {
        let colours = self.colours;
        let chosen = self.entry(true, button::Status::Active);
        overlay::menu::Style {
            background: colours.view.into(),
            border: border::rounded(OUTER_RADIUS).width(1).color(self.line()),
            text_color: colours.text,
            selected_text_color: chosen.text_color,
            selected_background: chosen.background.unwrap_or(colours.view.into()),
            shadow: Shadow {
                color: part(Color::BLACK, 14.0),
                offset: Vector::new(0.0, 4.0),
                blur_radius: 12.0,
            },
        }
    }

    pub fn switch(&self, status: toggler::Status) -> toggler::Style {
        let (is_on, status) = match status {
            toggler::Status::Active { is_toggled } => (is_toggled, button::Status::Active),
            toggler::Status::Hovered { is_toggled } => (is_toggled, button::Status::Hovered),
            toggler::Status::Disabled { is_toggled } => (is_toggled, button::Status::Disabled),
        };
        let (background, line, knob) = self.mark(is_on, status);
        let is_available = status != button::Status::Disabled;
        let text = if is_available { self.colours.text } else { self.unavailable_text() };
        toggler::Style {
            background: background.into(),
            background_border_width: 1.0,
            background_border_color: line,
            foreground: knob.into(),
            foreground_border_width: 0.0,
            foreground_border_color: Color::TRANSPARENT,
            text_color: Some(text),
            border_radius: None,
            // The knob is 12 high, with 4 above and below it.
            padding_ratio: 0.2,
        }
    }

    pub fn radio(&self, status: radio::Status) -> radio::Style {
        let (is_on, status) = match status {
            radio::Status::Active { is_selected } => (is_selected, button::Status::Active),
            radio::Status::Hovered { is_selected } => (is_selected, button::Status::Hovered),
        };
        let (background, line, dot) = self.mark(is_on, status);
        radio::Style {
            background: background.into(),
            dot_color: dot,
            border_width: 1.0,
            border_color: line,
            text_color: Some(self.colours.text),
        }
    }

    /// The colours of a switch or choice: what it is filled with, its line, and its knob or dot.
    fn mark(&self, is_on: bool, status: button::Status) -> (Color, Color, Color) {
        if is_on {
            let (background, knob) = self.accented(status);
            // A half transparent line would be seen on top of the same colour.
            return (background, Color::TRANSPARENT, knob);
        }
        let is_available = status != button::Status::Disabled;
        if self.mode == Mode::Contrast {
            let line = if is_available { self.colours.text } else { self.colours.quiet_text };
            return (self.colours.button, line, line);
        }
        if !is_available {
            return (Color::TRANSPARENT, self.shade_of(22.0, 16.0), self.unavailable_text());
        }
        let is_used = status == button::Status::Hovered;
        let background = if is_used { self.shade_of(6.0, 4.0) } else { self.shade_of(2.4, 10.0) };
        (background, self.strong_line(), self.colours.quiet_text)
    }

    /// Only the part that moves can be seen.
    pub fn scroll(&self, normal: scrollable::Style) -> scrollable::Style {
        let rail = scrollable::Rail {
            background: None,
            border: Border::default(),
            scroller: scrollable::Scroller {
                background: self.strong_line().into(),
                border: border::rounded(3),
            },
        };
        scrollable::Style { vertical_rail: rail, horizontal_rail: rail, ..normal }
    }
}
