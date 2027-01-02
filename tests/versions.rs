//! Files of other versions of odial, see `configs`.

use std::time::Duration;

use odial::config::{
    Action, Aim, Config, Display, Key, Layout, Modifier, Position, Settings, Size, Style, Wheel,
    Window,
};

const FIRST: &str = include_str!("configs/0.1.0.toml");
const GROUPS: &str = include_str!("configs/0.3.0.toml");
const STYLES: &str = include_str!("configs/0.4.0.toml");
const MODIFIERS: &str = include_str!("configs/0.5.0.toml");
const CURRENT: &str = include_str!("configs/current.toml");
const LATER: &str = include_str!("configs/later.toml");
const DEFAULTS: [&str; 5] = [
    include_str!("configs/default-0.1.0.toml"),
    include_str!("configs/default-0.3.0.toml"),
    include_str!("configs/default-0.4.0.toml"),
    include_str!("configs/default-0.5.0.toml"),
    include_str!("configs/default-windows-0.5.0.toml"),
];

const PRESS: &str = "title = \"T\"\npress = { scroll = 1 }\n";

fn parse(text: &str) -> Config {
    Config::parse(text).unwrap_or_else(|error| panic!("{error}"))
}

fn rejection(text: &str) -> String {
    match Config::parse(text) {
        Ok(_) => panic!("accepted:\n{text}"),
        Err(error) => error.to_string(),
    }
}

fn titles(config: &Config, class: &str) -> Vec<String> {
    let window = Window { class: class.into(), ..Default::default() };
    config.profile_for(&window).functions.iter().map(|f| f.title.clone()).collect()
}

/// The report for `swipe = false`, which earlier versions had.
fn swipe_is_gone(line: usize) -> Vec<String> {
    let note = "`swipe` has no effect any more, because only the swipe switches the dial";
    vec![format!("line {line}: {note}")]
}

/// What all files have in common.
fn check_common(config: &Config) {
    let settings = &config.settings;
    assert_eq!(settings.idle_timeout, Some(Duration::from_secs(60)));
    assert_eq!((settings.threshold, settings.menu_slices), (45.0, 6));
    let layout = Layout {
        icon_width: 200.0,
        icon_height: 210.0,
        center_x: 500.0,
        center_y: 510.0,
        diameter: 900.0,
        button_diameter: 300.0,
    };
    assert_eq!(config.layout, Some(layout));
    assert_eq!(config.display.margin, 8);
    let undo = &config.default.functions[0];
    assert_eq!((undo.title.as_str(), undo.threshold), ("Undo", Some(30.0)));
    assert_eq!(undo.icon.as_deref(), Some("/usr/share/icons/undo.svg"));
    let keys = vec![Key::KEY_LEFTCTRL, Key::KEY_Y];
    assert_eq!(undo.clockwise, Some(Action::Keys(keys)));
    assert_eq!(undo.counterclockwise, Some(Action::Scroll(-2)));
    assert_eq!((undo.value.as_deref(), undo.unit.as_deref()), (Some("echo 7"), Some("%")));
    let terminal = &config.default.functions[1];
    assert_eq!(terminal.press, Some(Action::Command("konsole".into())));
    assert_eq!(titles(config, "kate"), ["Zoom"]);
    let notes = Window { title: "My notes".into(), ..Default::default() };
    assert_eq!(config.profile_for(&notes).functions[0].title, "Zoom");
}

fn check_groups(config: &Config) {
    assert_eq!(config.settings.hide_after, None);
    assert_eq!(titles(config, "other"), ["Undo", "Terminal", "Programs"]);
    let group = config.default.functions[2].functions.as_ref().unwrap();
    assert_eq!(group.len(), 1);
    assert_eq!(group[0].press, Some(Action::Command("firefox".into())));
}

#[test]
fn files_of_earlier_versions_keep_their_meaning() {
    let first = parse(FIRST);
    check_common(&first);
    assert_eq!(titles(&first, "other"), ["Undo", "Terminal"]);
    assert_eq!(first.settings.hide_after, Some(Duration::from_secs(5)));
    let groups = parse(GROUPS);
    check_common(&groups);
    check_groups(&groups);
    for (config, line) in [(&first, 8), (&groups, 9)] {
        let old = Display { position: Position::BottomRight, margin: 8, ..Default::default() };
        assert_eq!(config.display, old);
        assert!(config.apps[0].profile.show);
        assert_eq!(config.ignored, swipe_is_gone(line));
    }
}

