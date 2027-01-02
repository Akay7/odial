use odial::config::{
    Aim, Config, DEFAULT_CONFIG, Display, Menu as ConfigMenu, Modifier, Size, Style, Window,
};
use odial_settings::document::{Action, App, Document, Function, Menu, Wheel};
use odial_settings::{layouts, presets};

const FILE: &str = r#"# My dial
[settings]
idle_timeout = 60 # a minute

[[default.function]]
title = "Scroll"
clockwise = { scroll = 1 }
counterclockwise = { scroll = -1 }

# The editor
[[app]]
match = ["kate", "code"]

# Back and forth
[[app.function]]
title = "Undo"
threshold = 60 # slow
clockwise = { keys = ["KEY_LEFTCTRL", "KEY_Y"] }
counterclockwise = { keys = ["KEY_LEFTCTRL", "KEY_Z"] }
value = "echo 1"

[[app.function]]
title = "Terminal"
press = { command = "konsole" }

[[app]]
match = ["krita"]
title = ["painting"]

[[app.function]]
title = "Zoom"
clockwise = { scroll = 1 }

[display]
position = "top" # out of the way
"#;

fn keys(names: &[&str]) -> Option<Action> {
    Some(Action::Keys(names.iter().map(|name| name.to_string()).collect()))
}

fn titles(document: &Document, menu: Menu) -> Vec<String> {
    document.functions(menu).into_iter().map(|function| function.title).collect()
}

fn function(title: &str) -> Function {
    Function { title: title.into(), press: Some(Action::Scroll(1)), ..Default::default() }
}

fn window(class: &str) -> Window {
    Window { class: class.into(), ..Default::default() }
}

/// What odial makes of the saved text for a window.
fn saved(document: &Document, class: &str) -> Vec<String> {
    let config = Config::parse(&document.text().unwrap()).unwrap();
    let functions = &config.profile_for(&window(class)).functions;
    functions.iter().map(|function| function.title.clone()).collect()
}

#[test]
fn applications_and_functions_are_read() {
    let document = Document::parse(FILE).unwrap();
    let app = |patterns: &[&str], titles: &[&str]| App {
        patterns: patterns.iter().map(|text| text.to_string()).collect(),
        titles: titles.iter().map(|text| text.to_string()).collect(),
        ..App::default()
    };
    assert_eq!(document.apps(), [app(&["kate", "code"], &[]), app(&["krita"], &["painting"])]);
    let undo = Function {
        title: "Undo".into(),
        threshold: Some(60.0),
        clockwise: keys(&["KEY_LEFTCTRL", "KEY_Y"]),
        counterclockwise: keys(&["KEY_LEFTCTRL", "KEY_Z"]),
        value: Some("echo 1".into()),
        ..Default::default()
    };
    let terminal = Function {
        title: "Terminal".into(),
        press: Some(Action::Command("konsole".into())),
        ..Default::default()
    };
    assert_eq!(document.functions(Menu::App(0)), [undo, terminal]);
    assert_eq!(titles(&document, Menu::Normal), ["Scroll"]);
}

#[test]
fn other_ways_to_write_toml_are_read_and_changed() {
    let text = r#"
app = [{ match = ["krita"], function = [{ title = "A", press.scroll = 1 }, { title = "B", press = { scroll = 2 } }] }]
[default]
function = [{ title = "C", press = { scroll = 3 } }]
"#;
    let mut document = Document::parse(text).unwrap();
    assert_eq!(titles(&document, Menu::App(0)), ["A", "B"]);
    document.move_function(Menu::App(0), 1, 0);
    document.add_function(Menu::App(0), &function("D"));
    document.remove_function(Menu::Normal, 0);
    document.add_function(Menu::Normal, &function("E"));
    assert_eq!(saved(&document, "krita"), ["B", "A", "D"]);
    assert_eq!(saved(&document, "other"), ["E"]);

    let text = "[[app]]\nmatch = [\"krita\"]\n[[app.function]]\ntitle = \"A\"\n\
                [app.function.press]\nscroll = 1\n[[app.function]]\ntitle = \"B\"\n\
                [app.function.press]\nscroll = 2\n";
    let mut document = Document::parse(text).unwrap();
    document.move_function(Menu::App(0), 0, 1);
    let config = Config::parse(&document.text().unwrap()).unwrap();
    let functions = &config.profile_for(&window("krita")).functions;
    assert_eq!(functions[0].title, "B");
    assert_eq!(functions[0].press, Some(odial::config::Action::Scroll(2)));
}

#[test]
fn nothing_changed_means_the_same_text() {
    for text in ["", FILE, DEFAULT_CONFIG, "# only a comment\n"] {
        let mut document = Document::parse(text).unwrap();
        assert_eq!(document.text().unwrap(), text);
        for menu in [Menu::Normal].into_iter().chain((0..document.apps().len()).map(Menu::App)) {
            for (index, function) in document.functions(menu).iter().enumerate() {
                document.set_function(menu, index, function);
            }
        }
        assert_eq!(document.text().unwrap(), text, "setting what is there already");
    }
}

#[test]
fn a_change_touches_only_its_own_line() {
    let mut document = Document::parse(FILE).unwrap();
    let mut undo = document.functions(Menu::App(0)).remove(0);
    undo.title = "Back".into();
    document.set_function(Menu::App(0), 0, &undo);
    assert_eq!(document.text().unwrap(), FILE.replace("title = \"Undo\"", "title = \"Back\""));

    undo.value = None;
    undo.clockwise = Some(Action::Command("echo \"hi\" # \\".into()));
    document.set_function(Menu::App(0), 0, &undo);
    let text = document.text().unwrap();
    assert!(text.contains("threshold = 60 # slow") && text.contains("# Back and forth"));
    assert!(!text.contains("echo 1"));
    let again = Document::parse(&text).unwrap();
    assert_eq!(again.functions(Menu::App(0))[0], undo);
}

#[test]
fn the_first_menu_makes_a_file_without_freezing_the_normal_one() {
    let mut document = Document::parse("").unwrap();
    assert_eq!(document.apps(), []);
    assert_eq!(titles(&document, Menu::Normal), ["Scroll", "Volume", "Brightness"]);
    let app = document.add_app(&["firefox".into()]);
    document.add_function(Menu::App(app), &function("Zoom"));
    assert_eq!(saved(&document, "Firefox"), ["Zoom"]);
    assert_eq!(saved(&document, "kate"), ["Scroll", "Volume", "Brightness"]);
    assert!(!document.text().unwrap().contains("default"));
}

#[test]
fn changing_the_normal_menu_starts_from_the_built_in_one() {
    let mut document = Document::parse(
        "[[app]]\nmatch = [\"a\"]\n[[app.function]]\ntitle = \"A\"\npress = { scroll = 1 }\n",
    )
    .unwrap();
    document.remove_function(Menu::Normal, 0);
    document.add_function(Menu::Normal, &function("Zoom"));
    assert_eq!(saved(&document, "other"), ["Volume", "Brightness", "Zoom"]);
    assert_eq!(saved(&document, "a"), ["A"]);
    let brightness = &document.functions(Menu::Normal)[1];
    let built_in = &Config::parse("").unwrap().default.functions[2];
    assert!(brightness.value.is_some());
    assert_eq!((&brightness.value, &brightness.icon), (&built_in.value, &built_in.icon));
    assert_eq!(brightness.threshold, built_in.threshold);
}

#[test]
fn functions_are_added_moved_and_removed_in_place() {
    let mut document = Document::parse(FILE).unwrap();
    document.add_function(Menu::App(0), &function("New"));
    assert_eq!(saved(&document, "kate"), ["Undo", "Terminal", "New"]);
    document.move_function(Menu::App(0), 2, 0);
    assert_eq!(saved(&document, "kate"), ["New", "Undo", "Terminal"]);
    document.move_function(Menu::App(0), 0, 1);
    assert_eq!(saved(&document, "kate"), ["Undo", "New", "Terminal"]);
    document.remove_function(Menu::App(0), 0);
    assert_eq!(saved(&document, "kate"), ["New", "Terminal"]);
    assert_eq!(saved(&document, "other"), ["Scroll"]);
    assert_eq!(titles(&document, Menu::App(1)), ["Zoom"]);
    let text = document.text().unwrap();
    for comment in ["# My dial", "# a minute", "# The editor", "# out of the way"] {
        assert!(text.contains(comment), "{comment} is lost in\n{text}");
    }
}

