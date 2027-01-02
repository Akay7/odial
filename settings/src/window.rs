//! What the window shows and what happens on a click. It reaches the disk only to load and save
//! the file; everything else that leaves the window is an `Effect` for `main`.
//!
//! How things look is in `colours`, and what they are called on each system in `platform::words`.

use std::fmt;
use std::mem;
use std::path::PathBuf;

use iced::keyboard::key::Physical;
use iced::widget::scrollable::{self, Scrollbar};
use iced::widget::text::{IntoFragment, Wrapping};
use iced::widget::{
    self, Button, Column, Row, Scrollable, Text, TextInput, Toggler, column, container, mouse_area,
    opaque, pick_list, radio, row, rule, space, stack, text,
};
use iced::{Center, Element, Fill, Shrink, Theme, padding, theme, window};
use odial::config::{self, Aim, HIDE_AFTER, Modifier, REACHES, Size, Style};
use odial::preview::{self, Current};

use crate::applications::{Application, bare, name_in_title, recognise};
use crate::colours::Colours;
use crate::document::{Action, App, Document, Function, Menu, Use, Wheel};
use crate::keys::{Recorder, button_label, buttons_for, is_kept_part, is_of_controller, label};
use crate::platform::{applications, words};
use crate::{file, layouts, presets};

/// When a function does something.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Slot {
    Right,
    Left,
    Press,
}

/// What keys are recorded for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Recorded {
    Shortcut(Slot),
    /// The one that opens a radial menu.
    Wheel,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActionKind {
    Shortcut,
    Command,
    ScrollUp,
    ScrollDown,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Effect {
    /// Make odial use the saved file.
    Apply,
    /// Start odial when the user signs in, or no longer.
    StartAtSignIn(bool),
    /// Show the page of Windows on which that is switched off for all accounts.
    OpenStartupApps,
    Close,
    /// The window asks something. The user has to see that, and keys must not reach any field.
    Ask,
    /// Move `SEARCH_LIST` to this position.
    Scroll(f32),
}

#[derive(Debug, Clone)]
pub enum Message {
    Choose(Menu),
    /// The page for the dial on the screen.
    OpenScreen,
    ShowDial(bool),
    Style(Style),
    Size(Size),
    /// Whether an unused dial leaves the screen.
    LeaveScreen(bool),
    /// After how long, as it was entered.
    Seconds(String),
    StartAtSignIn(bool),
    OpenStartupApps,
    /// The user has clicked on the dial while they were there.
    Recalled(Current),
    AddApp,
    Search(String),
    /// Whether to list only the programs that have a layout.
    OnlyReadyMade(bool),
    /// The position of the list.
    Scrolled(f32),
    /// By its place in the list of installed programs.
    PickApp(usize),
    /// The answers to whether to add the app that was used last, and its name.
    AddCurrent,
    NotNow,
    AppName(String),
    RemoveApp(usize),
    /// Whether the dial appears on the screen for the open app.
    ShowFor(usize, bool),
    /// Whether the open app has the dial of Windows instead of that of odial.
    WindowsDial(usize, bool),
    /// Whether the dial is on the screen while the function on the page is used.
    ShowFunction(bool),
    AddGroup,
    /// Another name for the open group.
    Rename,
    AddFunction,
    /// By its place in the list of ready-made functions.
    PickPreset(usize),
    OwnFunction,
    /// A new function that is for a radial menu.
    OwnWheel,
    Change(usize),
    Delete(usize),
    Move(usize, usize),
    Title(String),
    /// What the function is for.
    Use(Use),
    /// What opens its radial menu, by the name of the button, what points in it, and how far, as
    /// that was entered.
    Hold(String),
    Aim(Aim),
    Reach(String),
    /// Whether the mouse goes back afterwards.
    Back(bool),
    /// The key that has to be held to use the function without opening it.
    Modifier(Option<Modifier>),
    ActionKind(Slot, ActionKind),
    Command(Slot, String),
    Record(Recorded),
    CancelRecording,
    KeyPressed(Physical),
    KeyReleased(Physical),
    Done,
    Cancel,
    /// Back to what odial brings: the open function, only on its page, or the open menu.
    ResetFunction,
    ResetMenu,
    Save,
    /// Whether odial uses what was saved, or why that failed.
    Applied(Result<bool, String>),
    /// Keys released from now on are not reported.
    FocusLost,
    CloseRequested,
    SaveAndClose,
    CloseWithoutSaving,
    KeepEditing,
    /// Light or dark, on a desktop without KDE's colours.
    Mode(theme::Mode),
    /// The desktop has other colours now.
    Colours(Colours),
    /// The installed programs, if finding them took longer than opening the window.
    Programs(Vec<Application>),
    /// Why odial does not react, and what the user can do about it. `None` if it can.
    InTheWay(Option<String>),
    /// Whether odial starts when the user signs in. `None` if nothing was set up for that here.
    StartsAtSignIn(Option<Start>),
    /// What was asked for, and why it failed.
    StartChanged(bool, Result<(), String>),
    /// Or why Windows does not show them.
    StartupAppsOpened(Result<(), String>),
    /// The window is on the screen, or has got or lost the focus. Only for `platform::window`.
    Opened(window::Id),
    Focused(window::Id),
    Unfocused(window::Id),
}

/// Whether odial starts when the user signs in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Start {
    On,
    /// The user does not want it for their account.
    Off,
    /// An administrator does not want it, so the user cannot change it.
    OffForAll,
}

pub struct Window {
    path: PathBuf,
    /// The content of the file that the changes are based on.
    original: String,
    /// Missing if odial cannot read the file.
    document: Option<Document>,
    programs: Vec<Application>,
    /// Which of the programs have a layout.
    ready_made: Vec<bool>,
    search: Search,
    menu: Menu,
    page: Page,
    notice: Option<String>,
    /// Whether the window asks what to do with the changes.
    is_asking: bool,
    /// Whether to close as soon as odial has read what was saved.
    is_closing: bool,
    /// How often `Effect::Apply` has not been answered yet.
    applying: usize,
    /// Saved menus that odial may not have read yet.
    unread: Option<String>,
    /// The apps in the last draft, which odial means by their places.
    drafted: Vec<App>,
    in_the_way: Option<String>,
    /// `None` if there is nothing to say about it.
    starts_at_sign_in: Option<Start>,
    /// The window that was used last.
    current: config::Window,
    /// While the window asks whether to add that one.
    adding: Option<Addition>,
    colours: Colours,
}

/// Stays when the user leaves the page.
#[derive(Default)]
struct Search {
    text: String,
    only_ready_made: bool,
    position: f32,
}

impl Search {
    /// The list is another one now, so it starts at its top.
    fn restart(&mut self) -> Option<Effect> {
        (std::mem::take(&mut self.position) > 0.0).then_some(Effect::Scroll(0.0))
    }
}

enum Page {
    Functions,
    AddApp,
    AddFunction,
    Edit(Box<Editor>),
    /// The name of a new group, or of the open one, or of the open app.
    Name {
        original: Option<String>,
        title: String,
    },
    /// The dial on the screen.
    Screen {
        /// As entered, which can be wrong. `None` if the dial stays.
        seconds: Option<String>,
    },
}

impl Window {
    pub fn new(path: PathBuf, programs: Vec<Application>) -> Self {
        let loaded = file::load(&path).and_then(|original| {
            let document = Document::parse(&original)
                .map_err(|error| format!("{} has a mistake: {error}", path.display()))?;
            Ok((original, document))
        });
        let (original, document, notice) = match loaded {
            Ok((original, document)) => (original, Some(document), None),
            Err(error) => (String::new(), None, Some(error)),
        };
        Self {
            path,
            original,
            document,
            ready_made: which_have_layouts(&programs),
            search: Search::default(),
            programs,
            menu: Menu::Normal,
            page: Page::Functions,
            notice,
            is_asking: false,
            is_closing: false,
            applying: 0,
            unread: None,
            drafted: Vec::new(),
            in_the_way: None,
            starts_at_sign_in: None,
            current: config::Window::default(),
            adding: None,
            colours: Colours::BREEZE_LIGHT,
        }
    }

    pub fn with_colours(self, colours: Colours) -> Self {
        Self { colours, ..self }
    }

    /// Starts with the menu that the file has for what the user came from.
    pub fn opened_on(mut self, current: Current) -> Self {
        self.current = current.window;
        if let config::Menu::App(index) = current.menu
            && self.document.as_ref().is_some_and(|document| document.is_menu(Menu::App(index)))
        {
            self.menu = Menu::App(index);
        }
        self.adding = self.addition();
        self
    }

    /// What the dial should have now, or `None` if that is not possible.
    pub fn draft(&mut self) -> Option<preview::Draft> {
        let document = self.document.as_ref()?;
        let mut draft = document.draft(self.menu)?;
        if !document.is_changed() {
            draft.text = self.unread.clone();
        }
        self.drafted = document.drafted_apps();
        Some(draft)
    }

    pub fn colours(&self) -> &Colours {
        &self.colours
    }

    pub fn theme(&self) -> Theme {
        self.colours.theme()
    }

    pub fn notice(&self) -> Option<&str> {
        self.notice.as_deref()
    }

    /// Whether keys belong to a shortcut now.
    pub fn is_recording(&self) -> bool {
        matches!(&self.page, Page::Edit(editor) if editor.recording.is_some())
    }

    /// Whether the window waits for an answer about the changes.
    pub fn is_asking(&self) -> bool {
        self.is_asking
    }

    /// Whether the window asks to add the app that was used last.
    pub fn is_adding(&self) -> bool {
        self.adding.is_some() && !self.is_asking
    }

    /// `None` if there is nothing to ask.
    fn addition(&self) -> Option<Addition> {
        Addition::of(self.document.as_ref()?, &self.programs, &self.current)
    }

    /// Whether something would be lost by closing the window.
    pub fn is_changed(&self) -> bool {
        self.is_editing() || self.document.as_ref().is_some_and(Document::is_changed)
    }

    /// Whether something has been entered that is not in the document.
    fn is_editing(&self) -> bool {
        match &self.page {
            Page::Edit(editor) => editor.is_changed(),
            Page::Name { original, title } => title != original.as_deref().unwrap_or_default(),
            Page::Screen { .. } => self.is_time_wrong(),
            _ => false,
        }
    }

    /// Whether the page has to be finished before the changes are complete.
    fn is_unfinished(&self) -> bool {
        self.is_form() || self.is_time_wrong()
    }

