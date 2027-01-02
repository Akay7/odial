//! Takes out of a configuration what this version does not know, so that one of a later version
//! can be read. Whatever it does know is still checked by `config`.

use std::borrow::Cow;
use std::mem;

use serde::Deserialize;
use serde::de::value::{Error, StrDeserializer};
use serde::de::{Deserializer, Error as _, IntoDeserializer, Visitor};
use serde::forward_to_deserialize_any;
use toml::Spanned;
use toml::de::{DeArray, DeTable, DeValue};

use crate::config::{
    Aim, Display, Function, Layout, Modifier, Position, RawAction, RawApp, RawConfig, RawProfile,
    RawSettings, RawWheel, Size, Style,
};

pub struct Skipped {
    /// For people, in the order of the lines.
    pub notes: Vec<String>,
    /// The places of the applications that are not in the table any more.
    pub apps: Vec<usize>,
}

pub fn skip(text: &str, table: &mut DeTable) -> Skipped {
    let mut skipper = Skipper { notes: Vec::new() };
    let apps = skipper.config(table);
    // The parts of the file are not looked at in their order.
    skipper.notes.sort_by_key(|(place, _)| *place);
    let (mut line, mut start) = (1, 0);
    let with_line = |(place, note)| {
        line += text[start..place].matches('\n').count();
        start = place;
        format!("line {line}: {note}")
    };
    Skipped { notes: skipper.notes.into_iter().map(with_line).collect(), apps }
}

struct Skipper {
    /// With their places in the text.
    notes: Vec<(usize, String)>,
}

impl Skipper {
    fn note(&mut self, place: usize, note: String) {
        self.notes.push((place, note));
    }

    /// Returns the places of the applications that are left out.
    fn config(&mut self, config: &mut DeTable) -> Vec<usize> {
        self.unknown::<RawConfig>(config);
        if let Some(settings) = table(config, "settings") {
            self.gone(settings);
            self.unknown::<RawSettings>(settings);
        }
        if let Some(place) = config.get("layout").map(|layout| layout.span().start)
            && let Some(layout) = table(config, "layout")
            && self.unknown::<Layout>(layout)
            && fields::<Layout>().iter().any(|name| !layout.contains_key(*name))
        {
            let note = "the layout is left out, because it needs what is not known";
            self.note(place, note.into());
            config.remove("layout");
        }
        if let Some(display) = table(config, "display") {
            self.unknown::<Display>(display);
            self.choice::<Style>(display, "style");
            self.choice::<Size>(display, "size");
            self.choice::<Position>(display, "position");
        }
        if let Some(default) = table(config, "default") {
            let is_new = self.unknown::<RawProfile>(default) && !has(default, "function");
            if self.functions(default) || is_new {
                config.remove("default");
            }
        }
        let mut left_out = Vec::new();
        if let Some(DeValue::Array(apps)) = config.get_mut("app").map(Spanned::get_mut) {
            let mut place = 0;
            retain(apps, |app| {
                let works = self.app(app);
                if !works {
                    left_out.push(place);
                }
                place += 1;
                works
            });
        }
        left_out
    }

    /// Removes what 0.4 and earlier had for holding the corner icon. Many files have it, copied
    /// from the defaults, so it is only named if that makes a difference for the user.
    fn gone(&mut self, settings: &mut DeTable) {
        settings.remove("activation_time");
        if let Some(swipe) = settings.remove("swipe")
            && swipe.get_ref().as_bool() == Some(false)
        {
            let note = "`swipe` has no effect any more, because only the swipe switches the dial";
            self.note(swipe.span().start, note.into());
        }
    }

    /// Removes the settings that `T` does not have. Returns whether there were any.
    fn unknown<'a, T: Deserialize<'a>>(&mut self, table: &mut DeTable) -> bool {
        let known = fields::<T>();
        let is_new = |key: &&Spanned<_>| !known.contains(&AsRef::<Cow<str>>::as_ref(key).as_ref());
        let new: Vec<_> = table.keys().filter(is_new).cloned().collect();
        for key in &new {
            let name = key.get_ref().escape_debug();
            self.note(key.span().start, format!("`{name}` is not known"));
            table.remove(key.get_ref().as_ref());
        }
        !new.is_empty()
    }