#[test]
fn applications_are_added_at_the_end_and_removed_with_their_functions() {
    let mut document = Document::parse(FILE).unwrap();
    let app = document.add_app(&["org.kde.Gwenview".into()]);
    assert_eq!(app, 2);
    document.add_function(Menu::App(app), &function("Next"));
    assert_eq!(saved(&document, "org.kde.gwenview"), ["Next"]);
    document.remove_app(0);
    assert_eq!(document.apps().len(), 2);
    assert_eq!(saved(&document, "kate"), ["Scroll"]);
    assert_eq!(saved(&document, "org.kde.gwenview"), ["Next"]);
    assert!(!document.text().unwrap().contains("Back and forth"));
    document.remove_app(0);
    document.remove_app(0);
    assert_eq!(document.apps(), []);
    assert_eq!(saved(&document, "org.kde.gwenview"), ["Scroll"]);
}

#[test]
fn what_odial_refuses_is_neither_read_nor_saved() {
    for text in ["[settings]\nthreshold = 0", "nonsense", "[[app]]\nmatch = [\"a\"]"] {
        assert!(Document::parse(text).is_err(), "{text}");
    }
    let mut document = Document::parse(FILE).unwrap();
    let app = document.add_app(&["empty".into()]);
    assert!(document.text().unwrap_err().contains("functions"));
    document.add_function(Menu::App(app), &function("One"));
    document.add_function(Menu::App(app), &function("One"));
    assert!(document.text().unwrap_err().contains("One"), "the same title twice");
}

#[test]
fn reading_a_file_is_not_a_change() {
    let last_line_open = "[settings]\nthreshold = 45";
    let windows = FILE.replace('\n', "\r\n");
    let marked = format!("\u{feff}{FILE}");
    for text in [last_line_open, &windows, &marked] {
        let document = Document::parse(text).unwrap();
        assert!(!document.is_changed(), "{text:?}");
        assert_eq!(document.text().unwrap(), text);
    }
    for text in [&windows, &marked] {
        let mut document = Document::parse(text).unwrap();
        document.remove_function(Menu::App(0), 1);
        assert!(document.is_changed());
        let saved = document.text().unwrap();
        assert_eq!(saved.contains("\r\n"), text.contains("\r\n"));
        assert_eq!(saved.matches('\n').count(), saved.lines().count());
        assert_eq!(saved.starts_with('\u{feff}'), text.starts_with('\u{feff}'));
        document.mark_saved(&saved);
        assert!(!document.is_changed());
        assert_eq!(document.text().unwrap(), saved);
    }
}

#[test]
fn the_entry_that_odial_would_use_is_found() {
    let document = Document::parse(FILE).unwrap();
    for (class, expected) in [
        ("org.kde.KATE", Some(0)),
        ("Code", Some(0)),
        ("code-oss", Some(0)),
        ("krita", Some(1)),
        ("firefox", None),
    ] {
        let app = document.app_for(&["nothing".into(), class.into()]);
        assert_eq!(app, expected, "{class}");
        let config = Config::parse(FILE).unwrap();
        let is_normal = config.profile_for(&window(class)) == &config.default;
        assert_eq!(is_normal, expected.is_none(), "odial agrees on {class}");
    }
}

#[test]
fn a_number_is_only_found_as_a_whole() {
    let mut document = Document::parse("").unwrap();
    document.add_app(&["game1".into()]);
    assert_eq!(document.app_for(&["game12".into()]), None);
    assert_eq!(document.app_for(&["game1".into()]), Some(0));
}

#[test]
fn an_application_can_have_a_name() {
    let mut document = Document::parse(FILE).unwrap();
    let app = document.add_named_app("Blue \"Estate\"", "steam_app_123");
    document.add_function(Menu::App(app), &function("Weapon"));
    let text = document.text().unwrap();
    let entry = "\n[[app]]\nname = 'Blue \"Estate\"'\nmatch = [\"steam_app_123\"]\n";
    assert!(text.contains(entry), "{text}");
    assert_eq!(saved(&document, "steam_app_123"), ["Weapon"]);
    let read = Document::parse(&text).unwrap().apps();
    assert_eq!(read[app].name.as_deref(), Some("Blue \"Estate\""));
    assert_eq!(read[0].name, None);
}

#[test]
fn the_entry_for_a_window_is_the_one_that_odial_uses() {
    let document = Document::parse(FILE).unwrap();
    let config = Config::parse(FILE).unwrap();
    for (class, executable, title, expected) in [
        ("org.kde.KATE", "", "", Some(0)),
        ("", "/usr/share/Code/x", "", Some(0)),
        ("gwenview", "", "My Painting", Some(1)),
        ("firefox", "/usr/bin/firefox", "kate", None),
        ("", "", "", None),
    ] {
        let (class, executable, title) = (class.into(), executable.into(), title.into());
        let window = Window { class, executable, title };
        assert_eq!(document.app_for_window(&window), expected, "{window:?}");
        let odial = config.menu_for(&window);
        assert_eq!(odial, expected.map_or(ConfigMenu::Others, ConfigMenu::App), "{window:?}");
    }
}

// Groups

const GROUPS: &str = r#"
[[app]]
match = ["kate"]

[[app.function]]
title = "Undo"
clockwise = { scroll = 1 }

# To start
[[app.function]]
title = "Programs" # of mine
icon = "/icon.svg"

# The terminal
[[app.function.function]]
title = "Konsole"
press = { command = "konsole" }

[[app.function.function]]
title = "Level"
threshold = 60 # slow
clockwise = { scroll = 1 }

[[app.function]]
title = "Zoom"
clockwise = { scroll = 1 }
"#;

const PROGRAMS: Menu = Menu::Group { app: Some(0), index: 1 };

/// The titles in the group at that place, as odial reads the saved text.
fn saved_group(document: &Document, class: &str, index: usize) -> Vec<String> {
    let config = Config::parse(&document.text().unwrap()).unwrap();
    let group = &config.profile_for(&window(class)).functions[index];
    group.functions.iter().flatten().map(|function| function.title.clone()).collect()
}

#[test]
fn groups_are_read() {
    let mut document = Document::parse(GROUPS).unwrap();
    let functions = document.functions(Menu::App(0));
    assert_eq!(functions.len(), 3);
    assert!(functions[0].functions.is_none());
    assert_eq!(functions[1].functions.as_ref().unwrap(), &document.functions(PROGRAMS));
    assert_eq!(titles(&document, PROGRAMS), ["Konsole", "Level"]);
    for (index, function) in document.functions(PROGRAMS).iter().enumerate() {
        document.set_function(PROGRAMS, index, function);
    }
    assert_eq!(document.text().unwrap(), GROUPS, "setting what is there already");

    assert!(document.is_menu(PROGRAMS) && document.is_menu(Menu::App(0)));
    for (app, index) in [(Some(0), 0), (Some(0), 3), (Some(1), 1), (None, 0), (None, 7)] {
        assert!(!document.is_menu(Menu::Group { app, index }), "{app:?} {index}");
    }
    assert!(!document.is_menu(Menu::App(1)));
}

#[test]
fn a_group_moves_and_goes_with_its_functions() {
    let mut document = Document::parse(GROUPS).unwrap();
    document.move_function(Menu::App(0), 1, 2);
    assert_eq!(saved(&document, "kate"), ["Undo", "Zoom", "Programs"]);
    assert_eq!(saved_group(&document, "kate", 2), ["Konsole", "Level"]);
    let mut group = document.functions(Menu::App(0)).remove(2);
    group.title = "Start".into();
    document.set_function(Menu::App(0), 2, &group);
    assert_eq!(saved_group(&document, "kate", 2), ["Konsole", "Level"]);
    let text = document.text().unwrap();
    for part in ["# To start", "\"Start\" # of mine", "# The terminal", "threshold = 60 # slow"] {
        assert!(text.contains(part), "{part} is lost in\n{text}");
    }
    document.remove_function(Menu::App(0), 2);
    assert_eq!(saved(&document, "kate"), ["Undo", "Zoom"]);
    assert!(!document.text().unwrap().contains("konsole"));
}

#[test]
fn the_functions_of_a_group_are_changed_in_place() {
    let mut document = Document::parse(GROUPS).unwrap();
    let mut level = document.functions(PROGRAMS).remove(1);
    level.title = "Height".into();
    document.set_function(PROGRAMS, 1, &level);
    assert_eq!(document.text().unwrap(), GROUPS.replace("\"Level\"", "\"Height\""));
    document.add_function(PROGRAMS, &function("New"));
    document.move_function(PROGRAMS, 2, 0);
    assert_eq!(saved_group(&document, "kate", 1), ["New", "Konsole", "Height"]);
    document.remove_function(PROGRAMS, 1);
    assert_eq!(saved_group(&document, "kate", 1), ["New", "Height"]);
    assert_eq!(saved(&document, "kate"), ["Undo", "Programs", "Zoom"]);
}