    /// What the button says that finishes the form.
    fn finish(&self) -> &'static str {
        let is_new = match &self.page {
            Page::Edit(editor) => editor.index.is_none(),
            Page::Name { original, .. } => original.is_none(),
            _ => false,
        };
        if is_new { "Add to menu" } else { "Keep changes" }
    }

    fn unfinished(&self) -> String {
        format!("Choose {} or Cancel first.", self.finish())
    }

    /// Whether the page ends with a button that finishes it, and one to cancel.
    fn is_form(&self) -> bool {
        matches!(self.page, Page::Edit(_) | Page::Name { .. })
    }

    /// Whether the page is for the name of the open app, and not for that of a group.
    fn is_renaming_app(&self) -> bool {
        let is_old = matches!(self.page, Page::Name { original: Some(_), .. });
        is_old && matches!(self.menu, Menu::App(_))
    }

    /// Whether something else than a time was entered. It is not in the document then.
    fn is_time_wrong(&self) -> bool {
        let Page::Screen { seconds: Some(entered) } = &self.page else { return false };
        whole_seconds(entered).is_none()
            && self
                .document
                .as_ref()
                .is_some_and(|document| seconds(document) != Some(entered.clone()))
    }

    pub fn update(&mut self, message: Message) -> Option<Effect> {
        match message {
            Message::Recalled(Current { menu, window }) => {
                if self.is_asking {
                    return None;
                }
                self.current = window;
                let addition = self.addition();
                let document = self.document.as_ref()?;
                let place = match menu {
                    config::Menu::App(place) => self.drafted.get(place),
                    config::Menu::Others => None,
                };
                let place = place.and_then(|app| document.place_of(app));
                // odial does not know those without functions.
                let place = place.or_else(|| document.app_for_window(&self.current));
                let menu = place.map_or(Menu::Normal, Menu::App);
                let is_other_menu = menu != self.menu.outer();
                if self.is_form() {
                    if is_other_menu || addition.is_some() {
                        self.notice = Some(self.unfinished());
                    }
                    return None;
                }
                let before = self.adding.take();
                let leaves_page =
                    addition.is_some() && matches!(self.page, Page::AddApp | Page::Screen { .. });
                if is_other_menu || leaves_page {
                    self.update(Message::Choose(menu));
                }
                if self.is_time_wrong() {
                    return None;
                }
                // With the name that was entered, if it is still the same app.
                let is_same = |before: &Addition| {
                    before.name != before.suggested
                        && addition.as_ref().is_some_and(|new| new.pattern == before.pattern)
                };
                self.adding = before.filter(is_same).or(addition);
                return self.adding.is_some().then_some(Effect::Ask);
            }
            Message::Applied(result) => {
                self.applying = self.applying.saturating_sub(1);
                if self.applying > 0 {
                    // The last answer is the one that counts.
                    return None;
                }
                let is_closing = std::mem::take(&mut self.is_closing);
                if is_closing && result.is_ok() && !self.is_changed() {
                    return Some(Effect::Close);
                }
                // Otherwise odial still has the older file.
                if let Ok(true) = result {
                    self.unread = None;
                }
                // It comes later, when there may be other news.
                if result.is_ok() && self.notice.as_deref() != Some(SAVED) {
                    return None;
                }
                self.notice = Some(match result {
                    Ok(true) => "Saved. The dial uses it now.".into(),
                    Ok(false) => "Saved. odial does not run as a service, so start it again to \
                                  use the changes."
                        .into(),
                    Err(error) => format!("Saved, but odial does not use it yet: {error}"),
                });
                return None;
            }
            Message::CloseRequested if self.is_changed() => {
                if let Page::Edit(editor) = &mut self.page {
                    editor.recording = None;
                }
                self.is_asking = true;
                return Some(Effect::Ask);
            }
            Message::SaveAndClose => return self.save_and_close(),
            Message::CloseRequested | Message::CloseWithoutSaving => return Some(Effect::Close),
            Message::KeepEditing => {
                self.is_asking = false;
                return None;
            }
            Message::Mode(mode) => {
                let is_dark = mode == theme::Mode::Dark;
                self.colours = if is_dark { Colours::BREEZE_DARK } else { Colours::BREEZE_LIGHT };
                return None;
            }
            Message::Colours(colours) => {
                self.colours = colours;
                return None;
            }
            Message::Programs(programs) => {
                self.ready_made = which_have_layouts(&programs);
                self.programs = programs;
                // The app in the question can be one of them.
                if self.adding.as_ref().is_some_and(|adding| adding.name == adding.suggested) {
                    self.adding = self.addition();
                }
                return None;
            }
            Message::InTheWay(reason) => {
                self.in_the_way = reason;
                return None;
            }
            Message::StartsAtSignIn(starts) => {
                self.starts_at_sign_in = starts;
                return None;
            }
            Message::StartChanged(on, result) => {
                if let Err(error) = result {
                    self.notice = Some(format!("Not saved: {error}"));
                    return None;
                }
                self.starts_at_sign_in = Some(if on { Start::On } else { Start::Off });
                self.notice = Some(format!("{SAVED} {}", if on { STARTS } else { STARTS_NOT }));
                if !on {
                    return None;
                }
                // It starts odial if it does not run now.
                self.applying += 1;
                return Some(Effect::Apply);
            }
            Message::StartupAppsOpened(result) => {
                if let Err(error) = result {
                    self.notice = Some(format!("Windows does not open Startup Apps: {error}"));
                }
                return None;
            }
            Message::Opened(_) | Message::Focused(_) | Message::Unfocused(_) => return None,
            // Such as keys, which a field behind the dialog still gets.
            _ if self.is_asking => return None,
            Message::AppName(text) => {
                if let Some(Addition { name, .. }) = &mut self.adding {
                    *name = text;
                }
                return None;
            }
            Message::NotNow => {
                self.adding = None;
                return None;
            }
            Message::AddCurrent => {
                let document = self.document.as_mut()?;
                let addition = self.adding.take_if(|addition| addition.is_complete())?;
                let app = match addition.program {
                    Some(index) => add_program(document, self.programs.get(index)?),
                    None => document.add_named_app(addition.name.trim(), &addition.pattern),
                };
                self.open(Menu::App(app));
                return None;
            }
            _ if self.adding.is_some() => return None,
            _ => {}
        }
        if matches!(message, Message::Choose(_) | Message::OpenScreen | Message::AddApp)
            && self.is_editing()
        {
            let is_time = matches!(self.page, Page::Screen { .. });
            let first = if is_time { WRONG_TIME.into() } else { self.unfinished() };
            self.notice = Some(first);
            return None;
        }
        let document = self.document.as_mut()?;
        // Two quick clicks can arrive before the window is drawn again, so an index may be old.
        let functions = document.functions(self.menu).len();
        match message {
            Message::Choose(menu) => {
                if document.is_menu(menu) {
                    self.open(menu);
                }
            }
            Message::OpenScreen => {
                self.page = Page::Screen { seconds: seconds(document) };
                self.notice = None;
            }
            Message::AddApp => {
                self.page = Page::AddApp;
                self.notice = None;
                let position = self.search.position;
                return (position > 0.0).then_some(Effect::Scroll(position));
            }
            Message::Search(text) => {
                self.search.text = text;
                return self.search.restart();
            }
            Message::OnlyReadyMade(only) => {
                self.search.only_ready_made = only;
                return self.search.restart();
            }
            Message::Scrolled(position) => self.search.position = position,
            Message::PickApp(index) => {
                let program = self.programs.get(index)?;
                if document.app_for(&program.classes).is_some() {
                    return None;
                }
                add_program(document, program);
                self.notice = None;
            }
            Message::RemoveApp(index) => {
                if self.menu == Menu::App(index) {
                    document.remove_app(index);
                    self.open(Menu::Normal);
                }
            }
            Message::ShowFor(index, show) => {
                if self.menu == Menu::App(index) {
                    document.show_for(index, show);
                    self.notice = None;
                }
            }
            Message::WindowsDial(index, on) => {
                // Not below a form, whose new group nobody would see.
                if self.menu == Menu::App(index) && matches!(self.page, Page::Functions) {
                    if on {
                        // Nobody would see what keeps the menu from being saved.
                        document.remove_empty_groups(self.menu);
                    }
                    document.use_windows_dial(index, on);
                    self.notice = None;
                }
            }
            Message::AddGroup => {
                if matches!(self.menu, Menu::Group { .. }) {
                    return None;
                }
                self.page = Page::Name { original: None, title: String::new() };
            }
            Message::Rename => {
                let name = match self.menu {
                    Menu::Normal => return None,
                    Menu::App(index) => {
                        let app = document.apps().into_iter().nth(index)?;
                        self.app_name(&app)
                    }
                    Menu::Group { index, .. } => {
                        document.functions(self.menu.outer()).into_iter().nth(index)?.title
                    }
                };
                self.page = Page::Name { original: Some(name.clone()), title: name };
            }
            Message::AddFunction => self.page = Page::AddFunction,
            Message::PickPreset(index) => {
                document.add_function(self.menu, presets::all().get(index)?);
                self.open(self.menu);
            }
            Message::OwnFunction => self.page = Page::Edit(Box::new(Editor::new(None))),
            Message::OwnWheel => self.page = Page::Edit(Box::new(Editor::new_wheel())),
            Message::Change(index) => {
                let function = document.functions(self.menu).into_iter().nth(index)?;
                if function.functions.is_some() {
                    return None;
                }
                self.page = Page::Edit(Box::new(Editor::new(Some((index, function)))));
            }
            Message::Delete(index) => {
                if index < functions {
                    document.remove_function(self.menu, index);
                    self.notice = None;
                }
            }
            Message::Move(from, to) => {
                if from.max(to) < functions {
                    document.move_function(self.menu, from, to);
                    self.notice = None;
                }
            }
            Message::Done => match &self.page {
                Page::Edit(editor) => match editor.function() {
                    Ok(function) => {
                        match editor.index {
                            Some(index) => document.set_function(self.menu, index, &function),
                            None => document.add_function(self.menu, &function),
                        }
                        self.open(self.menu);
                    }
                    Err(reason) => self.notice = Some(reason.into()),
                },
                Page::Name { title, .. } if title.trim().is_empty() => {
                    let what = if self.is_renaming_app() { "app" } else { "group" };
                    self.notice = Some(format!("Give the {what} a name."));
                }
                Page::Name { original, title } => {
                    let title = title.trim();
                    match (self.menu, original) {
                        (Menu::Group { index, .. }, _) => {
                            let menu = self.menu.outer();
                            let group = document.functions(menu).into_iter().nth(index)?;
                            let group = Function { title: title.into(), ..group };
                            document.set_function(menu, index, &group);
                            self.open(self.menu);
                        }
                        (Menu::App(index), Some(original)) => {
                            if title != original.trim() {
                                let title = title.to_owned();
                                let app = document.apps().into_iter().nth(index)?;
                                let shown = self.app_name(&App { name: None, ..app });
                                let document = self.document.as_mut()?;
                                document.rename_app(index, &title, &shown);
                            }
                            self.open(self.menu);
                        }
                        _ => {
                            document.add_function(self.menu, &presets::group(title));
                            self.open(self.menu.group(functions));
                        }
                    }
                }
                _ => {}
            },
            Message::Cancel => self.open(self.menu),
            Message::ResetFunction => {
                let Page::Edit(editor) = &mut self.page else { return None };
                editor.reset(document.default_function(self.menu, &editor.original.title)?);
                self.notice = None;
            }
            Message::ResetMenu => {
                if matches!(self.page, Page::Functions) {
                    document.reset(self.menu);
                    self.notice = None;
                }
            }
            Message::Save => return self.save(),
            Message::StartAtSignIn(on) => return Some(Effect::StartAtSignIn(on)),
            Message::OpenStartupApps => return Some(Effect::OpenStartupApps),
            Message::Modifier(key) => {
                let Page::Edit(editor) = &mut self.page else { return None };
                let other =
                    key.and_then(|key| document.other_with_key(self.menu, editor.index, key));
                self.notice = key.zip(other).map(|(key, (group, title))| {
                    let place = group.map(|group| format!(" in the group {group}"));
                    let place = place.unwrap_or_default();
                    format!("{title}{place} already has the key {}.", key.label())
                });
                if self.notice.is_none() {
                    editor.modifier = key;
                }
            }
            message if matches!(self.page, Page::Screen { .. }) => {
                return self.change_screen(message);
            }
            message => match &mut self.page {
                Page::Edit(editor) => {
                    let about_keys = [words::KEPT_SHORTCUT, Some(ONE_KEY)];
                    if about_keys.contains(&self.notice.as_deref()) {
                        self.notice = None;
                    }
                    if let Some(news) = editor.update(message) {
                        self.notice = Some(news.into());
                    }
                }
                Page::Name { title, .. } => {
                    if let Message::Title(text) = message {
                        *title = text;
                    }
                }
                _ => {}
            },
        }
        None
    }

    fn open(&mut self, menu: Menu) {
        self.menu = menu;
        self.page = Page::Functions;
        self.notice = None;
    }

    /// Stays open, with a reason, if something is missing or wrong.
    fn save_and_close(&mut self) -> Option<Effect> {
        self.is_asking = false;
        // The window is about to close, or has a reason to show.
        self.adding = None;
        if self.is_form() {
            let what = if self.is_editing() { Message::Done } else { Message::Cancel };
            self.update(what);
        }
        let effect = self.save();
        self.is_closing = effect.is_some();
        effect
    }

    fn save(&mut self) -> Option<Effect> {
        if self.is_unfinished() {
            return None;
        }
        let document = self.document.as_ref()?;
        let saved = match self.empty_menu(document) {
            Some(reason) => Err(reason),
            None => match document.text() {
                Ok(text) => file::save(&self.path, &self.original, &text).map(|()| text),
                Err(error) => {
                    let apps = 0..document.apps().len();
                    let hidden: Vec<_> =
                        apps.filter(|index| is_left_to_windows(document, *index)).collect();
                    let is_hidden = document.is_refused_for(&hidden);
                    Err(if is_hidden { format!("{error}{OWN_DIAL_HIDES}") } else { error })
                }
            },
        };
        match saved {
            Ok(text) => {
                if let Some(document) = &mut self.document {
                    document.mark_saved(&text);
                }
                self.unread = Some(text.clone());
                self.original = text;
                self.notice = Some(SAVED.into());
                self.applying += 1;
                Some(Effect::Apply)
            }
            Err(error) => {
                self.notice = Some(format!("Not saved: {error}"));
                None
            }
        }
    }

    /// Changes the dial on the screen, and saves that at once. The menus are left as they are in
    /// the file, because a change to them can be half finished.
    fn change_screen(&mut self, message: Message) -> Option<Effect> {
        let document = self.document.as_mut()?;
        let Page::Screen { seconds: entered } = &mut self.page else { return None };
        if !document.is_dial_shown() && !matches!(message, Message::ShowDial(_)) {
            return None;
        }
        self.notice = None;
        if let Message::Seconds(text) = &message {
            *entered = Some(text.clone());
            whole_seconds(text)?;
        }
        let change = |document: &mut Document| match &message {
            Message::ShowDial(show) => document.show_dial(*show),
            // A click on what is chosen leaves the file as it is, which may be from another system.
            Message::Style(style) if *style == document.style().look() => {}
            Message::Style(style) => document.set_style(*style),
            Message::Size(size) => document.set_size(*size),
            Message::LeaveScreen(true) => document.set_hide_after(HIDE_AFTER as u32),
            Message::LeaveScreen(false) => document.set_hide_after(0),
            Message::Seconds(text) => {
                document.set_hide_after(whole_seconds(text).expect("checked before"));
            }
            _ => {}
        };
        let mut new = document.without_changes();
        change(&mut new);
        let mut effect = None;
        if new.is_changed() {
            let saved = new.text().and_then(|text| {
                file::save(&self.path, &self.original, &text)?;
                Ok(text)
            });
            match saved {
                Ok(text) => {
                    document.mark_change_saved(new, &text, change);
                    self.original = text;
                    self.notice = Some(SAVED.into());
                    effect = Some(Effect::Apply);
                    self.applying += 1;
                }
                Err(error) => self.notice = Some(format!("Not saved: {error}")),
            }
        }
        if effect.is_none() || !matches!(message, Message::Seconds(_)) {
            // Also corrects what could not be saved.
            *entered = seconds(document);
        }
        effect
    }

    /// What to do about an application or a group without functions, if there is one.
    fn empty_menu(&self, document: &Document) -> Option<String> {
        let of_group = |menu, owner: &str| {
            let functions = document.functions(menu);
            let is_empty = |function: &&Function| {
                function.functions.as_ref().is_some_and(Vec::is_empty)
                    && !document.is_saved(menu, function)
            };
            let group = functions.iter().find(is_empty);
            let title = &group?.title;
            Some(format!(
                "the group {title} in the menu for {owner} has no functions. Add one, or delete \
                 the group."
            ))
        };
        let apps = document.apps();
        let of_app = apps.iter().enumerate().find_map(|(index, app)| {
            let menu = Menu::App(index);
            let name = self.app_name(app);
            if document.functions(menu).is_empty() && !document.can_be_empty(index) {
                return Some(format!("{name} has no functions. Add one, or remove the app."));
            }
            of_group(menu, &name)
        });
        of_app.or_else(|| of_group(Menu::Normal, "all other apps"))
    }

    /// The name in the file, those of the programs, or what stands in the file for those that
    /// are not installed.
    fn app_name(&self, app: &App) -> String {
        if let Some(name) = &app.name {
            return name.clone();
        }
        // As this window adds them.
        if app.titles.is_empty()
            && let Some(program) =
                self.programs.iter().find(|program| program.patterns() == app.patterns)
        {
            return program.name.clone();
        }
        let mut names: Vec<&str> = Vec::new();
        for pattern in &app.patterns {
            let program = recognise(&self.programs, std::slice::from_ref(pattern));
            let name = program.map_or(bare(pattern), |program| program.name.as_str());
            if !names.contains(&name) {
                names.push(name);
            }
        }
        names.extend(app.titles.iter().map(String::as_str));
        if names.is_empty() {
            // Recognised by something that only a later version knows.
            return "Unknown app".into();
        }
        names.join(", ")
    }

    pub fn view(&self) -> Element<'_, Message> {
        let colours = self.colours;
        let Some(document) = &self.document else {
            let mistake = container(text(self.notice.as_deref().unwrap_or_default())).padding(24);
            return column![].push(self.view_reason()).push(mistake).into();
        };
        let page = match &self.page {
            Page::Functions => self.view_functions(document),
            Page::AddApp => self.view_programs(document),
            Page::AddFunction => view_presets(self.colours),
            Page::Edit(editor) => {
                let default = document.default_function(self.menu, &editor.original.title);
                let is_shown = document.is_dial_shown()
                    && match self.menu.outer() {
                        Menu::App(index) => document.is_shown_for(index),
                        _ => true,
                    };
                let (finish, default) = (self.finish(), default.as_ref());
                editor.view(finish, default, is_shown, self.colours, self.is_asking)
            }
            Page::Screen { seconds } => self.view_screen(document, seconds.as_deref()),
            Page::Name { original, title } => {
                let is_empty = original.is_none() || document.functions(self.menu).is_empty();
                let (heading, when) = match original {
                    _ if self.is_renaming_app() => ("Rename app", ONLY_HERE),
                    None => ("New group", USED_LATER),
                    Some(_) if is_empty => ("Rename group", USED_LATER),
                    Some(_) => ("Rename group", USED),
                };
                view_name(heading, title, self.finish(), when, self.colours)
            }
        };
        let page = container(page).padding(24).width(Fill);
        // The search has its own list to scroll.
        let is_search = matches!(self.page, Page::AddApp);
        let content = if is_search { page } else { container(scroll(page, colours).height(Fill)) };
        let is_screen = matches!(self.page, Page::Screen { .. });
        let line = || rule::horizontal(1).style(move |_| colours.rule());
        let apps = (!is_screen).then(|| self.view_apps(document));
        let window = column![self.view_tabs(document, is_screen), line()]
            .push(self.view_reason())
            .push(view_ignored(document.ignored(), colours))
            .push(Row::new().push(apps).push(content.width(Fill)).height(Fill))
            .push(line())
            .push(self.view_bar());
        // Also a stack without the dialog, so that the window keeps its scroll positions.
        let adding = self.adding.as_ref().filter(|_| self.is_adding());
        stack![window]
            .push(self.is_asking.then(|| self.view_question()))
            .push(adding.map(|addition| self.view_addition(addition)))
            .into()
    }

    /// Why odial does not react, if it does not.
    fn view_reason(&self) -> Option<Element<'_, Message>> {
        self.in_the_way.as_deref().map(|reason| view_warning(reason, self.colours))
    }

    /// What is not saved, by name.
    fn unsaved(&self, document: &Document) -> Vec<String> {
        let apps = document.apps();
        let changed = |index: &usize| document.is_menu_unsaved(Menu::App(*index));
        let changed = (0..apps.len()).filter(changed).map(|index| self.app_name(&apps[index]));
        let removed = document.removed_apps().into_iter();
        let removed = removed.map(|app| format!("{} (removed)", self.app_name(app)));
        let others = document.is_menu_unsaved(Menu::Normal).then(|| "all other apps".into());
        changed.chain(removed).chain(others).collect()
    }

    fn view_tabs(&self, document: &Document, is_screen: bool) -> Element<'_, Message> {
        let colours = self.colours;
        let tab = |name, mark, is_chosen, message| {
            let content = row![text(name)].push(mark).spacing(6).align_y(Center);
            let tab = entry(content, is_chosen, colours).on_press(message);
            with_bar(tab, is_chosen, Side::Bottom, colours)
        };
        let mark = (!self.unsaved(document).is_empty()).then(|| text(MARK).size(9));
        let apps = tab("Apps", mark, !is_screen, Message::Choose(self.menu));
        let screen = tab("Dial on the screen", None, is_screen, Message::OpenScreen);
        container(row![apps, screen].spacing(4)).padding([8, 12]).into()
    }

    fn view_apps<'a>(&'a self, document: &Document) -> Element<'a, Message> {
        let colours = self.colours;
        let has_menu = !matches!(self.page, Page::AddApp);
        let entry = |name: String, menu| {
            let is_chosen = has_menu && menu == self.menu.outer();
            let mark = document.is_menu_unsaved(menu).then(|| text(MARK).size(9));
            let content = row![text(name).width(Fill)].push(mark).spacing(6).align_y(Center);
            let entry = entry(content, is_chosen, colours).width(Fill);
            with_bar(entry.on_press(Message::Choose(menu)), is_chosen, Side::Left, colours)
        };
        let apps = document.apps();
        let mut list = column![entry("All other apps".into(), Menu::Normal)].spacing(4);
        for (index, app) in apps.iter().enumerate() {
            list = list.push(entry(self.app_name(app), Menu::App(index)));
        }
        let add = plain_button(text("Add app"), colours).on_press(Message::AddApp);
        container(column![scroll(list, colours).height(Fill), add].spacing(12))
            .padding(12)
            .width(240)
            .height(Fill)
            .style(move |_| colours.list())
            .into()
    }

    fn view_functions<'a>(&'a self, document: &Document) -> Element<'a, Message> {
        let colours = self.colours;
        let apps = document.apps();
        let outer = match self.menu.outer() {
            Menu::App(index) => self.app_name(&apps[index]),
            _ => "all other apps".into(),
        };
        let name = match self.menu {
            Menu::Normal => "All other apps".into(),
            Menu::App(_) => outer.clone(),
            Menu::Group { index, .. } => {
                let group = document.functions(self.menu.outer()).into_iter().nth(index);
                group.map(|group| group.title).unwrap_or_default()
            }
        };
        let can_rename = self.menu != Menu::Normal;
        let (switches, remove, is_left) = match self.menu {
            Menu::App(index) => {
                let is_left = is_left_to_windows(document, index);
                let switches = view_switches(document, index, colours);
                (Some(switches), Some(Message::RemoveApp(index)), is_left)
            }
            _ => (None, None, false),
        };
        let is_group = matches!(self.menu, Menu::Group { .. });
        let comment = match self.menu {
            Menu::Normal => Some("The dial has this menu in every app that is not in the list."),
            Menu::App(_) if !is_left => Some("The dial has this menu while the app is active."),
            // The sentence about the dial of Windows, and the line above the title, say enough.
            _ => None,
        };
        let functions = document.functions(self.menu);
        let last = functions.len().saturating_sub(1);
        let mut list = Column::new().spacing(8);
        let unsaved = document.unsaved_functions(self.menu);
        if functions.is_empty() {
            list = list.push(text("No functions yet."));
        }
        for (index, function) in functions.iter().enumerate() {
            let small = |name, id: &str, message: Option<Message>| {
                container(small_button(name, colours).on_press_maybe(message))
                    .id(format!("{id}-{index}"))
            };
            let up = (index > 0).then(|| Message::Move(index, index - 1));
            let down = (index < last).then(|| Message::Move(index, index + 1));
            let key = function.modifier.map(|key| {
                let key = hint(key.label(), colours);
                container(key).padding([1, 6]).style(move |_| colours.view())
            });
            // Below a title that leaves no room for it.
            let title = row![text(function.title.clone())].push(key).spacing(8).align_y(Center);
            let description =
                column![title.wrap(), hint(describe(function), colours)].spacing(2).width(Fill);
            let mark = unsaved[index].then(|| hint("Not saved", colours));
            let entry = row![description].push(mark);
            let entry = entry.extend(
                [
                    small("Up", "up", up),
                    small("Down", "down", down),
                    match function.functions {
                        Some(_) => {
                            small("Open", "change", Some(Message::Choose(self.menu.group(index))))
                        }
                        None => small("Change", "change", Some(Message::Change(index))),
                    },
                    small("Delete", "delete", Some(Message::Delete(index))),
                ]
                .map(Into::into),
            );
            list = list.push(
                container(entry.spacing(6).align_y(Center))
                    .padding(12)
                    .style(move |_| colours.view()),
            );
        }
        let default = document.default_functions(self.menu);
        let can_reset = (!default.is_empty() && !is_left).then(|| default != functions);
        let heading = widget::responsive(move |space| {
            let name = heading(name.clone(), colours).wrapping(Wrapping::WordOrGlyph);
            let name = container(name).id("menu-name").width(Fill);
            let button = |name, message| plain_button(text(name), colours).on_press(message);
            let buttons = Row::new()
                .push(can_reset.map(|can| reset_button(Message::ResetMenu, can, colours)))
                .push(can_rename.then(|| button("Rename", Message::Rename)))
                .push(remove.clone().map(|message| button("Remove app", message)));
            let buttons = container(buttons.spacing(8)).id("menu-buttons");
            let comment = comment.map(|comment| hint(comment, colours));
            if space.width < WIDE {
                column![column![name].push(comment).spacing(4), buttons].spacing(12).into()
            } else {
                let name = row![name, buttons].spacing(8).align_y(Center);
                column![name].push(comment).spacing(4).into()
            }
        });
        let where_it_is = is_group.then(|| {
            let back = plain_button(text("Back"), colours);
            let back = back.on_press(Message::Choose(self.menu.outer()));
            let place = hint(format!("A group in the menu for {outer}"), colours);
            row![back, place].spacing(12).align_y(Center)
        });
        let add = main_button(text("Add function"), colours).on_press(Message::AddFunction);
        let add_group = (!is_group)
            .then(|| plain_button(text("Add group"), colours).on_press(Message::AddGroup));
        let add = row![add].push(add_group).spacing(8);
        // At the end, so that nothing moves when it goes.
        let tip = (!is_group && needs_tip(&functions)).then(|| hint(TIP, colours));
        Column::new()
            .push(where_it_is)
            .push(heading.height(Shrink))
            .push(switches)
            // odial does nothing of this while Windows has the dial.
            .push((!is_left).then(|| column![list, add].push(tip).spacing(16)))
            .spacing(16)
            .into()
    }

    fn view_screen<'a>(
        &'a self,
        document: &Document,
        seconds: Option<&'a str>,
    ) -> Element<'a, Message> {
        let colours = self.colours;
        let is_shown = document.is_dial_shown();
        let switch = |id: &'static str, label, is_on, message: Option<fn(bool) -> Message>| {
            container(switch(label, is_on, colours).on_toggle_maybe(message)).id(id)
        };
        let show = column![
            switch("show", "Show the dial on the screen", is_shown, Some(Message::ShowDial)),
            hint(
                format!(
                    "Without it, the dial on the touchpad works as before, but you do not see \
                     which function you have chosen. You find this window {}.",
                    words::PLACE
                ),
                colours
            ),
        ];
        let chosen = document.style().look();
        let styles = Style::LOOKS.into_iter().map(|style| {
            option(describe_style(style).0, style == chosen, colours)
                .on_press_maybe(is_shown.then_some(Message::Style(style)))
                .into()
        });
        let label =
            |label| text(label).color(if is_shown { colours.text } else { colours.quiet_text });
        let style = column![
            label("Style"),
            row(styles).spacing(6).wrap(),
            hint(describe_style(chosen).1, colours),
        ];
        let chosen = document.size();
        let sizes = Size::ALL.into_iter().map(|size| {
            let name = match size {
                Size::Normal => "Normal",
                Size::Compact => "Compact",
            };
            option(name, size == chosen, colours)
                .on_press_maybe(is_shown.then_some(Message::Size(size)))
                .into()
        });
        let size = column![label("Size"), row(sizes).spacing(6)];
        let change = is_shown.then_some(Message::LeaveScreen as fn(bool) -> Message);
        let mut leave = column![switch(
            "leave",
            "Leave the screen when it is not used",
            seconds.is_some(),
            change
        )];
        if let Some(seconds) = seconds {
            let field = field("", seconds, colours).id("seconds").width(80);
            let field = field.on_input_maybe(is_shown.then_some(Message::Seconds));
            let time = row![label("After"), field, label("seconds without a touch")];
            leave = leave.push(time.spacing(8).align_y(Center));
        }
        if self.is_time_wrong() {
            leave = leave.push(text(WRONG_TIME).color(colours.negative));
        }
        let start = self.starts_at_sign_in.map(|start| {
            let change = Some(Message::StartAtSignIn as fn(bool) -> Message);
            let own = |is_on| switch("start", "Start odial when I sign in", is_on, change);
            match start {
                Start::On => column![own(true), hint(OWN_START, colours)],
                Start::Off => {
                    column![own(false), hint(format!("{OWN_START} {OWN_START_OFF}"), colours)]
                }
                Start::OffForAll => {
                    let open = plain_button(text("Open Startup Apps"), colours);
                    let open = open.on_press(Message::OpenStartupApps);
                    column![NEVER_STARTS, hint(OFF_FOR_ALL, colours), open]
                }
            }
        });
        column![
            column![
                heading("Dial on the screen", colours),
                hint("Changes on this page are saved and used at once.", colours),
            ]
            .spacing(6),
            show.spacing(6),
            style.spacing(6),
            size.spacing(6),
            leave.spacing(10),
        ]
        .push(start.map(|start| start.spacing(6)))
        .spacing(20)
        .into()
    }

    fn view_programs(&self, document: &Document) -> Element<'_, Message> {
        let colours = self.colours;
        let Search { text: search, only_ready_made, .. } = &self.search;
        let wanted = search.to_lowercase();
        let apps = document.apps();
        let mut list = Column::new().spacing(2);
        for (index, program) in self.programs.iter().enumerate() {
            let is_listed = self.ready_made[index] || !only_ready_made;
            if is_listed && program.name.to_lowercase().contains(&wanted) {
                let is_added = apps.iter().any(|app| app.is_for(&program.classes));
                let mark = is_added.then(|| hint("Added", colours));
                let name = text(&program.name).width(Fill);
                let content = row![name].push(mark).spacing(6).align_y(Center);
                let entry = entry(content, false, colours)
                    .width(Fill)
                    .on_press_maybe((!is_added).then_some(Message::PickApp(index)));
                list = list.push(container(entry).id(format!("program-{index}")));
            }
        }
        let search = field("Search", search, colours).id("search").on_input(Message::Search);
        let switch = switch("Only apps with a ready-made menu", *only_ready_made, colours)
            .on_toggle(Message::OnlyReadyMade);
        // With room for the bar at the side.
        let list = scroll(container(list).padding(padding::right(16)), colours)
            .id(SEARCH_LIST)
            .height(Fill)
            .on_scroll(|view| Message::Scrolled(view.absolute_offset().y));
        let heading = heading("Which apps get their own menu?", colours);
        column![heading, search, container(switch).id("ready-made"), list].spacing(16).into()
    }

    /// Like the dialogs of the desktop, with the same words and the same order.
    fn view_question(&self) -> Element<'_, Message> {
        let choices = [
            self.choice("ask-save", "Save", Some(Message::SaveAndClose)),
            self.choice("ask-discard", words::DISCARD, Some(Message::CloseWithoutSaving)),
            self.choice("ask-cancel", "Cancel", Some(Message::KeepEditing)),
        ];
        self.view_dialog("Unsaved changes", text(words::ASKS).into(), choices)
    }

    fn view_addition<'a>(&'a self, addition: &'a Addition) -> Element<'a, Message> {
        let colours = self.colours;
        let comment = |comment| hint(comment, colours).wrapping(Wrapping::WordOrGlyph);
        let app = if addition.program.is_some() {
            let about = comment("It has no menu of its own yet.".to_owned());
            column![text(&addition.name), about].spacing(2).into()
        } else {
            let name = field("Name", &addition.name, colours).id("app-name");
            let name = name.on_input(Message::AppName);
            let title = addition.title.as_ref();
            let title =
                title.map(|title| comment(format!("The title of its window is \"{title}\".")));
            column![hint("Name", colours), name].push(title).spacing(6).into()
        };
        let choices = [
            self.choice("add-add", "Add", addition.is_complete().then_some(Message::AddCurrent)),
            self.choice("add-not-now", "Not now", Some(Message::NotNow)),
        ];
        self.view_dialog("Add a menu for this app?", app, choices)
    }

    /// A button of a dialog.
    fn choice<'a>(
        &self,
        id: &'static str,
        name: &'a str,
        message: Option<Message>,
    ) -> Element<'a, Message> {
        let name = container(text(name)).center_x(Fill);
        let button = if matches!(id, "ask-save" | "add-add") {
            main_button(name, self.colours)
        } else {
            plain_button(name, self.colours)
        };
        let is_wide = self.colours.dialog_text().is_some();
        let button = if is_wide { button.width(Fill) } else { button.width(90) };
        container(button.on_press_maybe(message)).id(id).into()
    }

    /// Above the page, which does not react meanwhile.
    fn view_dialog<'a>(
        &self,
        name: &'a str,
        question: Element<'a, Message>,
        choices: impl IntoIterator<Item = Element<'a, Message>>,
    ) -> Element<'a, Message> {
        let colours = self.colours;
        // On Windows, the buttons fill a part of their own.
        let upper = colours.dialog_text();
        let choices = Row::new().push(upper.is_none().then(space::horizontal)).extend(choices);
        let question = column![heading(name, colours), question];
        let dialog = match upper {
            Some(style) => container(column![
                container(question.spacing(12)).padding(24).width(Fill).style(move |_| style),
                rule::horizontal(1).style(move |_| colours.rule()),
                container(choices.spacing(8)).padding(24),
            ])
            // Its line stays free.
            .padding(1),
            None => container(question.push(choices.spacing(6)).spacing(18)).padding(18),
        };
        let dialog = dialog.width(420).style(move |_| colours.dialog());
        opaque(container(dialog).center(Fill).style(move |_| colours.shade()))
    }

    fn view_bar(&self) -> Element<'_, Message> {
        let colours = self.colours;
        // It would look as if the open function were saved, too.
        let is_changed = self.document.as_ref().is_some_and(Document::is_changed);
        let can_save = is_changed && !self.is_unfinished();
        let has_button = !matches!(self.page, Page::Screen { .. });
        let save = has_button.then(|| {
            main_button(text("Save"), colours).on_press_maybe(can_save.then_some(Message::Save))
        });
        let unsaved = || {
            let document = self.document.as_ref().filter(|document| document.is_changed())?;
            let names = self.unsaved(document);
            let first = names[..names.len().min(NAMES)].join(", ");
            Some(match names.len().saturating_sub(NAMES) {
                _ if names.is_empty() => UNSAVED.into(),
                0 => format!("Not saved: {first}"),
                others => format!("Not saved: {first} and {others} more"),
            })
        };
        // The page of the dial says more about it.
        let is_off = matches!(self.starts_at_sign_in, Some(Start::Off | Start::OffForAll));
        let start_off = || (is_off && has_button).then(|| START_OFF.into());
        let news = self.notice.clone().or_else(unsaved).or_else(start_off).unwrap_or_default();
        let bar = row![text(news).width(Fill)].push(save);
        // As high with a button as without.
        let height = colours.sizes().bar;
        container(bar.spacing(12).height(height).align_y(Center)).padding(12).into()
    }
}

