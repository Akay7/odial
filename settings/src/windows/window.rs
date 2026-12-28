//! What is special about the window.

use iced::font::Family;
use iced::window::raw_window_handle::RawWindowHandle;
use iced::window::settings::PlatformSpecific;
use iced::{Event, Font, Settings, Subscription, Task, event, window};
use odial::windows::asus as service;
use odial::windows::{log, scheme, settings};
use windows::Win32::Foundation::HWND;

use super::{asus, changes, closing, front, icon, only, order, service as own};
use crate::colours::{Colours, Sizes};
use crate::window::Message;

/// What Windows has to know about the window. It always opens.
pub fn window_settings() -> anyhow::Result<PlatformSpecific> {
    // Nothing can be dropped here. Switching it on would use COM in a way that ends the program if
    // something else has used it before.
    Ok(PlatformSpecific { drag_and_drop: false, ..Default::default() })
}

/// Has to be called on the thread of the window, before it opens.
pub fn prepare() {
    if !closing::only_by_visible() {
        let text = "the window can hang if another program asks it to close";
        log::problem("odial-settings", text);
    }
    if let Err(error) = front::follow() {
        let text = format_args!("a new window can come back to the front by itself: {error}");
        log::problem("odial-settings", text);
    }
}

/// The font and the size of the text.
pub fn settings() -> Settings {
    Settings {
        // Windows 11 has it. Otherwise "Segoe UI" is found.
        default_font: Font { family: Family::Name("Segoe UI Variable"), ..Font::DEFAULT },
        default_text_size: Sizes::WINDOWS.text.into(),
        ..Default::default()
    }
}

/// Windows always has some.
pub fn colours() -> Option<Colours> {
    scheme::chosen().map(Colours::windows)
}

/// What the window has to know besides clicks and keys.
pub fn events() -> Subscription<Message> {
    let focus = event::listen_with(|event, _, id| match event {
        Event::Window(window::Event::Opened { .. }) => Some(Message::Opened(id)),
        Event::Window(window::Event::Focused) => Some(Message::Focused(id)),
        Event::Window(window::Event::Unfocused) => Some(Message::Unfocused(id)),
        _ => None,
    });
    Subscription::batch([focus, Subscription::run(changes::colours)])
}

/// Does what belongs to one of these events. `is_usual` says whether the window is for the usual
/// configuration file.
pub fn follow(message: &Message, is_usual: bool) -> Task<Message> {
    // The user can have stopped the service of ASUS in another window meanwhile, or used the
    // command for the start at sign-in.
    let ask = || {
        Task::batch([
            Task::perform(
                async { asus::warning(service::service(service::SERVICE)) },
                Message::InTheWay,
            ),
            Task::perform(async { own::starts_at_sign_in() }, Message::StartsAtSignIn),
        ])
    };
    match message {
        Message::Opened(id) => Task::batch([
            with_handle(*id, move |window| {
                if is_usual {
                    settings::mark(window);
                }
                icon::give_own(window);
                order::opened(window);
                only::show_new(window);
            }),
            ask(),
        ]),
        Message::Focused(id) => Task::batch([with_handle(*id, order::focused), ask()]),
        Message::Unfocused(id) => with_handle(*id, order::unfocused),
        _ => Task::none(),
    }
}

fn with_handle(id: window::Id, act: impl FnOnce(HWND) + Send + 'static) -> Task<Message> {
    let run = |window: &dyn window::Window| {
        if let Some(window) = handle(window) {
            act(window);
        }
    };
    window::run(id, run).discard()
}

/// Shows a window that asks something: its button in the taskbar can close it while it is
/// minimised.
pub fn show() -> Task<Message> {
    window::latest().and_then(|id| window::minimize(id, false))
}

fn handle(window: &dyn window::Window) -> Option<HWND> {
    match window.window_handle().ok()?.as_raw() {
        RawWindowHandle::Win32(window) => Some(HWND(window.hwnd.get() as *mut _)),
        _ => None,
    }
}
