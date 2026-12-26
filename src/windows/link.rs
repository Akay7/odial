//! How others reach odial, and odial the on-screen dial: over the pipes of `pipe`, with the
//! messages of `requests`.

use std::io;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

use tokio::net::windows::named_pipe::{NamedPipeClient, NamedPipeServer};
use tokio::sync::{broadcast, mpsc, watch};
use tokio::task::JoinSet;
use tokio::time::sleep;
use tracing::debug;

use super::desktop::Desktop;
use super::ending::Ending;
use super::pipe::{self, Connection, Listener, Names, Program};
use super::requests::{self, Answer, Client, MAX_LENGTH, Request};
use crate::config::Active;
use crate::daemon::{Control, UserError};
use crate::preview::{self, Current, Draft, Preview};
use crate::setup::Setup;

/// How often a settings window looks whether odial has started.
const RETRY_DELAY: Duration = Duration::from_millis(500);
/// More clicks on the dial than a settings window can miss.
const RECALLS: usize = 8;

/// What others ask of odial.
pub struct Link {
    /// Until `serve`.
    listener: Option<Listener>,
    ask: mpsc::UnboundedSender<Control>,
    asked: mpsc::UnboundedReceiver<Control>,
    serving: JoinSet<()>,
    /// Missing in tests, which only talk to the pipe.
    ending: Option<Ending>,
}

impl Link {
    /// A request also counts if it comes before `next`. Must be called within a Tokio runtime.
    pub fn open() -> anyhow::Result<Self> {
        let names = Names::own()?;
        let link = Self::listen(&names).map_err(|error| match error.kind() {
            io::ErrorKind::AddrInUse => UserError::NameTaken.into(),
            _ => anyhow::Error::from(error),
        })?;
        Ok(Self { ending: Some(Ending::watch()?), ..link })
    }

    /// Only listens to other programs of odial. The error is `AddrInUse` if odial already runs.
    pub fn listen(names: &Names) -> io::Result<Self> {
        let listener = Some(Listener::claim(names, Program::Odial)?);
        let (ask, asked) = mpsc::unbounded_channel();
        Ok(Self { listener, ask, asked, serving: JoinSet::new(), ending: None })
    }

    /// The latest preview of the settings window.
    pub fn previews(
        &mut self,
        desktop: &Desktop,
        setups: watch::Receiver<Arc<Setup>>,
    ) -> anyhow::Result<watch::Receiver<Option<Preview>>> {
        Ok(self.serve(setups, desktop.windows.clone()))
    }

    /// Answers from now on, also what was asked before. The result has the latest preview.
    pub fn serve(
        &mut self,
        setups: watch::Receiver<Arc<Setup>>,
        windows: watch::Receiver<Active>,
    ) -> watch::Receiver<Option<Preview>> {
        let (desk, previews) = preview::Desk::new(setups, windows);
        let recalls = broadcast::Sender::new(RECALLS);
        let odial = Arc::new(Odial { desk: Mutex::new(desk), ask: self.ask.clone(), recalls });
        if let Some(listener) = self.listener.take() {
            self.serving
                .spawn(listener.serve(move |number, pipe| talk(odial.clone(), number, pipe)));
        }
        previews
    }

    /// Waits for the next request. Safe to cancel.
    pub async fn next(&mut self) -> Control {
        let ending = async {
            match &mut self.ending {
                Some(ending) => ending.next().await,
                None => std::future::pending().await,
            }
        };
        tokio::select! {
            // `ask` is still here, so there always can be another one.
            Some(control) = self.asked.recv() => control,
            () = ending => Control::Stop,
        }
    }

    /// Call it last, when everything is given back: Windows may end odial after it.
    pub async fn close(mut self) {
        self.serving.shutdown().await;
    }
}

/// odial's end. Windows are told apart by the numbers of their connections.
struct Odial {
    desk: Mutex<preview::Desk<u64>>,
    ask: mpsc::UnboundedSender<Control>,
    recalls: broadcast::Sender<Current>,
}

