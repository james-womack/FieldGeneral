//! Runs a session on its own thread with a real clock.

use std::{
    sync::mpsc::{Receiver, RecvTimeoutError},
    time::{Duration, Instant},
};

use store::SaveError;
use view::message::{FromDevice, ToDevice};

use crate::{DeviceId, Session};

#[derive(Debug)]
pub enum Input {
    Connected(DeviceId),
    Disconnected(DeviceId),
    From(DeviceId, FromDevice),
    /// Save and stop. Every sender going away does the same.
    Quit,
}

/// Runs until told to quit. `send` must not wait for the device.
pub fn run(
    mut session: Session,
    input: &Receiver<Input>,
    mut send: impl FnMut(DeviceId, ToDevice),
) -> Result<(), SaveError> {
    // Longer gaps mean that the computer slept, which must not use up a turn.
    const LATE: Duration = Duration::from_secs(1);
    const IDLE: Duration = Duration::from_secs(60);
    let mut last = Instant::now();
    loop {
        for (device, message) in session.take() {
            send(device, message);
        }
        let next = session
            .next_change()
            .map(|time| Duration::from_millis(time.into()));
        let wait = next.map_or(IDLE, |next| next.min(IDLE));
        let received = input.recv_timeout(wait);
        let elapsed = last.elapsed().min(wait + LATE);
        // Whole milliseconds only, and the rest counts next time.
        let time = u32::try_from(elapsed.as_millis()).unwrap_or(u32::MAX);
        last = match elapsed < wait + LATE {
            true => last + Duration::from_millis(time.into()),
            false => Instant::now(),
        };
        session.pass(time);
        match received {
            Ok(Input::Connected(device)) => session.connect(device),
            Ok(Input::Disconnected(device)) => session.disconnect(device),
            Ok(Input::From(device, message)) => session.receive(device, &message),
            Ok(Input::Quit) | Err(RecvTimeoutError::Disconnected) => return session.quit(),
            Err(RecvTimeoutError::Timeout) => {}
        }
    }
}
