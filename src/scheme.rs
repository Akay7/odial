//! Colours for the programs that draw. `platform::scheme` finds out which ones the user has chosen
//! for the desktop. `odial` itself does not use them.

pub type Rgb = [u8; 3];

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Scheme {
    /// Behind everything.
    pub window: Rgb,
    /// Behind lists and in text fields.
    pub view: Rgb,
    pub button: Rgb,
    pub button_text: Rgb,
    pub text: Rgb,
    pub quiet_text: Rgb,
    pub selection: Rgb,
    pub selected_text: Rgb,
    /// Around what is used at the moment.
    pub focus: Rgb,
    pub negative: Rgb,
    /// How strong lines between surfaces are, from 0 to 1. They have the colour of the text.
    pub line: f64,
}

/// KDE mixes the text into the background with this strength.
pub(crate) const KDE_LINE: f64 = 0.25;

impl Scheme {
    pub const BREEZE_LIGHT: Self = Self {
        window: [239, 240, 241],
        view: [255, 255, 255],
        button: [252, 252, 252],
        button_text: [35, 38, 41],
        text: [35, 38, 41],
        quiet_text: [112, 125, 138],
        selection: [61, 174, 233],
        selected_text: [255, 255, 255],
        focus: [61, 174, 233],
        negative: [218, 68, 83],
        line: KDE_LINE,
    };

    pub const BREEZE_DARK: Self = Self {
        window: [32, 35, 38],
        view: [20, 22, 24],
        button: [41, 44, 48],
        button_text: [252, 252, 252],
        text: [252, 252, 252],
        quiet_text: [161, 169, 177],
        selection: [61, 174, 233],
        selected_text: [252, 252, 252],
        focus: [61, 174, 233],
        negative: [218, 68, 83],
        line: KDE_LINE,
    };
}

/// What the settings of Windows say about colours.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Windows {
    /// The light or the dark mode.
    Mode {
        /// For texts, so it is light in the dark mode.
        foreground: Rgb,
        /// The shades of the accent colour that Windows uses for its own controls: `AccentLight2`
        /// in the dark mode, and `AccentDark1` in the light one.
        accent_light: Rgb,
        accent_dark: Rgb,
    },
    Contrast(Contrast),
}

/// A contrast theme, which people choose who need stronger colours or certain ones.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Contrast {
    pub window: Rgb,
    pub window_text: Rgb,
    pub button: Rgb,
    pub button_text: Rgb,
    pub grey_text: Rgb,
    pub highlight: Rgb,
    pub highlight_text: Rgb,
}

/// The surfaces of Windows 11 without its transparency, and its texts.
impl Scheme {
    /// Without an answer from Windows, it is the light mode with the accent colour that a new
    /// Windows has.
    pub fn windows(colours: Option<Windows>) -> Self {
        const NEW: Windows = Windows::Mode {
            foreground: [0, 0, 0],
            accent_light: [0x4c, 0xc2, 0xff],
            accent_dark: [0x00, 0x67, 0xc0],
        };
        match colours.unwrap_or(NEW) {
            Windows::Mode { foreground, accent_light, .. } if is_light(foreground) => {
                Self::windows_dark(accent_light)
            }
            Windows::Mode { accent_dark, .. } => Self::windows_light(accent_dark),
            Windows::Contrast(theme) => Self {
                window: theme.window,
                view: theme.window,
                button: theme.button,
                button_text: theme.button_text,
                text: theme.window_text,
                quiet_text: theme.grey_text,
                selection: theme.highlight,
                selected_text: theme.highlight_text,
                focus: theme.highlight,
                negative: theme.window_text,
                line: 1.0,
            },
        }
    }

    fn windows_dark(accent: Rgb) -> Self {
        const WHITE: Rgb = [0xff, 0xff, 0xff];
        Self {
            window: [0x20, 0x20, 0x20],
            view: [0x2b, 0x2b, 0x2b],
            button: [0x2d, 0x2d, 0x2d],
            button_text: WHITE,
            text: WHITE,
            quiet_text: [0xcc, 0xcc, 0xcc],
            selection: accent,
            selected_text: readable_on(accent),
            focus: accent,
            negative: [0xff, 0x99, 0xa4],
            line: 0.12,
        }
    }

    fn windows_light(accent: Rgb) -> Self {
        const INK: Rgb = [0x1a, 0x1a, 0x1a];
        Self {
            window: [0xf3, 0xf3, 0xf3],
            view: [0xfb, 0xfb, 0xfb],
            button: [0xfb, 0xfb, 0xfb],
            button_text: INK,
            text: INK,
            quiet_text: [0x5c, 0x5c, 0x5c],
            selection: accent,
            selected_text: readable_on(accent),
            focus: accent,
            negative: [0xc4, 0x2b, 0x1c],
            line: 0.12,
        }
    }
}

/// As Microsoft describes it for finding out the mode.
fn is_light([red, green, blue]: Rgb) -> bool {
    2 * u32::from(red) + 5 * u32::from(green) + u32::from(blue) > 8 * 128
}

/// Black or white, whichever has more contrast. That is at least 4.58 to 1 on every colour.
/// Windows always takes white in the light mode, which is hard to read on yellow.
fn readable_on(background: Rgb) -> Rgb {
    let (black, white) = ([0; 3], [0xff; 3]);
    if contrast(black, background) > contrast(white, background) { black } else { white }
}

/// How well one colour can be seen on the other, from 1 to 21, as the guidelines for web pages
/// (WCAG) say it.
pub fn contrast(one: Rgb, other: Rgb) -> f64 {
    let (one, other) = (brightness(one) + 0.05, brightness(other) + 0.05);
    one.max(other) / one.min(other)
}

/// As the eye sees it, from 0 to 1.
fn brightness(colour: Rgb) -> f64 {
    let [red, green, blue] = colour.map(|colour| {
        let colour = f64::from(colour) / 255.0;
        if colour <= 0.04045 { colour / 12.92 } else { ((colour + 0.055) / 1.055).powf(2.4) }
    });
    0.2126 * red + 0.7152 * green + 0.0722 * blue
}
