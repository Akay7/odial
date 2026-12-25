//! What the window shows and what happens on a click. It reaches the disk only to load and save
//! the file; everything else that leaves the window is an `Effect` for `main`.

use std::fmt;
use std::path::PathBuf;

use iced::keyboard::key::Physical;
use iced::widget::{
    Column, Row, button, column, container, mouse_area, opaque, pick_list, radio, row, rule,
    scrollable, space, stack, text, text_input, toggler,
};
use iced::{Center, Element, Fill, Theme, padding, theme};
use odial::config::{self, HIDE_AFTER, Size, Style};
use odial::preview::{self, Current};

use crate::applications::{Application, recognise};
use crate::colours::Colours;
use crate::document::{Action, App, Document, Function, Menu};
use crate::keys::{Recorder, label};
use crate::{file, layouts, presets};

/// When a function does something.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Slot {
    Right,
    Left,
    Press,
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
    Close,
    /// Keys must not reach any field.
    Unfocus,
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
    AddGroup,
    /// Another name for the open group.
    Rename,
    AddFunction,
    /// By its place in the list of ready-made functions.
    PickPreset(usize),
    OwnFunction,
    Change(usize),
    Delete(usize),
    Move(usize, usize),
    Title(String),
    /// Whether the function is for pressing the centre and not for turning.
    ForPressing(bool),
    ActionKind(Slot, ActionKind),
    Command(Slot, String),
    Record(Slot),
    CancelRecording,
    KeyPressed(Physical),
    KeyReleased(Physical),
    Done,
    Cancel,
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
    /// The name of a new group, or of the open one.
    NameGroup {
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
        let has_layout = |program: &Application| !layouts::for_program(&program.classes).is_empty();
        Self {
            path,
            original,
            document,
            ready_made: programs.iter().map(has_layout).collect(),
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
            Page::NameGroup { original, title } => title != original.as_deref().unwrap_or_default(),
            Page::Screen { .. } => self.is_time_wrong(),
            _ => false,
        }
    }

    /// Whether the page has to be finished before the changes are complete.
    fn is_unfinished(&self) -> bool {
        self.is_form() || self.is_time_wrong()
    }

    /// Whether the page ends with Done or Cancel.
    fn is_form(&self) -> bool {
        matches!(self.page, Page::Edit(_) | Page::NameGroup { .. })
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
                let apps = document.apps();
                let place = match menu {
                    config::Menu::App(place) => self.drafted.get(place),
                    config::Menu::Others => None,
                };
                let place = place.and_then(|app| apps.iter().position(|other| other == app));
                // odial does not know those without functions.
                let place = place.or_else(|| document.app_for_window(&self.current));
                let menu = place.map_or(Menu::Normal, Menu::App);
                let is_other_menu = menu != self.menu.outer();
                if self.is_form() {
                    if is_other_menu || addition.is_some() {
                        self.notice = Some(UNFINISHED.into());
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
                return self.adding.is_some().then_some(Effect::Unfocus);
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
                return Some(Effect::Unfocus);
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
            let first = if is_time { WRONG_TIME } else { UNFINISHED };
            self.notice = Some(first.into());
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
            Message::AddGroup => {
                if matches!(self.menu, Menu::Group { .. }) {
                    return None;
                }
                self.page = Page::NameGroup { original: None, title: String::new() };
            }
            Message::Rename => {
                let Menu::Group { index, .. } = self.menu else { return None };
                let group = document.functions(self.menu.outer()).into_iter().nth(index)?;
                self.page =
                    Page::NameGroup { original: Some(group.title.clone()), title: group.title };
            }
            Message::AddFunction => self.page = Page::AddFunction,
            Message::PickPreset(index) => {
                document.add_function(self.menu, presets::all().get(index)?);
                self.open(self.menu);
            }
            Message::OwnFunction => self.page = Page::Edit(Box::new(Editor::new(None))),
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
                Page::NameGroup { title, .. } if title.trim().is_empty() => {
                    self.notice = Some("Give the group a name.".into());
                }
                Page::NameGroup { title, .. } => {
                    let title = title.trim();
                    if let Menu::Group { index, .. } = self.menu {
                        let menu = self.menu.outer();
                        let group = document.functions(menu).into_iter().nth(index)?;
                        let group = Function { title: title.into(), ..group };
                        document.set_function(menu, index, &group);
                        self.open(self.menu);
                    } else {
                        document.add_function(self.menu, &presets::group(title));
                        self.open(self.menu.group(functions));
                    }
                }
                _ => {}
            },
            Message::Cancel => self.open(self.menu),
            Message::Save => return self.save(),
            message if matches!(self.page, Page::Screen { .. }) => {
                return self.change_screen(message);
            }
            message => match &mut self.page {
                Page::Edit(editor) => editor.update(message),
                Page::NameGroup { title, .. } => {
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
            None => document.text().and_then(|text| {
                file::save(&self.path, &self.original, &text)?;
                Ok(text)
            }),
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
            if document.functions(menu).is_empty() && !document.was_empty(index) {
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
            let name = program.map_or(pattern.as_str(), |program| program.name.as_str());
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
            return container(text(self.notice.as_deref().unwrap_or_default())).padding(24).into();
        };
        let page = match &self.page {
            Page::Functions => self.view_functions(document),
            Page::AddApp => self.view_programs(document),
            Page::AddFunction => view_presets(self.colours),
            Page::Edit(editor) => editor.view(self.colours, self.is_asking),
            Page::Screen { seconds } => self.view_screen(document, seconds.as_deref()),
            Page::NameGroup { original, title } => {
                let heading = if original.is_none() { "New group" } else { "Rename group" };
                view_name(heading, title, self.colours)
            }
        };
        let page = container(page).padding(24).width(Fill);
        // The search has its own list to scroll.
        let is_search = matches!(self.page, Page::AddApp);
        let content = if is_search { page } else { container(scrollable(page).height(Fill)) };
        let is_screen = matches!(self.page, Page::Screen { .. });
        let apps = (!is_screen).then(|| self.view_apps(document));
        let line = || rule::horizontal(1).style(move |_| colours.rule());
        let window = column![
            self.view_tabs(document, is_screen),
            line(),
            view_ignored(document.ignored(), colours),
            Row::new().push(apps).push(content.width(Fill)).height(Fill),
            line(),
            self.view_bar(),
        ];
        // Also a stack without the dialog, so that the window keeps its scroll positions.
        let adding = self.adding.as_ref().filter(|_| self.is_adding());
        stack![window]
            .push(self.is_asking.then(|| self.view_question()))
            .push(adding.map(|addition| self.view_addition(addition)))
            .into()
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
            button(row![text(name)].push(mark).spacing(6).align_y(Center))
                .style(move |_, status| colours.entry(is_chosen, status))
                .on_press(message)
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
            button(row![text(name).width(Fill)].push(mark).spacing(6).align_y(Center))
                .width(Fill)
                .style(move |_, status| colours.entry(is_chosen, status))
                .on_press(Message::Choose(menu))
        };
        let apps = document.apps();
        let mut list = column![entry("All other apps".into(), Menu::Normal)].spacing(4);
        for (index, app) in apps.iter().enumerate() {
            list = list.push(entry(self.app_name(app), Menu::App(index)));
        }
        let add = button(text("Add app"))
            .style(move |_, status| colours.button(status))
            .on_press(Message::AddApp);
        container(column![scrollable(list).height(Fill), add].spacing(12))
            .padding(12)
            .width(240)
            .height(Fill)
            .style(move |_| colours.view())
            .into()
    }

    fn view_functions<'a>(&'a self, document: &Document) -> Element<'a, Message> {
        let colours = self.colours;
        let apps = document.apps();
        let outer = match self.menu.outer() {
            Menu::App(index) => self.app_name(&apps[index]),
            _ => "all other apps".into(),
        };
        let (name, change) = match self.menu {
            Menu::Normal => (format!("The menu for {outer}"), None),
            Menu::App(index) => {
                let remove =
                    button(text("Remove app")).style(move |_, status| colours.button(status));
                (format!("The menu for {outer}"), Some(remove.on_press(Message::RemoveApp(index))))
            }
            Menu::Group { index, .. } => {
                let group = document.functions(self.menu.outer()).into_iter().nth(index);
                let rename = button(text("Rename")).style(move |_, status| colours.button(status));
                (
                    group.map(|group| group.title).unwrap_or_default(),
                    Some(rename.on_press(Message::Rename)),
                )
            }
        };
        let is_group = matches!(self.menu, Menu::Group { .. });
        let functions = document.functions(self.menu);
        let last = functions.len().saturating_sub(1);
        let mut list = Column::new().spacing(8);
        let unsaved = document.unsaved_functions(self.menu);
        if functions.is_empty() {
            list = list.push(text("No functions yet."));
        }
        for (index, function) in functions.iter().enumerate() {
            let small = |name, id: &str, message: Option<Message>| {
                let button =
                    button(text(name).size(13)).style(move |_, status| colours.button(status));
                container(button.on_press_maybe(message)).id(format!("{id}-{index}"))
            };
            let up = (index > 0).then(|| Message::Move(index, index - 1));
            let down = (index < last).then(|| Message::Move(index, index + 1));
            let description = column![
                text(function.title.clone()),
                text(describe(function)).size(13).color(colours.quiet_text)
            ]
            .spacing(2)
            .width(Fill);
            let mark = unsaved[index].then(|| text("Not saved").size(13).color(colours.quiet_text));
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
        let show = match self.menu {
            Menu::App(index) => {
                // Without it, there is nothing to switch off.
                let is_usable = document.is_dial_shown();
                let switch = toggler(document.is_shown_for(index))
                    .label("Show the dial on the screen for this app")
                    .spacing(10)
                    .on_toggle_maybe(is_usable.then_some(move |show| Message::ShowFor(index, show)))
                    .style(move |_, status| colours.switch(status));
                Some(container(switch).id("show-app"))
            }
            _ => None,
        };
        let heading = row![text(name).size(20).width(Fill)].push(change).align_y(Center);
        let where_it_is = is_group.then(|| {
            let back = button(text("Back"))
                .style(move |_, status| colours.button(status))
                .on_press(Message::Choose(self.menu.outer()));
            let place = format!("A group in the menu for {outer}");
            row![back, text(place).size(13).color(colours.quiet_text)].spacing(12).align_y(Center)
        });
        let add = button(text("Add function"))
            .style(move |_, status| colours.main_button(status))
            .on_press(Message::AddFunction);
        let add_group = (!is_group).then(|| {
            button(text("Add group"))
                .style(move |_, status| colours.button(status))
                .on_press(Message::AddGroup)
        });
        let add = row![add].push(add_group).spacing(8);
        Column::new()
            .push(where_it_is)
            .push(heading)
            .push(show)
            .push(list)
            .push(add)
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
            let switch = toggler(is_on).label(label).spacing(10).on_toggle_maybe(message);
            container(switch.style(move |_, status| colours.switch(status))).id(id)
        };
        let hint = |hint| text(hint).size(13).color(colours.quiet_text);
        let show = column![
            switch("show", "Show the dial on the screen", is_shown, Some(Message::ShowDial)),
            hint(
                "Without it, the dial on the touchpad works as before, but you do not see which \
                 function you have chosen. You find this window in the program menu."
            ),
        ];
        let chosen = document.style();
        let styles = Style::ALL.into_iter().map(|style| {
            button(text(describe_style(style).0))
                .style(move |_, status| colours.option(style == chosen, status))
                .on_press_maybe(is_shown.then_some(Message::Style(style)))
                .into()
        });
        let label =
            |label| text(label).color(if is_shown { colours.text } else { colours.quiet_text });
        let style =
            column![label("Style"), row(styles).spacing(6).wrap(), hint(describe_style(chosen).1),];
        let chosen = document.size();
        let sizes = Size::ALL.into_iter().map(|size| {
            let name = match size {
                Size::Normal => "Normal",
                Size::Compact => "Compact",
            };
            button(text(name))
                .style(move |_, status| colours.option(size == chosen, status))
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
            let field = text_input("", seconds).id("seconds").width(80);
            let field = field.on_input_maybe(is_shown.then_some(Message::Seconds));
            let time = row![
                label("After"),
                field.style(move |_, status| colours.field(status)),
                label("seconds without a touch"),
            ];
            leave = leave.push(time.spacing(8).align_y(Center));
        }
        if self.is_time_wrong() {
            leave = leave.push(text(WRONG_TIME).color(colours.negative));
        }
        column![
            column![
                text("Dial on the screen").size(20),
                hint("Changes on this page are saved and used at once."),
            ]
            .spacing(6),
            show.spacing(6),
            style.spacing(6),
            size.spacing(6),
            leave.spacing(10),
        ]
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
                let mark = is_added.then(|| text("Added").size(13).color(colours.quiet_text));
                let name = text(&program.name).width(Fill);
                let entry = button(row![name].push(mark).spacing(6).align_y(Center))
                    .width(Fill)
                    .style(move |_, status| colours.entry(false, status))
                    .on_press_maybe((!is_added).then_some(Message::PickApp(index)));
                list = list.push(container(entry).id(format!("program-{index}")));
            }
        }
        let search = text_input("Search", search).id("search").on_input(Message::Search);
        let search = search.style(move |_, status| colours.field(status));
        let switch = toggler(*only_ready_made)
            .label("Only apps with a ready-made menu")
            .spacing(10)
            .on_toggle(Message::OnlyReadyMade)
            .style(move |_, status| colours.switch(status));
        // With room for the bar at the side.
        let list = scrollable(container(list).padding(padding::right(16)))
            .id(SEARCH_LIST)
            .height(Fill)
            .on_scroll(|view| Message::Scrolled(view.absolute_offset().y));
        let heading = text("Which apps get their own menu?").size(20);
        column![heading, search, container(switch).id("ready-made"), list].spacing(16).into()
    }

    /// Like the dialogs of KDE, with the same words and the same order.
    fn view_question(&self) -> Element<'_, Message> {
        let choice = |id, name, message| self.choice(id, name, Some(message));
        let choices = row![
            space::horizontal(),
            choice("ask-save", "Save", Message::SaveAndClose),
            choice("ask-discard", "Discard", Message::CloseWithoutSaving),
            choice("ask-cancel", "Cancel", Message::KeepEditing),
        ];
        self.view_dialog(column![
            text("Unsaved changes").size(20),
            text("Do you want to save your changes or discard them?"),
            choices.spacing(6),
        ])
    }

    fn view_addition<'a>(&'a self, addition: &'a Addition) -> Element<'a, Message> {
        let colours = self.colours;
        let app: Element<_> = if addition.program.is_some() {
            text(format!("{} has no menu of its own yet.", addition.name)).into()
        } else {
            let name = text_input("Name", &addition.name).id("app-name");
            let name = name.on_input(Message::AppName);
            name.style(move |_, status| colours.field(status)).into()
        };
        let choices = row![
            space::horizontal(),
            self.choice("add-add", "Add", addition.is_complete().then_some(Message::AddCurrent)),
            self.choice("add-not-now", "Not now", Some(Message::NotNow)),
        ];
        self.view_dialog(column![
            text("Add a menu for this app?").size(20),
            app,
            choices.spacing(6),
        ])
    }

    /// A button of a dialog.
    fn choice<'a>(
        &self,
        id: &'static str,
        name: &'a str,
        message: Option<Message>,
    ) -> Element<'a, Message> {
        let colours = self.colours;
        let is_main = matches!(id, "ask-save" | "add-add");
        let button =
            button(container(text(name)).center_x(Fill)).width(90).style(move |_, status| {
                if is_main { colours.main_button(status) } else { colours.button(status) }
            });
        container(button.on_press_maybe(message)).id(id).into()
    }

    /// Above the page, which does not react meanwhile.
    fn view_dialog<'a>(&self, content: Column<'a, Message>) -> Element<'a, Message> {
        let colours = self.colours;
        let dialog = container(content.spacing(18)).padding(18).width(420);
        let dialog = dialog.style(move |_| colours.dialog());
        opaque(container(dialog).center(Fill).style(move |_| colours.shade()))
    }

    fn view_bar(&self) -> Element<'_, Message> {
        let colours = self.colours;
        // It would look as if the open function were saved, too.
        let is_changed = self.document.as_ref().is_some_and(Document::is_changed);
        let can_save = is_changed && !self.is_unfinished();
        let has_button = !matches!(self.page, Page::Screen { .. });
        let save = has_button.then(|| {
            button(text("Save"))
                .style(move |_, status| colours.main_button(status))
                .on_press_maybe(can_save.then_some(Message::Save))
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
        let news = self.notice.clone().or_else(unsaved).unwrap_or_default();
        let bar = row![text(news).width(Fill)].push(save);
        // As high with a button as without.
        container(bar.spacing(12).height(31).align_y(Center)).padding(12).into()
    }
}