    /// Removes a setting that is one of several words, if its word is not one of them. Returns whether
    /// that was so.
    fn choice<T: for<'a> Deserialize<'a>>(&mut self, table: &mut DeTable, key: &str) -> bool {
        let Some(value) = table.get(key) else { return false };
        let Some(word) = value.get_ref().as_str() else { return false };
        let word_reader: StrDeserializer<Error> = word.into_deserializer();
        let is_new = T::deserialize(word_reader).is_err();
        if is_new {
            let word = word.escape_debug();
            self.note(value.span().start, format!("the {key} `{word}` is not known"));
            table.remove(key);
        }
        is_new
    }

    /// Whether the entry can be used.
    fn app(&mut self, app: &mut Spanned<DeValue>) -> bool {
        let place = app.span().start;
        let DeValue::Table(app) = app.get_mut() else { return true };
        let is_reduced = self.unknown::<RawApp>(app) | self.functions(app);
        let is_left =
            app.get("windows_dial").is_some_and(|on| on.get_ref().as_bool() == Some(true));
        let has_use = has(app, "function") || is_left;
        if !is_reduced || has_use && (has(app, "match") || has(app, "title")) {
            return true;
        }
        let first = |key| app.get(key)?.get_ref().as_array()?.first()?.get_ref().as_str();
        let name = app.get("name").and_then(|name| name.get_ref().as_str());
        let name = name.or(first("match")).or(first("title")).unwrap_or_default().escape_debug();
        self.note(
            place,
            format!("the app `{name}` is left out, because it needs what is not known"),
        );
        false
    }

    /// Removes the functions that cannot be used, and the list if none is left. Returns whether
    /// the list is gone.
    fn functions(&mut self, owner: &mut DeTable) -> bool {
        let list = owner.get_mut("function").map(Spanned::get_mut);
        let Some(DeValue::Array(functions)) = list else { return false };
        if functions.is_empty() {
            return false;
        }
        retain(functions, |function| self.function(function));
        let is_gone = functions.is_empty();
        if is_gone {
            owner.remove("function");
        }
        is_gone
    }

    /// Whether the function can be used.
    fn function(&mut self, function: &mut Spanned<DeValue>) -> bool {
        const ACTIONS: [&str; 3] = ["clockwise", "counterclockwise", "press"];
        let place = function.span().start;
        let DeValue::Table(function) = function.get_mut() else { return true };
        let mut is_reduced = self.unknown::<Function>(function) | self.functions(function);
        self.choice::<Modifier>(function, "modifier");
        let turned = turns(function);
        for key in ACTIONS {
            if let Some(action) = table(function, key)
                && self.unknown::<RawAction>(action)
                && action.is_empty()
            {
                function.remove(key);
                is_reduced = true;
            }
        }
        if let Some(wheel) = table(function, "wheel") {
            let is_new = self.unknown::<RawWheel>(wheel);
            // Another way to point, or another button, is not what the game expects.
            if self.choice::<Aim>(wheel, "aim") || is_new && !wheel.contains_key("hold") {
                function.remove("wheel");
                is_reduced = true;
            }
        }
        let does_something = has(function, "function")
            || function.contains_key("wheel")
            || ACTIONS.iter().any(|key| function.contains_key(*key));
        if !is_reduced || does_something && function.contains_key("title") {
            // What is left can still be pressed.
            if turned
                && !turns(function)
                && let Some(modifier) = function.remove("modifier")
            {
                let note = "the modifier is left out, because it needs what is not known";
                self.note(modifier.span().start, note.into());
            }
            return true;
        }
        let title = function.get("title").and_then(|title| title.get_ref().as_str());
        let title = title.unwrap_or_default().escape_debug();
        self.note(
            place,
            format!("the function `{title}` is left out, because it needs what is not known"),
        );
        false
    }
}

