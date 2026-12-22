//! The computer that runs the match.

use std::{
    collections::BTreeMap,
    io,
    net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream},
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicUsize, Ordering},
        mpsc::{Receiver, Sender, channel},
    },
    thread,
    time::Duration,
};

use crate::{
    Hello, PROTOCOL, Refusal, ToGuest, ToHost,
    link::{GuestId, Link, receive},
    name_is_fine, read, write,
};

/// Guests send only orders, so anything longer is a mistake or an attack.
const LONGEST: usize = 16 * 1024;
/// Open connections, greeted or not.
const MOST: usize = 16;

#[derive(Debug)]
pub enum HostEvent {
    /// Greeted properly. The game decides whether they may stay.
    Joined(GuestId, Hello),
    Message(GuestId, ToHost),
    Left(GuestId),
}

#[derive(Debug)]
pub struct Host {
    address: SocketAddr,
    links: BTreeMap<GuestId, Link>,
    found: Receiver<Found>,
    stop: Arc<AtomicBool>,
}

enum Found {
    Joined(GuestId, Hello, Link),
    Message(GuestId, ToHost),
    Left(GuestId),
}

impl Host {
    /// Starts listening. Port 0 lets the system pick one.
    pub fn listen(port: u16) -> io::Result<Self> {
        let listener = TcpListener::bind((Ipv4Addr::UNSPECIFIED, port))?;
        let address = listener.local_addr()?;
        // Looks up now and then whether to stop, since nothing can wake a waiting `accept`.
        listener.set_nonblocking(true)?;
        let (events, found) = channel();
        let stop = Arc::new(AtomicBool::new(false));
        let stopped = Arc::clone(&stop);
        thread::spawn(move || accept(&listener, &events, &stopped));
        Ok(Self {
            address,
            links: BTreeMap::new(),
            found,
            stop,
        })
    }

    pub fn port(&self) -> u16 {
        self.address.port()
    }

    /// The next event, without waiting.
    pub fn poll(&mut self) -> Option<HostEvent> {
        loop {
            match self.found.try_recv().ok()? {
                Found::Joined(guest, hello, link) => {
                    self.links.insert(guest, link);
                    return Some(HostEvent::Joined(guest, hello));
                }
                Found::Message(guest, message) if self.links.contains_key(&guest) => {
                    return Some(HostEvent::Message(guest, message));
                }
                Found::Left(guest) if self.links.remove(&guest).is_some() => {
                    return Some(HostEvent::Left(guest));
                }
                // From someone already turned away.
                Found::Message(..) | Found::Left(_) => {}
            }
        }
    }

    /// Never waits for the guest.
    pub fn send(&self, guest: GuestId, message: &ToGuest) {
        if let Some(link) = self.links.get(&guest) {
            link.send(write(message));
        }
    }

    /// Turns someone away. No **Left** follows.
    pub fn refuse(&mut self, guest: GuestId, why: Refusal) {
        self.send(guest, &ToGuest::Refused(why));
        self.links.remove(&guest);
    }
}

impl Drop for Host {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

fn accept(listener: &TcpListener, events: &Sender<Found>, stop: &AtomicBool) {
    let open = Arc::new(AtomicUsize::new(0));
    let mut count = 0;
    while !stop.load(Ordering::Relaxed) {
        let Ok((stream, _)) = listener.accept() else {
            thread::sleep(Duration::from_millis(50));
            continue;
        };
        if open.load(Ordering::Relaxed) >= MOST {
            continue;
        }
        count += 1;
        open.fetch_add(1, Ordering::Relaxed);
        let (guest, events, open) = (GuestId(count), events.clone(), Arc::clone(&open));
        thread::spawn(move || {
            if serve(guest, &stream, &events).is_none() {
                let _ = events.send(Found::Left(guest));
            }
            open.fetch_sub(1, Ordering::Relaxed);
        });
    }
}

/// Reads from one guest until the connection ends. Always `None`, so that `?` can end it.
fn serve(guest: GuestId, stream: &TcpStream, events: &Sender<Found>) -> Option<()> {
    stream.set_nonblocking(false).ok()?;
    let greeting = receive(stream, LONGEST).ok()?;
    let link = Link::new(stream).ok()?;
    // The version comes first and alone, so any two versions understand this much.
    let refuse = |why| link.send(write(&ToGuest::Refused(why)));
    let (version, rest) = greeting.split_first_chunk()?;
    if u32::from_le_bytes(*version) != PROTOCOL {
        refuse(Refusal::OtherVersion);
        return None;
    }
    let hello: Hello = read(rest)?;
    if !name_is_fine(&hello.name) {
        refuse(Refusal::BadName);
        return None;
    }
    events.send(Found::Joined(guest, hello, link)).ok()?;
    loop {
        let message = read(&receive(stream, LONGEST).ok()?)?;
        events.send(Found::Message(guest, message)).ok()?;
    }
}
