//! Real connections on this computer.
use std::{
    io::{Read, Write},
    net::TcpStream,
    thread,
    time::{Duration, Instant},
};

use net::{Guest, Hello, Host, HostEvent, Key, Lost, PROTOCOL, Refusal, ToGuest, ToHost};
use view::message::{FromDevice, ToDevice};

fn hello(name: &str) -> Hello {
    Hello {
        name: name.into(),
        key: Key([7; 16]),
    }
}

#[track_caller]
fn wait<T>(mut next: impl FnMut() -> Option<T>) -> T {
    let start = Instant::now();
    while start.elapsed() < Duration::from_secs(10) {
        if let Some(found) = next() {
            return found;
        }
        thread::sleep(Duration::from_millis(1));
    }
    panic!("nothing arrived");
}

fn join(host: &Host, name: &str) -> Guest {
    Guest::join(&format!("127.0.0.1:{}", host.port()), &hello(name)).unwrap()
}

#[test]
fn messages_arrive_whole_and_in_order() {
    let mut host = Host::listen(0).unwrap();
    let guest = join(&host, "Ann");
    let HostEvent::Joined(id, greeting) = wait(|| host.poll()) else {
        panic!("a greeting comes first");
    };
    assert_eq!(greeting, hello("Ann"));
    for open in [true, false, true] {
        guest.send(&ToHost::Device(FromDevice::Menu(open)));
        let event = wait(|| host.poll());
        let right = |message: &ToHost| *message == ToHost::Device(FromDevice::Menu(open));
        assert!(
            matches!(event, HostEvent::Message(from, message) if from == id && right(&message))
        );
    }
    for number in 0..500 {
        let reason = None;
        host.send(id, &ToGuest::Device(ToDevice::Refused { number, reason }));
    }
    for number in 0..500 {
        let reason = None;
        let expected = ToGuest::Device(ToDevice::Refused { number, reason });
        assert_eq!(wait(|| guest.poll().unwrap()), expected);
    }
    drop(guest);
    assert!(matches!(wait(|| host.poll()), HostEvent::Left(left) if left == id));
}

#[test]
fn a_guest_notices_when_the_host_is_gone_or_turns_them_away() {
    let mut host = Host::listen(0).unwrap();
    let guest = join(&host, "Ann");
    let HostEvent::Joined(id, _) = wait(|| host.poll()) else {
        panic!("a greeting comes first");
    };
    host.refuse(id, Refusal::Started);
    assert_eq!(
        wait(|| guest.poll().unwrap()),
        ToGuest::Refused(Refusal::Started)
    );
    assert_eq!(wait(|| guest.poll().err()), Lost);
    let guest = join(&host, "Bo");
    wait(|| host.poll());
    drop(host);
    assert_eq!(wait(|| guest.poll().err()), Lost);
}

#[test]
fn bad_greetings_are_refused_and_never_reach_the_game() {
    let mut host = Host::listen(0).unwrap();
    let guest = join(&host, "a\nb");
    assert_eq!(
        wait(|| guest.poll().unwrap()),
        ToGuest::Refused(Refusal::BadName)
    );
    let send = |bytes: &[u8]| {
        let mut stream = TcpStream::connect(("127.0.0.1", host.port())).unwrap();
        stream.write_all(bytes).unwrap();
        let mut answer = Vec::new();
        let _ = stream.read_to_end(&mut answer);
        answer
    };
    // Another version is told so. Length 4, then the version alone.
    let mut other = 4_u32.to_le_bytes().to_vec();
    other.extend((PROTOCOL + 1).to_le_bytes());
    assert!(!send(&other).is_empty());
    // A web browser, a huge length and a greeting cut short.
    assert!(send(b"GET / HTTP/1.1\r\n\r\n").is_empty());
    assert!(send(&u32::MAX.to_le_bytes()).is_empty());
    let mut short = 5_u32.to_le_bytes().to_vec();
    short.extend(PROTOCOL.to_le_bytes());
    short.push(200);
    assert!(send(&short).is_empty());
    assert!(host.poll().is_none());
}
