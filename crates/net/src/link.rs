//! One TCP connection with a thread for each direction.
//!
//! Every message is its length and its bytes. An empty one is sent every second, whatever happens
//! in the match, so a lost connection is noticed and the beat reveals nothing (13.17).

use std::{
    io::{self, Read, Write},
    net::{Shutdown, TcpStream},
    sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel},
    thread,
    time::{Duration, Instant},
};

const BEAT: Duration = Duration::from_secs(1);
/// Silence after which the other side is gone.
const SILENCE: Duration = Duration::from_secs(5);

/// Counts everyone who ever connected to this host.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct GuestId(pub u32);

/// The sending half. Dropping it sends what is left and closes the connection.
#[derive(Debug)]
pub(crate) struct Link {
    out: Sender<Vec<u8>>,
}

impl Link {
    /// Starts sending. Never waits for the other side.
    pub fn new(stream: &TcpStream) -> io::Result<Self> {
        let stream = stream.try_clone()?;
        stream.set_nodelay(true)?;
        stream.set_write_timeout(Some(SILENCE))?;
        let (out, messages) = channel();
        thread::spawn(move || {
            let _ = send_all(&stream, &messages);
            let _ = stream.shutdown(Shutdown::Both);
        });
        Ok(Self { out })
    }

    /// A message to a lost connection goes nowhere. The reading half reports the loss.
    pub fn send(&self, message: Vec<u8>) {
        let _ = self.out.send(message);
    }
}

fn send_all(mut stream: &TcpStream, messages: &Receiver<Vec<u8>>) -> io::Result<()> {
    let mut next = Instant::now() + BEAT;
    loop {
        match messages.recv_timeout(next.saturating_duration_since(Instant::now())) {
            Ok(message) => stream.write_all(&frame(&message)?)?,
            Err(RecvTimeoutError::Timeout) => {
                stream.write_all(&frame(&[])?)?;
                next += BEAT;
            }
            Err(RecvTimeoutError::Disconnected) => return Ok(()),
        }
    }
}

fn frame(message: &[u8]) -> io::Result<Vec<u8>> {
    let length = u32::try_from(message.len()).map_err(io::Error::other)?;
    let mut bytes = length.to_le_bytes().to_vec();
    bytes.extend(message);
    Ok(bytes)
}

/// Waits for the next message. Fails when the connection is lost or breaks the rules.
pub(crate) fn receive(mut stream: &TcpStream, limit: usize) -> io::Result<Vec<u8>> {
    stream.set_read_timeout(Some(SILENCE))?;
    loop {
        let mut length = [0; 4];
        stream.read_exact(&mut length)?;
        let length = u32::from_le_bytes(length) as usize;
        if length > limit {
            return Err(io::ErrorKind::InvalidData.into());
        }
        if length > 0 {
            let mut message = vec![0; length];
            stream.read_exact(&mut message)?;
            return Ok(message);
        }
    }
}
