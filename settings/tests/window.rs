//! Clicks through the window without a screen.

use std::fs;

use iced::keyboard::key::{Code, Physical};
use iced::{Settings, Size};
use iced_test::{Simulator, selector};
use odial::config::{Action, Config, Window as ActiveWindow};
use odial_settings::applications::Application;
use odial_settings::document::Menu;
use odial_settings::window::{Effect, Message, Window};

struct Rig {
    dir: tempfile::TempDir,
    window: Window,
    effects: Vec<Effect>,
}

impl Rig {
    fn new(file: &str) -> Self {
        let dir = tempfile::tempdir().unwrap();
        if !file.is_empty() {
            fs::write(dir.path().join("config.toml"), file).unwrap();
        }
        let program = |name: &str, class: &str| Application {
            name: name.into(),
            classes: vec![class.into()],
        };
        let programs = vec![
            program("Firefox", "firefox"),
            program("Kate", "org.kde.kate"),
            program("Visual Studio Code", "Code"),
        ];
        let window = Window::new(dir.path().join("config.toml"), programs);
        Self { dir, window, effects: Vec::new() }
    }

    fn send(&mut self, messages: Vec<Message>) {
        for message in messages {
            self.effects.extend(self.window.update(message));
        }
    }

    fn ui(&self) -> Simulator<'_, Message> {
        Simulator::with_size(Settings::default(), Size::new(900.0, 900.0), self.window.view())
    }

    fn shows(&self, text: &str) -> bool {
        self.ui().find(text).is_ok()
    }

    fn click(&mut self, text: &str) {
        let mut ui = self.ui();
        ui.click(text).unwrap_or_else(|_| panic!("no {text:?} to click"));
        let messages = ui.into_messages().collect();
        self.send(messages);
    }

    /// For buttons that exist once per function.
    fn click_id(&mut self, id: String) {
        let mut ui = self.ui();
        ui.click(selector::id(id.clone())).unwrap_or_else(|_| panic!("no {id:?} to click"));
        let messages = ui.into_messages().collect();
        self.send(messages);
    }

    fn type_into(&mut self, id: &'static str, text: &str) {
        for letter in text.chars() {
            let mut ui = self.ui();
            ui.click(selector::id(id)).unwrap_or_else(|_| panic!("no field {id:?}"));
            ui.typewrite(&letter.to_string());
            let messages = ui.into_messages().collect();
            self.send(messages);
        }
    }

    fn press_keys(&mut self, codes: &[Code]) {
        let keys = || codes.iter().map(|code| Physical::Code(*code));
        self.send(keys().map(Message::KeyPressed).collect());
        self.send(keys().map(Message::KeyReleased).collect());
    }

    fn file(&self) -> Option<String> {
        fs::read_to_string(self.dir.path().join("config.toml")).ok()
    }

    /// The saved functions for a window, as odial reads them.
    fn saved(&self, class: &str) -> Vec<odial::config::Function> {
        let config = Config::parse(&self.file().unwrap()).unwrap();
        let window = ActiveWindow { class: class.into(), ..Default::default() };
        config.profile_for(&window).functions.clone()
    }

    fn saved_titles(&self, class: &str) -> Vec<String> {
        self.saved(class).into_iter().map(|function| function.title).collect()
    }
}

const KATE: &str = r#"
[[app]]
match = ["kate"]
[[app.function]]
title = "Undo"
threshold = 60
clockwise = { keys = ["KEY_LEFTCTRL", "KEY_Y"] }
counterclockwise = { keys = ["KEY_LEFTCTRL", "KEY_Z"] }
[[app.function]]
title = "Terminal"
press = { command = "konsole" }
"#;

#[test]
fn it_starts_with_the_normal_menu() {
    let rig = Rig::new("");
    for text in ["All other apps", "Scroll", "Volume", "Brightness"] {
        assert!(rig.shows(text), "{text}");
    }
    assert!(!rig.shows("Firefox"));
}

