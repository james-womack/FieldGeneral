//! The way to the session, which runs on its own thread (13.42).

use std::{
    env,
    path::PathBuf,
    sync::{
        Mutex,
        mpsc::{Receiver, Sender, channel},
    },
    thread::JoinHandle,
};

use bevy::prelude::Resource;
use session::{Input, Session, run};
use view::message::{FromDevice, ToDevice};

/// This computer's place in the session's list of devices.
const HERE: usize = 0;

#[derive(Resource)]
pub struct Link {
    input: Sender<Input>,
    output: Mutex<Receiver<ToDevice>>,
    thread: Option<JoinHandle<()>>,
}

impl Link {
    /// Runs a match in which every seat is on this device.
    pub fn start(session: Session) -> Self {
        let (input, inputs) = channel();
        let (messages, output) = channel();
        let thread = std::thread::spawn(move || {
            let done = run(session, &inputs, |_, message| {
                let _ = messages.send(message);
            });
            if let Err(error) = done {
                bevy::log::error!("the match could not be saved at the end: {error}");
            }
        });
        let _ = input.send(Input::Connected(HERE));
        Self {
            input,
            output: Mutex::new(output),
            thread: Some(thread),
        }
    }

    pub fn send(&self, message: FromDevice) {
        let _ = self.input.send(Input::From(HERE, message));
    }

    pub fn receive(&self) -> Vec<ToDevice> {
        let output = self.output.lock().expect("no reader stops halfway");
        output.try_iter().collect()
    }
}

/// Leaving waits until the match is saved.
impl Drop for Link {
    fn drop(&mut self) {
        let _ = self.input.send(Input::Quit);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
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