#[test]
fn the_defaults_of_earlier_versions_still_are_the_defaults() {
    for file in DEFAULTS {
        let (old, new) = (parse(file), parse(""));
        // Since 0.5.0, the dial does not switch off by itself. An older copy goes on as it was.
        let idle_timeout =
            file.contains("\nidle_timeout = 120").then_some(Duration::from_secs(120));
        assert_eq!(old.settings.idle_timeout, idle_timeout);
        let settings = Settings { idle_timeout: new.settings.idle_timeout, ..old.settings };
        assert_eq!(settings, new.settings);
        // Files name their style since 0.4.0, and each system has another usual one.
        let style = match file.lines().find(|line| line.starts_with("style = ")) {
            Some(line) if line.contains("\"windows\"") => Style::Windows,
            Some(_) => Style::Classic,
            None => new.display.style,
        };
        assert_eq!(old.display, Display { style, ..new.display });
        assert_eq!(titles(&parse(file), "any"), ["Scroll", "Volume", "Brightness"]);
        assert_eq!(old.ignored, [""; 0]);
    }
}

fn check_styles(config: &Config) {
    let display = Display {
        show: false,
        style: Style::Dusk,
        size: Size::Compact,
        position: Position::BottomRight,
        margin: 8,
    };
    assert_eq!(config.display, display);
    assert!(!config.apps[0].profile.show);
}

#[test]
fn every_setting_of_this_version_is_known() {
    // The first two are those of 0.4.0 and 0.5.0, which stay as they are.
    let files = [(STYLES, swipe_is_gone(9)), (MODIFIERS, vec![]), (CURRENT, vec![])];
    for (file, ignored) in files {
        let config = parse(file);
        check_common(&config);
        check_groups(&config);
        check_styles(&config);
        assert_eq!(config.ignored, ignored);
    }
    let modifier = |file| parse(file).default.functions[0].modifier;
    let shift = Some(Modifier::Shift);
    assert_eq!([STYLES, MODIFIERS, CURRENT].map(modifier), [None, shift, shift]);
    let game = &parse(CURRENT).apps[1].profile;
    let wheel = Wheel { hold: Key::KEY_TAB, aim: Aim::Mouse, reach: 200.0, back: true };
    assert_eq!(game.functions[0].wheel, Some(wheel));
    assert_eq!(game.functions[0].show, Some(false));
    assert!(game.windows_dial);
}

#[test]
fn a_file_of_a_later_version_works_without_what_is_new() {
    let config = parse(LATER);
    check_common(&config);
    check_groups(&config);
    // The new choices count as left out.
    assert_eq!(config.display, Display { show: false, margin: 8, ..Default::default() });
    // What needs something new is not there, but the applications keep their places.
    assert_eq!(config.apps.len(), 3);
    assert!(!config.apps[1].profile.show);
    for class in ["shooter", "racer", ""] {
        assert_eq!(titles(&config, class), titles(&config, "other"), "{class}");
    }
    assert_eq!(config.apps[0].profile, config.default);
    assert_eq!(config.apps[2].profile, config.default);
}

#[test]
fn everything_that_is_skipped_is_named_with_its_line() {
    let config = parse(LATER);
    let new = [
        ("language = ", "language"),
        ("vibration = ", "vibration"),
        ("second_dial = ", "second_dial"),
        ("style = ", "neon"),
        ("size = ", "huge"),
        ("position = ", "pointer"),
        ("opacity = ", "opacity"),
        ("[games.wheel]", "games"),
        ("inherit = ", "inherit"),
        ("clockwise = { keys", "repeat"),
        ("colour = ", "colour"),
        ("press = { gamepad = \"A\" }", "gamepad"),
        ("hold = ", "hold"),
        ("clockwise = { gamepad = \"B\" }", "gamepad"),
        ("press = { gamepad = \"X\" }", "gamepad"),
        ("desktop_file = ", "desktop_file"),
        ("priority = ", "priority"),
        ("clockwise = { gamepad = \"LX\" }", "gamepad"),
    ];
    let line = |start: &str| LATER.lines().position(|line| line.starts_with(start)).unwrap() + 1;
    for (start, name) in new {
        let place = format!("line {}: ", line(start));
        let is_named = |note: &&String| note.starts_with(&place) && note.contains(name);
        assert_eq!(config.ignored.iter().filter(is_named).count(), 1, "{start} {config:#?}");
    }
    let left_out = ["Weapons", "Jump", "Fire", "Pads", "Steer", "Shooter", "racer"];
    for name in left_out {
        let is_named = |note: &&String| note.contains(name) && note.contains("left out");
        assert_eq!(config.ignored.iter().filter(is_named).count(), 1, "{name}");
    }
    assert_eq!(config.ignored.len(), new.len() + left_out.len(), "{:#?}", config.ignored);
    let number =
        |note: &String| -> usize { note["line ".len()..note.find(':').unwrap()].parse().unwrap() };
    assert!(config.ignored.iter().map(number).is_sorted());
}