#[test]
fn a_menu_for_an_application_is_made_and_saved() {
    let mut rig = Rig::new("");
    rig.click("Add app");
    rig.click("Kate");
    assert!(!rig.shows("Scroll"), "it starts without functions");
    rig.click("Add function");
    rig.click("Zoom");
    rig.click("Add function");
    rig.click("Switch tab");
    assert!(rig.shows("Right: Ctrl + =   Left: Ctrl + -"));
    assert_eq!(rig.file(), None, "nothing is written before saving");
    rig.click("Save");
    assert_eq!(rig.effects, [Effect::Apply]);
    assert_eq!(rig.saved_titles("org.kde.kate"), ["Zoom", "Switch tab"]);
    assert_eq!(rig.saved_titles("firefox"), ["Scroll", "Volume", "Brightness"]);
}

#[test]
fn a_known_program_starts_with_its_layout() {
    let mut rig = Rig::new("");
    rig.click("Add app");
    rig.click("Firefox");
    for title in ["Scroll", "Switch tab", "Zoom", "Volume"] {
        assert!(rig.shows(title), "{title}");
    }
    assert!(!rig.shows("Brightness"), "this is not the normal menu");
    assert_eq!(rig.file(), None, "nothing is written before saving");
    rig.click_id("delete-0".into());
    rig.click("Save");
    assert_eq!(rig.saved_titles("firefox"), ["Switch tab", "Zoom", "Volume"]);

    // It has a menu now, so the layout does not come back.
    rig.click("Add app");
    rig.click_id("program-0".into());
    assert!(!rig.window.is_changed() && !rig.shows("Scroll"));
}

#[test]
fn the_list_of_programs_can_be_searched() {
    let mut rig = Rig::new("");
    rig.click("Add app");
    rig.type_into("search", "STUDIO");
    assert!(rig.shows("Visual Studio Code") && !rig.shows("Kate"));
    rig.click("Visual Studio Code");
    rig.click("Save");
    assert_eq!(rig.saved_titles("code"), ["Scroll", "Switch tab", "Zoom", "Problems"]);
}

#[test]
fn an_application_is_not_added_twice() {
    let mut rig = Rig::new(KATE);
    rig.click("Add app");
    rig.click_id("program-1".into());
    assert!(rig.shows("Undo") && rig.shows("Terminal"), "the existing one is chosen");
    rig.click("Save");
    assert_eq!(rig.file().unwrap(), KATE, "nothing has changed");
    assert_eq!(rig.effects, []);
}

#[test]
fn an_application_is_removed() {
    let mut rig = Rig::new(KATE);
    rig.click("Kate");
    rig.click("Remove app");
    assert!(!rig.shows("Kate") && rig.shows("Scroll"));
    rig.click("Save");
    assert_eq!(rig.saved_titles("org.kde.kate"), ["Scroll", "Volume", "Brightness"]);
}

#[test]
fn unknown_programs_are_shown_with_their_pattern() {
    let rig = Rig::new(&KATE.replace("\"kate\"", "\"mygame\", \"other\""));
    assert!(rig.shows("mygame, other"));
}

#[test]
fn functions_are_moved_and_deleted() {
    let mut rig = Rig::new(KATE);
    rig.click("Kate");
    rig.click_id("down-0".into());
    rig.click("Save");
    assert_eq!(rig.saved_titles("kate"), ["Terminal", "Undo"]);
    rig.click_id("up-1".into());
    rig.click_id("delete-1".into());
    rig.click("Save");
    assert_eq!(rig.saved_titles("kate"), ["Undo"]);
    assert_eq!(rig.saved("kate")[0].threshold, Some(60.0));
}

#[test]
fn an_own_function_gets_recorded_shortcuts() {
    let mut rig = Rig::new(KATE);
    rig.click("Kate");
    rig.click("Add function");
    rig.click("Own function");
    rig.type_into("title", "Font");
    rig.click_id("record-right".into());
    rig.press_keys(&[Code::ControlLeft, Code::ShiftLeft, Code::Period]);
    assert!(rig.shows("Ctrl + Shift + ."));
    rig.click_id("record-left".into());
    rig.press_keys(&[Code::Escape]);
    rig.click("Done");
    assert!(rig.shows("Right: Ctrl + Shift + .   Left: Esc"));
    rig.click("Save");
    let functions = rig.saved("kate");
    assert_eq!(functions.len(), 3);
    let Some(Action::Keys(keys)) = &functions[2].clockwise else { panic!() };
    assert_eq!(format!("{keys:?}"), "[KEY_LEFTCTRL, KEY_LEFTSHIFT, KEY_DOT]");
}