// Parts of the window, with the colours and sizes of the desktop

fn plain_button<'a>(
    content: impl Into<Element<'a, Message>>,
    colours: Colours,
) -> Button<'a, Message> {
    let button = widget::button(content).padding(colours.sizes().button);
    button.style(move |_, status| colours.button(status))
}

/// For the main thing to do.
fn main_button<'a>(
    content: impl Into<Element<'a, Message>>,
    colours: Colours,
) -> Button<'a, Message> {
    plain_button(content, colours).style(move |_, status| colours.main_button(status))
}

fn small_button<'a>(name: &'a str, colours: Colours) -> Button<'a, Message> {
    plain_button(text(name).size(colours.sizes().small_button), colours)
}

/// One of several things, of which one is chosen.
fn option<'a>(name: &'a str, is_chosen: bool, colours: Colours) -> Button<'a, Message> {
    plain_button(text(name), colours).style(move |_, status| colours.option(is_chosen, status))
}

/// An entry in a list, or a tab.
fn entry<'a>(
    content: impl Into<Element<'a, Message>>,
    is_chosen: bool,
    colours: Colours,
) -> Button<'a, Message> {
    plain_button(content, colours).style(move |_, status| colours.entry(is_chosen, status))
}

/// Where the bar of a chosen entry is.
#[derive(Clone, Copy)]
enum Side {
    Left,
    Bottom,
}

