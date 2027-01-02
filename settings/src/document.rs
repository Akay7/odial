//! Changes the text of the configuration, and only where the user changed something.

use std::mem;

use odial::config::{
    self, Aim, Config, DEFAULT_CONFIG, Display, HIDE_AFTER, Modifier, Size, Style, Window, fits,
};
use odial::preview::Draft;
use toml_edit::{
    Array, ArrayOfTables, DocumentMut, InlineTable, Item, RawString, Table, TableLike, Value,
};

use crate::applications::bare;
use crate::{layouts, presets};

/// Whose functions: an application of the file, by its place, or all others.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Menu {
    Normal,
    App(usize),
    /// A group, by its place, in the menu of an application or in the normal one.
    Group {
        app: Option<usize>,
        index: usize,
    },
}

impl Menu {
    /// The menu that a group is in. Any other is already one.
    pub fn outer(self) -> Self {
        match self {
            Self::Group { app, .. } => app.map_or(Self::Normal, Self::App),
            menu => menu,
        }
    }

    /// The group at that place in this menu.
    pub fn group(self, index: usize) -> Self {
        match self {
            Self::App(app) => Self::Group { app: Some(app), index },
            _ => Self::Group { app: None, index },
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Action {
    /// Names such as `KEY_LEFTCTRL`.
    Keys(Vec<String>),
    Scroll(i64),
    Command(String),
}

/// Everything that a function can have in the file.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Function {
    pub title: String,
    pub icon: Option<String>,
    pub threshold: Option<f64>,
    pub clockwise: Option<Action>,
    pub counterclockwise: Option<Action>,
    pub press: Option<Action>,
    pub value: Option<String>,
    pub unit: Option<String>,
    /// `None` also for one that only a later version knows. That stays in the file.
    pub modifier: Option<Modifier>,
    /// Instead of actions.
    pub wheel: Option<Wheel>,
    /// Whether the dial is on the screen meanwhile.
    pub show: Option<bool>,
    /// Its own functions, if it is a group.
    pub functions: Option<Vec<Function>>,
}

/// The radial menu of an app or game.
#[derive(Debug, Clone, PartialEq)]
pub struct Wheel {
    /// The button that opens it, such as `KEY_TAB`.
    pub hold: String,
    /// What points in it. `None` for the usual one, or for one that only a later version knows.
    pub aim: Option<Aim>,
    pub reach: Option<f64>,
    /// Whether the mouse goes back afterwards.
    pub back: Option<bool>,
}

/// What a function does things for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Use {
    Turning,
    Pressing,
    Wheel,
}

impl Function {
    /// Whether it does something when the ring is turned.
    pub fn turns(&self) -> bool {
        self.clockwise.is_some() || self.counterclockwise.is_some()
    }

    /// `None` if it does nothing that this version knows. One that is for turning can also have
    /// an action for pressing.
    pub fn used_for(&self) -> Option<Use> {
        [
            (Use::Wheel, self.wheel.is_some()),
            (Use::Turning, self.turns()),
            (Use::Pressing, self.press.is_some()),
        ]
        .into_iter()
        .find_map(|(what, is_it)| is_it.then_some(what))
    }
}

/// What an application is recognised by.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct App {
    /// For people, if the file has one.
    pub name: Option<String>,
    pub patterns: Vec<String>,
    pub titles: Vec<String>,
}

impl App {
    /// Whether it is recognised by the same. It can have got another name.
    fn is_same(&self, other: &Self) -> bool {
        (&self.patterns, &self.titles) == (&other.patterns, &other.titles)
    }
}

fn count<T: PartialEq>(list: &[T], wanted: &T) -> usize {
    list.iter().filter(|item| *item == wanted).count()
}

impl App {
    /// Whether odial would use this menu for windows with one of the classes.
    pub fn is_for(&self, classes: &[String]) -> bool {
        let classes: Vec<_> = classes.iter().map(|class| bare(class).to_lowercase()).collect();
        let mut patterns = self.patterns.iter().map(|pattern| pattern.trim().to_lowercase());
        patterns.any(|pattern| classes.iter().any(|class| fits(&pattern, class, "")))
    }
}

#[derive(Debug, Clone)]
pub struct Document {
    toml: DocumentMut,
    /// The text in the file, and what `toml` writes for it. They can differ in what the
    /// library does not keep, such as the line ends of Windows.
    file: String,
    unchanged: String,
    /// The menus in the file.
    saved: Menus,
    ignored: Vec<String>,
    /// The `repeated_titles` in the file.
    repeated: Vec<String>,
}

#[derive(Debug, Clone, Default)]
struct Menus {
    normal: Vec<Function>,
    apps: Vec<SavedApp>,
}

#[derive(Debug, Clone)]
struct SavedApp {
    app: App,
    show: Option<bool>,
    windows_dial: Option<bool>,
    functions: Vec<Function>,
}

/// The switches of an application.
const SHOW: &str = "show";
const WINDOWS_DIAL: &str = "windows_dial";

/// Some programs put it at the start of a text.
const BYTE_ORDER_MARK: char = '\u{feff}';

