//! What makes a style: colours, sizes, and which parts are drawn. `picture` draws all of them in
//! the same way.

use odial::config::{Size, Style};
use odial::scheme::{Rgb, Scheme, contrast};

/// Lengths are in points of a dial that is 236 points wide, whatever its size is.
#[derive(Debug, Clone, PartialEq)]
pub struct Look {
    /// Width and height on the screen, in points.
    pub size: u32,
    /// How much larger texts are than in classic, compared with the dial.
    pub text_scale: f64,
    /// How strong the shadow around the dial is.
    pub glow: f64,
    /// Behind the ring and the centre.
    pub ground: Option<Fill>,
    /// How far icons and titles in the ring are from the middle of the dial.
    pub icons: f64,
    /// From the inner to the outer edge of the ring's parts.
    pub band: (f64, f64),
    /// Between two parts.
    pub gap: f64,
    /// Upper and lower parts, and those without a function.
    pub shades: Option<Shades>,
    /// Around every part.
    pub part_line: Option<Line>,
    /// For the selected part, the value and the mark.
    pub accent: Rgb,
    pub accent_band: (f64, f64),
    /// How strong the shadow of the centre on the ring is.
    pub depth: f64,
    pub centre: Option<Fill>,
    pub rim: Option<Line>,
    pub pressed: Option<Fill>,
    pub pressed_rim: Option<Line>,
    /// An arc at the edge of the centre, which points to the selected part.
    pub has_mark: bool,
    /// Around texts, icons and the ring, if nothing is behind them.
    pub outline: Option<Rgb>,
    /// Behind the texts in the centre.
    pub label: Option<Fill>,
    /// For titles and icons in the ring.
    pub text: Rgb,
    /// For those in the selected part.
    pub selected_text: Rgb,
    /// For the title in the centre.
    pub title: Rgb,
    pub value: Rgb,
    pub pressed_title: Rgb,
}

/// From the top to the bottom of the dial.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Fill {
    pub top: Rgb,
    pub bottom: Rgb,
    pub opacity: f64,
}

