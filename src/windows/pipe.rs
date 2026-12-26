//! Named pipes, which connect the programs of odial. All programs of the computer can see a pipe,
//! so every one belongs to one user in one session, and both ends make sure of that.

use std::ffi::c_void;
use std::future::Future;
use std::os::windows::io::AsRawHandle;
use std::time::Duration;
use std::{env, fmt, io, mem, ptr};

use serde::Serialize;
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};
use tokio::net::windows::named_pipe::{
    ClientOptions, NamedPipeClient, NamedPipeServer, ServerOptions,
};
use tokio::task::JoinSet;
use tokio::time::{sleep, timeout};
use tracing::{debug, warn};
use windows::Win32::Foundation::{
    CloseHandle, ERROR_ACCESS_DENIED, ERROR_FILE_NOT_FOUND, ERROR_PIPE_BUSY, HANDLE, HLOCAL,
    LocalFree,
};
use windows::Win32::Security::Authorization::{
    ConvertSidToStringSidW, ConvertStringSecurityDescriptorToSecurityDescriptorW, GetSecurityInfo,
    SDDL_REVISION_1, SE_KERNEL_OBJECT,
};
use windows::Win32::Security::{
    GetTokenInformation, OWNER_SECURITY_INFORMATION, PSECURITY_DESCRIPTOR, PSID,
    SECURITY_ATTRIBUTES, TOKEN_QUERY, TOKEN_USER, TokenUser,
};
use windows::Win32::System::Pipes::GetNamedPipeServerProcessId;
use windows::Win32::System::RemoteDesktop::ProcessIdToSessionId;
use windows::Win32::System::Threading::{GetCurrentProcess, GetCurrentProcessId, OpenProcessToken};
use windows::core::{HSTRING, PWSTR};

/// Replaces the first part of the names, so that tests do not meet an odial that is in use.
const PREFIX_VARIABLE: &str = "ODIAL_PIPES";
/// How long anything may take that another program of odial has to do.
pub const PATIENCE: Duration = Duration::from_secs(2);
const RETRY_DELAY: Duration = Duration::from_millis(20);
/// After something that should never fail.
const PAUSE: Duration = Duration::from_secs(1);
const READ_SIZE: usize = 8 * 1024;

/// The programs that others can reach. Each has one pipe.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Program {
    Odial,
    Display,
    /// `odial --session`.
    Session,
}

impl fmt::Display for Program {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Odial => "odial",
            Self::Display => "odial-display",
            Self::Session => "odial --session",
        })
    }
}

/// Whether the names are not those of an installed odial.
pub fn has_own_prefix() -> bool {
    env::var_os(PREFIX_VARIABLE).is_some()
}

/// What the names of the pipes consist of.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Names {
    pub prefix: String,
    pub session: u32,
    /// The security identifier (SID) of the user, as text.
    pub user: String,
}

impl Names {
    /// For the programs of this user in this session.
    pub fn own() -> io::Result<Self> {
        let prefix = env::var(PREFIX_VARIABLE).unwrap_or_else(|_| "odial".into());
        let mut session = 0;
        // SAFETY: `session` lives long enough.
        unsafe { ProcessIdToSessionId(GetCurrentProcessId(), &mut session) }?;
        Ok(Self { prefix, session, user: own_user()? })
    }

    pub fn path(&self, program: Program) -> String {
        let Self { prefix, session, user } = self;
        let part = match program {
            Program::Odial => "",
            Program::Display => "-display",
            Program::Session => "-session",
        };
        format!(r"\\.\pipe\{prefix}{part}-{session}-{user}")
    }
}

/// The end of a program that others can reach. The name is free again after it is dropped, even
/// if there still are connections. Needs a Tokio runtime.
pub struct Listener {
    path: String,
    user: String,
    /// The one that gets the next connection. There always is one, which keeps the name.
    waiting: NamedPipeServer,
}

impl Listener {
    /// The error is `AddrInUse` if the program already runs.
    pub fn claim(names: &Names, program: Program) -> io::Result<Self> {
        let (path, user) = (names.path(program), names.user.clone());
        let waiting = create(&path, &user, true).map_err(|error| {
            if is(&error, ERROR_ACCESS_DENIED) {
                let text = "it is already running, or another account has taken its name";
                io::Error::new(io::ErrorKind::AddrInUse, text)
            } else {
                error
            }
        })?;
        Ok(Self { path, user, waiting })
    }

    /// Waits for a connection. Safe to cancel.
    pub async fn next(&mut self) -> io::Result<NamedPipeServer> {
        let connected = self.waiting.connect().await;
        // First the next one, so that others always find one.
        let next = create(&self.path, &self.user, false)?;
        let connection = mem::replace(&mut self.waiting, next);
        connected.map(|()| connection)
    }

