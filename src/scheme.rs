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
}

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
    };
}
