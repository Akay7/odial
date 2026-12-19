use odial::config::{Config, DEFAULT_CONFIG, Window};
use odial_settings::document::{Action, App, Document, Function, Menu};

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
    assert!(brightness.value.is_some() && brightness.icon.is_some());
    assert_eq!(brightness.threshold, Some(45.0));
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