/// Lasts as long as the connection.
async fn talk(odial: Arc<Odial>, number: u64, pipe: NamedPipeServer) {
    let mut other = Connection::new(pipe, MAX_LENGTH);
    let result = odial.answer_all(number, &mut other).await;
    odial.desk().leave(&number);
    if let Err(error) = result {
        other.give_up(&error);
    }
}

impl Odial {
    fn desk(&self) -> MutexGuard<'_, preview::Desk<u64>> {
        self.desk.lock().expect("nothing panics with it")
    }

    async fn answer_all(
        &self,
        number: u64,
        other: &mut Connection<NamedPipeServer>,
    ) -> io::Result<()> {
        // Only for a settings window.
        let mut recalls = None;
        loop {
            let line = tokio::select! {
                line = other.read() => match line? {
                    Some(line) => line,
                    None => return Ok(()),
                },
                Current { menu, window } = recalled(&mut recalls) => {
                    other.write(&Answer::Recalled { menu, window }).await?;
                    continue;
                }
            };
            let request = serde_json::from_slice(&line);
            let control = match request {
                Ok(Request::Reload) => Some(Control::Reload),
                Ok(Request::Stop) => Some(Control::Stop),
                _ => None,
            };
            if let Ok(Request::Open) = request {
                recalls = Some(self.recalls.subscribe());
            }
            let answer = match request {
                Ok(request) => self.answer(number, request),
                Err(error) => Answer::Refused { reason: error.to_string() },
            };
            // odial may end after it, so the answer comes first. The request counts even if
            // nobody waits for the answer.
            let answered = other.write(&answer).await;
            if let Some(control) = control {
                let _ = self.ask.send(control);
            }
            answered?;
        }
    }

    fn answer(&self, number: u64, request: Request) -> Answer {
        match request {
            Request::Open => {
                let Current { menu, window } = self.desk().current();
                Answer::Current { menu, window }
            }
            Request::Active => Answer::Active { active: self.desk().is_active() },
            Request::Show { text, menu } => {
                // `talk` always calls `leave`, so it does not matter whose the last one was.
                match self.desk().show(number, Draft { text, menu }) {
                    Ok(_) => Answer::Done,
                    Err(error) => Answer::Refused { reason: error.to_string() },
                }
            }
            Request::Recall => {
                let current = self.desk().current();
                // It fails if no settings window is open.
                let _ = self.recalls.send(current);
                Answer::Done
            }
            Request::Reload | Request::Stop => Answer::Done,
            Request::Start => Answer::Refused { reason: "odial is running already".into() },
        }
    }
}

/// The next thing that a settings window has to change to.
async fn recalled(recalls: &mut Option<broadcast::Receiver<Current>>) -> Current {
    loop {
        match recalls {
            Some(recalls) => {
                if let Ok(current) = recalls.recv().await {
                    return current;
                }
                // It has missed some, and only the last one matters.
            }
            None => std::future::pending().await,
        }
    }
}

/// The settings window's end: tells `opened` what to begin with, if odial runs, and then odial
/// the latest draft until the sender is gone. `recalled` gets what to change to after each click
/// on the dial.
pub async fn send(
    names: &Names,
    opened: impl FnOnce(Current),
    recalled: impl Fn(Current),
    mut drafts: watch::Receiver<Option<Draft>>,
) {
    let mut opened = Some(opened);
    while let Err(error) = send_to_this(names, &mut opened, &recalled, &mut drafts).await {
        debug!("nobody shows the preview: {error}");
        // So that nobody waits for it.
        drop(opened.take());
        // Nothing tells that odial has started.
        let pause = sleep(RETRY_DELAY);
        tokio::pin!(pause);
        loop {
            tokio::select! {
                () = &mut pause => break,
                changed = drafts.changed() => if changed.is_err() {
                    return;
                }
            }
        }
    }
}

