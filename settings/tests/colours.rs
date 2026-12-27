use iced::widget::button::Status;
use iced::widget::{radio, text_input, toggler};
use iced::{Background, Color};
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

// Windows

/// Of Windows 11 with its standard blue.
const LIGHT: Scheme = Scheme {
    window: [0xf3, 0xf3, 0xf3],
    view: [0xfb, 0xfb, 0xfb],
    button: [0xfb, 0xfb, 0xfb],
    button_text: [0x1a, 0x1a, 0x1a],
    text: [0x1a, 0x1a, 0x1a],
    quiet_text: [0x5c, 0x5c, 0x5c],
    selection: [0x00, 0x5f, 0xb8],
    selected_text: [255, 255, 255],
    focus: [0x00, 0x5f, 0xb8],
    negative: [0xc4, 0x2b, 0x1c],
    line: 0.12,
};
const DARK: Scheme = Scheme {
    window: [0x20, 0x20, 0x20],
    view: [0x2b, 0x2b, 0x2b],
    button: [0x2d, 0x2d, 0x2d],
    button_text: [255, 255, 255],
    text: [255, 255, 255],
    quiet_text: [0xcc, 0xcc, 0xcc],
    selection: [0x60, 0xcd, 0xff],
    selected_text: [0, 0, 0],
    focus: [0x60, 0xcd, 0xff],
    negative: [0xff, 0x99, 0xa4],
    line: 0.12,
};

fn windows() -> [(Colours, Color, Color); 2] {
    let accent = |scheme: Scheme| {
        let [red, green, blue] = scheme.selection;
        Color::from_rgb8(red, green, blue)
    };
    [
        (Colours::windows(LIGHT), Color::BLACK, accent(LIGHT)),
        (Colours::windows(DARK), Color::WHITE, accent(DARK)),
    ]
}

/// Which part of a colour in percent, for messages that can be read.
fn part(colour: Color, percent: f32) -> Color {
    colour.scale_alpha(percent / 100.0)
}

fn background(background: Option<Background>) -> Color {
    match background {
        Some(Background::Color(colour)) => colour,
        None => Color::TRANSPARENT,
        other => panic!("{other:?}"),
    }
}

/// `light` and `dark` in one call, in this order.
fn in_both(of: impl Fn(&Colours) -> Color, light: Color, dark: Color) {
    let [(is_light, ..), (is_dark, ..)] = windows();
    assert_eq!((of(&is_light), of(&is_dark)), (light, dark));
}

#[test]
fn buttons_of_windows_have_its_colours() {
    let grey = Color::from_rgb8(0xf9, 0xf9, 0xf9);
    for (status, light, dark) in [
        (Status::Active, part(Color::WHITE, 70.0), part(Color::WHITE, 6.0)),
        (Status::Hovered, part(grey, 50.0), part(Color::WHITE, 8.0)),
        (Status::Pressed, part(grey, 30.0), part(Color::WHITE, 3.0)),
        (Status::Disabled, part(grey, 30.0), part(Color::WHITE, 4.0)),
    ] {
        in_both(|colours| background(colours.button(status).background), light, dark);
        in_both(
            |colours| colours.button(status).border.color,
            part(Color::BLACK, 6.0),
            part(Color::WHITE, 7.0),
        );
    }
    let text = |status| move |colours: &Colours| colours.button(status).text_color;
    in_both(text(Status::Active), Color::from_rgb8(0x1a, 0x1a, 0x1a), Color::WHITE);
    in_both(text(Status::Disabled), part(Color::BLACK, 36.0), part(Color::WHITE, 36.0));
}

