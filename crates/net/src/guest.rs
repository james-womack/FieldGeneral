//! A computer that joins a host.

use std::{
    fmt, io,
    net::{TcpStream, ToSocketAddrs},
    sync::mpsc::{Receiver, TryRecvError, channel},
    thread,
    time::Duration,
};

use crate::{
    Hello, PORT, PROTOCOL, ToGuest, ToHost,
    link::{Link, receive},
    read, write,
};

/// Far more than the largest screen needs.
const LONGEST: usize = 4 * 1024 * 1024;
const PATIENCE: Duration = Duration::from_secs(5);

#[derive(Debug)]
pub enum JoinError {
    /// Not an address like `192.168.1.20` or `192.168.1.20:47620`.
    Address,
    /// Nobody answers there.
    NoAnswer(io::Error),
}

impl fmt::Display for JoinError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Address => f.write_str("that is not an address"),
            Self::NoAnswer(error) => write!(f, "nobody answers there: {error}"),
        }
    }
}

impl std::error::Error for JoinError {}

#[derive(Debug)]
pub struct Guest {
    link: Link,
    found: Receiver<ToGuest>,
}

impl Guest {
    /// Connects and greets. Waits up to five seconds, so call it away from the screen's thread.
    pub fn join(address: &str, hello: &Hello) -> Result<Self, JoinError> {
        let address = address.trim();
        let found = match address.contains(':') {
            true => address.to_socket_addrs(),
            false => (address, PORT).to_socket_addrs(),
        };
        let found = found.ok().and_then(|mut found| found.next());
        let found = found.ok_or(JoinError::Address)?;
        let stream = TcpStream::connect_timeout(&found, PATIENCE).map_err(JoinError::NoAnswer)?;
        let link = Link::new(&stream).map_err(JoinError::NoAnswer)?;
        let mut greeting = PROTOCOL.to_le_bytes().to_vec();
        greeting.extend(write(hello));
        link.send(greeting);
        let (messages, found) = channel();
        thread::spawn(move || {
            // Ends with the connection, which `poll` reports once all messages are read.
            while let Some(message) = receive(&stream, LONGEST).ok().and_then(|it| read(&it)) {
                if messages.send(message).is_err() {
                    break;
                }
            }
        });
        Ok(Self { link, found })
    }

    /// The next message without waiting, or an error once the connection is lost.
    pub fn poll(&self) -> Result<Option<ToGuest>, Lost> {
        match self.found.try_recv() {
            Ok(message) => Ok(Some(message)),
            Err(TryRecvError::Empty) => Ok(None),
            Err(TryRecvError::Disconnected) => Err(Lost),
        }
    }

    pub fn send(&self, message: &ToHost) {
        self.link.send(write(message));
    }
}

/// The connection is gone. Join again with the same key to go on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Lost;