#[test]
fn keys_only_count_while_recording() {
    let mut rig = Rig::new(KATE);
    rig.press_keys(&[Code::KeyA]);
    rig.click("Kate");
    rig.click_id("change-0".into());
    assert!(!rig.window.is_recording());
    rig.press_keys(&[Code::KeyA]);
    rig.click_id("record-right".into());
    assert!(rig.window.is_recording());
    rig.send(vec![Message::KeyPressed(Physical::Code(Code::KeyB))]);
    rig.click("Cancel recording");
    assert!(!rig.window.is_recording());
    rig.click("Done");
    rig.click("Save");
    assert_eq!(rig.file().unwrap(), KATE);
}

#[test]
fn a_function_can_run_a_command_when_pressed() {
    let mut rig = Rig::new(KATE);
    rig.click("Kate");
    rig.click("Add function");
    rig.click("Own function");
    rig.type_into("title", "Files");
    rig.click_id("for-pressing".into());
    rig.send(vec![Message::ActionKind(
        odial_settings::window::Slot::Press,
        odial_settings::window::ActionKind::Command,
    )]);
    rig.type_into("command-press", "dolphin");
    rig.click("Done");
    rig.click("Save");
    let function = &rig.saved("kate")[2];
    assert_eq!(function.press, Some(Action::Command("dolphin".into())));
    assert_eq!(function.clockwise, None);
}

#[test]
fn changing_a_function_keeps_what_the_window_does_not_show() {
    let mut rig = Rig::new(KATE);
    rig.click("Kate");
    rig.click_id("change-0".into());
    rig.type_into("title", "!");
    rig.click("Done");
    rig.click("Save");
    let expected = KATE.replace("title = \"Undo\"", "title = \"Undo!\"");
    assert_eq!(rig.file().unwrap(), expected);

    rig.click_id("change-0".into());
    rig.type_into("title", "?");
    rig.click("Cancel");
    rig.click("Save");
    assert_eq!(rig.file().unwrap(), expected, "cancelled");
}

#[test]
fn a_function_needs_a_name_and_something_to_do() {
    let mut rig = Rig::new("");
    rig.click("Add function");
    rig.click("Own function");
    rig.click("Done");
    assert!(rig.shows("Give the function a name."));
    rig.type_into("title", "Empty");
    rig.click("Done");
    assert!(rig.shows("Choose what the function does."));
}

#[test]
fn what_odial_would_refuse_is_not_saved() {
    let mut rig = Rig::new("");
    rig.click("Add app");
    rig.click("Kate");
    rig.click("Save");
    assert_eq!(rig.file(), None);
    assert!(rig.window.notice().unwrap().contains("Kate"), "{:?}", rig.window.notice());
    for _ in 0..2 {
        rig.click("Add function");
        rig.click("Zoom");
    }
    rig.click("Save");
    assert_eq!(rig.file(), None);
    assert!(rig.window.notice().unwrap().contains("Zoom"), "{:?}", rig.window.notice());
    assert_eq!(rig.effects, []);
}

#[test]
fn a_file_with_a_mistake_is_shown_and_left_alone() {
    let broken = "[settings]\nthreshold = 0\n";
    let mut rig = Rig::new(broken);
    assert!(rig.window.notice().unwrap().contains("threshold"));
    assert!(!rig.shows("Add function") && !rig.shows("Save"));
    rig.send(vec![Message::Save]);
    assert_eq!(rig.file().unwrap(), broken);
}

#[test]
fn a_file_changed_by_someone_else_is_not_overwritten() {
    let mut rig = Rig::new(KATE);
    rig.click("Kate");
    rig.click_id("delete-0".into());
    fs::write(rig.dir.path().join("config.toml"), "# mine\n").unwrap();
    rig.click("Save");
    assert_eq!(rig.file().unwrap(), "# mine\n");
    assert!(rig.window.notice().unwrap().contains("changed"));
    assert_eq!(rig.effects, []);
}