/// Fails if odial does not run or ends.
async fn send_to_this(
    names: &Names,
    opened: &mut Option<impl FnOnce(Current)>,
    recalled: &impl Fn(Current),
    drafts: &mut watch::Receiver<Option<Draft>>,
) -> io::Result<()> {
    let mut odial = Client::connect(names, Program::Odial).await?;
    let current = match odial.ask(&Request::Open, recalled).await? {
        Answer::Current { menu, window } => Current { menu, window },
        answer => return Err(unexpected(&answer)),
    };
    if let Some(opened) = opened.take() {
        opened(current);
    }
    let mut sent = None;
    loop {
        let draft = drafts.borrow_and_update().clone();
        if draft != sent
            && let Some(Draft { text, menu }) = draft.clone()
        {
            // If it refuses, it goes on with what it had.
            odial.ask(&Request::Show { text, menu }, recalled).await?;
        }
        sent = draft;
        tokio::select! {
            changed = drafts.changed() => if changed.is_err() {
                return Ok(());
            },
            message = odial.read() => if let Answer::Recalled { menu, window } = message? {
                recalled(Current { menu, window });
            }
        }
    }
}

fn unexpected(answer: &Answer) -> io::Error {
    io::Error::other(format!("odial answers something else: {answer:?}"))
}

/// Whether the settings window is the active one, as far as odial knows.
pub async fn is_active(names: &Names) -> io::Result<bool> {
    match requests::ask(names, Program::Odial, &Request::Active).await? {
        Answer::Active { active } => Ok(active),
        answer => Err(unexpected(&answer)),
    }
}

/// Lets an open settings window change to the menu for the window that was used last.
pub async fn recall(names: &Names) -> io::Result<()> {
    requests::ask(names, Program::Odial, &Request::Recall).await.map(drop)
}

/// Who runs, and so reads the configuration again.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Reached {
    pub odial: bool,
    pub display: bool,
}

/// Lets odial and its display read the configuration again. It is no error if they do not run,
/// but it is one if they do and do not answer.
pub async fn reload(names: &Names) -> io::Result<Reached> {
    let reach = async |program| match requests::ask(names, program, &Request::Reload).await {
        Ok(_) => Ok(true),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(error),
    };
    let (odial, display) = tokio::join!(reach(Program::Odial), reach(Program::Display));
    Ok(Reached { odial: odial?, display: display? })
}

/// The way to the on-screen dial. Must be used within a Tokio runtime.
#[derive(Default)]
pub struct ToDisplay {
    /// Those of the own programs if there are none.
    names: Option<Names>,
    display: Option<NamedPipeClient>,
}

impl ToDisplay {
    pub fn new(names: Names) -> Self {
        Self { names: Some(names), display: None }
    }

    /// Call it before each message. Fails if no display of the user is listening.
    pub fn reach(&mut self) -> io::Result<()> {
        self.display.take_if(|display| has_ended(display));
        if self.display.is_some() {
            return Ok(());
        }
        let names = match &mut self.names {
            Some(names) => names,
            none => none.insert(Names::own()?),
        };
        self.display = match pipe::try_connect(names, Program::Display) {
            Ok(display) => Some(display),
            // It runs, so `send` says that it is behind.
            Err(error) if error.kind() == io::ErrorKind::WouldBlock => None,
            Err(error) => {
                let text = format!("{}: {error}", names.path(Program::Display));
                return Err(io::Error::new(error.kind(), text));
            }
        };
        Ok(())
    }

    /// The error is `WouldBlock` if the display is behind.
    pub fn send(&mut self, message: &[u8]) -> io::Result<()> {
        let display = self.display.as_ref().ok_or(io::ErrorKind::WouldBlock)?;
        // It takes all or nothing, and nothing while the one before is on its way. A new
        // connection also needs a moment.
        display.try_write(&[message, b"\n"].concat()).map(drop).map_err(|error| {
            // One of the messages before did not arrive. This one can still do.
            if error.kind() != io::ErrorKind::WouldBlock {
                debug!("lost the display: {error}");
                self.display = None;
            }
            io::ErrorKind::WouldBlock.into()
        })
    }
}

fn has_ended(display: &NamedPipeClient) -> bool {
    // It never sends anything here.
    match display.try_read(&mut [0; 64]) {
        Ok(length) => length == 0,
        Err(error) => error.kind() != io::ErrorKind::WouldBlock,
    }
}
