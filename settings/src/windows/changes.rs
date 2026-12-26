//! Changes of the colours in the settings of Windows while the window is open.

use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::thread;
use std::time::Duration;

use iced::futures::{Stream, stream};
use odial::windows::log;
use tokio::sync::mpsc as later;
use windows::Foundation::TypedEventHandler;
use windows::UI::ViewManagement::UISettings;

use super::window;
use crate::window::Message;

/// When to look again after an event, because the new colours may not be there yet.
const AGAIN: Duration = Duration::from_millis(200);

/// The new colours after every change of the mode, the accent colour or the contrast theme.
pub fn colours() -> impl Stream<Item = Message> {
    let (news, mut changes) = later::unbounded_channel();
    // Waits for events, and ends with the program.
    thread::spawn(move || {
        let (event, events) = mpsc::channel();
        // Windows calls it on another thread, as long as this object lives.
        let settings = UISettings::new().and_then(|settings| {
            settings.ColorValuesChanged(&TypedEventHandler::new(move |_, _| {
                let _ = event.send(());
                Ok(())
            }))?;
            Ok(settings)
        });
        match settings {
            Ok(_settings) => follow(&events, AGAIN, window::colours, |colours| {
                colours.is_none_or(|colours| news.send(Message::Colours(colours)).is_ok())
            }),
            Err(error) => {
                let text = format!("cannot follow the colours of Windows: {error}");
                log::problem("odial-settings", text);
            }
        }
    });
    stream::poll_fn(move |context| changes.poll_recv(context))
}

/// Reads after every event, and once more after `again`, and tells what is different from before.
/// Returns when there can be no more events, or if `tell` does.
pub fn follow<T: Clone + PartialEq>(
    events: &Receiver<()>,
    again: Duration,
    read: impl Fn() -> T,
    mut tell: impl FnMut(T) -> bool,
) {
    let mut current = read();
    let mut limit = None;
    loop {
        let event = match limit.take() {
            Some(limit) => events.recv_timeout(limit),
            None => events.recv().map_err(|_| RecvTimeoutError::Disconnected),
        };
        match event {
            Ok(()) => limit = Some(again),
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => return,
        }
        let new = read();
        if new != current {
            current = new.clone();
            if !tell(new) {
                return;
            }
        }
    }
}