#[test]
fn closing_asks_about_unsaved_changes() {
    let mut rig = Rig::new(KATE);
    rig.send(vec![Message::CloseRequested]);
    assert_eq!(rig.effects, [Effect::Close], "nothing to lose");
    rig.effects.clear();

    rig.click("Kate");
    rig.click_id("delete-1".into());
    rig.send(vec![Message::CloseRequested]);
    assert_eq!(rig.effects, []);
    rig.click("Keep editing");
    rig.send(vec![Message::CloseRequested]);
    rig.click("Close without saving");
    assert_eq!(rig.effects, [Effect::Close]);
    assert_eq!(rig.file().unwrap(), KATE);
}

#[test]
fn the_result_of_applying_is_told() {
    let mut rig = Rig::new("");
    rig.send(vec![Message::Applied(Ok(false))]);
    assert!(
        rig.shows("Saved. odial does not run as a service, so start it again to use the changes.")
    );
    rig.send(vec![Message::Applied(Ok(true))]);
    assert!(rig.shows("Saved. The dial uses it now."));
    rig.send(vec![Message::Applied(Err("no bus".into()))]);
    assert!(rig.window.notice().unwrap().contains("no bus"));
}

#[test]
fn without_kde_the_desktop_chooses_light_or_dark_breeze() {
    use iced::theme::Mode;
    use odial_settings::colours::Colours;

    let mut rig = Rig::new("");
    for (mode, colours) in [
        (Mode::Dark, Colours::BREEZE_DARK),
        (Mode::Light, Colours::BREEZE_LIGHT),
        (Mode::None, Colours::BREEZE_LIGHT),
    ] {
        rig.send(vec![Message::Mode(mode)]);
        assert_eq!(rig.window.theme().palette(), colours.theme().palette());
    }
}

#[test]
fn an_app_with_a_menu_in_any_entry_is_not_added_again() {
    let shared = KATE.replace("\"kate\"", "\"kate\", \"code\"");
    let with_title =
        KATE.replace("match = [\"kate\"]", "match = [\"firefox\"]\ntitle = [\"github\"]");
    for (file, program) in [(&shared, 2), (&with_title, 0)] {
        let mut rig = Rig::new(file);
        rig.click("Add app");
        rig.click_id(format!("program-{program}"));
        assert!(rig.shows("Undo") && rig.shows("Terminal"), "{file}");
        assert!(!rig.window.is_changed());
    }
}

#[test]
fn a_function_in_the_works_is_not_lost() {
    let mut rig = Rig::new(KATE);
    rig.click("Add function");
    rig.click("Own function");
    rig.click("Kate");
    assert!(rig.shows("Undo"), "nothing was entered, so nothing is lost");

    rig.click("Add function");
    rig.click("Own function");
    rig.type_into("title", "Font");
    for text in ["All other apps", "Add app"] {
        rig.click(text);
        assert!(rig.shows("Choose Done or Cancel first."), "{text}");
        assert!(rig.shows("Done"));
    }
    rig.send(vec![Message::CloseRequested]);
    assert_eq!(rig.effects, []);
    rig.click("Keep editing");
    rig.click("Cancel");
    rig.send(vec![Message::CloseRequested]);
    assert_eq!(rig.effects, [Effect::Close]);
}

#[test]
fn keys_held_while_the_window_loses_the_focus_are_forgotten() {
    let mut rig = Rig::new(KATE);
    rig.click("Kate");
    rig.click_id("change-0".into());
    rig.click_id("record-right".into());
    rig.send(vec![Message::KeyPressed(Physical::Code(Code::AltLeft)), Message::FocusLost]);
    assert!(rig.window.is_recording());
    rig.press_keys(&[Code::ControlLeft, Code::KeyZ]);
    assert!(!rig.window.is_recording());
    assert!(rig.shows("Ctrl + Z"));
}

#[test]
fn two_quick_clicks_do_no_harm() {
    let mut rig = Rig::new(KATE);
    rig.click("Kate");
    rig.send(vec![
        Message::Delete(1),
        Message::Delete(1),
        Message::Move(1, 0),
        Message::Move(0, 1),
    ]);
    rig.send(vec![Message::Change(5), Message::RemoveApp(0), Message::RemoveApp(0)]);
    assert!(rig.shows("Scroll"), "the normal menu is still there");
}