/// With a bar if it is chosen, on a desktop that marks it in this way.
fn with_bar<'a>(
    entry: Button<'a, Message>,
    is_chosen: bool,
    side: Side,
    colours: Colours,
) -> Element<'a, Message> {
    let Some(style) = colours.bar() else { return entry.into() };
    let bar = container(space()).style(move |_| style);
    let bar = is_chosen.then(|| match side {
        Side::Left => container(bar.width(3).height(16)).center_y(Fill),
        Side::Bottom => container(bar.width(16).height(3)).center_x(Fill).align_bottom(Fill),
    });
    // Also a stack without the bar, so that the entry is the same one afterwards.
    stack![entry].push(bar).into()
}

fn heading<'a>(name: impl IntoFragment<'a>, colours: Colours) -> Text<'a> {
    text(name).size(colours.sizes().heading).font(colours.sizes().heading_font)
}

/// Something that is less important.
fn hint<'a>(content: impl IntoFragment<'a>, colours: Colours) -> Text<'a> {
    text(content).size(colours.sizes().small_text).color(colours.quiet_text)
}

fn field<'a>(empty: &str, content: &str, colours: Colours) -> TextInput<'a, Message> {
    let field = widget::text_input(empty, content).padding(colours.sizes().field);
    field.style(move |_, status| colours.field(status))
}

