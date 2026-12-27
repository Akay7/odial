//! The colours that the user has chosen in KDE.

use std::path::{Path, PathBuf};
use std::{env, fs};

use crate::scheme::{KDE_LINE, Scheme};

/// `None` if this is not KDE or its colours cannot be read.
pub fn chosen() -> Option<Scheme> {
    let desktop = env::var("XDG_CURRENT_DESKTOP").unwrap_or_default();
    if !desktop.split(':').any(|name| name == "KDE") {
        return None;
    }
    let own = variable("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| Some(Path::new(&variable("HOME")?).join(".config")));
    let system = variable("XDG_CONFIG_DIRS").unwrap_or_else(|| "/etc/xdg".into());
    let files = own.into_iter().chain(env::split_paths(&system));
    let files: Vec<_> = files.map(|folder| folder.join("kdeglobals")).collect();
    let schemes = data_folders().into_iter();
    let schemes: Vec<_> = schemes.map(|folder| folder.join("color-schemes")).collect();
    kde(&files, &schemes)
}

/// Where programs keep what belongs to them, the user's own folder first.
pub fn data_folders() -> Vec<PathBuf> {
    let own = variable("XDG_DATA_HOME").map(PathBuf::from).or_else(|| {
        let home = variable("HOME")?;
        Some(Path::new(&home).join(".local/share"))
    });
    let system = variable("XDG_DATA_DIRS").unwrap_or_else(|| "/usr/local/share:/usr/share".into());
    own.into_iter().chain(env::split_paths(&system)).collect()
}

fn variable(name: &str) -> Option<std::ffi::OsString> {
    env::var_os(name).filter(|value| !value.is_empty())
}

/// The first of `files` that says something about colours counts. It has them itself, or names
/// a scheme in one of the `schemes` folders. `None` if anything is missing or wrong.
pub fn kde(files: &[PathBuf], schemes: &[PathBuf]) -> Option<Scheme> {
    let mut texts = files.iter().filter_map(|file| fs::read_to_string(file).ok());
    texts.find_map(|text| {
        if text.lines().any(|line| line.trim().starts_with("[Colors:")) {
            return Some(read(&text));
        }
        let name = entry(&text, "General", "ColorScheme")?;
        if name.contains('/') {
            return Some(None);
        }
        let files = schemes.iter().map(|folder| folder.join(format!("{name}.colors")));
        let scheme = files.filter_map(|file| fs::read_to_string(file).ok()).next();
        Some(scheme.and_then(|text| read(&text)))
    })?
}

fn read(text: &str) -> Option<Scheme> {
    let colour = |group: &str, key: &str| {
        let numbers = entry(text, &format!("Colors:{group}"), key)?.split(',');
        let numbers: Option<Vec<u8>> = numbers.map(|number| number.trim().parse().ok()).collect();
        match numbers?[..] {
            // The fourth is the opacity, which has no use here.
            [red, green, blue] | [red, green, blue, _] => Some([red, green, blue]),
            _ => None,
        }
    };
    let text = colour("Window", "ForegroundNormal")?;
    Some(Scheme {
        window: colour("Window", "BackgroundNormal")?,
        view: colour("View", "BackgroundNormal")?,
        button: colour("Button", "BackgroundNormal")?,
        // Older schemes can lack it.
        button_text: colour("Button", "ForegroundNormal").unwrap_or(text),
        text,
        quiet_text: colour("Window", "ForegroundInactive")?,
        selection: colour("Selection", "BackgroundNormal")?,
        selected_text: colour("Selection", "ForegroundNormal")?,
        focus: colour("Window", "DecorationFocus")?,
        negative: colour("Window", "ForegroundNegative")?,
        line: KDE_LINE,
    })
}

fn entry<'a>(text: &'a str, group: &str, key: &str) -> Option<&'a str> {
    let header = format!("[{group}]");
    let lines = text.lines().map(str::trim).skip_while(|line| *line != header).skip(1);
    let mut entries = lines.take_while(|line| !line.starts_with('['));
    entries.find_map(|line| {
        let (name, value) = line.split_once('=')?;
        (name.trim() == key).then(|| value.trim())
    })
}