/// The versions in the name of its other classes change with every update.
#[test]
fn a_program_with_several_versions_has_one_name() {
    let dir = tempfile::tempdir().unwrap();
    let blender = |versions: &[&str]| Application {
        name: "Blender".into(),
        classes: versions.iter().map(|version| format!("blender{version}")).collect(),
    };
    let path = dir.path().join("config.toml");
    let mut window = Window::new(path.clone(), vec![blender(&["", "-5.1", "-5.2"])]);
    window.update(Message::PickApp(0));
    window.update(Message::Save);
    let saved = fs::read_to_string(&path).unwrap();
    assert!(saved.contains("match = [\"blender\"]"), "{saved}");

    let updated = Window::new(path, vec![blender(&["", "-5.3"])]);
    let size = Size::new(900.0, 900.0);
    assert!(
        Simulator::with_size(Settings::default(), size, updated.view()).find("Blender").is_ok()
    );
}

// Groups

const GROUP: &str = r#"
[[app]]
match = ["kate"]
[[app.function]]
title = "Undo"
clockwise = { scroll = 1 }
[[app.function]]
title = "Programs"
[[app.function.function]]
title = "Terminal"
press = { command = "konsole" }
[[app.function.function]]
title = "Files"
press = { command = "dolphin" }
"#;

impl Rig {
    fn saved_group(&self, class: &str, index: usize) -> Vec<String> {
        let functions = self.saved(class)[index].functions.clone();
        functions.into_iter().flatten().map(|function| function.title).collect()
    }
}

#[test]
fn a_group_is_made_and_filled() {
    let mut rig = Rig::new(KATE);
    rig.click("Kate");
    rig.click("Add group");
    rig.type_into("title", "Views");
    rig.click("Done");
    assert!(rig.shows("Views") && rig.shows("No functions yet."), "it is open");
    assert!(!rig.shows("Undo") && !rig.shows("Add group"), "no groups in a group");
    for preset in ["Zoom", "Switch tab"] {
        rig.click("Add function");
        rig.click(preset);
        assert!(rig.shows(preset) && rig.shows("Views"), "still in the group");
    }
    rig.click("Back");
    assert!(rig.shows("Undo") && rig.shows("Group: Zoom, Switch tab"));
    rig.click("Save");
    assert_eq!(rig.saved_titles("kate"), ["Undo", "Terminal", "Views"]);
    assert_eq!(rig.saved_group("kate", 2), ["Zoom", "Switch tab"]);
    let icon = rig.saved("kate")[2].icon.clone().unwrap();
    assert!(icon.ends_with(".svg"), "{icon}");
}

#[test]
fn the_functions_of_a_group_are_edited_like_others() {
    let mut rig = Rig::new(GROUP);
    rig.click("Kate");
    rig.click_id("change-1".into());
    assert!(rig.shows("Terminal") && rig.shows("Files") && !rig.shows("Undo"));
    rig.click_id("down-0".into());
    rig.click_id("change-0".into());
    rig.type_into("title", "!");
    rig.click("Done");
    assert!(rig.shows("Files!") && rig.shows("Terminal"), "back in the group");
    rig.click_id("delete-1".into());
    rig.click("Save");
    assert_eq!(rig.saved_group("kate", 1), ["Files!"]);
    assert_eq!(rig.saved_titles("kate"), ["Undo", "Programs"]);
}

#[test]
fn a_group_is_renamed_moved_and_deleted() {
    let mut rig = Rig::new(GROUP);
    rig.click("Kate");
    rig.click_id("change-1".into());
    rig.click("Rename");
    rig.type_into("title", "!");
    rig.click("Done");
    assert!(rig.shows("Programs!") && rig.shows("Terminal"), "still in the group");
    rig.click("Rename");
    rig.type_into("title", "?");
    rig.click("Cancel");
    assert!(rig.shows("Programs!") && rig.shows("Terminal"));
    rig.click("Back");
    rig.click_id("up-1".into());
    rig.click("Save");
    assert_eq!(rig.saved_titles("kate"), ["Programs!", "Undo"]);
    assert_eq!(rig.saved_group("kate", 0), ["Terminal", "Files"]);
    rig.click_id("delete-0".into());
    rig.click("Save");
    assert_eq!(rig.saved_titles("kate"), ["Undo"]);
}