/// What odial skips in the file.
fn view_ignored<'a>(notes: &[String], colours: Colours) -> Element<'a, Message> {
    if notes.is_empty() {
        return Column::new().into();
    }
    let more = notes.len().saturating_sub(NAMES);
    let more = (more > 0).then(|| format!("and {more} more"));
    let shown = notes.iter().take(NAMES).cloned().chain(more);
    let small = |note: String| text(note).size(13).color(colours.quiet_text).into();
    let title = text("Not known to this version of odial, so without effect").size(13);
    let list = column![title].extend(shown.map(small)).spacing(2);
    column![container(list).padding([8, 24]), rule::horizontal(1).style(move |_| colours.rule())]
        .into()
}

/// The name of a style, and how it looks.
fn describe_style(style: Style) -> (&'static str, &'static str) {
    match style {
        Style::Classic => ("Classic", "Dark and flat."),
        Style::Dusk => {
            ("Dusk", "A raised centre, shades of slate, and amber for the selected function.")
        }
        Style::Kde => ("KDE colours", "The colours that you have chosen for your desktop."),
        Style::Light => ("Light", "Light colours and a soft shadow."),
        Style::Minimal => {
            ("Minimal", "Only a thin ring, the icons, and the name on a small dark label.")
        }
    }
}

/// The programs that can be added.
pub const SEARCH_LIST: &str = "programs";
const SAVED: &str = "Saved.";
const UNSAVED: &str = "There are changes that are not saved.";
/// Beside a menu that is not saved.
const MARK: &str = "●";
const UNFINISHED: &str = "Choose Done or Cancel first.";
/// So many names have room beside the button.
const NAMES: usize = 3;
const WRONG_TIME: &str = "Enter a whole number of seconds above 0.";