#[test]
fn a_new_group_is_filled() {
    let mut document = Document::parse("").unwrap();
    let group = |functions| Function {
        title: "Programs".into(),
        functions: Some(functions),
        ..Default::default()
    };
    document.add_function(Menu::Normal, &group(vec![]));
    let menu = Menu::Group { app: None, index: 3 };
    assert!(document.is_menu(menu) && document.functions(menu).is_empty());
    assert!(document.text().is_err(), "odial refuses an empty group");
    document.add_function(menu, &function("One"));
    document.add_function(menu, &function("Two"));
    assert_eq!(saved(&document, "any"), ["Scroll", "Volume", "Brightness", "Programs"]);
    assert_eq!(saved_group(&document, "any", 3), ["One", "Two"]);

    let filled = group(vec![function("Three")]);
    let app = document.add_app(&["kate".into()]);
    document.add_function(Menu::App(app), &filled);
    assert_eq!(document.functions(Menu::App(app)), [filled]);
    assert_eq!(saved_group(&document, "kate", 0), ["Three"]);
}

#[test]
fn other_ways_to_write_groups_are_read_and_changed() {
    for text in [
        "[default]\nfunction = [{ title = \"A\", press = { scroll = 1 } }, \
         { title = \"G\", function = [{ title = \"B\", press = { scroll = 2 } }] }]\n",
        "[[default.function]]\ntitle = \"A\"\npress = { scroll = 1 }\n[[default.function]]\n\
         title = \"G\"\nfunction = [{ title = \"B\", press = { scroll = 2 } }]\n",
    ] {
        let menu = Menu::Group { app: None, index: 1 };
        let mut document = Document::parse(text).unwrap();
        assert_eq!(titles(&document, menu), ["B"]);
        document.add_function(menu, &function("C"));
        document.move_function(menu, 1, 0);
        document.move_function(Menu::Normal, 1, 0);
        assert_eq!(saved(&document, "any"), ["G", "A"], "{text}");
        assert_eq!(saved_group(&document, "any", 0), ["C", "B"], "{text}");
    }
}

#[test]
fn the_dial_on_the_screen_is_read_or_has_the_defaults() {
    let empty = Document::parse("").unwrap();
    assert!(empty.is_dial_shown());
    assert_eq!(empty.hide_after(), 5.0);
    for file in [
        "[display]\nshow = false\n[settings]\nhide_after = 2.5\n",
        "display = { show = false }\nsettings = { hide_after = 2.5 }\n",
        "display.show = false\nsettings.hide_after = 2.5\n",
    ] {
        let document = Document::parse(file).unwrap();
        assert!(!document.is_dial_shown(), "{file}");
        assert_eq!(document.hide_after(), 2.5, "{file}");
    }
}

#[test]
fn settings_of_the_dial_change_only_their_own_line() {
    let file = FILE.replace("position = ", "show = true # look\nposition = ");
    let file = file.replace("idle_timeout", "hide_after = 3 # soon\nidle_timeout");
    let mut document = Document::parse(&file).unwrap();
    document.set_hide_after(10);
    document.show_dial(false);
    let expected = file.replace("hide_after = 3 #", "hide_after = 10 #");
    let expected = expected.replace("show = true #", "show = false #");
    assert_eq!(document.text().unwrap(), expected);
}

#[test]
fn a_section_is_only_added_for_what_was_changed() {
    let mut document = Document::parse("").unwrap();
    document.set_hide_after(0);
    assert_eq!(document.text().unwrap(), "[settings]\nhide_after = 0\n");

    let file = FILE.replace("[settings]\nidle_timeout = 60 # a minute\n\n", "");
    let mut document = Document::parse(&file).unwrap();
    document.set_hide_after(7);
    document.show_dial(false);
    let expected = file.replace("of the way\n", "of the way\nshow = false\n");
    assert_eq!(document.text().unwrap(), format!("{expected}\n[settings]\nhide_after = 7\n"));

    for file in
        ["display = { margin = 8 }\n", "display.margin = 8\n", "[display]\r\nmargin = 8\r\n"]
    {
        let mut document = Document::parse(file).unwrap();
        document.show_dial(false);
        let text = document.text().unwrap();
        let display = Config::parse(&text).unwrap().display;
        assert!(!display.show && display.margin == 8, "{text}");
        assert!(text.matches('[').count() <= 1, "{text}");
    }
}

#[test]
fn a_setting_that_is_the_same_is_not_a_change() {
    for file in ["", FILE, "[settings]\nhide_after = 5.0 # short\n", "[display]\n"] {
        let mut document = Document::parse(file).unwrap();
        document.show_dial(document.is_dial_shown());
        document.set_style(document.style());
        document.set_size(document.size());
        document.set_hide_after(document.hide_after() as u32);
        assert!(!document.is_changed(), "{file}");
        assert_eq!(document.text().unwrap(), file);
    }
}

#[test]
fn a_new_section_comes_after_the_last_comment() {
    for file in ["# only a comment\n", "# no line end", "[settings]\nswipe = false\n\n# [[app]]\n"]
    {
        let mut document = Document::parse(file).unwrap();
        document.set_style(Style::Dusk);
        let expected = format!("{}\n\n[display]\nstyle = \"dusk\"\n", file.trim_end());
        assert_eq!(document.text().unwrap(), expected);
    }
}

#[test]
fn the_style_of_the_dial_is_read_and_changed() {
    assert_eq!(Document::parse("").unwrap().style(), Display::default().style);
    let file = "[display]\nmargin = 8 # small\nstyle = \"light\" # bright\n";
    let mut document = Document::parse(file).unwrap();
    assert_eq!(document.style(), Style::Light);
    for style in Style::ALL {
        document.set_style(style);
        assert_eq!(document.style(), style);
        assert_eq!(document.text().unwrap(), file.replace("light", style.name()));
    }

    let mut document = Document::parse("").unwrap();
    document.set_style(Style::Dusk);
    assert_eq!(document.text().unwrap(), "[display]\nstyle = \"dusk\"\n");
}

#[test]
fn comments_above_a_setting_stay() {
    for file in [
        "[settings]\n# My eyes are slow\nhide_after = 3 # soon\n\n[display]\n\n  # Off at work\n  show = false\n  # Bright\n  \"style\" = \"light\"\n",
        "settings = {\n  # My eyes are slow\n  hide_after = 3,\n}\ndisplay = { show = false, \"style\" = \"light\" }\n",
    ] {
        let mut document = Document::parse(file).unwrap();
        document.set_hide_after(9);
        document.show_dial(true);
        document.set_style(Style::Dusk);
        let text = document.text().unwrap();
        let expected = file.replace("= 3", "= 9").replace("false", "true");
        assert_eq!(text, expected.replace("light", "dusk"));
    }
}

#[test]
fn a_new_section_leaves_the_order_of_the_others() {
    let function = "title = \"One\"\npress = { keys = [\"KEY_A\"] }\n";
    let file = format!(
        "[[app]]\nmatch = [\"a\"]\n[[app.function]]\n{function}\n[[default.function]]\n{function}\n\
         [[app]]\nmatch = [\"b\"]\n[[app.function]]\n{function}"
    );
    let mut document = Document::parse(&file).unwrap();
    document.show_dial(false);
    document.set_hide_after(7);
    let expected = format!("{file}\n[display]\nshow = false\n\n[settings]\nhide_after = 7\n");
    assert_eq!(document.text().unwrap(), expected);
}

#[test]
fn sections_written_as_lists_are_refused() {
    for file in ["display = []\n", "display = [true]\n", "settings = []\n"] {
        assert!(Config::parse(file).is_ok(), "{file}");
        assert!(Document::parse(file).is_err(), "{file}");
    }
}

#[test]
fn one_change_is_saved_without_the_others() {
    for file in ["", FILE, "[settings]\r\nidle_timeout = 60\r\n"] {
        let mut document = Document::parse(file).unwrap();
        document.add_function(Menu::Normal, &function("New"));
        let other = document.text().unwrap();
        for seconds in [7, 5, 0] {
            let change = |document: &mut Document| document.set_hide_after(seconds);
            let mut saved = document.without_changes();
            change(&mut saved);
            let text = saved.text().unwrap();
            assert!(!text.contains("New"));
            document.mark_change_saved(saved, &text, change);
            assert_eq!(document.hide_after(), f64::from(seconds));
            assert!(document.is_changed());
            assert_eq!(document.without_changes().text().unwrap(), text);
        }
        let mut expected = Document::parse(&other).unwrap();
        expected.set_hide_after(0);
        let config = |document: &Document| Config::parse(&document.text().unwrap()).unwrap();
        assert_eq!(config(&document), config(&expected));
        document.remove_function(Menu::Normal, document.functions(Menu::Normal).len() - 1);
        assert_eq!(document.hide_after(), 0.0);
    }
}