impl Document {
    /// Fails with odial's own message if it would refuse the text.
    pub fn parse(text: &str) -> Result<Self, String> {
        let config = Config::parse(text).map_err(|error| error.to_string())?;
        let toml: DocumentMut =
            text.parse().map_err(|error: toml_edit::TomlError| error.to_string())?;
        for section in ["display", "settings"] {
            // odial would also read a list of the values.
            if toml.get(section).is_some_and(|section| !section.is_table_like()) {
                return Err(format!("`{section}` must be a section, not a list"));
            }
        }
        let unchanged = toml.to_string();
        let saved = Menus::default();
        let ignored = config.ignored;
        let repeated = Vec::new();
        let mut document =
            Self { toml, file: text.to_owned(), unchanged, saved, ignored, repeated };
        document.saved = document.menus();
        document.repeated = document.repeated_titles();
        Ok(document)
    }

    /// What odial skips in the file because it does not know it, with its line.
    pub fn ignored(&self) -> &[String] {
        &self.ignored
    }

    pub fn is_changed(&self) -> bool {
        self.toml.to_string() != self.unchanged
    }

    /// Call it when `text`, from the function of that name, is in the file.
    pub fn mark_saved(&mut self, text: &str) {
        self.file = text.to_owned();
        self.unchanged = self.toml.to_string();
        self.saved = self.menus();
        self.repeated = self.repeated_titles();
        self.ignored = Config::parse(text).map(|config| config.ignored).unwrap_or_default();
    }

    fn menus(&self) -> Menus {
        let saved = |(index, app)| SavedApp {
            app,
            show: self.switch_of(index, SHOW),
            windows_dial: self.switch_of(index, WINDOWS_DIAL),
            functions: self.functions(Menu::App(index)),
        };
        let apps = self.apps().into_iter().enumerate();
        Menus { normal: self.functions(Menu::Normal), apps: apps.map(saved).collect() }
    }

    /// Which application of the file each one is, by its place there. `None` for a new one. A file
    /// can have several entries for the same windows, or some that this version cannot compare, so
    /// those with the same name come first.
    fn places_in_file(&self) -> Vec<Option<usize>> {
        let apps = self.apps();
        let mut places = vec![None; apps.len()];
        let mut is_taken = vec![false; self.saved.apps.len()];
        for fits in [App::eq as fn(&App, &App) -> bool, App::is_same] {
            for (app, place) in apps.iter().zip(&mut places).filter(|(_, place)| place.is_none()) {
                let mut saved = self.saved.apps.iter().zip(&is_taken);
                *place = saved.position(|(saved, is_taken)| !is_taken && fits(&saved.app, app));
                if let Some(place) = *place {
                    is_taken[place] = true;
                }
            }
        }
        places
    }

    /// What the file has for an application. `None` if that is new.
    fn saved_app(&self, index: usize) -> Option<&SavedApp> {
        let place = (*self.places_in_file().get(index)?)?;
        self.saved.apps.get(place)
    }

    /// Where the application is now, also if it has got another name.
    pub fn place_of(&self, app: &App) -> Option<usize> {
        let apps = self.apps();
        let place = apps.iter().position(|other| other == app);
        place.or_else(|| apps.iter().position(|other| other.is_same(app)))
    }

    /// The functions that the file has for an application or for all others.
    fn saved_functions(&self, menu: Menu) -> Option<&Vec<Function>> {
        match menu.outer() {
            Menu::App(index) => self.saved_app(index).map(|saved| &saved.functions),
            _ => Some(&self.saved.normal),
        }
    }

    /// Whether odial takes the application without functions, because it is to have the dial of
    /// Windows, or because the file has it like that. A later version can use something else
    /// instead.
    pub fn can_be_empty(&self, index: usize) -> bool {
        let is_of_later_version =
            |saved: &SavedApp| saved.functions.is_empty() && saved.windows_dial != Some(true);
        self.uses_windows_dial(index) || self.saved_app(index).is_some_and(is_of_later_version)
    }

    /// Whether the file has the same function in the menu.
    pub fn is_saved(&self, menu: Menu, function: &Function) -> bool {
        self.saved_functions(menu).is_some_and(|saved| saved.contains(function))
    }

    /// Whether the menu of an application, or of all others, differs from the file.
    pub fn is_menu_unsaved(&self, menu: Menu) -> bool {
        let is_app_as_saved = match menu.outer() {
            Menu::App(index) => self.saved_app(index).is_some_and(|saved| {
                self.apps().get(index) == Some(&saved.app)
                    && self.is_shown_for(index) == saved.show.unwrap_or(true)
                    && self.uses_windows_dial(index) == saved.windows_dial.unwrap_or(false)
            }),
            _ => true,
        };
        !is_app_as_saved || self.saved_functions(menu) != Some(&self.functions(menu.outer()))
    }

