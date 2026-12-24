use iced::Color;
use iced::widget::button::Status;
use odial::scheme::Scheme;
use odial_settings::colours::Colours;

#[test]
fn breeze_is_readable_in_light_and_dark() {
    let brightness = |colour: Color| colour.relative_luminance();
    for colours in [Colours::BREEZE_LIGHT, Colours::BREEZE_DARK] {
        for background in [colours.window, colours.view, colours.button] {
            let (text, background) = (brightness(colours.text), brightness(background));
            let contrast = (text.max(background) + 0.05) / (text.min(background) + 0.05);
            assert!(contrast > 7.0, "{contrast}");
        }
    }
    assert!(brightness(Colours::BREEZE_LIGHT.window) > brightness(Colours::BREEZE_DARK.window));
}

#[test]
fn the_colours_of_a_scheme_are_used() {
    let scheme = Scheme { text: [35, 38, 39], negative: [218, 68, 83], ..Scheme::BREEZE_DARK };
    let colours = Colours::of(scheme);
    assert_eq!(colours.text, Color::from_rgb8(35, 38, 39));
    assert_eq!(colours.negative, Color::from_rgb8(218, 68, 83));
    assert_eq!(colours.window, Colours::BREEZE_DARK.window);

    let colours = Colours::of(Scheme { button_text: [1, 2, 3], ..Scheme::BREEZE_DARK });
    for style in [colours.button(Status::Active), colours.main_button(Status::Active)] {
        assert_eq!(style.text_color, Color::from_rgb8(1, 2, 3));
    }
}