#[test]
fn new_and_changed_functions_are_not_saved() {
    let function = |title: &str| Function { title: title.into(), ..presets::all()[0].clone() };
    let group = |title: &str| presets::group(title);
    let text = |document: &Document| document.text().unwrap();
    let mut document = Document::parse("").unwrap();
    let menu = Menu::Normal;
    for _ in document.functions(menu) {
        document.remove_function(menu, 0);
    }
    document.add_function(menu, &function("Volume"));
    document.add_function(menu, &group("Media"));
    document.add_function(menu.group(1), &function("Pause"));
    document.mark_saved(&text(&document));
    let media = menu.group(1);
    assert_eq!(document.unsaved_functions(menu), [false, false]);
    assert_eq!(document.unsaved_functions(media), [false]);

    document.add_function(media, &function("Volume"));
    assert_eq!(document.unsaved_functions(menu), [false, true]);
    assert_eq!(document.unsaved_functions(media), [false, true], "it is new in this group");
    document.add_function(media, &function("Volume"));
    document.mark_saved(&text(&Document::parse("").unwrap()));
    document.add_function(media, &function("Pause"));
    assert_eq!(document.unsaved_functions(media), [false, false, false, true], "there was one");

    let renamed = Function { title: "Music".into(), ..document.functions(menu)[1].clone() };
    document.set_function(menu, 1, &renamed);
    assert_eq!(document.unsaved_functions(menu), [false, true]);
    assert_eq!(document.unsaved_functions(media), [false, false, false, true], "another name");

    document.add_function(menu, &group("New"));
    document.add_function(menu.group(2), &function("Volume"));
    assert_eq!(document.unsaved_functions(menu.group(2)), [true]);

    // Now at the place of a group that still exists.
    let mut document = Document::parse("").unwrap();
    document.add_function(menu, &group("Media"));
    let place = document.functions(menu).len() - 1;
    document.add_function(menu.group(place), &function("Pause"));
    document.mark_saved(&text(&document));
    document.add_function(menu, &group("New"));
    document.add_function(menu.group(place + 1), &function("Pause"));
    document.move_function(menu, place + 1, place);
    assert_eq!(document.unsaved_functions(menu.group(place)), [true]);
    assert_eq!(document.unsaved_functions(menu.group(place + 1)), [false]);
}

#[test]
fn two_entries_for_the_same_app_are_told_apart() {
    let entry = |title: &str| {
        format!(
            "[[app]]\nmatch = [\"kate\"]\n[[app.function]]\ntitle = \"{title}\"\npress = {{ command = \"x\" }}\n"
        )
    };
    let mut document = Document::parse(&(entry("One") + &entry("Two"))).unwrap();
    for index in 0..2 {
        assert!(!document.is_menu_unsaved(Menu::App(index)));
        assert_eq!(document.unsaved_functions(Menu::App(index)), [false]);
    }
    document.remove_app(1);
    assert!(!document.is_menu_unsaved(Menu::App(0)));
    assert_eq!(document.removed_apps().len(), 1);
}

#[test]
fn entries_with_the_same_windows_are_told_apart_by_their_names() {
    // The second kind is of a later version, and has nothing that this one could compare.
    for what in ["match = [\"kate\"]", "desktop = 2"] {
        let entry = |name: &str| {
            format!(
                "[[app]]\nname = \"{name}\"\n{what}\n[[app.function]]\ntitle = \"{name}\"\npress = {{ command = \"x\" }}\n"
            )
        };
        let names = |document: &Document| -> Vec<_> {
            document.removed_apps().iter().filter_map(|app| app.name.clone()).collect()
        };
        let file = entry("One") + &entry("Two");
        let mut document = Document::parse(&file).unwrap();
        document.remove_app(0);
        assert!(!document.is_menu_unsaved(Menu::App(0)), "{what}");
        assert_eq!(names(&document), ["One"]);

        let mut document = Document::parse(&file).unwrap();
        document.rename_app(0, "Two", "kate");
        assert!(document.removed_apps().is_empty());
        document.rename_app(0, "Three", "kate");
        assert!(document.is_menu_unsaved(Menu::App(0)) && !document.is_menu_unsaved(Menu::App(1)));
        assert_eq!(document.unsaved_functions(Menu::App(0)), [false], "those of One");
        assert!(document.removed_apps().is_empty());
    }
}

#[test]
fn apps_for_other_titles_are_not_the_same() {
    let entry = |title: &str| {
        format!(
            "[[app]]\nmatch = [\"kate\"]\ntitle = [\"{title}\"]\n[[app.function]]\ntitle = \"T\"\npress = {{ command = \"x\" }}\n"
        )
    };
    let mut document = Document::parse(&(entry("One") + &entry("Two"))).unwrap();
    document.remove_app(0);
    document.rename_app(0, "Editor", "kate");
    assert_eq!(document.removed_apps()[0].titles, ["One"]);
}

#[test]
fn the_picture_is_switched_off_for_one_app() {
    let mut document = Document::parse(FILE).unwrap();
    let app = Menu::App(0);
    assert!(document.is_shown_for(0));
    document.show_for(0, true);
    assert!(!document.is_changed(), "it is so already");

    document.show_for(0, false);
    assert!(!document.is_shown_for(0) && document.is_menu_unsaved(app));
    assert!(!document.unsaved_functions(app).contains(&true));
    let text = document.text().unwrap();
    let added = "match = [\"kate\", \"code\"]\nshow = false\n";
    assert_eq!(text, FILE.replace("match = [\"kate\", \"code\"]\n", added));
    assert!(!Config::parse(&text).unwrap().apps[0].profile.show);

    document.show_for(0, true);
    assert_eq!(document.text().unwrap(), FILE);
    assert!(!document.is_changed() && !document.is_menu_unsaved(app));

    let explicit = FILE.replace("[\"kate\", \"code\"]\n", "[\"kate\"]\nshow = true # yes\n");
    let mut document = Document::parse(&explicit).unwrap();
    document.show_for(0, false);
    assert_eq!(document.text().unwrap(), explicit.replace("show = true", "show = false"));
}

#[test]
fn an_app_gets_the_dial_of_windows() {
    let mut document = Document::parse(FILE).unwrap();
    let app = Menu::App(0);
    document.use_windows_dial(0, false);
    assert!(!document.uses_windows_dial(0) && !document.is_changed(), "it is so already");

    document.use_windows_dial(0, true);
    assert!(document.uses_windows_dial(0) && document.is_menu_unsaved(app));
    assert!(!document.unsaved_functions(app).contains(&true));
    let text = document.text().unwrap();
    let added = "match = [\"kate\", \"code\"]\nwindows_dial = true\n";
    assert_eq!(text, FILE.replace("match = [\"kate\", \"code\"]\n", added));
    assert!(Config::parse(&text).unwrap().apps[0].profile.windows_dial);

    document.use_windows_dial(0, false);
    assert_eq!(document.text().unwrap(), FILE);
    assert!(!document.is_changed() && !document.is_menu_unsaved(app));

    let explicit =
        FILE.replace("[\"kate\", \"code\"]\n", "[\"kate\"]\nwindows_dial = false # no\n");
    let mut document = Document::parse(&explicit).unwrap();
    document.use_windows_dial(0, true);
    let changed = explicit.replace("windows_dial = false", "windows_dial = true");
    assert_eq!(document.text().unwrap(), changed);
    document.mark_saved(&changed);
    assert!(!document.is_menu_unsaved(app));
    document.use_windows_dial(0, false);
    assert!(document.is_menu_unsaved(app));
    assert_eq!(document.text().unwrap(), explicit);
}

#[test]
fn the_picture_is_switched_off_in_a_list_in_one_piece() {
    let file = "# top\napp = [\n  # about kate\n  { match = [\"kate\"], function = [{ title = \"One\", press = { command = \"x\" } }] }, # after\n]\n";
    let mut document = Document::parse(file).unwrap();
    document.show_for(0, false);
    let text = document.text().unwrap();
    assert!(!Config::parse(&text).unwrap().apps[0].profile.show);
    for comment in ["# top", "# about kate", "# after"] {
        assert_eq!(text.matches(comment).count(), 1, "{text}");
    }
    document.show_for(0, true);
    assert_eq!(document.text().unwrap(), file);
    assert!(!document.is_changed());
}

