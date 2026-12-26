#[path = "shared/listener.rs"]
mod listener;

use std::fs;
use std::io::Write;
use std::path::Path;
use std::process::Command;
use std::sync::{Arc, Mutex};

use odial::config::{Config, Menu};
use odial::preview::Preview;
use odial::setup::{Setup, Sources, UnknownTouchpad};

const KNOWN: (u16, u16) = (0x2808, 0x0357);
const UNKNOWN: (u16, u16) = (0x04f3, 0x31af);
const HUGE: &str = "[layout]\nicon_width = 1\nicon_height = 1\ncenter_x = 2000\n\
                    center_y = 2000\ndiameter = 4000\nbutton_diameter = 10\n";

fn load(path: &Path, touchpad: (u16, u16), known_first: bool) -> anyhow::Result<Setup> {
    Setup::load(Some(path), touchpad, known_first)
}

#[derive(Clone, Default)]
struct Log(Arc<Mutex<Vec<u8>>>);

impl Write for Log {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().write(bytes)
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

/// Reloads and returns what was logged, also while reading the file.
fn reload(sources: &mut Sources, load: impl FnOnce() -> anyhow::Result<Setup>) -> String {
    let log = Log::default();
    let writer = log.clone();
    listener::keep_another();
    let subscriber =
        tracing_subscriber::fmt().with_ansi(false).with_writer(move || writer.clone()).finish();
    tracing::subscriber::with_default(subscriber, || sources.reload(load()));
    String::from_utf8(log.0.lock().unwrap().clone()).unwrap()
}

#[test]
fn a_new_configuration_replaces_the_old_one() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config.toml");
    fs::write(&path, "[settings]\nmenu_slices = 6").unwrap();
    let (mut sources, mut current) = Sources::new(load(&path, KNOWN, true).unwrap());
    fs::write(&path, "[settings]\nmenu_slices = 7").unwrap();
    let log = reload(&mut sources, || load(&path, KNOWN, true));
    assert!(current.has_changed().unwrap());
    assert_eq!(current.borrow_and_update().config.settings.menu_slices, 7);
    assert!(log.contains("INFO"), "{log}");
}

#[test]
fn a_mistake_keeps_the_old_configuration_and_is_logged() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config.toml");
    fs::write(&path, "").unwrap();
    let (mut sources, current) = Sources::new(load(&path, KNOWN, true).unwrap());
    fs::write(&path, "[settings]\nmenu_slices = 70").unwrap();
    let log = reload(&mut sources, || load(&path, KNOWN, true));
    assert!(!current.has_changed().unwrap());
    assert!(log.contains("config.toml") && log.contains("menu_slices"), "{log}");
}

#[test]
fn what_is_skipped_in_the_file_is_logged_when_it_is_read_again() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config.toml");
    fs::write(&path, "").unwrap();
    let (mut sources, current) = Sources::new(load(&path, KNOWN, true).unwrap());
    fs::write(&path, "[settings]\nmenu_slices = 7\nmenu_slizes = 8").unwrap();
    let log = reload(&mut sources, || load(&path, KNOWN, true));
    assert_eq!(current.borrow().config.settings.menu_slices, 7);
    let warning = log.lines().find(|line| line.contains("WARN")).unwrap();
    assert!(warning.contains("line 3") && warning.contains("menu_slizes"), "{log}");
}

#[test]
fn a_misspelled_layout_is_named_when_it_is_needed() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config.toml");
    fs::write(&path, HUGE).unwrap();
    let (mut sources, _current) = Sources::new(load(&path, UNKNOWN, true).unwrap());
    fs::write(&path, HUGE.replace("[layout]", "[layuot]")).unwrap();
    let log = reload(&mut sources, || load(&path, UNKNOWN, true));
    assert!(log.contains("`layuot` is not known") && log.contains("keeping the old"), "{log}");
}

