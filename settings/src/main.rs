use std::fs::File;
use std::path::PathBuf;
use std::process::{Command, ExitCode};

use clap::Parser;
use iced::keyboard::Event as KeyEvent;
use iced::{Event, Size, Subscription, Task, event, system, window};
use odial::files;
use odial_settings::window::{Effect, Message, Window};
use odial_settings::{applications, colours};

/// The same as the name of the `.desktop` file, so that the desktop finds the icon.
const APPLICATION_ID: &str = "odial-settings";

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
    // So that a click on the dial does not open a second window. Without the lock it still works.
    let lock = File::create(files::settings_lock()).ok();
    let _ = lock.as_ref().map(File::try_lock_shared);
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
        match colours::chosen() {
            Some(colours) => (window.with_colours(colours), Task::none()),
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
        Some(Effect::Apply) => Task::perform(async { apply() }, Message::Applied),
        Some(Effect::Close) => iced::exit(),
        None => Task::none(),
    }
}

/// Restarts odial so that it reads the file again, and tells whether it runs as a service at
/// all.
fn apply() -> Result<bool, String> {
    let systemctl = |arguments: &[&str]| {
        let output = Command::new("systemctl").arg("--user").args(arguments).output();
        output.map_err(|error| error.to_string())
    };
    let output = systemctl(&["try-restart", "odial", "odial-display"])?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).trim().to_owned());
    }
    Ok(systemctl(&["is-active", "--quiet", "odial"])?.status.success())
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