#[test]
fn the_main_button_of_windows_has_the_accent_colour() {
    for (colours, base, accent) in windows() {
        for (status, percent) in
            [(Status::Active, 100.0), (Status::Hovered, 90.0), (Status::Pressed, 80.0)]
        {
            let style = colours.main_button(status);
            assert_eq!(background(style.background), part(accent, percent), "{status:?}");
            assert_eq!(style.text_color, colours.selected_text);
            assert_eq!(style.border.width, 0.0);
        }
        let style = colours.main_button(Status::Disabled);
        let (behind, text) = if base == Color::BLACK { (22.0, 100.0) } else { (16.0, 53.0) };
        assert_eq!(background(style.background), part(base, behind));
        assert_eq!(style.text_color, part(Color::WHITE, text));

        // One of several, such as a style.
        assert_eq!(colours.option(true, Status::Active), colours.main_button(Status::Active));
        assert_eq!(colours.option(false, Status::Active), colours.button(Status::Active));
    }
}

#[test]
fn a_chosen_entry_of_windows_keeps_its_text_and_gets_a_bar() {
    for (colours, base, accent) in windows() {
        let (used, pressed) = if base == Color::BLACK { (3.5, 2.4) } else { (6.0, 4.0) };
        for (is_chosen, status, expected) in [
            (false, Status::Active, Color::TRANSPARENT),
            (false, Status::Hovered, part(base, used)),
            (false, Status::Pressed, part(base, pressed)),
            (true, Status::Active, part(base, used)),
            (true, Status::Pressed, part(base, pressed)),
        ] {
            let style = colours.entry(is_chosen, status);
            assert_eq!(background(style.background), expected, "{is_chosen} {status:?}");
            assert_eq!(style.text_color, colours.text);
        }
        assert_eq!(background(colours.bar().unwrap().background), accent);
    }
    assert_eq!(Colours::BREEZE_LIGHT.bar(), None, "a chosen entry is blue there");
}

#[test]
fn switches_of_windows_are_filled_when_they_are_on() {
    for (colours, base, accent) in windows() {
        let outline = part(base, if base == Color::BLACK { 45.0 } else { 55.0 });
        let on = colours.switch(toggler::Status::Active { is_toggled: true });
        assert_eq!(on.background, accent.into());
        assert_eq!(on.foreground, colours.selected_text.into());
        let off = colours.switch(toggler::Status::Active { is_toggled: false });
        assert_eq!(off.background_border_color, outline);
        // A knob of 12 in a switch of 20
        assert_eq!((off.padding_ratio, on.padding_ratio), (0.2, 0.2));

        let on = colours.radio(radio::Status::Active { is_selected: true });
        assert_eq!((on.background, on.dot_color), (accent.into(), colours.selected_text));
        let off = colours.radio(radio::Status::Active { is_selected: false });
        assert_eq!(off.border_color, outline);

        let field = |status| colours.field(status).border.color;
        assert_eq!(field(text_input::Status::Focused { is_hovered: false }), accent);
        assert_ne!(field(text_input::Status::Hovered), accent);

        let notice = if base == Color::BLACK { [0xff, 0xf4, 0xce] } else { [0x43, 0x35, 0x19] };
        assert_eq!(
            background(colours.warning().background),
            Color::from_rgb8(notice[0], notice[1], notice[2])
        );
        assert_eq!(background(colours.shade().background), part(Color::BLACK, 30.0));
    }
}

/// What is seen of a colour that lets some of the other one through.
fn over(colour: Color, behind: Color) -> Color {
    let mix = |front: f32, behind: f32| behind + (front - behind) * colour.a;
    Color::from_rgb(mix(colour.r, behind.r), mix(colour.g, behind.g), mix(colour.b, behind.b))
}