/// With settings of a later version of odial, and nothing else that this one refuses.
const LATER: &str = include_str!("../../tests/configs/later.toml");

#[test]
fn settings_of_a_later_version_stay_in_the_file() {
    let mut document = Document::parse(LATER).unwrap();
    assert_eq!(document.ignored(), Config::parse(LATER).unwrap().ignored);
    assert!(!document.is_changed());
    let undo = Function { title: "Back".into(), ..document.functions(Menu::Normal).remove(0) };
    document.set_function(Menu::Normal, 0, &undo);
    assert_eq!(document.text().unwrap(), LATER.replacen("\"Undo\"", "\"Back\"", 1));

    let mut document = Document::parse(LATER).unwrap();
    document.set_size(Size::Compact);
    assert_eq!(document.text().unwrap(), LATER.replace("\"huge\"", "\"compact\""));
    // It looks like the default, so choosing that changes nothing.
    let usual = Display::default().style;
    assert_eq!(document.style(), usual);
    document.set_style(usual);
    assert!(document.text().unwrap().contains("style = \"neon\""));

    // Also if the lists are written in another way.
    let mut document = Document::parse(
        "default = { new = 1, function = [{ title = \"T\", press = { scroll = 1, new = 2 }, new = 3 }] }\n",
    )
    .unwrap();
    document.add_function(Menu::Normal, &function("Second"));
    let text = document.text().unwrap();
    assert_eq!(text.matches("new = ").count(), 3, "{text}");
}

#[test]
fn what_is_skipped_is_that_of_the_file() {
    let mut document = Document::parse("[display]\nstyle = \"neon\"\nsize = \"huge\"\n").unwrap();
    assert_eq!(document.ignored().len(), 2);
    document.set_size(Size::Compact);
    assert_eq!(document.ignored().len(), 2, "it is not saved yet");
    let text = document.text().unwrap();
    document.mark_saved(&text);
    assert!(matches!(document.ignored(), [note] if note.contains("neon")));
}

#[test]
fn a_function_of_a_later_version_can_get_another_action() {
    let file = "[[default.function]]\ntitle = \"T\"\npress = { gamepad = \"A\" }\n";
    let mut document = Document::parse(file).unwrap();
    let turning = Function {
        clockwise: Some(Action::Scroll(1)),
        ..document.functions(Menu::Normal).remove(0)
    };
    document.set_function(Menu::Normal, 0, &turning);
    // Later versions would refuse a function of a menu that has both.
    assert!(!document.text().unwrap().contains("press"));

    let file = "[[default.function]]\ntitle = \"T\"\nclockwise = { gamepad = \"A\" }\n";
    let mut document = Document::parse(file).unwrap();
    document.set_function(Menu::Normal, 0, &function("T"));
    assert!(!document.text().unwrap().contains("clockwise"));

    // The other direction stays.
    let file = "[[default.function]]\ntitle = \"T\"\nclockwise = { gamepad = \"A\" }\ncounterclockwise = { scroll = 1 }\n";
    let mut document = Document::parse(file).unwrap();
    let mut other = document.functions(Menu::Normal).remove(0);
    other.counterclockwise = Some(Action::Scroll(-1));
    document.set_function(Menu::Normal, 0, &other);
    assert_eq!(document.text().unwrap(), file.replace("scroll = 1", "scroll = -1"));
}

#[test]
fn an_edited_action_keeps_what_is_not_known_of_it() {
    let file =
        "[[default.function]]\ntitle = \"T\"\npress = { command = \"a\", terminal = true } # b\n";
    let mut document = Document::parse(file).unwrap();
    let mut other = document.functions(Menu::Normal).remove(0);
    other.press = Some(Action::Command("c".into()));
    document.set_function(Menu::Normal, 0, &other);
    assert_eq!(document.text().unwrap(), file.replace("\"a\"", "\"c\""));
    // It may not fit another kind of action.
    other.press = Some(Action::Scroll(1));
    document.set_function(Menu::Normal, 0, &other);
    assert_eq!(
        document.text().unwrap(),
        file.replace("command = \"a\", terminal = true", "scroll = 1")
    );
}

#[test]
fn both_directions_of_a_later_version_go_for_a_press() {
    let file = "[[default.function]]\ntitle = \"T\"\nclockwise = { new = 1 }\ncounterclockwise = { new = 1 }\n";
    let mut document = Document::parse(file).unwrap();
    document.set_function(Menu::Normal, 0, &function("T"));
    assert!(!document.text().unwrap().contains("clockwise"));
}

#[test]
fn a_known_press_beside_a_known_turn_stays() {
    // A single function may have both.
    let file =
        "[[default.function]]\ntitle = \"T\"\nclockwise = { scroll = 1 }\npress = { new = 1 }\n";
    let mut document = Document::parse(file).unwrap();
    let mut other = document.functions(Menu::Normal).remove(0);
    other.clockwise = Some(Action::Scroll(2));
    document.set_function(Menu::Normal, 0, &other);
    assert_eq!(document.text().unwrap(), file.replace("scroll = 1", "scroll = 2"));
}

#[test]
fn a_title_of_a_skipped_function_is_taken() {
    let file = "[[default.function]]\ntitle = \"Zoom\"\npress = { gamepad = 1 }\n\n[[default.function]]\ntitle = \"T\"\npress = { scroll = 1 }\n";
    let mut document = Document::parse(file).unwrap();
    document.add_function(Menu::Normal, &function("Zoom"));
    // The later version would refuse the file.
    let error = document.text().unwrap_err();
    assert!(error.contains("two functions") && error.contains("Zoom"), "{error}");
}

#[test]
fn titles_that_the_file_already_has_twice_do_not_keep_anyone_from_saving() {
    let known = "[[default.function]]\ntitle = \"A\"\npress = { scroll = 1 }\n";
    let untitled = "[[default.function]]\npreset = \"zoom\"\n";
    let same = "[[default.function]]\ntitle = \"A\"\npress = { gamepad = 1 }\n";
    for file in [format!("{known}{untitled}{untitled}"), format!("{known}{same}")] {
        let mut document = Document::parse(&file).unwrap();
        document.set_style(Style::Light);
        document.add_function(Menu::Normal, &function("New"));
        let text = document.text().unwrap();
        assert!(document.draft(Menu::Normal).is_some());
        document.mark_saved(&text);
        document.set_style(Style::Dusk);
        assert!(document.text().is_ok());
        document.add_function(Menu::Normal, &function("New"));
        assert!(document.text().unwrap_err().contains("New"));
    }
    // One more than in the file, which only a later version would notice
    let file = format!("{same}{same}{}", known.replace("\"A\"", "\"B\""));
    let mut document = Document::parse(&file).unwrap();
    document.add_function(Menu::Normal, &function("A"));
    assert!(document.text().unwrap_err().contains("`A`"));
}

// Keys

const KATE: Menu = Menu::App(0);

/// The function at this place, with this key.
fn with_key(document: &Document, menu: Menu, index: usize, key: Option<Modifier>) -> Function {
    Function { modifier: key, ..document.functions(menu).remove(index) }
}

fn set_key(document: &mut Document, menu: Menu, index: usize, key: Option<Modifier>) {
    let function = with_key(document, menu, index, key);
    document.set_function(menu, index, &function);
}

/// The functions that odial uses for held keys, from the saved text and for a window.
fn quick(document: &Document, class: &str) -> Vec<(String, Modifier)> {
    let config = Config::parse(&document.text().unwrap()).unwrap();
    let quick = &config.profile_for(&window(class)).quick;
    quick.iter().map(|function| (function.title.clone(), function.modifier.unwrap())).collect()
}

