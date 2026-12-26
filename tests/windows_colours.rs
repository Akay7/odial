//! What odial makes of the colours that the settings of Windows name.

use odial::scheme::{Contrast, Rgb, Scheme, Windows, contrast};

const BLACK: Rgb = [0, 0, 0];
const WHITE: Rgb = [255, 255, 255];
const PALE: Rgb = [0x4c, 0xc2, 0xff];
const DEEP: Rgb = [0x00, 0x67, 0xc0];

fn dark(accent_light: Rgb) -> Scheme {
    Scheme::windows(Some(Windows::Mode { foreground: WHITE, accent_light, accent_dark: DEEP }))
}

fn light(accent_dark: Rgb) -> Scheme {
    Scheme::windows(Some(Windows::Mode { foreground: BLACK, accent_light: PALE, accent_dark }))
}

/// As the eye sees it, from 0 to 1.
fn brightness(colour: Rgb) -> f64 {
    let [red, green, blue] = colour.map(|colour| {
        let colour = f64::from(colour) / 255.0;
        if colour <= 0.04045 { colour / 12.92 } else { ((colour + 0.055) / 1.055).powf(2.4) }
    });
    0.2126 * red + 0.7152 * green + 0.0722 * blue
}

/// Known pairs, because the other tests rely on it.
#[test]
fn the_contrast_is_that_of_the_guidelines_for_web_pages() {
    assert!((contrast(BLACK, WHITE) - 21.0).abs() < 0.001);
    assert!((contrast([0x76; 3], WHITE) - 4.54).abs() < 0.01);
    assert!((contrast(WHITE, [0xff, 0, 0]) - 4.0).abs() < 0.01);
    assert!((contrast([0, 0, 0xff], WHITE) - 8.59).abs() < 0.01);
    assert_eq!(contrast(DEEP, DEEP), 1.0);
}

#[test]
fn the_dark_mode_has_the_lighter_shade_of_the_accent_colour() {
    let scheme = dark(PALE);
    assert!(brightness(scheme.window) < 0.05 && brightness(scheme.view) < 0.05);
    assert_eq!((scheme.text, scheme.button_text), (WHITE, WHITE));
    assert_eq!((scheme.selection, scheme.focus), (PALE, PALE));
    assert_eq!(scheme.selected_text, BLACK, "as Windows does it for its blue");
}

#[test]
fn the_light_mode_has_the_darker_shade_of_the_accent_colour() {
    let scheme = light(DEEP);
    assert!(brightness(scheme.window) > 0.8 && brightness(scheme.view) > 0.8);
    assert!(brightness(scheme.text) < 0.05 && scheme.button_text == scheme.text);
    assert_eq!((scheme.selection, scheme.focus), (DEEP, DEEP));
    assert_eq!(scheme.selected_text, WHITE, "as Windows does it for its blue");
}

#[test]
fn every_text_is_readable_with_every_accent_colour() {
    let steps = || (0..=255).step_by(51).map(|step| step as u8);
    for red in steps() {
        for green in steps() {
            for blue in steps() {
                let accent = [red, green, blue];
                for scheme in [dark(accent), light(accent)] {
                    let on_accent = contrast(scheme.selected_text, scheme.selection);
                    assert!(on_accent >= 4.5, "{on_accent:.2} on {accent:?}");
                }
            }
        }
    }
    for scheme in [dark(PALE), light(DEEP)] {
        for background in [scheme.window, scheme.view, scheme.button] {
            assert!(contrast(scheme.text, background) >= 7.0);
            assert!(contrast(scheme.quiet_text, background) >= 4.5);
            assert!(contrast(scheme.negative, background) >= 4.5);
        }
        assert!(contrast(scheme.button_text, scheme.button) >= 7.0);
    }
}

#[test]
fn lines_are_weaker_than_those_of_kde_but_there() {
    for scheme in [dark(PALE), light(DEEP)] {
        assert!((0.05..Scheme::BREEZE_LIGHT.line).contains(&scheme.line), "{}", scheme.line);
    }
    assert_eq!((Scheme::BREEZE_LIGHT.line, Scheme::BREEZE_DARK.line), (0.25, 0.25));
}

#[test]
fn a_contrast_theme_decides_everything() {
    let theme = Contrast {
        window: [1, 0, 0],
        window_text: [2, 0, 0],
        button: [3, 0, 0],
        button_text: [4, 0, 0],
        grey_text: [5, 0, 0],
        highlight: [6, 0, 0],
        highlight_text: [7, 0, 0],
    };
    let expected = Scheme {
        window: [1, 0, 0],
        view: [1, 0, 0],
        button: [3, 0, 0],
        button_text: [4, 0, 0],
        text: [2, 0, 0],
        quiet_text: [5, 0, 0],
        selection: [6, 0, 0],
        // Also if another one could be read better.
        selected_text: [7, 0, 0],
        focus: [6, 0, 0],
        // Such a theme has no colour for this.
        negative: [2, 0, 0],
        line: 1.0,
    };
    assert_eq!(Scheme::windows(Some(Windows::Contrast(theme))), expected);
}

#[test]
fn without_an_answer_it_is_the_light_mode_with_the_usual_blue() {
    assert_eq!(Scheme::windows(None), light(DEEP));
}

/// Shows them with `--nocapture`, to compare them with the settings.
#[cfg(target_os = "windows")]
#[test]
fn the_colours_of_this_computer_can_be_read() {
    let scheme = odial::windows::scheme::chosen().expect("there is always one");
    println!("{scheme:02x?}");
    assert!(contrast(scheme.selected_text, scheme.selection) >= 4.5 || scheme.line == 1.0);
    let settings = odial::windows::scheme::read().expect("the settings cannot be read");
    println!("{settings:02x?}");
    assert_eq!(Scheme::windows(Some(settings)), scheme);
}