    /// Which functions of the menu are new or changed. Those of a group are compared with the
    /// group of the same title in the file, or else with the one at the same place if that title
    /// is gone, because then it has another name now.
    pub fn unsaved_functions(&self, menu: Menu) -> Vec<bool> {
        let functions = self.functions(menu);
        let outer = self.saved_functions(menu).map_or(&[][..], Vec::as_slice);
        let saved = match menu {
            Menu::Group { index, .. } => {
                let now = self.functions(menu.outer());
                let title = now.get(index).map(|group| group.title.as_str()).unwrap_or_default();
                let mut groups = outer.iter().filter(|function| function.functions.is_some());
                let renamed = outer
                    .get(index)
                    .filter(|group| !now.iter().any(|other| other.title == group.title));
                let group = groups.find(|group| group.title == title).or(renamed);
                group.and_then(|group| group.functions.as_deref()).unwrap_or_default()
            }
            _ => outer,
        };
        let is_unsaved =
            |(index, function)| count(&functions[..index], function) >= count(saved, function);
        functions.iter().enumerate().map(is_unsaved).collect()
    }

    /// The applications that are only in the file.
    pub fn removed_apps(&self) -> Vec<&App> {
        let places = self.places_in_file();
        let saved = self.saved.apps.iter().enumerate();
        let removed = saved.filter(|(place, _)| !places.contains(&Some(*place)));
        removed.map(|(_, saved)| &saved.app).collect()
    }

    /// What is in the file, without the changes made here.
    pub fn without_changes(&self) -> Self {
        Self::parse(&self.file).expect("it was read or written before")
    }

    /// Call it when `saved`, which is what was in the file after this `change`, has been written
    /// as `text`. The other changes made here stay.
    pub fn mark_change_saved(&mut self, saved: Self, text: &str, change: impl Fn(&mut Self)) {
        let has_others = self.is_changed();
        let before = std::mem::replace(self, saved);
        self.mark_saved(text);
        if has_others {
            self.toml = before.toml;
            change(self);
        }
    }

    /// Whether the dial appears on the screen.
    pub fn is_dial_shown(&self) -> bool {
        read_show(&self.toml)
    }

    pub fn show_dial(&mut self, show: bool) {
        if show != read_show(&self.toml) {
            self.set("display", "show", show.into());
        }
    }

    pub fn style(&self) -> Style {
        read_style(&self.toml)
    }

    pub fn set_style(&mut self, style: Style) {
        if style != read_style(&self.toml) {
            self.set("display", "style", style.name().into());
        }
    }

    pub fn size(&self) -> Size {
        read_size(&self.toml)
    }

    pub fn set_size(&mut self, size: Size) {
        if size != read_size(&self.toml) {
            self.set("display", "size", size.name().into());
        }
    }

    /// After how many seconds an unused dial leaves the screen. 0 means that it stays.
    pub fn hide_after(&self) -> f64 {
        read_hide_after(&self.toml)
    }

    pub fn set_hide_after(&mut self, seconds: u32) {
        if f64::from(seconds) != read_hide_after(&self.toml) {
            self.set("settings", "hide_after", i64::from(seconds).into());
        }
    }

    /// Changes one setting, in a new section if there is none.
    fn set(&mut self, section: &str, key: &str, value: Value) {
        if !self.toml.contains_key(section) {
            // The comments at the end of the file stay above it.
            let before = self.toml.trailing().as_str().unwrap_or_default().trim_end().to_owned();
            self.toml.set_trailing("");
            let is_first = before.is_empty() && self.toml.to_string().is_empty();
            let mut table = Table::new();
            table.decor_mut().set_prefix(match before.as_str() {
                "" if is_first => String::new(),
                "" => "\n".into(),
                before => format!("{before}\n\n"),
            });
            // At the end, without moving what the user wrote.
            table.set_position(Some(isize::MAX));
            self.toml.insert(section, Item::Table(table));
        }
        let table = self.toml[section].as_table_like_mut().expect("checked when it was read");
        set_value(table, key, value);
    }

    /// The entry that odial uses for a window with one of these classes. The title of a window
    /// can lead to another one, but that is not known here.
    pub fn app_for(&self, classes: &[String]) -> Option<usize> {
        self.apps().iter().position(|app| app.is_for(classes))
    }

    /// The entry that odial would use for this window if all menus here were saved.
    pub fn app_for_window(&self, window: &Window) -> Option<usize> {
        let window = window.to_lowercase();
        let lowercase = |texts: &[String]| -> Vec<_> {
            texts.iter().map(|text| text.trim().to_lowercase()).collect()
        };
        let fits = |app: &App| window.fits(&lowercase(&app.patterns), &lowercase(&app.titles));
        self.apps().iter().position(fits)
    }

    pub fn apps(&self) -> Vec<App> {
        let texts = |app: &dyn TableLike, key| {
            let list = app.get(key).and_then(Item::as_array);
            let texts = list.into_iter().flatten().filter_map(Value::as_str);
            texts.map(ToOwned::to_owned).collect()
        };
        let apps = self.toml.get("app").map(tables).unwrap_or_default();
        apps.iter()
            .map(|app| App {
                name: app.get("name").and_then(Item::as_str).map(ToOwned::to_owned),
                patterns: texts(*app, "match"),
                titles: texts(*app, "title"),
            })
            .collect()
    }

    /// Whether the dial appears on the screen for this application, if it does at all.
    pub fn is_shown_for(&self, index: usize) -> bool {
        self.switch_of(index, SHOW).unwrap_or(true)
    }