#[test]
fn a_key_changes_only_its_own_line() {
    let mut document = Document::parse(FILE).unwrap();
    assert_eq!(document.functions(KATE)[0].modifier, None);
    for (key, line) in [
        (Modifier::Shift, "modifier = \"shift\"\n"),
        (Modifier::Ctrl, "modifier = \"ctrl\"\n"),
        (Modifier::Alt, "modifier = \"alt\"\n"),
    ] {
        set_key(&mut document, KATE, 0, Some(key));
        assert_eq!(document.functions(KATE)[0].modifier, Some(key));
        let last = "value = \"echo 1\"\n";
        assert_eq!(document.text().unwrap(), FILE.replace(last, &format!("{last}{line}")));
        assert_eq!(quick(&document, "kate"), [("Undo".into(), key)]);
        assert_eq!(document.unsaved_functions(KATE), [true, false]);
    }
    let text = document.text().unwrap();
    document.mark_saved(&text);
    set_key(&mut document, KATE, 0, None);
    assert_eq!(document.text().unwrap(), FILE);

    // A comment beside it stays, and so does its place.
    let file = FILE.replace("threshold = 60 # slow\n", "modifier = \"shift\" # quick\n");
    let mut document = Document::parse(&file).unwrap();
    assert_eq!(document.functions(KATE)[0].modifier, Some(Modifier::Shift));
    set_key(&mut document, KATE, 0, Some(Modifier::Alt));
    assert_eq!(document.text().unwrap(), file.replace("\"shift\"", "\"alt\""));
}

#[test]
fn a_key_is_written_into_every_kind_of_menu() {
    let mut document = Document::parse("").unwrap();
    set_key(&mut document, Menu::Normal, 1, Some(Modifier::Shift));
    assert_eq!(quick(&document, "any"), [("Volume".into(), Modifier::Shift)]);
    assert_eq!(saved(&document, "any"), ["Scroll", "Volume", "Brightness"]);

    let mut document = Document::parse(GROUPS).unwrap();
    set_key(&mut document, PROGRAMS, 1, Some(Modifier::Ctrl));
    assert_eq!(quick(&document, "kate"), [("Level".into(), Modifier::Ctrl)]);
    set_key(&mut document, PROGRAMS, 1, None);
    assert_eq!(document.text().unwrap(), GROUPS);

    let list = "[default]\nfunction = [{ title = \"C\", clockwise = { scroll = 3 } }]\n";
    let mut document = Document::parse(list).unwrap();
    set_key(&mut document, Menu::Normal, 0, Some(Modifier::Alt));
    assert_eq!(quick(&document, "any"), [("C".into(), Modifier::Alt)]);

    let mut document = Document::parse(FILE).unwrap();
    let new = Function {
        title: "New".into(),
        clockwise: Some(Action::Scroll(1)),
        modifier: Some(Modifier::Shift),
        ..Default::default()
    };
    document.add_function(KATE, &new);
    assert_eq!(document.functions(KATE)[2], new);
    assert_eq!(quick(&document, "kate"), [("New".into(), Modifier::Shift)]);
}

#[test]
fn a_key_of_a_later_version_stays_until_another_is_chosen() {
    let file = FILE.replace("value = \"echo 1\"\n", "modifier = \"hyper\" # new\n");
    let mut document = Document::parse(&file).unwrap();
    assert_eq!(document.ignored().len(), 1);
    assert_eq!(document.functions(KATE)[0].modifier, None);
    // It looks like none, so choosing that changes nothing.
    set_key(&mut document, KATE, 0, None);
    assert!(!document.is_changed());
    let renamed = Function { title: "Back".into(), ..document.functions(KATE).remove(0) };
    document.set_function(KATE, 0, &renamed);
    let expected = file.replace("\"Undo\"", "\"Back\"");
    assert_eq!(document.text().unwrap(), expected);
    set_key(&mut document, KATE, 0, Some(Modifier::Shift));
    assert_eq!(document.text().unwrap(), expected.replace("\"hyper\"", "\"shift\""));
}

#[test]
fn a_function_that_no_longer_turns_loses_its_key() {
    let pressed = |document: &Document, index| Function {
        clockwise: None,
        counterclockwise: None,
        press: Some(Action::Scroll(1)),
        ..with_key(document, KATE, index, Some(Modifier::Shift))
    };
    // Also one that only a later version knows, which would refuse it without the turning.
    for word in ["shift", "hyper"] {
        let file = FILE.replace("value = \"echo 1\"\n", &format!("modifier = \"{word}\"\n"));
        let mut document = Document::parse(&file).unwrap();
        let function = pressed(&document, 0);
        document.set_function(KATE, 0, &function);
        assert_eq!(document.functions(KATE)[0].modifier, None);
        assert!(!document.text().unwrap().contains("modifier"), "{word}");
    }

    // One that never turned does not get any.
    let mut document = Document::parse(FILE).unwrap();
    let function = pressed(&document, 1);
    document.set_function(KATE, 1, &function);
    document.add_function(KATE, &Function { title: "New".into(), ..function });
    assert!(!document.text().unwrap().contains("modifier"));

    // A single function can have both, and then only the press is left.
    let file = "[[default.function]]\ntitle = \"T\"\nclockwise = { scroll = 1 }\n\
                press = { scroll = 2 }\nmodifier = \"alt\"\n";
    let mut document = Document::parse(file).unwrap();
    let function = Function { clockwise: None, ..document.functions(Menu::Normal).remove(0) };
    document.set_function(Menu::Normal, 0, &function);
    let expected = "[[default.function]]\ntitle = \"T\"\npress = { scroll = 2 }\n";
    assert_eq!(document.text().unwrap(), expected);

    // For a later version, this one turns before and after.
    let file = file.replace("scroll = 1", "new = 1");
    let mut document = Document::parse(&file).unwrap();
    let function = Function { title: "U".into(), ..document.functions(Menu::Normal).remove(0) };
    document.set_function(Menu::Normal, 0, &function);
    assert_eq!(document.text().unwrap(), file.replace("\"T\"", "\"U\""));
}

#[test]
fn a_key_in_use_is_found_in_the_menu_and_its_groups() {
    let mut document = Document::parse(GROUPS).unwrap();
    set_key(&mut document, KATE, 0, Some(Modifier::Shift));
    set_key(&mut document, PROGRAMS, 1, Some(Modifier::Ctrl));
    let other = |menu, index, key| document.other_with_key(menu, index, key);
    let undo = Some((None, "Undo".to_owned()));
    let level = Some((Some("Programs".to_owned()), "Level".to_owned()));
    // The first of each is at the same place as the one with the key, but in the other list.
    for (menu, index) in [(KATE, Some(1)), (KATE, None), (PROGRAMS, Some(0)), (PROGRAMS, None)] {
        assert_eq!(other(menu, index, Modifier::Shift), undo, "{menu:?} {index:?}");
        assert_eq!(other(menu, index, Modifier::Ctrl), level, "{menu:?} {index:?}");
        assert_eq!(other(menu, index, Modifier::Alt), None);
    }
    assert_eq!(other(KATE, Some(0), Modifier::Shift), None, "its own key");
    assert_eq!(other(PROGRAMS, Some(1), Modifier::Ctrl), None, "its own key");
    assert_eq!(other(Menu::Normal, None, Modifier::Shift), None, "another menu");

    // odial skips this one, but a later version would refuse the file.
    let file = "[[default.function]]\ntitle = \"New\"\nclockwise = { new = 1 }\n\
                modifier = \"alt\"\n\n[[default.function]]\ntitle = \"T\"\n\
                clockwise = { scroll = 1 }\n";
    let document = Document::parse(file).unwrap();
    let other = document.other_with_key(Menu::Normal, Some(1), Modifier::Alt);
    assert_eq!(other, Some((None, "New".into())));
}

#[test]
fn two_functions_with_the_same_key_are_not_saved() {
    let mut document = Document::parse(GROUPS).unwrap();
    set_key(&mut document, KATE, 0, Some(Modifier::Shift));
    set_key(&mut document, PROGRAMS, 1, Some(Modifier::Shift));
    let error = document.text().unwrap_err();
    assert!(error.contains("Undo") && error.contains("Level"), "{error}");
    assert_eq!(document.draft(KATE), None);
}

#[test]
fn a_menu_has_a_default_if_odial_brings_one() {
    let built_in = Document::parse("").unwrap().functions(Menu::Normal);
    let app = |patterns: &str| {
        let text = format!(
            "[[app]]\n{patterns}\n[[app.function]]\ntitle = \"A\"\n[[app.function.function]]\ntitle = \"B\"\nclockwise = {{ scroll = 1 }}\n"
        );
        Document::parse(&text).unwrap()
    };
    let default = |patterns: &str| app(patterns).default_functions(Menu::App(0));
    assert_eq!(app("match = [\"x\"]").default_functions(Menu::Normal), built_in);
    let firefox = layouts::for_program(&["firefox".into()]);
    assert!(!firefox.is_empty());
    for patterns in
        ["match = [\"firefox\"]", "match = [\"other\", \"=Firefox\"]", "match = [\"=msedge\"]"]
    {
        assert_eq!(default(patterns), firefox, "{patterns}");
    }
    // Not known, only for some windows of a known one, and a group.
    assert_eq!(default("match = [\"kate\"]"), []);
    assert_eq!(default("match = [\"firefox\"]\ntitle = [\"YouTube\"]"), []);
    assert_eq!(app("match = [\"firefox\"]").default_functions(Menu::App(0).group(0)), []);
    assert_eq!(built_in, Document::parse(FILE).unwrap().default_functions(Menu::Normal));
}

