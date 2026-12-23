//! The main menu, the lobby, saved matches and the menu during a match (12.44–12.47). A page is a
//! plain list of lines, so it can be tested without a window.

use std::{path::PathBuf, time::SystemTime};

use bevy::prelude::Resource;
use maps::Map;
use net::{PORT, Refusal, name_is_fine};
use rules::command::PlayerId;
use session::{Entry, Session, Start, list, new_name, resume, skirmish};
use view::message::{Color, FromDevice, Person, Timer};

use crate::{
    camera::Rig,
    desk::Desk,
    link::{Failure, Link, News},
    settings::{Pace, Settings, Speed},
    sound::Channel,
    text::{Text, fill},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    Main,
    /// Both players on this device.
    Shared,
    Saves,
    Network,
    /// As host, waiting for the guest and starting.
    Host,
    /// As guest, waiting for the host.
    Guest,
    /// During a match.
    Pause,
    /// Opened from the main menu or during a match (12.46).
    Settings(Group),
}

/// Settings belong to the person at this computer, not to a match (12.46). Controls and Match
/// help follow with their first settings.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Group {
    Player,
    Display,
    Camera,
    Playback,
    Accessibility,
    Sound,
}

impl Group {
    const ALL: [Self; 6] = [
        Self::Player,
        Self::Display,
        Self::Camera,
        Self::Playback,
        Self::Accessibility,
        Self::Sound,
    ];

    fn name(self, text: &Text) -> &str {
        let words = &text.words;
        match self {
            Self::Player => &words.group_player,
            Self::Display => &words.group_display,
            Self::Camera => &words.group_camera,
            Self::Playback => &words.menu_speed,
            Self::Accessibility => &words.group_accessibility,
            Self::Sound => &words.group_sound,
        }
    }
}