/// The time in the document as it is entered, or `None` if the dial stays.
fn seconds(document: &Document) -> Option<String> {
    let seconds = document.hide_after();
    (seconds > 0.0).then(|| seconds.to_string())
}

fn whole_seconds(entered: &str) -> Option<u32> {
    entered.trim().parse().ok().filter(|seconds| *seconds > 0)
}

/// The classes of what KDE shows besides the apps, such as the desktop.
const DESKTOP: [&str; 2] = ["plasmashell", "org.kde.plasmashell"];

/// An app that the user may want to add.
struct Addition {
    /// What it will be recognised by.
    pattern: String,
    /// As it is entered.
    name: String,
    suggested: String,
    /// Its place in the list of installed programs, which have their own name.
    program: Option<usize>,
}

impl Addition {
    /// `None` if the window has a menu already, or if nothing is known to recognise it by.
    fn of(document: &Document, programs: &[Application], window: &config::Window) -> Option<Self> {
        let [class, executable, title] =
            [&window.class, &window.executable, &window.title].map(|text| text.trim());
        // The class, because it is always the same.
        let pattern = if class.is_empty() { executable } else { class };
        let is_known = document.app_for_window(window).is_some();
        if pattern.is_empty() || DESKTOP.contains(&class) || is_known {
            return None;
        }
        // Only a whole class: a game can have a name that begins like that of a program.
        let is_same = |other: &String| other.to_lowercase() == class.to_lowercase();
        let program = programs.iter().position(|program| program.classes.iter().any(is_same));
        let file = pattern.rsplit('/').next().unwrap_or(pattern);
        let name = match program {
            Some(index) => &programs[index].name,
            None if title.is_empty() => file,
            None => title,
        };
        Some(Self { pattern: pattern.into(), name: name.into(), suggested: name.into(), program })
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

fn view_presets<'a>(colours: Colours) -> Element<'a, Message> {
    let mut list = Column::new().spacing(8);
    for (index, preset) in presets::all().iter().enumerate() {
        let content = column![
            text(preset.title.clone()),
            text(describe(preset)).size(13).color(colours.quiet_text)
        ]
        .spacing(2);
        let entry =
            button(content).width(Fill).padding(12).style(move |_, status| colours.button(status));
        list = list.push(entry.on_press(Message::PickPreset(index)));
    }
    let own = button(text("Own function"))
        .style(move |_, status| colours.main_button(status))
        .on_press(Message::OwnFunction);
    let cancel = button(text("Cancel"))
        .style(move |_, status| colours.button(status))
        .on_press(Message::Cancel);
    let buttons = row![own, cancel].spacing(8);
    column![text("What should the dial do?").size(20), list, buttons].spacing(16).into()
}

fn view_name<'a>(heading: &'a str, title: &'a str, colours: Colours) -> Element<'a, Message> {
    let name = text_input("Name", title).id("title").on_input(Message::Title);
    let name = name.style(move |_, status| colours.field(status));
    column![text(heading).size(20), name, done_and_cancel(colours)].spacing(16).into()
}

fn done_and_cancel<'a>(colours: Colours) -> Element<'a, Message> {
    let done = button(text("Done"))
        .style(move |_, status| colours.main_button(status))
        .on_press(Message::Done);
    let cancel = button(text("Cancel"))
        .style(move |_, status| colours.button(status))
        .on_press(Message::Cancel);
    row![done, cancel].spacing(8).into()
}

fn describe(function: &Function) -> String {
    if let Some(functions) = &function.functions {
        let titles: Vec<_> = functions.iter().map(|function| function.title.as_str()).collect();
        let titles = if titles.is_empty() { "empty".into() } else { titles.join(", ") };
        return format!("Group: {titles}");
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
    title: String,
    is_for_pressing: bool,
    /// One for each `Slot`.
    actions: [Draft; 3],
    recording: Option<(Slot, Recorder)>,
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
        let turns = original.clockwise.is_some() || original.counterclockwise.is_some();
        Self {
            index,
            title: original.title.clone(),
            is_for_pressing: original.press.is_some() && !turns,
            actions: [
                draft(&original.clockwise),
                draft(&original.counterclockwise),
                draft(&original.press),
            ],
            original,
            recording: None,
        }
    }

    fn update(&mut self, message: Message) {
        match message {
            Message::Title(title) => self.title = title,
            Message::ForPressing(is_for_pressing) => {
                self.is_for_pressing = is_for_pressing;
                self.recording = None;
            }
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
            Message::Record(slot) => self.recording = Some((slot, Recorder::default())),
            Message::CancelRecording => self.recording = None,
            Message::FocusLost => {
                if let Some((_, recorder)) = &mut self.recording {
                    *recorder = Recorder::default();
                }
            }
            Message::KeyPressed(key) => {
                if let Some((_, recorder)) = &mut self.recording {
                    recorder.press(key);
                }
            }
            Message::KeyReleased(key) => {
                if let Some((slot, recorder)) = &mut self.recording
                    && let Some(keys) = recorder.release(key)
                {
                    self.actions[*slot as usize].action = Some(Action::Keys(keys));
                    self.recording = None;
                }
            }
            _ => {}
        }
    }

    fn is_changed(&self) -> bool {
        let of = |action: &Option<Action>| {
            // An empty command is as good as none.
            let is_empty =
                |action: &&Action| matches!(action, Action::Command(text) if text.is_empty());
            action.as_ref().filter(|action| !is_empty(action)).cloned()
        };
        let [right, left, press] = &self.actions;
        let was_for_pressing = Self::new(Some((0, self.original.clone()))).is_for_pressing;
        self.title != self.original.title
            || self.is_for_pressing != was_for_pressing
            || of(&right.action) != self.original.clockwise
            || of(&left.action) != self.original.counterclockwise
            || of(&press.action) != self.original.press
    }

    /// The function as it is now, or what is missing.
    fn function(&self) -> Result<Function, &'static str> {
        let title = self.title.trim();
        if title.is_empty() {
            return Err("Give the function a name.");
        }
        let action = |slot: Slot| {
            let action = self.actions[slot as usize].action.clone();
            let is_empty =
                |action: &Action| matches!(action, Action::Command(text) if text.trim().is_empty());
            action.filter(|action| !is_empty(action))
        };
        let mut function = Function { title: title.to_owned(), ..self.original.clone() };
        if self.is_for_pressing {
            function.clockwise = None;
            function.counterclockwise = None;
            function.press = action(Slot::Press);
        } else {
            function.clockwise = action(Slot::Right);
            function.counterclockwise = action(Slot::Left);
            let had_both =
                self.original.clockwise.is_some() || self.original.counterclockwise.is_some();
            function.press = function.press.filter(|_| had_both);
        }
        if [&function.clockwise, &function.counterclockwise, &function.press]
            .iter()
            .all(|action| action.is_none())
        {
            return Err("Choose what the function does.");
        }
        Ok(function)
    }

    fn view(&self, colours: Colours, is_behind: bool) -> Element<'_, Message> {
        let heading = if self.index.is_some() { "Change function" } else { "Own function" };
        let title = text_input("Name", &self.title).id("title").on_input(Message::Title);
        let title = title.style(move |_, status| colours.field(status));
        let when = |name, is_for_pressing| {
            let choice =
                radio(name, is_for_pressing, Some(self.is_for_pressing), Message::ForPressing);
            let choice = choice.style(move |_, status| colours.radio(status));
            container(choice).id(if is_for_pressing { "for-pressing" } else { "for-turning" })
        };
        let slots: &[Slot] = if self.is_for_pressing { &[Slot::Press] } else { &Slot::TURNING };
        let mut actions = Column::new().spacing(10);
        for slot in slots {
            actions = actions.push(self.view_action(*slot, colours, is_behind));
        }
        column![
            text(heading).size(20),
            title,
            row![when("Turning the ring", false), when("Pressing the centre", true)].spacing(24),
            actions,
            space().height(4),
            done_and_cancel(colours),
        ]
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
        .style(move |_, status| colours.choice(status))
        .menu_style(move |_| colours.menu());
        // An open list would be above the dialog. In another widget, it is a new one.
        let kind = if is_behind { mouse_area(kind).into() } else { Element::from(kind) };
        let what: Element<_> = match (&draft.kind, &draft.action) {
            (ActionKind::Shortcut, action) => match &self.recording {
                Some((recorded, recorder)) if *recorded == slot => {
                    let keys = label(recorder.keys());
                    let hint = if keys.is_empty() { "Press the keys now".into() } else { keys };
                    let cancel = button(text("Cancel recording").size(13))
                        .style(move |_, status| colours.button(status));
                    row![text(hint).width(Fill), cancel.on_press(Message::CancelRecording)]
                }
                _ => {
                    let keys = match action {
                        Some(Action::Keys(names)) => label(names),
                        _ => "No keys yet".into(),
                    };
                    let record = button(text("Record keys").size(13))
                        .style(move |_, status| colours.button(status));
                    let record = container(record.on_press(Message::Record(slot)));
                    row![text(keys).width(Fill), record.id(format!("record-{}", slot.id()))]
                }
            }
            .spacing(8)
            .align_y(Center)
            .into(),
            (ActionKind::Command, Some(Action::Command(command))) => {
                text_input("Command, for example konsole", command)
                    .id(format!("command-{}", slot.id()))
                    .on_input(move |command| Message::Command(slot, command))
                    .style(move |_, status| colours.field(status))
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