    /// Calls `talk` with a number for each connection and runs the result, all at the same time.
    /// Only ends by being dropped, and all of them with it.
    pub async fn serve<Talk>(mut self, talk: impl Fn(u64, NamedPipeServer) -> Talk)
    where
        Talk: Future<Output = ()> + Send + 'static,
    {
        let mut talks = JoinSet::new();
        let mut number = 0;
        loop {
            tokio::select! {
                connection = self.next() => match connection {
                    Ok(connection) => {
                        number += 1;
                        talks.spawn(talk(number, connection));
                    }
                    Err(error) => {
                        warn!("another program cannot connect: {error}");
                        sleep(PAUSE).await;
                    }
                },
                Some(_) = talks.join_next() => {}
            }
        }
    }
}

fn create(path: &str, user: &str, is_first: bool) -> io::Result<NamedPipeServer> {
    // The owner has to be named: with administrator rights it would be their group, and then the
    // other end would not trust this one.
    // The last part keeps out programs of this user that Windows trusts less than others, such as
    // parts of a browser. Without it, they could connect and only read.
    let rights = HSTRING::from(format!("O:{user}D:P(A;;GA;;;{user})S:(ML;;NWNRNX;;;ME)"));
    let mut descriptor = PSECURITY_DESCRIPTOR::default();
    // SAFETY: the text and `descriptor` live long enough.
    unsafe {
        ConvertStringSecurityDescriptorToSecurityDescriptorW(
            &rights,
            SDDL_REVISION_1,
            &mut descriptor,
            None,
        )?;
    }
    let _descriptor = Local(descriptor.0);
    let mut attributes = SECURITY_ATTRIBUTES {
        nLength: size_of::<SECURITY_ATTRIBUTES>() as u32,
        lpSecurityDescriptor: descriptor.0,
        // Otherwise an application that the dial starts would keep the name.
        bInheritHandle: false.into(),
    };
    let mut options = ServerOptions::new();
    options.first_pipe_instance(is_first).reject_remote_clients(true);
    // SAFETY: the attributes are complete, and live until it returns.
    unsafe { options.create_with_security_attributes_raw(path, (&raw mut attributes).cast()) }
}

/// Connects to a program of the own user. The error is `NotFound` if it does not run, and
/// `WouldBlock` if it is busy just now. Needs a Tokio runtime.
pub fn try_connect(names: &Names, program: Program) -> io::Result<NamedPipeClient> {
    let nobody = || io::Error::new(io::ErrorKind::NotFound, format!("{program} is not running"));
    let pipe = ClientOptions::new().open(names.path(program)).map_err(|error| {
        if is(&error, ERROR_PIPE_BUSY) {
            io::ErrorKind::WouldBlock.into()
        } else if is(&error, ERROR_FILE_NOT_FOUND) || is(&error, ERROR_ACCESS_DENIED) {
            nobody()
        } else {
            error
        }
    })?;
    // Before anything is sent. Another account could have made a pipe with this name.
    if owner(&pipe)? == names.user { Ok(pipe) } else { Err(nobody()) }
}

/// The same, but waits a little if the program is busy.
pub async fn connect(names: &Names, program: Program) -> io::Result<NamedPipeClient> {
    let connecting = async {
        loop {
            match try_connect(names, program) {
                Err(error) if error.kind() == io::ErrorKind::WouldBlock => {
                    sleep(RETRY_DELAY).await;
                }
                result => return result,
            }
        }
    };
    timeout(PATIENCE, connecting).await.unwrap_or_else(|_| Err(no_answer(program)))
}

pub fn no_answer(program: Program) -> io::Error {
    io::Error::new(io::ErrorKind::TimedOut, format!("{program} does not answer"))
}

/// A connection for messages. Each is a JSON value on a line of its own.
pub struct Connection<Pipe> {
    pipe: Pipe,
    lines: Lines,
}

impl<Pipe: AsyncRead + AsyncWrite + Unpin> Connection<Pipe> {
    /// `limit` is the greatest length of a message that is read.
    pub fn new(pipe: Pipe, limit: usize) -> Self {
        Self { pipe, lines: Lines::new(limit) }
    }

    /// The next message, or nothing at the end. Safe to cancel.
    pub async fn read(&mut self) -> io::Result<Option<Vec<u8>>> {
        self.lines.next(&mut self.pipe).await
    }

    /// Fails if the other end does not take the message for a while. Only a part of it may have
    /// been sent then, so the connection is of no more use.
    pub async fn write(&mut self, message: &impl Serialize) -> io::Result<()> {
        // It writes line breaks in texts as `\n`.
        let mut line = serde_json::to_vec(message)?;
        line.push(b'\n');
        timeout(PATIENCE, self.pipe.write_all(&line)).await?
    }
}