    pub fn show_for(&mut self, index: usize, show: bool) {
        if show != self.is_shown_for(index) {
            let is_in_file = self.saved_app(index).is_some_and(|saved| saved.show.is_some());
            self.switch(index, SHOW, show, !show || is_in_file);
        }
    }

    /// Whether the user wants the dial of Windows for this application, where there is one.
    pub fn uses_windows_dial(&self, index: usize) -> bool {
        self.switch_of(index, WINDOWS_DIAL).unwrap_or(false)
    }

    pub fn use_windows_dial(&mut self, index: usize, on: bool) {
        if on != self.uses_windows_dial(index) {
            let saved = self.saved_app(index);
            let is_in_file = saved.is_some_and(|saved| saved.windows_dial.is_some());
            self.switch(index, WINDOWS_DIAL, on, on || is_in_file);
        }
    }

    fn switch_of(&self, index: usize, key: &str) -> Option<bool> {
        tables(self.toml.get("app")?).get(index)?.get(key)?.as_bool()
    }

    /// It is only written if it has to be, or if the user has it in the file.
    fn switch(&mut self, index: usize, key: &str, on: bool, is_written: bool) {
        let Some(app) = self.app_mut(index) else { return };
        if is_written {
            set_value(app, key, on.into());
        } else {
            app.remove(key);
        }
    }

    /// Whether the mistake that odial would refuse this for is in the functions of one of these
    /// applications.
    pub fn is_refused_for(&self, apps: &[usize]) -> bool {
        let Err(error) = self.text() else { return false };
        let mut without = self.clone();
        for index in apps {
            if let Some(app) = without.app_mut(*index) {
                app.remove("function");
                // Then it needs none.
                set_value(app, WINDOWS_DIAL, true.into());
            }
        }
        without.text().err() != Some(error)
    }

    /// Changes what people see, and not which windows it is for. `shown` is what they see if the
    /// file has no name. That is only written if it had one.
    pub fn rename_app(&mut self, index: usize, name: &str, shown: &str) {
        let has_name = self.saved_app(index).is_some_and(|saved| saved.app.name.is_some());
        let Some(app) = self.app_mut(index) else { return };
        if name == shown && !has_name {
            app.remove("name");
        } else {
            set_value(app, "name", name.into());
        }
    }

    fn app_mut(&mut self, index: usize) -> Option<&mut dyn TableLike> {
        match self.toml.get_mut("app")? {
            Item::ArrayOfTables(apps) => Some(apps.get_mut(index)?),
            Item::Value(Value::Array(apps)) => Some(apps.get_mut(index)?.as_inline_table_mut()?),
            _ => None,
        }
    }

    /// For the normal menu, these are the built-in ones unless the file has its own.
    pub fn functions(&self, menu: Menu) -> Vec<Function> {
        match self.function_list(menu) {
            Some(list) => tables(list).into_iter().map(read_function).collect(),
            None if menu == Menu::Normal => {
                tables(&built_in_functions()).into_iter().map(read_function).collect()
            }
            None => Vec::new(),
        }
    }

    /// What the menu has at first. Empty if odial brings nothing for it.
    pub fn default_functions(&self, menu: Menu) -> Vec<Function> {
        match menu {
            Menu::Normal => tables(&built_in_functions()).into_iter().map(read_function).collect(),
            Menu::App(index) => {
                let app = self.apps().into_iter().nth(index);
                // One that is only for some windows of a program is not its usual menu.
                let app = app.filter(|app| app.titles.is_empty()).unwrap_or_default();
                let name = |pattern: &String| {
                    let pattern = pattern.trim();
                    pattern.strip_prefix('=').unwrap_or(pattern).to_owned()
                };
                layouts::for_program(&app.patterns.iter().map(name).collect::<Vec<_>>())
            }
            Menu::Group { .. } => Vec::new(),
        }
    }

    /// The ready-made function with this title: as the menu has it at first, or else as it is in
    /// the list.
    pub fn default_function(&self, menu: Menu, title: &str) -> Option<Function> {
        let own = self.default_functions(menu.outer());
        own.into_iter().chain(presets::all()).find(|function| function.title == title)
    }

    /// Gives the menu the functions that it has at first, if there are any.
    pub fn reset(&mut self, menu: Menu) {
        let functions = self.default_functions(menu);
        if functions.is_empty() || functions == self.functions(menu) {
            return;
        }
        let note = self.note_above(menu);
        let tables = self.functions_mut(menu);
        tables.clear();
        if menu == Menu::Normal {
            // With the comments, as when the user changes this menu for the first time.
            let mut built_in = built_in_functions();
            tables.extend(std::mem::take(as_tables(&mut built_in)));
        } else {
            tables.extend(functions.iter().map(new_table));
        }
        if let Some(first) = tables.get_mut(0).filter(|_| !note.is_empty()) {
            let own = first.decor().prefix().and_then(RawString::as_str).unwrap_or_default();
            let prefix = format!("{}\n\n{}", note.trim_end(), own.trim_start());
            first.decor_mut().set_prefix(prefix);
        }
        self.number();
    }