/// Also for accent colours that are neither light nor dark.
#[test]
fn the_text_on_the_main_button_is_readable_on_every_accent_colour() {
    let steps = (0..=255).step_by(15);
    let better = |accent: Color| {
        let is_black =
            accent.relative_contrast(Color::BLACK) > accent.relative_contrast(Color::WHITE);
        if is_black { [0; 3] } else { [255; 3] }
    };
    for (red, green, blue) in steps
        .clone()
        .flat_map(|r| steps.clone().map(move |g| (r, g)))
        .flat_map(|(r, g)| steps.clone().map(move |b| (r as u8, g as u8, b as u8)))
    {
        let accent = [red, green, blue];
        let selected_text = better(Color::from_rgb8(red, green, blue));
        for scheme in [LIGHT, DARK] {
            let scheme = Scheme { selection: accent, focus: accent, selected_text, ..scheme };
            let colours = Colours::windows(scheme);
            // The last one is only seen for a moment.
            for (status, least) in
                [(Status::Active, 4.5), (Status::Hovered, 4.5), (Status::Pressed, 3.0)]
            {
                for behind in [colours.window, colours.view] {
                    let style = colours.main_button(status);
                    let button = over(background(style.background), behind);
                    let contrast = over(style.text_color, button).relative_contrast(button);
                    assert!(contrast >= least, "{contrast} for {accent:?}, {status:?}");
                }
            }
        }
    }
}

/// Such as "Aquatic". Its colours have nothing in common with the others.
#[test]
fn a_contrast_theme_has_strong_lines_and_its_own_colour_for_what_is_chosen() {
    let scheme = Scheme {
        window: [0x20, 0x20, 0x20],
        view: [0x20, 0x20, 0x20],
        button: [0x20, 0x20, 0x20],
        button_text: [255, 255, 255],
        text: [255, 255, 255],
        quiet_text: [0xa6, 0xa6, 0xa6],
        selection: [0x8e, 0xe3, 0xf0],
        selected_text: [0x26, 0x3b, 0x50],
        focus: [0x8e, 0xe3, 0xf0],
        negative: [255, 255, 255],
        // Between those of a contrast theme and what is behind them there is nothing in between.
        line: 1.0,
    };
    let colours = Colours::windows(scheme);
    let (text, behind) = (colours.text, colours.window);
    let button = colours.button(Status::Active);
    assert_eq!((background(button.background), button.border.color), (colours.button, text));
    assert_eq!(colours.rule().color, text);
    assert_eq!(colours.view().border.color, text);
    assert_eq!(colours.field(text_input::Status::Active).border.color, text);
    assert_eq!(colours.warning().border.color, text);
    assert_eq!(background(colours.warning().background), behind);

    let chosen = colours.entry(true, Status::Active);
    assert_eq!(background(chosen.background), colours.selection);
    assert_eq!(chosen.text_color, colours.selected_text);
    assert_eq!(colours.main_button(Status::Active).text_color, colours.selected_text);

    // Also while the dial is off, and nobody can choose.
    for status in [Status::Active, Status::Disabled] {
        let [chosen, other] = [true, false].map(|is_chosen| colours.option(is_chosen, status));
        let [chosen, other] = [chosen, other].map(|style| background(style.background));
        let contrast = chosen.relative_contrast(other);
        assert!(contrast >= 3.0, "{contrast} for {status:?}");
    }

    // Everything can be told from what is behind it.
    let disabled = colours.button(Status::Disabled);
    assert_eq!(
        (disabled.text_color, disabled.border.color),
        (colours.quiet_text, colours.quiet_text)
    );
    for status in [Status::Active, Status::Hovered, Status::Pressed, Status::Disabled] {
        for style in [
            colours.button(status),
            colours.main_button(status),
            colours.entry(false, status),
            colours.entry(true, status),
            colours.option(true, status),
        ] {
            let button = over(background(style.background), behind);
            let contrast = style.text_color.relative_contrast(button);
            assert!(contrast >= 4.5, "{contrast} for {status:?}: {style:?}");
        }
    }
}

#[test]
fn only_the_scheme_decides_about_light_and_dark() {
    let is_dark = |colours: Colours| colours.theme().extended_palette().is_dark;
    let [(light, ..), (dark, ..)] = windows();
    assert_eq!((is_dark(light), is_dark(dark)), (false, true), "the title bar follows it");
}
