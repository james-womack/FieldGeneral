//! The way to the session, which runs on its own thread here (13.42) or on the host's computer.

use std::{
    env,
    path::PathBuf,
    sync::{
        Mutex,
        mpsc::{Receiver, Sender, TryRecvError, channel},
    },
    thread::{self, JoinHandle},
    time::Duration,
};

use bevy::prelude::Resource;
use net::{Guest, GuestId, Hello, Host, HostEvent, JoinError, Key, Refusal, ToGuest, ToHost};
use session::{Input, Session, Start, run};
use view::message::{FromDevice, ToDevice};

/// This computer's place in the session's list of devices, and the guest's.
const HERE: usize = 0;
const THERE: usize = 1;
/// How often the network is looked at.
const REST: Duration = Duration::from_millis(3);
const AGAIN: Duration = Duration::from_secs(1);

/// What reaches the screen.
#[derive(Debug, PartialEq)]
pub enum News {
    Device(ToDevice),
    /// As host: who waits in the lobby.
    Guest(Option<String>),
    /// As guest: the host has answered, or the connection is lost and will be tried again.
    Joined,
    Lost,
    Refused(Refusal),
    Failed(Failure),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Failure {
    Address,
    NoAnswer,
    /// Another program uses the port.
    Port,
}

enum Wish {
    Say(FromDevice),
    /// As host: begin with the guest in the lobby.
    Start(Box<Start>),
    Quit,
}

type Finished = Result<(), String>;

struct Running {
    wishes: Sender<Wish>,
    news: Mutex<Receiver<News>>,
    /// Only where leaving has to wait for something.
    thread: Option<JoinHandle<Finished>>,
}

/// The current match or lobby, if any.
#[derive(Default, Resource)]
pub struct Link(Option<Running>);

impl Link {
    fn open(
        &mut self,
        waits: bool,
        work: impl FnOnce(Receiver<Wish>, Sender<News>) -> Finished + Send + 'static,
    ) {
        let (wishes, wished) = channel();
        let (told, news) = channel();
        let thread = thread::spawn(move || work(wished, told));
        self.0 = Some(Running {
            wishes,
            news: Mutex::new(news),
            thread: waits.then_some(thread),
        });
    }

    /// Runs a match in which every seat is on this device.
    pub fn play(&mut self, session: Session) {
        self.open(true, |wishes, news| {
            let (input, inputs) = channel();
            let _ = input.send(Input::Connected(HERE));
            thread::spawn(move || {
                while let Ok(Wish::Say(message)) = wishes.recv() {
                    let _ = input.send(Input::From(HERE, message));
                }
                let _ = input.send(Input::Quit);
            });
            let done = run(session, &inputs, |_, message| {
                let _ = news.send(News::Device(message));
            });
            done.map_err(|error| error.to_string())
        });
    }

    /// Opens a lobby for one guest.
    pub fn host(&mut self, port: u16) {
        self.open(true, move |wishes, news| {
            match Host::listen(port) {
                Ok(host) => Hosting::new(host, news).serve(&wishes),
                Err(_) => drop(news.send(News::Failed(Failure::Port))),
            }
            Ok(())
        });
    }

    pub fn join(&mut self, address: String, name: String, key: [u8; 16]) {
        let key = Key(key);
        // It may wait seconds for an answer, and nothing would be lost by not waiting for it.
        self.open(false, move |wishes, news| {
            visit(&address, &Hello { name, key }, &wishes, &news);
            Ok(())
        });
    }

    fn wish(&self, wish: Wish) {
        if let Some(running) = &self.0 {
            let _ = running.wishes.send(wish);
        }
    }

    pub fn send(&self, message: FromDevice) {
        self.wish(Wish::Say(message));
    }

    pub fn start(&self, start: Start) {
        self.wish(Wish::Start(Box::new(start)));
    }

    pub fn receive(&self) -> Vec<News> {
        let Some(running) = &self.0 else {
            return Vec::new();
        };
        let news = running.news.lock().expect("no reader stops halfway");
        news.try_iter().collect()
    }

