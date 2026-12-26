//! What is special about the window.

use iced::font::Family;
use iced::window::raw_window_handle::RawWindowHandle;
use iced::window::settings::PlatformSpecific;
use iced::{Event, Font, Settings, Subscription, Task, event, window};
use odial::scheme::Scheme;
use odial::windows::asus as service;
use odial::windows::scheme;
use windows::UI::ViewManagement::{UIColorType, UISettings};
use windows::Win32::Foundation::HWND;

use super::{asus, changes, icon, order};
use crate::colours::{Colours, Sizes};
use crate::window::Message;

/// What Windows has to know about the window. It always opens.
pub fn window_settings() -> anyhow::Result<PlatformSpecific> {
    // Nothing can be dropped here. Switching it on would use COM in a way that ends the program if
    // something else has used it before.
    Ok(PlatformSpecific { drag_and_drop: false, ..Default::default() })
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

/// How strong lines are if it is no contrast theme.
// STAND-IN: `show-dial-on-windows` gives it to the scheme.
const LINE: f32 = 0.12;

/// Windows always has some.
pub fn colours() -> Option<Colours> {
    Some(Colours::windows(scheme::chosen().unwrap_or_else(usual_scheme), LINE))
}

/// The standard colours, light or dark.
// STAND-IN: `show-dial-on-windows` replaces it by `scheme::chosen`, with the accent colour and
// contrast themes.
fn usual_scheme() -> Scheme {
    let text = UISettings::new().and_then(|ui| ui.GetColorValue(UIColorType::Foreground));
    if text.is_ok_and(|text| text.G > 0x7f) {
        Scheme {
            window: [0x20, 0x20, 0x20],
            view: [0x2b, 0x2b, 0x2b],
            button: [0x2d, 0x2d, 0x2d],
            button_text: [0xff, 0xff, 0xff],
            text: [0xff, 0xff, 0xff],
            quiet_text: [0xcc, 0xcc, 0xcc],
            selection: [0x60, 0xcd, 0xff],
            selected_text: [0x00, 0x00, 0x00],
            focus: [0x60, 0xcd, 0xff],
            negative: [0xff, 0x99, 0xa4],
        }
    } else {
        Scheme {
            window: [0xf3, 0xf3, 0xf3],
            view: [0xfb, 0xfb, 0xfb],
            button: [0xfb, 0xfb, 0xfb],
            button_text: [0x1a, 0x1a, 0x1a],
            text: [0x1a, 0x1a, 0x1a],
            quiet_text: [0x5c, 0x5c, 0x5c],
            selection: [0x00, 0x5f, 0xb8],
            selected_text: [0xff, 0xff, 0xff],
            focus: [0x00, 0x5f, 0xb8],
            negative: [0xc4, 0x2b, 0x1c],
        }
    }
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

/// Does what belongs to one of these events.
pub fn follow(message: &Message) -> Task<Message> {
    // The user can have stopped the service of ASUS in another window meanwhile.
    let ask = || {
        Task::perform(
            async { asus::warning(service::service(service::SERVICE)) },
            Message::InTheWay,
        )
    };
    let with_handle = |id, act: fn(HWND)| {
        let run = move |window: &dyn window::Window| {
            if let Some(window) = handle(window) {
                act(window);
            }
        };
        window::run(id, run).discard()
    };
    match message {
        Message::Opened(id) => Task::batch([
            with_handle(*id, |window| {
                icon::give_own(window);
                order::opened(window);
            }),
            ask(),
        ]),
        Message::Focused(id) => Task::batch([with_handle(*id, order::focused), ask()]),
        Message::Unfocused(id) => with_handle(*id, order::unfocused),
        _ => Task::none(),
    }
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