fn switch<'a>(name: &'a str, is_on: bool, colours: Colours) -> Toggler<'a, Message> {
    let switch = widget::toggler(is_on).label(name).size(colours.sizes().switch).spacing(10);
    switch.style(move |_, status| colours.switch(status))
}

fn scroll<'a>(
    content: impl Into<Element<'a, Message>>,
    colours: Colours,
) -> Scrollable<'a, Message> {
    let width = colours.sizes().scroller;
    let bar = Scrollbar::new().width(width).scroller_width(width);
    let list = Scrollable::with_direction(content, scrollable::Direction::Vertical(bar));
    list.style(move |theme, status| colours.scroll(scrollable::default(theme, status)))
}

/// Above every page, because the bar below them has other news.
fn view_warning(reason: &str, colours: Colours) -> Element<'_, Message> {
    let warning = container(text(reason)).padding([10, 12]).width(Fill);
    container(warning.style(move |_| colours.warning())).padding(padding::all(12).bottom(0)).into()
}

/// What odial skips in the file.
fn view_ignored(notes: &[String], colours: Colours) -> Option<Element<'_, Message>> {
    if notes.is_empty() {
        return None;
    }
    let more = notes.len().saturating_sub(NAMES);
    let more = (more > 0).then(|| format!("and {more} more"));
    let shown = notes.iter().take(NAMES).cloned().chain(more);
    let title = text("Not known to this version of odial, so without effect").size(13);
    let list = column![title].extend(shown.map(|note| hint(note, colours).into())).spacing(2);
    let line = rule::horizontal(1).style(move |_| colours.rule());
    Some(column![container(list).padding([8, 24]), line].into())
}