    /// Leaves, after waiting until a match on this device is saved.
    pub fn close(&mut self) -> Finished {
        self.wish(Wish::Quit);
        let thread = self.0.take().and_then(|running| running.thread);
        thread.map_or(Ok(()), |thread| {
            thread
                .join()
                .unwrap_or_else(|_| Err("the match stopped".into()))
        })
    }
}

impl Drop for Link {
    fn drop(&mut self) {
        if let Err(error) = self.close() {
            bevy::log::error!("the match could not be saved at the end: {error}");
        }
    }
}

/// The host's side of the network: one seat for one guest.
struct Hosting {
    host: Host,
    news: Sender<News>,
    /// Whoever has this key owns the seat, also after losing the connection.
    key: Option<Key>,
    seat: Option<GuestId>,
    running: Option<(Sender<Input>, Receiver<(usize, ToDevice)>)>,
}

impl Hosting {
    fn new(host: Host, news: Sender<News>) -> Self {
        Self {
            host,
            news,
            key: None,
            seat: None,
            running: None,
        }
    }

    fn serve(mut self, wishes: &Receiver<Wish>) {
        loop {
            while let Some(event) = self.host.poll() {
                self.event(event);
            }
            if let Some((_, output)) = &self.running {
                for (device, message) in output.try_iter() {
                    if device == HERE {
                        let _ = self.news.send(News::Device(message));
                    } else if let Some(guest) = self.seat {
                        self.host.send(guest, &ToGuest::Device(message));
                    }
                }
            }
            loop {
                match wishes.try_recv() {
                    Ok(Wish::Say(message)) => self.tell(Input::From(HERE, message)),
                    Ok(Wish::Start(start)) => self.start(*start),
                    Ok(Wish::Quit) | Err(TryRecvError::Disconnected) => return,
                    Err(TryRecvError::Empty) => break,
                }
            }
            thread::sleep(REST);
        }
    }

    fn tell(&self, input: Input) {
        if let Some((session, _)) = &self.running {
            let _ = session.send(input);
        }
    }

    fn start(&mut self, start: Start) {
        // The guest may have left in the same moment, which the lobby then shows.
        if self.seat.is_none() || self.running.is_some() {
            return;
        }
        let session = Session::start(start).expect("the built-in match is legal");
        let (input, inputs) = channel();
        let (output, outputs) = channel();
        thread::spawn(move || {
            run(session, &inputs, |device, message| {
                let _ = output.send((device, message));
            })
        });
        self.running = Some((input, outputs));
        self.tell(Input::Connected(HERE));
        self.tell(Input::Connected(THERE));
    }

    fn event(&mut self, event: HostEvent) {
        match event {
            HostEvent::Joined(guest, hello) => {
                let known = self.key == Some(hello.key);
                if self.running.is_some() {
                    if !known {
                        return self.host.refuse(guest, Refusal::Started);
                    }
                    // The old connection may not have noticed its end yet.
                    if self.seat.replace(guest).is_some() {
                        self.tell(Input::Disconnected(THERE));
                    }
                    return self.tell(Input::Connected(THERE));
                }
                if self.seat.is_some() && !known {
                    return self.host.refuse(guest, Refusal::Full);
                }
                (self.seat, self.key) = (Some(guest), Some(hello.key));
                let _ = self.news.send(News::Guest(Some(hello.name)));
            }
            HostEvent::Message(guest, ToHost::Device(message)) if Some(guest) == self.seat => {
                self.tell(Input::From(THERE, message));
            }
            HostEvent::Left(guest) if Some(guest) == self.seat => {
                self.seat = None;
                match self.running {
                    Some(_) => self.tell(Input::Disconnected(THERE)),
                    None => drop(self.news.send(News::Guest(None))),
                }
            }
            HostEvent::Message(..) | HostEvent::Left(_) => {}
        }
    }
}

/// The guest's side. Joins again by itself after losing the connection.
fn visit(address: &str, hello: &Hello, wishes: &Receiver<Wish>, news: &Sender<News>) {
    let mut before = false;
    loop {
        let guest = match Guest::join(address, hello) {
            Ok(guest) => guest,
            Err(error) if !before => {
                let why = match error {
                    JoinError::Address => Failure::Address,
                    JoinError::NoAnswer(_) => Failure::NoAnswer,
                };
                let _ = news.send(News::Failed(why));
                return;
            }
            Err(_) => {
                thread::sleep(AGAIN);
                if stopped(wishes) {
                    return;
                }
                continue;
            }
        };
        before = true;
        let _ = news.send(News::Joined);
        loop {
            match guest.poll() {
                Ok(Some(ToGuest::Device(message))) => {
                    let _ = news.send(News::Device(message));
                    continue;
                }
                Ok(Some(ToGuest::Refused(why))) => {
                    let _ = news.send(News::Refused(why));
                    return;
                }
                Ok(None) => {}
                Err(_) => break,
            }
            match wishes.try_recv() {
                Ok(Wish::Say(message)) => guest.send(&ToHost::Device(message)),
                Ok(Wish::Start(_)) => {}
                Ok(Wish::Quit) | Err(TryRecvError::Disconnected) => return,
                Err(TryRecvError::Empty) => thread::sleep(REST),
            }
        }
        let _ = news.send(News::Lost);
        thread::sleep(AGAIN);
        if stopped(wishes) {
            return;
        }
    }
}

/// Orders given while the connection was gone are dropped, as the screen then starts afresh.
fn stopped(wishes: &Receiver<Wish>) -> bool {
    loop {
        match wishes.try_recv() {
            Ok(Wish::Quit) | Err(TryRecvError::Disconnected) => return true,
            Ok(_) => {}
            Err(TryRecvError::Empty) => return false,
        }
    }
}

/// Where this computer keeps the player's files.
pub fn data_folder() -> PathBuf {
    let set = |name| env::var_os(name).filter(|value| !value.is_empty());
    let base = if cfg!(windows) {
        set("APPDATA").map(PathBuf::from)
    } else {
        let home = || set("HOME").map(|home| PathBuf::from(home).join(".local/share"));
        set("XDG_DATA_HOME").map(PathBuf::from).or_else(home)
    };
    base.unwrap_or_else(env::temp_dir).join("field-general")
}

#[cfg(test)]
mod tests {
    use std::time::Instant;