#[test]
fn unknown_settings_are_skipped_wherever_they_can_be() {
    for text in [
        format!("oops = 1\n[[default.function]]\n{PRESS}"),
        format!("[default]\noops = 1\n[[default.function]]\n{PRESS}"),
        format!("[[default.function]]\n{PRESS}oops = 1\n"),
        "[[default.function]]\ntitle = \"T\"\npress = { scroll = 1, oops = 1 }\n".into(),
        "default = { function = [{ title = \"T\", press = { scroll = 1 }, oops = 1 }] }".into(),
        format!("[display]\r\noops.new = 1\r\n[[default.function]]\r\n{PRESS}"),
        format!("\u{feff}settings.oops = 1\n[[default.function]]\n{PRESS}"),
    ] {
        let config = parse(&text);
        assert_eq!(titles(&config, "any"), ["T"], "{text}");
        assert!(matches!(&config.ignored[..], [note] if note.contains("oops")), "{text}");
        let place = text.lines().position(|line| line.contains("oops")).unwrap() + 1;
        assert!(config.ignored[0].starts_with(&format!("line {place}: ")), "{:?}", config.ignored);
    }
}

#[test]
fn a_function_with_an_unknown_key_works_from_the_menu() {
    let turning = "title = \"T\"\nclockwise = { scroll = 1 }\nmodifier = \"hyper\"\n";
    for text in [
        format!("[[default.function]]\n{turning}"),
        format!("[[default.function]]\ntitle = \"T\"\n[[default.function.function]]\n{turning}"),
    ] {
        let config = parse(&text);
        assert_eq!(titles(&config, "any"), ["T"]);
        assert!(config.default.quick.is_empty());
        let line = text.lines().count();
        assert_eq!(config.ignored, [format!("line {line}: the modifier `hyper` is not known")]);
    }
}

#[test]
fn a_function_that_no_longer_turns_goes_without_its_key() {
    let config = parse(&format!(
        "[[default.function]]\n{PRESS}modifier = \"shift\"\nclockwise = {{ gamepad = \"B\" }}\n"
    ));
    assert_eq!(titles(&config, "any"), ["T"]);
    assert!(config.default.quick.is_empty());
    let note = "the modifier is left out, because it needs what is not known";
    assert_eq!(config.ignored[0], format!("line 4: {note}"));
    assert!(config.ignored[1].contains("gamepad") && config.ignored.len() == 2);
}

#[test]
fn a_default_menu_with_nothing_known_is_the_built_in_one() {
    for text in
        ["[[default.function]]\ntitle = \"T\"\npress = { oops = 1 }\n", "[default]\noops = 1\n"]
    {
        assert_eq!(parse(text).default, parse("").default, "{text}");
    }
}

#[test]
fn a_name_in_a_report_stays_in_its_line() {
    let config = parse("\"a\\nb\" = 1\n[display]\nstyle = \"c\\u001b[31m\"\n");
    assert_eq!(config.ignored.len(), 2);
    assert!(config.ignored.iter().all(|note| !note.contains(char::is_control)));
}

