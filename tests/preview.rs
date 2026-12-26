//! The rules for what the settings window shows, without a connection to it.

use std::sync::Arc;

use odial::config::{Active, Config, Menu, Window};
use odial::preview::{Current, Desk, Draft, Preview};
use odial::setup::Setup;
use tokio::sync::watch;

const NEW: &str = "[[default.function]]\ntitle = \"New\"\nclockwise = { scroll = 1 }\n";

struct Rig {
    windows: watch::Sender<Active>,
    previews: watch::Receiver<Option<Preview>>,
    desk: Desk<u32>,
}

impl Rig {
    /// With a menu for Kate.
    fn new() -> Self {
        let config = "[[app]]\nmatch = [\"kate\"]\n[[app.function]]\ntitle = \"Undo\"\nclockwise = { scroll = 1 }\n";
        let setup = Setup::new(Config::parse(config).unwrap(), (0x2808, 0x0357), true).unwrap();
        let (windows, active) = watch::channel(Active::default());
        let (desk, previews) = Desk::new(watch::channel(Arc::new(setup)).1, active);
        Self { windows, previews, desk }
    }

    fn uses(&self, class: &str, is_settings: bool) {
        let window = Window { class: class.into(), ..Default::default() };
        self.windows.send_replace(Active { window, is_settings, ..Default::default() });
    }

    /// Of the preview: whether it has menus, and which one is chosen.
    fn shown(&self) -> Option<(bool, Menu)> {
        self.previews.borrow().as_ref().map(|preview| (preview.config.is_some(), preview.menu))
    }
}

fn draft(text: Option<&str>, menu: Menu) -> Draft {
    Draft { text: text.map(Into::into), menu }
}

#[test]
fn the_current_menu_is_that_of_the_window_used_last() {
    let rig = Rig::new();
    let current = |menu, class: &str| Current {
        menu,
        window: Window { class: class.into(), ..Default::default() },
    };
    assert_eq!((rig.desk.current(), rig.desk.is_active()), (current(Menu::Others, ""), false));
    let kate = current(Menu::App(0), "org.kde.kate");
    for is_settings in [false, true] {
        rig.uses("org.kde.kate", is_settings);
        assert_eq!((rig.desk.current(), rig.desk.is_active()), (kate.clone(), is_settings));
    }
    rig.uses("game", false);
    assert_eq!(rig.desk.current(), current(Menu::Others, "game"), "it has no menu");
}

#[test]
fn a_draft_becomes_the_preview() {
    let mut rig = Rig::new();
    rig.desk.show(1, draft(Some(NEW), Menu::App(3))).unwrap();
    let config = Some(Config::parse(NEW).unwrap());
    assert_eq!(*rig.previews.borrow_and_update(), Some(Preview { config, menu: Menu::App(3) }));
    rig.desk.show(1, draft(Some(NEW), Menu::App(3))).unwrap();
    assert!(!rig.previews.has_changed().unwrap(), "nothing is new");
    rig.desk.show(1, draft(None, Menu::Others)).unwrap();
    assert_eq!(rig.shown(), Some((false, Menu::Others)), "the file as it is");
}

#[test]
fn a_draft_with_a_mistake_changes_nothing() {
    let mut rig = Rig::new();
    let mistake = || draft(Some("[[app]]\nmatch = [\"x\"]\n"), Menu::Others);
    let error = rig.desk.show(1, mistake()).unwrap_err().to_string();
    assert!(error.contains("functions"), "{error}");
    assert_eq!(rig.shown(), None);
    rig.desk.show(1, draft(Some(NEW), Menu::App(3))).unwrap();
    rig.desk.show(2, mistake()).unwrap_err();
    assert_eq!(rig.shown(), Some((true, Menu::App(3))));
    rig.desk.leave(&2);
    assert_eq!(rig.shown(), Some((true, Menu::App(3))), "it is still that of the first window");
}

#[test]
fn a_preview_ends_with_its_window() {
    let mut rig = Rig::new();
    assert!(rig.desk.show(1, draft(Some(NEW), Menu::Others)).unwrap(), "a new window");
    assert!(!rig.desk.show(1, draft(None, Menu::App(1))).unwrap(), "the same one");
    assert!(rig.desk.show(2, draft(None, Menu::App(2))).unwrap(), "another one takes over");
    rig.desk.leave(&1);
    assert_eq!(rig.shown(), Some((false, Menu::App(2))), "the other one is still open");
    rig.desk.leave(&2);
    assert_eq!(rig.shown(), None);
    assert!(rig.desk.show(2, draft(None, Menu::Others)).unwrap(), "it counts as new again");
}