    /// The comments above the first function of the menu that are not about this function: those
    /// with an empty line below them, and all at the top of the file.
    fn note_above(&self, menu: Menu) -> String {
        let Some(Item::ArrayOfTables(functions)) = self.function_list(menu) else {
            return String::new();
        };
        let prefix = functions.get(0).and_then(|first| first.decor().prefix()?.as_str());
        // It is written like that, also for a file with the line ends of Windows.
        let prefix = prefix.unwrap_or_default().replace("\r\n", "\n");
        let is_top = self.toml.to_string().replace("\r\n", "\n").starts_with(&prefix);
        let end = if is_top { prefix.len() } else { end_of_last_empty_line(&prefix) };
        let note = &prefix[..end];
        if note.trim().is_empty() { String::new() } else { note.to_owned() }
    }

    /// Whether there is such a menu, and not for example a function at the place of a group.
    pub fn is_menu(&self, menu: Menu) -> bool {
        match menu {
            Menu::Normal => true,
            Menu::App(index) => index < self.apps().len(),
            Menu::Group { .. } => self.function_list(menu).is_some(),
        }
    }

    fn function_list(&self, menu: Menu) -> Option<&Item> {
        match menu {
            Menu::Normal => self.toml.get("default")?.get("function"),
            Menu::App(index) => tables(self.toml.get("app")?).get(index)?.get("function"),
            Menu::Group { index, .. } => {
                tables(self.function_list(menu.outer())?).get(index)?.get("function")
            }
        }
    }

    /// Adds an application without functions at the end and returns its place.
    pub fn add_app(&mut self, patterns: &[String]) -> usize {
        self.push_app(Table::new(), patterns)
    }

    /// The same for one that is not an installed program.
    pub fn add_named_app(&mut self, name: &str, pattern: &str) -> usize {
        let mut app = Table::new();
        app.insert("name", Item::Value(name.into()));
        self.push_app(app, &[pattern.to_owned()])
    }

    fn push_app(&mut self, mut app: Table, patterns: &[String]) -> usize {
        let is_first = self.toml.to_string().is_empty();
        app.insert(
            "match",
            Item::Value(Array::from_iter(patterns.iter().map(String::as_str)).into()),
        );
        app.decor_mut().set_prefix(if is_first { "" } else { "\n" });
        let apps = as_tables(self.toml.entry("app").or_insert(Item::None));
        apps.push(app);
        let index = apps.len() - 1;
        self.number();
        index
    }

    pub fn remove_app(&mut self, index: usize) {
        as_tables(self.toml.entry("app").or_insert(Item::None)).remove(index);
        self.number();
    }

    pub fn add_function(&mut self, menu: Menu, function: &Function) {
        self.functions_mut(menu).push(new_table(function));
        self.number();
    }

    pub fn set_function(&mut self, menu: Menu, index: usize, function: &Function) {
        let old = self.functions(menu).swap_remove(index);
        if old == *function {
            return;
        }
        let table = self.functions_mut(menu).get_mut(index).expect("it was read just now");
        write_changes(table, &old, function);
    }

    pub fn remove_function(&mut self, menu: Menu, index: usize) {
        self.functions_mut(menu).remove(index);
        self.number();
    }

    pub fn move_function(&mut self, menu: Menu, from: usize, to: usize) {
        let functions = self.functions_mut(menu);
        let function = functions.remove(from);
        functions.insert(to, function);
        self.number();
    }

    /// The text to save, or why odial would refuse it.
    pub fn text(&self) -> Result<String, String> {
        if self.functions(Menu::Normal).is_empty() && !self.saved.normal.is_empty() {
            // Without any, odial would silently use the built-in ones again.
            return Err("the menu for all other apps has no functions".into());
        }
        if !self.is_changed() {
            return Ok(self.file.clone());
        }
        let mut text = self.toml.to_string();
        let lines = self.file.matches('\n').count();
        if lines > 0 && self.file.matches("\r\n").count() == lines {
            text = text.replace("\r\n", "\n").replace('\n', "\r\n");
        }
        if self.file.starts_with(BYTE_ORDER_MARK) && !text.starts_with(BYTE_ORDER_MARK) {
            text.insert(0, BYTE_ORDER_MARK);
        }
        Config::parse(&text).map_err(|error| error.to_string())?;
        self.check_titles()?;
        Ok(text)
    }

    /// The titles that a menu has more than once, for each time that it has them again.
    fn repeated_titles(&self) -> Vec<String> {
        let mut repeated = Vec::new();
        let mut check = |functions: &[Function]| {
            for (index, Function { title, .. }) in functions.iter().enumerate() {
                let is_repeated = functions[..index].iter().any(|other| other.title == *title);
                if is_repeated && !title.is_empty() {
                    repeated.push(title.clone());
                }
            }
        };
        let apps = (0..self.apps().len()).map(Menu::App);
        for functions in apps.chain([Menu::Normal]).map(|menu| self.functions(menu)) {
            check(&functions);
            functions.iter().filter_map(|group| group.functions.as_deref()).for_each(&mut check);
        }
        repeated
    }

    /// odial does not look at the functions that it skips, but a later version would refuse two
    /// with the same title. Those that the file already has do not count.
    fn check_titles(&self) -> Result<(), String> {
        let repeated = self.repeated_titles();
        let is_new = |title: &&String| count(&repeated, title) > count(&self.repeated, title);
        match repeated.iter().find(is_new) {
            Some(title) => Err(format!("a menu has two functions called `{title}`")),
            None => Ok(()),
        }
    }

