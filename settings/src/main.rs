use std::fs::File;
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use clap::Parser;
use iced::futures::stream;
use iced::keyboard::key::Named;
use iced::keyboard::{Event as KeyEvent, Key};
use iced::widget::operation::{self, AbsoluteOffset};
use iced::window::settings::PlatformSpecific;
use iced::{Event, Size, Subscription, Task, event, system, window};
use odial::files;
use odial::platform::files::CONFIG_HELP;
use odial::platform::log;
use odial::preview::Draft;
use odial_settings::NAME;
use odial_settings::applications::in_time;
use odial_settings::link::Link;
use odial_settings::platform::window as native;
use odial_settings::platform::{applications, link, only, service};
use odial_settings::window::{Effect, Message, SEARCH_LIST, Window};
use tokio::sync::watch;

/// How long the window may wait for the list of programs before it opens.
const PATIENCE: Duration = Duration::from_millis(500);

/// Settings window for the dial menus of odial
#[derive(Parser)]
#[command(version)]
struct Arguments {
    #[arg(long, value_name = "FILE", help = CONFIG_HELP)]
    config: Option<PathBuf>,
    /// Bring the window that is already open to the front, and open none
    #[arg(long)]
    raise: bool,
}

fn main() -> ExitCode {
    let arguments = Arguments::parse();
    // On Linux, the journal takes what is printed.
    #[cfg(target_os = "windows")]
    let _log = log::start("odial-settings", false);
    if arguments.raise {
        return finish(link::raise());
    }
    finish(open(arguments.config))
}

fn finish(result: anyhow::Result<()>) -> ExitCode {
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            log::problem("odial-settings", format_args!("{error:#}"));
            ExitCode::FAILURE
        }
    }
}

/// Opens the window and returns when it is closed.
fn open(config: Option<PathBuf>) -> anyhow::Result<()> {
    let platform_specific = native::window_settings()?;
    // odial may use another file than the one that is named here.
    let is_usual = config.is_none();
    // A window for another file is always a new one.
    let only = if is_usual { only::claim()? } else { None };
    if is_usual && only.is_none() {
        return Ok(());
    }
    let path = config.map_or_else(files::config_file, Ok);
    // So that a click on the dial does not open a second window, and the dial stays on the
    // screen. Without the lock it still works.
    let lock = File::create(files::settings_lock()).ok();
    // This may have to wait for a moment while odial or the display look at the lock.
    let _ = lock.as_ref().map(File::lock_shared);
    Ok(run(path?, is_usual, platform_specific)?)
}

fn run(path: PathBuf, is_usual: bool, platform_specific: PlatformSpecific) -> iced::Result {
    let start = Instant::now();
    let programs = applications::search();
    let link = if is_usual { link::connect() } else { Link::none() };
    let programs = in_time(programs, start + PATIENCE);
    let (drafts, opened) = (link.drafts, link.opened);
    let first = drafts.clone();
    // `boot` only runs once, but could run again as far as the compiler knows.
    let once = Mutex::new(Some((programs, link.recalled)));
    let boot = move || {
        native::prepare();
        let once = once.lock().ok().and_then(|mut once| once.take());
        let (programs, recalled) = once.unzip();
        let mut tasks = Vec::new();
        let programs = match programs {
            Some(Err(later)) => {
                // Without an answer, nobody looks for them any more.
                let found = Task::future(async move { later.recv().ok() });
                tasks.push(found.and_then(|programs| Task::done(Message::Programs(programs))));
                Vec::new()
            }
            Some(Ok(programs)) => programs,
            None => Vec::new(),
        };
        let mut window =
            Window::new(path.clone(), programs).opened_on(opened.clone().unwrap_or_default());
        show(&first, window.draft());
        if let Some(mut recalled) = recalled {
            tasks.push(Task::run(
                stream::poll_fn(move |context| recalled.poll_recv(context)),
                Message::Recalled,
            ));
        }
        match native::colours() {
            Some(colours) => window = window.with_colours(colours),
            None => tasks.push(system::theme().map(Message::Mode)),
        }
        (window, Task::batch(tasks))
    };
    let settings = window::Settings {
        size: Size::new(860.0, 620.0),
        min_size: Some(Size::new(640.0, 400.0)),
        // To ask about changes that are not saved.
        exit_on_close_request: false,
        platform_specific,
        ..Default::default()
    };
    let update = move |window: &mut Window, message| {
        let task = Task::batch([native::follow(&message, is_usual), update(window, message)]);
        show(&drafts, window.draft());
        task
    };
    iced::application(boot, update, Window::view)
        .settings(native::settings())
        .title(NAME)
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
        Some(Effect::Apply) => Task::perform(async { service::apply() }, Message::Applied),
        Some(Effect::StartAtSignIn(on)) => {
            Task::perform(async move { service::start_at_sign_in(on) }, move |result| {
                Message::StartChanged(on, result)
            })
        }
        Some(Effect::OpenStartupApps) => {
            Task::perform(async { service::open_startup_apps() }, Message::StartupAppsOpened)
        }
        Some(Effect::Close) => iced::exit(),
        // There is no widget with this name, so none has the focus then.
        Some(Effect::Ask) => Task::batch([operation::focus("nothing"), native::show()]),
        Some(Effect::Scroll(position)) => {
            operation::scroll_to(SEARCH_LIST, AbsoluteOffset { x: None, y: Some(position) })
        }
        None => Task::none(),
    }
}

fn subscription(window: &Window) -> Subscription<Message> {
    let closing = window::close_requests().map(|_| Message::CloseRequested);
    let always = Subscription::batch([closing, native::events()]);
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
        return Subscription::batch([always, answers]);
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
        return Subscription::batch([always, answers]);
    }
    if !window.is_recording() {
        return always;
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
    Subscription::batch([always, keys])
}