/// The name of a style, and how it looks.
fn describe_style(style: Style) -> (&'static str, &'static str) {
    match style {
        Style::Classic => ("Classic", "Dark and flat."),
        Style::Dusk => {
            ("Dusk", "A raised centre, shades of slate, and amber for the selected function.")
        }
        // One of them is the usual name on this system, and the other one looks the same.
        Style::Kde | Style::Windows => {
            (words::DESKTOP_STYLE, "The colours that you have chosen for your desktop.")
        }
        Style::Light => ("Light", "Light colours and a soft shadow."),
        Style::Minimal => {
            ("Minimal", "Only a thin ring, the icons, and the name on a small dark label.")
        }
    }
}

/// What a key does that was chosen for a function with this title.
fn explain(key: Modifier, title: &str) -> String {
    let (key, title) = (key.label(), title.trim());
    let title = if title.is_empty() { "this function" } else { title };
    format!(
        "To use {title} for a moment, hold {key} and turn. Let {key} go to return to what was open.{}",
        words::KEYS_NEED
    )
}

/// Whether a function of this menu or of its groups could have a key, but none has.
fn needs_tip(functions: &[Function]) -> bool {
    let grouped = functions.iter().filter_map(|function| function.functions.as_ref()).flatten();
    let all: Vec<_> = functions.iter().chain(grouped).collect();
    all.iter().any(|function| function.turns())
        && all.iter().all(|function| function.modifier.is_none())
}

/// The programs that can be added.
pub const SEARCH_LIST: &str = "programs";
const SAVED: &str = "Saved.";
const STARTS: &str = "odial starts when you sign in.";
const STARTS_NOT: &str = "odial does not start when you sign in. If it runs now, it goes on until \
                          you sign out.";
/// At the bottom of the window, if there is nothing else to say.
const START_OFF: &str = "odial does not start when you sign in, see Dial on the screen.";
const OWN_START: &str = "This is only for your own account.";
const OWN_START_OFF: &str = "While it is off, odial does not start when you sign in, even if \
                             Startup Apps shows it as on. It starts when you save a change in \
                             this window.";
const NEVER_STARTS: &str = "odial does not start when you sign in.";
const OFF_FOR_ALL: &str = "It is switched off for all accounts under Startup Apps, in the \
                           settings of Windows. An administrator can switch it on there. Until \
                           then, odial starts when you save a change in this window.";
const UNSAVED: &str = "There are changes that are not saved.";
/// Beside a menu that is not saved.
const MARK: &str = "●";
/// Below the buttons that end a form.
const USED: &str = "The dial then uses your changes while this window is open. Save makes them \
                    permanent.";
/// The same for a group without functions, which the dial cannot show and odial would refuse.
const USED_LATER: &str = "The dial shows the group as soon as it has a function. It can only be \
                          saved then.";
/// The same for the name of an app.
const ONLY_HERE: &str = "Only this window shows the name. Save makes it permanent.";
/// So many names have room beside the button.
const NAMES: usize = 3;
const TIP: &str = "Tip: functions can have a key, Shift, Ctrl or Alt, so that you can use them \
                   without opening them. Choose it under Change.";
/// What is different in an app with the dial of Windows.
const OWN_DIAL: &str = "odial does nothing in this app. Turning the ring scrolls or does what the \
                        app uses it for, and holding the centre opens the round menu of Windows. \
                        Without the touchpad driver of ASUS, odial keeps the dial.";
const OWN_DIAL_KEPT: &str = " The functions of the app come back when you switch this off.";
/// Behind the reason why such an app cannot be saved.
const OWN_DIAL_HIDES: &str = ". To see the functions of the app, switch off \"Use the Windows dial \
                              in this app\".";
/// From this width on, the buttons of a menu are beside its name.
const WIDE: f32 = 500.0;
const WHEEL: &str = "Radial menu";
const ONE_KEY: &str = "A radial menu is opened with one key, so press only that one.";
const WRONG_REACH: &str = "Enter a distance from 10 to 2000.";
const WRONG_TIME: &str = "Enter a whole number of seconds above 0.";

/// The time in the document as it is entered, or `None` if the dial stays.
fn seconds(document: &Document) -> Option<String> {
    let seconds = document.hide_after();
    (seconds > 0.0).then(|| seconds.to_string())
}

fn whole_seconds(entered: &str) -> Option<u32> {
    entered.trim().parse().ok().filter(|seconds| *seconds > 0)
}

/// Which of the programs have a layout.
fn which_have_layouts(programs: &[Application]) -> Vec<bool> {
    let has_layout = |program: &Application| !layouts::for_program(&program.classes).is_empty();
    programs.iter().map(has_layout).collect()
}

/// So many letters of a title are shown at most. The buttons below it have to stay in the window.
const LONGEST_TITLE: usize = 200;

/// An app that the user may want to add.
struct Addition {
    /// What it will be recognised by.
    pattern: String,
    /// As it is entered.
    name: String,
    suggested: String,
    /// That of its window, if it has more than the name.
    title: Option<String>,
    /// Its place in the list of installed programs, which have their own name.
    program: Option<usize>,
}

impl Addition {
    /// `None` if the window has a menu already, or if nothing is known to recognise it by.
    fn of(document: &Document, programs: &[Application], window: &config::Window) -> Option<Self> {
        let pattern = applications::pattern(window)?;
        if document.app_for_window(window).is_some() {
            return None;
        }
        let program = applications::place_of(programs, window);
        let file = bare(&pattern).rsplit(['/', '\\']).next().unwrap_or_default();
        let name = match program {
            Some(index) => programs[index].name.as_str(),
            None if window.title.trim().is_empty() => file,
            None => name_in_title(&window.title, file),
        };
        let title = Some(window.title.trim()).filter(|title| !title.is_empty() && *title != name);
        let title = title.map(|title| match title.char_indices().nth(LONGEST_TITLE) {
            Some((end, _)) => format!("{}…", &title[..end]),
            None => title.to_owned(),
        });
        Some(Self { name: name.into(), suggested: name.into(), title, program, pattern })
    }

    fn is_complete(&self) -> bool {
        !self.name.trim().is_empty()
    }
}

/// With its functions, if it is a known one. Returns its place.
fn add_program(document: &mut Document, program: &Application) -> usize {
    let app = document.add_app(&program.patterns());
    for function in layouts::for_program(&program.classes) {
        document.add_function(Menu::App(app), &function);
    }
    app
}

/// Whether Windows, and not odial, uses the dial in the app.
fn is_left_to_windows(document: &Document, index: usize) -> bool {
    words::HAS_OWN_DIAL && document.uses_windows_dial(index)
}

/// What is set for an app as a whole.
fn view_switches<'a>(document: &Document, index: usize, colours: Colours) -> Element<'a, Message> {
    const SHOW: &str = "Show the dial on the screen for this app";
    const LEAVE: &str = "Use the Windows dial in this app";
    let is_left = is_left_to_windows(document, index);
    let leave = words::HAS_OWN_DIAL.then(|| {
        let leave = switch(LEAVE, is_left, colours);
        container(leave.on_toggle(move |on| Message::WindowsDial(index, on))).id("windows-dial")
    });
    // At the top, so that it stays where it is.
    let switches = Column::new().push(leave).spacing(8);
    if is_left {
        let has_functions = !document.functions(Menu::App(index)).is_empty();
        let kept = if has_functions { OWN_DIAL_KEPT } else { "" };
        return switches.push(hint(format!("{OWN_DIAL}{kept}"), colours)).into();
    }
    // Without it, there is nothing to switch off.
    let is_usable = document.is_dial_shown();
    let show = switch(SHOW, document.is_shown_for(index), colours)
        .on_toggle_maybe(is_usable.then_some(move |show| Message::ShowFor(index, show)));
    switches.push(container(show).id("show-app")).into()
}

fn view_presets<'a>(colours: Colours) -> Element<'a, Message> {
    let entry = |title: String, about: String, message| {
        let content = column![text(title), hint(about, colours)].spacing(2);
        plain_button(content, colours).width(Fill).padding(12).on_press(message)
    };
    let about = "Opens a round menu of the app or game and points in it";
    let wheel = entry(WHEEL.into(), about.into(), Message::OwnWheel);
    let mut list = column![wheel].spacing(8);
    for (index, preset) in presets::all().iter().enumerate() {
        let title = preset.title.clone();
        list = list.push(entry(title, describe(preset), Message::PickPreset(index)));
    }
    let own = main_button(text("Own function"), colours).on_press(Message::OwnFunction);
    let cancel = plain_button(text("Cancel"), colours).on_press(Message::Cancel);
    let buttons = row![own, cancel].spacing(8);
    column![heading("What should the dial do?", colours), list, buttons].spacing(16).into()
}

fn view_name<'a>(
    name: &'a str,
    title: &'a str,
    finish: &'a str,
    when: &'a str,
    colours: Colours,
) -> Element<'a, Message> {
    let title = field("Name", title, colours).id("title").on_input(Message::Title);
    let end = view_end(finish, None, when, colours);
    column![heading(name, colours), title, end].spacing(16).into()
}

/// The buttons that end a form. `reset` is one more, at the other side. `when` says when the dial
/// uses what was entered.
fn view_end<'a>(
    finish: &'a str,
    reset: Option<Button<'a, Message>>,
    when: &'a str,
    colours: Colours,
) -> Element<'a, Message> {
    let finish = main_button(text(finish), colours).on_press(Message::Done);
    let cancel = plain_button(text("Cancel"), colours).on_press(Message::Cancel);
    let buttons = row![finish, cancel, space().width(Fill)].push(reset).spacing(8);
    column![buttons, hint(when, colours)].spacing(8).into()
}

/// It can only be clicked if something differs from the default.
fn reset_button<'a>(message: Message, is_different: bool, colours: Colours) -> Button<'a, Message> {
    let button = plain_button(text("Reset to default"), colours);
    button.on_press_maybe(is_different.then_some(message))
}

fn describe(function: &Function) -> String {
    if let Some(functions) = &function.functions {
        let titles: Vec<_> = functions.iter().map(|function| function.title.as_str()).collect();
        let titles = if titles.is_empty() { "empty".into() } else { titles.join(", ") };
        return format!("Group: {titles}");
    }
    if let Some(wheel) = &function.wheel {
        let limit = if works_here(Some(&wheel.hold), wheel.aim) { "" } else { ONLY_ON_LINUX };
        return format!("{WHEEL}: {}{limit}", button_label(&wheel.hold));
    }
    let parts = [
        ("Right", &function.clockwise),
        ("Left", &function.counterclockwise),
        ("Press", &function.press),
    ];
    let parts = parts.iter().filter_map(|(when, action)| {
        let what = match action.as_ref()? {
            Action::Keys(names) => label(names),
            Action::Scroll(steps) => ActionKind::of_scroll(*steps).to_string(),
            Action::Command(command) => command.clone(),
        };
        Some(format!("{when}: {what}"))
    });
    parts.collect::<Vec<_>>().join("   ")
}

