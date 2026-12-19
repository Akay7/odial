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
    applications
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