    /// Whether the function is a group that got no functions yet. One that the file has like that
    /// is of a later version.
    fn is_unfinished(&self, menu: Menu, function: &Function) -> bool {
        function.functions.as_ref().is_some_and(Vec::is_empty) && !self.is_saved(menu, function)
    }

    /// Removes the groups of the menu that got no functions yet.
    pub fn remove_empty_groups(&mut self, menu: Menu) {
        for (index, function) in self.functions(menu).iter().enumerate().rev() {
            if self.is_unfinished(menu, function) {
                self.remove_function(menu, index);
            }
        }
    }

    /// Whether a `draft` has the application. It then is at the same place as in the file, if
    /// nothing was changed.
    fn is_drafted(&self, index: usize) -> bool {
        let menu = Menu::App(index);
        let functions = self.functions(menu);
        functions.iter().any(|function| !self.is_unfinished(menu, function))
            || functions.is_empty() && self.can_be_empty(index)
    }

    /// What the dial can show of this now, with the menu that is chosen: without the groups and
    /// applications that have no functions yet. `None` if odial would refuse it even so.
    pub fn draft(&self, chosen: Menu) -> Option<Draft> {
        let mut document = self.clone();
        let mut menu = match chosen.outer() {
            Menu::App(index) => config::Menu::App(index),
            _ => config::Menu::Others,
        };
        let apps = self.apps().len();
        for owner in (0..apps).map(Menu::App).chain([Menu::Normal]) {
            document.remove_empty_groups(owner);
        }
        for index in (0..apps).rev() {
            if self.is_drafted(index) {
                continue;
            }
            document.remove_app(index);
            menu = match menu {
                config::Menu::App(chosen) if chosen == index => config::Menu::Others,
                config::Menu::App(chosen) if chosen > index => config::Menu::App(chosen - 1),
                menu => menu,
            };
        }
        Some(Draft { text: Some(document.text().ok()?), menu })
    }

    /// The applications in a `draft`, in their order.
    pub fn drafted_apps(&self) -> Vec<App> {
        let apps = self.apps().into_iter().enumerate();
        apps.filter(|(index, _)| self.is_drafted(*index)).map(|(_, app)| app).collect()
    }

    /// Which other function in the menu and its groups has the key, with the title of its group
    /// if it is in one. odial refuses a key twice there. `index` is the place of the function that
    /// wants it, or `None` for a new one.
    pub fn other_with_key(
        &self,
        menu: Menu,
        index: Option<usize>,
        key: Modifier,
    ) -> Option<(Option<String>, String)> {
        let outer = menu.outer();
        let is_other = |function: &Function, its_menu, place| {
            function.modifier == Some(key) && (its_menu, Some(place)) != (menu, index)
        };
        for (place, function) in self.functions(outer).into_iter().enumerate() {
            if is_other(&function, outer, place) {
                return Some((None, function.title));
            }
            let group = outer.group(place);
            for (place, inner) in function.functions.into_iter().flatten().enumerate() {
                if is_other(&inner, group, place) {
                    return Some((Some(function.title), inner.title));
                }
            }
        }
        None
    }

    /// The functions as `[[...]]` tables, written out if the menu does not have any yet.
    fn functions_mut(&mut self, menu: Menu) -> &mut ArrayOfTables {
        let (_, is_converted) = self.function_tables(menu);
        if is_converted {
            self.number();
        }
        self.function_tables(menu).0
    }

    /// Also tells whether something had to be written differently for that.
    fn function_tables(&mut self, menu: Menu) -> (&mut ArrayOfTables, bool) {
        let (owner, was_converted): (&mut Table, bool) = match menu {
            Menu::Normal => {
                let owner = self.toml.entry("default").or_insert_with(|| {
                    let mut owner = Table::new();
                    owner.set_implicit(true);
                    Item::Table(owner)
                });
                let owner = as_table(owner);
                owner.entry("function").or_insert_with(built_in_functions);
                (owner, false)
            }
            Menu::App(index) => {
                let apps = as_tables(self.toml.entry("app").or_insert(Item::None));
                (apps.get_mut(index).expect("the application is in the list"), false)
            }
            Menu::Group { index, .. } => {
                let (functions, was_converted) = self.function_tables(menu.outer());
                (functions.get_mut(index).expect("the group is in the menu"), was_converted)
            }
        };
        let functions = owner.entry("function").or_insert(Item::None);
        let is_converted = was_converted || !functions.is_array_of_tables();
        (as_tables(functions), is_converted)
    }

    /// The text is written in the order of these numbers. They are only right for what was read.
    fn number(&mut self) {
        fn number(table: &mut Table, next: &mut isize) {
            for (_, item) in table.iter_mut() {
                let tables: Vec<&mut Table> = match item {
                    Item::Table(table) => vec![table],
                    Item::ArrayOfTables(tables) => tables.iter_mut().collect(),
                    _ => continue,
                };
                for table in tables {
                    table.set_position(Some(*next));
                    *next += 1;
                    number(table, next);
                }
            }
        }
        number(self.toml.as_table_mut(), &mut 0);
    }
}