/// What a line in a menu does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Choice {
    Go(Page),
    Continue,
    Open(usize),
    Start,
    Join,
    Edit(Field),
    Color(usize),
    Pace,
    Base,
    Bonus,
    TickLimit,
    Side,
    Speed,
    TextSize,
    Fullscreen,
    Portraits,
    MovingMenu,
    Blur,
    EdgeScroll,
    Shake,
    /// The slider of a volume. Pressed, it goes one step up and from the top back to silence.
    Volume(Channel),
    /// Moves a slider by so many percent.
    Louder(Channel, i32),
    Headphones,
    /// Closes the menu during a match.
    Resume,
    /// Ends or leaves the match.
    Leave,
    Quit,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Field {
    Name(usize),
    Address,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Line {
    Title(String),
    Text(String),
    /// Something went wrong or needs care.
    Alarm(String),
    Button(String, Option<Choice>),
    /// Groups side by side, one of them open.
    Tabs(Vec<(String, Choice, bool)>),
    /// A setting that goes to its next value when pressed.
    Setting {
        label: String,
        value: String,
        color: Option<Color>,
        choice: Choice,
    },
    /// From 0 to 100.
    Slider {
        label: String,
        percent: u32,
        choice: Choice,
    },
    Input {
        label: String,
        value: String,
        editing: bool,
        choice: Choice,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Place {
    Shared,
    Host,
    Guest,
}

#[derive(Resource)]
pub struct Menu {
    pub page: Option<Page>,
    pub editing: Option<Field>,
    folder: PathBuf,
    /// Shown on the next page as well, until something else is chosen.
    alarm: Option<String>,
    saves: Vec<Entry>,
    /// The guest in the lobby, and whether their computer has checked the map.
    guest: Option<(String, bool)>,
    /// The map for the next match. As guest, the one the host chose.
    map: Map,
    /// As guest: the host has answered.
    joined: bool,
    /// The match that runs behind the menu.
    place: Option<Place>,
    /// Set once the player wants to close the game.
    pub quit: bool,
}

const LIMITS: [Option<u32>; 5] = [None, Some(300), Some(480), Some(960), Some(1920)];
const BASES: [u32; 8] = [15, 30, 45, 60, 90, 120, 180, 300];
const BONUSES: [u32; 7] = [0, 5, 10, 15, 30, 45, 60];
const SIZES: [u32; 6] = [80, 100, 125, 150, 175, 200];
const LETTERS: &str = " ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";
const DIGITS: &str = "0123456789.:";
/// How far a slider goes at one press of a key.
pub const VOLUME_STEP: u32 = 10;
const MOST_SAVES: usize = 8;

/// The value after this one, or the first.
fn after<T: PartialEq + Copy>(all: &[T], now: T) -> T {
    let place = all.iter().position(|value| *value == now);
    all[place.map_or(0, |place| (place + 1) % all.len())]
}

impl Menu {
    pub fn new(folder: PathBuf, map: Option<Map>) -> Self {
        let mut menu = Self {
            page: Some(Page::Main),
            editing: None,
            folder,
            alarm: None,
            saves: Vec::new(),
            guest: None,
            map: map.unwrap_or_else(maps::crossroads),
            joined: false,
            place: None,
            quit: false,
        };
        menu.look();
        menu
    }

    /// Whether the board must not be seen: always, except in a match on a network, which no menu
    /// stops (M5).
    pub fn covers(&self) -> bool {
        let network = matches!(self.place, Some(Place::Host | Place::Guest));
        self.page.is_some() && !network
    }

    /// Whether opponents sit at this device (12.56).
    pub fn shared(&self) -> bool {
        self.place == Some(Place::Shared)
    }

    #[cfg(test)]
    pub fn share(&mut self) {
        self.place = Some(Place::Shared);
    }

    /// Whether the moving map takes the place of the board.
    pub fn scenic(&self, desk: &Desk) -> bool {
        self.covers() && desk.drawn(self).is_none()
    }

    fn look(&mut self) {
        self.saves = list(&self.folder.join("saves")).unwrap_or_default();
    }

    /// Opens the menu during a match. It stops a match on one device only.
    pub fn open(&mut self, desk: &mut Desk, rig: &Rig, link: &Link) {
        if self.place.is_none() || self.page.is_some() {
            return;
        }
        self.page = Some(Page::Pause);
        if self.place == Some(Place::Shared) {
            desk.pause(rig);
            link.send(FromDevice::Menu(true));
        }
    }

    fn close(&mut self, link: &Link) {
        self.page = None;
        if self.place == Some(Place::Shared) {
            link.send(FromDevice::Menu(false));
        }
    }

    /// Steps back one level.
    pub fn back(&mut self, desk: &mut Desk, link: &mut Link, text: &Text) {
        if self.editing.take().is_some() {
            return;
        }
        match self.page {
            None | Some(Page::Main) => {}
            Some(Page::Pause) => self.close(link),
            Some(Page::Host | Page::Guest) => {
                self.leave(desk, link, text);
                self.page = Some(Page::Network);
            }
            Some(_) => {
                self.page = Some(self.top());
                self.alarm = None;
            }
        }
    }

    /// Where a page leads back to.
    fn top(&self) -> Page {
        match self.place {
            Some(_) => Page::Pause,
            None => Page::Main,
        }
    }

    pub fn leave(&mut self, desk: &mut Desk, link: &mut Link, text: &Text) {
        self.alarm = link
            .close()
            .err()
            .map(|error| fill(&text.words.menu_not_saved, &[&error]));
        *desk = Desk::default();
        (self.place, self.guest, self.joined) = (None, None, false);
        self.page = Some(Page::Main);
        self.look();
    }

    /// The first message of a network match closes the lobby.
    pub fn begun(&mut self) {
        self.place = match self.page {
            Some(Page::Host) => Some(Place::Host),
            Some(Page::Guest) => Some(Place::Guest),
            _ => return,
        };
        self.page = None;
    }

    pub fn news(&mut self, news: News, desk: &mut Desk, link: &mut Link, text: &Text) {
        let words = &text.words;
        match news {
            News::Device(_) => {}
            News::Guest(name) => self.guest = name,
            News::Map(map) => self.map = *map,
            News::Joined => (self.joined, desk.lost) = (true, false),
            News::Lost => (self.joined, desk.lost) = (false, true),
            News::Refused(why) => {
                self.leave(desk, link, text);
                self.page = Some(Page::Network);
                let why = match why {
                    Refusal::OtherVersion => &words.refusal_version,
                    Refusal::BadName => &words.refusal_name,
                    Refusal::Full => &words.refusal_full,
                    Refusal::Started => &words.refusal_started,
                };
                self.alarm = Some(why.clone());
            }
            News::Failed(why) => {
                self.leave(desk, link, text);
                self.page = Some(Page::Network);
                self.alarm = Some(match why {
                    Failure::Address => words.failed_address.clone(),
                    Failure::NoAnswer => words.failed_answer.clone(),
                    Failure::Map => words.failed_map.clone(),
                    Failure::Port => fill(&words.failed_port, &[&PORT]),
                });
            }
        }
    }

    pub fn choose(
        &mut self,
        choice: Choice,
        settings: &mut Settings,
        desk: &mut Desk,
        link: &mut Link,
        text: &Text,
    ) {
        self.editing = None;
        self.alarm = None;
        match choice {
            Choice::Go(Page::Host) => {
                self.page = Some(Page::Host);
                link.host(PORT, self.map.clone());
            }
            Choice::Go(page) => {
                if self.page == Some(Page::Host) || self.page == Some(Page::Guest) {
                    self.leave(desk, link, text);
                }
                if page == Page::Main || page == Page::Saves {
                    self.look();
                }
                self.page = Some(page);
            }
            Choice::Continue => {
                if let Some(index) = self.saves.iter().position(|save| save.header.is_ok()) {
                    self.resume(index, link, text);
                }
            }
            Choice::Open(index) => self.resume(index, link, text),
            Choice::Start if self.page == Some(Page::Host) => {
                if let Some((guest, true)) = &self.guest {
                    link.start(network_match(settings, &self.map, guest));
                }
            }
            Choice::Start => {
                let mut session =
                    Session::start(shared_match(settings, &self.map)).expect("a checked map");
                match session.save_in(&self.folder.join("saves"), &new_name()) {
                    Ok(()) => {
                        link.play(session);
                        (self.place, self.page) = (Some(Place::Shared), None);
                    }
                    Err(error) => {
                        self.alarm = Some(fill(&text.words.menu_not_saved, &[&error]));
                    }
                }
            }
            Choice::Join => {
                let key = settings.key();
                self.page = Some(Page::Guest);
                link.join(settings.address.clone(), settings.names[0].clone(), key);
            }
            Choice::Edit(field) => self.editing = Some(field),
            Choice::Color(which) => {
                let next = after(&Color::ALL, settings.colors[which]);
                let taken = settings.colors[1 - which] == next;
                settings.colors[which] = if taken {
                    after(&Color::ALL, next)
                } else {
                    next
                };
            }
            Choice::Pace => settings.pace = settings.pace.next(),
            Choice::Base => settings.custom.base = after(&BASES, settings.custom.base),
            Choice::Bonus => settings.custom.bonus = after(&BONUSES, settings.custom.bonus),
            Choice::TickLimit => settings.tick_limit = after(&LIMITS, settings.tick_limit),
            Choice::Side => settings.host_west = !settings.host_west,
            Choice::Speed => settings.speed = settings.speed.next(),
            Choice::TextSize => settings.text_size = after(&SIZES, settings.text_size),
            Choice::Fullscreen => settings.fullscreen = !settings.fullscreen,
            Choice::Portraits => settings.portraits = !settings.portraits,
            Choice::Blur => settings.blur = !settings.blur,
            Choice::MovingMenu => settings.moving_menu = !settings.moving_menu,
            Choice::EdgeScroll => settings.edge_scroll = !settings.edge_scroll,
            Choice::Shake => settings.shake = !settings.shake,
            Choice::Volume(channel) => {
                let now = settings.volume(channel);
                settings.set_volume(channel, if now >= 100 { 0 } else { now + VOLUME_STEP });
            }
            Choice::Louder(channel, more) => {
                let now = settings.volume(channel).saturating_add_signed(more);
                settings.set_volume(channel, now);
            }
            Choice::Headphones => settings.headphones = !settings.headphones,
            Choice::Resume => self.close(link),
            Choice::Leave => self.leave(desk, link, text),
            Choice::Quit => {
                self.leave(desk, link, text);
                // A match that could not be saved deserves a second look.
                self.quit = self.alarm.is_none();
            }
        }
    }

    fn resume(&mut self, index: usize, link: &mut Link, text: &Text) {
        let Some(save) = self.saves.get(index) else {
            return;
        };
        match resume(&self.folder.join("saves"), &save.name) {
            Ok(session) => {
                link.play(session);
                (self.place, self.page) = (Some(Place::Shared), None);
            }
            Err(error) => self.alarm = Some(fill(&text.words.menu_not_opened, &[&error])),
        }
    }

    /// Adds typed text to the field being edited.
    pub fn write(&mut self, typed: &str, settings: &mut Settings) {
        let Some(field) = self.editing else {
            return;
        };
        let (value, most) = value(field, settings);
        for letter in typed.chars().filter(|letter| !letter.is_control()) {
            if value.chars().count() < most {
                value.push(letter);
            }
        }
    }

    pub fn erase(&mut self, settings: &mut Settings) {
        if let Some(field) = self.editing {
            value(field, settings).0.pop();
        }
    }

    /// Editing without a keyboard: up and down change the last letter, right adds one and left
    /// takes one away.
    pub fn spell(&mut self, way: i32, settings: &mut Settings) {
        let Some(field) = self.editing else {
            return;
        };
        let letters = match field {
            Field::Name(_) => LETTERS,
            Field::Address => DIGITS,
        };
        let (value, most) = value(field, settings);
        let first = letters.chars().nth(1).expect("a long list");
        match way {
            1 if value.chars().count() < most => value.push(first),
            3 => drop(value.pop()),
            0 | 2 => {
                let count = letters.chars().count();
                let last = value.pop().unwrap_or(first);
                let place = letters.chars().position(|it| it == last).unwrap_or(0);
                let next = if way == 0 {
                    place + 1
                } else {
                    place + count - 1
                };
                value.extend(letters.chars().nth(next % count));
            }
            _ => {}
        }
    }

    pub fn lines(&self, settings: &Settings, text: &Text) -> Vec<Line> {
        let words = &text.words;
        let Some(page) = self.page else {
            return Vec::new();
        };
        let title = |text: &str| Line::Title(text.to_owned());
        let plain = |text: &str| Line::Text(text.to_owned());
        let button = |text: &str, choice| Line::Button(text.to_owned(), choice);
        let setting = |label: &str, value: String, choice| Line::Setting {
            label: label.to_owned(),
            value,
            color: None,
            choice,
        };
        let input = |label: &str, field| {
            let mut copy = settings.clone();
            Line::Input {
                label: label.to_owned(),
                value: value(field, &mut copy).0.clone(),
                editing: self.editing == Some(field),
                choice: Choice::Edit(field),
            }
        };
        let color = |label: &str, which: usize| Line::Setting {
            label: label.to_owned(),
            value: color_name(settings.colors[which], text).to_owned(),
            color: Some(settings.colors[which]),
            choice: Choice::Color(which),
        };
        let back = button(&words.menu_back, Some(Choice::Go(Page::Main)));
        let names_fine = |names: &[String]| names.iter().all(|name| name_is_fine(name));
        let mut rules = vec![setting(
            &words.menu_timer,
            pace(settings, text),
            Choice::Pace,
        )];
        if settings.pace == Pace::Custom {
            let Timer { base, bonus } = settings.custom;
            let seconds = |value: u32| fill(&words.menu_seconds, &[&value]);
            rules.push(setting(&words.menu_base, seconds(base), Choice::Base));
            rules.push(setting(&words.menu_bonus, seconds(bonus), Choice::Bonus));
        }
        let limit = match settings.tick_limit {
            Some(limit) => fill(&words.menu_ticks, &[&limit]),
            None => words.menu_off.clone(),
        };
        rules.push(setting(&words.menu_limit, limit, Choice::TickLimit));
        let switch = |on: bool| if on { &words.menu_on } else { &words.menu_off }.clone();
        let options = button(
            &words.menu_settings,
            Some(Choice::Go(Page::Settings(Group::Player))),
        );
        let headphones = [
            setting(
                &words.menu_headphones,
                switch(settings.headphones),
                Choice::Headphones,
            ),
            plain(&words.menu_headphones_note),
        ];
        let mut lines = Vec::new();
        match page {
            Page::Main => {
                lines.push(title(&words.title));
                let latest = self.saves.iter().any(|save| save.header.is_ok());
                lines.push(button(
                    &words.menu_continue,
                    latest.then_some(Choice::Continue),
                ));
                lines.push(button(&words.menu_shared, Some(Choice::Go(Page::Shared))));
                lines.push(button(&words.menu_network, Some(Choice::Go(Page::Network))));
                let any = !self.saves.is_empty();
                lines.push(button(
                    &words.menu_saves,
                    any.then_some(Choice::Go(Page::Saves)),
                ));
                lines.push(options);
                lines.push(button(&words.quit, Some(Choice::Quit)));
            }
            Page::Shared => {
                lines.push(title(&words.menu_shared));
                lines.push(plain(&fill(
                    &words.menu_map,
                    &[&self.map.name(), &self.map.width(), &self.map.height()],
                )));
                lines.push(input(&words.menu_west, Field::Name(0)));
                lines.push(color(&words.menu_color, 0));
                lines.push(input(&words.menu_east, Field::Name(1)));
                lines.push(color(&words.menu_color, 1));
                lines.extend(rules);
                lines.extend(headphones);
                let fine = names_fine(&settings.names) && settings.names[0] != settings.names[1];
                if !fine {
                    lines.push(Line::Alarm(words.menu_names.clone()));
                }
                lines.push(button(&words.menu_start, fine.then_some(Choice::Start)));
                lines.push(back);
            }
            Page::Saves => {
                lines.push(title(&words.menu_saves));
                for (index, save) in self.saves.iter().enumerate().take(MOST_SAVES) {
                    let when = ago(save.changed, text);
                    lines.push(match &save.header {
                        Ok(header) => {
                            let players = header.players.join(", ");
                            let line = fill(&words.menu_save, &[&header.map, &players, &when]);
                            button(&line, Some(Choice::Open(index)))
                        }
                        Err(error) => button(&fill(&words.menu_save_bad, &[&when, error]), None),
                    });
                }
                lines.push(back);
            }
            Page::Network => {
                lines.push(title(&words.menu_network));
                lines.push(plain(&words.menu_network_note));
                lines.push(input(&words.menu_name, Field::Name(0)));
                let named = names_fine(&settings.names[..1]);
                if !named {
                    lines.push(Line::Alarm(words.refusal_name.clone()));
                }
                let host = named.then_some(Choice::Go(Page::Host));
                lines.push(button(&words.menu_host, host));
                lines.push(input(&words.menu_address, Field::Address));
                let join = named && !settings.address.trim().is_empty();
                lines.push(button(&words.menu_join, join.then_some(Choice::Join)));
                lines.push(back);
            }
            Page::Host => {
                lines.push(title(&words.menu_host));
                lines.push(plain(&words.menu_host_note));
                lines.push(plain(&match &self.guest {
                    Some((guest, true)) => fill(&words.menu_guest_here, &[guest]),
                    Some((guest, false)) => fill(&words.menu_guest_checks, &[guest]),
                    None => words.menu_guest_away.clone(),
                }));
                let side = if settings.host_west {
                    &words.menu_side_west
                } else {
                    &words.menu_side_east
                };
                lines.push(setting(&words.menu_side, side.clone(), Choice::Side));
                lines.push(color(&words.menu_your_color, 0));
                lines.push(color(&words.menu_their_color, 1));
                lines.extend(rules);
                let ready = matches!(self.guest, Some((_, true)));
                let start = ready.then_some(Choice::Start);
                lines.push(button(&words.menu_start, start));
                lines.push(button(&words.menu_back, Some(Choice::Go(Page::Network))));
            }
            Page::Guest => {
                lines.push(title(&words.menu_join));
                lines.push(plain(match self.joined {
                    true => &words.menu_joined,
                    false => &words.menu_joining,
                }));
                lines.push(button(&words.menu_back, Some(Choice::Go(Page::Network))));
            }
            Page::Pause => {
                let shared = self.place == Some(Place::Shared);
                lines.push(title(if shared {
                    &words.menu_paused
                } else {
                    &words.menu_open
                }));
                lines.push(plain(match self.place {
                    Some(Place::Host) => &words.menu_leave_host,
                    Some(Place::Guest) => &words.menu_leave_guest,
                    _ => &words.menu_saved,
                }));
                lines.push(button(&words.go_on, Some(Choice::Resume)));
                if shared {
                    lines.extend(headphones);
                }
                lines.push(options);
                lines.push(button(&words.menu_leave, Some(Choice::Leave)));
                lines.push(button(&words.quit, Some(Choice::Quit)));
            }
            Page::Settings(open) => {
                lines.push(title(&words.menu_settings));
                let tab = |group: Group| {
                    let name = group.name(text).to_owned();
                    (name, Choice::Go(Page::Settings(group)), group == open)
                };
                lines.push(Line::Tabs(Group::ALL.map(tab).into()));
                match open {
                    Group::Player => {
                        lines.push(input(&words.menu_name, Field::Name(0)));
                        lines.push(color(&words.menu_your_color, 0));
                        if !names_fine(&settings.names[..1]) {
                            lines.push(Line::Alarm(words.refusal_name.clone()));
                        }
                        lines.push(plain(&words.menu_player_note));
                    }
                    Group::Display => {
                        lines.push(setting(
                            &words.menu_fullscreen,
                            switch(settings.fullscreen),
                            Choice::Fullscreen,
                        ));
                        lines.push(setting(
                            &words.menu_portraits,
                            switch(settings.portraits),
                            Choice::Portraits,
                        ));
                        lines.push(setting(
                            &words.menu_moving,
                            switch(settings.moving_menu),
                            Choice::MovingMenu,
                        ));
                        lines.push(setting(
                            &words.menu_blur,
                            switch(settings.blur),
                            Choice::Blur,
                        ));
                    }
                    Group::Camera => lines.push(setting(
                        &words.menu_edge,
                        switch(settings.edge_scroll),
                        Choice::EdgeScroll,
                    )),
                    Group::Playback => {
                        lines.push(setting(
                            &words.menu_speed,
                            speed_name(settings.speed, text).to_owned(),
                            Choice::Speed,
                        ));
                        lines.push(plain(&words.menu_speed_note));
                    }
                    Group::Accessibility => {
                        lines.push(setting(
                            &words.menu_text_size,
                            format!("{}%", settings.text_size),
                            Choice::TextSize,
                        ));
                        lines.push(setting(
                            &words.menu_shake,
                            switch(settings.shake),
                            Choice::Shake,
                        ));
                    }
                    Group::Sound => {
                        for channel in Channel::ALL {
                            lines.push(Line::Slider {
                                label: channel_name(channel, text).to_owned(),
                                percent: settings.volume(channel),
                                choice: Choice::Volume(channel),
                            });
                        }
                        lines.push(plain(&words.menu_sound_note));
                        lines.extend(headphones);
                    }
                }
                lines.push(button(&words.menu_back, Some(Choice::Go(self.top()))));
            }
        }
        if let Some(alarm) = &self.alarm {
            lines.insert(1, Line::Alarm(alarm.clone()));
        }
        lines
    }
}

/// The text of a field and its greatest length.
fn value(field: Field, settings: &mut Settings) -> (&mut String, usize) {
    match field {
        Field::Name(which) => (&mut settings.names[which], net::NAME_LENGTH),
        Field::Address => (&mut settings.address, 40),
    }
}

fn person(name: &str, color: Color) -> Person {
    Person {
        name: name.to_owned(),
        color,
    }
}

fn shared_match(settings: &Settings, map: &Map) -> Start {
    let [west, east] = [0, 1].map(|it: usize| person(&settings.names[it], settings.colors[it]));
    let devices = vec![vec![PlayerId(0), PlayerId(1)]];
    begin(settings, map, vec![west, east], devices)
}

fn begin(
    settings: &Settings,
    map: &Map,
    players: Vec<Person>,
    devices: Vec<Vec<PlayerId>>,
) -> Start {
    let lobby = skirmish::Lobby {
        players,
        timer: settings.timer(),
        tick_limit: settings.tick_limit,
        devices,
    };
    skirmish::start(map, lobby).expect("the lobby offers only maps without errors")
}

fn network_match(settings: &Settings, map: &Map, guest: &str) -> Start {
    let host = person(&settings.names[0], settings.colors[0]);
    let guest = person(guest, settings.colors[1]);
    let (players, seats) = match settings.host_west {
        true => ([host, guest], [0, 1]),
        false => ([guest, host], [1, 0]),
    };
    let devices = seats.map(|seat| vec![PlayerId(seat)]).into();
    begin(settings, map, players.into(), devices)
}

pub fn speed_name(speed: Speed, text: &Text) -> &str {
    match speed {
        Speed::Normal => &text.words.speed_normal,
        Speed::Fast => &text.words.speed_fast,
        Speed::Instant => &text.words.speed_instant,
    }
}

fn channel_name(channel: Channel, text: &Text) -> &str {
    let words = &text.words;
    match channel {
        Channel::All => &words.sound_all,
        Channel::Music => &words.sound_music,
        Channel::Environment => &words.sound_environment,
        Channel::Effects => &words.sound_effects,
        Channel::Voices => &words.sound_voices,
        Channel::Alerts => &words.sound_alerts,
        Channel::Menus => &words.sound_menus,
    }
}

fn color_name(color: Color, text: &Text) -> &str {
    match color {
        Color::Blue => &text.words.color_blue,
        Color::Red => &text.words.color_red,
        Color::Green => &text.words.color_green,
        Color::Purple => &text.words.color_purple,
    }
}

fn pace(settings: &Settings, text: &Text) -> String {
    let words = &text.words;
    let name = match settings.pace {
        Pace::Fast => &words.pace_fast,
        Pace::Standard => &words.pace_standard,
        Pace::Slow => &words.pace_slow,
        Pace::Custom => &words.pace_custom,
        Pace::Off => return words.menu_off.clone(),
    };
    let timer = settings.timer().expect("only off has none");
    fill(&words.menu_pace, &[name, &timer.base, &timer.bonus])
}

fn ago(time: SystemTime, text: &Text) -> String {
    let words = &text.words;
    let minutes = time.elapsed().unwrap_or_default().as_secs() / 60;
    match minutes {
        0 => words.ago_now.clone(),
        1..60 => fill(&words.ago_minutes, &[&minutes]),
        60..2880 => fill(&words.ago_hours, &[&(minutes / 60)]),
        _ => fill(&words.ago_days, &[&(minutes / 1440)]),
    }
}

#[cfg(test)]
mod tests {
    use std::{fs, thread, time::Duration};

    use view::message::ToDevice;

    use super::*;

    struct Game {
        menu: Menu,
        settings: Settings,
        desk: Desk,
        link: Link,
        text: Text,
        rig: Rig,
    }

    impl Game {
        fn new(folder: PathBuf) -> Self {
            Self {
                menu: Menu::new(folder, None),
                settings: Settings::default(),
                desk: Desk::default(),
                link: Link::default(),
                text: Text::load(),
                rig: Rig::default(),
            }
        }

        fn choose(&mut self, choice: Choice) {
            // Only what the page offers can be pressed.
            let offered = self.menu.lines(&self.settings, &self.text);
            let fits = offered.iter().any(|line| match line {
                Line::Button(_, it) => *it == Some(choice),
                Line::Tabs(tabs) => tabs.iter().any(|(_, it, _)| *it == choice),
                Line::Setting { choice: it, .. }
                | Line::Slider { choice: it, .. }
                | Line::Input { choice: it, .. } => *it == choice,
                _ => false,
            });
            assert!(fits, "{choice:?} is not on {offered:?}");
            let Self {
                menu,
                settings,
                desk,
                link,
                text,
                ..
            } = self;
            menu.choose(choice, settings, desk, link, text);
        }

        /// Takes messages until the board is covered for the next player.
        fn covered(&mut self) -> Option<PlayerId> {
            for _ in 0..1000 {
                for news in self.link.receive() {
                    let News::Device(message) = news else {
                        panic!("not a network match")
                    };
                    let cover = match &message {
                        ToDevice::Cover { next } => Some(*next),
                        _ => None,
                    };
                    self.desk.receive(message, &self.text, &mut self.rig);
                    if let Some(next) = cover {
                        return next;
                    }
                }
                thread::sleep(Duration::from_millis(2));
            }
            panic!("no cover came")
        }
    }

    #[test]
    fn a_match_starts_pauses_is_left_and_goes_on() {
        let folder = std::env::temp_dir().join(format!("field-general-{}", new_name()));
        let mut game = Game::new(folder.clone());
        game.choose(Choice::Go(Page::Shared));
        game.choose(Choice::Start);
        let first = game.covered().unwrap();
        game.link.send(FromDevice::Ready(first));
        while game.desk.screen.is_none() {
            for news in game.link.receive() {
                let News::Device(message) = news else {
                    panic!()
                };
                game.desk.receive(message, &game.text, &mut game.rig);
            }
        }
        // The pause covers the board, and going on asks the same player again (M5).
        game.menu.open(&mut game.desk, &game.rig, &game.link);
        assert!(game.menu.covers() && game.desk.screen.is_none());
        game.choose(Choice::Resume);
        assert_eq!(game.covered(), Some(first));
        game.menu.open(&mut game.desk, &game.rig, &game.link);
        game.choose(Choice::Leave);
        assert!(game.menu.page == Some(Page::Main) && game.desk.info.is_none());
        game.choose(Choice::Continue);
        assert_eq!(game.covered(), Some(first));
        game.menu.leave(&mut game.desk, &mut game.link, &game.text);
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn settings_open_from_the_menu_and_lead_back() {
        let mut game = Game::new(PathBuf::from("/nowhere"));
        for group in Group::ALL {
            game.choose(Choice::Go(Page::Settings(Group::Player)));
            game.choose(Choice::Go(Page::Settings(group)));
            game.menu.back(&mut game.desk, &mut game.link, &game.text);
            assert_eq!(game.menu.page, Some(Page::Main));
        }
        // During a match they lead back to it, and on one device the board stays covered (M5).
        for (place, covers) in [(Place::Shared, true), (Place::Host, false)] {
            game.menu.place = Some(place);
            game.menu.page = Some(Page::Pause);
            game.choose(Choice::Go(Page::Settings(Group::Player)));
            game.choose(Choice::Go(Page::Settings(Group::Camera)));
            game.choose(Choice::EdgeScroll);
            assert_eq!(game.menu.covers(), covers);
            game.menu.back(&mut game.desk, &mut game.link, &game.text);
            assert_eq!(game.menu.page, Some(Page::Pause));
        }
    }

    #[test]
    fn sliders_stay_within_their_ends() {
        let mut game = Game::new(PathBuf::from("/nowhere"));
        game.choose(Choice::Go(Page::Settings(Group::Player)));
        game.choose(Choice::Go(Page::Settings(Group::Sound)));
        for channel in Channel::ALL {
            let mut louder = |more| {
                let Game {
                    menu,
                    settings,
                    desk,
                    link,
                    text,
                    ..
                } = &mut game;
                menu.choose(Choice::Louder(channel, more), settings, desk, link, text);
                settings.volume(channel)
            };
            assert_eq!(louder(500), 100);
            assert_eq!(louder(-10), 90);
            assert_eq!(louder(-500), 0);
            game.choose(Choice::Volume(channel));
            assert_eq!(game.settings.volume(channel), 10);
        }
    }

    #[test]
    fn colors_and_names_stay_different() {
        let mut game = Game::new(PathBuf::from("/nowhere"));
        game.choose(Choice::Go(Page::Shared));
        for _ in 0..9 {
            game.choose(Choice::Color(0));
            assert_ne!(game.settings.colors[0], game.settings.colors[1]);
        }
        game.choose(Choice::Edit(Field::Name(1)));
        game.menu.erase(&mut game.settings);
        game.menu.write("1\n", &mut game.settings);
        assert_eq!(game.settings.names[1], "Player 1");
        let lines = game.menu.lines(&game.settings, &game.text);
        assert!(lines.contains(&Line::Button(game.text.words.menu_start.clone(), None)));
        // The same with a gamepad.
        game.menu.spell(0, &mut game.settings);
        assert_eq!(game.settings.names[1], "Player 2");
        game.menu.spell(3, &mut game.settings);
        game.menu.spell(1, &mut game.settings);
        assert_eq!(game.settings.names[1], "Player A");
    }
}
