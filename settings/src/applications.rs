//! The installed programs. `platform::applications` finds them.

use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::time::Instant;

use odial::config::fits;

#[derive(Debug, Clone, PartialEq)]
pub struct Application {
    /// For people, in their language if the file has it.
    pub name: String,
    /// What its windows may report as their class. Depending on how the program was built, that
    /// is `StartupWMClass` or the name of the file. After `=` it is the whole name, as in the
    /// configuration, and otherwise perhaps only a part.
    pub classes: Vec<String>,
}

/// A class without the sign for a whole name.
pub fn bare(class: &str) -> &str {
    class.strip_prefix('=').unwrap_or(class)
}

impl Application {
    /// The classes to save. odial looks for them inside of the class of a window, unless they are
    /// whole names. So "Blender" is enough for "blender-5.1", and it also fits the next version.
    pub fn patterns(&self) -> Vec<String> {
        let mut patterns: Vec<String> = Vec::new();
        for class in &self.classes {
            let covers = |pattern: &str, class: &str| {
                let is_no_stricter = !pattern.starts_with('=') || class.starts_with('=');
                is_no_stricter && fits(&pattern.to_lowercase(), &bare(class).to_lowercase(), "")
            };
            if !patterns.iter().any(|pattern| covers(pattern, class)) {
                patterns.retain(|pattern| !covers(class, pattern));
                patterns.push(class.clone());
            }
        }
        patterns
    }
}

/// One entry for all versions and packages of a program. Sorted by name.
pub fn merged(mut applications: Vec<Application>) -> Vec<Application> {
    applications.sort_by_key(|application| application.name.to_lowercase());
    // The name of merged entries can show that another one belongs to them.
    loop {
        let count = applications.len();
        applications = merge(applications);
        if applications.len() == count {
            break;
        }
    }
    shorten_names(&mut applications);
    applications.sort_by_key(|application| application.name.to_lowercase());
    applications
}

/// Leaves only the names themselves, except where two programs would then have the same one.
fn shorten_names(applications: &mut [Application]) {
    let names: Vec<_> =
        applications.iter().map(|one| without_ending(&one.name).to_owned()).collect();
    let keys: Vec<_> = names.iter().map(|name| name.to_lowercase()).collect();
    for (index, name) in names.into_iter().enumerate() {
        if keys.iter().filter(|key| **key == keys[index]).count() == 1 {
            applications[index].name = name;
        }
    }
}

fn merge(applications: Vec<Application>) -> Vec<Application> {
    let mut merged: Vec<Application> = Vec::new();
    for application in applications {
        // Several, if only this one shows that they belong together.
        let (mut same, others): (Vec<_>, _) =
            merged.into_iter().partition(|other| is_same(other, &application));
        merged = others;
        same.push(application);
        merged.extend(same.into_iter().reduce(join));
    }
    merged
}

fn is_same(one: &Application, other: &Application) -> bool {
    let shares_class = || one.classes.iter().any(|class| contains(&other.classes, class));
    one.name == other.name || common_name(&one.name, &other.name).is_some() && shares_class()
}

fn join(mut one: Application, other: Application) -> Application {
    if one.name != other.name
        && let Some(name) = common_name(&one.name, &other.name)
    {
        one.name = name;
    }
    for class in other.classes {
        if !contains(&one.classes, &class) {
            one.classes.push(class);
        }
    }
    one
}

fn contains(classes: &[String], wanted: &str) -> bool {
    classes.iter().any(|class| class.eq_ignore_ascii_case(wanted))
}

/// "Blender" for "Blender 5.1" and "Blender 5.2", and nothing if the first words differ.
fn common_name(one: &str, other: &str) -> Option<String> {
    let others: Vec<_> = other.split_whitespace().collect();
    let words = one.split_whitespace().filter(|word| others.contains(word));
    (one.split_whitespace().next() == others.first().copied())
        .then(|| words.collect::<Vec<_>>().join(" "))
}

/// The program that one of the patterns in the configuration stands for.
pub fn recognise<'a>(
    applications: &'a [Application],
    patterns: &[String],
) -> Option<&'a Application> {
    patterns.iter().find_map(|pattern| {
        let pattern = pattern.to_lowercase();
        let matching = applications.iter().flat_map(|application| {
            application.classes.iter().map(move |class| (class, application))
        });
        let matching = matching
            .filter(|(class, _)| fits(&pattern, &bare(class).to_lowercase(), ""))
            .filter(|_| !pattern.is_empty());
        // The shortest is the closest, and an exact one is the shortest possible.
        let closest = matching.min_by_key(|(class, _)| class.chars().count());
        closest.map(|(_, application)| application)
    })
}

