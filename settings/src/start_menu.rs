//! What an entry of the Start menu of Windows says about the windows of its program.
//!
//! odial sees the name of a program's file without `.exe` and its application id. The entry has
//! both, but often of something else that only starts the program.

use odial::config::{Window, fits};

use crate::applications::{Application, bare};

/// What Windows tells about an entry. What it does not tell is empty.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Entry<'a> {
    pub name: &'a str,
    /// The application id.
    pub id: &'a str,
    /// What it opens: a file or a website. Apps in a package have none.
    pub target: &'a str,
    pub arguments: &'a str,
}

const EXPLORER: &str = "Microsoft.Windows.Explorer";

/// Programs that run others, open something, or install something. In lower case.
const HOSTS: [&str; 19] = [
    "chrome_proxy",
    "cmd",
    "control",
    "cscript",
    "explorer",
    "java",
    "javaw",
    "mmc",
    "msedge_proxy",
    "mshta",
    "msiexec",
    "powershell",
    "pwsh",
    "python",
    "pythonw",
    "rundll32",
    "setup",
    UPDATER,
    "wscript",
];

/// The program that Squirrel, an installer, starts the others with.
const UPDATER: &str = "update";

/// The program of an entry, or nothing if it opens something else, such as a website, or if
/// nothing is known about its windows.
pub fn application(entry: &Entry) -> Option<Application> {
    let classes: Vec<String> = if entry.id == EXPLORER {
        vec!["=explorer".into()]
    } else if entry.target.is_empty() {
        // An app in a package. Without the mark it is a part of Windows, such as the desktop.
        Some(entry.id).filter(|id| id.contains('!')).map(whole).into_iter().collect()
    } else {
        let file = without_exe(entry.target.rsplit('\\').next()?)?;
        if file.to_lowercase().starts_with("unins") {
            return None;
        }
        let id = Some(entry.id).filter(|id| is_chosen(id));
        program(file, entry.arguments).into_iter().chain(id.map(whole)).collect()
    };
    (!classes.is_empty()).then(|| Application { name: entry.name.to_owned(), classes })
}

/// What the app of a window is recognised by, or nothing if that is not known.
pub fn pattern(window: &Window) -> Option<String> {
    // The parts of Windows that are no apps have no class here.
    Some(name(window)).filter(|name| !name.is_empty()).map(whole)
}

/// Whether the class of an entry is that of this window. A game can have a name that begins like
/// that of a program, but the program can have a version behind it.
pub fn is_same(entry: &str, window: &Window) -> bool {
    let Window { class: of_window, executable, .. } = window.to_lowercase();
    let entry = entry.to_lowercase();
    if entry.starts_with('=') {
        fits(&entry, &of_window, &executable)
    } else {
        entry == bare(&class(name(window))).to_lowercase()
    }
}

/// The place of the program that this window belongs to. The application id comes first: a browser
/// shows websites that it has installed as programs, and each of them has only an id of its own.
pub fn place_of(programs: &[Application], window: &Window) -> Option<usize> {
    let place = |counts: &dyn Fn(&str) -> bool| {
        programs.iter().position(|program| program.classes.iter().any(|class| counts(class)))
    };
    let class = window.class.trim();
    let id = whole(class.strip_prefix(name(window)).unwrap_or(class).trim());
    place(&|class| class.eq_ignore_ascii_case(&id))
        .or_else(|| place(&|class| is_same(class, window)))
}

/// The name of the program, or the class if that is not known.
fn name(window: &Window) -> &str {
    let file = window.executable.rsplit(['\\', '/']).next().unwrap_or_default();
    let name = without_exe(file).unwrap_or(file).trim();
    if name.is_empty() { window.class.trim() } else { name }
}

/// As the configuration marks a whole name. Many are a part of others: "Code" of "Encoder".
fn whole(name: &str) -> String {
    format!("={name}")
}

/// The name of a file that is a program.
fn without_exe(file: &str) -> Option<&str> {
    let (name, end) = file.split_at_checked(file.len().checked_sub(4)?)?;
    (end.eq_ignore_ascii_case(".exe") && !name.is_empty()).then_some(name)
}

/// The name that the program has, whose window will open.
fn program(file: &str, arguments: &str) -> Option<String> {
    let name = file.to_lowercase();
    if name == UPDATER {
        return started_by_updater(arguments).map(class);
    }
    // A website is not the program that shows it.
    let is_host = HOSTS.contains(&name.as_str()) || arguments.contains("://");
    (!is_host).then(|| class(file))
}

/// From `--processStart Program.exe`.
fn started_by_updater(arguments: &str) -> Option<&str> {
    let (_, rest) = arguments.split_once("--processStart")?;
    let rest = rest.trim_start_matches([' ', '=']);
    let file = match rest.strip_prefix('"') {
        Some(quoted) => quoted.split('"').next(),
        None => rest.split(' ').next(),
    };
    without_exe(file?)
}

/// Without a version and "-launcher" at the end. `gimp-3.0` is `gimp`, and only a part of the
/// name, so that it is also found in the next version. Digits that belong to the name stay.
fn class(name: &str) -> String {
    const LAUNCHER: &str = "-launcher";

    let mut name = name;
    let mut has_version = false;
    loop {
        let version = name.rfind(['-', '_', ' ']).filter(|at| {
            let end = &name[at + 1..];
            end.starts_with(|letter: char| letter.is_ascii_digit())
                && end.chars().all(|letter| letter.is_ascii_digit() || letter == '.')
        });
        let launcher = name
            .len()
            .checked_sub(LAUNCHER.len())
            .filter(|at| name.get(*at..).is_some_and(|end| end.eq_ignore_ascii_case(LAUNCHER)));
        match version.or(launcher) {
            Some(at) if at > 0 => {
                name = &name[..at];
                has_version |= version.is_some();
            }
            _ => return if has_version { name.into() } else { whole(name) },
        }
    }
}

/// Whether a program has chosen this id itself. Its windows have it, too, then.
fn is_chosen(id: &str) -> bool {
    let is_path = id.starts_with('{') || id.get(1..3) == Some(":\\");
    // Such as the one of Firefox, which stands for the folder it is in.
    let is_number = id.chars().all(|letter| letter.is_ascii_hexdigit());
    !(is_path || is_number || id.starts_with("Microsoft.AutoGenerated."))
}