fn read_show(toml: &DocumentMut) -> bool {
    let show = toml.get("display").and_then(|display| display.get("show")?.as_bool());
    show.unwrap_or(Display::default().show)
}

fn read_style(toml: &DocumentMut) -> Style {
    let name = toml.get("display").and_then(|display| display.get("style")?.as_str());
    let style = Style::ALL.into_iter().find(|style| Some(style.name()) == name);
    style.unwrap_or(Display::default().style)
}

fn read_size(toml: &DocumentMut) -> Size {
    let name = toml.get("display").and_then(|display| display.get("size")?.as_str());
    let size = Size::ALL.into_iter().find(|size| Some(size.name()) == name);
    size.unwrap_or(Display::default().size)
}

fn read_hide_after(toml: &DocumentMut) -> f64 {
    let seconds = toml.get("settings").and_then(|settings| number(settings.get("hide_after")?));
    seconds.unwrap_or(HIDE_AFTER)
}

/// Written with or without a point.
fn number(item: &Item) -> Option<f64> {
    item.as_float().or_else(|| Some(item.as_integer()? as f64))
}

/// Keeps a comment at the end of the line.
fn set_value(table: &mut dyn TableLike, key: &str, mut value: Value) {
    if let Some(old) = table.get(key).and_then(Item::as_value) {
        *value.decor_mut() = old.decor().clone();
        *table.get_mut(key).expect("it was there just now") = Item::Value(value);
    } else {
        table.remove(key);
        table.insert(key, Item::Value(value));
    }
}

fn end_of_last_empty_line(text: &str) -> usize {
    let mut place = 0;
    let mut end = 0;
    for line in text.split_inclusive('\n') {
        place += line.len();
        if line.trim().is_empty() {
            end = place;
        }
    }
    end
}

fn built_in_functions() -> Item {
    let built_in: DocumentMut =
        DEFAULT_CONFIG.parse().expect("the built-in configuration is valid");
    built_in["default"]["function"].clone()
}

/// The tables of `[[name]]` or `name = [{ ... }]`.
fn tables(item: &Item) -> Vec<&dyn TableLike> {
    match item {
        Item::ArrayOfTables(tables) => tables.iter().map(|table| table as _).collect(),
        Item::Value(Value::Array(list)) => {
            list.iter().filter_map(Value::as_inline_table).map(|table| table as _).collect()
        }
        _ => Vec::new(),
    }
}

/// Rewrites `name = [{ ... }]` as `[[name]]`.
fn as_tables(item: &mut Item) -> &mut ArrayOfTables {
    if !item.is_array_of_tables() {
        let tables = std::mem::take(item).into_array_of_tables().unwrap_or_default();
        *item = Item::ArrayOfTables(tables);
    }
    item.as_array_of_tables_mut().expect("it is one now")
}

/// Rewrites `name = { ... }` as `[name]`.
fn as_table(item: &mut Item) -> &mut Table {
    if !item.is_table() {
        *item = Item::Table(std::mem::take(item).into_table().unwrap_or_default());
    }
    item.as_table_mut().expect("it is one now")
}

fn read_function(table: &dyn TableLike) -> Function {
    let text = |key| table.get(key).and_then(Item::as_str).map(ToOwned::to_owned);
    let action = |key| table.get(key).and_then(Item::as_table_like).and_then(read_action);
    Function {
        title: text("title").unwrap_or_default(),
        icon: text("icon"),
        threshold: table.get("threshold").and_then(number),
        clockwise: action("clockwise"),
        counterclockwise: action("counterclockwise"),
        press: action("press"),
        value: text("value"),
        unit: text("unit"),
        modifier: Modifier::ALL
            .into_iter()
            .find(|key| table.get("modifier").and_then(Item::as_str) == Some(key.name())),
        wheel: table.get("wheel").and_then(Item::as_table_like).and_then(read_wheel),
        show: table.get("show").and_then(Item::as_bool),
        functions: table
            .get("function")
            .map(|functions| tables(functions).into_iter().map(read_function).collect()),
    }
}

fn read_wheel(table: &dyn TableLike) -> Option<Wheel> {
    let aim = table.get("aim").and_then(Item::as_str);
    Some(Wheel {
        hold: table.get("hold")?.as_str()?.to_owned(),
        aim: Aim::ALL.into_iter().find(|known| aim == Some(known.name())),
        reach: table.get("reach").and_then(number),
        back: table.get("back").and_then(Item::as_bool),
    })
}

fn new_table(function: &Function) -> Table {
    let mut table = Table::new();
    table.decor_mut().set_prefix("\n");
    table.insert("title", Item::Value(function.title.as_str().into()));
    let titled = Function { title: function.title.clone(), ..Default::default() };
    write_changes(&mut table, &titled, function);
    if let Some(functions) = &function.functions {
        let functions = ArrayOfTables::from_iter(functions.iter().map(new_table));
        table.insert("function", Item::ArrayOfTables(functions));
    }
    table
}

