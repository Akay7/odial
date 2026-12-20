//! The installed programs, from their `.desktop` files.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::{env, fs};

#[derive(Debug, Clone, PartialEq)]
pub struct Application {
    /// For people, in their language if the file has it.
    pub name: String,
    /// What its windows may report as their class. Depending on how the program was built, that
    /// is `StartupWMClass` or the name of the file.
    pub classes: Vec<String>,
}

impl Application {
    /// The classes to save. odial looks for them inside of the class of a window, so "Blender"
    /// is enough for "blender-5.1", and it also fits the next version.
    pub fn patterns(&self) -> Vec<String> {
        let mut patterns: Vec<String> = Vec::new();
        for class in &self.classes {
            let covers =
                |pattern: &str, class: &str| class.to_lowercase().contains(&pattern.to_lowercase());
            if !patterns.iter().any(|pattern| covers(pattern, class)) {
                patterns.retain(|pattern| !covers(class, pattern));
                patterns.push(class.clone());
            }
        }
        patterns
    }
}

/// The folders with `.desktop` files, the most important first.
pub fn folders() -> Vec<PathBuf> {
    data_folders().into_iter().map(|folder| folder.join("applications")).collect()
}

/// Where programs keep what belongs to them, the user's own folder first.
pub fn data_folders() -> Vec<PathBuf> {
    let variable = |name| env::var_os(name).filter(|value| !value.is_empty());
    let own = variable("XDG_DATA_HOME").map(PathBuf::from).or_else(|| {
        let home = variable("HOME")?;
        Some(Path::new(&home).join(".local/share"))
    });
    let system = variable("XDG_DATA_DIRS").unwrap_or_else(|| "/usr/local/share:/usr/share".into());
    own.into_iter().chain(env::split_paths(&system)).collect()
}

/// Sorted by name. `language` is like the variable `LANG`.
pub fn find(folders: &[PathBuf], language: &str) -> Vec<Application> {
    let mut seen = HashSet::new();
    let mut applications = Vec::new();
    for folder in folders {
        for path in desktop_files(folder) {
            let Ok(relative) = path.strip_prefix(folder) else { continue };
            let id = relative.with_extension("").to_string_lossy().replace('/', "-");
            // Also if it is hidden: that is how users hide an entry of the system.
            if seen.insert(id.clone())
                && let Ok(text) = fs::read_to_string(&path)
            {
                applications.extend(read(&text, id, language));
            }
        }
    }
    applications.sort_by_key(|application| application.name.to_lowercase());
    // The name of merged entries can show that another one belongs to them.
    loop {
        let count = applications.len();
        applications = merge(applications);
        if applications.len() == count {
            break;
        }
    }
    applications.sort_by_key(|application| application.name.to_lowercase());
    applications
}

/// One entry for all versions and packages of a program.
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

fn desktop_files(folder: &Path) -> Vec<PathBuf> {
    /// Deeper than any real folder, and an end for links that go in circles.
    const DEEPEST: usize = 4;

    fn collect(folder: &Path, depth: usize, files: &mut Vec<PathBuf>) {
        let entries = fs::read_dir(folder).into_iter().flatten().flatten();
        for path in entries.map(|entry| entry.path()) {
            if path.is_dir() {
                if depth < DEEPEST {
                    collect(&path, depth + 1, files);
                }
            } else if path.extension().is_some_and(|ending| ending == "desktop") && path.is_file() {
                files.push(path);
            }
        }
    }

    let mut files = Vec::new();
    collect(folder, 0, &mut files);
    files
}

fn read(text: &str, id: String, language: &str) -> Option<Application> {
    let mut lines = text.lines().map(str::trim).skip_while(|line| *line != "[Desktop Entry]");
    lines.next()?;
    let entries: Vec<_> = lines
        .take_while(|line| !line.starts_with('['))
        .filter_map(|line| line.split_once('='))
        .map(|(key, value)| (key.trim(), value.trim()))
        .collect();
    let get = |wanted: &str| {
        let entry = entries.iter().find(|(key, value)| *key == wanted && !value.is_empty());
        entry.map(|(_, value)| *value)
    };
    let is_true = |key| get(key) == Some("true");
    if get("Type") != Some("Application") || is_true("NoDisplay") || is_true("Hidden") {
        return None;
    }
    // `ru_RU.UTF-8` means `ru_RU` and, if there is none, `ru`.
    let region = language.split(['.', '@']).next().unwrap_or_default();
    let language = region.split('_').next().unwrap_or_default();
    let name = get(&format!("Name[{region}]"))
        .or_else(|| get(&format!("Name[{language}]")))
        .or_else(|| get("Name"))?;
    let mut classes = vec![id];
    if let Some(class) = get("StartupWMClass") {
        classes.retain(|id| !id.eq_ignore_ascii_case(class));
        classes.insert(0, class.to_owned());
    }
    Some(Application { name: unescape(name), classes })
}

/// Only what can appear in a name.
fn unescape(text: &str) -> String {
    text.replace("\\s", " ").replace("\\\\", "\\")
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
            .filter(|(class, _)| !pattern.is_empty() && class.to_lowercase().contains(&pattern));
        // The shortest is the closest, and an exact one is the shortest possible.
        let closest = matching.min_by_key(|(class, _)| class.chars().count());
        closest.map(|(_, application)| application)
    })
}