impl ActionKind {
    const ALL: [Self; 4] = [Self::Shortcut, Self::Command, Self::ScrollUp, Self::ScrollDown];

    fn of(action: &Action) -> Self {
        match action {
            Action::Keys(_) => Self::Shortcut,
            Action::Command(_) => Self::Command,
            Action::Scroll(steps) => Self::of_scroll(*steps),
        }
    }

    fn of_scroll(steps: i64) -> Self {
        if steps < 0 { Self::ScrollDown } else { Self::ScrollUp }
    }
}

impl fmt::Display for ActionKind {
    fn fmt(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        formatter.write_str(match self {
            Self::Shortcut => "Shortcut",
            Self::Command => "Command",
            Self::ScrollUp => "Scroll up",
            Self::ScrollDown => "Scroll down",
        })
    }
}

impl Slot {
    const TURNING: [Self; 2] = [Self::Right, Self::Left];

    fn id(self) -> &'static str {
        match self {
            Self::Right => "right",
            Self::Left => "left",
            Self::Press => "press",
        }
    }

    fn title(self) -> &'static str {
        match self {
            Self::Right => "Turn right",
            Self::Left => "Turn left",
            Self::Press => "Press",
        }
    }
}

/// One function while it is being changed.
struct Editor {
    /// Its place, unless it is new.
    index: Option<usize>,
    original: Function,
    /// What the page does not show is from this one: the original, or the default after a reset.
    base: Function,
    title: String,
    is_for: Use,
    /// When the page was opened.
    was_for: Use,
    /// One for each `Slot`.
    actions: [Draft; 3],
    modifier: Option<Modifier>,
    /// What opens the radial menu, if that was chosen already.
    hold: Option<String>,
    /// What points in it, if the user does not leave that to the button.
    aim: Option<Aim>,
    /// As it was entered.
    reach: String,
    back: bool,
    show: bool,
    recording: Option<(Recorded, Recorder)>,
}

/// What can open a wheel, by its name.
#[derive(Debug, Clone, PartialEq)]
struct ListedButton(String);

impl fmt::Display for ListedButton {
    fn fmt(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        formatter.write_str(&button_label(&self.0))
    }
}

/// Behind a radial menu that needs a controller where there is none, and on the page for it.
const ONLY_ON_LINUX: &str = ", only works on Linux";
const NO_CONTROLLER: &str = "odial has no controller on Windows, so this does nothing here. Choose \
                             a key or a button of the mouse, and the cursor or the mouse.";

/// Whether a radial menu with these does something on this system.
fn works_here(hold: Option<&str>, aim: Option<Aim>) -> bool {
    words::HAS_CONTROLLER || !hold.is_some_and(is_of_controller) && !aim.is_some_and(Aim::is_stick)
}

/// How each way to point is called, and when it fits.
fn describe_aim(aim: Aim) -> (&'static str, &'static str) {
    match aim {
        Aim::Cursor => (
            "Cursor",
            "The cursor goes around the middle of the window. For menus that open there and show \
             a cursor, as in many games.",
        ),
        Aim::Mouse => (
            "Mouse",
            "The mouse moves from where it is. For apps that open the menu at the cursor, and for \
             games that hide the cursor.",
        ),
        Aim::RightStick => (
            "Right stick",
            "For games with a controller. There is a virtual one for it as long as this is \
             in use. Start the game afterwards, because many only look for a controller then.",
        ),
        Aim::LeftStick => (
            "Left stick",
            "For games with a controller that use the left stick in their menu. Start the game \
             afterwards, because many only look for a controller then.",
        ),
    }
}

/// What the page does not show of a function.
fn hidden(function: &Function) -> impl PartialEq {
    (function.icon.clone(), function.threshold, function.value.clone(), function.unit.clone())
}

struct Draft {
    kind: ActionKind,
    /// `None` for a shortcut that has not been recorded yet.
    action: Option<Action>,
}

impl Editor {
    fn new(existing: Option<(usize, Function)>) -> Self {
        let (index, original) = existing.unzip();
        let original = original.unwrap_or_default();
        let draft = |action: &Option<Action>| Draft {
            kind: action.as_ref().map_or(ActionKind::Shortcut, ActionKind::of),
            action: action.clone(),
        };
        let is_for = original.used_for().unwrap_or(Use::Turning);
        Self {
            index,
            title: original.title.clone(),
            is_for,
            was_for: is_for,
            actions: [
                draft(&original.clockwise),
                draft(&original.counterclockwise),
                draft(&original.press),
            ],
            modifier: original.modifier,
            hold: original.wheel.as_ref().map(|wheel| wheel.hold.clone()),
            aim: original.wheel.as_ref().and_then(|wheel| wheel.aim),
            reach: original
                .wheel
                .as_ref()
                .and_then(|wheel| wheel.reach)
                .unwrap_or(config::Wheel::REACH)
                .to_string(),
            back: original.wheel.as_ref().and_then(|wheel| wheel.back).unwrap_or_default(),
            show: original.show.unwrap_or(true),
            base: original.clone(),
            original,
            recording: None,
        }
    }

    /// For a new function. The button of the app or game is missing, and only the user knows it.
    fn new_wheel() -> Self {
        let title = WHEEL.to_owned();
        let original = Function { title: title.clone(), ..Default::default() };
        let (is_for, was_for) = (Use::Wheel, Use::Wheel);
        Self { title, is_for, was_for, base: original.clone(), original, ..Self::new(None) }
    }

    fn reset(&mut self, default: Function) {
        let Self { index, original, was_for, .. } =
            mem::replace(self, Self::new(Some((0, default))));
        (self.index, self.original, self.was_for) = (index, original, was_for);
    }