fn read_action(table: &dyn TableLike) -> Option<Action> {
    if let Some(keys) = table.get("keys").and_then(Item::as_array) {
        let names = keys.iter().filter_map(Value::as_str);
        return Some(Action::Keys(names.map(ToOwned::to_owned).collect()));
    }
    if let Some(steps) = table.get("scroll").and_then(Item::as_integer) {
        return Some(Action::Scroll(steps));
    }
    table.get("command").and_then(Item::as_str).map(|text| Action::Command(text.to_owned()))
}

fn action_setting(action: &Action) -> (&'static str, Value) {
    match action {
        Action::Keys(names) => ("keys", Array::from_iter(names.iter().map(String::as_str)).into()),
        Action::Scroll(steps) => ("scroll", Value::from(*steps)),
        Action::Command(text) => ("command", Value::from(text.as_str())),
    }
}

fn action_value(action: &Action) -> Value {
    Value::InlineTable(InlineTable::from_iter([action_setting(action)]))
}

/// 45, not 45.0, as people write it.
fn number_value(number: f64) -> Value {
    if number.fract() == 0.0 { Value::from(number as i64) } else { Value::from(number) }
}

/// Keeps what is not known of the wheel, and what has not changed. Only a way to point that is not
/// known goes with any change, because the user then saw the usual one.
fn write_wheel(table: &mut dyn TableLike, old: Option<&Wheel>, new: &Wheel) {
    if old == Some(new) {
        return;
    }
    if old.is_none() || table.get("wheel").is_none_or(|wheel| !wheel.is_table_like()) {
        table.remove("wheel");
        table.insert("wheel", Item::Value(InlineTable::new().into()));
    }
    let wheel = table.get_mut("wheel").and_then(Item::as_table_like_mut).expect("it is one now");
    let old = |is_same: fn(&Wheel, &Wheel) -> bool| old.is_some_and(|old| is_same(old, new));
    for (key, is_same, value) in [
        ("hold", old(|old, new| old.hold == new.hold), Some(new.hold.as_str().into())),
        (
            "aim",
            new.aim.is_some() && old(|old, new| old.aim == new.aim),
            new.aim.map(|aim| aim.name().into()),
        ),
        ("reach", old(|old, new| old.reach == new.reach), new.reach.map(number_value)),
        ("back", old(|old, new| old.back == new.back), new.back.map(Value::from)),
    ] {
        match value {
            _ if is_same => {}
            Some(value) => set_value(wheel, key, value),
            None => {
                wheel.remove(key);
            }
        }
    }
}

/// Except for the functions of a group, which are changed one by one.
fn write_changes(table: &mut dyn TableLike, old: &Function, new: &Function) {
    fn text(text: &Option<String>) -> Option<Value> {
        text.as_deref().map(Value::from)
    }
    // An action of the same kind keeps what is not known of it.
    let actions = [
        ("clockwise", &old.clockwise, &new.clockwise),
        ("counterclockwise", &old.counterclockwise, &new.counterclockwise),
        ("press", &old.press, &new.press),
    ];
    for (key, old, new) in actions {
        if old == new {
            continue;
        }
        let is_same_kind =
            old.as_ref().map(mem::discriminant) == new.as_ref().map(mem::discriminant);
        match (new, table.get_mut(key).and_then(Item::as_table_like_mut)) {
            (Some(new), Some(action)) if is_same_kind => {
                let (key, value) = action_setting(new);
                set_value(action, key, value);
            }
            (Some(new), _) => set_value(table, key, action_value(new)),
            (None, _) => {
                table.remove(key);
            }
        }
    }
    match &new.wheel {
        Some(wheel) => {
            write_wheel(table, old.wheel.as_ref(), wheel);
            if old.wheel.is_none() {
                // odial refuses these beside a wheel, also those that are not known here.
                let others = ["clockwise", "counterclockwise", "press", "threshold", "value"];
                for key in others.into_iter().chain(["unit", "modifier"]) {
                    table.remove(key);
                }
            }
        }
        // One that is not known here goes as well, once the function does something else.
        None if old.used_for() != new.used_for() && new.used_for().is_some() => {
            table.remove("wheel");
        }
        None => {}
    }
    let mut set = |key: &str, is_changed: bool, value: Option<Value>| {
        if !is_changed {
            return;
        }
        match value {
            Some(value) => set_value(table, key, value),
            None => {
                table.remove(key);
            }
        }
    };
    set("title", old.title != new.title, Some(new.title.as_str().into()));
    set("icon", old.icon != new.icon, text(&new.icon));
    set("threshold", old.threshold != new.threshold, new.threshold.map(number_value));
    // One that is not known here, of the kind that the function had before.
    set("press", !old.turns() && new.turns() && new.press.is_none(), None);
    let is_for_pressing = old.press.is_none() && new.press.is_some() && !new.turns();
    set("clockwise", is_for_pressing, None);
    set("counterclockwise", is_for_pressing, None);
    set("value", old.value != new.value, text(&new.value));
    set("unit", old.unit != new.unit, text(&new.unit));
    set("show", old.show != new.show, new.show.map(Value::from));
    // odial refuses one without the turning, so then also one that is not known here goes.
    let key = new.modifier.filter(|_| new.turns());
    let is_changed =
        if new.turns() { old.modifier != new.modifier } else { old.turns() || is_for_pressing };
    set("modifier", is_changed, key.map(|key| key.name().into()));
}
