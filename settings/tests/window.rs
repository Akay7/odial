//! Clicks through the window without a screen.

use std::fs;
use std::time::Instant;

use iced::Event;
use iced::Settings;
use iced::keyboard::key::{Code, Physical};
use iced::mouse::Cursor;
use iced::widget::operation::AbsoluteOffset;
use iced_test::core::renderer::Headless as Renderer;
use iced_test::core::widget::operation::scrollable::scroll_to;
use iced_test::runtime::UserInterface;
use iced_test::runtime::user_interface::Cache;
use iced_test::{Simulator, selector};
use odial::config::{
    self, Action, Aim, Config, Display, Key, Modifier, Size, Style, Window as ActiveWindow,
};
use odial::preview::{Current, Draft};
use odial_settings::applications::Application;
use odial_settings::colours::{Colours, Sizes};
use odial_settings::document::{Document, Function, Menu};
use odial_settings::keys::buttons_for;
use odial_settings::layouts;
use odial_settings::platform::words;
use odial_settings::presets;
use odial_settings::window::{Effect, Message, SEARCH_LIST, Start, Window};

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
        let mut window = Window::new(dir.path().join("config.toml"), programs);
        window.draft();
        Self { dir, window, effects: Vec::new() }
    }

    fn send(&mut self, messages: Vec<Message>) {
        for message in messages {
            let effect = self.window.update(message);
            // Every question comes with it.
            self.effects.extend(effect.filter(|effect| *effect != Effect::Ask));
            // It is sent to odial after every change.
            self.window.draft();
        }
    }

    fn ui(&self) -> Simulator<'_, Message> {
        Simulator::with_size(Settings::default(), iced::Size::new(900.0, 900.0), self.window.view())
    }

    fn shows(&self, text: &str) -> bool {
        self.ui().find(text).is_ok()
    }

    /// Whether the page is that of the menu with this name, which is all that its title has.
    fn is_open(&self, name: &str) -> bool {
        let mut ui = self.ui();
        let Ok(title) = ui.find(selector::id("menu-name")) else { return false };
        let is_name = |candidate: selector::Candidate<'_>| match candidate {
            selector::Candidate::Text { bounds, content, .. } => {
                (content == name && bounds.is_within(&title.bounds())).then_some(())
            }
            _ => None,
        };
        ui.find(is_name).is_ok()
    }

    fn click(&mut self, text: &str) {
        let mut ui = self.ui();
        ui.click(text).unwrap_or_else(|_| panic!("no {text:?} to click"));
        let messages = ui.into_messages().collect();
        self.send(messages);
    }

    /// The button that ends a form.
    fn finish(&mut self) {
        let is_new = self.shows("Add to menu");
        self.click(if is_new { "Add to menu" } else { "Keep changes" });
    }

    fn can_click(&self, text: &str) -> bool {
        let mut ui = self.ui();
        ui.click(text).unwrap_or_else(|_| panic!("no {text:?} to click"));
        ui.into_messages().count() > 0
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

fn at(menu: config::Menu) -> Current {
    Current { menu, window: ActiveWindow::default() }
}

fn recalled(menu: config::Menu) -> Message {
    Message::Recalled(at(menu))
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
    rig.send(vec![Message::PickApp(0)]);
    assert!(!rig.window.is_changed());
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
fn several_apps_are_added_from_one_search() {
    let mut rig = Rig::new("");
    rig.click("Add app");
    assert!(!rig.shows("Cancel") && !rig.shows("Added"));
    rig.type_into("search", "f");
    rig.click("Firefox");
    assert!(rig.shows("Added") && rig.shows("Not saved: Firefox"));
    assert!(!rig.is_open("Firefox") && !rig.shows("Kate"), "the search is still open");
    rig.send(vec![Message::Search("code".into())]);
    rig.click("Visual Studio Code");
    rig.click("Save");
    assert_eq!(rig.saved_titles("firefox").len(), 4);
    assert_eq!(rig.saved_titles("code").len(), 4);
}

#[test]
fn only_apps_with_a_ready_made_menu_can_be_shown() {
    let mut rig = Rig::new("");
    rig.click("Add app");
    assert!(rig.shows("Firefox") && rig.shows("Kate"));
    rig.click_id("ready-made".into());
    assert!(rig.shows("Firefox") && rig.shows("Visual Studio Code") && !rig.shows("Kate"));
    rig.click("All other apps");
    rig.click("Add app");
    assert!(!rig.shows("Kate"), "the choice stays");
    rig.click_id("ready-made".into());
    assert!(rig.shows("Kate"));
}

/// 900 x 900 pixels of four bytes.
struct Image(Vec<u8>);

impl Image {
    /// How many pixels in this place have the colour, or nearly.
    fn count(&self, place: iced::Rectangle, colour: iced::Color) -> usize {
        let colour = colour.into_rgba8();
        let is_it = |pixel: &[u8]| (0..3).all(|part| pixel[part].abs_diff(colour[part]) <= 3);
        let (left, right) = (place.x.ceil() as usize, (place.x + place.width) as usize);
        let (top, bottom) = (place.y.ceil() as usize, (place.y + place.height) as usize);
        let pixels = (top..bottom).flat_map(|y| (left..right).map(move |x| (y * 900 + x) * 4));
        pixels.filter(|start| is_it(&self.0[*start..start + 4])).count()
    }
}

/// Draws the window again and again like the real one, which keeps the scroll positions.
struct Screen {
    renderer: iced::Renderer,
    cache: Option<Cache>,
}

impl Screen {
    /// Clicks on what the window really shows, with lists that are open, and tells what it hits.
    fn click(&mut self, rig: &Rig, place: iced::Point) -> Vec<Message> {
        let size = iced::Size::new(900.0, 900.0);
        let cache = self.cache.take().unwrap();
        let mut ui = UserInterface::build(rig.window.view(), size, cache, &mut self.renderer);
        let mut messages = Vec::new();
        for event in iced_test::simulator::click() {
            let _ = ui.update(
                &[event],
                Cursor::Available(place),
                &mut self.renderer,
                &mut iced_test::core::clipboard::Null,
                &mut messages,
            );
        }
        self.cache = Some(ui.into_cache());
        messages
    }

    fn new() -> Self {
        let renderer =
            <iced::Renderer as Renderer>::new(iced::Font::DEFAULT, 16.0.into(), Some("tiny-skia"));
        let renderer = iced_test::futures::futures::executor::block_on(renderer).unwrap();
        Self { renderer, cache: Some(Cache::default()) }
    }

    /// What the window looks like, at the same places as in `Rig::ui`.
    fn image(&mut self, rig: &Rig) -> Image {
        let size = iced::Size::new(900.0, 900.0);
        let cache = self.cache.take().unwrap();
        let mut ui = UserInterface::build(rig.window.view(), size, cache, &mut self.renderer);
        let redraw = Event::Window(iced::window::Event::RedrawRequested(Instant::now()));
        let _ = ui.update(
            &[redraw],
            Cursor::Unavailable,
            &mut self.renderer,
            &mut iced_test::core::clipboard::Null,
            &mut Vec::new(),
        );
        let theme = rig.window.theme();
        let base = iced_test::core::theme::Base::base(&theme);
        let style = iced_test::core::renderer::Style { text_color: base.text_color };
        ui.draw(&mut self.renderer, &theme, &style, Cursor::Unavailable);
        self.cache = Some(ui.into_cache());
        let pixels = iced::Size::new(900, 900);
        Image(self.renderer.screenshot(pixels, 1.0, base.background_color))
    }

    /// Does what the last message asked for and returns where the search is then.
    fn draw(&mut self, rig: &mut Rig) -> f32 {
        let size = iced::Size::new(860.0, 300.0);
        let effects = std::mem::take(&mut rig.effects);
        let cache = self.cache.take().unwrap();
        let mut ui = UserInterface::build(rig.window.view(), size, cache, &mut self.renderer);
        for effect in effects {
            let Effect::Scroll(to) = effect else { panic!("{effect:?}") };
            let to = AbsoluteOffset { x: None, y: Some(to) };
            ui.operate(&self.renderer, &mut scroll_to::<()>(SEARCH_LIST.into(), to));
        }
        let mut messages = Vec::new();
        let redraw = Event::Window(iced::window::Event::RedrawRequested(Instant::now()));
        let _ = ui.update(
            &[redraw],
            Cursor::Unavailable,
            &mut self.renderer,
            &mut iced_test::core::clipboard::Null,
            &mut messages,
        );
        self.cache = Some(ui.into_cache());
        let position = messages.iter().rev().find_map(|message| match message {
            Message::Scrolled(position) => Some(*position),
            _ => None,
        });
        rig.send(messages);
        position.unwrap_or(f32::NAN)
    }
}

#[test]
fn the_search_is_as_before_when_the_user_comes_back() {
    let programs = (0..60).map(|number| Application {
        name: format!("Program {number}"),
        classes: vec![format!("program-{number}-")],
    });
    let mut rig = Rig::new("");
    rig.window = Window::new(rig.dir.path().join("config.toml"), programs.collect());
    let mut screen = Screen::new();
    rig.click("Add app");
    rig.send(vec![Message::Search("program".into())]);
    assert_eq!(screen.draw(&mut rig), 0.0);
    rig.effects.push(Effect::Scroll(700.0));
    assert_eq!(screen.draw(&mut rig), 700.0);

    rig.send(vec![Message::PickApp(20)]);
    screen.draw(&mut rig);
    rig.click("Program 20");
    assert!(rig.is_open("Program 20"));
    screen.draw(&mut rig);
    rig.click("Add app");
    assert!(rig.shows("program"), "the text");
    assert_eq!(screen.draw(&mut rig), 700.0);

    rig.send(vec![Message::Search("program 1".into())]);
    assert_eq!(screen.draw(&mut rig), 0.0, "another list");

    rig.send(vec![Message::Search(String::new())]);
    rig.effects.push(Effect::Scroll(700.0));
    assert_eq!(screen.draw(&mut rig), 700.0);
    rig.send(vec![Message::OnlyReadyMade(true)]);
    assert_eq!(rig.effects, [Effect::Scroll(0.0)], "another choice");
}

#[test]
fn an_application_is_not_added_twice() {
    let mut rig = Rig::new(KATE);
    rig.click("Add app");
    rig.click_id("program-1".into());
    assert!(rig.shows("Added"));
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
    rig.finish();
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
    rig.finish();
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
    rig.finish();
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
    rig.finish();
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
    rig.finish();
    assert!(rig.shows("Give the function a name."));
    rig.type_into("title", "Empty");
    rig.finish();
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
    rig.click("Kate");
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
    rig.click_id("ask-cancel".into());
    rig.send(vec![Message::CloseRequested]);
    rig.click_id("ask-discard".into());
    assert_eq!(rig.effects, [Effect::Close]);
    assert_eq!(rig.file().unwrap(), KATE);
}

#[test]
fn the_result_of_applying_is_told() {
    let mut rig = Rig::new("");
    rig.send(vec![Message::Save, Message::Applied(Ok(false))]);
    assert!(
        rig.shows("Saved. odial does not run as a service, so start it again to use the changes.")
    );
    rig.send(vec![Message::Save, Message::Applied(Ok(true))]);
    assert!(rig.shows("Saved. The dial uses it now."));
    rig.send(vec![Message::Applied(Err("no bus".into()))]);
    assert!(rig.window.notice().unwrap().contains("no bus"));
}

#[test]
fn without_kde_the_desktop_chooses_light_or_dark_breeze() {
    use iced::theme::Mode;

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
        assert!(rig.shows("Added"), "{file}");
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
        assert!(rig.shows("Choose Add to menu or Cancel first."), "{text}");
        assert!(rig.shows("Add to menu"));
    }
    rig.send(vec![Message::CloseRequested]);
    assert_eq!(rig.effects, []);
    rig.click_id("ask-cancel".into());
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

/// As the Start menu names it. Its name is a part of many others.
#[test]
fn a_program_with_a_whole_name_gets_a_menu_for_nothing_else() {
    let dir = tempfile::tempdir().unwrap();
    let program =
        |name: &str, class: &str| Application { name: name.into(), classes: vec![class.into()] };
    let path = dir.path().join("config.toml");
    let programs = vec![program("Editor", "=Code"), program("Encoder", "=Adobe Media Encoder")];
    let mut rig = Rig { window: Window::new(path.clone(), programs), dir, effects: Vec::new() };
    rig.click("Add app");
    rig.click("Editor");
    rig.send(vec![Message::Save]);
    assert!(rig.file().unwrap().contains("match = [\"=Code\"]"));
    assert_eq!(rig.saved_titles("code").len(), 4, "with its ready-made menu");
    assert_eq!(rig.saved_titles("Adobe Media Encoder"), ["Scroll", "Volume", "Brightness"]);
    rig.click("Add app");
    let added = |rig: &Rig| rig.ui().find("Added").into_iter().count();
    assert_eq!(added(&rig), 1);
    rig.send(vec![Message::PickApp(0)]);
    assert!(!rig.window.is_changed(), "it is there already");
    rig.click("Encoder");
    rig.click("Editor");

    // One that is not installed any more.
    rig.window = Window::new(path, Vec::new());
    assert!(rig.shows("Code") && !rig.shows("=Code"));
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
    let size = iced::Size::new(900.0, 900.0);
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
    rig.finish();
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
    rig.finish();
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
    rig.finish();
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
    assert!(rig.is_open("Kate") && rig.shows("No functions yet."));
}

#[test]
fn the_name_of_a_group_is_tidy() {
    let mut rig = Rig::new(GROUP);
    rig.click("Kate");
    rig.click("Add group");
    assert!(rig.shows("New group"));
    rig.type_into("title", " Views ");
    rig.finish();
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
        rig.finish();
        assert!(rig.shows("Give the group a name."));
        rig.type_into("title", "Views");
        rig.finish();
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
    assert!(rig.shows("Choose Add to menu or Cancel first."));
    rig.send(vec![Message::Save]);
    assert_eq!(rig.file().unwrap(), GROUP, "it is not finished");
    rig.send(vec![Message::CloseRequested]);
    assert_eq!(rig.effects, []);
    rig.click_id("ask-cancel".into());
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

const DIAL_PAGE: &str = "Dial on the screen";
const BAD_TIME: &str = "Enter a whole number of seconds above 0.";

impl Rig {
    fn enter_seconds(&mut self, text: &str) {
        self.send(vec![Message::Seconds(text.into())]);
    }

    fn display(&self) -> odial::config::Display {
        Config::parse(&self.file().unwrap()).unwrap().display
    }
}

#[test]
fn the_page_for_the_dial_shows_the_file_or_the_defaults() {
    let mut rig = Rig::new("");
    rig.click(DIAL_PAGE);
    assert!(!rig.is_open("All other apps"));
    assert!(rig.shows("seconds without a touch"));
    assert!(!rig.shows("Save"), "nothing here waits for it");
    assert!(rig.file().is_none() && rig.effects.is_empty(), "looking is not a change");
    rig.type_into("seconds", "0");
    assert_eq!(rig.file().unwrap(), "[settings]\nhide_after = 50\n", "it was 5");

    let mut rig = Rig::new("[settings]\nhide_after = 2.5\n[display]\nshow = false\n");
    rig.click(DIAL_PAGE);
    rig.click_id("show".into());
    assert_eq!(rig.effects, [Effect::Apply], "without another click");
    let file = "[settings]\nhide_after = 2.5\n[display]\nshow = true\n";
    assert_eq!(rig.file().unwrap(), file);
    assert!(!rig.window.is_changed());
}

#[test]
fn a_dial_can_stay_and_leave_again() {
    let mut rig = Rig::new(KATE);
    rig.click(DIAL_PAGE);
    rig.enter_seconds("10");
    rig.click_id("leave".into());
    assert!(!rig.shows("seconds without a touch"));
    assert!(rig.file().unwrap().ends_with("\n[settings]\nhide_after = 0\n"));
    rig.click_id("leave".into());
    assert!(rig.shows("seconds without a touch"));
    assert!(rig.file().unwrap().ends_with("\n[settings]\nhide_after = 5\n"), "it is suggested");
    assert!(rig.file().unwrap().starts_with(KATE));
}

#[test]
fn a_time_that_is_no_number_is_not_saved() {
    let mut rig = Rig::new("[settings]\nhide_after = 3\n");
    rig.click(DIAL_PAGE);
    for text in ["", "x", "0", "-1", "1.5", "5 s", "99999999999999999999"] {
        rig.enter_seconds("12");
        assert!(!rig.shows(BAD_TIME) && !rig.window.is_changed());
        rig.effects.clear();
        rig.enter_seconds(text);
        assert!(rig.shows(BAD_TIME), "{text:?}");
        rig.send(vec![Message::Save]);
        assert!(rig.effects.is_empty());
        assert_eq!(rig.file().unwrap(), "[settings]\nhide_after = 12\n");
        assert!(rig.window.is_changed(), "closing asks first");
        rig.click("Apps");
        assert!(rig.shows(BAD_TIME), "it is not lost by leaving the page");
    }
    rig.enter_seconds(" 12 ");
    assert!(!rig.shows(BAD_TIME) && !rig.window.is_changed());
    assert!(rig.effects.is_empty(), "the file says so already");
    rig.click("Apps");
    assert!(rig.is_open("All other apps"));
}

#[test]
fn what_odial_refuses_or_someone_else_changed_is_not_saved_at_once() {
    let mut rig = Rig::new("[settings]\nhide_after = 3\n[display]\nstyle = \"classic\"\n");
    rig.click(DIAL_PAGE);
    rig.enter_seconds("4000000000");
    assert!(rig.window.notice().unwrap().starts_with("Not saved: "));
    let other = "[settings]\nhide_after = 3\n[display]\nstyle = \"classic\"\n# mine\n";
    fs::write(rig.dir.path().join("config.toml"), other).unwrap();
    rig.click("Dusk");
    assert!(rig.window.notice().unwrap().contains("changed by another program"));
    assert!(rig.shows("Dark and flat."), "what applies");
    assert_eq!(rig.file().unwrap(), other);
    assert!(rig.effects.is_empty() && !rig.window.is_changed());
}

#[test]
fn a_menu_in_the_works_is_not_saved_with_the_dial() {
    let mut rig = Rig::new(KATE);
    rig.click("Kate");
    rig.click_id("delete-0".into());
    rig.click(DIAL_PAGE);
    rig.click("Dusk");
    rig.click("Light");
    rig.enter_seconds("7");
    let own = "\n[display]\nstyle = \"light\"\n\n[settings]\nhide_after = 7\n";
    assert_eq!(rig.file().unwrap(), format!("{KATE}{own}"));
    assert!(rig.window.is_changed(), "the menu");
    rig.click("Apps");
    assert!(!rig.shows("Undo") && rig.shows("Terminal"));
    rig.click("Save");
    assert_eq!(rig.saved_titles("kate"), ["Terminal"]);
    assert!(rig.file().unwrap().ends_with(own));
    assert!(!rig.window.is_changed());
}

#[test]
fn a_new_app_without_functions_does_not_hold_up_the_dial() {
    let mut rig = Rig::new("");
    rig.click("Add app");
    rig.click("Kate");
    rig.click(DIAL_PAGE);
    rig.click("Compact");
    assert_eq!(rig.file().unwrap(), "[display]\nsize = \"compact\"\n");
    assert!(rig.window.is_changed());
}

#[test]
fn without_the_picture_the_time_keeps_its_value() {
    let mut rig = Rig::new("[settings]\nhide_after = 3\n");
    rig.click(DIAL_PAGE);
    rig.enter_seconds("");
    rig.click_id("show".into());
    assert!(!rig.shows(BAD_TIME), "it could not be corrected");
    rig.click_id("leave".into());
    rig.send(vec![Message::Seconds("8".into()), Message::LeaveScreen(false)]);
    let file = rig.file().unwrap();
    assert_eq!(file, "[settings]\nhide_after = 3\n\n[display]\nshow = false\n");
    assert!(!rig.display().show);
}

#[test]
fn the_page_for_the_dial_is_apart_from_the_apps() {
    let mut rig = Rig::new(KATE);
    rig.click("Kate");
    rig.click(DIAL_PAGE);
    for text in ["All other apps", "Kate", "Add app"] {
        assert!(!rig.shows(text), "{text}");
    }
    rig.click("Apps");
    assert!(rig.shows("All other apps"));
    assert!(rig.shows("Undo"), "the menu that was open before");
    rig.click("Change");
    rig.type_into("title", "x");
    rig.click(DIAL_PAGE);
    assert!(rig.shows("Choose Keep changes or Cancel first."));
}

/// What the colours of the desktop are called here, and what the other system calls them.
const DESKTOP: [(&str, Style); 2] = if cfg!(target_os = "windows") {
    [("Windows colours", Style::Windows), ("KDE colours", Style::Kde)]
} else {
    [("KDE colours", Style::Kde), ("Windows colours", Style::Windows)]
};

#[test]
fn a_style_and_a_size_are_chosen_by_their_names() {
    let mut rig = Rig::new("[display]\nmargin = 8 # small\n");
    rig.click(DIAL_PAGE);
    let is_classic = Display::default().style == Style::Classic;
    assert_eq!(rig.shows("Dark and flat."), is_classic, "the default");
    for name in ["Light", "Minimal", DESKTOP[0].0, "Classic", "Dusk"] {
        rig.click(name);
        assert_eq!(rig.shows("Dark and flat."), name == "Classic");
    }
    assert_eq!(rig.effects.len(), 5);
    rig.click("Dusk");
    assert_eq!(rig.effects.len(), 5, "it is chosen already");
    rig.click("Compact");
    let file = "[display]\nmargin = 8 # small\nstyle = \"dusk\"\nsize = \"compact\"\n";
    assert_eq!(rig.file().unwrap(), file);
    rig.click("Normal");
    rig.click("Classic");
    let display = rig.display();
    assert_eq!((display.style, display.size), (Style::Classic, Size::Normal));
}

#[test]
fn the_colours_of_the_desktop_are_offered_once() {
    let hint = "The colours that you have chosen for your desktop.";
    let mut rig = Rig::new("");
    rig.click(DIAL_PAGE);
    let is_default = Display::default().style == Style::DESKTOP;
    assert_eq!(rig.shows(hint), is_default, "without a style in the file");

    let [(own, _), (other, other_style)] = DESKTOP;
    let file = format!("[display]\nstyle = \"{}\" # from the other system\n", other_style.name());
    let mut rig = Rig::new(&file);
    rig.click(DIAL_PAGE);
    for name in ["Classic", "Dusk", own, "Light", "Minimal"] {
        assert!(rig.shows(name), "{name}");
    }
    assert!(!rig.shows(other), "it is the same");
    assert!(rig.shows(hint), "it is marked");
    rig.click(own);
    assert_eq!(rig.file().unwrap(), file, "it is chosen already, under its other name");
    rig.click("Dusk");
    assert!(!rig.shows(hint));
    rig.click(own);
    assert_eq!(rig.display().style, Style::DESKTOP);
}

#[test]
fn without_the_picture_style_and_size_keep_their_values() {
    let only_lines = "Only a thin ring, the icons, and the name on a small dark label.";
    let mut rig = Rig::new("[display]\nstyle = \"minimal\"\n");
    rig.click(DIAL_PAGE);
    assert!(rig.shows(only_lines));
    rig.click_id("show".into());
    rig.click("Dusk");
    rig.click("Compact");
    rig.send(vec![Message::Style(Style::Dusk), Message::Size(Size::Compact)]);
    assert!(rig.shows(only_lines));
    assert_eq!(rig.file().unwrap(), "[display]\nstyle = \"minimal\"\nshow = false\n");
}

#[test]
fn a_late_answer_does_not_hide_other_news() {
    let mut rig = Rig::new("");
    rig.click(DIAL_PAGE);
    rig.click("Dusk");
    fs::write(rig.dir.path().join("config.toml"), "# mine\n").unwrap();
    rig.click("Light");
    rig.send(vec![Message::Applied(Ok(true))]);
    assert!(rig.window.notice().unwrap().starts_with("Not saved: "));
    rig.click("Apps");
    rig.send(vec![Message::Applied(Ok(true))]);
    assert_eq!(rig.window.notice(), None, "it is about another page");
    rig.send(vec![Message::Applied(Err("no".into()))]);
    assert!(rig.window.notice().unwrap().contains("no"));
}

const ASKS: &str = words::ASKS;

#[test]
fn closing_can_save_first() {
    let mut rig = Rig::new(KATE);
    rig.click("Kate");
    rig.click_id("delete-1".into());
    rig.click_id("change-0".into());
    rig.type_into("title", "!");
    rig.send(vec![Message::CloseRequested]);
    assert!(rig.shows(ASKS));
    rig.click_id("ask-save".into());
    assert_eq!(rig.saved_titles("kate"), ["Undo!"], "with the open form");
    assert_eq!(rig.effects, [Effect::Apply], "odial reads it before the window goes");
    rig.send(vec![Message::Applied(Ok(true))]);
    assert_eq!(rig.effects, [Effect::Apply, Effect::Close]);
}

#[test]
fn the_window_stays_if_something_cannot_be_saved() {
    // A form that lacks something, one where nothing was entered, and a file that has changed.
    let mut rig = Rig::new(KATE);
    rig.click("Add function");
    rig.click("Own function");
    rig.type_into("title", "Font");
    rig.send(vec![Message::CloseRequested, Message::SaveAndClose]);
    assert!(!rig.shows(ASKS) && rig.shows("Add to menu") && rig.window.notice().is_some());
    assert_eq!((rig.file().unwrap().as_str(), rig.effects.len()), (KATE, 0));

    rig.click("Cancel");
    rig.click_id("delete-0".into());
    rig.click("Add group");
    fs::write(rig.dir.path().join("config.toml"), "# mine\n").unwrap();
    rig.send(vec![Message::CloseRequested, Message::SaveAndClose]);
    assert!(rig.window.notice().unwrap().starts_with("Not saved: "));
    assert!(rig.window.is_changed() && rig.effects.is_empty());

    let mut rig = Rig::new(KATE);
    rig.click_id("delete-0".into());
    rig.send(vec![Message::CloseRequested, Message::SaveAndClose]);
    rig.send(vec![Message::Applied(Err("no bus".into()))]);
    assert_eq!(rig.effects, [Effect::Apply], "the reason would be gone with the window");
    assert!(rig.window.notice().unwrap().contains("no bus"));
    rig.send(vec![Message::Applied(Ok(true))]);
    assert_eq!(rig.effects, [Effect::Apply], "that was about something else");
}

#[test]
fn nothing_else_reacts_while_the_window_asks() {
    let mut rig = Rig::new(KATE);
    rig.click("Kate");
    rig.click_id("change-0".into());
    rig.type_into("title", "!");
    rig.click_id("record-right".into());
    rig.send(vec![Message::CloseRequested]);
    assert!(rig.window.is_asking() && !rig.window.is_recording());
    rig.send(vec![
        Message::Title("x".into()),
        recalled(config::Menu::Others),
        Message::Cancel,
        Message::Save,
    ]);
    assert!(rig.window.is_asking() && rig.effects.is_empty());
    rig.click_id("ask-cancel".into());
    assert!(!rig.shows(ASKS) && rig.shows("Keep changes"));
    rig.finish();
    assert!(rig.shows("Undo!"));
}

#[test]
fn only_the_last_answer_of_odial_closes_the_window() {
    let mut rig = Rig::new(KATE);
    rig.click("Kate");
    rig.click_id("down-0".into());
    rig.click("Save");
    rig.click_id("down-0".into());
    rig.send(vec![Message::CloseRequested, Message::SaveAndClose]);
    rig.send(vec![Message::Applied(Err("busy".into()))]);
    assert_eq!(rig.effects, [Effect::Apply, Effect::Apply], "that was the first one");
    assert_eq!(rig.window.notice(), Some("Saved."));
    rig.send(vec![Message::Applied(Ok(true))]);
    assert_eq!(rig.effects.last(), Some(&Effect::Close));
}

#[test]
fn nothing_of_the_page_reaches_over_the_question() {
    let mut rig = Rig::new(KATE);
    rig.click("Kate");
    rig.click_id("change-0".into());
    rig.type_into("title", "!");
    let mut screen = Screen::new();
    let place =
        rig.ui().find(selector::id("kind-right")).unwrap().visible_bounds().unwrap().center();
    let entry = place + iced::Vector::new(0.0, 45.0);
    let is_list = |hit: &[Message]| matches!(hit, [Message::ActionKind(..)]);
    screen.click(&rig, place);
    assert!(is_list(&screen.click(&rig, entry)), "the list of actions is open");
    screen.click(&rig, place);
    assert_eq!(rig.window.update(Message::CloseRequested), Some(Effect::Ask));
    assert!(!is_list(&screen.click(&rig, entry)));
}

#[test]
fn closing_with_a_wrong_time_asks_and_goes_back_to_it() {
    let mut rig = Rig::new("");
    rig.click(DIAL_PAGE);
    rig.enter_seconds("");
    rig.send(vec![Message::CloseRequested]);
    assert!(rig.shows(ASKS));
    rig.click_id("ask-save".into());
    assert!(!rig.shows(ASKS) && rig.shows(BAD_TIME) && rig.effects.is_empty());
}

#[test]
fn a_click_on_the_dial_does_not_leave_a_wrong_time() {
    let mut rig = Rig::new(KATE);
    rig.click(DIAL_PAGE);
    rig.enter_seconds("");
    rig.send(vec![recalled(config::Menu::App(0))]);
    assert!(rig.shows(BAD_TIME) && !rig.is_open("Kate"));
}

/// The titles of the menu that the dial shows, as odial finds them.
fn previewed(rig: &mut Rig) -> Vec<String> {
    let Draft { text, menu } = rig.window.draft().unwrap();
    let text = text.unwrap_or_else(|| rig.file().unwrap_or_default());
    let config = Config::parse(&text).unwrap();
    config.profile(menu).functions.iter().map(|function| function.title.clone()).collect()
}

#[test]
fn the_window_opens_on_the_menu_of_the_current_app() {
    let open = |menu| {
        let mut rig = Rig::new(KATE);
        rig.window = Window::new(rig.dir.path().join("config.toml"), vec![]).opened_on(at(menu));
        rig
    };
    assert!(open(config::Menu::App(0)).is_open("kate"));
    assert!(open(config::Menu::Others).is_open("All other apps"));
    let changed = open(config::Menu::App(3));
    assert!(changed.is_open("All other apps"), "it is not in the file");
}

#[test]
fn the_dial_shows_the_chosen_app_and_changes_before_they_are_saved() {
    let mut rig = Rig::new(KATE);
    let all_others = previewed(&mut rig);
    rig.click("Kate");
    let file = Draft { text: None, menu: config::Menu::App(0) };
    assert_eq!(rig.window.draft().unwrap(), file, "nothing has changed");
    rig.click_id("down-0".into());
    assert_eq!(previewed(&mut rig), ["Terminal", "Undo"]);
    assert_eq!(rig.file().unwrap(), KATE);
    rig.click(DIAL_PAGE);
    assert_eq!(previewed(&mut rig), ["Terminal", "Undo"], "it is still the chosen one");
    rig.click("Apps");
    rig.click("All other apps");
    assert_eq!(previewed(&mut rig), all_others);
    rig.click("Kate");
    rig.click("Save");
    assert!(rig.window.draft().unwrap().text.is_some(), "odial has not read the file yet");
    rig.send(vec![Message::Applied(Ok(true))]);
    assert_eq!(rig.window.draft().unwrap(), file);
}

#[test]
fn what_has_no_functions_yet_is_not_on_the_dial() {
    let mut rig = Rig::new(KATE);
    let all_others = previewed(&mut rig);
    rig.click("Kate");
    rig.click("Add group");
    rig.type_into("title", "More");
    rig.finish();
    assert_eq!(previewed(&mut rig), ["Undo", "Terminal"]);
    rig.send(vec![Message::PickPreset(0)]);
    assert_eq!(previewed(&mut rig), ["Undo", "Terminal", "More"]);

    let mut rig = Rig::new(KATE);
    rig.click("Kate");
    rig.click("Remove app");
    assert_eq!(rig.window.draft().unwrap().text.as_deref(), Some(""), "nothing is left");
    assert_eq!(previewed(&mut rig), all_others);

    // An empty app at the place before the chosen one.
    let mut rig = Rig::new(&format!("{}{KATE}", KATE.replace("kate", "gimp")));
    rig.send(vec![Message::Choose(Menu::App(0)), Message::Delete(0), Message::Delete(0)]);
    assert_eq!(previewed(&mut rig), all_others);
    rig.send(vec![Message::Choose(Menu::App(1)), Message::Delete(0)]);
    assert_eq!(previewed(&mut rig), ["Terminal"]);
    assert!(rig.window.is_changed(), "the window still has the empty one");
}

#[test]
fn a_menu_that_odial_refuses_has_no_draft() {
    let function = "[[default.function]]\ntitle = \"One\"\nclockwise = { scroll = 1 }\n";
    let mut rig = Rig::new(function);
    rig.click_id("delete-0".into());
    assert_eq!(rig.window.draft(), None);
    assert_eq!(Rig::new("mistake").window.draft(), None);
}

#[test]
fn a_click_on_the_dial_changes_to_the_menu_of_the_current_app() {
    let gimp = KATE.replace("kate", "gimp").replace("Undo", "Zoom");
    let mut rig = Rig::new(&format!("{KATE}{gimp}"));
    let recall = |rig: &mut Rig, menu| rig.send(vec![recalled(menu)]);
    rig.click("Kate");
    rig.click_id("delete-1".into());
    rig.click(DIAL_PAGE);
    recall(&mut rig, config::Menu::App(0));
    assert!(rig.shows("Style"), "the menu is the same");
    recall(&mut rig, config::Menu::App(1));
    assert!(rig.is_open("gimp") && rig.shows("Zoom"));
    assert!(rig.window.is_changed(), "the other menu keeps its change");

    rig.click_id("change-0".into());
    rig.type_into("title", "x");
    recall(&mut rig, config::Menu::Others);
    assert!(rig.shows("Choose Keep changes or Cancel first."));
    rig.click("Cancel");
    recall(&mut rig, config::Menu::Others);
    assert!(rig.is_open("All other apps"));

    // odial does not know an app without functions.
    rig.send(vec![Message::Choose(Menu::App(0)), Message::Delete(0)]);
    recall(&mut rig, config::Menu::App(0));
    assert!(rig.is_open("gimp"));
}

#[test]
fn a_click_on_the_dial_leaves_an_open_form_alone() {
    let mut rig = Rig::new(KATE);
    rig.click("Add function");
    rig.click("Own function");
    rig.click_id("record-right".into());
    rig.send(vec![recalled(config::Menu::App(0))]);
    assert!(rig.window.is_recording() && rig.shows("Choose Add to menu or Cancel first."));
    rig.click("Cancel");
    rig.click("Add group");
    rig.send(vec![recalled(config::Menu::App(0))]);
    assert!(rig.shows("New group"));
}

#[test]
fn the_dial_means_the_apps_that_odial_has_got() {
    let [gimp, firefox] = ["gimp", "firefox"].map(|class| KATE.replace("kate", class));
    let normal = "[[default.function]]\ntitle = \"One\"\npress = { command = \"x\" }\n";
    let mut rig = Rig::new(&format!("{normal}{KATE}{gimp}{firefox}"));
    rig.click_id("delete-0".into());
    assert_eq!(rig.window.draft(), None, "odial would refuse it");
    rig.click("Kate");
    rig.click("Remove app");
    rig.send(vec![recalled(config::Menu::App(1))]);
    assert!(rig.is_open("gimp"));

    // odial goes on with the old file and what the window sends.
    let mut rig = Rig::new(&format!("{KATE}{gimp}{firefox}"));
    rig.click("Kate");
    rig.click("Remove app");
    rig.click("Save");
    rig.send(vec![Message::Applied(Ok(false))]);
    assert!(rig.window.draft().unwrap().text.is_some());
}

#[test]
fn many_names_leave_room_for_the_button() {
    let mut rig = Rig::new("");
    rig.click("Add app");
    rig.send((0..3).map(Message::PickApp).collect());
    assert!(rig.shows("Not saved: Firefox, Kate, Visual Studio Code"));
    rig.click("All other apps");
    rig.click_id("delete-0".into());
    assert!(rig.shows("Not saved: Firefox, Kate, Visual Studio Code and 1 more"));
}

#[test]
fn what_is_not_saved_is_marked_and_named() {
    const DOT: &str = "●";
    const MARK: &str = "Not saved";
    let mut rig = Rig::new(KATE);
    rig.click("Kate");
    assert!(!rig.shows(DOT) && !rig.shows(MARK));

    rig.click_id("down-0".into());
    assert!(rig.shows(DOT) && rig.shows("Not saved: Kate"));
    assert!(!rig.shows(MARK), "no function has changed");
    rig.click_id("up-1".into());
    assert!(!rig.shows(DOT), "it is as before");

    rig.click_id("change-0".into());
    rig.type_into("title", "!");
    rig.finish();
    assert!(rig.shows(MARK) && rig.shows("Not saved: Kate"));
    rig.click(DIAL_PAGE);
    assert!(rig.shows(DOT), "at the tab");
    rig.click("Dusk");
    assert!(rig.shows(DOT), "only the style was saved");
    rig.click("Apps");
    rig.click("All other apps");
    assert!(!rig.shows(MARK));
    rig.click_id("delete-0".into());
    assert!(rig.shows("Not saved: Kate, all other apps"));
    rig.click("Save");
    assert!(!rig.shows(DOT) && rig.shows("Saved."));

    rig.click("Kate");
    rig.click("Remove app");
    assert!(rig.shows("Not saved: Kate (removed)") && rig.shows(DOT));
    rig.click("Save");
    rig.click("All other apps");
    rig.click_id("delete-0".into());
    assert!(rig.shows("Not saved: all other apps"), "older news is gone");
}

#[test]
fn a_changed_group_and_its_new_functions_are_marked() {
    let mut rig = Rig::new(KATE);
    rig.click("Kate");
    rig.click("Add group");
    rig.type_into("title", "More");
    rig.finish();
    rig.send(vec![Message::PickPreset(0), Message::Save]);
    assert!(!rig.shows("Not saved"));
    rig.send(vec![Message::PickPreset(1)]);
    assert!(rig.shows("Not saved"));
    rig.click("Back");
    assert!(rig.shows("Not saved"));
}

#[test]
fn the_picture_can_be_off_for_an_app() {
    let mut rig = Rig::new(KATE);
    let label = "Show the dial on the screen for this app";
    assert!(!rig.shows(label), "the page for the dial has the one for all others");
    rig.click("Kate");
    rig.click_id("show-app".into());
    assert!(rig.shows("Not saved: Kate"));
    let draft = rig.window.draft().unwrap().text.unwrap();
    assert!(!Config::parse(&draft).unwrap().apps[0].profile.show, "the dial goes at once");
    rig.click_id("show-app".into());
    assert!(!rig.window.is_changed());
    rig.click_id("show-app".into());
    rig.click("Save");
    let saved = Config::parse(&rig.file().unwrap()).unwrap();
    assert!(!saved.apps[0].profile.show && saved.default.show);

    let mut rig = Rig::new(&format!("[display]\nshow = false\n{KATE}"));
    rig.click("Kate");
    rig.click_id("show-app".into());
    assert!(!rig.window.is_changed(), "it is off for all apps");
}

/// Only Windows has a dial of its own.
const HAS_OWN_DIAL: bool = cfg!(target_os = "windows");
const NO_DIAL_NOTE: &str = "odial does nothing in this app. Turning the ring scrolls or does what the \
                            app uses it for, and holding the centre opens the round menu of \
                            Windows. Without the touchpad driver of ASUS, odial keeps the dial.";

fn own_dial_note() -> String {
    format!("{NO_DIAL_NOTE} The functions of the app come back when you switch this off.")
}

fn has_id(rig: &Rig, id: &'static str) -> bool {
    rig.ui().find(selector::id(id)).is_ok()
}

#[test]
fn an_app_can_have_the_dial_of_windows() {
    let mut rig = Rig::new(KATE);
    assert!(!has_id(&rig, "windows-dial"), "not for all others");
    rig.click("Kate");
    assert_eq!(has_id(&rig, "windows-dial"), HAS_OWN_DIAL);
    if !HAS_OWN_DIAL {
        return;
    }
    assert!(!rig.shows(&own_dial_note()));
    rig.click_id("windows-dial".into());
    assert!(rig.shows(&own_dial_note()) && rig.shows("Not saved: Kate"));
    let draft = rig.window.draft().unwrap().text.unwrap();
    assert!(Config::parse(&draft).unwrap().apps[0].profile.windows_dial, "it can be tried");

    // Nothing else makes sense there.
    for text in ["Undo", "Terminal", "Add function", "Add group", RESET] {
        assert!(!rig.shows(text), "{text}");
    }
    assert!(!has_id(&rig, "show-app") && rig.shows("Remove app"));
    rig.click("Save");
    let saved = Config::parse(&rig.file().unwrap()).unwrap();
    assert!(saved.apps[0].profile.windows_dial && !saved.default.windows_dial);
    assert_eq!(rig.saved_titles("kate"), ["Undo", "Terminal"]);
    rig.click("All other apps");
    assert!(rig.shows("Volume") && rig.shows("Add function"));
    let mut firefox = Rig::new(&KATE.replace("kate", "firefox"));
    firefox.click("Firefox");
    assert!(firefox.shows(RESET), "it has a ready-made menu");
    firefox.click_id("windows-dial".into());
    assert!(!firefox.shows(RESET));

    rig.click("Kate");
    rig.click_id("windows-dial".into());
    assert!(!rig.shows(&own_dial_note()) && rig.shows("Undo") && has_id(&rig, "show-app"));
    rig.click("Save");
    // It was in the file, so it stays there, as `show` does.
    let off = "match = [\"kate\"]\nwindows_dial = false\n";
    assert_eq!(rig.file().unwrap(), KATE.replace("match = [\"kate\"]\n", off));
}

/// Also on Linux, where nobody can see it.
#[test]
fn the_dial_of_windows_stays_in_the_file() {
    let file = KATE.replace("match = [\"kate\"]\n", "match = [\"kate\"]\nwindows_dial = true\n");
    let mut rig = Rig::new(&file);
    rig.click("Kate");
    assert_eq!(rig.shows(&own_dial_note()), HAS_OWN_DIAL);
    for id in ["show-app", "change-0"] {
        assert_eq!(has_id(&rig, id), !HAS_OWN_DIAL, "on Linux, the dial uses them");
    }
    let switch = |rig: &mut Rig| {
        if HAS_OWN_DIAL {
            rig.click_id("windows-dial".into());
        }
    };
    switch(&mut rig);
    rig.click_id("change-0".into());
    rig.type_into("title", "x");
    rig.finish();
    switch(&mut rig);
    rig.click("Save");
    assert_eq!(rig.file().unwrap(), file.replace("\"Undo\"", "\"Undox\""));
}

#[test]
fn an_app_with_the_dial_of_windows_is_saved_without_functions() {
    const PAINT: &str = "[[app]]\nmatch = [\"paint\"]\nwindows_dial = true\n";
    let mut rig = Rig::new(PAINT);
    rig.click_id("delete-0".into());
    rig.click("Save");
    assert_eq!(rig.window.notice(), Some("Saved."), "also on Linux");
    if !HAS_OWN_DIAL {
        return;
    }
    let mut rig = Rig::new("");
    rig.click("Add app");
    rig.click("Kate");
    rig.click("Kate");
    rig.click_id("windows-dial".into());
    assert!(rig.shows(NO_DIAL_NOTE) && !rig.shows(&own_dial_note()), "there are none");
    assert!(!rig.shows("No functions yet."));
    rig.click("Save");
    assert_eq!(rig.window.notice(), Some("Saved."));
    let saved = rig.file().unwrap();
    assert!(saved.contains("windows_dial = true") && !saved.contains("function"), "{saved}");
    rig.click_id("windows-dial".into());
    rig.click("Save");
    assert!(rig.window.notice().unwrap().contains("Kate has no functions"));
    assert_eq!(rig.file().unwrap(), saved);
}

#[test]
fn a_group_that_nobody_can_see_does_not_keep_anyone_from_saving() {
    if !HAS_OWN_DIAL {
        return;
    }
    let mut rig = Rig::new(KATE);
    rig.click("Kate");
    rig.send(vec![Message::AddGroup, Message::Title("Empty".into()), Message::Done]);
    rig.click("Back");
    rig.click_id("windows-dial".into());
    rig.click("Save");
    assert_eq!(rig.window.notice(), Some("Saved."));
    assert_eq!(rig.saved_titles("kate"), ["Undo", "Terminal"]);
}

#[test]
fn a_mistake_that_nobody_can_see_is_explained() {
    const HOW: &str =
        "To see the functions of the app, switch off \"Use the Windows dial in this app\".";
    if !HAS_OWN_DIAL {
        return;
    }
    let mut rig = Rig::new(KATE);
    rig.click("Kate");
    for _ in 0..2 {
        rig.send(vec![Message::AddFunction, Message::PickPreset(3)]);
    }
    rig.click("Save");
    let reason = rig.window.notice().unwrap().to_owned();
    assert!(reason.starts_with("Not saved: app \"kate\" has two functions"), "{reason}");
    assert!(!reason.contains(HOW), "they are on the page");
    rig.click_id("windows-dial".into());
    rig.click("Save");
    assert_eq!(rig.window.notice(), Some(format!("{reason}. {HOW}").as_str()));
    assert_eq!(rig.file().unwrap(), KATE);

    // That is not said if the mistake is in an app that is not left to Windows.
    let left = "match = [\"firefox\"]\nwindows_dial = true\n";
    let mut two = Rig::new(&(KATE.to_owned() + &KATE.replace("match = [\"kate\"]\n", left)));
    two.click("Kate");
    for _ in 0..2 {
        two.send(vec![Message::AddFunction, Message::PickPreset(3)]);
    }
    two.click("Save");
    assert_eq!(two.window.notice(), Some(reason.as_str()));

    // Nor if the window finds another mistake first.
    rig.click("Add app");
    rig.click("Visual Studio Code");
    rig.click("Visual Studio Code");
    while has_id(&rig, "delete-0") {
        rig.click_id("delete-0".into());
    }
    rig.click("Save");
    let other = "Not saved: Visual Studio Code has no functions. Add one, or remove the app.";
    assert_eq!(rig.window.notice(), Some(other));
}

#[test]
fn the_dial_of_windows_is_only_chosen_on_the_page_of_the_app() {
    let mut rig = Rig::new(KATE);
    rig.send(vec![Message::WindowsDial(0, true)]);
    assert!(!rig.window.is_changed(), "another page is open");
    rig.click("Kate");
    rig.send(vec![Message::AddGroup, Message::WindowsDial(0, true)]);
    rig.click("Cancel");
    assert!(!rig.window.is_changed(), "the group would not be seen");
}

// Renaming an app

const NAMED: &str = "Only this window shows the name. Save makes it permanent.";

#[test]
fn an_app_is_renamed() {
    let mut rig = Rig::new(KATE);
    assert!(!rig.shows("Rename"), "these are no app");
    rig.click("Kate");
    rig.click("Rename");
    assert!(rig.shows("Rename app") && rig.shows(NAMED) && !rig.shows(USED));
    assert!(rig.shows("Keep changes") && rig.shows("Cancel"));
    rig.finish();
    assert!(rig.is_open("Kate") && !rig.window.is_changed(), "the same name");
    rig.click("Rename");
    rig.type_into("title", "!");
    rig.click("All other apps");
    assert!(rig.shows("Choose Keep changes or Cancel first."));
    rig.click("Cancel");
    assert!(rig.is_open("Kate") && !rig.window.is_changed());

    rig.click("Rename");
    rig.send(vec![Message::Title("  ".into())]);
    rig.finish();
    assert!(rig.shows("Give the app a name."));
    rig.send(vec![Message::Title(" Editor ".into())]);
    rig.finish();
    assert!(rig.is_open("Editor") && rig.shows("Not saved: Editor"));
    assert!(rig.shows("Undo") && !rig.shows("Not saved"), "its functions are the same");
    rig.click("Save");
    let named = "match = [\"kate\"]\nname = \"Editor\"\n";
    assert_eq!(rig.file().unwrap(), KATE.replace("match = [\"kate\"]\n", named));
    rig.click("Remove app");
    assert!(rig.shows("Not saved: Editor (removed)"));
}

#[test]
fn a_name_that_is_the_same_in_the_end_changes_nothing() {
    let mut rig = Rig::new(KATE);
    rig.click("Kate");
    for (name, is_changed) in [("Editor", true), ("Kate", false)] {
        rig.send(vec![Message::Rename, Message::Title(name.into()), Message::Done]);
        assert!(rig.is_open(name));
        assert_eq!(rig.window.is_changed(), is_changed, "{name}");
    }
    let named = "match = [\"kate\"]\nname = \" Editor \"\n";
    let mut rig = Rig::new(&KATE.replace("match = [\"kate\"]\n", named));
    rig.click(" Editor ");
    rig.click("Rename");
    rig.finish();
    assert!(!rig.window.is_changed());
}

#[test]
fn a_click_on_the_dial_finds_the_right_one_of_two_entries() {
    let named = |name| {
        KATE.replace("match = [\"kate\"]\n", &format!("match = [\"kate\"]\nname = \"{name}\"\n"))
    };
    let mut rig = Rig::new(&(named("One") + &named("Two")));
    rig.send(vec![recalled(config::Menu::App(1))]);
    assert!(rig.is_open("Two"));
}

/// odial still has the last menus that it did not refuse, with the name of before.
#[test]
fn a_click_on_the_dial_finds_an_app_with_a_new_name() {
    let mut rig = Rig::new(KATE);
    rig.click("Kate");
    for _ in 0..2 {
        rig.send(vec![Message::AddFunction, Message::PickPreset(3)]);
    }
    rig.send(vec![Message::Rename, Message::Title("Editor".into()), Message::Done]);
    assert!(rig.window.draft().is_none());
    rig.click("All other apps");
    rig.send(vec![recalled(config::Menu::App(0))]);
    assert!(rig.is_open("Editor"));
}

#[test]
fn a_name_can_be_read_in_a_small_window() {
    let firefox = |name: &str| {
        let named = format!("match = [\"firefox\"]\nname = \"{name}\"\n");
        let mut rig = Rig::new(&KATE.replace("match = [\"kate\"]\n", &named));
        rig.send(vec![Message::Choose(Menu::App(0))]);
        rig
    };
    // As the window opens, and as small as it can be.
    let sizes = [(860.0, 620.0), (640.0, 400.0)];
    let place = |rig: &Rig, (width, height), id: &'static str| {
        let size = iced::Size::new(width, height);
        let mut ui = Simulator::with_size(Settings::default(), size, rig.window.view());
        ui.find(selector::id(id)).unwrap().bounds()
    };
    let rig = firefox("Firefox");
    let line = place(&rig, sizes[0], "menu-name");
    let buttons = place(&rig, sizes[0], "menu-buttons");
    assert!(buttons.y < line.y + line.height && buttons.x > line.x + 100.0, "beside it");
    for name in ["Firefox".to_owned(), "W".repeat(60)] {
        let rig = firefox(&name);
        let title = place(&rig, sizes[1], "menu-name");
        let buttons = place(&rig, sizes[1], "menu-buttons");
        assert!(title.width > 300.0 && title.y + title.height <= buttons.y, "{title:?}");
        assert!(buttons.x + buttons.width <= sizes[1].0, "{buttons:?}");
        assert_eq!(title.height < line.height * 1.2, name == "Firefox", "all of it: {title:?}");
    }
}

#[test]
fn the_suggested_name_is_that_of_the_program() {
    let program = if cfg!(target_os = "windows") { r"C:\x\blender.exe" } else { "/x/blender" };
    let mut rig = Rig::new(KATE);
    let title = "(Unsaved) — Blender 5.3.1";
    recall(&mut rig, used("blender", program, title));
    assert!(rig.shows("Name"), "what the field is for");
    let comment = "The title of its window is \"(Unsaved) — Blender 5.3.1\".";
    assert!(rig.shows(comment));
    rig.click_id("add-add".into());
    assert!(rig.is_open("Blender") && !rig.shows(comment));

    let mut rig = Rig::new(KATE);
    recall(&mut rig, game());
    assert!(!rig.shows("The title of its window is \"Blue Estate\"."), "the field has it already");

    let mut rig = Rig::new(KATE);
    recall(&mut rig, used("blender", program, &format!("{} - Blender", "W".repeat(1000))));
    assert!(rig.shows(&format!("The title of its window is \"{}…\".", "W".repeat(200))));
    let size = iced::Size::new(640.0, 400.0);
    let mut ui = Simulator::with_size(Settings::default(), size, rig.window.view());
    let add = ui.find(selector::id("add-add")).unwrap().bounds();
    assert!(add.height > 20.0 && add.y + add.height < size.height, "{add:?}");
}

#[test]
fn a_menu_has_a_title_and_a_comment() {
    const OF_APP: &str = "The dial has this menu while the app is active.";
    const OF_OTHERS: &str = "The dial has this menu in every app that is not in the list.";
    let mut rig = Rig::new(KATE);
    assert!(rig.is_open("All other apps") && rig.shows(OF_OTHERS) && !rig.shows(OF_APP));
    rig.click("Kate");
    assert!(rig.is_open("Kate") && rig.shows(OF_APP) && !rig.shows(OF_OTHERS));
    if HAS_OWN_DIAL {
        rig.click_id("windows-dial".into());
        assert!(rig.is_open("Kate") && !rig.shows(OF_APP), "it has another one");
        rig.click_id("windows-dial".into());
    }
    rig.send(vec![Message::AddGroup, Message::Title("Views".into()), Message::Done]);
    assert!(rig.is_open("Views") && rig.shows("A group in the menu for Kate"));
    assert!(!rig.shows(OF_APP) && !rig.shows(OF_OTHERS));
}

#[test]
fn the_picture_can_be_off_for_a_function() {
    const TWO: &str = "[[app]]\nmatch = [\"kate\"]\n[[app.function]]\ntitle = \"A\"\n\
                       clockwise = { scroll = 1 }\n[[app.function]]\ntitle = \"B\"\n\
                       clockwise = { scroll = 2 }\n";
    let shown = |rig: &Rig| -> Vec<bool> {
        let config = Config::parse(&rig.file().unwrap()).unwrap();
        config.apps[0].profile.functions.iter().map(|function| function.is_shown()).collect()
    };
    let mut rig = Rig::new(TWO);
    rig.click("Kate");
    rig.click_id("change-1".into());
    assert!(!rig.window.is_changed());
    rig.click_id("show-function".into());
    assert!(rig.window.is_changed());
    rig.finish();
    rig.click("Save");
    assert_eq!(shown(&rig), [true, false]);
    rig.click_id("change-1".into());
    rig.click_id("show-function".into());
    rig.finish();
    rig.click("Save");
    assert_eq!(rig.file().unwrap(), TWO);

    // What is in the file stays there.
    let file = format!("{TWO}show = true\n");
    let mut rig = Rig::new(&file);
    rig.click("Kate");
    rig.click_id("change-1".into());
    rig.type_into("title", "s");
    rig.finish();
    rig.click("Save");
    assert_eq!(rig.file().unwrap(), file.replace("\"B\"", "\"Bs\""));
}

#[test]
fn the_picture_of_a_function_follows_the_app_and_all_apps() {
    for file in [
        format!("[display]\nshow = false\n{KATE}"),
        KATE.replace("[[app]]\n", "[[app]]\nshow = false\n"),
    ] {
        let mut rig = Rig::new(&file);
        rig.click("Kate");
        rig.click_id("change-0".into());
        rig.click_id("show-function".into());
        assert!(!rig.window.is_changed(), "{file}");
    }
    // In a group of such an app, too.
    for (app, is_usable) in [("[[app]]\n", true), ("[[app]]\nshow = false\n", false)] {
        let group = GROUP.replace("[[app]]\n", app);
        let mut rig = Rig::new(
            &group.replace("press = { command = \"konsole\" }", "clockwise = { scroll = 1 }"),
        );
        rig.click("Kate");
        rig.click_id("change-1".into());
        rig.click_id("change-0".into());
        rig.click_id("show-function".into());
        assert_eq!(rig.window.is_changed(), is_usable);
    }
}

#[test]
fn a_function_for_pressing_has_no_picture_to_switch_off() {
    let mut rig = Rig::new(KATE);
    rig.click("Kate");
    rig.click_id("change-0".into());
    let has_switch = |rig: &Rig| rig.ui().find(selector::id("show-function")).is_ok();
    assert!(has_switch(&rig));
    rig.click_id("for-pressing".into());
    assert!(!has_switch(&rig));
}

// The current app

const ADDS: &str = "Add a menu for this app?";

fn used(class: &str, executable: &str, title: &str) -> Current {
    let (class, executable, title) = (class.into(), executable.into(), title.into());
    Current { menu: config::Menu::Others, window: ActiveWindow { class, executable, title } }
}

/// The class of the game, and what it is saved as.
#[cfg(target_os = "linux")]
const GAME: (&str, &str) = ("steam_app_123", "steam_app_123");
#[cfg(target_os = "windows")]
const GAME: (&str, &str) = ("BEGame", "=BEGame");

fn game() -> Current {
    let program = if cfg!(target_os = "windows") {
        r"C:\Games\Blue Estate\BEGame.exe"
    } else {
        "/x/wine64-preloader"
    };
    used(GAME.0, program, "Blue Estate")
}

fn recall(rig: &mut Rig, current: Current) {
    rig.send(vec![Message::Recalled(current)]);
}

#[test]
fn the_window_asks_to_add_the_app_used_last() {
    let mut rig = Rig::new(KATE);
    assert!(!rig.shows(ADDS), "odial has not told any");
    rig.window = Window::new(rig.dir.path().join("config.toml"), vec![]).opened_on(game());
    assert!(rig.shows(ADDS) && rig.is_open("All other apps"));
    rig.click_id("add-add".into());
    assert!(!rig.shows(ADDS));
    assert!(rig.is_open("Blue Estate") && rig.shows("No functions yet."));
    rig.send(vec![Message::PickPreset(0)]);
    assert!(rig.shows("Not saved: Blue Estate"));
    rig.click("Save");
    let entry = format!("name = \"Blue Estate\"\nmatch = [\"{}\"]", GAME.1);
    assert!(rig.file().unwrap().contains(&entry));
    assert_eq!(rig.saved_titles(GAME.0).len(), 1);
    recall(&mut rig, game());
    assert!(!rig.shows(ADDS), "it has a menu");
    rig.click("Remove app");
    assert!(!rig.shows(ADDS), "only after a click on the dial");
    recall(&mut rig, game());
    assert!(rig.shows(ADDS), "it has none again");
}

#[test]
fn an_app_does_not_have_to_be_added() {
    let mut rig = Rig::new(KATE);
    recall(&mut rig, game());
    rig.type_into("app-name", "!");
    assert!(!rig.window.is_changed());
    rig.click_id("add-not-now".into());
    assert!(!rig.shows(ADDS) && !rig.window.is_changed());
    assert!(rig.is_open("All other apps"));
    recall(&mut rig, game());
    assert!(rig.shows(ADDS), "it asks again");
    rig.effects.clear();
    rig.send(vec![Message::CloseRequested]);
    assert_eq!(rig.effects, [Effect::Close], "nothing to lose");
}

#[test]
fn the_name_of_the_app_can_be_another_one() {
    let mut rig = Rig::new("");
    recall(&mut rig, used("krita", "", "Untitled"));
    rig.send(vec![Message::AppName("  ".into())]);
    rig.click_id("add-add".into());
    rig.send(vec![Message::AddCurrent]);
    assert!(rig.shows(ADDS) && !rig.window.is_changed(), "it needs a name");
    rig.send(vec![Message::AppName(" Drawing ".into())]);
    // The same app, which has another title by now.
    recall(&mut rig, used("krita", "", "Untitled *"));
    rig.click_id("add-add".into());
    assert!(rig.is_open("Drawing"));
    rig.send(vec![Message::PickPreset(0), Message::Save]);
    assert_eq!(rig.saved_titles("krita").len(), 1);
    assert!(rig.file().unwrap().contains("name = \"Drawing\""));

    let mut rig = Rig::new("");
    recall(&mut rig, used("krita", "", "Untitled"));
    recall(&mut rig, game());
    rig.click_id("add-add".into());
    assert!(rig.is_open("Blue Estate"), "it is about the last one");
}

#[test]
fn an_installed_app_is_added_as_from_the_search() {
    let mut searched = Rig::new("");
    searched.send(vec![Message::PickApp(0), Message::Save]);
    let mut rig = Rig::new("");
    recall(&mut rig, used("Firefox", "/usr/lib/firefox", "News"));
    assert!(rig.shows("Firefox") && rig.shows("It has no menu of its own yet."));
    assert!(rig.ui().find(selector::id("app-name")).is_err());
    assert!(!rig.shows("The title of its window is \"News\"."), "it is not where the name is from");
    rig.click_id("add-add".into());
    assert!(rig.is_open("Firefox") && rig.shows("Switch tab"));
    rig.send(vec![Message::AddCurrent]);
    rig.click("Save");
    assert_eq!(rig.file(), searched.file());

    // Only the whole class is the program.
    let mut rig = Rig::new("");
    recall(&mut rig, used("code vein", "", "CODE VEIN"));
    assert!(rig.ui().find(selector::id("app-name")).is_ok());
}

#[test]
fn some_windows_are_not_asked_about() {
    // On Windows, the desktop has no class.
    let of_kde = if cfg!(target_os = "linux") {
        &[("plasmashell", "Desktop"), ("org.kde.plasmashell", "Desktop settings")][..]
    } else {
        &[]
    };
    for (class, title) in [("", "Mystery"), ("org.kde.kate", "")].iter().chain(of_kde) {
        let mut rig = Rig::new(KATE);
        recall(&mut rig, used(class, "", title));
        assert!(!rig.shows(ADDS), "{class}");
    }
    // By the title.
    let mut rig = Rig::new(&KATE.replace("match", "title"));
    recall(&mut rig, used("viewer", "", "About Kate"));
    assert!(!rig.shows(ADDS), "it has a menu");

    let mut rig = Rig::new("");
    recall(&mut rig, used("", "/games/mystery", ""));
    rig.click_id("add-add".into());
    assert!(rig.is_open("mystery"));
    rig.send(vec![Message::PickPreset(0), Message::Save]);
    let pattern = if cfg!(target_os = "windows") { "=mystery" } else { "/games/mystery" };
    assert!(rig.file().unwrap().contains(&format!("match = [\"{pattern}\"]")));
}

#[test]
fn nothing_else_reacts_while_the_window_asks_to_add() {
    let mut rig = Rig::new(KATE);
    recall(&mut rig, game());
    assert!(rig.window.is_adding());
    assert_eq!(rig.window.draft().unwrap().menu, config::Menu::Others);
    rig.send(vec![Message::Choose(Menu::App(0)), Message::Delete(0), Message::AddFunction]);
    rig.click_id("add-not-now".into());
    assert!(!rig.window.is_adding() && !rig.window.is_changed());
    assert!(rig.is_open("All other apps") && rig.shows("Add function"));

    // The question about unsaved changes comes first.
    rig.click_id("delete-0".into());
    recall(&mut rig, game());
    rig.send(vec![Message::CloseRequested]);
    assert!(rig.shows(ASKS) && !rig.shows(ADDS) && !rig.window.is_adding());
    rig.click_id("ask-cancel".into());
    assert!(rig.shows(ADDS));
    // An app with a menu needs no question.
    recall(&mut rig, at(config::Menu::App(0)));
    assert!(rig.is_open("Kate") && !rig.shows(ADDS));
}

#[test]
fn a_name_in_the_file_is_shown() {
    let mut rig = Rig::new(&KATE.replace("[[app]]\n", "[[app]]\nname = \"My editor\"\n"));
    rig.click("My editor");
    assert!(rig.is_open("My editor") && !rig.shows("Kate"));
}

#[test]
fn the_page_behind_the_question_is_the_menu_for_all_others() {
    for page in ["Add app", DIAL_PAGE] {
        let mut rig = Rig::new(KATE);
        rig.click(page);
        recall(&mut rig, used("", "", ""));
        assert!(!rig.is_open("All other apps"), "{page}: nothing to ask");
        recall(&mut rig, game());
        assert!(rig.shows(ADDS) && rig.is_open("All other apps"), "{page}");
    }
    let mut rig =
        Rig::new(&GROUP.replace("[[app]]\nmatch = [\"kate\"]\n", "").replace("app.", "default."));
    rig.send(vec![Message::Choose(Menu::Normal.group(1))]);
    recall(&mut rig, game());
    assert!(rig.shows(ADDS));
    rig.click_id("add-not-now".into());
    assert!(rig.shows("A group in the menu for all other apps"));
}

#[test]
fn a_form_is_finished_before_the_window_asks() {
    let mut rig = Rig::new(KATE);
    rig.click("Add group");
    recall(&mut rig, game());
    assert!(rig.shows("New group") && !rig.shows(ADDS));
    assert!(rig.shows("Choose Add to menu or Cancel first."));

    let mut rig = Rig::new(KATE);
    rig.click(DIAL_PAGE);
    rig.send(vec![Message::Seconds("x".into())]);
    recall(&mut rig, game());
    assert!(!rig.shows(ADDS) && rig.shows("Style"));
}

#[test]
fn an_added_app_without_functions_keeps_its_page() {
    let mut rig = Rig::new("");
    recall(&mut rig, game());
    rig.click_id("add-add".into());
    // odial does not know it yet.
    recall(&mut rig, game());
    assert!(rig.is_open("Blue Estate") && !rig.shows(ADDS));
    rig.click("All other apps");
    recall(&mut rig, game());
    assert!(rig.is_open("Blue Estate"));
}

#[test]
fn saving_and_closing_is_no_answer_to_whether_to_add() {
    let mut rig = Rig::new(KATE);
    rig.click_id("delete-0".into());
    recall(&mut rig, game());
    rig.send(vec![Message::CloseRequested, Message::SaveAndClose]);
    assert!(!rig.window.is_adding());
    rig.send(vec![Message::AddCurrent, Message::Applied(Ok(true))]);
    assert_eq!(rig.effects, [Effect::Apply, Effect::Close]);

    // The reason is not behind a dialog.
    let mut rig = Rig::new(KATE);
    rig.click_id("delete-0".into());
    recall(&mut rig, game());
    fs::write(rig.dir.path().join("config.toml"), "# mine\n").unwrap();
    rig.send(vec![Message::CloseRequested, Message::SaveAndClose]);
    assert!(!rig.shows(ADDS) && rig.window.notice().unwrap().starts_with("Not saved"));
}

#[test]
fn the_dial_does_not_ask_during_the_question_about_changes() {
    let mut rig = Rig::new(KATE);
    rig.click("Kate");
    rig.click_id("delete-0".into());
    rig.send(vec![Message::CloseRequested]);
    recall(&mut rig, game());
    rig.click_id("ask-cancel".into());
    assert!(rig.is_open("Kate") && !rig.shows(ADDS));
    recall(&mut rig, game());
    assert!(rig.is_open("All other apps") && rig.shows(ADDS));
}

#[test]
fn a_name_that_was_not_entered_follows_the_title() {
    let mut rig = Rig::new("");
    recall(&mut rig, used("steam_app_123", "", "Loading"));
    recall(&mut rig, game());
    rig.click_id("add-add".into());
    assert!(rig.is_open("Blue Estate"));
}

#[test]
fn the_page_behind_the_question_gets_no_keys() {
    let mut rig = Rig::new(KATE);
    rig.click("Add app");
    assert_eq!(rig.window.update(Message::Recalled(game())), Some(Effect::Ask));
}

#[test]
fn settings_of_a_later_version_are_named() {
    let mut rig = Rig::new("[display]\nstyle = \"neon\"\n");
    let note = "Not known to this version of odial, so without effect";
    assert!(rig.shows(note) && rig.shows("line 2: the style `neon` is not known"));
    rig.click("Dial on the screen");
    assert!(rig.shows(note));
    rig.click("Light");
    assert_eq!(rig.file().unwrap(), "[display]\nstyle = \"light\"\n");
    assert!(!rig.shows(note));
    assert!(!Rig::new(KATE).shows(note));

    let many: String = (1..6).map(|number| format!("new{number} = 1\n")).collect();
    let rig = Rig::new(&many);
    assert!(rig.shows("line 3: `new3` is not known") && !rig.shows("line 4: `new4` is not known"));
    assert!(rig.shows("and 2 more"));
}

#[test]
fn what_a_later_version_wrote_does_not_keep_anyone_from_saving() {
    let later = include_str!("../../tests/configs/later.toml");
    // An application and a group can have something else than functions there.
    let file = format!(
        "{later}\n[[app]]\nmatch = [\"spinner\"]\nspinner = 1\n\n[[default.function]]\ntitle = \"Ring\"\nfunction = []\nspinner = 1\n"
    );
    let mut rig = Rig::new(&file);
    rig.click_id("delete-0".into());
    rig.click("Save");
    assert_eq!(rig.window.notice(), Some("Saved."), "{:?}", rig.window.notice());
    assert!(rig.window.draft().is_none_or(|draft| draft.text.is_some()));
    let saved = rig.file().unwrap();
    assert!(
        !saved.contains("Undo") && saved.contains("desktop_file") && saved.contains("spinner = 1")
    );

    // One that becomes empty here is still a mistake.
    let mut rig = Rig::new(KATE);
    rig.click("Kate");
    while rig.shows("Delete") {
        rig.click_id("delete-0".into());
    }
    rig.click("Save");
    assert!(rig.window.notice().unwrap().contains("no functions"));
}

#[test]
fn an_app_without_functions_of_a_later_version_does_not_shift_the_others() {
    let function =
        |title| format!("[[app.function]]\ntitle = \"{title}\"\npress = {{ scroll = 1 }}\n");
    let file = format!(
        "[[app]]\nmatch = [\"spinner\"]\nspinner = 1\n[[app]]\nmatch = [\"one\"]\n{}[[app]]\nmatch = [\"two\"]\n{}",
        function("One"),
        function("Two")
    );
    // What odial shows for a draft
    let shown = |rig: &mut Rig| {
        let draft = rig.window.draft().unwrap();
        let text = draft.text.unwrap_or_else(|| rig.file().unwrap());
        let config = odial::config::Config::parse(&text).unwrap();
        (draft.menu, config.profile(draft.menu).functions[0].title.clone())
    };
    let mut rig = Rig::new(&file);
    rig.click("two");
    assert_eq!(shown(&mut rig), (config::Menu::App(2), "Two".into()));
    rig.click_id("delete-0".into());
    rig.click("Add function");
    rig.click("one");
    assert_eq!(shown(&mut rig).1, "One");
    let mut rig = Rig::new(&file);
    rig.window.draft();
    let current = Current { menu: config::Menu::App(1), window: Default::default() };
    rig.window.update(Message::Recalled(current));
    assert!(rig.is_open("one"));
    // Also with a change, and after saving it
    rig.click_id("change-0".into());
    rig.window.update(Message::Title("Other".into()));
    rig.finish();
    assert_eq!(shown(&mut rig), (config::Menu::App(1), "Other".into()));
    rig.click("Save");
    assert_eq!(rig.window.notice(), Some("Saved."));
    assert_eq!(shown(&mut rig), (config::Menu::App(1), "Other".into()));
}

#[test]
fn an_app_without_any_name_is_called_something() {
    let rig = Rig::new("[[app]]\nnew = 1\n");
    assert!(rig.shows("Unknown app"));
}

const LISTED: [(&str, &str); 2] = [("Kate Editor", "org.kde.kate"), ("Krita", "krita")];

#[test]
fn programs_that_are_found_later_give_the_menus_their_names() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config.toml");
    fs::write(&path, KATE).unwrap();
    let mut rig = Rig { window: Window::new(path, Vec::new()), dir, effects: Vec::new() };
    rig.click("kate");
    rig.click_id("delete-0".into());
    rig.click("Add app");
    rig.type_into("search", "kr");
    rig.send(vec![Message::OnlyReadyMade(true)]);
    assert!(!rig.shows("Krita"));

    let program = |(name, class): (&str, &str)| Application {
        name: name.into(),
        classes: vec![class.into()],
    };
    let found = || Message::Programs(LISTED.map(program).into());
    rig.send(vec![found()]);
    assert!(rig.shows("Krita") && rig.shows("Not saved: Kate Editor"));
    assert_eq!(rig.ui().find("Kate Editor").into_iter().count(), 1, "in the list of menus only");
    rig.click("Krita");
    assert!(rig.shows("Added"));
    rig.send(vec![found()]);
    rig.click("Save");
    assert_eq!(rig.saved_titles("krita").len(), 4, "with its ready-made menu");
    assert_eq!(rig.saved_titles("kate"), ["Terminal"]);

    // The question stays, too.
    rig.click("Kate Editor");
    rig.click_id("change-0".into());
    rig.type_into("title", "!");
    rig.send(vec![Message::CloseRequested, found()]);
    assert!(rig.shows(ASKS));
}

#[test]
fn new_colours_keep_everything_that_was_entered() {
    let mut rig = Rig::new(KATE);
    rig.click("Kate");
    rig.click_id("change-0".into());
    rig.type_into("title", "!");
    rig.click_id("record-right".into());
    rig.send(vec![Message::Colours(Colours::BREEZE_DARK)]);
    assert_eq!(rig.window.theme().palette(), Colours::BREEZE_DARK.theme().palette());
    assert!(rig.window.is_recording());
    rig.press_keys(&[Code::ControlLeft, Code::KeyU]);
    rig.send(vec![Message::CloseRequested, Message::Colours(Colours::BREEZE_LIGHT)]);
    assert!(rig.shows(ASKS));
    assert_eq!(rig.window.theme().palette(), Colours::BREEZE_LIGHT.theme().palette());
    rig.send(vec![Message::KeepEditing]);
    rig.finish();
    assert!(rig.shows("Undo!") && rig.shows("Right: Ctrl + U   Left: Ctrl + Z"));
}

#[test]
fn what_keeps_odial_from_working_is_told_on_every_page() {
    const REASON: &str = "odial does not react, because another dial is on.";
    let mut rig = Rig::new("");
    let told = |rig: &Rig| rig.shows(REASON);
    assert!(!told(&rig));
    rig.send(vec![Message::InTheWay(Some(REASON.into()))]);
    assert!(told(&rig));
    rig.click("Dial on the screen");
    assert!(told(&rig));
    rig.click_id("leave".into());
    assert!(told(&rig) && rig.shows("Saved."), "both have room");
    rig.click("Apps");
    rig.click("Add app");
    assert!(told(&rig));
    rig.click("Firefox");
    rig.click("Save");
    // It has saved twice.
    rig.send(vec![Message::Applied(Ok(true)), Message::Applied(Ok(true))]);
    assert!(told(&rig) && rig.shows("Saved. The dial uses it now."));
    rig.send(vec![Message::InTheWay(None)]);
    assert!(!told(&rig) && rig.shows("Saved. The dial uses it now."));

    // With a mistake in the file, there are no pages.
    let mut rig = Rig::new("[settings]\nthreshold = 0\n");
    rig.send(vec![Message::InTheWay(Some(REASON.into()))]);
    let mistake = rig.window.notice().expect("the mistake is told").to_owned();
    assert!(told(&rig) && rig.shows(&mistake));
    rig.send(vec![Message::InTheWay(None)]);
    assert!(!told(&rig) && rig.shows(&mistake));
}

/// The size of a part of the window with this look, whose text has the size of that look.
fn size_of(rig: &Rig, id: &'static str) -> iced::Size {
    let settings = Settings {
        default_text_size: rig.window.colours().sizes().text.into(),
        ..Default::default()
    };
    let size = iced::Size::new(900.0, 900.0);
    let mut ui = Simulator::with_size(settings, size, rig.window.view());
    ui.find(selector::id(id)).unwrap().visible_bounds().unwrap().size()
}

#[test]
fn controls_are_as_large_as_on_the_desktop() {
    let scheme = odial::scheme::Scheme::BREEZE_LIGHT;
    // The height of a small button, of a switch, of a list and of the buttons of the question,
    // and how wide a switch is.
    for (colours, heights, width) in [
        (Colours::of(scheme), [26.9, 20.8, 30.8, 30.8], 32.0),
        (Colours::windows(scheme), [32.0, 20.0, 32.0, 32.0], 40.0),
    ] {
        let is_near = |one: f32, other: f32| (one - other).abs() < 0.01;
        let mut rig = Rig::new(KATE);
        rig.send(vec![Message::Colours(colours), Message::Choose(Menu::App(0))]);
        let button = size_of(&rig, "up-0").height;
        rig.send(vec![Message::Change(0)]);
        let list = size_of(&rig, "kind-right").height;
        rig.send(vec![Message::Title("x".into()), Message::CloseRequested]);
        let answer = size_of(&rig, "ask-save");
        // The words of Windows only have room in its own look.
        if *colours.sizes() == Sizes::WINDOWS || cfg!(target_os = "linux") {
            let others = ["ask-discard", "ask-cancel"].map(|id| size_of(&rig, id));
            assert_eq!(others, [answer; 2], "buttons of the same size");
        }
        rig.send(vec![Message::KeepEditing, Message::Cancel, Message::OpenScreen]);
        let switch = size_of(&rig, "show").height;
        for (seen, expected) in [button, switch, list, answer.height].into_iter().zip(heights) {
            assert!(is_near(seen, expected), "{seen} and not {expected}");
        }
        assert!(is_near(2.0 * colours.sizes().switch, width));
    }
}

/// Windows shows no more than a part of the shortcuts that it carries out itself.
#[cfg(target_os = "windows")]
mod kept_by_windows {
    use super::*;

    fn recording() -> Rig {
        let mut rig = Rig::new(KATE);
        rig.click("Kate");
        rig.click_id("change-0".into());
        rig.click_id("record-right".into());
        rig
    }

    fn assert_kept(mut rig: Rig) {
        assert!(!rig.window.is_recording());
        assert_eq!(rig.window.notice(), Some(words::KEPT_SHORTCUT.unwrap()));
        assert!(rig.shows("Ctrl + Y"), "the shortcut from before");
        // It has nothing to do with the next recording.
        rig.click_id("record-right".into());
        assert_eq!(rig.window.notice(), None);
    }

    #[test]
    fn a_window_that_opens_ends_the_recording() {
        let mut rig = recording();
        rig.send(vec![Message::KeyPressed(Physical::Code(Code::SuperLeft)), Message::FocusLost]);
        assert_kept(rig);
    }

    #[test]
    fn modifiers_with_the_windows_key_are_only_a_part() {
        let mut rig = recording();
        rig.press_keys(&[Code::SuperLeft, Code::ShiftLeft]);
        assert_kept(rig);
        let mut rig = recording();
        rig.press_keys(&[Code::SuperRight]);
        assert_kept(rig);
    }

    /// Only its release can be seen.
    #[test]
    fn the_key_for_pictures_of_the_screen_is_kept() {
        let release = |code| Message::KeyReleased(Physical::Code(code));
        let mut rig = recording();
        rig.send(vec![release(Code::PrintScreen)]);
        assert_kept(rig);
        let mut rig = recording();
        let alt = Code::AltLeft;
        rig.send(vec![Message::KeyPressed(Physical::Code(alt)), release(Code::PrintScreen)]);
        assert_kept(rig);
        // The end of another key says nothing, such as of one that was held before.
        let mut rig = recording();
        rig.send(vec![release(Code::KeyC)]);
        assert!(rig.window.is_recording() && rig.window.notice().is_none());
        rig.press_keys(&[Code::PrintScreen]);
        assert!(rig.shows("PrtScn") && rig.window.notice().is_none(), "if it is seen as a whole");
    }

    #[test]
    fn a_shortcut_that_can_be_seen_is_recorded() {
        let mut rig = recording();
        rig.press_keys(&[Code::SuperLeft, Code::F13]);
        assert!(rig.shows("Win + F13") && rig.window.notice().is_none());
        // Other modifiers alone are fine.
        rig.click_id("record-right".into());
        rig.press_keys(&[Code::ControlLeft, Code::ShiftLeft]);
        assert!(rig.shows("Ctrl + Shift"));
    }

    #[test]
    fn a_lost_focus_without_the_windows_key_only_starts_anew() {
        let mut rig = recording();
        rig.send(vec![
            Message::KeyPressed(Physical::Code(Code::ControlLeft)),
            Message::KeyPressed(Physical::Code(Code::KeyC)),
            Message::FocusLost,
        ]);
        assert!(rig.window.is_recording() && rig.window.notice().is_none());
        // The Windows key was released before.
        rig.send(vec![
            Message::KeyPressed(Physical::Code(Code::SuperLeft)),
            Message::KeyPressed(Physical::Code(Code::F13)),
            Message::KeyReleased(Physical::Code(Code::SuperLeft)),
            Message::FocusLost,
        ]);
        assert!(rig.window.is_recording());
    }
}

// Only on Windows, but it does no harm to look at it on both systems.

/// The label of a switch cannot be searched for.
fn has_start(rig: &Rig) -> bool {
    rig.ui().find(selector::id("start")).is_ok()
}

fn is_start_on(rig: &Rig) -> bool {
    // A click asks for the opposite of what is shown.
    let mut ui = rig.ui();
    ui.click(selector::id("start")).unwrap();
    let messages: Vec<_> = ui.into_messages().collect();
    match messages[..] {
        [Message::StartAtSignIn(on)] => !on,
        _ => panic!("{messages:?}"),
    }
}

#[test]
fn the_start_at_sign_in_is_only_offered_if_there_is_one() {
    let mut rig = Rig::new("");
    rig.click(DIAL_PAGE);
    assert!(!has_start(&rig));
    rig.send(vec![Message::StartsAtSignIn(Some(Start::Off))]);
    assert!(has_start(&rig) && !is_start_on(&rig));
    rig.send(vec![Message::StartsAtSignIn(Some(Start::On))]);
    assert!(is_start_on(&rig));
    rig.click("Apps");
    assert!(!has_start(&rig), "it belongs to the other page");
    rig.click(DIAL_PAGE);
    rig.send(vec![Message::StartsAtSignIn(None)]);
    assert!(!has_start(&rig), "it was uninstalled meanwhile");
}

const START_OFF: &str = "odial does not start when you sign in, see Dial on the screen.";

#[test]
fn a_start_that_is_switched_off_is_told_on_the_pages_for_the_menus() {
    let mut rig = Rig::new(KATE);
    for start in [None, Some(Start::On)] {
        rig.send(vec![Message::StartsAtSignIn(start)]);
        assert!(!rig.shows(START_OFF), "{start:?}");
    }
    for start in [Start::Off, Start::OffForAll] {
        rig.send(vec![Message::StartsAtSignIn(Some(start))]);
        rig.click("Kate");
        assert!(rig.shows(START_OFF), "{start:?}");
        rig.click(DIAL_PAGE);
        assert!(!rig.shows(START_OFF), "this page explains it: {start:?}");
        rig.click("Apps");
        // What the user does comes first.
        rig.click_id("down-0".into());
        assert!(rig.shows("Not saved: Kate") && !rig.shows(START_OFF), "{start:?}");
        rig.click("Save");
        assert!(rig.shows("Saved.") && !rig.shows(START_OFF), "{start:?}");
        rig.click("All other apps");
        assert!(rig.shows(START_OFF), "{start:?}");
    }
    // It was switched on again outside, and the window has the focus again.
    rig.send(vec![Message::StartsAtSignIn(Some(Start::On))]);
    assert!(!rig.shows(START_OFF));
}

#[test]
fn the_page_of_the_dial_explains_a_start_that_is_switched_off() {
    let own = "This is only for your own account.";
    // Windows only knows its own switch, and goes on showing that as on.
    let off = "This is only for your own account. While it is off, odial does not start when you \
               sign in, even if Startup Apps shows it as on. It starts when you save a change in \
               this window.";
    let title = "odial does not start when you sign in.";
    let for_all = "It is switched off for all accounts under Startup Apps, in the settings of \
                   Windows. An administrator can switch it on there. Until then, odial starts when \
                   you save a change in this window.";
    let mut rig = Rig::new("");
    rig.click(DIAL_PAGE);
    for (start, has_switch, shown) in [
        (None, false, &[][..]),
        (Some(Start::On), true, &[own][..]),
        (Some(Start::Off), true, &[off][..]),
        (Some(Start::OffForAll), false, &[title, for_all][..]),
    ] {
        rig.send(vec![Message::StartsAtSignIn(start)]);
        assert_eq!(has_start(&rig), has_switch, "{start:?}");
        for text in [own, off, title, for_all] {
            assert_eq!(rig.shows(text), shown.contains(&text), "{start:?}: {text}");
        }
        let is_for_all = start == Some(Start::OffForAll);
        assert_eq!(rig.shows(STARTUP_APPS), is_for_all, "{start:?}");
    }
}

const STARTUP_APPS: &str = "Open Startup Apps";

#[test]
fn the_startup_apps_of_windows_can_be_opened() {
    let mut rig = Rig::new("");
    rig.click(DIAL_PAGE);
    rig.send(vec![Message::StartsAtSignIn(Some(Start::OffForAll))]);
    rig.click(STARTUP_APPS);
    assert_eq!(rig.effects, [Effect::OpenStartupApps]);
    rig.send(vec![Message::StartupAppsOpened(Ok(()))]);
    assert_eq!(rig.window.notice(), None, "the user sees it");
    rig.send(vec![Message::StartupAppsOpened(Err("why".into()))]);
    assert!(rig.shows("Windows does not open Startup Apps: why"));
    assert!(!rig.window.is_changed() && rig.file().is_none());
}

#[test]
fn the_start_at_sign_in_is_switched_at_once() {
    let mut rig = Rig::new("");
    rig.click(DIAL_PAGE);
    rig.send(vec![Message::StartsAtSignIn(Some(Start::On))]);
    rig.click_id("start".into());
    assert_eq!(rig.effects, [Effect::StartAtSignIn(false)]);
    assert!(is_start_on(&rig), "nobody has said yet that it worked");
    assert!(rig.file().is_none(), "it is not in the configuration");
    rig.send(vec![Message::StartChanged(false, Ok(()))]);
    assert!(!is_start_on(&rig));
    let said = "Saved. odial does not start when you sign in. If it runs now, it goes on until you \
                sign out.";
    assert!(rig.shows(said));
    assert!(!rig.window.is_changed());

    assert_eq!(rig.effects.len(), 1, "odial goes on as it is");

    rig.click_id("start".into());
    assert_eq!(rig.effects.last(), Some(&Effect::StartAtSignIn(true)));
    rig.send(vec![Message::StartChanged(true, Ok(()))]);
    // It may not run now, and nobody wants to sign out for that.
    assert_eq!(rig.effects.last(), Some(&Effect::Apply));
    rig.send(vec![Message::Applied(Ok(true))]);
    assert!(is_start_on(&rig) && rig.shows("Saved. odial starts when you sign in."));

    rig.send(vec![Message::StartChanged(true, Ok(())), Message::Applied(Err("why".into()))]);
    assert!(is_start_on(&rig) && rig.shows("Saved, but odial does not use it yet: why"));
}

#[test]
fn a_start_that_cannot_be_switched_is_told() {
    let mut rig = Rig::new("[display]\nshow = false\n");
    rig.click(DIAL_PAGE);
    rig.send(vec![Message::StartsAtSignIn(Some(Start::On))]);
    // It does not depend on the picture.
    rig.click_id("start".into());
    rig.send(vec![Message::StartChanged(false, Err("the disk is full".into()))]);
    assert!(rig.shows("Not saved: the disk is full"));
    assert!(is_start_on(&rig), "it is as before");
}

// Keys

const KEY_ROW: &str = "With a key held";

/// A menu whose functions have two of the keys, one of them in a group.
const KEYS: &str = r#"
[[app]]
match = ["kate"]
[[app.function]]
title = "Volume"
clockwise = { keys = ["KEY_VOLUMEUP"] }
counterclockwise = { keys = ["KEY_VOLUMEDOWN"] }
modifier = "shift" # quick
[[app.function]]
title = "Zoom"
clockwise = { scroll = 1 }
[[app.function]]
title = "Views"
[[app.function.function]]
title = "Rotate"
clockwise = { scroll = 2 }
modifier = "ctrl"
[[app.function.function]]
title = "Tilt"
clockwise = { scroll = 3 }
"#;

#[test]
fn a_function_gets_a_key_and_loses_it_again() {
    let mut rig = Rig::new(KATE);
    rig.click("Kate");
    assert!(!rig.shows("Shift"));
    rig.click_id("change-0".into());
    assert!(rig.shows(KEY_ROW));
    rig.click_id("key-shift".into());
    assert!(!rig.window.notice().is_some_and(|notice| notice.contains("already")));
    rig.finish();
    assert!(rig.shows("Undo") && rig.shows("Shift"), "in the list");
    assert!(rig.shows("Not saved"));
    rig.click("Save");
    let last = "counterclockwise = { keys = [\"KEY_LEFTCTRL\", \"KEY_Z\"] }\n";
    let expected = KATE.replace(last, &format!("{last}modifier = \"shift\"\n"));
    assert_eq!(rig.file().unwrap(), expected);

    rig.click_id("change-0".into());
    rig.click_id("key-alt".into());
    rig.finish();
    assert!(rig.shows("Alt") && !rig.shows("Shift"));
    rig.click_id("change-0".into());
    rig.click_id("key-none".into());
    rig.finish();
    assert!(!rig.shows("Alt"));
    rig.click("Save");
    assert_eq!(rig.file().unwrap(), KATE);
}

#[test]
fn a_key_is_shown_beside_its_function() {
    let mut rig = Rig::new(KEYS);
    rig.click("Kate");
    assert!(rig.shows("Shift") && !rig.shows("Ctrl"), "that one is in the group");
    let mut ui = rig.ui();
    let mut place = |text: &str| ui.find(text).unwrap().visible_bounds().unwrap();
    let (title, key, next) = (place("Volume"), place("Shift"), place("Zoom"));
    assert!(title.x + title.width < key.x && key.x < title.x + title.width + 40.0);
    assert!((title.center_y() - key.center_y()).abs() < 4.0 && key.y + key.height < next.y);
    drop(ui);
    rig.click_id("change-2".into());
    assert!(rig.shows("Ctrl") && !rig.shows("Shift"));
}

#[test]
fn a_key_that_another_function_has_is_refused() {
    let mut rig = Rig::new(KEYS);
    rig.click("Kate");
    rig.click_id("change-1".into());
    rig.click_id("key-shift".into());
    assert!(rig.shows("Volume already has the key Shift."));
    rig.click_id("key-ctrl".into());
    assert!(rig.shows("Rotate in the group Views already has the key Ctrl."));
    rig.finish();
    rig.click("Save");
    assert_eq!(rig.file().unwrap(), KEYS, "Zoom has no key");

    // A key that is free ends the refusal, and is not lost by the next one.
    rig.click_id("change-1".into());
    rig.click_id("key-shift".into());
    rig.click_id("key-alt".into());
    assert_eq!(rig.window.notice(), None);
    rig.click_id("key-shift".into());
    rig.finish();
    assert!(rig.shows("Alt"));

    // From within the group, and for a new function.
    rig.click_id("change-2".into());
    rig.click_id("change-1".into());
    for (key, other) in [
        ("Shift", "Volume already has the key Shift."),
        ("Ctrl", "Rotate in the group Views already has the key Ctrl."),
        ("Alt", "Zoom already has the key Alt."),
    ] {
        rig.click_id(format!("key-{}", key.to_lowercase()));
        assert!(rig.shows(other), "{key}: {:?}", rig.window.notice());
    }
    rig.click("Cancel");
    rig.click("Back");
    rig.click("Add function");
    rig.click("Own function");
    rig.click_id("key-shift".into());
    assert!(rig.shows("Volume already has the key Shift."));
    rig.click("Cancel");
    rig.click("Save");
    let functions = rig.saved("kate");
    assert_eq!(functions[0].modifier, Some(Modifier::Shift));
    assert_eq!(functions[1].modifier, Some(Modifier::Alt));
}

#[test]
fn a_function_can_keep_or_get_back_its_own_key() {
    let mut rig = Rig::new(KEYS);
    rig.click("Kate");
    rig.click_id("change-0".into());
    rig.click_id("key-none".into());
    rig.click_id("key-shift".into());
    assert_eq!(rig.window.notice(), None);
    rig.finish();
    assert!(!rig.window.is_changed());

    // One that gives its key away, and one that takes it.
    rig.click_id("change-0".into());
    rig.click_id("key-none".into());
    rig.finish();
    rig.click_id("change-1".into());
    rig.click_id("key-shift".into());
    rig.finish();
    rig.click("Save");
    let keys: Vec<_> = rig.saved("kate").iter().map(|function| function.modifier).collect();
    assert_eq!(keys, [None, Some(Modifier::Shift), None]);
}

#[test]
fn the_same_key_can_be_in_the_menus_of_two_apps() {
    let mut rig = Rig::new(KEYS);
    rig.click_id("change-1".into());
    rig.click_id("key-shift".into());
    assert_eq!(rig.window.notice(), None);
    rig.finish();
    rig.click("Save");
    assert_eq!(rig.saved("any")[1].modifier, Some(Modifier::Shift));
    assert_eq!(rig.saved("kate")[0].modifier, Some(Modifier::Shift));
}

#[test]
fn only_a_function_that_turns_can_have_a_key() {
    let mut rig = Rig::new(KEYS);
    rig.click("Kate");
    rig.click_id("change-0".into());
    rig.click_id("for-pressing".into());
    assert!(!rig.shows(KEY_ROW));
    rig.click_id("for-turning".into());
    assert!(rig.shows(KEY_ROW));
    rig.finish();
    assert!(rig.shows("Shift"), "nothing was changed");

    rig.click_id("change-0".into());
    rig.click_id("for-pressing".into());
    let press = odial_settings::window::Slot::Press;
    let command = odial_settings::window::ActionKind::Command;
    rig.send(vec![Message::ActionKind(press, command)]);
    rig.type_into("command-press", "mute");
    rig.finish();
    assert!(!rig.shows("Shift"));
    // Its key is free now.
    rig.click_id("change-1".into());
    rig.click_id("key-shift".into());
    assert_eq!(rig.window.notice(), None);
    rig.finish();
    rig.click("Save");
    let functions = rig.saved("kate");
    assert_eq!(functions[0].press, Some(Action::Command("mute".into())));
    assert_eq!((functions[0].modifier, functions[1].modifier), (None, Some(Modifier::Shift)));

    // One that was chosen before the function became one for pressing.
    rig.click("Add function");
    rig.click("Own function");
    rig.type_into("title", "Files");
    rig.click_id("key-alt".into());
    rig.click_id("for-pressing".into());
    rig.send(vec![Message::ActionKind(press, command)]);
    rig.type_into("command-press", "files");
    rig.finish();
    rig.click("Save");
    assert_eq!(rig.saved("kate")[3].modifier, None);
}

#[test]
fn a_key_works_on_the_dial_before_it_is_saved() {
    let mut rig = Rig::new(KATE);
    rig.click("Kate");
    rig.click_id("change-0".into());
    rig.click_id("key-shift".into());
    rig.finish();
    let Draft { text, menu } = rig.window.draft().unwrap();
    let config = Config::parse(&text.expect("something has changed")).unwrap();
    let profile = config.profile(menu);
    let index = profile.function_for(Modifier::Shift).expect("the key works");
    assert_eq!(profile.quick[index].title, "Undo");
    assert_eq!(rig.file().unwrap(), KATE);
}

#[test]
fn a_key_that_was_only_chosen_is_not_lost() {
    let mut rig = Rig::new(KATE);
    rig.click("Kate");
    rig.click_id("change-0".into());
    rig.click_id("key-shift".into());
    rig.click("All other apps");
    assert!(rig.shows("Choose Keep changes or Cancel first."));
    rig.send(vec![Message::CloseRequested]);
    assert!(rig.window.is_asking());
    rig.click_id("ask-cancel".into());
    rig.click("Cancel");
    assert!(!rig.window.is_changed() && !rig.shows("Shift"));
}

#[test]
fn a_key_of_a_later_version_stays_until_one_is_chosen() {
    let file = KEYS.replace("\"shift\"", "\"hyper\"");
    let mut rig = Rig::new(&file);
    assert!(rig.shows("line 8: the modifier `hyper` is not known"));
    rig.click("Kate");
    rig.click_id("change-0".into());
    rig.click_id("key-none".into());
    rig.type_into("title", "!");
    rig.finish();
    rig.click("Save");
    let renamed = file.replace("\"Volume\"", "\"Volume!\"");
    assert_eq!(rig.file().unwrap(), renamed);
    rig.click_id("change-0".into());
    rig.click_id("key-alt".into());
    rig.finish();
    rig.click("Save");
    assert_eq!(rig.file().unwrap(), renamed.replace("\"hyper\"", "\"alt\""));
    assert!(!rig.shows("line 8: the modifier `hyper` is not known"));
}

// What the window says about the keys

const TIP: &str = "Tip: functions can have a key, Shift, Ctrl or Alt, so that you can use them \
                   without opening them. Choose it under Change.";

fn explained(key: &str, title: &str) -> String {
    format!(
        "To use {title} for a moment, hold {key} and turn. Let {key} go to return to what was open.{}",
        words::KEYS_NEED
    )
}

#[test]
fn a_chosen_key_is_explained_with_the_names_of_the_key_and_the_function() {
    let mut rig = Rig::new(KATE);
    rig.click("Kate");
    rig.click_id("change-0".into());
    assert!(rig.shows(words::HELD_KEY));
    rig.click_id("key-shift".into());
    assert!(rig.shows(&explained("Shift", "Undo")) && !rig.shows(words::HELD_KEY));
    rig.type_into("title", "!");
    assert!(rig.shows(&explained("Shift", "Undo!")), "while it is typed");
    rig.click_id("key-alt".into());
    rig.send(vec![Message::Title(" Music ".into())]);
    assert!(rig.shows(&explained("Alt", "Music")));
    for empty in ["", "  "] {
        rig.send(vec![Message::Title(empty.into())]);
        assert!(rig.shows(&explained("Alt", "this function")));
    }
    rig.click_id("key-none".into());
    assert!(rig.shows(words::HELD_KEY) && !rig.shows(&explained("Alt", "this function")));
}

#[test]
fn a_key_that_is_refused_is_not_explained() {
    let mut rig = Rig::new(KEYS);
    rig.click("Kate");
    rig.click_id("change-1".into());
    rig.click_id("key-shift".into());
    assert!(rig.shows("Volume already has the key Shift."));
    assert!(rig.shows(words::HELD_KEY) && !rig.shows(&explained("Shift", "Zoom")));
}

#[test]
fn what_is_said_about_a_key_stays_inside_the_window() {
    let mut rig = Rig::new(KATE);
    rig.click("Kate");
    rig.click_id("change-0".into());
    // As the window opens, and as small as it can be.
    let sizes = [(860.0, 620.0), (640.0, 620.0)];
    let place = |rig: &Rig, (width, height), text: &str| {
        let size = iced::Size::new(width, height);
        let mut ui = Simulator::with_size(Settings::default(), size, rig.window.view());
        let place = ui.find(text).unwrap_or_else(|_| panic!("no {text:?}"));
        place.visible_bounds().unwrap()
    };
    let line = place(&rig, sizes[0], KEY_ROW).height;
    assert!(place(&rig, sizes[0], words::HELD_KEY).height < line * 1.2, "in one line");
    rig.click_id("key-shift".into());
    // A single word has to be broken, or most of it would be cut off.
    for (title, lines) in [("W".repeat(300), 5.0), ("one two ".repeat(40).trim().into(), 2.0)] {
        rig.send(vec![Message::Title(title.clone())]);
        for size in sizes {
            let place = place(&rig, size, &explained("Shift", &title));
            assert!(place.x + place.width < size.0 - 8.0, "{place:?} in {size:?}");
            assert!(place.height > line * lines, "all of it can be read: {place:?}");
        }
    }
}

#[test]
fn a_menu_without_keys_has_a_tip_below_its_buttons() {
    let mut rig = Rig::new(KATE);
    assert!(rig.shows(TIP), "the normal menu");
    rig.click("Kate");
    let places = |rig: &Rig| {
        let mut ui = rig.ui();
        ["Undo", "Terminal", "Add function", "Add group"]
            .map(|text| ui.find(text).unwrap().visible_bounds().unwrap())
    };
    let before = places(&rig);
    let tip = rig.ui().find(TIP).unwrap().visible_bounds().unwrap();
    assert!(before.iter().all(|place| place.y + place.height < tip.y), "{tip:?} is the last");

    rig.click_id("change-0".into());
    assert!(!rig.shows(TIP));
    rig.click_id("key-shift".into());
    rig.finish();
    assert!(!rig.shows(TIP), "somebody who has chosen one knows it");
    assert_eq!(places(&rig), before, "nothing moves");
    rig.click("All other apps");
    assert!(rig.shows(TIP), "each menu for itself");
    rig.click("Kate");
    rig.click_id("change-0".into());
    rig.click_id("key-none".into());
    rig.finish();
    assert!(rig.shows(TIP));
}

#[test]
fn the_tip_is_only_where_a_function_could_have_a_key() {
    let menu = |file: &str| {
        let mut rig = Rig::new(&format!("[[app]]\nmatch = [\"kate\"]\n{file}"));
        rig.click("Kate");
        rig
    };
    let turning = "clockwise = { scroll = 1 }";
    let single = |action: &str| format!("[[app.function]]\ntitle = \"a\"\n{action}\n");
    let grouped = |action: &str| {
        format!(
            "[[app.function]]\ntitle = \"b\"\n[[app.function.function]]\ntitle = \"c\"\n{action}\n"
        )
    };
    let pressing = "press = { command = \"x\" }";
    let left = "counterclockwise = { scroll = 1 }";
    let with_key = format!("{turning}\nmodifier = \"alt\"");
    for (file, has_tip) in [
        (single(pressing), false),
        (single(turning), true),
        (single(left), true),
        (grouped(pressing), false),
        (grouped(turning), true),
        (single(turning) + &grouped(&with_key), false),
        (single(&with_key) + &grouped(turning), false),
    ] {
        assert_eq!(menu(&file).shows(TIP), has_tip, "{file}");
    }
    let mut rig = menu(&single(turning));
    rig.click_id("delete-0".into());
    assert!(!rig.shows(TIP), "there is no function");
    let mut rig = menu(&grouped(turning));
    rig.click_id("change-0".into());
    assert!(rig.shows("Add function") && !rig.shows(TIP), "not in a group");
}

const USED: &str =
    "The dial then uses your changes while this window is open. Save makes them permanent.";
const USED_LATER: &str =
    "The dial shows the group as soon as it has a function. It can only be saved then.";
const RESET: &str = "Reset to default";

#[test]
fn a_form_says_what_its_buttons_do() {
    let mut rig = Rig::new(KEYS);
    rig.click("Kate");
    let group = |index| Message::Choose(Menu::App(0).group(index));
    rig.send(vec![Message::AddGroup, Message::Title("Empty".into()), Message::Done]);
    rig.send(vec![Message::Choose(Menu::App(0))]);
    // For an existing function, a new one, a new group, an existing one and one without functions.
    let pages: [(&[Message], &str, &str, &str); 5] = [
        (&[Message::Change(0)], "Keep changes", "Add to menu", USED),
        (&[Message::AddFunction, Message::OwnFunction], "Add to menu", "Keep changes", USED),
        (&[Message::AddGroup], "Add to menu", "Keep changes", USED_LATER),
        (&[group(2), Message::Rename], "Keep changes", "Add to menu", USED),
        (&[group(3), Message::Rename], "Keep changes", "Add to menu", USED_LATER),
    ];
    for (messages, name, other, when) in pages {
        rig.send(messages.to_vec());
        assert!(rig.shows(name) && !rig.shows(other), "{messages:?}");
        assert!(rig.shows("Cancel") && !rig.shows("Done"), "{messages:?}");
        for sentence in [USED, USED_LATER] {
            assert_eq!(rig.shows(sentence), sentence == when, "{messages:?} {sentence}");
        }
        rig.type_into("title", "x");
        rig.click("All other apps");
        assert_eq!(rig.window.notice(), Some(&*format!("Choose {name} or Cancel first.")));
        rig.click("Cancel");
        assert!(!rig.shows(when));
    }
}

#[test]
fn the_keys_look_like_the_other_choice_and_not_like_buttons() {
    let mut rig = Rig::new(KEYS);
    rig.click("Kate");
    rig.click_id("change-0".into());
    let mut ui = rig.ui();
    let mut height =
        |id: &str| ui.find(selector::id(id.to_owned())).unwrap().visible_bounds().unwrap().height;
    let choice = height("for-turning");
    for key in ["key-none", "key-shift", "key-ctrl", "key-alt"] {
        assert!((height(key) - choice).abs() < 0.01, "{key}");
    }
}

#[test]
fn only_the_chosen_key_and_the_main_button_are_filled() {
    let mut rig = Rig::new(KEYS);
    rig.click("Kate");
    rig.click_id("change-0".into());
    let colours = *rig.window.colours();
    let iced::Background::Color(main) =
        colours.main_button(iced::widget::button::Status::Active).background.unwrap()
    else {
        panic!("not one colour")
    };
    // Another function has Ctrl already.
    for chosen in ["none", "shift", "alt"] {
        rig.click_id(format!("key-{chosen}"));
        let image = Screen::new().image(&rig);
        let mut ui = rig.ui();
        for key in ["none", "shift", "ctrl", "alt"] {
            let place = ui.find(selector::id(format!("key-{key}"))).unwrap();
            let dots = image.count(place.visible_bounds().unwrap(), colours.focus);
            // What is not chosen has the colour nowhere, not even in its border.
            assert_eq!(dots > 20, key == chosen, "{key} of {chosen}: {dots}");
        }
        for (button, is_main) in [("Keep changes", true), ("Cancel", false)] {
            let mut place = ui.find(button).unwrap().visible_bounds().unwrap();
            // Between the text and the border.
            (place.x, place.width) = (place.x - 4.0, 3.0);
            assert_eq!(image.count(place, main) > 20, is_main, "{button}");
        }
    }
}

/// Firefox has a layout, and Kate has none.
const FIREFOX: &str = r#"# Mine
[[default.function]]
title = "Volume"
clockwise = { scroll = 5 }

[[app]]
name = "Browser"
match = ["firefox"]
show = false
[[app.function]]
title = "Zoom"
icon = "mine.svg"
threshold = 7
clockwise = { scroll = 3 }
value = "echo 1"
unit = "%"
modifier = "ctrl"
[[app.function]]
title = "Mine"
clockwise = { scroll = 2 }

[[app]]
match = ["kate"]
[[app.function]]
title = "Volume"
clockwise = { scroll = 4 }
[[app.function]]
title = "Views"
[[app.function.function]]
title = "Undo and redo"
clockwise = { scroll = 2 }
"#;

#[test]
fn a_menu_can_be_reset_if_it_has_a_default() {
    let mut rig = Rig::new(FIREFOX);
    rig.click("Browser");
    assert!(rig.shows("Mine"));
    rig.click(RESET);
    assert!(!rig.shows("Mine") && rig.shows("Switch tab"));
    assert!(!rig.can_click(RESET), "there is nothing left to reset");
    assert_eq!(rig.file().unwrap(), FIREFOX, "it is not saved yet");
    assert!(rig.shows("Not saved: Browser"));
    rig.click("Save");
    assert_eq!(rig.saved_titles("firefox"), ["Scroll", "Switch tab", "Zoom", "Volume"]);
    let file = rig.file().unwrap();
    assert!(file.contains("name = \"Browser\"\nmatch = [\"firefox\"]\nshow = false\n"), "{file}");
    assert!(
        file.starts_with("# Mine\n")
            && file.ends_with(&FIREFOX[FIREFOX.rfind("[[app]]").unwrap()..])
    );

    rig.click("All other apps");
    rig.click(RESET);
    rig.click("Save");
    assert_eq!(rig.saved_titles("any"), ["Scroll", "Volume", "Brightness"]);

    rig.click("Kate");
    assert!(!rig.shows(RESET), "it has no default");
    rig.click_id("change-1".into());
    assert!(!rig.shows(RESET), "nor has a group");
}

#[test]
fn a_menu_that_is_as_at_first_cannot_be_reset() {
    let mut rig = Rig::new("");
    assert!(rig.shows(RESET) && !rig.can_click(RESET));
    rig.send(vec![Message::ResetMenu]);
    assert!(!rig.window.is_changed());
    for (index, name) in ["Firefox", "Visual Studio Code"].into_iter().enumerate() {
        rig.click("Add app");
        rig.click(name);
        rig.send(vec![Message::Choose(Menu::App(index))]);
        assert!(!rig.can_click(RESET), "{name}");
        rig.click_id("delete-0".into());
        assert!(rig.can_click(RESET), "{name}");
    }
}

#[test]
fn a_function_can_be_reset_with_what_the_page_does_not_show() {
    let mut rig = Rig::new(FIREFOX);
    rig.click("Browser");
    rig.click_id("change-0".into());
    rig.type_into("title", "!");
    rig.click(RESET);
    assert!(!rig.can_click(RESET));
    assert!(!rig.shows("Not saved: Browser"), "the page is not finished");
    rig.click("Save");
    assert_eq!(rig.file().unwrap(), FIREFOX);
    rig.finish();
    rig.click("Save");
    let layout = layouts::for_program(&["firefox".into()]);
    let document = Document::parse(&rig.file().unwrap()).unwrap();
    assert_eq!(document.functions(Menu::App(0))[0], layout[2], "that of the layout");
    assert_eq!(rig.saved_titles("firefox"), ["Zoom", "Mine"], "the other one stays");
}

#[test]
fn only_the_function_whose_page_is_open_is_reset() {
    let own = "clockwise = { scroll = 5 }\ncounterclockwise = { scroll = -5 }";
    let file = ["Scroll", "Volume", "Brightness"]
        .map(|title| format!("[[default.function]]\ntitle = \"{title}\"\n{own}\n"))
        .concat();
    let mut rig = Rig::new(&file);
    rig.click_id("change-1".into());
    rig.click(RESET);
    rig.finish();
    rig.click("Save");
    let mut expected = Document::parse(&file).unwrap().functions(Menu::Normal);
    expected[1] = presets::all().into_iter().find(|preset| preset.title == "Volume").unwrap();
    let document = Document::parse(&rig.file().unwrap()).unwrap();
    assert_eq!(document.functions(Menu::Normal), expected);
}

#[test]
fn a_reset_of_what_the_page_does_not_show_is_not_lost() {
    let volume = presets::all().into_iter().find(|preset| preset.title == "Volume").unwrap();
    let changes: [fn(&mut Function); 4] = [
        |function| function.icon = Some("mine.svg".into()),
        |function| function.threshold = Some(77.0),
        |function| function.value = Some("echo 1".into()),
        |function| function.unit = Some("dB".into()),
    ];
    for (index, change) in changes.into_iter().enumerate() {
        let mut document = Document::parse("").unwrap();
        let app = Menu::App(document.add_app(&["kate".into()]));
        let mut function = volume.clone();
        change(&mut function);
        assert_ne!(function, volume, "{index}");
        document.add_function(app, &function);
        let mut rig = Rig::new(&document.text().unwrap());
        rig.click("Kate");
        rig.click_id("change-0".into());
        rig.click(RESET);
        rig.click("All other apps");
        assert_eq!(rig.window.notice(), Some("Choose Keep changes or Cancel first."), "{index}");
        rig.finish();
        rig.click("Save");
        let saved = Document::parse(&rig.file().unwrap()).unwrap();
        assert_eq!(saved.functions(app), std::slice::from_ref(&volume), "{index}");
    }
}

#[test]
fn a_reset_function_can_be_cancelled_or_changed_further() {
    let mut rig = Rig::new(FIREFOX);
    rig.click_id("change-0".into());
    rig.click(RESET);
    // It counts as something that was entered.
    rig.click("Kate");
    assert_eq!(rig.window.notice(), Some("Choose Keep changes or Cancel first."));
    rig.click("Cancel");
    assert!(!rig.window.is_changed());

    rig.click_id("change-0".into());
    rig.click(RESET);
    rig.click_id("key-alt".into());
    assert!(rig.can_click(RESET));
    rig.finish();
    rig.click("Save");
    let mut volume = presets::all().into_iter().find(|preset| preset.title == "Volume").unwrap();
    volume.modifier = Some(Modifier::Alt);
    let document = Document::parse(&rig.file().unwrap()).unwrap();
    assert_eq!(document.functions(Menu::Normal), [volume]);
}

#[test]
fn the_view_of_blender_can_be_reset() {
    let view = layouts::for_program(&["blender".into()]).pop().unwrap();
    let changes: [fn(&mut Function); 4] = [
        |function| function.show = None,
        |function| function.wheel.as_mut().unwrap().hold = "KEY_TAB".into(),
        |function| function.wheel.as_mut().unwrap().back = None,
        |function| function.wheel.as_mut().unwrap().reach = Some(300.0),
    ];
    for (index, change) in changes.into_iter().enumerate() {
        let mut document = Document::parse("").unwrap();
        let app = Menu::App(document.add_app(&["blender".into()]));
        let mut function = view.clone();
        change(&mut function);
        document.add_function(app, &function);
        let mut rig = Rig::new(&document.text().unwrap());
        rig.click("blender");
        rig.click_id("change-0".into());
        rig.click(RESET);
        assert!(!rig.can_click(RESET), "{index}");
        rig.finish();
        rig.click("Save");
        let saved = Document::parse(&rig.file().unwrap()).unwrap();
        assert_eq!(saved.functions(app), std::slice::from_ref(&view), "{index}");
    }
}

#[test]
fn only_a_function_with_the_name_of_a_ready_made_one_can_be_reset() {
    let mut rig = Rig::new(FIREFOX);
    rig.click("Browser");
    rig.click_id("change-1".into());
    assert!(!rig.shows(RESET));
    rig.click("Cancel");
    rig.click("Add function");
    rig.click("Own function");
    rig.type_into("title", "Zoom");
    assert!(!rig.shows(RESET), "it is new");
    rig.click("Cancel");
    // From the list, in an app without a layout and in its group.
    rig.click("Kate");
    rig.click_id("change-0".into());
    assert!(rig.can_click(RESET));
    rig.click("Cancel");
    rig.click_id("change-1".into());
    rig.click_id("change-0".into());
    assert!(rig.can_click(RESET));
}

// Radial menu

const WHEEL_GAME: &str =
    "[[app]]\nmatch = [\"game\"]\n[[app.function]]\ntitle = \"Zoom\"\nclockwise = { scroll = 1 }\n";

mod radial_menu {
    use odial::config::Wheel;

    use super::*;

    /// The page for an own function that is a wheel, in the menu of a game.
    fn rig() -> Rig {
        let mut rig = Rig::new(WHEEL_GAME);
        rig.click("game");
        rig.click("Add function");
        rig.click("Own function");
        rig.type_into("title", "Weapons");
        rig.click_id("for-wheel".into());
        rig
    }

    fn saved_wheel(rig: &mut Rig) -> Wheel {
        rig.finish();
        rig.click("Save");
        assert_eq!(rig.window.notice(), Some("Saved."));
        rig.saved("game")[1].wheel.unwrap()
    }

    #[test]
    fn a_wheel_is_set_up_with_a_key() {
        let mut rig = rig();
        assert!(rig.shows("Opens with") && !rig.shows("Turn right"));
        assert!(!rig.shows("With a key held"), "a wheel is not for held keys");
        rig.click_id("record-wheel".into());
        assert!(rig.window.is_recording() && rig.shows("Press the key now"));
        rig.press_keys(&[Code::Tab]);
        assert!(!rig.window.is_recording());
        rig.finish();
        assert!(rig.shows("Radial menu: Tab"));
        let draft = rig.window.draft().unwrap();
        assert!(draft.text.unwrap().contains("KEY_TAB"), "it can be tried before it is saved");
        rig.click("Save");
        assert!(rig.file().unwrap().ends_with("wheel = { hold = \"KEY_TAB\" }\n"));
    }

    #[test]
    fn the_list_for_adding_a_function_begins_with_the_radial_menu() {
        let mut rig = Rig::new(WHEEL_GAME);
        rig.click("game");
        rig.click("Add function");
        let top = |text: &str| rig.ui().find(text).unwrap().bounds().y;
        assert!(top("Radial menu") < top(&presets::all()[0].title));
        rig.click("Radial menu");
        assert!(rig.shows("Opens with"));
        assert!(!rig.window.is_changed(), "nothing has been entered yet");
        rig.click("Cancel");
        rig.click("Add function");
        rig.click("Radial menu");
        rig.click_id("record-wheel".into());
        rig.press_keys(&[Code::Tab]);
        assert!(rig.window.is_changed());
        assert_eq!(saved_wheel(&mut rig).hold, Key::KEY_TAB);
        assert_eq!(rig.saved("game")[1].title, "Radial menu");
    }

    #[test]
    fn a_new_wheel_can_become_something_else() {
        let mut rig = Rig::new(WHEEL_GAME);
        rig.click("game");
        rig.click("Add function");
        rig.click("Radial menu");
        rig.click_id("for-turning".into());
        assert!(rig.window.is_changed());
        rig.click_id("record-right".into());
        rig.press_keys(&[Code::KeyA]);
        rig.finish();
        rig.click("Save");
        let function = &rig.saved("game")[1];
        assert!(function.wheel.is_none() && function.clockwise.is_some());
    }

    #[test]
    fn a_wheel_needs_a_button() {
        let mut rig = rig();
        rig.finish();
        assert_eq!(rig.window.notice(), Some("Choose what opens the menu."));
        assert!(rig.shows("Opens with"), "the page is still open");
    }

    #[test]
    fn a_wheel_can_have_one_of_the_keys_that_are_usually_held() {
        for (code, key) in [
            (Code::AltLeft, Key::KEY_LEFTALT),
            (Code::ControlLeft, Key::KEY_LEFTCTRL),
            (Code::ShiftLeft, Key::KEY_LEFTSHIFT),
        ] {
            let mut rig = rig();
            rig.click_id("record-wheel".into());
            rig.press_keys(&[code]);
            assert_eq!(saved_wheel(&mut rig).hold, key);
        }
    }

    #[test]
    fn two_keys_are_not_recorded_for_a_wheel() {
        let mut rig = rig();
        rig.click_id("record-wheel".into());
        rig.press_keys(&[Code::ControlLeft, Code::KeyQ]);
        assert!(rig.window.notice().unwrap().contains("one key"));
        assert!(rig.window.is_recording() && rig.shows("Press the key now"));
        rig.press_keys(&[Code::KeyQ]);
        assert!(!rig.window.is_recording() && rig.window.notice().is_none());
        assert_eq!(saved_wheel(&mut rig).hold, Key::KEY_Q);
    }

    #[test]
    fn a_button_of_the_mouse_or_a_gamepad_is_chosen_from_a_list() {
        let mut rig = rig();
        rig.send(vec![Message::Hold("BTN_MIDDLE".into())]);
        assert!(rig.shows("Distance"));
        rig.send(vec![Message::Hold("BTN_TL".into())]);
        assert!(!rig.shows("Distance"), "a stick is always pushed all the way");
        rig.finish();
        assert!(rig.shows(&format!("Radial menu: LB (Xbox controller){ELSEWHERE}")));
        rig.click("Save");
        assert!(rig.file().unwrap().ends_with("wheel = { hold = \"BTN_TL\" }\n"));
        assert_eq!(rig.saved("game")[1].wheel.unwrap().aim, Aim::RightStick);
    }

    #[test]
    fn choosing_from_the_list_ends_the_recording() {
        let mut rig = rig();
        rig.click_id("record-wheel".into());
        rig.send(vec![Message::Hold("BTN_TR".into())]);
        assert!(!rig.window.is_recording());
        rig.press_keys(&[Code::KeyA]);
        assert_eq!(saved_wheel(&mut rig).hold, Key::BTN_TR);
    }

    #[test]
    fn what_points_stays_as_the_user_has_chosen_it() {
        let mut rig = rig();
        rig.click_id("aim-mouse".into());
        rig.send(vec![Message::Hold("BTN_TL".into())]);
        let wheel = saved_wheel(&mut rig);
        assert_eq!((wheel.hold, wheel.aim), (Key::BTN_TL, Aim::Mouse));
        rig.click_id("change-1".into());
        choose_stick(&mut rig, Aim::LeftStick);
        assert_eq!(saved_wheel(&mut rig).aim, Aim::LeftStick);
    }

    #[test]
    fn the_cursor_comes_back_if_the_user_wants_it() {
        const BACK: &str = "For apps. In games, this would turn the view.";
        let mut rig = rig();
        rig.send(vec![Message::Hold("BTN_MIDDLE".into())]);
        assert!(!rig.shows(BACK), "it points with the cursor");
        rig.click_id("aim-mouse".into());
        assert!(rig.shows(BACK));
        assert!(!saved_wheel(&mut rig).back);
        assert!(!rig.file().unwrap().contains("back"));
        rig.click_id("change-1".into());
        rig.click_id("back".into());
        assert!(rig.window.is_changed());
        assert!(saved_wheel(&mut rig).back);
        rig.click_id("change-1".into());
        assert!(!rig.window.is_changed());
        rig.click_id("aim-cursor".into());
        assert!(!rig.shows(BACK));
        assert!(!saved_wheel(&mut rig).back);
        assert!(!rig.file().unwrap().contains("back"));
    }

    #[test]
    fn the_distance_is_checked() {
        let mut rig = rig();
        rig.send(vec![Message::Hold("BTN_MIDDLE".into())]);
        for wrong in ["", "far", "9", "2001", "-5", "NaN"] {
            rig.send(vec![Message::Reach(wrong.into())]);
            rig.finish();
            let notice = rig.window.notice().unwrap();
            assert!(notice.contains("from 10 to 2000"), "{wrong}: {notice}");
        }
        // A stick has none.
        choose_stick(&mut rig, Aim::RightStick);
        rig.finish();
        rig.click_id("change-1".into());
        rig.click_id("aim-cursor".into());
        rig.send(vec![Message::Reach(" 250 ".into())]);
        assert_eq!(saved_wheel(&mut rig).reach, 250.0);
        rig.click_id("change-1".into());
        assert!(!rig.window.is_changed());
    }

    #[test]
    fn a_wheel_and_turning_replace_each_other() {
        let mut rig = Rig::new(WHEEL_GAME);
        rig.click("game");
        rig.click_id("change-0".into());
        rig.click_id("for-wheel".into());
        rig.send(vec![Message::Hold("BTN_MIDDLE".into())]);
        rig.finish();
        rig.click("Save");
        assert!(!rig.file().unwrap().contains("clockwise"));
        assert_eq!(rig.saved("game")[0].wheel.unwrap().hold, Key::BTN_MIDDLE);

        rig.click_id("change-0".into());
        rig.click_id("for-turning".into());
        rig.finish();
        assert_eq!(rig.window.notice(), Some("Choose what the function does."));
        rig.click_id("record-right".into());
        rig.press_keys(&[Code::KeyA]);
        rig.finish();
        rig.click("Save");
        assert!(!rig.file().unwrap().contains("wheel"));
        assert!(rig.saved("game")[0].clockwise.is_some());
    }
}

#[test]
fn a_wheel_that_was_not_changed_stays_as_it_is() {
    let wheel = "wheel = { hold = \"KEY_TAB\", reach = 99.5, rumble = 2 } # as in the game";
    let file = WHEEL_GAME.replace("clockwise = { scroll = 1 }", wheel);
    let mut rig = Rig::new(&file);
    rig.click("game");
    assert!(rig.shows("Radial menu: Tab"));
    rig.click_id("change-0".into());
    assert!(!rig.window.is_changed());
    rig.type_into("title", "s");
    rig.finish();
    rig.click("Save");
    assert_eq!(rig.file().unwrap(), file.replace("\"Zoom\"", "\"Zooms\""));
}

#[test]
fn a_wheel_with_another_way_to_point_keeps_everything_beside_it() {
    for wheel in [
        "wheel = { hold = \"KEY_TAB\", aim = \"gyro\", back = true }",
        "wheel = { hold = \"BTN_TL\", aim = \"gyro\", reach = 100 }",
    ] {
        let file = WHEEL_GAME.replace("clockwise = { scroll = 1 }", wheel);
        let mut rig = Rig::new(&file);
        rig.click("game");
        rig.click_id("change-0".into());
        rig.type_into("title", "s");
        rig.finish();
        rig.click("Save");
        assert_eq!(rig.file().unwrap(), file.replace("\"Zoom\"", "\"Zooms\""));
    }
}

#[test]
fn what_the_page_no_longer_shows_of_a_wheel_is_no_change() {
    for (wheel, aim) in [
        ("{ hold = \"KEY_TAB\", aim = \"cursor\" }", Aim::Cursor),
        ("{ hold = \"BTN_TL\", aim = \"left-stick\" }", Aim::LeftStick),
    ] {
        let file = WHEEL_GAME.replace("clockwise = { scroll = 1 }", &format!("wheel = {wheel}"));
        let mut rig = Rig::new(&file);
        rig.click("game");
        rig.click_id("change-0".into());
        rig.click_id("aim-mouse".into());
        rig.click_id("back".into());
        if aim == Aim::LeftStick {
            rig.send(vec![Message::Reach("300".into())]);
        }
        assert!(rig.window.is_changed());
        if aim.is_stick() {
            choose_stick(&mut rig, aim);
        } else {
            rig.click_id(format!("aim-{}", aim.name()));
        }
        assert!(!rig.window.is_changed(), "{wheel}");
    }
}

/// Only Linux has a way to add one that games see.
const HAS_CONTROLLER: bool = cfg!(target_os = "linux");
/// Behind a wheel that does nothing on this system.
const ELSEWHERE: &str = if HAS_CONTROLLER { "" } else { ", only works on Linux" };
const NOTE: &str = "odial has no controller on Windows, so this does nothing here. Choose a key \
                    or a button of the mouse, and the cursor or the mouse.";

#[test]
fn a_wheel_in_the_list_says_if_it_only_works_on_linux() {
    for (wheel, expected) in [
        ("{ hold = \"KEY_TAB\" }", "Radial menu: Tab".to_owned()),
        ("{ hold = \"BTN_TL\" }", format!("Radial menu: LB (Xbox controller){ELSEWHERE}")),
        ("{ hold = \"KEY_Q\", aim = \"left-stick\" }", format!("Radial menu: Q{ELSEWHERE}")),
        (
            "{ hold = \"BTN_TR\", aim = \"cursor\" }",
            format!("Radial menu: RB (Xbox controller){ELSEWHERE}"),
        ),
    ] {
        let file = WHEEL_GAME.replace("clockwise = { scroll = 1 }", &format!("wheel = {wheel}"));
        let mut rig = Rig::new(&file);
        rig.click("game");
        assert!(rig.shows(&expected), "{expected}");
    }
}

/// Chooses a stick on the page, where it can be there from the file without working.
fn choose_stick(rig: &mut Rig, stick: Aim) {
    if HAS_CONTROLLER {
        rig.click_id(format!("aim-{}", stick.name()));
    } else {
        rig.send(vec![Message::Aim(stick)]);
    }
}

/// The ways to point that the page has, by their names in the file.
fn aims(rig: &Rig) -> Vec<&'static str> {
    let names = Aim::ALL.map(Aim::name).into_iter();
    names.filter(|name| rig.ui().find(selector::id(format!("aim-{name}"))).is_ok()).collect()
}