impl Fill {
    /// Whether a text can be read everywhere on it. `colours` tells its colour and the one behind it
    /// from the one that is there.
    fn is_readable(self, colours: impl Fn(Rgb) -> (Rgb, Rgb)) -> bool {
        let pairs = [self.top, self.bottom].map(colours);
        pairs.into_iter().all(|(text, behind)| contrast(text, behind) >= READABLE)
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Shades {
    pub top: Rgb,
    pub bottom: Rgb,
    pub empty: Rgb,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Line {
    pub colour: Rgb,
    pub opacity: f64,
    pub width: f64,
}

/// The normal size.
const SIZE: u32 = 236;
/// From the centre to the edge of the dial.
const RING: (f64, f64) = (70.0, 110.0);

/// The least contrast between a text and what is behind it.
const READABLE: f64 = 4.5;

const fn flat(colour: Rgb) -> Option<Fill> {
    gradient(colour, colour)
}

const fn gradient(top: Rgb, bottom: Rgb) -> Option<Fill> {
    Some(Fill { top, bottom, opacity: 1.0 })
}

const fn line(colour: Rgb, opacity: f64, width: f64) -> Option<Line> {
    Some(Line { colour, opacity, width })
}

/// A colour over another one.
fn mix(over: Rgb, under: Rgb, strength: f64) -> Rgb {
    std::array::from_fn(|index| {
        let (over, under) = (f64::from(over[index]), f64::from(under[index]));
        (under + (over - under) * strength).round() as u8
    })
}

impl Look {
    /// Only asks for the `scheme` if the style needs it.
    pub fn of(style: Style, size: Size, scheme: impl FnOnce() -> Option<Scheme>) -> Self {
        let look = match style {
            Style::Classic => Self::classic(),
            Style::Dusk => Self::dusk(),
            Style::Kde | Style::Windows => Self::desktop(&scheme().unwrap_or(Scheme::BREEZE_LIGHT)),
            Style::Light => Self::light(),
            Style::Minimal => Self::minimal(),
        };
        match size {
            Size::Normal => look,
            Size::Compact => {
                Self { size: SIZE * 2 / 3 + 1, text_scale: look.text_scale * 1.2, ..look }
            }
        }
    }

    /// How strong the less important words in the centre are, from 0 to 1. They have the colour of
    /// the title, and are a little transparent if they can still be read.
    pub fn words(&self) -> f64 {
        // Without a centre, nobody knows what is behind them.
        let Some(centre) = self.centre else { return 1.0 };
        let can_read = |strength: &f64| {
            centre.is_readable(|behind| (mix(self.title, behind, *strength), behind))
        };
        [0.75, 0.85].into_iter().find(can_read).unwrap_or(1.0)
    }

    /// How strong the filling of a key in the centre is. It has the same colour as the letters on
    /// it, so they are harder to read with more of it.
    pub fn key_filling(&self) -> f64 {
        const FILLINGS: [f64; 3] = [0.12, 0.08, 0.04];

        // Without a centre, the letters have an edge of their own.
        let Some(centre) = self.centre else { return FILLINGS[0] };
        let can_read = |strength: &f64| {
            centre.is_readable(|behind| (self.title, mix(self.title, behind, *strength)))
        };
        FILLINGS.into_iter().find(can_read).unwrap_or(0.0)
    }

    /// In the colours of `dialpad_ui.py`.
    fn classic() -> Self {
        const CENTRE: Rgb = [0x21, 0x25, 0x35];
        const HIGHLIGHT: Rgb = [0xa5, 0x98, 0x8a];
        const TEXT: Rgb = [0xb9, 0xba, 0xb9];
        const LINE: Option<Line> = line(TEXT, 0.35, 1.0);
        const DARK: Rgb = [0x0e, 0x13, 0x1b];
        Self {
            size: SIZE,
            text_scale: 1.0,
            glow: 0.0,
            ground: Some(Fill { top: DARK, bottom: DARK, opacity: 0.88 }),
            icons: 90.0,
            band: RING,
            gap: 0.0,
            shades: None,
            part_line: LINE,
            accent: HIGHLIGHT,
            accent_band: RING,
            depth: 0.0,
            centre: flat(CENTRE),
            rim: LINE,
            pressed: flat(HIGHLIGHT),
            pressed_rim: LINE,
            has_mark: false,
            outline: None,
            label: None,
            text: TEXT,
            selected_text: CENTRE,
            title: TEXT,
            value: TEXT,
            pressed_title: CENTRE,
        }
    }

    /// Slate in the evening sun: a raised centre and one warm colour.
    fn dusk() -> Self {
        const AMBER: Rgb = [0xf0, 0xb0, 0x54];
        const PALE: Rgb = [0xe4, 0xec, 0xe8];
        Self {
            text_scale: 1.12,
            glow: 0.45,
            ground: flat([0x0a, 0x10, 0x10]),
            gap: 1.6,
            shades: Some(Shades {
                top: [0x33, 0x43, 0x42],
                bottom: [0x1b, 0x27, 0x27],
                empty: [0x10, 0x18, 0x18],
            }),
            part_line: None,
            accent: AMBER,
            depth: 0.75,
            centre: gradient([0x1d, 0x29, 0x2a], [0x36, 0x4c, 0x49]),
            rim: line([0x9c, 0xb4, 0xad], 0.55, 1.2),
            pressed: gradient([0x14, 0x1d, 0x1d], [0x1f, 0x2c, 0x2b]),
            pressed_rim: line(AMBER, 1.0, 3.0),
            has_mark: true,
            text: PALE,
            selected_text: [0x2b, 0x1c, 0x06],
            title: AMBER,
            value: PALE,
            pressed_title: AMBER,
            ..Self::classic()
        }
    }

    /// Flat, in the colours of KDE or Windows.
    fn desktop(scheme: &Scheme) -> Self {
        let edge = line(scheme.text, scheme.line, 1.0);
        Self {
            glow: 0.3,
            ground: flat(scheme.window),
            part_line: edge,
            accent: scheme.selection,
            centre: flat(scheme.view),
            rim: edge,
            pressed: flat(scheme.selection),
            pressed_rim: edge,
            text: scheme.text,
            selected_text: scheme.selected_text,
            title: scheme.text,
            value: scheme.text,
            pressed_title: scheme.selected_text,
            ..Self::classic()
        }
    }

    fn light() -> Self {
        const INK: Rgb = [0x2a, 0x2f, 0x3a];
        const BLUE: Rgb = [0x2f, 0x62, 0xc4];
        const WHITE: Rgb = [0xff, 0xff, 0xff];
        let edge = line(INK, 0.16, 1.0);
        Self {
            glow: 0.3,
            ground: gradient([0xf4, 0xf5, 0xf8], [0xe6, 0xe9, 0xef]),
            part_line: edge,
            accent: BLUE,
            depth: 0.18,
            centre: flat(WHITE),
            rim: edge,
            pressed: flat(BLUE),
            pressed_rim: edge,
            text: INK,
            selected_text: WHITE,
            title: INK,
            value: INK,
            pressed_title: WHITE,
            ..Self::classic()
        }
    }

    /// Only lines and letters, with a dark edge for light windows.
    fn minimal() -> Self {
        const WHITE: Rgb = [0xff, 0xff, 0xff];
        const YELLOW: Rgb = [0xff, 0xd2, 0x5e];
        const DARK: Rgb = [0x14, 0x17, 0x1d];
        let shades = Shades { top: WHITE, bottom: WHITE, empty: [0x9a, 0x9f, 0xa8] };
        Self {
            text_scale: 1.12,
            ground: None,
            icons: 84.0,
            band: (105.0, 107.5),
            gap: 5.0,
            shades: Some(shades),
            part_line: None,
            accent: YELLOW,
            accent_band: (103.0, 109.0),
            centre: None,
            rim: None,
            pressed: None,
            pressed_rim: line(YELLOW, 1.0, 3.0),
            outline: Some(DARK),
            label: Some(Fill { top: DARK, bottom: DARK, opacity: 0.6 }),
            text: WHITE,
            selected_text: YELLOW,
            title: WHITE,
            value: WHITE,
            pressed_title: YELLOW,
            ..Self::classic()
        }
    }
}
