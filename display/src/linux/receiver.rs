//! The socket that odial sends to.

use std::os::fd::{AsFd, BorrowedFd};
use std::os::unix::net::UnixDatagram;
use std::path::Path;
use std::{fs, io};

use odial::display::MAX_MESSAGE;

use crate::message::{Message, parse};

pub struct Receiver(UnixDatagram);

impl Receiver {
    /// Fails if another display is listening there.
    pub fn bind(path: &Path) -> io::Result<Self> {
        // Nobody listens on a socket whose program is gone.
        let refused = UnixDatagram::unbound()?.connect(path);
        if refused.is_err_and(|error| error.kind() == io::ErrorKind::ConnectionRefused)
            && is_socket(path)
        {
            fs::remove_file(path)?;
        }
        let socket = UnixDatagram::bind(path)?;
        socket.set_nonblocking(true)?;
        Ok(Self(socket))
    }

    /// The last of the waiting messages that can be understood.
    pub fn latest(&self) -> io::Result<Option<Message>> {
        let mut latest = None;
        let mut buffer = [0; MAX_MESSAGE];
        loop {
            match self.0.recv(&mut buffer) {
                Ok(length) => latest = parse(&buffer[..length]).or(latest),
                Err(error) if error.kind() == io::ErrorKind::WouldBlock => return Ok(latest),
                Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
                Err(error) => return Err(error),
            }
        }
    }
}

fn is_socket(path: &Path) -> bool {
    use std::os::unix::fs::FileTypeExt;

    fs::symlink_metadata(path).is_ok_and(|file| file.file_type().is_socket())
}

impl AsFd for Receiver {
    fn as_fd(&self) -> BorrowedFd<'_> {
        self.0.as_fd()
    }
}