fn table<'t, 'i>(owner: &'t mut DeTable<'i>, key: &str) -> Option<&'t mut DeTable<'i>> {
    match owner.get_mut(key)?.get_mut() {
        DeValue::Table(table) => Some(table),
        _ => None,
    }
}

fn retain<'i>(list: &mut DeArray<'i>, mut works: impl FnMut(&mut Spanned<DeValue<'i>>) -> bool) {
    let all = mem::replace(list, DeArray::new()).into_iter();
    *list = all.filter_map(|mut entry| works(&mut entry).then_some(entry)).collect();
}

fn turns(function: &DeTable) -> bool {
    function.contains_key("clockwise") || function.contains_key("counterclockwise")
}

/// Whether there is something in the list. Anything but a list is left to `config`.
fn has(owner: &DeTable, key: &str) -> bool {
    owner.get(key).is_some_and(|list| list.get_ref().as_array().is_none_or(|list| !list.is_empty()))
}

/// The names that a struct has in the file, so that there is no second list of them.
fn fields<'a, T: Deserialize<'a>>() -> &'static [&'static str] {
    struct Fields<'f>(&'f mut &'static [&'static str]);

    impl<'de> Deserializer<'de> for Fields<'_> {
        type Error = Error;

        fn deserialize_any<V: Visitor<'de>>(self, _: V) -> Result<V::Value, Error> {
            Err(Error::custom("only for structs"))
        }

        fn deserialize_struct<V: Visitor<'de>>(
            self,
            _: &'static str,
            fields: &'static [&'static str],
            _: V,
        ) -> Result<V::Value, Error> {
            *self.0 = fields;
            Err(Error::custom("only the names were wanted"))
        }

        forward_to_deserialize_any! {
            bool i8 i16 i32 i64 u8 u16 u32 u64 f32 f64 char str string bytes byte_buf option unit
            unit_struct newtype_struct seq tuple tuple_struct map enum identifier ignored_any
        }
    }

    let mut fields: &[&str] = &[];
    let _ = T::deserialize(Fields(&mut fields));
    fields
}

#[cfg(test)]
mod tests {
    use toml::{Table, Value};

    use super::*;

    /// A file with every setting shows later whether newer versions still read all of them.
    #[test]
    fn the_file_with_every_setting_is_complete() {
        fn check<'a, T: Deserialize<'a>>(tables: &[&Table]) {
            assert!(!tables.is_empty() && !fields::<T>().is_empty());
            for name in fields::<T>() {
                let is_there = tables.iter().any(|table| table.contains_key(*name));
                assert!(is_there, "`{name}` is missing in tests/configs/current.toml");
            }
        }
        fn tables<'v>(owners: &[&'v Table], key: &str) -> Vec<&'v Table> {
            let values = owners.iter().filter_map(|owner| owner.get(key));
            let one_or_more = |value: &'v Value| match value {
                Value::Array(list) => list.iter().filter_map(Value::as_table).collect(),
                value => value.as_table().into_iter().collect::<Vec<_>>(),
            };
            values.flat_map(one_or_more).collect()
        }

        let file: Table = include_str!("../tests/configs/current.toml").parse().unwrap();
        let file = &[&file][..];
        check::<RawConfig>(file);
        check::<RawSettings>(&tables(file, "settings"));
        check::<Layout>(&tables(file, "layout"));
        check::<Display>(&tables(file, "display"));
        check::<RawApp>(&tables(file, "app"));
        check::<RawProfile>(&tables(file, "default"));
        let owners = [tables(file, "default"), tables(file, "app")].concat();
        let functions = tables(&owners, "function");
        check::<Function>(&functions);
        let actions = ["clockwise", "counterclockwise", "press"];
        check::<RawWheel>(&tables(&functions, "wheel"));
        check::<RawAction>(&actions.map(|key| tables(&functions, key)).concat());
    }
}
