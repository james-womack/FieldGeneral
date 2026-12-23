//! Whole matches between two computers, with a real connection, thread and clock.
use std::{
    sync::mpsc::{Receiver, Sender, channel},
    thread,
    time::{Duration, Instant},
};

use net::{Guest, Hello, Host, HostEvent, Key, Refusal, ToGuest, ToHost};
use rules::command::{Command, Order, PlayerId};
use session::{Input, Session, run};
use tools::{choose::choose, matches::random_setup, random::Random, screens::start};
use view::{
    View,
    message::{FromDevice, Timer, ToDevice},
};

fn session(seed: u64, timer: Option<Timer>) -> Session {
    let mut setup = random_setup(&mut Random::new(seed));
    setup.seats.truncate(2);
    let devices = vec![vec![PlayerId(0)], vec![PlayerId(1)]];
    Session::start(start(setup, devices, timer)).unwrap()
}

fn data() -> rules::data::Data {
    random_setup(&mut Random::new(0)).data
}

/// One order for the player who sees this, if they are in control.
fn order(random: &mut Random, view: &View) -> Option<FromDevice> {
    let group = view.turn.as_ref()?.group;
    let order = choose(random, &data(), view);
    Some(FromDevice::Order(Command {
        player: view.you,
        number: view.next_command,
        order: Order::InGroup { group, order },
    }))
}

/// The screen a message leaves behind.
fn screen(message: ToDevice) -> Option<View> {
    match message {
        ToDevice::Show { now, .. } | ToDevice::Update { now, .. } => Some(*now),
        ToDevice::Refused { reason, .. } => {
            // Only while the other one is away.
            assert_eq!(reason, None);
            None
        }
        _ => None,
    }
}

/// Passes messages between the guest's connection and the session, as the game will.
fn serve(mut host: Host, input: &Sender<Input>, output: &Receiver<ToDevice>) {
    let mut seat = None;
    let mut key = None;
    loop {
        while let Some(event) = host.poll() {
            match event {
                HostEvent::Joined(guest, hello) if *key.get_or_insert(hello.key) == hello.key => {
                    // The old connection may not have noticed its end yet.
                    if seat.replace(guest).is_some() {
                        input.send(Input::Disconnected(1)).unwrap();
                    }
                    input.send(Input::Connected(1)).unwrap();
                }
                HostEvent::Joined(guest, _) => host.refuse(guest, Refusal::Started),
                HostEvent::Message(guest, ToHost::Device(message)) if Some(guest) == seat => {
                    input.send(Input::From(1, message)).unwrap();
                }
                HostEvent::Left(guest) if Some(guest) == seat => {
                    seat = None;
                    input.send(Input::Disconnected(1)).unwrap();
                }
                HostEvent::Message(..) | HostEvent::Left(_) => {}
            }
        }
        match output.recv_timeout(Duration::from_micros(200)) {
            Ok(message) => {
                if let Some(guest) = seat {
                    host.send(guest, &ToGuest::Device(message));
                }
            }
            Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {}
            Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => return,
        }
    }
}

fn joined(port: u16, key: u8) -> Guest {
    let hello = Hello {
        name: "Guest".into(),
        key: Key([key; 16]),
    };
    Guest::join(&format!("127.0.0.1:{port}"), &hello).unwrap()
}

#[test]
fn two_computers_finish_a_match_although_the_connection_drops() {
    let host = Host::listen(0).unwrap();
    let port = host.port();
    let (input, inputs) = channel();
    let (own, own_messages) = channel();
    let (other, others) = channel();
    let running = thread::spawn(move || {
        run(session(3, None), &inputs, |device, message| {
            let _ = [&own, &other][device].send(message);
        })
    });
    let to_session = input.clone();
    let serving = thread::spawn(move || serve(host, &to_session, &others));
    input.send(Input::Connected(0)).unwrap();

    let mut guest = joined(port, 1);
    let mut random = Random::new(5);
    let (mut orders, mut drops) = (0, 0);
    let begin = Instant::now();
    let mut over = [false; 2];
    let (mut last, mut refused) = (None, false);
    while over != [true; 2] {
        assert!(begin.elapsed() < Duration::from_secs(50), "{orders} orders");
        while let Ok(message) = own_messages.try_recv() {
            // Orders are refused while the other one is away, so try again after that.
            refused |= matches!(message, ToDevice::Refused { .. });
            let again = refused && message == ToDevice::Waiting(false);
            let new = screen(message);
            if new.is_none() && !again {
                continue;
            }
            refused = false;
            last = new.or(last);
            if let Some(view) = &last {
                over[0] = view.outcome.is_some();
                if let Some(order) = order(&mut random, view) {
                    input.send(Input::From(0, order)).unwrap();
                }
            }
        }
        match guest.poll() {
            Ok(Some(ToGuest::Device(message))) => {
                let Some(view) = screen(message) else {
                    continue;
                };
                assert_eq!(view.you, PlayerId(1));
                over[1] = view.outcome.is_some();
                orders += 1;
                if !over[1] && orders % 25 == 0 && drops < 10 {
                    drops += 1;
                    // Dropping the connection in the middle, then someone else tries to take over.
                    drop(guest);
                    let stranger = joined(port, 2);
                    while stranger.poll() == Ok(None) {
                        thread::sleep(Duration::from_millis(1));
                    }
                    guest = joined(port, 1);
                } else if let Some(order) = order(&mut random, &view) {
                    guest.send(&ToHost::Device(order));
                }
            }
            Ok(Some(ToGuest::Refused(why))) => panic!("refused: {why:?}"),
            Ok(Some(ToGuest::Map { .. } | ToGuest::People(_))) => panic!("this host has no lobby"),
            Ok(None) => thread::sleep(Duration::from_micros(100)),
            Err(_) => guest = joined(port, 1),
        }
    }
    assert!(drops > 0, "only {orders} orders");
    input.send(Input::Quit).unwrap();
    running.join().unwrap().unwrap();
    serving.join().unwrap();
}

#[test]
fn the_real_clock_ends_a_turn_on_time() {
    let (input, inputs) = channel();
    let (output, outputs) = channel();
    let timer = Timer { base: 1, bonus: 0 };
    let running = thread::spawn(move || {
        run(session(3, Some(timer)), &inputs, |device, message| {
            let _ = output.send((device, message));
        })
    });
    for device in 0..2 {
        input.send(Input::Connected(device)).unwrap();
    }
    // Watching playback takes no time from the turn until the player says it is over.
    thread::sleep(Duration::from_millis(300));
    let controlled = |(device, message)| match message {
        ToDevice::Clock(clock) => Some((device, clock)),
        _ => None,
    };
    let (device, clock) = outputs.try_iter().filter_map(controlled).last().unwrap();
    assert_eq!((clock.left, clock.running), (Some(1000), false));
    input.send(Input::From(device, FromDevice::Played)).unwrap();
    let begin = Instant::now();
    let ended = |message: &ToDevice| match message {
        ToDevice::Update { events, .. } => events
            .iter()
            .any(|shown| shown.event == view::ShownEvent::TurnEnded { timer: true }),
        _ => false,
    };
    while !ended(&outputs.recv_timeout(Duration::from_secs(5)).unwrap().1) {}
    let time = begin.elapsed().as_millis();
    assert!((950..1500).contains(&time), "{time} ms");
    drop(input);
    running.join().unwrap().unwrap();
}