impl Connection<NamedPipeClient> {
    /// The process at the other end. It may have ended if the connection has.
    pub fn process(&self) -> io::Result<u32> {
        let mut process = 0;
        // SAFETY: the handle is open, and `process` lives long enough.
        unsafe { GetNamedPipeServerProcessId(HANDLE(self.pipe.as_raw_handle()), &mut process) }?;
        Ok(process)
    }
}

impl Connection<NamedPipeServer> {
    /// Ends it after an error. Dropping it is not enough: a message that the other end does not
    /// take would keep the connection open.
    pub fn give_up(self, error: &io::Error) {
        if error.kind() == io::ErrorKind::InvalidData {
            warn!("closed the connection to another program: {error}");
        } else {
            debug!("lost the connection to another program: {error}");
        }
        // It fails if the other end was faster.
        let _ = self.pipe.disconnect();
    }
}

/// Finds the messages in what arrives.
pub struct Lines {
    limit: usize,
    received: Vec<u8>,
    /// So much of it has no end of a line.
    searched: usize,
}

impl Lines {
    /// `limit` is the greatest length of a line, without its end.
    pub fn new(limit: usize) -> Self {
        Self { limit, received: Vec::new(), searched: 0 }
    }

    /// The next line without its end, or nothing if no more follow. Safe to cancel.
    pub async fn next(
        &mut self,
        reader: &mut (impl AsyncRead + Unpin),
    ) -> io::Result<Option<Vec<u8>>> {
        loop {
            let new = &self.received[self.searched..];
            let end = new.iter().position(|byte| *byte == b'\n');
            let length = self.searched + end.unwrap_or(new.len());
            if length > self.limit {
                return Err(io::Error::new(io::ErrorKind::InvalidData, "a message is too long"));
            }
            if end.is_some() {
                let rest = self.received.split_off(length + 1);
                let mut line = mem::replace(&mut self.received, rest);
                line.truncate(length);
                self.searched = 0;
                return Ok(Some(line));
            }
            self.searched = length;
            self.received.reserve(READ_SIZE);
            if reader.read_buf(&mut self.received).await? == 0 {
                return Ok(None);
            }
        }
    }
}

fn is(error: &io::Error, code: windows::Win32::Foundation::WIN32_ERROR) -> bool {
    error.raw_os_error() == Some(code.0 as i32)
}

/// Memory that Windows wants back.
struct Local(*mut c_void);

impl Drop for Local {
    fn drop(&mut self) {
        // SAFETY: it comes from a function that says so, and nothing uses it any more.
        unsafe { LocalFree(Some(HLOCAL(self.0))) };
    }
}

fn own_user() -> io::Result<String> {
    let mut token = HANDLE::default();
    // SAFETY: `token` lives long enough.
    unsafe { OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) }?;
    // The user, and behind it the identifier that it points to. It has at most 68 bytes.
    let mut user = [0_u64; 16];
    let (start, length) = ((&raw mut user).cast(), size_of_val(&user) as u32);
    // SAFETY: Windows gets the true length, and the token is closed only once.
    let result = unsafe {
        let result = GetTokenInformation(token, TokenUser, Some(start), length, &mut 0);
        let _ = CloseHandle(token);
        result
    };
    result?;
    // SAFETY: Windows has put it there, and `u64` has its alignment.
    to_text(unsafe { ptr::read(user.as_ptr().cast::<TOKEN_USER>()) }.User.Sid)
}

fn owner(pipe: &NamedPipeClient) -> io::Result<String> {
    let mut owner = PSID::default();
    let mut descriptor = PSECURITY_DESCRIPTOR::default();
    // SAFETY: the handle is open, and the pointers live long enough.
    let result = unsafe {
        GetSecurityInfo(
            HANDLE(pipe.as_raw_handle()),
            SE_KERNEL_OBJECT,
            OWNER_SECURITY_INFORMATION,
            Some(&mut owner),
            None,
            None,
            None,
            Some(&mut descriptor),
        )
    };
    result.ok()?;
    // `owner` points into it.
    let _descriptor = Local(descriptor.0);
    to_text(owner)
}

/// `user` has to be valid.
pub(super) fn to_text(user: PSID) -> io::Result<String> {
    let mut text = PWSTR::null();
    // SAFETY: the callers have just got `user` from Windows, and `text` lives long enough.
    unsafe {
        ConvertSidToStringSidW(user, &mut text)?;
        let _text = Local(text.0.cast());
        text.to_string().map_err(io::Error::other)
    }
}