    /// Returns what the user should know about it.
    fn update(&mut self, message: Message) -> Option<&'static str> {
        match message {
            Message::Title(title) => self.title = title,
            Message::Use(is_for) => {
                self.is_for = is_for;
                self.recording = None;
            }
            Message::Hold(button) => {
                self.hold = Some(button);
                self.recording = None;
            }
            Message::Aim(aim) => self.aim = Some(aim),
            Message::Reach(reach) => self.reach = reach,
            Message::Back(back) => self.back = back,
            Message::ShowFunction(show) => self.show = show,
            Message::ActionKind(slot, kind) => {
                let draft = &mut self.actions[slot as usize];
                if draft.kind != kind {
                    let action = match kind {
                        ActionKind::Shortcut => None,
                        ActionKind::Command => Some(Action::Command(String::new())),
                        ActionKind::ScrollUp => Some(Action::Scroll(1)),
                        ActionKind::ScrollDown => Some(Action::Scroll(-1)),
                    };
                    *draft = Draft { kind, action };
                }
                self.recording = None;
            }
            Message::Command(slot, command) => {
                self.actions[slot as usize].action = Some(Action::Command(command));
            }
            Message::Record(what) => self.recording = Some((what, Recorder::default())),
            Message::CancelRecording => self.recording = None,
            Message::FocusLost => {
                let (_, recorder) = self.recording.as_mut()?;
                if words::KEPT_SHORTCUT.is_some() && recorder.holds_meta() {
                    self.recording = None;
                    return words::KEPT_SHORTCUT;
                }
                *recorder = Recorder::default();
            }
            Message::KeyPressed(key) => {
                if let Some((_, recorder)) = &mut self.recording {
                    recorder.press(key);
                }
            }
            Message::KeyReleased(key) => {
                let (what, recorder) = self.recording.as_mut()?;
                if words::KEPT_SHORTCUT.is_some() && recorder.is_end_of_print(key) {
                    self.recording = None;
                    return words::KEPT_SHORTCUT;
                }
                let keys = recorder.release(key)?;
                let slot = match *what {
                    Recorded::Shortcut(slot) => slot,
                    Recorded::Wheel => {
                        let [key] = &keys[..] else { return Some(ONE_KEY) };
                        self.hold = Some(key.clone());
                        self.recording = None;
                        return None;
                    }
                };
                self.recording = None;
                if words::KEPT_SHORTCUT.is_some() && is_kept_part(&keys) {
                    return words::KEPT_SHORTCUT;
                }
                self.actions[slot as usize].action = Some(Action::Keys(keys));
            }
            _ => {}
        }
        None
    }

    fn is_changed(&self) -> bool {
        let of = |action: &Option<Action>| {
            // An empty command is as good as none.
            let is_empty =
                |action: &&Action| matches!(action, Action::Command(text) if text.is_empty());
            action.as_ref().filter(|action| !is_empty(action)).cloned()
        };
        let [right, left, press] = &self.actions;
        let old = Self::new(Some((0, self.original.clone())));
        self.title != self.original.title
            || self.is_for != self.was_for
            || self.pointing() != old.pointing()
            || self.show() != old.show()
            || of(&right.action) != self.original.clockwise
            || of(&left.action) != self.original.counterclockwise
            || of(&press.action) != self.original.press
            || self.modifier != self.original.modifier
            || hidden(&self.base) != hidden(&self.original)
    }

    /// The function as it is now, or what is missing.
    fn function(&self) -> Result<Function, &'static str> {
        let title = self.title.trim();
        if title.is_empty() {
            return Err("Give the function a name.");
        }
        if self.is_for == Use::Wheel {
            // Nothing else fits a wheel.
            return Ok(Function {
                title: title.to_owned(),
                icon: self.base.icon.clone(),
                wheel: Some(self.wheel()?),
                show: self.show(),
                ..Default::default()
            });
        }
        let action = |slot: Slot| {
            let action = self.actions[slot as usize].action.clone();
            let is_empty =
                |action: &Action| matches!(action, Action::Command(text) if text.trim().is_empty());
            action.filter(|action| !is_empty(action))
        };
        // The document leaves the key out if the function does not turn.
        let mut function =
            Function { title: title.to_owned(), modifier: self.modifier, ..self.base.clone() };
        function.wheel = None;
        function.show = self.show();
        if self.is_for == Use::Pressing {
            function.clockwise = None;
            function.counterclockwise = None;
            function.press = action(Slot::Press);
        } else {
            function.clockwise = action(Slot::Right);
            function.counterclockwise = action(Slot::Left);
            function.press = function.press.filter(|_| self.base.turns());
        }
        if [&function.clockwise, &function.counterclockwise, &function.press]
            .iter()
            .all(|action| action.is_none())
        {
            return Err("Choose what the function does.");
        }
        Ok(function)
    }

    /// As it is in the file, which only says it if the dial is not shown, or if it did before.
    fn show(&self) -> Option<bool> {
        let was_shown = self.base.show.unwrap_or(true);
        if self.is_for == Use::Pressing || self.show == was_shown {
            return self.base.show;
        }
        (!self.show).then_some(false)
    }

    /// What points in the wheel now.
    fn aim(&self) -> Aim {
        let hold = self.hold.as_ref().and_then(|hold| hold.parse().ok());
        self.aim.unwrap_or(hold.map_or(Aim::Cursor, Aim::of))
    }

    /// What the page shows of the wheel.
    fn pointing(&self) -> impl PartialEq {
        let aim = self.aim();
        let reach = (!aim.is_stick()).then(|| self.reach.clone());
        (self.hold.clone(), self.aim, reach, aim == Aim::Mouse && self.back)
    }

    fn wheel(&self) -> Result<Wheel, &'static str> {
        let hold = self.hold.clone().ok_or("Choose what opens the menu.")?;
        // A stick is always pushed all the way.
        let mut reach = None;
        if !self.aim().is_stick() {
            let entered = self.reach.trim().parse().ok().filter(|reach| REACHES.contains(reach));
            let entered = entered.ok_or(WRONG_REACH)?;
            // It is only in the file if it is not the usual one, or if it was there.
            let was_there = self.base.wheel.as_ref().is_some_and(|wheel| wheel.reach.is_some());
            reach = (was_there || entered != config::Wheel::REACH).then_some(entered);
        }
        let had_back = self.base.wheel.as_ref().is_some_and(|wheel| wheel.back.is_some());
        let back = (self.aim() == Aim::Mouse && (had_back || self.back)).then_some(self.back);
        // A later version can know more about it than the page shows.
        let old = Self::new(Some((0, self.base.clone())));
        let same = self.base.wheel.clone().filter(|_| self.pointing() == old.pointing());
        Ok(same.unwrap_or(Wheel { hold, aim: self.aim, reach, back }))
    }

    /// `finish` is what the button says that ends the page.
    fn view<'a>(
        &'a self,
        finish: &'a str,
        default: Option<&Function>,
        is_shown: bool,
        colours: Colours,
        is_behind: bool,
    ) -> Element<'a, Message> {
        let title = field("Name", &self.title, colours).id("title").on_input(Message::Title);
        let when = |name, is_for, id: &'static str| {
            let choice = radio(name, is_for, Some(self.is_for), Message::Use);
            let choice = choice.size(colours.sizes().choice);
            let choice = choice.style(move |_, status| colours.radio(status));
            container(choice).id(id)
        };
        let uses = row![
            when("Turning the ring", Use::Turning, "for-turning"),
            when("Pressing the centre", Use::Pressing, "for-pressing"),
            when(WHEEL, Use::Wheel, "for-wheel"),
        ];
        let slots: &[Slot] = match self.is_for {
            Use::Turning => &Slot::TURNING,
            Use::Pressing => &[Slot::Press],
            Use::Wheel => &[],
        };
        let mut actions = Column::new().spacing(10);
        for slot in slots {
            actions = actions.push(self.view_action(*slot, colours, is_behind));
        }
        if self.is_for == Use::Wheel {
            actions = actions.push(self.view_wheel(colours, is_behind));
        }
        let key = (self.is_for == Use::Turning).then(|| self.view_key(colours));
        let name = if self.index.is_some() { "Change function" } else { "Own function" };
        let reset = default.map(|default| {
            let is_different = self.function().as_ref() != Ok(default);
            reset_button(Message::ResetFunction, is_different, colours)
        });
        // One for pressing is never open.
        let show = (self.is_for != Use::Pressing).then(|| {
            const NAME: &str = "Show the dial on the screen while this is used";
            // Where it is off for the app or for all, there is nothing to switch off.
            let switch = switch(NAME, self.show, colours)
                .on_toggle_maybe(is_shown.then_some(Message::ShowFunction));
            container(switch).id("show-function")
        });
        column![heading(name, colours), title, uses.spacing(24), actions,]
            .push(key)
            .push(show)
            .push(space().height(4))
            .push(view_end(finish, reset, USED, colours))
            .spacing(16)
            .into()
    }

    fn view_key(&self, colours: Colours) -> Element<'_, Message> {
        let keys = [None].into_iter().chain(Modifier::ALL.map(Some)).map(|key| {
            let name = key.map_or("None", Modifier::label);
            let choice = radio(name, key, Some(self.modifier), Message::Modifier);
            let choice = choice.size(colours.sizes().choice);
            let choice = choice.style(move |_, status| colours.radio(status));
            container(choice).id(format!("key-{}", name.to_lowercase())).into()
        });
        let explanation = match self.modifier {
            // A title can be a single long word.
            Some(key) => hint(explain(key, &self.title), colours).wrapping(Wrapping::WordOrGlyph),
            None => hint(words::HELD_KEY, colours),
        };
        column![text("With a key held"), row(keys).spacing(24), explanation].spacing(6).into()
    }

    /// `is_behind` as for `view_action`.
    fn view_wheel(&self, colours: Colours, is_behind: bool) -> Element<'_, Message> {
        let named = |name| text(name).width(100);
        let opens: Element<_> = match &self.recording {
            Some((Recorded::Wheel, recorder)) => {
                let keys = label(recorder.keys());
                let hint = if keys.is_empty() { "Press the key now".into() } else { keys };
                let cancel = small_button("Cancel recording", colours);
                row![text(hint).width(Fill), cancel.on_press(Message::CancelRecording)]
            }
            _ => {
                let names = buttons_for(self.hold.as_deref()).into_iter();
                let buttons: Vec<_> = names.map(|name| ListedButton(name.into())).collect();
                let chosen = self.hold.clone().map(ListedButton);
                let list = pick_list(buttons, chosen, |button| Message::Hold(button.0))
                    .placeholder("No button yet")
                    .width(Fill)
                    .padding(colours.sizes().button)
                    .handle(colours.handle())
                    .style(move |_, status| colours.choice(status))
                    .menu_style(move |_| colours.menu())
                    .menu_height(240);
                // As in `view_action`.
                let list = if is_behind { mouse_area(list).into() } else { Element::from(list) };
                let record = small_button("Record key", colours);
                let record = container(record.on_press(Message::Record(Recorded::Wheel)));
                row![list, record.id("record-wheel")]
            }
        }
        .spacing(8)
        .align_y(Center)
        .into();
        // One that the file has stays in sight until another one is chosen.
        let is_there = |aim: &Aim| works_here(None, Some(*aim)) || *aim == self.aim();
        let aims = Aim::ALL.into_iter().filter(is_there).map(|aim| {
            let choice = radio(describe_aim(aim).0, aim, Some(self.aim()), Message::Aim);
            let choice = choice.size(colours.sizes().choice);
            let choice = choice.style(move |_, status| colours.radio(status));
            container(choice).id(format!("aim-{}", aim.name())).into()
        });
        let note =
            (!works_here(self.hold.as_deref(), self.aim)).then(|| hint(NO_CONTROLLER, colours));
        // What it says about a stick is not true without a controller.
        let about =
            works_here(None, Some(self.aim())).then(|| hint(describe_aim(self.aim()).1, colours));
        let points = column![row(aims).spacing(24)].push(about).push(note);
        let distance = (!self.aim().is_stick()).then(|| {
            let field = field("", &self.reach, colours).id("reach").on_input(Message::Reach);
            let about = hint("From the middle, 10 to 2000", colours);
            row![named("Distance"), field.width(80), about].spacing(12).align_y(Center)
        });
        let back = (self.aim() == Aim::Mouse).then(|| {
            const NAME: &str = "Bring the cursor back afterwards";
            let switch = switch(NAME, self.back, colours).on_toggle(Message::Back);
            let about = hint("For apps. In games, this would turn the view.", colours);
            column![container(switch).id("back"), about].spacing(6)
        });
        column![
            row![named("Opens with"), opens].spacing(12).align_y(Center),
            row![named("Points with"), points.spacing(6)].spacing(12),
        ]
        .push(distance)
        .push(back)
        .spacing(16)
        .into()
    }

    /// `is_behind` a dialog, nothing is open.
    fn view_action(&self, slot: Slot, colours: Colours, is_behind: bool) -> Element<'_, Message> {
        let draft = &self.actions[slot as usize];
        let kind = pick_list(ActionKind::ALL, Some(draft.kind), move |kind| {
            Message::ActionKind(slot, kind)
        })
        .width(140)
        .padding(colours.sizes().button)
        .handle(colours.handle())
        .style(move |_, status| colours.choice(status))
        .menu_style(move |_| colours.menu());
        // An open list would be above the dialog. In another widget, it is a new one.
        let kind = if is_behind { mouse_area(kind).into() } else { Element::from(kind) };
        let what: Element<_> = match (&draft.kind, &draft.action) {
            (ActionKind::Shortcut, action) => match &self.recording {
                Some((recorded, recorder)) if *recorded == Recorded::Shortcut(slot) => {
                    let keys = label(recorder.keys());
                    let hint = if keys.is_empty() { "Press the keys now".into() } else { keys };
                    let cancel = small_button("Cancel recording", colours);
                    row![text(hint).width(Fill), cancel.on_press(Message::CancelRecording)]
                }
                _ => {
                    let keys = match action {
                        Some(Action::Keys(names)) => label(names),
                        _ => "No keys yet".into(),
                    };
                    let record = small_button("Record keys", colours);
                    let record =
                        container(record.on_press(Message::Record(Recorded::Shortcut(slot))));
                    row![text(keys).width(Fill), record.id(format!("record-{}", slot.id()))]
                }
            }
            .spacing(8)
            .align_y(Center)
            .into(),
            (ActionKind::Command, Some(Action::Command(command))) => {
                let example = format!("Command, for example {}", words::EXAMPLE_COMMAND);
                field(&example, command, colours)
                    .id(format!("command-{}", slot.id()))
                    .on_input(move |command| Message::Command(slot, command))
                    .into()
            }
            _ => space().into(),
        };
        row![
            text(slot.title()).width(90),
            container(kind).id(format!("kind-{}", slot.id())),
            container(what).width(Fill)
        ]
        .spacing(12)
        .align_y(Center)
        .into()
    }
}