/// Those with this one, if it is not there anyway.
fn with(other: Option<&'static str>) -> Vec<&'static str> {
    let is_there = |name: &&str| {
        HAS_CONTROLLER || !name.contains("stick") || other.is_some_and(|other| other == *name)
    };
    Aim::ALL.map(Aim::name).into_iter().filter(is_there).collect()
}

#[test]
fn a_new_wheel_only_has_what_works_here() {
    let mut rig = Rig::new(WHEEL_GAME);
    rig.click("game");
    rig.click("Add function");
    rig.click("Radial menu");
    assert_eq!(aims(&rig), with(None));
    assert!(!rig.shows(NOTE));
}

#[test]
fn a_controller_from_the_file_is_shown_until_something_else_is_chosen() {
    for (wheel, stick) in [
        ("{ hold = \"BTN_TL\" }", "right-stick"),
        ("{ hold = \"KEY_Q\", aim = \"left-stick\" }", "left-stick"),
    ] {
        let file = WHEEL_GAME.replace("clockwise = { scroll = 1 }", &format!("wheel = {wheel}"));
        let mut rig = Rig::new(&file);
        rig.click("game");
        rig.click_id("change-0".into());
        assert_eq!(aims(&rig), with(Some(stick)), "{wheel}");
        assert_eq!(rig.shows(NOTE), !HAS_CONTROLLER, "{wheel}");
        assert!(!rig.window.is_changed());

        rig.click_id("aim-cursor".into());
        assert_eq!(aims(&rig), with(None), "{wheel}");
        let is_still_held = wheel.contains("BTN_TL");
        assert_eq!(rig.shows(NOTE), !HAS_CONTROLLER && is_still_held, "{wheel}");
        rig.send(vec![Message::Hold("BTN_MIDDLE".into())]);
        assert!(!rig.shows(NOTE), "{wheel}");
        rig.finish();
        rig.click("Save");
        let wheel = rig.saved("game")[0].wheel.unwrap();
        assert_eq!((wheel.hold, wheel.aim), (Key::BTN_MIDDLE, Aim::Cursor));
    }
}

/// Then another button is not enough, and the page has to go on saying so.
#[test]
fn a_stick_that_the_file_names_stays_with_another_button() {
    let wheel = "wheel = { hold = \"BTN_TL\", aim = \"right-stick\" }";
    let mut rig = Rig::new(&WHEEL_GAME.replace("clockwise = { scroll = 1 }", wheel));
    rig.click("game");
    rig.click_id("change-0".into());
    rig.send(vec![Message::Hold("BTN_MIDDLE".into())]);
    assert_eq!(aims(&rig), with(Some("right-stick")));
    assert_eq!(rig.shows(NOTE), !HAS_CONTROLLER);
    rig.click_id("aim-mouse".into());
    assert_eq!(aims(&rig), with(None));
    assert!(!rig.shows(NOTE));
}

#[test]
fn the_page_does_not_promise_a_controller_where_there_is_none() {
    const PROMISE: &str = "For games with a controller. There is a virtual one for it as long as \
                           this is in use. Start the game afterwards, because many only look for a \
                           controller then.";
    let mut rig = Rig::new(WHEEL_GAME);
    rig.click("game");
    rig.click_id("change-0".into());
    rig.click_id("for-wheel".into());
    rig.send(vec![Message::Hold("BTN_TL".into())]);
    assert_eq!((rig.shows(PROMISE), rig.shows(NOTE)), (HAS_CONTROLLER, !HAS_CONTROLLER));
}

/// The right stick was never chosen. It came with the button.
#[test]
fn a_stick_goes_with_the_button_of_its_controller() {
    let file = WHEEL_GAME.replace("clockwise = { scroll = 1 }", "wheel = { hold = \"BTN_TL\" }");
    let mut rig = Rig::new(&file);
    rig.click("game");
    rig.click_id("change-0".into());
    rig.send(vec![Message::Hold("BTN_MIDDLE".into())]);
    assert_eq!(aims(&rig), with(None));
    assert!(!rig.shows(NOTE));
    rig.finish();
    rig.click("Save");
    assert_eq!(rig.saved("game")[0].wheel.unwrap().aim, Aim::Cursor);
}

#[test]
fn the_list_has_the_buttons_that_there_are_here() {
    let of_the_mouse = buttons_for(None).iter().filter(|name| !is_of_controller(name)).count();
    assert_eq!(of_the_mouse, if cfg!(target_os = "windows") { 5 } else { 8 });
    let of_a_controller = buttons_for(None).len() - of_the_mouse;
    assert_eq!(of_a_controller, if HAS_CONTROLLER { 17 } else { 0 });
    // What is chosen already is always there, and only once.
    for hold in ["KEY_TAB", "BTN_TASK", "BTN_SIDE", "BTN_TL"] {
        let names = buttons_for(Some(hold));
        assert_eq!(names.iter().filter(|name| **name == hold).count(), 1, "{hold}");
    }
    assert_eq!(buttons_for(Some("KEY_TAB"))[0], "KEY_TAB");
}

fn is_of_controller(name: &str) -> bool {
    odial::config::Wheel::GAMEPAD.contains(&name.parse().unwrap())
}

#[test]
fn a_button_that_a_mouse_does_not_have_here_stays_in_the_file() {
    let wheel = "wheel = { hold = \"BTN_TASK\" }";
    let file = WHEEL_GAME.replace("clockwise = { scroll = 1 }", wheel);
    let mut rig = Rig::new(&file);
    rig.click("game");
    assert!(rig.shows("Radial menu: Mouse button 8"));
    rig.click_id("change-0".into());
    rig.type_into("title", "s");
    rig.finish();
    rig.click("Save");
    assert_eq!(rig.file().unwrap(), file.replace("\"Zoom\"", "\"Zooms\""));
}