    use rules::command::PlayerId;
    use session::skirmish;
    use view::message::{Color, Person};

    use super::*;

    /// Collects news until one fits.
    fn wait(link: &Link, fits: impl Fn(&News) -> bool) -> News {
        let begin = Instant::now();
        loop {
            for news in link.receive() {
                if fits(&news) {
                    return news;
                }
            }
            assert!(begin.elapsed() < Duration::from_secs(20), "nothing came");
            thread::sleep(REST);
        }
    }

    fn start() -> Start {
        let person = |name: &str, color| Person {
            name: name.into(),
            color,
        };
        let players = [person("Host", Color::Blue), person("Guest", Color::Red)];
        let devices = vec![vec![PlayerId(1)], vec![PlayerId(0)]];
        skirmish::crossroads(players, None, None, devices)
    }

    #[test]
    fn a_guest_joins_starts_drops_and_comes_back() {
        let port = 47_655;
        let join = |key| {
            let mut link = Link::default();
            link.join(format!("127.0.0.1:{port}"), "Guest".into(), [key; 16]);
            link
        };
        let mut host = Link::default();
        host.host(port);
        thread::sleep(Duration::from_millis(100));
        let guest = join(1);
        let waits = News::Guest(Some("Guest".into()));
        wait(&host, |news| *news == waits);
        wait(&guest, |news| *news == News::Joined);
        // One seat only.
        let full = News::Refused(Refusal::Full);
        wait(&join(2), |news| *news == full);
        host.start(start());
        let shown = |news: &News| matches!(news, News::Device(ToDevice::Show { .. }));
        for (link, player) in [(&host, 1), (&guest, 0)] {
            let News::Device(ToDevice::Show { now, .. }) = wait(link, shown) else {
                unreachable!()
            };
            assert_eq!(now.you, PlayerId(player));
        }
        drop(guest);
        let away = |on| move |news: &News| *news == News::Device(ToDevice::Waiting(on));
        wait(&host, away(true));
        let started = News::Refused(Refusal::Started);
        wait(&join(2), |news| *news == started);
        let guest = join(1);
        wait(&guest, shown);
        wait(&host, away(false));
        // The guest keeps trying after the host has gone.
        host.close().unwrap();
        wait(&guest, |news| *news == News::Lost);
    }

    #[test]
    fn failures_say_what_went_wrong() {
        let mut link = Link::default();
        link.join("no address!".into(), "Guest".into(), [0; 16]);
        wait(&link, |news| *news == News::Failed(Failure::Address));
        link.join("127.0.0.1:47656".into(), "Guest".into(), [0; 16]);
        wait(&link, |news| *news == News::Failed(Failure::NoAnswer));
        let mut hosts = [Link::default(), Link::default()];
        hosts[0].host(47_657);
        thread::sleep(Duration::from_millis(100));
        hosts[1].host(47_657);
        wait(&hosts[1], |news| *news == News::Failed(Failure::Port));
    }
}
