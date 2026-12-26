use std::fs::File;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::Mutex;

use clap::Parser;
use iced::futures::stream;
use iced::keyboard::key::Named;
use iced::keyboard::{Event as KeyEvent, Key};
use iced::widget::operation::{self, AbsoluteOffset};
use iced::{Event, Size, Subscription, Task, event, system, window};
use odial::preview::Draft;
use odial::{files, kde, scheme};
use odial_settings::colours::Colours;
use odial_settings::link::{self, Link};
use odial_settings::window::{Effect, Message, SEARCH_LIST, Window};
use odial_settings::{applications, service};
use tokio::sync::watch;

/// The same as the name of the `.desktop` file, so that the desktop finds the icon.
const APPLICATION_ID: &str = kde::SETTINGS_WINDOW;

/// Settings window for the dial menus of odial
#[derive(Parser)]
#[command(version)]
struct Arguments {
    /// Configuration file [default: ~/.config/odial/config.toml]
    #[arg(long, value_name = "FILE")]
    config: Option<PathBuf>,
    /// Bring the window that is already open to the front, and open none
    #[arg(long)]
    raise: bool,
}

fn main() -> ExitCode {
    let arguments = Arguments::parse();
    if arguments.raise {
        return finish(link::raise(&files::runtime_directory().join("odial-raise-settings.js")));
    }
    // odial may use another file than the one that is named here.
    let has_preview = arguments.config.is_none();
    let path = match arguments.config {
        Some(path) => Ok(path),
        None => files::user_directory("XDG_CONFIG_HOME", ".config")
            .map(|folder| folder.join("config.toml")),
    };
    // So that the dial does not open a second window, and the dial stays on the
    // screen. Without the lock it still works.
    let lock = File::create(files::settings_lock()).ok();
    // This may have to wait for a moment while odial or the display look at the lock.
    let _ = lock.as_ref().map(File::lock_shared);
    finish(path.and_then(|path| Ok(run(path, has_preview)?)))
}

fn finish(result: anyhow::Result<()>) -> ExitCode {
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("odial-settings: {error:#}");
            ExitCode::FAILURE
        }
    }
}

fn run(path: PathBuf, has_preview: bool) -> iced::Result {
    let link = if has_preview { link::connect() } else { Link::none() };
    let (drafts, opened) = (link.drafts, link.opened);
    let first = drafts.clone();
    // `boot` only runs once, but could run again as far as the compiler knows.
    let recalled = Mutex::new(Some(link.recalled));
    let boot = move || {
        let language = ["LC_ALL", "LC_MESSAGES", "LANG"].into_iter();
        let mut language = language.filter_map(|name| std::env::var(name).ok());
        let language = language.find(|value| !value.is_empty()).unwrap_or_default();
        let programs = applications::find(&applications::folders(), &language);
        let mut window =
            Window::new(path.clone(), programs).opened_on(opened.clone().unwrap_or_default());
        show(&first, window.draft());
        let recalled = recalled.lock().ok().and_then(|mut recalled| recalled.take());
        let recalls = recalled.map_or_else(Task::none, |mut recalled| {
            Task::run(
                stream::poll_fn(move |context| recalled.poll_recv(context)),
                Message::Recalled,
            )
        });
        match scheme::chosen() {
            Some(scheme) => (window.with_colours(Colours::of(scheme)), recalls),
            None => (window, Task::batch([system::theme().map(Message::Mode), recalls])),
        }
    };
    let settings = window::Settings {
        size: Size::new(860.0, 620.0),
        min_size: Some(Size::new(640.0, 400.0)),
        // To ask about changes that are not saved.
        exit_on_close_request: false,
        platform_specific: window::settings::PlatformSpecific {
            application_id: APPLICATION_ID.into(),
            ..Default::default()
        },
        ..Default::default()
    };
    let update = move |window: &mut Window, message| {
        let task = update(window, message);
        show(&drafts, window.draft());
        task
    };
    iced::application(boot, update, Window::view)
        .title("odial settings")
        .theme(Window::theme)
        .window(settings)
        .subscription(subscription)
        .run()
}

/// Lets odial know if there is something new to show.
fn show(drafts: &watch::Sender<Option<Draft>>, draft: Option<Draft>) {
    drafts.send_if_modified(|current| {
        let is_new = draft.is_some() && *current != draft;
        if is_new {
            *current = draft;
        }
        is_new
    });
}

fn update(window: &mut Window, message: Message) -> Task<Message> {
    match window.update(message) {
        Some(Effect::Apply) => {
            Task::perform(async { service::apply(Path::new("systemctl")) }, Message::Applied)
        }
        Some(Effect::Close) => iced::exit(),
        // There is no widget with this name, so none has the focus then.
        Some(Effect::Unfocus) => operation::focus("nothing"),
        Some(Effect::Scroll(position)) => {
            operation::scroll_to(SEARCH_LIST, AbsoluteOffset { x: None, y: Some(position) })
        }
        None => Task::none(),
    }
}

fn subscription(window: &Window) -> Subscription<Message> {
    let closing = window::close_requests().map(|_| Message::CloseRequested);
    if window.is_asking() {
        // As in every dialog. A key that is held must not also answer the next one.
        let answers = event::listen_with(|event, _, _| match event {
            Event::Keyboard(KeyEvent::KeyPressed {
                key: Key::Named(key), repeat: false, ..
            }) => match key {
                Named::Enter => Some(Message::SaveAndClose),
                Named::Escape => Some(Message::KeepEditing),
                _ => None,
            },
            _ => None,
        });
        return Subscription::batch([closing, answers]);
    }
    if window.is_adding() {
        let answers = event::listen_with(|event, _, _| match event {
            Event::Keyboard(KeyEvent::KeyPressed {
                key: Key::Named(key), repeat: false, ..
            }) => match key {
                Named::Enter => Some(Message::AddCurrent),
                Named::Escape => Some(Message::NotNow),
                _ => None,
            },
            _ => None,
        });
        return Subscription::batch([closing, answers]);
    }
    if !window.is_recording() {
        return closing;
    }
    // Also keys that a part of the window has used itself.
    let keys = event::listen_with(|event, _, _| match event {
        Event::Keyboard(KeyEvent::KeyPressed { physical_key, .. }) => {
            Some(Message::KeyPressed(physical_key))
        }
        Event::Keyboard(KeyEvent::KeyReleased { physical_key, .. }) => {
            Some(Message::KeyReleased(physical_key))
        }
        Event::Window(window::Event::Unfocused) => Some(Message::FocusLost),
        _ => None,
    });
    Subscription::batch([closing, keys])
}
