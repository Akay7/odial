use std::path::Path;
use std::time::Duration;

use odial::config::{
    Action, Active, Aim, Config, Display, Function, Key, Layout, Menu, Modifier, Need, Position,
    Profile, Size, Style, Wheel, Window,
};
use odial::output::keys_used;

const PROART: &str = "[layout]\nicon_width = 1\nicon_height = 2\ncenter_x = 100\ncenter_y = 100\ndiameter = 90\nbutton_diameter = 30\n";

fn parse(text: &str) -> Config {
    Config::parse(text).unwrap_or_else(|error| panic!("{error}"))
}

fn rejection(text: &str) -> String {
    match Config::parse(text) {
        Ok(_) => panic!("accepted:\n{text}"),
        Err(error) => error.to_string(),
    }
}

fn action(toml: &str) -> Action {
    let config = parse(&format!("[[default.function]]\ntitle = \"T\"\nclockwise = {toml}"));
    config.default.functions[0].clockwise.clone().unwrap()
}

fn titles(config: &Config, window: &Window) -> Vec<String> {
    let profile = config.profile_for(window);
    profile.functions.iter().map(|f| f.title.clone()).collect()
}

#[test]
fn empty_configuration_uses_defaults() {
    let config = parse("");
    assert_eq!(config.settings.idle_timeout, None);
    assert_eq!(config.settings.hide_after, Some(Duration::from_secs(5)));
    assert_eq!(config.settings.threshold, 90.0);
    assert_eq!(config.settings.menu_slices, 4);
    assert_eq!(titles(&config, &Window::default()), ["Scroll", "Volume", "Brightness"]);
    assert!(config.layout.is_none());
}

const FOR_LINUX: &str = include_str!("../config/default.toml");
const FOR_WINDOWS: &str = include_str!("../config/default-windows.toml");

#[test]
fn the_shipped_file_equals_the_built_in_defaults() {
    let shipped = if cfg!(target_os = "windows") { FOR_WINDOWS } else { FOR_LINUX };
    assert_eq!(parse(shipped), parse(""));
}

#[test]
fn the_defaults_of_both_systems_only_differ_in_commands_looks_and_the_size_of_steps() {
    let common = |text| {
        let mut config = parse(text);
        config.display.style = Style::DESKTOP;
        for function in &mut config.default.functions {
            function.icon = None;
            if function.value.take().is_some() {
                function.value = Some("a command".into());
                // A step of the volume is 5 % in KDE, but 2 % in Windows.
                function.threshold = None;
            }
        }
        config
    };
    assert_eq!(common(FOR_LINUX), common(FOR_WINDOWS));
}

#[test]
fn both_files_name_every_style_beside_the_setting() {
    for (file, own) in [(FOR_LINUX, Style::Classic), (FOR_WINDOWS, Style::Windows)] {
        assert_eq!(parse(file).display.style, own);
        let line = file.lines().find(|line| line.starts_with("style = ")).unwrap();
        let (_, comment) = line.split_once('#').unwrap();
        let words: Vec<_> = comment.split(|letter: char| !letter.is_alphanumeric()).collect();
        for style in Style::ALL {
            assert!(words.contains(&style.name()), "{style:?} in {line}");
        }
    }
}

#[test]
fn the_functions_for_windows_have_icons_that_come_with_odial() {
    for function in parse(FOR_WINDOWS).default.functions {
        let icon = function.icon.unwrap_or_else(|| panic!("{} has none", function.title));
        assert_eq!(Path::new(&icon).components().count(), 1, "only a name: {icon}");
        assert!(Path::new("display/icons").join(&icon).is_file(), "{icon}");
    }
}

#[test]
fn one_changed_setting_keeps_the_others() {
    let config = parse("[settings]\nidle_timeout = 0.5\nhide_after = 0");
    assert_eq!(config.settings.idle_timeout, Some(Duration::from_millis(500)));
    assert_eq!(config.settings.hide_after, None);
    assert_eq!(config.settings.threshold, 90.0);
    assert_eq!(parse("[settings]\nidle_timeout = 0").settings.idle_timeout, None);
}

/// Up to 0.4, the corner icon could be held, and the swipe switched off.
#[test]
fn settings_that_are_gone_are_still_accepted() {
    for (swipe, reports) in [("true", 0), ("false", 1), ("3", 0)] {
        let config =
            parse(&format!("[settings]\nactivation_time = 1.0\nswipe = {swipe}\nmenu_slices = 6"));
        assert_eq!(config.settings, parse("[settings]\nmenu_slices = 6").settings);
        assert_eq!(config.ignored.len(), reports, "{:?}", config.ignored);
    }
}