#[test]
fn mistakes_beside_something_new_are_still_refused() {
    let new = "[games]\nrumble = 1\n";
    let app = "[[app]]\nmatch = [\"a\"]\n";
    for (text, name) in [
        ("[settings]\nidle_timeout = -1\n".to_string(), "idle_timeout"),
        ("[settings]\nmenu_slices = \"3\"\nvibration = 1\n".into(), "menu_slices"),
        ("[display]\nstyle = 3\n".into(), "style"),
        (format!("[[default.function]]\n{PRESS}clockwise = {{}}\nnew = 1\n"), "an action needs"),
        ("[[default.function]]\ntitle = \"Empty\"\n".into(), "Empty"),
        (
            "[[default.function]]\ntitle = \"T\"\npress = { keys = [\"KEY_OOPS\"], new = 1 }"
                .into(),
            "KEY_OOPS",
        ),
        (format!("[[app]]\n[[app.function]]\n{PRESS}"), "`match`"),
        (app.into(), "functions"),
    ] {
        let message = rejection(&format!("{text}{new}"));
        assert!(message.contains(name), "{text}: {message}");
        assert!(!message.contains("rumble"), "{text}: {message}");
    }
    // As if there were nothing new: with the place in the file.
    let message = rejection("vibration = 1\n[settings]\nthreshold = \"3\"\n");
    assert!(message.contains("line 3") && message.contains("threshold = "), "{message}");
}

#[test]
fn what_lacks_something_because_of_a_later_version_is_left_out() {
    let last = format!("[[default.function]]\n{PRESS}");
    // A title in another way
    let config =
        parse(&format!("[[default.function]]\nlabel = 1\npress = {{ scroll = 1 }}\n{last}"));
    assert_eq!(titles(&config, "any"), ["T"]);
    assert_eq!(config.ignored.len(), 2, "{:?}", config.ignored);
    // A layout in another way, or one with a misspelled name
    let config = parse(&format!("[layout]\nicon_widht = 1\n{last}"));
    assert_eq!(config.layout, None);
    assert!(config.ignored[1].starts_with("line 2: `icon_widht`"), "{:?}", config.ignored);
    assert!(config.ignored.iter().any(|note| note.contains("the layout is left out")));
    assert!(rejection("[layout]\nicon_width = 1\n").contains("icon_height"));
    assert!(rejection("[[default.function]]\npress = { scroll = 1 }\n").contains("title"));
    // A menu in another way
    assert_eq!(parse("[default]\nfunction = []\nring = 1\n").default, parse("").default);
}

#[test]
fn an_app_with_only_a_title_works_without_what_is_new() {
    let config =
        parse(&format!("[[app]]\ntitle = [\"Notes\"]\nnew = 1\n[[app.function]]\n{PRESS}"));
    let notes = Window { title: "my notes".into(), ..Default::default() };
    assert_eq!(config.profile_for(&notes).functions[0].title, "T");
    assert_eq!(config.ignored.len(), 1);
}

#[test]
fn a_wheel_of_a_later_version_is_used_as_far_as_it_is_known() {
    let last = format!("[[default.function]]\n{PRESS}");
    let with = |wheel: &str| {
        parse(&format!("[[default.function]]\ntitle = \"W\"\nwheel = {wheel}\n{last}"))
    };
    let config = with("{ hold = \"KEY_TAB\", rumble = true }");
    assert_eq!(titles(&config, "any"), ["W", "T"]);
    assert!(matches!(&config.ignored[..], [note] if note.contains("`rumble`")));
    // It would point in a way that the game does not expect, or not open at all.
    for wheel in ["{ hold = \"KEY_TAB\", aim = \"gyro\" }", "{ gesture = \"KEY_TAB\" }"] {
        let config = with(wheel);
        assert_eq!(titles(&config, "any"), ["T"], "{wheel}");
        assert_eq!(config.ignored.len(), 2, "{:?}", config.ignored);
        assert!(config.ignored.iter().any(|note| note.contains("`W` is left out")));
    }
    assert!(rejection("[[default.function]]\ntitle = \"W\"\nwheel = {}\n").contains("hold"));
}

#[test]
fn an_app_with_the_dial_of_windows_works_without_what_is_not_known() {
    let app = |line: &str| {
        let function = "[[app.function]]\ntitle = \"T\"\npress = { oops = 1 }\n";
        parse(&format!("[[app]]\nmatch = [\"paint\"]\n{line}oops = 1\n{function}"))
    };
    let config = app("windows_dial = true\n");
    assert_eq!(config.apps[0].patterns, ["paint"]);
    assert!(config.apps[0].profile.windows_dial);
    assert!(!config.ignored.iter().any(|note| note.contains("the app `paint`")));
    for line in ["", "windows_dial = false\n"] {
        let config = app(line);
        assert!(config.apps[0].patterns.is_empty(), "{line}");
        assert!(config.ignored.iter().any(|note| note.contains("the app `paint` is left out")));
    }
}