#[test]
fn a_missing_layout_keeps_the_old_configuration_and_is_logged() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config.toml");
    fs::write(&path, HUGE).unwrap();
    let (mut sources, current) = Sources::new(load(&path, UNKNOWN, true).unwrap());
    fs::write(&path, "").unwrap();
    let loaded = load(&path, UNKNOWN, true);
    assert!(loaded.as_ref().is_err_and(|error| error.is::<UnknownTouchpad>()));
    let log = reload(&mut sources, || loaded);
    assert!(!current.has_changed().unwrap());
    assert!(log.contains("04f3:31af") && log.contains("[layout]"), "{log}");
}

#[test]
fn an_installed_odial_keeps_the_layout_it_knows() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config.toml");
    fs::write(&path, HUGE).unwrap();
    assert_eq!(load(&path, KNOWN, true).unwrap().layout.diameter, 919.0);
    assert_eq!(load(&path, KNOWN, false).unwrap().layout.diameter, 4000.0);
    assert_eq!(load(&path, UNKNOWN, true).unwrap().layout.diameter, 4000.0);
}

#[test]
fn a_preview_replaces_only_the_menus_and_only_for_a_time() {
    let config = |text: &str| Config::parse(text).unwrap();
    let function = |title: &str| {
        format!("[[default.function]]\ntitle = \"{title}\"\nclockwise = {{ scroll = 1 }}\n")
    };
    let file = config(&format!(
        "[settings]\nmenu_slices = 6\n[display]\nmargin = 8\n{}",
        function("File")
    ));
    let setup = |config: Config| Setup::new(config, KNOWN, true);
    let (mut sources, current) = Sources::new(setup(file.clone()).unwrap());
    let title = || current.borrow().config.default.functions[0].title.clone();

    let new = config(&format!("{HUGE}[settings]\nmenu_slices = 9\n{}", function("New")));
    sources.show(Some(Preview { config: Some(new), menu: Menu::Others }));
    assert_eq!(title(), "New");
    let shown = current.borrow().clone();
    assert_eq!(shown.chosen, Some(Menu::Others));
    assert_eq!((&shown.config.settings, shown.config.display), (&file.settings, file.display));
    assert_eq!((shown.layout.diameter, shown.config.layout), (919.0, None));

    sources.reload(Ok(setup(config(&function("Other file"))).unwrap()));
    assert_eq!(title(), "New", "it stays while the window is open");
    assert_eq!(current.borrow().config.settings.menu_slices, 4);
    sources.show(Some(Preview { config: None, menu: Menu::App(2) }));
    assert_eq!((title().as_str(), current.borrow().chosen), ("Other file", Some(Menu::App(2))));
    sources.show(None);
    assert_eq!((title().as_str(), current.borrow().chosen), ("Other file", None));
}

/// Runs `inside_a_home_without_a_file` with a home of its own.
#[test]
fn without_a_file_the_defaults_are_used_again() {
    let home = tempfile::tempdir().unwrap();
    fs::create_dir(home.path().join("odial")).unwrap();
    let output = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "inside_a_home_without_a_file", "--nocapture"])
        .env("XDG_CONFIG_HOME", home.path())
        .env("APPDATA", home.path())
        .env(HOME, home.path())
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&output.stdout).into_owned();
    assert!(output.status.success() && text.contains("everything checked"), "{text}");
}

const HOME: &str = "ODIAL_TEST_HOME";

/// Does nothing unless started by `without_a_file_the_defaults_are_used_again`.
#[test]
fn inside_a_home_without_a_file() {
    let Some(home) = std::env::var_os(HOME) else { return };
    let path = Path::new(&home).join("odial/config.toml");
    fs::write(&path, "[settings]\nmenu_slices = 6").unwrap();
    let load = || Setup::load(None, KNOWN, true);
    let (mut sources, current) = Sources::new(load().unwrap());
    assert_eq!(current.borrow().config.settings.menu_slices, 6);
    fs::remove_file(&path).unwrap();
    sources.reload(load());
    assert_eq!(current.borrow().config, Config::parse("").unwrap());
    println!("everything checked");
}