#[test]
fn a_function_has_the_default_of_its_menu_or_of_the_list() {
    let text = "[[app]]\nmatch = [\"krita\"]\n[[app.function]]\ntitle = \"A\"\n[[app.function.function]]\ntitle = \"Zoom\"\nclockwise = { scroll = 1 }\n[[app]]\nmatch = [\"kate\"]\n[[app.function]]\ntitle = \"C\"\nclockwise = { scroll = 1 }\n";
    let document = Document::parse(text).unwrap();
    let named = |functions: Vec<Function>, title: &str| {
        functions.into_iter().find(|function| function.title == title)
    };
    let krita = named(layouts::for_program(&["krita".into()]), "Zoom");
    let list = named(presets::all(), "Zoom");
    assert!(krita.is_some() && list.is_some() && krita != list);
    for (menu, title, expected) in [
        (Menu::App(0), "Zoom", &krita),
        (Menu::App(0).group(0), "Zoom", &krita),
        (Menu::App(1), "Zoom", &list),
        (Menu::Normal, "Zoom", &list),
        (Menu::App(0), "Something", &None),
        (Menu::App(0), "", &None),
    ] {
        assert_eq!(document.default_function(menu, title), *expected, "{menu:?} {title}");
    }
}

#[test]
fn a_reset_menu_leaves_the_rest_of_the_file_alone() {
    let text = "# Mine\n[settings]\nhide_after = 4 # short\n\n[default]\nlater = 1\n\n[[default.function]]\ntitle = \"A\"\nclockwise = { scroll = 1 }\n\n# The browser\n[[app]]\nmatch = [\"firefox\"]\nshow = false\nfunction = [{ title = \"B\", clockwise = { scroll = 1 } }]\n\n# The editor\n[[app]]\nmatch = [\"kate\"]\n[[app.function]]\ntitle = \"C\" # third\nclockwise = { scroll = 1 }\n";
    let mut document = Document::parse(text).unwrap();
    document.reset(Menu::App(0));
    let app = document.text().unwrap();
    assert_eq!(document.functions(Menu::App(0)), document.default_functions(Menu::App(0)));
    let (start, end) = (text.find("function = [").unwrap(), text.find("\n# The editor").unwrap());
    assert!(app.starts_with(&text[..start]) && app.ends_with(&text[end..]), "{app}");

    document.reset(Menu::Normal);
    let both = document.text().unwrap();
    assert_eq!(document.functions(Menu::Normal), document.default_functions(Menu::Normal));
    let start = text.find("\n[[default.function]]").unwrap();
    assert!(both.starts_with(&text[..start]), "{both}");
    assert!(both.ends_with(&app[app.find("# The browser").unwrap()..]), "{both}");
    assert!(Config::parse(&both).is_ok());

    // One that has no default, and one that is not there.
    for menu in [Menu::App(1), Menu::App(0).group(0), Menu::App(7)] {
        document.reset(menu);
        assert_eq!(document.text().unwrap(), both, "{menu:?}");
    }
}

#[test]
fn a_note_above_the_first_function_stays_after_a_reset() {
    let function = "[[default.function]]\ntitle = \"A\"\nclockwise = { scroll = 1 }\n";
    let app = "\n[[app]]\nmatch = [\"firefox\"]\n";
    let own = "[[app.function]]\ntitle = \"A\"\nclockwise = { scroll = 1 }\n";
    // The menu, the file, what must stay, and what belongs to the function.
    for (menu, text, note, gone) in [
        // At the top of the file, it can be about all of it.
        (Menu::Normal, format!("# My dial\n{function}"), "# My dial\n", ""),
        (Menu::Normal, format!("# My dial\n\n# Of A\n{function}"), "# My dial\n\n# Of A\n", ""),
        (
            Menu::Normal,
            format!("[settings]\nhide_after = 4\n\n# Menu\n\n# Of A\n{function}"),
            "[settings]\nhide_after = 4\n\n# Menu\n\n",
            "# Of A",
        ),
        (
            Menu::App(0),
            format!("{app}\n# Menu\n\n# Of A\n{own}"),
            "\n[[app]]\nmatch = [\"firefox\"]\n\n# Menu\n\n",
            "# Of A",
        ),
        (
            Menu::App(0),
            format!("{app}\n# Of A\n{own}"),
            "\n[[app]]\nmatch = [\"firefox\"]\n\n[[app.function]]\n",
            "# Of A",
        ),
    ] {
        for text in [text.clone(), text.replace('\n', "\r\n")] {
            let mut document = Document::parse(&text).unwrap();
            document.reset(menu);
            let file = document.text().unwrap();
            assert_eq!(document.functions(menu), document.default_functions(menu), "{file}");
            assert_eq!(file.contains("\r\n"), text.contains("\r\n"));
            let file = file.replace("\r\n", "\n");
            assert!(file.starts_with(note), "{text}\nbecame\n{file}");
            assert!(gone.is_empty() || !file.contains(gone), "{file}");
            assert!(!file.contains("\n\n\n"), "{file}");
            assert!(Config::parse(&file).is_ok());
        }
    }
}

#[test]
fn a_menu_that_is_the_default_is_not_changed_by_a_reset() {
    let mut document = Document::parse("").unwrap();
    document.reset(Menu::Normal);
    assert!(!document.is_changed());
}

// Radial menu

const WEAPONS: &str = r#"# Games
[[app]]
match = ["game"]

[[app.function]]
title = "Weapons" # all of them
wheel = { hold = "KEY_TAB", aim = "cursor", reach = 200, rumble = true } # as in the game

[[app.function]]
title = "Zoom"
threshold = 30
clockwise = { scroll = 1 }
value = "echo 1"
unit = "x"
modifier = "shift"
colour = "red"
"#;

const GAME: Menu = Menu::App(0);

fn wheel(hold: &str, aim: Option<Aim>, reach: Option<f64>) -> Option<Wheel> {
    Some(Wheel { hold: hold.into(), aim, reach, back: None })
}

fn change(document: &mut Document, index: usize, change: impl FnOnce(&mut Function)) -> String {
    let mut function = document.functions(GAME).remove(index);
    change(&mut function);
    document.set_function(GAME, index, &function);
    assert_eq!(document.functions(GAME)[index], function);
    document.text().unwrap()
}

#[test]
fn a_wheel_is_read_and_stays_with_its_comments() {
    let mut document = Document::parse(WEAPONS).unwrap();
    let weapons = &document.functions(GAME)[0];
    assert_eq!(weapons.wheel, wheel("KEY_TAB", Some(Aim::Cursor), Some(200.0)));
    let renamed = change(&mut document, 0, |function| function.title = "Guns".into());
    assert_eq!(renamed, WEAPONS.replace("\"Weapons\"", "\"Guns\""));
}

#[test]
fn only_what_was_changed_of_a_wheel_is_written() {
    let mut document = Document::parse(WEAPONS).unwrap();
    let text = change(&mut document, 0, |function| {
        function.wheel = wheel("KEY_Q", Some(Aim::Cursor), Some(80.5));
    });
    let expected = WEAPONS.replace("KEY_TAB", "KEY_Q").replace("200", "80.5");
    assert_eq!(text, expected);
    let text = change(&mut document, 0, |function| {
        function.wheel = wheel("BTN_TL", Some(Aim::LeftStick), None);
    });
    let expected = WEAPONS
        .replace("KEY_TAB", "BTN_TL")
        .replace("\"cursor\"", "\"left-stick\"")
        .replace(" reach = 200,", "");
    assert_eq!(text, expected);
}

#[test]
fn whether_the_cursor_comes_back_is_written_and_removed() {
    let mut document = Document::parse(WEAPONS).unwrap();
    let with = |back| {
        move |function: &mut Function| {
            let mouse = wheel("KEY_TAB", Some(Aim::Mouse), Some(200.0)).unwrap();
            function.wheel = Some(Wheel { back, ..mouse });
        }
    };
    let mouse = WEAPONS.replace("\"cursor\"", "\"mouse\"");
    let text = change(&mut document, 0, with(Some(true)));
    assert!(text.contains("back = true"), "{text}");
    let mut document = Document::parse(&text).unwrap();
    assert_eq!(document.functions(GAME)[0].wheel.as_ref().unwrap().back, Some(true));
    assert_eq!(change(&mut document, 0, with(None)), mouse);
}

