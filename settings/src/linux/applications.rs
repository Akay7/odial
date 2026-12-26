//! The installed programs, from their `.desktop` files.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver};
use std::{env, fs};

use odial::config::Window;
use odial::linux::scheme::data_folders;

use crate::applications::{Application, merged};

/// The classes of what KDE shows besides the apps, such as the desktop.
const DESKTOP: [&str; 2] = ["plasmashell", "org.kde.plasmashell"];

/// What the app of a window is recognised by, or nothing if that is not known.
pub fn pattern(window: &Window) -> Option<String> {
    let [class, executable] = [&window.class, &window.executable].map(|text| text.trim());
    // The class, because it is always the same.
    let pattern = if class.is_empty() { executable } else { class };
    (!pattern.is_empty() && !DESKTOP.contains(&class)).then(|| pattern.to_owned())
}

/// The place of the program that this window belongs to. Only a whole class counts: a game can
/// have a name that begins like that of a program.
pub fn place_of(programs: &[Application], window: &Window) -> Option<usize> {
    let of_window = window.class.trim().to_lowercase();
    let is_same = |class: &String| class.to_lowercase() == of_window;
    programs.iter().position(|program| program.classes.iter().any(is_same))
}

/// Looks for them. The result is there at once.
pub fn search() -> Receiver<Vec<Application>> {
    let (found, programs) = mpsc::channel();
    let _ = found.send(installed());
    programs
}

/// With their names in the language of the user.
pub fn installed() -> Vec<Application> {
    let language = ["LC_ALL", "LC_MESSAGES", "LANG"].into_iter();
    let mut language = language.filter_map(|name| env::var(name).ok());
    let language = language.find(|value| !value.is_empty()).unwrap_or_default();
    find(&folders(), &language)
}

/// The folders with `.desktop` files, the most important first.
pub fn folders() -> Vec<PathBuf> {
    data_folders().into_iter().map(|folder| folder.join("applications")).collect()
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
    merged(applications)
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
