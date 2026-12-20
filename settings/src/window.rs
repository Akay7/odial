//! What the window shows and what happens on a click. It reaches the disk only to load and save
//! the file; everything else that leaves the window is an `Effect` for `main`.

use std::fmt;
use std::path::PathBuf;

use iced::keyboard::key::Physical;
use iced::widget::{
    Column, button, column, container, pick_list, radio, row, rule, scrollable, space, text,
    text_input,
};
use iced::{Center, Element, Fill, Theme, theme};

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
}

#[derive(Debug, Clone)]
pub enum Message {
    Choose(Menu),
    AddApp,
    Search(String),
    /// By its place in the list of installed programs.
    PickApp(usize),
    RemoveApp(usize),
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
    /// Whether odial has been restarted, or why that failed.
    Applied(Result<bool, String>),
    /// Keys released from now on are not reported.
    FocusLost,
    CloseRequested,
    KeepEditing,
    CloseWithoutSaving,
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
    menu: Menu,
    page: Page,
    notice: Option<String>,
    is_closing: bool,
    colours: Colours,
}

enum Page {
    Functions,
    AddApp { search: String },
    AddFunction,
    Edit(Box<Editor>),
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
            programs,
            menu: Menu::Normal,
            page: Page::Functions,
            notice,
            is_closing: false,
            colours: Colours::BREEZE_LIGHT,
        }
    }

    pub fn with_colours(self, colours: Colours) -> Self {
        Self { colours, ..self }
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

    /// Whether something would be lost by closing the window.
    pub fn is_changed(&self) -> bool {
        self.is_editing() || self.document.as_ref().is_some_and(Document::is_changed)
    }

    /// Whether a function is open in which something has been entered.
    fn is_editing(&self) -> bool {
        matches!(&self.page, Page::Edit(editor) if editor.is_changed())
    }

    pub fn update(&mut self, message: Message) -> Option<Effect> {
        match message {
            Message::Applied(result) => {
                self.notice = Some(match result {
                    Ok(true) => "Saved. The dial uses it now.".into(),
                    Ok(false) => "Saved. odial does not run as a service, so start it again to \
                                  use the changes."
                        .into(),
                    Err(error) => format!("Saved, but odial could not be restarted: {error}"),
                });
                return None;
            }
            Message::CloseRequested if self.is_changed() => {
                self.is_closing = true;
                return None;
            }
            Message::CloseRequested | Message::CloseWithoutSaving => return Some(Effect::Close),
            Message::KeepEditing => {
                self.is_closing = false;
                return None;
            }
            Message::Mode(mode) => {
                let is_dark = mode == theme::Mode::Dark;
                self.colours = if is_dark { Colours::BREEZE_DARK } else { Colours::BREEZE_LIGHT };
                return None;
            }
            _ => {}
        }
        if matches!(message, Message::Choose(_) | Message::AddApp) && self.is_editing() {
            self.notice = Some("Choose Done or Cancel first.".into());
            return None;
        }
        let document = self.document.as_mut()?;
        // Two quick clicks can arrive before the window is drawn again, so an index may be old.
        let functions = document.functions(self.menu).len();
        match message {
            Message::Choose(menu) => self.open(menu),
            Message::AddApp => self.page = Page::AddApp { search: String::new() },
            Message::Search(text) => self.page = Page::AddApp { search: text },
            Message::PickApp(index) => {
                let program = self.programs.get(index)?;
                let existing = document.app_for(&program.classes);
                let app = existing.unwrap_or_else(|| {
                    let app = document.add_app(&program.patterns());
                    for function in layouts::for_program(&program.classes) {
                        document.add_function(Menu::App(app), &function);
                    }
                    app
                });
                self.open(Menu::App(app));
            }
            Message::RemoveApp(index) => {
                if self.menu == Menu::App(index) {
                    document.remove_app(index);
                    self.open(Menu::Normal);
                }
            }
            Message::AddFunction => self.page = Page::AddFunction,
            Message::PickPreset(index) => {
                document.add_function(self.menu, presets::all().get(index)?);
                self.open(self.menu);
            }
            Message::OwnFunction => self.page = Page::Edit(Box::new(Editor::new(None))),
            Message::Change(index) => {
                let function = document.functions(self.menu).into_iter().nth(index)?;
                self.page = Page::Edit(Box::new(Editor::new(Some((index, function)))));
            }
            Message::Delete(index) => {
                if index < functions {
                    document.remove_function(self.menu, index);
                }
            }
            Message::Move(from, to) => {
                if from.max(to) < functions {
                    document.move_function(self.menu, from, to);
                }
            }
            Message::Done => {
                let Page::Edit(editor) = &self.page else { return None };
                match editor.function() {
                    Ok(function) => {
                        match editor.index {
                            Some(index) => document.set_function(self.menu, index, &function),
                            None => document.add_function(self.menu, &function),
                        }
                        self.open(self.menu);
                    }
                    Err(reason) => self.notice = Some(reason.into()),
                }
            }
            Message::Cancel => self.open(self.menu),
            Message::Save => return self.save(),
            message => {
                if let Page::Edit(editor) = &mut self.page {
                    editor.update(message);
                }
            }
        }
        None
    }

    fn open(&mut self, menu: Menu) {
        self.menu = menu;
        self.page = Page::Functions;
        self.notice = None;
    }

    fn save(&mut self) -> Option<Effect> {
        let document = self.document.as_ref()?;
        let apps = document.apps();
        let empty = (0..apps.len()).find(|app| document.functions(Menu::App(*app)).is_empty());
        let saved = match empty {
            Some(app) => Err(format!(
                "{} has no functions. Add one, or remove the app.",
                self.app_name(&apps[app])
            )),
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
                self.original = text;
                self.notice = Some("Saved.".into());
                Some(Effect::Apply)
            }
            Err(error) => {
                self.notice = Some(format!("Not saved: {error}"));
                None
            }
        }
    }

    /// The names of the programs, or what stands in the file for those that are not installed.
    fn app_name(&self, app: &App) -> String {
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
        names.join(", ")
    }

    pub fn view(&self) -> Element<'_, Message> {
        let colours = self.colours;
        let Some(document) = &self.document else {
            return container(text(self.notice.as_deref().unwrap_or_default())).padding(24).into();
        };
        let page = match &self.page {
            Page::Functions => self.view_functions(document),
            Page::AddApp { search } => self.view_programs(search),
            Page::AddFunction => view_presets(self.colours),
            Page::Edit(editor) => editor.view(self.colours),
        };
        let content = container(scrollable(container(page).padding(24).width(Fill)).height(Fill));
        column![
            row![self.view_apps(document), content.width(Fill)].height(Fill),
            rule::horizontal(1).style(move |_| colours.rule()),
            self.view_bar(),
        ]
        .into()
    }

    fn view_apps<'a>(&'a self, document: &Document) -> Element<'a, Message> {
        let colours = self.colours;
        let entry = |name: String, menu| {
            let is_chosen = menu == self.menu && !matches!(self.page, Page::AddApp { .. });
            button(text(name))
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
        let (name, remove) = match self.menu {
            Menu::Normal => ("The menu for all other apps".into(), None),
            Menu::App(index) => {
                let remove = button(text("Remove app"))
                    .style(move |_, status| colours.negative_button(status));
                (
                    format!("The menu for {}", self.app_name(&apps[index])),
                    Some(remove.on_press(Message::RemoveApp(index))),
                )
            }
        };
        let functions = document.functions(self.menu);
        let last = functions.len().saturating_sub(1);
        let mut list = Column::new().spacing(8);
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
            let entry = row![
                description,
                small("Up", "up", up),
                small("Down", "down", down),
                small("Change", "change", Some(Message::Change(index))),
                small("Delete", "delete", Some(Message::Delete(index))),
            ];
            list = list.push(
                container(entry.spacing(6).align_y(Center))
                    .padding(12)
                    .style(move |_| colours.view()),
            );
        }
        let heading = row![text(name).size(20).width(Fill)].push(remove).align_y(Center);
        let add = button(text("Add function"))
            .style(move |_, status| colours.main_button(status))
            .on_press(Message::AddFunction);
        column![heading, list, add].spacing(16).into()
    }

    fn view_programs(&self, search: &str) -> Element<'_, Message> {
        let colours = self.colours;
        let wanted = search.to_lowercase();
        let mut list = Column::new().spacing(2);
        for (index, program) in self.programs.iter().enumerate() {
            if program.name.to_lowercase().contains(&wanted) {
                let entry = button(text(&program.name))
                    .width(Fill)
                    .style(move |_, status| colours.entry(false, status));
                let entry = entry.on_press(Message::PickApp(index));
                list = list.push(container(entry).id(format!("program-{index}")));
            }
        }
        let search = text_input("Search", search).id("search").on_input(Message::Search);
        let search = search.style(move |_, status| colours.field(status));
        // Above the list, which can be long.
        let cancel = button(text("Cancel"))
            .style(move |_, status| colours.button(status))
            .on_press(Message::Cancel);
        let top = row![search, cancel].spacing(8).align_y(Center);
        column![text("Which app gets its own menu?").size(20), top, list].spacing(16).into()
    }

    fn view_bar(&self) -> Element<'_, Message> {
        let colours = self.colours;
        let bar = if self.is_closing {
            row![
                text("There are changes that are not saved.").width(Fill),
                button(text("Close without saving"))
                    .style(move |_, status| colours.negative_button(status))
                    .on_press(Message::CloseWithoutSaving),
                button(text("Keep editing"))
                    .style(move |_, status| colours.main_button(status))
                    .on_press(Message::KeepEditing),
            ]
        } else {
            // Not while a function is open: it would look as if that were saved, too.
            let is_changed = self.document.as_ref().is_some_and(Document::is_changed);
            let can_save = is_changed && !matches!(self.page, Page::Edit(_));
            row![
                text(self.notice.as_deref().unwrap_or_default()).width(Fill),
                button(text("Save"))
                    .style(move |_, status| colours.main_button(status))
                    .on_press_maybe(can_save.then_some(Message::Save)),
            ]
        };
        container(bar.spacing(12).align_y(Center)).padding(12).into()
    }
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

fn describe(function: &Function) -> String {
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

    fn view(&self, colours: Colours) -> Element<'_, Message> {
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
            actions = actions.push(self.view_action(*slot, colours));
        }
        let buttons = row![
            button(text("Done"))
                .style(move |_, status| colours.main_button(status))
                .on_press(Message::Done),
            button(text("Cancel"))
                .style(move |_, status| colours.button(status))
                .on_press(Message::Cancel),
        ];
        column![
            text(heading).size(20),
            title,
            row![when("Turning the ring", false), when("Pressing the centre", true)].spacing(24),
            actions,
            space().height(4),
            buttons.spacing(8),
        ]
        .spacing(16)
        .into()
    }

    fn view_action(&self, slot: Slot, colours: Colours) -> Element<'_, Message> {
        let draft = &self.actions[slot as usize];
        let kind = pick_list(ActionKind::ALL, Some(draft.kind), move |kind| {
            Message::ActionKind(slot, kind)
        })
        .style(move |_, status| colours.choice(status))
        .menu_style(move |_| colours.menu());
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
        row![text(slot.title()).width(90), kind.width(140), container(what).width(Fill)]
            .spacing(12)
            .align_y(Center)
            .into()
    }
}