/// What to call a program, from the title of its window and the name of its file. Many titles
/// begin with a document: "(Unsaved) — Blender 5.3.1" is "Blender".
pub fn name_in_title<'a>(title: &'a str, program: &str) -> &'a str {
    let parts = [" - ", " – ", " — ", " | "].into_iter().fold(vec![title], |parts, line| {
        parts.into_iter().flat_map(|part| part.split(line)).collect()
    });
    let name = parts.into_iter().rfind(|part| has_word(part, program));
    name.map_or(title, without_ending).trim()
}

/// Whether the word is in the text, and not only as a part of another one.
fn has_word(text: &str, word: &str) -> bool {
    let (text, word) = (text.to_lowercase(), word.to_lowercase());
    let is_free = |letter: Option<char>| !letter.is_some_and(char::is_alphanumeric);
    let is_whole = |(start, _): (usize, &str)| {
        let (before, after) = (&text[..start], &text[start + word.len()..]);
        is_free(before.chars().next_back()) && is_free(after.chars().next())
    };
    !word.is_empty() && text.match_indices(&word).any(is_whole)
}

/// Without a version and the kind of processor at the end.
fn without_ending(name: &str) -> &str {
    let mut name = name.trim();
    loop {
        let shorter = without_version(without_processor(name));
        if shorter == name {
            return name;
        }
        name = shorter;
    }
}

/// Without "x64", "(64-bit)" or "(64 bit)" at the end. Windows can have it in any language.
fn without_processor(name: &str) -> &str {
    const ALONE: [&str; 6] = ["x64", "x86", "amd64", "arm64", "64-bit", "32-bit"];
    const BEGINNINGS: [&str; 8] = ["x64", "x86", "amd64", "arm64", "64-", "32-", "64 ", "32 "];
    let in_brackets = name.strip_suffix(')').and_then(|name| name.rsplit_once(" ("));
    let start = if let Some((start, end)) = in_brackets {
        let end = end.to_lowercase();
        BEGINNINGS.iter().any(|beginning| end.starts_with(beginning)).then_some(start)
    } else {
        let parts = name.rsplit_once(' ');
        parts.filter(|(_, end)| is_one_of(end, &ALONE)).map(|(start, _)| start)
    };
    start.map(without_loose_end).filter(|start| !start.is_empty()).unwrap_or(name)
}

/// Without "5.3.1" or "v8" at the end. A number like that of "Doom 3" stays.
fn without_version(name: &str) -> &str {
    let Some((start, end)) = name.rsplit_once(' ') else { return name };
    let number = end.strip_prefix(['v', 'V']).unwrap_or(end);
    let is_number = number.starts_with(|first: char| first.is_ascii_digit())
        && number.chars().all(|letter| letter.is_ascii_digit() || letter == '.');
    let is_version = is_number && (end.starts_with('v') || number.contains('.'));
    let start = without_loose_end(start);
    if is_version && !start.is_empty() { start } else { name }
}

/// Without what led to something that is gone, as in "Tool - " or "Tool, version ".
fn without_loose_end(name: &str) -> &str {
    let without_signs = |name: &'_ str| name.trim_end_matches([' ', '-', '–', '—', ':', ',']).len();
    let name = &name[..without_signs(name)];
    match name.rsplit_once(' ') {
        Some((start, end)) if is_one_of(end, &["version", "v."]) => &start[..without_signs(start)],
        _ => name,
    }
}

fn is_one_of(word: &str, words: &[&str]) -> bool {
    words.iter().any(|one| one.eq_ignore_ascii_case(word))
}

/// Waits for the programs until the deadline. If they take longer, it gives back the receiver, so
/// that the window can open without them.
pub fn in_time(
    programs: Receiver<Vec<Application>>,
    deadline: Instant,
) -> Result<Vec<Application>, Receiver<Vec<Application>>> {
    match programs.recv_timeout(deadline.saturating_duration_since(Instant::now())) {
        Ok(found) => Ok(found),
        Err(RecvTimeoutError::Timeout) => Err(programs),
        // Nobody looks for them any more.
        Err(RecvTimeoutError::Disconnected) => Ok(Vec::new()),
    }
}
