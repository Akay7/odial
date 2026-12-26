//! The colours that the user has chosen in the settings of Windows.

use windows::UI::ViewManagement::{UIColorType, UISettings};
use windows::Win32::Graphics::Gdi::{
    COLOR_BTNFACE, COLOR_BTNTEXT, COLOR_GRAYTEXT, COLOR_HIGHLIGHT, COLOR_HIGHLIGHTTEXT,
    COLOR_WINDOW, COLOR_WINDOWTEXT, GetSysColor, SYS_COLOR_INDEX,
};
use windows::Win32::UI::Accessibility::{HCF_HIGHCONTRASTON, HIGHCONTRASTW};
use windows::Win32::UI::WindowsAndMessaging::{
    SPI_GETHIGHCONTRAST, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS, SystemParametersInfoW,
};

use crate::scheme::{Contrast, Rgb, Scheme, Windows};

/// There is always one here.
pub fn chosen() -> Option<Scheme> {
    let colours = read();
    if let Err(error) = &colours {
        tracing::warn!("cannot read the colours of Windows: {error}");
    }
    Some(Scheme::windows(colours.ok()))
}

pub fn read() -> windows::core::Result<Windows> {
    if has_contrast_theme() {
        return Ok(Windows::Contrast(Contrast {
            window: colour(COLOR_WINDOW),
            window_text: colour(COLOR_WINDOWTEXT),
            button: colour(COLOR_BTNFACE),
            button_text: colour(COLOR_BTNTEXT),
            grey_text: colour(COLOR_GRAYTEXT),
            highlight: colour(COLOR_HIGHLIGHT),
            highlight_text: colour(COLOR_HIGHLIGHTTEXT),
        }));
    }
    let settings = UISettings::new()?;
    let colour = |kind| settings.GetColorValue(kind).map(|colour| [colour.R, colour.G, colour.B]);
    Ok(Windows::Mode {
        foreground: colour(UIColorType::Foreground)?,
        accent_light: colour(UIColorType::AccentLight2)?,
        accent_dark: colour(UIColorType::AccentDark1)?,
    })
}

fn has_contrast_theme() -> bool {
    let size = size_of::<HIGHCONTRASTW>() as u32;
    let mut theme = HIGHCONTRASTW { cbSize: size, ..Default::default() };
    // SAFETY: `theme` is what this question writes to, and has its size.
    let answer = unsafe {
        let target = &raw mut theme;
        let nothing = SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0);
        SystemParametersInfoW(SPI_GETHIGHCONTRAST, size, Some(target.cast()), nothing)
    };
    answer.is_ok() && theme.dwFlags.contains(HCF_HIGHCONTRASTON)
}

fn colour(index: SYS_COLOR_INDEX) -> Rgb {
    // SAFETY: always allowed. The lowest byte is red.
    let [red, green, blue, _] = unsafe { GetSysColor(index) }.to_le_bytes();
    [red, green, blue]
}