#[test]
fn an_application_without_functions_can_be_chosen_again() {
    let mut rig = Rig::new("");
    rig.click("Add app");
    rig.click("Kate");
    rig.click("All other apps");
    assert!(rig.shows("Scroll"));
    rig.click("Kate");
    assert!(rig.shows("The menu for Kate") && rig.shows("No functions yet."));
}

#[test]
fn the_name_of_a_group_is_tidy() {
    let mut rig = Rig::new(GROUP);
    rig.click("Kate");
    rig.click("Add group");
    assert!(rig.shows("New group"));
    rig.type_into("title", " Views ");
    rig.click("Done");
    assert!(rig.shows("Views") && rig.shows("A group in the menu for Kate"));
    rig.click("Back");
    rig.click_id("change-1".into());
    let is_changed = rig.window.is_changed();
    rig.click("Rename");
    assert!(rig.shows("Rename group"));
    assert_eq!(rig.window.is_changed(), is_changed, "the same name is no change");
    rig.click("All other apps");
    assert!(rig.shows("Scroll"), "so nothing is lost");
}

#[test]
fn an_empty_group_is_named_and_not_saved() {
    for app in ["All other apps", "Kate"] {
        let mut rig = Rig::new(KATE);
        rig.click(app);
        rig.click("Add group");
        rig.click("Done");
        assert!(rig.shows("Give the group a name."));
        rig.type_into("title", "Views");
        rig.click("Done");
        rig.click("Save");
        let notice = rig.window.notice().unwrap();
        assert!(notice.contains("Views") && notice.contains("no functions"), "{notice}");
        assert!(notice.contains(&app.to_lowercase()) || notice.contains(app), "{notice}");
        assert_eq!(rig.file().unwrap(), KATE);
        assert_eq!(rig.effects, []);
    }
}

#[test]
fn the_name_of_a_group_is_not_lost() {
    let mut rig = Rig::new(GROUP);
    rig.click("Add group");
    rig.click("Kate");
    assert!(rig.shows("Undo"), "nothing was entered, so nothing is lost");
    rig.click("Add group");
    rig.type_into("title", "Views");
    rig.click("All other apps");
    assert!(rig.shows("Choose Done or Cancel first."));
    rig.send(vec![Message::Save]);
    assert_eq!(rig.file().unwrap(), GROUP, "it is not finished");
    rig.send(vec![Message::CloseRequested]);
    assert_eq!(rig.effects, []);
    rig.click("Keep editing");
    rig.click("Cancel");
    assert!(rig.shows("Undo") && !rig.window.is_changed());
}

#[test]
fn another_application_is_chosen_from_within_a_group() {
    let mut rig = Rig::new(GROUP);
    rig.click("Kate");
    rig.click_id("change-1".into());
    rig.click("All other apps");
    assert!(rig.shows("Scroll") && !rig.shows("Terminal"));
    rig.click("Kate");
    assert!(rig.shows("Undo"), "its menu, not the group");
}

#[test]
fn quick_clicks_on_a_group_do_no_harm() {
    let group = Menu::Group { app: Some(0), index: 1 };
    let mut rig = Rig::new(GROUP);
    rig.click("Kate");
    rig.send(vec![Message::Choose(group), Message::Choose(group)]);
    assert!(rig.shows("Terminal") && rig.shows("Files") && !rig.window.is_changed());
    rig.send(vec![Message::AddGroup]);
    assert!(rig.shows("Terminal"), "there are no groups in a group");
    rig.click("Back");
    rig.send(vec![Message::Change(1)]);
    assert!(rig.shows("Undo"), "a group is not a function to change");
    rig.send(vec![Message::Delete(1), Message::Choose(group), Message::Delete(1)]);
    assert!(rig.shows("Undo"), "there is no such group any more");
    rig.click("Add group");
    rig.type_into("title", "Views");
    rig.send(vec![Message::Done, Message::Done]);
    rig.click("Back");
    assert!(rig.shows("Group: empty"));
    rig.click_id("delete-1".into());
    assert!(!rig.shows("Views"), "it was added once");
}
