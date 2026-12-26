//! Who is at the screen. Every account may run odial, but there is only one touchpad, and its
//! touches belong to the user whose session is active.

use std::io;
use std::time::Duration;

use futures_util::StreamExt;
use zbus::connection::Builder;
use zbus::proxy::CacheProperties;
use zbus::{Connection, MatchRule, MessageStream, OwnedObjectPath, fdo, message, proxy};

use crate::daemon::{Presence, Standing};

/// Not from the environment: there, a user could put a bus of their own that says what they like.
const SYSTEM_BUS: &str = "unix:path=/run/dbus/system_bus_socket";
const LOGIN_MANAGER: &str = "org.freedesktop.login1";
/// The seat with the built-in screen and touchpad.
const SEAT: &str = "/org/freedesktop/login1/seat/seat0";
/// odial does nothing while it waits for an answer.
const CALL_TIMEOUT: Duration = Duration::from_secs(2);

#[proxy(
    interface = "org.freedesktop.login1.Seat",
    default_service = "org.freedesktop.login1",
    default_path = "/org/freedesktop/login1/seat/seat0"
)]
trait Seat {
    #[zbus(property)]
    fn active_session(&self) -> zbus::Result<(String, OwnedObjectPath)>;
}

#[proxy(interface = "org.freedesktop.login1.Session", default_service = "org.freedesktop.login1")]
trait Session {
    #[zbus(property)]
    fn user(&self) -> zbus::Result<(u32, OwnedObjectPath)>;
}

pub fn system_bus() -> Builder<'static> {
    Builder::address(SYSTEM_BUS)
}

pub async fn connect(builder: Builder<'_>) -> zbus::Result<Connection> {
    builder.method_timeout(CALL_TIMEOUT).build().await
}

/// Follows whether a session of `user` is the active one.
pub struct ActiveUser {
    user: u32,
    /// Without a cache, so that it always asks. A cache would also hide a lost connection.
    seat: SeatProxy<'static>,
    changes: MessageStream,
}

impl ActiveUser {
    pub async fn new(connection: &Connection, user: u32) -> zbus::Result<Self> {
        let seat =
            SeatProxy::builder(connection).cache_properties(CacheProperties::No).build().await?;
        let rule = MatchRule::builder()
            .msg_type(message::Type::Signal)
            .sender(LOGIN_MANAGER)
            .path(SEAT)
            .interface("org.freedesktop.DBus.Properties")
            .member("PropertiesChanged")
            .build()?;
        let changes = MessageStream::for_match_rule(rule, connection, None).await?;
        Ok(Self { user, seat, changes })
    }

    async fn ask(&self) -> zbus::Result<bool> {
        let (id, path) = self.seat.active_session().await?;
        if id.is_empty() {
            return Ok(false);
        }
        let session = SessionProxy::builder(self.seat.inner().connection())
            .path(path)
            .cache_properties(CacheProperties::No)
            .build()
            .await?;
        match session.user().await {
            Ok((active, _)) => Ok(active == self.user),
            // The session has just ended, and the next one will be announced.
            Err(zbus::Error::FDO(error)) if matches!(*error, fdo::Error::UnknownObject(_)) => {
                Ok(false)
            }
            Err(error) => Err(error),
        }
    }
}

impl Presence for ActiveUser {
    async fn changed(&mut self) -> io::Result<()> {
        match self.changes.next().await {
            // What it says does not matter, because `check` asks again.
            Some(Ok(_)) => Ok(()),
            Some(Err(error)) => Err(unknown(error)),
            None => Err(unknown("the connection to the login manager is lost")),
        }
    }

    async fn check(&mut self) -> io::Result<Standing> {
        let is_here = self.ask().await.map_err(unknown)?;
        let someone_else = || Standing::Away("someone else is at the screen".into());
        Ok(if is_here { Standing::Here } else { someone_else() })
    }
}

fn unknown(reason: impl std::fmt::Display) -> io::Error {
    io::Error::other(format!("cannot tell who is at the screen: {reason}"))
}