#[test]
fn whether_a_function_shows_the_dial_is_read_and_written() {
    let mut document = Document::parse(WEAPONS).unwrap();
    assert_eq!(document.functions(GAME)[0].show, None);
    let text = change(&mut document, 0, |function| function.show = Some(false));
    assert!(text.contains("show = false"), "{text}");
    assert!(!Config::parse(&text).unwrap().apps[0].profile.functions[0].is_shown());
    assert_eq!(change(&mut document, 0, |function| function.show = None), WEAPONS);
}

#[test]
fn a_new_wheel_only_has_what_was_chosen() {
    for (wheel, expected) in [
        (wheel("KEY_TAB", None, None), "wheel = { hold = \"KEY_TAB\" }\n"),
        (
            wheel("BTN_MIDDLE", Some(Aim::Mouse), Some(300.0)),
            "wheel = { hold = \"BTN_MIDDLE\", aim = \"mouse\", reach = 300 }\n",
        ),
    ] {
        let mut document = Document::parse(WEAPONS).unwrap();
        let new = Function { title: "New".into(), wheel, ..Default::default() };
        document.add_function(GAME, &new);
        assert_eq!(document.functions(GAME).pop(), Some(new));
        assert!(document.text().unwrap().ends_with(expected), "{}", document.text().unwrap());
    }
}

#[test]
fn a_function_becomes_a_wheel_and_back() {
    let mut document = Document::parse(WEAPONS).unwrap();
    let text = change(&mut document, 1, |function| {
        *function = Function {
            title: "Zoom".into(),
            wheel: wheel("KEY_TAB", None, None),
            ..Default::default()
        };
    });
    let zoom = "title = \"Zoom\"\ncolour = \"red\"\nwheel = { hold = \"KEY_TAB\" }\n";
    assert!(text.ends_with(zoom), "{text}");
    for turning in [true, false] {
        let mut document = Document::parse(WEAPONS).unwrap();
        let text = change(&mut document, 0, |function| {
            let action = Some(Action::Scroll(1));
            function.wheel = None;
            *(if turning { &mut function.clockwise } else { &mut function.press }) = action;
        });
        let game = Config::parse(&text).unwrap().apps.remove(0).profile;
        assert_eq!(game.functions[0].wheel, None);
        assert!(!text.contains("wheel"), "{text}");
    }
}

#[test]
fn what_a_later_version_knows_of_a_wheel_stays_until_something_else_is_chosen() {
    for (new, known) in [
        ("{ hold = \"KEY_TAB\", aim = \"gyro\" }", wheel("KEY_TAB", None, None)),
        ("{ gesture = 3 }", None),
    ] {
        let start = WEAPONS.find("{ hold").unwrap();
        let end = WEAPONS.find(" # as").unwrap();
        let file = format!("{}{new}{}", &WEAPONS[..start], &WEAPONS[end..]);
        let mut document = Document::parse(&file).unwrap();
        assert!(!document.ignored().is_empty());
        assert_eq!(document.functions(GAME)[0].wheel, known);
        let text = change(&mut document, 0, |function| function.title = "Guns".into());
        assert_eq!(text, file.replace("\"Weapons\"", "\"Guns\""));
        let text = change(&mut document, 0, |function| {
            function.wheel = None;
            function.clockwise = Some(Action::Scroll(1));
        });
        assert!(!text.contains("wheel"), "{text}");
    }
    // The page shows the usual way to point for it, so that is what the user gets with a new button.
    let file = WEAPONS.replace("\"cursor\"", "\"gyro\"");
    let mut document = Document::parse(&file).unwrap();
    let text = change(&mut document, 0, |function| {
        function.wheel = wheel("KEY_Q", None, Some(200.0));
    });
    let expected = WEAPONS.replace("KEY_TAB", "KEY_Q").replace(" aim = \"cursor\",", "");
    assert_eq!(text, expected);
    // And the other way round.
    let file = WEAPONS.replace("clockwise = { scroll = 1 }", "clockwise = { dance = 1 }");
    let mut document = Document::parse(&file).unwrap();
    let text = change(&mut document, 1, |function| {
        let wheel = wheel("KEY_TAB", None, None);
        *function = Function { title: "Zoom".into(), wheel, ..Default::default() };
    });
    assert!(!text.contains("dance") && !text.contains("modifier"), "{text}");
}

#[test]
fn an_app_with_the_dial_of_windows_needs_no_functions() {
    let mut document = Document::parse(FILE).unwrap();
    let app = document.add_app(&["=paint".into()]);
    let menu = Menu::App(app);
    assert!(!document.can_be_empty(app) && document.text().is_err());
    document.use_windows_dial(app, true);
    assert!(document.can_be_empty(app));
    let text = document.text().unwrap();
    assert!(text.contains("[[app]]\nmatch = [\"=paint\"]\nwindows_dial = true\n\n"), "{text}");
    let draft = document.draft(menu).unwrap();
    assert_eq!(draft.menu, ConfigMenu::App(app), "it can be tried");
    assert_eq!(document.drafted_apps().len(), 3);

    document.mark_saved(&text);
    document.use_windows_dial(app, false);
    assert!(!document.can_be_empty(app) && document.text().unwrap_err().contains("functions"));
    assert_eq!(document.draft(menu).unwrap().menu, ConfigMenu::Others);
}

#[test]
fn empty_groups_go_with_the_functions() {
    let mut document = Document::parse(FILE).unwrap();
    let app = Menu::App(0);
    document.add_function(app, &presets::group("Empty"));
    document.add_function(app, &function("New"));
    document.add_function(Menu::App(1), &presets::group("Empty"));
    document.remove_empty_groups(app);
    assert_eq!(titles(&document, app), ["Undo", "Terminal", "New"]);
    assert_eq!(titles(&document, Menu::App(1)), ["Zoom", "Empty"], "only in this menu");

    // One that the file has is of a later version, which can use something else there.
    let file = "[[app]]\nmatch = [\"kate\"]\n[[app.function]]\ntitle = \"Later\"\nfunction = []\nnew = 1\n[[app.function]]\ntitle = \"T\"\npress = { command = \"x\" }\n";
    let mut document = Document::parse(file).unwrap();
    for title in ["One", "Two"] {
        document.add_function(app, &presets::group(title));
    }
    document.remove_empty_groups(app);
    assert_eq!(document.text().unwrap(), file);
}

#[test]
fn a_mistake_in_some_apps_is_found() {
    let mut document = Document::parse(FILE).unwrap();
    assert!(!document.is_refused_for(&[0, 1]));
    document.add_function(Menu::App(1), &document.functions(Menu::App(1))[0].clone());
    assert!(document.text().is_err());
    assert!(document.is_refused_for(&[1]) && document.is_refused_for(&[0, 1]));
    assert!(!document.is_refused_for(&[0]) && !document.is_refused_for(&[]));
}

#[test]
fn an_app_gets_another_name() {
    let mut document = Document::parse(FILE).unwrap();
    let app = Menu::App(0);
    document.rename_app(0, "My \"editor\"", "kate");
    assert_eq!(document.apps()[0].name.as_deref(), Some("My \"editor\""));
    assert!(document.is_menu_unsaved(app) && !document.is_menu_unsaved(Menu::App(1)));
    assert!(!document.unsaved_functions(app).contains(&true));
    assert!(document.removed_apps().is_empty(), "it is the same app");
    let text = document.text().unwrap();
    let matched = "match = [\"kate\", \"code\"]\n";
    assert_eq!(text, FILE.replace(matched, &format!("{matched}name = 'My \"editor\"'\n")));
    assert!(Config::parse(&text).is_ok());

    // Back to what is shown without a name.
    document.rename_app(0, "kate", "kate");
    assert_eq!(document.text().unwrap(), FILE);

    // With what stands beside it.
    let document = Document::parse(&text).unwrap();
    assert!(!document.is_menu_unsaved(app));
    let named = text.replace("editor\"'\n", "editor\"' # mine\n");
    let mut document = Document::parse(&named).unwrap();
    document.rename_app(0, "Kate", "Kate");
    assert_eq!(document.text().unwrap(), named.replace("'My \"editor\"'", "\"Kate\""));
    document.remove_app(0);
    let removed: Vec<_> = document.removed_apps().iter().map(|app| app.name.clone()).collect();
    assert_eq!(removed, [Some("My \"editor\"".into())]);
}
