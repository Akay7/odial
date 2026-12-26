//! What the programs of odial ask each other. The pictures for the display are in `display`.

use std::io;

use serde::{Deserialize, Serialize};
use tokio::net::windows::named_pipe::NamedPipeClient;
use tokio::time::timeout;

use super::pipe::{self, Connection, Names, PATIENCE, Program, no_answer};
use crate::config::{Menu, Window};
use crate::preview::Current;

/// The greatest length of a request or an answer. The settings window sends whole configurations.
pub const MAX_LENGTH: usize = 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "kebab-case")]
pub enum Request {
    /// "I am a settings window." The answer is `Current`, and later `Recalled` can come at any time.
    Open,
    /// Shows a draft on the dial, see `preview::Draft`.
    Show {
        text: Option<String>,
        #[serde(with = "number")]
        menu: Menu,
    },
    /// Whether the settings window is the active one.
    Active,
    /// Lets all settings windows change to the menu for the window that was used last.
    Recall,
    /// Read the configuration again.
    Reload,
    Stop,
    /// Lets `odial --session` start what has ended for good.
    Start,
}

/// One for each request, in the same order.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "kebab-case")]
pub enum Answer {
    /// The window that was used last, and its menu.
    Current {
        #[serde(with = "number")]
        menu: Menu,
        window: Window,
    },
    Active {
        active: bool,
    },
    /// Not an answer: the settings window has to change to what the user came from.
    Recalled {
        #[serde(with = "number")]
        menu: Menu,
        window: Window,
    },
    /// The request has arrived. It may not be finished yet.
    Done,
    Refused {
        reason: String,
    },
}

/// A menu is its number in the configuration, or `null` for all other applications.
mod number {
    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    use crate::config::Menu;

    pub fn serialize<S: Serializer>(menu: &Menu, serializer: S) -> Result<S::Ok, S::Error> {
        let number = match menu {
            Menu::Others => None,
            Menu::App(index) => Some(*index),
        };
        number.serialize(serializer)
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Menu, D::Error> {
        Ok(Option::deserialize(deserializer)?.map_or(Menu::Others, Menu::App))
    }
}

/// A program of odial that runs.
pub struct Client {
    connection: Connection<NamedPipeClient>,
    program: Program,
}

impl Client {
    /// The error is `NotFound` if the program does not run.
    pub async fn connect(names: &Names, program: Program) -> io::Result<Self> {
        let pipe = pipe::connect(names, program).await?;
        Ok(Self { connection: Connection::new(pipe, MAX_LENGTH), program })
    }

    /// Waits for the answer, but not for long. If a settings window has to change to something
    /// else meanwhile, `recalled` gets that.
    pub async fn ask(
        &mut self,
        request: &Request,
        recalled: impl Fn(Current),
    ) -> io::Result<Answer> {
        let asking = async {
            self.connection.write(request).await?;
            loop {
                match self.read().await? {
                    Answer::Recalled { menu, window } => recalled(Current { menu, window }),
                    answer => return Ok(answer),
                }
            }
        };
        timeout(PATIENCE, asking).await.unwrap_or_else(|_| Err(no_answer(self.program)))
    }

    /// Its number. It may have ended if the connection has.
    pub fn process(&self) -> io::Result<u32> {
        self.connection.process()
    }

    /// What comes next. Safe to cancel.
    pub async fn read(&mut self) -> io::Result<Answer> {
        let ended = || io::Error::new(io::ErrorKind::UnexpectedEof, "the other program has ended");
        let line = self.connection.read().await?.ok_or_else(ended)?;
        Ok(serde_json::from_slice(&line)?)
    }
}

/// Asks a program one thing. It is an error if it refuses.
pub async fn ask(names: &Names, program: Program, request: &Request) -> io::Result<Answer> {
    let mut client = Client::connect(names, program).await?;
    match client.ask(request, |_| {}).await? {
        Answer::Refused { reason } => Err(io::Error::other(reason)),
        answer => Ok(answer),
    }
}