#[test]
fn actions_are_read() {
    assert_eq!(
        action(r#"{ keys = ["KEY_LEFTCTRL", "KEY_Z"] }"#),
        Action::Keys(vec![Key::KEY_LEFTCTRL, Key::KEY_Z])
    );
    assert_eq!(action("{ scroll = -2 }"), Action::Scroll(-2));
    assert_eq!(action(r#"{ command = "true" }"#), Action::Command("true".into()));
}

#[test]
fn bad_actions_are_rejected() {
    let reject =
        |toml: &str| rejection(&format!("[[default.function]]\ntitle = \"T\"\nclockwise = {toml}"));
    assert!(reject(r#"{ keys = ["KEY_NOPE"] }"#).contains("KEY_NOPE"));
    reject(r#"{ keys = ["KEY_A"], command = "true" }"#);
    reject("{ keys = [] }");
    reject("{ scroll = 0 }");
    reject(r#"{ command = " " }"#);
    reject("{}");
}

const APPS: &str = r#"
[[app]]
match = ["Code"]
[[app.function]]
title = "Undo"
press = { scroll = 1 }

[[app]]
match = ["firefox"]
title = ["YouTube"]
[[app.function]]
title = "Seek"
press = { scroll = 1 }

[[app]]
match = ["code"]
[[app.function]]
title = "Never"
press = { scroll = 1 }
"#;

#[test]
fn first_matching_app_wins_ignoring_case() {
    let config = parse(APPS);
    let by_executable = Window { executable: "/usr/share/code/code".into(), ..Default::default() };
    let by_class = Window { class: "org.mozilla.Firefox".into(), ..Default::default() };
    let by_title = Window { title: "Cats - YOUTUBE".into(), ..Default::default() };
    assert_eq!(titles(&config, &by_executable), ["Undo"]);
    assert_eq!(titles(&config, &by_class), ["Seek"]);
    assert_eq!(titles(&config, &by_title), ["Seek"]);
}

#[test]
fn a_pattern_after_an_equals_sign_is_the_whole_name() {
    let fits = |pattern: &str, class: &str, executable: &str| {
        let config = parse(&format!(
            "[[app]]\nmatch = [\"{pattern}\"]\n[[app.function]]\ntitle = \"T\"\npress = {{ scroll = 1 }}"
        ));
        let window = Window {
            class: class.into(),
            executable: executable.replace('/', "\\"),
            title: "code steam".into(),
        };
        let on_linux = Window { executable: executable.into(), ..window.clone() };
        let fits = config.menu_for(&window) == Menu::App(0);
        assert_eq!(config.menu_for(&on_linux) == Menu::App(0), fits, "{pattern} {executable}");
        fits
    };
    for pattern in ["=Code", " = code ", "=code.exe"] {
        assert!(fits(pattern, "Code", "C:/Programs/Code.exe"), "{pattern}");
    }
    assert!(fits("=code", "", "/usr/share/code/code"));
    assert!(fits("=code", "code", ""));
    assert!(fits("=org.kde.kate", "org.kde.Kate", "/usr/bin/kate"));
    // Everything that only has the name somewhere.
    assert!(!fits("=code", "Adobe Media Encoder", "C:/Adobe/Adobe Media Encoder.exe"));
    assert!(!fits("=code", "code-oss", "/usr/share/code/code-oss"));
    assert!(!fits("=steam", "Teams", "C:/Teams/Teams.exe"));
    assert!(!fits("=steam", "Game", "C:/Steam/steamapps/common/Game/Game.exe"));
    assert!(!fits("=encoder", "Adobe Media Encoder", "C:/Adobe/Adobe Media Encoder.exe"));
    // On Windows, the application id is behind the name of the program.
    let writer = "TheDocumentFoundation.LibreOffice.Writer";
    let class = format!("soffice.bin {writer}");
    assert!(fits(&format!("={writer}"), &class, "C:/LibreOffice/program/soffice.bin"));
    assert!(fits(&format!("={class}"), &class, "C:/LibreOffice/program/soffice.bin"));
    assert!(!fits("=Writer", &class, "C:/LibreOffice/program/soffice.bin"));
    // Without the sign it is as before.
    assert!(fits("code", "Adobe Media Encoder", "") && fits("steam", "Game", "C:/Steam/Game.exe"));
}

#[test]
fn a_title_does_not_match_a_class_pattern() {
    let config = parse(APPS);
    let terminal =
        Window { class: "konsole".into(), title: "man firefox".into(), ..Default::default() };
    assert_eq!(titles(&config, &terminal), ["Scroll", "Volume", "Brightness"]);
}

#[test]
fn layout_comes_from_the_touchpad_unless_configured() {
    let known = parse("").layout_for(0x2808, 0x0357, false).unwrap();
    let proart = Layout {
        icon_width: 250.0,
        icon_height: 250.0,
        center_x: 586.0,
        center_y: 573.0,
        diameter: 919.0,
        button_diameter: 364.0,
    };
    assert_eq!(known, proart);
    for (vendor, product) in
        [(0x2808, 0x0220), (0x2808, 0x0234), (0x093a, 0x3013), (0x093a, 0x3014)]
    {
        assert_eq!(parse("").layout_for(vendor, product, false), Some(proart));
    }
    assert!(parse("").layout_for(0x1234, 0x5678, false).is_none());
    let custom = parse(PROART).layout_for(0x2808, 0x0357, false).unwrap();
    assert_eq!(custom.center_x, 100.0);
    assert!(parse(PROART).layout_for(0x1234, 0x5678, false).is_some());
}

#[test]
fn a_known_layout_can_take_precedence() {
    let known = parse("").layout_for(0x2808, 0x0357, true);
    assert!(known.is_some());
    assert_eq!(parse(PROART).layout_for(0x2808, 0x0357, true), known);
    let custom = parse(PROART).layout_for(0x1234, 0x5678, true).unwrap();
    assert_eq!(custom.center_x, 100.0);
}

#[test]
fn impossible_settings_are_rejected() {
    for setting in [
        "threshold = 0",
        "threshold = nan",
        "threshold = inf",
        "idle_timeout = -1",
        "idle_timeout = nan",
        "hide_after = -1",
        "idle_timeout = 1e300",
        "menu_slices = 0",
        "menu_slices = 1000",
    ] {
        rejection(&format!("[settings]\n{setting}"));
    }
}

#[test]
fn impossible_layouts_are_rejected() {
    rejection(&PROART.replace("button_diameter = 30", "button_diameter = 90"));
    rejection(&PROART.replace("\ndiameter = 90", "\ndiameter = -90"));
    rejection(&PROART.replace("center_x = 100", "center_x = nan"));
    rejection(&PROART.replace("icon_width = 1\n", ""));
}

#[test]
fn impossible_functions_are_rejected() {
    let function =
        |title: &str, body: &str| format!("[[default.function]]\ntitle = \"{title}\"\n{body}\n");
    assert!(rejection(&function("Lonely", "")).contains("Lonely"));
    rejection(&function("", "press = { scroll = 1 }"));
    rejection(&function("T", "press = { scroll = 1 }\nthreshold = 0"));
    let press = function("Same", "press = { scroll = 1 }");
    assert!(rejection(&format!("{press}{press}")).contains("Same"));
    rejection("[default]\nfunction = []");
}

#[test]
fn rotation_and_press_together_only_work_outside_a_menu() {
    let both = "[[default.function]]\ntitle = \"Both\"\nclockwise = { scroll = 1 }\npress = { scroll = 1 }\n";
    parse(both);
    let other = "[[default.function]]\ntitle = \"Other\"\npress = { scroll = 1 }\n";
    assert!(rejection(&format!("{both}{other}")).contains("Both"));
}

#[test]
fn impossible_apps_are_rejected() {
    let function = "[[app.function]]\ntitle = \"T\"\npress = { scroll = 1 }\n";
    rejection(&format!("[[app]]\n{function}"));
    rejection(&format!("[[app]]\nmatch = [\"\"]\n{function}"));
    rejection(&format!("[[app]]\nmatch = [\" = \"]\n{function}"));
    rejection("[[app]]\nmatch = [\"code\"]\n");
}

#[test]
fn every_part_of_a_function_is_kept() {
    let config = parse(
        r#"
        [[default.function]]
        title = "All"
        icon = "/icon.svg"
        threshold = 12.5
        clockwise = { scroll = 1 }
        counterclockwise = { scroll = -1 }
        press = { command = "true" }
        value = "echo 5"
        unit = "%"
        modifier = "ctrl"
        show = false
        "#,
    );
    let expected = Function {
        title: "All".into(),
        icon: Some("/icon.svg".into()),
        threshold: Some(12.5),
        clockwise: Some(Action::Scroll(1)),
        counterclockwise: Some(Action::Scroll(-1)),
        press: Some(Action::Command("true".into())),
        value: Some("echo 5".into()),
        unit: Some("%".into()),
        modifier: Some(Modifier::Ctrl),
        wheel: None,
        show: Some(false),
        functions: None,
    };
    assert_eq!(config.default.functions, [expected]);
}

#[test]
fn default_rotation_matches_the_python_driver() {
    let scroll = &parse("").default.functions[0];
    assert_eq!(scroll.clockwise, Some(Action::Scroll(1)));
    assert_eq!(scroll.counterclockwise, Some(Action::Scroll(-1)));
}

#[test]
fn every_layout_value_is_checked() {
    for line in PROART.lines().skip(1) {
        let name = line.split(" = ").next().unwrap();
        let text = PROART.replace(&format!("\n{line}"), &format!("\n{name} = 0"));
        assert!(rejection(&text).contains(name), "{text}");
    }
}

#[test]
fn extreme_values_are_rejected() {
    for threshold in ["0.5", "361", "1e300", "1e-300"] {
        rejection(&format!("[settings]\nthreshold = {threshold}"));
        let function = format!("title = \"T\"\npress = {{ scroll = 1 }}\nthreshold = {threshold}");
        let message =
            rejection(&format!("[[app]]\nmatch = [\"kate\"]\n[[app.function]]\n{function}"));
        assert!(message.contains("kate") && message.contains("`T`"), "{message}");
    }
    for steps in ["101", "-101", "2147483647"] {
        rejection(&format!("[[default.function]]\ntitle = \"T\"\npress = {{ scroll = {steps} }}"));
    }
    let many: String = (0..37)
        .map(|i| format!("[[default.function]]\ntitle = \"{i}\"\npress = {{ scroll = 1 }}\n"))
        .collect();
    rejection(&many);
}

#[test]
fn only_keys_and_mouse_buttons_can_be_sent() {
    assert_eq!(action(r#"{ keys = ["BTN_MIDDLE"] }"#), Action::Keys(vec![Key::BTN_MIDDLE]));
    for key in ["BTN_TOOL_FINGER", "BTN_TOUCH", "BTN_SOUTH", "KEY_RESERVED"] {
        let text = format!("[[default.function]]\ntitle = \"T\"\npress = {{ keys = [\"{key}\"] }}");
        assert!(rejection(&text).contains(key));
    }
}

#[test]
fn patterns_are_trimmed_and_executables_ignore_case() {
    let config = parse(
        "[[app]]\nmatch = [\" code \"]\n[[app.function]]\ntitle = \"T\"\npress = { scroll = 1 }",
    );
    let window = Window { executable: "/opt/Code/CODE".into(), ..Default::default() };
    assert_eq!(titles(&config, &window), ["T"]);
}

#[test]
fn a_tiny_idle_timeout_is_not_never() {
    assert!(parse("[settings]\nidle_timeout = 1e-10").settings.idle_timeout.is_some());
}

#[test]
fn the_dial_on_the_screen_can_be_switched_off() {
    assert!(parse("[display]\nmargin = 8").display.show, "it is on by default");
    let display = parse("[display]\nshow = false").display;
    assert_eq!(display, Display { show: false, ..Default::default() });
    assert!(rejection("[display]\nshow = \"no\"").contains("show"));
}

#[test]
fn the_dial_on_the_screen_has_a_style() {
    let style = |name: &str| parse(&format!("[display]\nstyle = \"{name}\"")).display.style;
    let names = ["classic", "dusk", "kde", "windows", "light", "minimal"];
    assert_eq!(names.map(style), Style::ALL);
    assert_eq!(names, Style::ALL.map(Style::name));
    let usual = if cfg!(target_os = "windows") { Style::Windows } else { Style::Classic };
    assert_eq!(parse("[display]\nmargin = 8").display.style, usual);
    let unknown = parse("[display]\nstyle = \"asus\"");
    assert_eq!(unknown.display.style, usual);
    assert!(unknown.ignored[0].contains("line 2") && unknown.ignored[0].contains("asus"));
}

#[test]
fn the_colours_of_the_desktop_have_two_names() {
    let desktop = if cfg!(target_os = "windows") { Style::Windows } else { Style::Kde };
    assert_eq!(Style::DESKTOP, desktop);
    assert_eq!([Style::Kde, Style::Windows].map(Style::look), [desktop; 2]);
    // The others are only themselves, and all looks can be chosen once.
    for style in Style::ALL {
        assert_eq!(style.look() == style, Style::LOOKS.contains(&style), "{style:?}");
    }
    let mut looks: Vec<_> = Style::ALL.map(Style::look).to_vec();
    looks.dedup();
    assert_eq!(looks, Style::LOOKS);
}

#[test]
fn the_dial_on_the_screen_has_a_size() {
    let size = |name: &str| parse(&format!("[display]\nsize = \"{name}\"")).display.size;
    assert_eq!(Size::ALL.map(Size::name).map(size), [Size::Normal, Size::Compact]);
    assert_eq!(parse("[display]\nstyle = \"dusk\"").display.size, Size::Normal);
    let unknown = parse("[display]\nsize = \"tiny\"");
    assert_eq!(unknown.display.size, Size::Normal);
    assert!(unknown.ignored[0].contains("line 2") && unknown.ignored[0].contains("tiny"));
}

#[test]
fn the_display_can_be_placed() {
    assert_eq!(
        parse("").display,
        Display {
            show: true,
            style: Display::default().style,
            size: Size::Normal,
            position: Position::Center,
            margin: 40
        }
    );
    let corner = parse("[display]\nposition = \"bottom-right\"\nmargin = 8").display;
    assert_eq!(
        corner,
        Display { position: Position::BottomRight, margin: 8, ..Default::default() }
    );
    for (name, position) in [
        ("top", Position::Top),
        ("bottom", Position::Bottom),
        ("left", Position::Left),
        ("right", Position::Right),
        ("top-left", Position::TopLeft),
        ("top-right", Position::TopRight),
        ("bottom-left", Position::BottomLeft),
    ] {
        assert_eq!(parse(&format!("[display]\nposition = \"{name}\"")).display.position, position);
    }
    let unknown = parse("[display]\nposition = \"middle\"");
    assert_eq!(unknown.display.position, Position::Center);
    assert!(unknown.ignored[0].contains("line 2") && unknown.ignored[0].contains("middle"));
    for bad in ["position = 1", "margin = -1", "margin = 1001", "size = 3"] {
        let error = Config::parse(&format!("[display]\n{bad}")).unwrap_err().to_string();
        assert!(error.contains(bad.split(' ').next().unwrap()), "{error}");
    }
}

#[test]
fn the_built_in_volume_and_brightness_show_percent() {
    let config = parse("");
    for title in ["Volume", "Brightness"] {
        let function = config.default.functions.iter().find(|function| function.title == title);
        let function = function.unwrap();
        assert!(function.value.is_some(), "{title}");
        assert_eq!(function.unit.as_deref(), Some("%"), "{title}");
    }
}

/// Runs the command with a shell function in place of `pactl`, which prints what the real one does.
#[cfg(target_os = "linux")]
#[test]
fn the_volume_is_read_from_the_default_output() {
    let config = parse("");
    let functions = &config.default.functions;
    let volume = functions.iter().find(|function| function.title == "Volume").unwrap();
    let command = volume.value.as_deref().unwrap();
    let run = |pactl: &str| {
        let script = format!(
            "pactl() {{ [ \"$*\" = 'get-sink-volume @DEFAULT_SINK@' ] && {pactl}; }}\n{command}"
        );
        let output = std::process::Command::new("sh").args(["-c", &script]).output().unwrap();
        String::from_utf8(output.stdout).unwrap().trim().to_owned()
    };
    let stereo = |left: &str, right: &str| {
        run(&format!(
            "printf 'Volume: front-left: 29491 /  {left}%% / -20.81 dB,   front-right: 29491 /  {right}%% / -20.81 dB\\n        balance 0.00\\n\\n'"
        ))
    };
    assert_eq!(stereo("45", "45"), "45");
    assert_eq!(stereo("0", "0"), "0");
    assert_eq!(stereo("120", "90"), "120", "only the first channel");
    assert_eq!(
        run("printf 'Volume: mono: 65536 / 100%% / 0.00 dB\\n        balance 0.00\\n'"),
        "100"
    );
    assert_eq!(run("printf 'Volume: (invalid)\\n        balance 0.00\\n'"), "");
    assert_eq!(run("false"), "", "no sound server");
}

/// Runs the command on a made-up backlight instead of the real one.
#[cfg(target_os = "linux")]
#[test]
fn the_brightness_is_read_from_the_backlight() {
    let config = parse("");
    let functions = &config.default.functions;
    let brightness = functions.iter().find(|function| function.title == "Brightness").unwrap();
    let command = brightness.value.as_deref().unwrap();
    assert!(command.contains("/sys/class/backlight/"));
    let root = tempfile::tempdir().unwrap();
    let command = command.replace("/sys/class/backlight", root.path().to_str().unwrap());
    // Like the display feed, which ignores what a failed command has printed.
    let run = || {
        let output = std::process::Command::new("sh").args(["-c", &command]).output().unwrap();
        let text = String::from_utf8(output.stdout).unwrap().trim().to_owned();
        output.status.success().then_some(text).filter(|text| !text.is_empty())
    };
    assert_eq!(run(), None, "no backlight");

    let file = |device: &str, name: &str, text: &str| {
        std::fs::create_dir_all(root.path().join(device)).unwrap();
        std::fs::write(root.path().join(device).join(name), text).unwrap();
    };
    file("amdgpu_bl1", "brightness", "300000\n");
    assert_eq!(run(), None, "the maximum is missing");
    for maximum in ["", "0\n"] {
        file("amdgpu_bl1", "max_brightness", maximum);
        assert_eq!(run(), None, "maximum {maximum:?}");
    }
    file("amdgpu_bl1", "max_brightness", "400000\n");
    file("nvidia_0", "brightness", "1\n");
    file("nvidia_0", "max_brightness", "100\n");
    let start = std::time::Instant::now();
    for (value, percent) in [(300_000, "75"), (0, "0"), (400_000, "100"), (139_999, "35")] {
        file("amdgpu_bl1", "brightness", &format!("{value}\n"));
        assert_eq!(run().as_deref(), Some(percent), "only the first backlight");
    }
    let shortest = std::time::Duration::from_millis(4 * 80);
    assert!(start.elapsed() >= shortest, "the screen has no time to follow");
}

// Groups

const GROUP: &str = r#"
[[default.function]]
title = "Scroll"
clockwise = { scroll = 1 }

[[default.function]]
title = "Programs"
icon = "/icon.svg"

[[default.function.function]]
title = "Konsole"
press = { command = "konsole" }

[[default.function.function]]
title = "Scroll"
clockwise = { scroll = 1 }
"#;

#[test]
fn a_function_with_functions_is_a_group() {
    let config = parse(GROUP);
    let [scroll, programs] = &config.default.functions[..] else { panic!() };
    assert!(!scroll.is_group() && programs.is_group());
    assert_eq!(programs.icon.as_deref(), Some("/icon.svg"));
    let titles: Vec<_> = programs.functions.iter().flatten().map(|f| f.title.as_str()).collect();
    assert_eq!(titles, ["Konsole", "Scroll"], "a title may be used again in a group");
}

#[test]
fn a_group_works_for_an_application() {
    let config = parse(&GROUP.replace("[[default.", "[[app.").replacen(
        "[[app.function]]",
        "[[app]]\nmatch = [\"kate\"]\n[[app.function]]",
        1,
    ));
    assert!(config.apps[0].profile.functions[1].is_group());
}

#[test]
fn groups_that_cannot_work_are_rejected() {
    let message = |from: &str, to: &str| {
        assert!(GROUP.contains(from), "{from}");
        Config::parse(&GROUP.replace(from, to)).unwrap_err().to_string()
    };
    for extra in [
        "clockwise = { scroll = 1 }",
        "counterclockwise = { scroll = 1 }",
        "press = { scroll = 1 }",
        "threshold = 30",
        "value = \"echo 1\"",
        "unit = \"%\"",
        "modifier = \"shift\"",
    ] {
        let error = message("icon = \"/icon.svg\"", extra);
        assert!(error.contains("Programs") && error.contains("group"), "{extra}: {error}");
    }
    let error = message("press = { command = \"konsole\" }", "");
    assert!(error.contains("Konsole") && error.contains("Programs"), "{error}");
    let error = message(
        "press = { command = \"konsole\" }",
        "function = [{ title = \"Deep\", press = { scroll = 1 } }]\npress = { scroll = 1 }",
    );
    assert!(error.contains("Konsole") && error.contains("another group"), "{error}");
    let error = message("title = \"Konsole\"", "title = \"Scroll\"");
    assert!(error.contains("Scroll") && error.contains("Programs"), "twice: {error}");
    // As in any menu, a press opens it.
    let error = message(
        "press = { command = \"konsole\" }",
        "press = { command = \"konsole\" }\nclockwise = { scroll = 1 }",
    );
    assert!(error.contains("Konsole"), "{error}");
    let empty = "[[default.function]]\ntitle = \"Empty\"\nfunction = []\n";
    let error = Config::parse(empty).unwrap_err().to_string();
    assert!(error.contains("Empty"), "{error}");
}

// Functions for a held key

/// A menu with a group. The words are the keys of its functions that can be turned; an empty one
/// stands for no key.
fn with_keys(owner: &str, [scroll, zoom, tabs]: [&str; 3]) -> String {
    let turning = |list: &str, title: &str, word: &str| {
        let key = if word.is_empty() { "".into() } else { format!("modifier = \"{word}\"\n") };
        format!("[[{owner}.{list}]]\ntitle = \"{title}\"\nclockwise = {{ scroll = 1 }}\n{key}")
    };
    let group = format!("[[{owner}.function]]\ntitle = \"More\"\n");
    let (scroll, zoom) = (turning("function", "Scroll", scroll), turning("function", "Zoom", zoom));
    [scroll, zoom, group, turning("function.function", "Tabs", tabs)].concat()
}

const KATE: &str = "[[app]]\nmatch = [\"kate\"]\n";

fn quick(profile: &Profile) -> Vec<(&str, Modifier)> {
    let entry = |function: &'_ Function| function.modifier.expect("it is there for its key");
    profile.quick.iter().map(|function| (function.title.as_str(), entry(function))).collect()
}

#[test]
fn a_function_can_have_a_key() {
    let config = parse(&with_keys("default", ["shift", "ctrl", "alt"]));
    let [scroll, zoom, more] = &config.default.functions[..] else { panic!() };
    assert_eq!((scroll.modifier, zoom.modifier), (Some(Modifier::Shift), Some(Modifier::Ctrl)));
    assert_eq!(more.functions.as_ref().unwrap()[0].modifier, Some(Modifier::Alt));
    let expected = [("Scroll", Modifier::Shift), ("Zoom", Modifier::Ctrl), ("Tabs", Modifier::Alt)];
    assert_eq!(quick(&config.default), expected);
    assert_eq!(config.default.quick[0], *scroll, "with everything that it has");
    for modifier in Modifier::ALL {
        let config = parse(&with_keys("default", ["", modifier.name(), ""]));
        assert_eq!(quick(&config.default), [("Zoom", modifier)]);
    }
}

/// odial only asks for keys if this is true.
#[test]
fn a_key_in_any_menu_is_used() {
    let app = |keys| format!("{KATE}{}", with_keys("app", keys));
    let (with, without) = (app(["", "ctrl", ""]), app(["", "", ""]));
    let default = with_keys("default", ["", "", "alt"]);
    for (file, expected) in [
        (without.clone(), false),
        (with.clone(), true),
        (format!("{without}{with}"), true),
        (format!("{with}{without}"), true),
        (format!("{default}{without}"), true),
    ] {
        assert_eq!(parse(&file).uses_keys(), expected, "{file}");
    }
}

#[test]
fn no_built_in_function_has_a_key() {
    for file in ["", FOR_LINUX, FOR_WINDOWS] {
        assert_eq!(quick(&parse(file).default), []);
    }
}

#[test]
fn the_shipped_files_have_a_line_for_shift_and_the_volume() {
    for file in [FOR_LINUX, FOR_WINDOWS] {
        let changed = file.replace("\n# modifier", "\nmodifier");
        assert_eq!(quick(&parse(&changed).default), [("Volume", Modifier::Shift)]);
    }
}

#[test]
fn an_app_also_has_the_keys_of_all_others() {
    let config = |keys| {
        let app = with_keys("app", keys);
        parse(&format!("{}{KATE}{app}", with_keys("default", ["shift", "ctrl", ""])))
    };
    let from_others = [("Scroll", Modifier::Shift), ("Zoom", Modifier::Ctrl)];
    let without = config(["", "", ""]);
    assert_eq!(quick(&without.apps[0].profile), from_others);
    // Its own come first, also those of a group.
    let with = config(["alt", "", "shift"]);
    let expected = [("Scroll", Modifier::Alt), ("Tabs", Modifier::Shift), ("Zoom", Modifier::Ctrl)];
    assert_eq!(quick(&with.apps[0].profile), expected);
    assert_eq!(quick(&with.default), from_others);
    assert_eq!(with.apps[0].profile.functions.len(), 3, "the menu stays as it is");
}

#[test]
fn keys_that_cannot_work_are_rejected() {
    // Twice in one menu, also in its group
    for (keys, titles) in
        [(["ctrl", "ctrl", ""], ["Scroll", "Zoom"]), (["", "ctrl", "ctrl"], ["Zoom", "Tabs"])]
    {
        for (start, owner) in [("", "default"), (KATE, "app")] {
            let error = rejection(&format!("{start}{}", with_keys(owner, keys)));
            for part in ["ctrl", titles[0], titles[1]] {
                assert!(error.contains(&format!("`{part}`")), "{part}: {error}");
            }
        }
    }
    // Without a rotation, in a menu and alone
    let run = "[[default.function]]\ntitle = \"Run\"\npress = { scroll = 1 }\nmodifier = \"alt\"\n";
    for menu in ["".into(), with_keys("default", ["", "", ""])] {
        let error = rejection(&format!("{menu}{run}"));
        assert!(error.contains("Run") && error.contains("modifier"), "{error}");
    }
    let number = with_keys("default", ["alt", "", ""]).replace("\"alt\"", "1");
    assert!(rejection(&number).contains("modifier"));
}

// Where the user works

#[test]
fn the_settings_window_keeps_the_window_before() {
    let window = |class: &str| Window { class: class.into(), ..Default::default() };
    let start = Active::default();
    let active = |window, is_settings| Active { window, is_settings, are_settings_hidden: false };
    let expected = active(Window::default(), true);
    assert_eq!(start.after(None), expected, "nothing was active before");

    let firefox = expected.after(Some(window("firefox")));
    assert_eq!(firefox, active(window("firefox"), false));
    let settings = firefox.after(None);
    assert_eq!(settings, active(window("firefox"), true));
    assert_eq!(settings.after(None), settings);
    assert_eq!(settings.after(Some(window("gimp"))).window, window("gimp"));

    let hidden = Active { are_settings_hidden: true, ..firefox };
    assert!(hidden.after(Some(window("gimp"))).are_settings_hidden, "nobody has shown them");
}

#[test]
fn the_examples_in_the_readme_are_valid() {
    let examples: Vec<_> = include_str!("../README.md").split("```toml").skip(1).collect();
    assert!(!examples.is_empty());
    for example in examples {
        parse(example.split_once("```").expect("it ends").0);
    }
}

#[test]
fn an_app_can_have_the_dial_of_windows() {
    let app = |name: &str, line: &str| {
        let function = "[[app.function]]\ntitle = \"T\"\nclockwise = { scroll = 1 }\n";
        format!("[[app]]\nmatch = [\"{name}\"]\n{line}{function}")
    };
    let text = [
        app("paint", "windows_dial = true\n"),
        app("game", ""),
        app("kate", "windows_dial = false\n"),
    ];
    let config = parse(&text.concat());
    let are_left = config.apps.iter().map(|app| app.profile.windows_dial);
    assert_eq!(are_left.collect::<Vec<_>>(), [true, false, false]);
    assert!(!config.default.windows_dial && config.ignored.is_empty());
    assert!(config.apps[0].profile.show, "that is another setting");
    assert!(rejection(&app("paint", "windows_dial = \"yes\"\n")).contains("windows_dial"));
    // For all others, there is none.
    let config = parse(
        "[default]\nwindows_dial = true\n[[default.function]]\ntitle = \"T\"\npress = { command = \"x\" }\n",
    );
    assert!(!config.default.windows_dial && config.ignored[0].contains("windows_dial"));
}

/// The settings do not show them. On Linux, such an app is then like one without an entry.
#[test]
fn an_app_with_the_dial_of_windows_needs_no_functions() {
    let default = "[[default.function]]\ntitle = \"T\"\nclockwise = { scroll = 1 }\n\
                   modifier = \"shift\"\n";
    let app = |line: &str| format!("[[app]]\nmatch = [\"paint\"]\n{line}{default}");
    for line in ["windows_dial = true\n", "windows_dial = true\nfunction = []\n"] {
        let config = parse(&app(line));
        let paint = config.apps[0].profile.clone();
        assert!(paint.windows_dial && config.ignored.is_empty());
        assert_eq!(paint.quick.len(), 1);
        assert_eq!(Profile { windows_dial: false, ..paint }, config.default);
    }
    assert!(!parse(&app("windows_dial = true\nshow = false\n")).apps[0].profile.show);
    for line in ["", "windows_dial = false\n"] {
        assert!(rejection(&app(line)).contains("functions"), "{line}");
    }
}

#[test]
fn the_picture_can_be_off_for_one_app() {
    let function = "[[app.function]]\ntitle = \"Weapon\"\nclockwise = { scroll = -1 }\n";
    let config = |show: &str| parse(&format!("[[app]]\nmatch = [\"game\"]\n{show}{function}"));
    for (show, expected) in [("", true), ("show = true\n", true), ("show = false\n", false)] {
        assert_eq!(config(show).apps[0].profile.show, expected, "{show}");
        assert!(config(show).default.show);
    }
    // `show` in `[display]` is for all of them.
    let config = parse(
        "[default]\nshow = false\n[[default.function]]\ntitle = \"T\"\npress = { command = \"x\" }\n",
    );
    assert!(config.default.show && config.ignored[0].contains("show"));
}

const T: &str = "[[app.function]]\ntitle = \"T\"\nclockwise = { scroll = 1 }\n";

#[test]
fn a_pattern_does_not_end_within_a_number() {
    let fits = |pattern: &str, class: &str, executable: &str| {
        let config = parse(&format!("[[app]]\nmatch = [\"{pattern}\"]\n{T}"));
        let (class, executable) = (class.into(), executable.into());
        config.menu_for(&Window { class, executable, ..Window::default() }) == Menu::App(0)
    };
    assert!(fits("steam_app_123", "Steam_App_123", ""));
    assert!(!fits("steam_app_123", "steam_app_1234", ""));
    assert!(fits("blender-5", "blender-5.1", ""));
    assert!(!fits("blender-5", "blender-51", ""));
    assert!(fits("steam_app_", "steam_app_1234", ""), "all of them, if there is no number");
    assert!(fits("game1", "game12-game1", ""), "it is there further on");
    assert!(fits("11", "x111", ""), "also if it begins within another one");
    assert!(fits("python3", "", "/usr/bin/python3.13"));
    assert!(!fits("python3", "", "/usr/bin/python311"));
    assert!(fits("игра 1", "", "/игры/игра 1"));

    let config = parse(&format!("[[app]]\ntitle = [\"level 1\"]\n{T}"));
    let title = Window { title: "Level 12".into(), ..Window::default() };
    assert_eq!(config.menu_for(&title), Menu::App(0), "titles are texts");
}

#[test]
fn an_app_can_have_a_name_for_people() {
    let config =
        parse(&format!("[[app]]\nname = \"Blue Estate\"\nmatch = [\"steam_app_123\"]\n{T}"));
    let game = Window { class: "steam_app_123".into(), ..Window::default() };
    assert_eq!(config.menu_for(&game), Menu::App(0));
    let video = Window { class: "firefox".into(), title: "Blue Estate".into(), ..game };
    assert_eq!(config.menu_for(&video), Menu::Others);
    let error = rejection(&format!("[[app]]\nname = \" \"\nmatch = [\"a\"]\n{T}"));
    assert!(error.contains("name"), "{error}");
    let error = rejection(&format!("[[app]]\nname = \"Blue Estate\"\n{T}"));
    assert!(error.contains("match"), "{error}");
}

// Radial menu

fn wheel(text: &str) -> Wheel {
    let config =
        Config::parse(&format!("[[default.function]]\ntitle = \"Weapons\"\nwheel = {text}\n"));
    config.unwrap_or_else(|error| panic!("{text}: {error}")).default.functions[0].wheel.unwrap()
}

fn wheel_problem(function: &str) -> String {
    let text = format!("[[default.function]]\ntitle = \"Weapons\"\n{function}\n");
    Config::parse(&text).unwrap_err().to_string()
}

#[test]
fn a_wheel_only_needs_its_button() {
    let tab = Wheel { hold: Key::KEY_TAB, aim: Aim::Cursor, reach: 150.0, back: false };
    assert_eq!(wheel("{ hold = \"KEY_TAB\" }"), tab);
    let bumper = Wheel { hold: Key::BTN_TL, aim: Aim::RightStick, ..tab };
    assert_eq!(wheel("{ hold = \"BTN_TL\" }"), bumper);
}

#[test]
fn a_wheel_says_how_it_points() {
    let middle = "{ hold = \"BTN_MIDDLE\", aim = \"mouse\", reach = 300 }";
    let expected = Wheel { hold: Key::BTN_MIDDLE, aim: Aim::Mouse, reach: 300.0, back: false };
    assert_eq!(wheel(middle), expected);
    for back in [true, false] {
        let back_or_not = middle.replace(" }", &format!(", back = {back} }}"));
        assert_eq!(wheel(&back_or_not), Wheel { back, ..expected });
    }
    for (name, aim) in [
        ("cursor", Aim::Cursor),
        ("mouse", Aim::Mouse),
        ("right-stick", Aim::RightStick),
        ("left-stick", Aim::LeftStick),
    ] {
        assert_eq!(wheel(&format!("{{ hold = \"BTN_TL\", aim = \"{name}\" }}")).aim, aim);
        assert_eq!(wheel(&format!("{{ hold = \"KEY_Q\", aim = \"{name}\" }}")).aim, aim);
    }
}

#[test]
fn every_button_of_a_controller_opens_a_wheel() {
    for name in [
        "BTN_SOUTH",
        "BTN_EAST",
        "BTN_NORTH",
        "BTN_WEST",
        "BTN_TL",
        "BTN_TR",
        "BTN_TL2",
        "BTN_TR2",
        "BTN_SELECT",
        "BTN_START",
        "BTN_MODE",
        "BTN_THUMBL",
        "BTN_THUMBR",
        "BTN_DPAD_UP",
        "BTN_DPAD_DOWN",
        "BTN_DPAD_LEFT",
        "BTN_DPAD_RIGHT",
    ] {
        assert_eq!(wheel(&format!("{{ hold = \"{name}\" }}")).aim, Aim::RightStick, "{name}");
        let action = format!("press = {{ keys = [\"{name}\"] }}");
        assert!(wheel_problem(&action).contains("is not a key or mouse button"), "{name}");
    }
}

#[test]
fn what_does_not_fit_a_wheel_is_refused() {
    for (function, problem) in [
        ("wheel = {}", "hold"),
        ("wheel = { hold = \"KEY_OOPS\" }", "KEY_OOPS"),
        ("wheel = { hold = \"BTN_TOUCH\" }", "BTN_TOUCH"),
        ("wheel = { hold = \"KEY_TAB\", reach = 9 }", "between 10 and 2000"),
        ("wheel = { hold = \"KEY_TAB\", reach = 2001 }", "between 10 and 2000"),
        ("wheel = { hold = \"BTN_TL\", reach = 100 }", "stick"),
        ("wheel = { hold = \"BTN_TL\", back = true }", "`back`"),
        ("wheel = { hold = \"KEY_TAB\", back = true }", "`back`"),
        ("wheel = { hold = \"KEY_TAB\" }\nclockwise = { scroll = 1 }", "`Weapons`"),
        ("wheel = { hold = \"KEY_TAB\" }\npress = { scroll = 1 }", "`Weapons`"),
        ("wheel = { hold = \"KEY_TAB\" }\nthreshold = 30", "`Weapons`"),
        ("wheel = { hold = \"KEY_TAB\" }\nvalue = \"echo 1\"", "`Weapons`"),
        ("wheel = { hold = \"KEY_TAB\" }\nunit = \"%\"", "`Weapons`"),
        ("wheel = { hold = \"KEY_TAB\" }\nmodifier = \"shift\"", "`Weapons`"),
        (
            "wheel = { hold = \"KEY_TAB\" }\n[[default.function.function]]\ntitle = \"A\"\npress = { scroll = 1 }",
            "group `Weapons`",
        ),
    ] {
        let message = wheel_problem(function);
        assert!(message.contains(problem), "{function}: {message}");
    }
}

#[test]
fn a_wheel_can_do_without_the_picture_and_a_group_cannot() {
    let weapons = "[[default.function]]\ntitle = \"Weapons\"\nshow = false\n";
    let config = Config::parse(&format!("{weapons}wheel = {{ hold = \"KEY_TAB\" }}\n")).unwrap();
    assert!(!config.default.functions[0].is_shown() && config.default.show);
    let group = format!(
        "{weapons}[[default.function.function]]\ntitle = \"A\"\npress = {{ scroll = 1 }}\n"
    );
    let problem = Config::parse(&group).unwrap_err().to_string();
    assert!(problem.contains("can only have a title, an icon and functions"), "{problem}");
}

#[test]
fn a_wheel_can_be_alone_or_in_a_menu() {
    let alone = "[[default.function]]\ntitle = \"Weapons\"\nwheel = { hold = \"KEY_TAB\" }\n";
    assert!(!Config::parse(alone).unwrap().default.is_menu());
    let other = "[[default.function]]\ntitle = \"A\"\nclockwise = { scroll = 1 }\n";
    assert!(Config::parse(&format!("{alone}{other}")).unwrap().default.is_menu());
}

#[test]
fn a_configuration_knows_what_its_wheels_need() {
    let config = |wheel: &str| {
        Config::parse(&format!("[[app]]\nmatch = [\"game\"]\n[[app.function]]\ntitle = \"G\"\n[[app.function.function]]\ntitle = \"W\"\nwheel = {wheel}\n")).unwrap()
    };
    let needs = |wheel: &str| {
        let config = config(wheel);
        (config.needs(Need::Cursor), config.needs(Need::Mouse), config.needs(Need::Gamepad))
    };
    assert_eq!(needs("{ hold = \"KEY_TAB\" }"), (true, false, false));
    assert_eq!(needs("{ hold = \"KEY_TAB\", aim = \"mouse\" }"), (false, true, false));
    assert_eq!(needs("{ hold = \"KEY_TAB\", aim = \"left-stick\" }"), (false, false, true));
    assert_eq!(needs("{ hold = \"BTN_TL\", aim = \"cursor\" }"), (true, false, true));
    let none = Config::parse("").unwrap();
    assert!(![Need::Cursor, Need::Mouse, Need::Gamepad].into_iter().any(|need| none.needs(need)));
    // The keyboard of odial has the key, and not the button of the controller.
    assert!(keys_used(&config("{ hold = \"KEY_F13\" }")).contains(&Key::KEY_F13));
    assert!(!keys_used(&config("{ hold = \"BTN_TL\" }")).contains(&Key::BTN_TL));
}
