use std::fs::File;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::Parser;
use iced::keyboard::Event as KeyEvent;
use iced::{Event, Size, Subscription, Task, event, system, window};
use odial::{files, kde, scheme};
use odial_settings::colours::Colours;
use odial_settings::window::{Effect, Message, Window};
use odial_settings::{applications, service};

/// The same as the name of the `.desktop` file, so that the desktop finds the icon.
const APPLICATION_ID: &str = kde::SETTINGS_WINDOW;

/// Settings window for the dial menus of odial
#[derive(Parser)]
#[command(version)]
struct Arguments {
    /// Configuration file [default: ~/.config/odial/config.toml]
    #[arg(long, value_name = "FILE")]
    config: Option<PathBuf>,
}

fn main() -> ExitCode {
    let path = match Arguments::parse().config {
        Some(path) => Ok(path),
        None => files::user_directory("XDG_CONFIG_HOME", ".config")
            .map(|folder| folder.join("config.toml")),
    };
    // So that a click on the dial does not open a second window, and the dial stays on the
    // screen. Without the lock it still works.
    let lock = File::create(files::settings_lock()).ok();
    // This may have to wait for a moment while odial or the display look at the lock.
    let _ = lock.as_ref().map(File::lock_shared);
    let result = path.and_then(|path| Ok(run(path)?));
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("odial-settings: {error:#}");
            ExitCode::FAILURE
        }
    }
}

fn run(path: PathBuf) -> iced::Result {
    let boot = move || {
        let language = ["LC_ALL", "LC_MESSAGES", "LANG"].into_iter();
        let mut language = language.filter_map(|name| std::env::var(name).ok());
        let language = language.find(|value| !value.is_empty()).unwrap_or_default();
        let programs = applications::find(&applications::folders(), &language);
        let window = Window::new(path.clone(), programs);
        match scheme::chosen() {
            Some(scheme) => (window.with_colours(Colours::of(scheme)), Task::none()),
            None => (window, system::theme().map(Message::Mode)),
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
    iced::application(boot, update, Window::view)
        .title("odial settings")
        .theme(Window::theme)
        .window(settings)
        .subscription(subscription)
        .run()
}

fn update(window: &mut Window, message: Message) -> Task<Message> {
    match window.update(message) {
        Some(Effect::Apply) => {
            Task::perform(async { service::apply(Path::new("systemctl")) }, Message::Applied)
        }
        Some(Effect::Close) => iced::exit(),
        None => Task::none(),
    }
}

fn subscription(window: &Window) -> Subscription<Message> {
    let closing = window::close_requests().map(|_| Message::CloseRequested);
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
