//! The main menu, the lobby, saved matches and the menu during a match (12.44–12.47). A page is a
//! plain list of lines, so it can be tested without a window.

use std::{path::PathBuf, time::SystemTime};

use bevy::prelude::Resource;
use maps::{
    Map, MapId,
    edit::Edit,
    random::{Amount, COUNTS, Choices as Wild, generate},
};
use net::{PORT, Refusal, name_is_fine};
use rules::command::{Command, Handle, Order, PlayerId};
use session::{Entry, Session, Start, library, list, new_name, resume, skirmish};
use view::message::{Color, FromDevice, Person, Timer};

use crate::{
    bench::{Bench, colors},
    camera::Rig,
    desk::Desk,
    help::{self, Topic},
    input::{Action, Device, key},
    link::{Failure, Link, News},
    picture::{Picture, picture},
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
    /// Every map, to open one in the editor.
    Maps,
    /// What can be done with one of the player's own maps.
    MapOf(usize),
    /// The same, asking once more before it is deleted.
    Delete(usize),
    NewMap,
    /// Choices for a random map, for a new one or in the editor.
    Random,
    /// Every map without errors, for the lobby.
    Choose,
    /// The menu of the editor.
    Edit,
    /// Leaving the editor with changes that are not saved.
    Unsaved,
    /// The form for a test match.
    Test,
    /// During a match.
    Pause,
    /// Asks once more before giving up.
    Surrender,
    /// Opened from the main menu or during a match (12.46).
    Settings(Group),
    /// The controls, called up from anywhere.
    Help(Topic),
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
    /// From the controls to where they were called up.
    HelpDone,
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
    /// What every player starts with.
    Money,
    /// How many play on this device.
    Players,
    /// Whether seats are drawn.
    DrawSeats,
    /// Of a random map.
    Seats,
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
    /// Opens a map of the player's own, of the game as a copy, or unsaved work after a crash.
    OpenMap(usize),
    OpenBuiltIn(usize),
    Recover(usize),
    Forget(usize),
    CopyMap(usize),
    DeleteMap(usize),
    CreateMap,
    Wide,
    High,
    Forest,
    Water,
    Hills,
    WithBuildings,
    WithUnits,
    Seed,
    /// Makes a random map from the choices.
    Generate,
    /// From a lobby to the list of maps and back with one.
    PickMap,
    TakeMap(usize),
    KeepMap,
    SaveMap,
    LeaveEditor,
    SaveLeave,
    DropLeave,
    StartTest,
    /// Closes a form over the editor.
    Close,
    /// Closes the menu during a match.
    Resume,
    OfferDraw,
    Surrender,
    /// Ends or leaves the match.
    Leave,
    Quit,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Field {
    Name(usize),
    Address,
    /// The name of a new map or of the one in the editor.
    Map,
    /// The number of a random map.
    Seed,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Line {
    Title(String),
    Text(String),
    /// One step of a guide, from the left.
    Step(String),
    /// Something went wrong or needs care.
    Alarm(String),
    Button(String, Option<Choice>),
    /// What a control does, and how.
    Control {
        does: String,
        how: String,
    },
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
    /// A player's name and color, each with a choice of its own.
    Person {
        label: String,
        name: String,
        editing: bool,
        color: Color,
        choices: [Choice; 2],
    },
    /// A map with its picture.
    Map {
        picture: Picture,
        name: String,
        note: String,
        choice: Option<Choice>,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Place {
    Shared,
    Host,
    Guest,
    /// No match, but the editor.
    Editor,
    /// A test match, with the editor waiting behind it.
    Test,
}

/// One of the player's own maps.
struct Own {
    id: MapId,
    /// The saved map, or why it cannot be opened. `None` if only unsaved work is left.
    map: Option<Result<Map, String>>,
    /// Unsaved work that a crash left behind.
    backup: Option<Map>,
    changed: SystemTime,
}

/// What is typed and chosen for a new map.
#[derive(Clone)]
struct Draft {
    name: String,
    seed: String,
    wild: Wild,
}

#[derive(Resource)]
pub struct Menu {
    pub page: Option<Page>,
    /// What the player last used, for the controls.
    pub device: Device,
    /// The page before the controls. `None` leads back to the game.
    before: Option<Page>,
    pub editing: Option<Field>,
    folder: PathBuf,
    /// Shown on the next page as well, until something else is chosen.
    alarm: Option<String>,
    saves: Vec<Entry>,
    /// The guests in the lobby, and whether their computers have checked the map.
    guests: Vec<(String, bool)>,
    /// As guest: everyone in the lobby.
    people: Vec<String>,
    /// The map for the next match. As guest, the one the host chose.
    map: Map,
    /// As guest: the host has answered.
    joined: bool,
    /// The match that runs behind the menu.
    place: Option<Place>,
    /// Set once the player wants to close the game.
    pub quit: bool,
    /// The map editor, also while a test match runs.
    pub bench: Option<Bench>,
    own: Vec<Own>,
    /// Maps for the lobby, those of the game first, and whether they can be played.
    choices: Vec<(Map, bool)>,
    draft: Draft,
    /// Who gives orders at this device while the menu is open, the number of their next one, and
    /// whether they may offer a draw.
    voice: Option<(PlayerId, u32, bool)>,
    /// Where the camera goes back to after a test match.
    pub rig: Option<Rig>,
}

/// Sides that a press goes through. A map can have any other size in the editor.
const SIDES: [u8; 10] = [12, 16, 20, 24, 32, 40, 48, 56, 64, 96];

const LIMITS: [Option<u32>; 5] = [None, Some(300), Some(480), Some(960), Some(1920)];
/// Low, Standard and High come from the rules, the others are for trying things out.
const FUNDS: [u32; 7] = [800, 1600, 3200, 6400, 0, 200, 400];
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
            guests: Vec::new(),
            people: Vec::new(),
            map: map.unwrap_or_else(maps::crossroads),
            joined: false,
            place: None,
            quit: false,
            bench: None,
            own: Vec::new(),
            choices: Vec::new(),
            draft: Draft {
                name: String::new(),
                seed: seed().to_string(),
                wild: Wild {
                    width: 24,
                    height: 24,
                    forest: Amount::Some,
                    hills: Amount::Some,
                    water: Amount::Some,
                    seats: 2,
                    buildings: true,
                    units: true,
                    seed: 0,
                },
            },
            voice: None,
            rig: None,
            device: Device::Keys,
            before: None,
        };
        menu.look();
        menu
    }

    /// Whether the board must not be seen: always, except in a match on a network, which no menu
    /// stops (M5).
    pub fn covers(&self) -> bool {
        let open = matches!(self.place, Some(Place::Host | Place::Guest | Place::Editor));
        self.page.is_some() && !open
    }

    /// Whether opponents sit at this device (12.56).
    pub fn shared(&self) -> bool {
        self.place == Some(Place::Shared)
    }

    /// The editor, unless a test match is in front of it.
    pub fn editor(&self) -> Option<&Bench> {
        self.bench.as_ref().filter(|_| self.building())
    }

    pub fn building(&self) -> bool {
        self.place == Some(Place::Editor)
    }

    /// Whether the match only tests a map.
    pub fn testing(&self) -> bool {
        self.place == Some(Place::Test)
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

    fn library(&self) -> PathBuf {
        self.folder.join("maps")
    }

    /// Reads all maps from the disk.
    fn look_at_maps(&mut self) {
        let found = match library::list(&self.library()) {
            Ok(found) => found,
            Err(error) => {
                self.alarm = Some(error.to_string());
                Vec::new()
            }
        };
        let own = found.into_iter().map(|entry| Own {
            id: entry.id,
            map: entry.map.map(|map| map.map_err(|error| error.to_string())),
            backup: entry.backup.and_then(Result::ok),
            changed: entry.changed,
        });
        self.own = own.collect();
        let data = skirmish::data();
        let saved = self
            .own
            .iter()
            .filter_map(|own| own.map.as_ref()?.as_ref().ok());
        let all = maps::built_in().into_iter().chain(saved.cloned());
        let all = all.map(|map| {
            let fine = maps::start(&map, &data).is_ok();
            (map, fine)
        });
        self.choices = all.collect();
    }

    fn edit(&mut self, map: Map, is_saved: bool) {
        let bench = Bench::new(map, is_saved, &self.library());
        let mut rig = Rig::default();
        rig.start(None, &bench.board);
        self.draft.name = bench.map().name().into();
        (self.rig, self.bench) = (Some(rig), Some(bench));
        (self.place, self.page) = (Some(Place::Editor), None);
    }

    /// The name typed on the editor's page becomes one step.
    fn take_name(&mut self, text: &Text) {
        if self.building()
            && let Some(bench) = &mut self.bench
            && bench.map().name() != self.draft.name
        {
            bench.edit(&Edit::Rename(self.draft.name.clone()), text);
            self.draft.name = bench.map().name().into();
        }
    }

    fn leave_editor(&mut self) {
        (self.bench, self.place) = (None, None);
        self.look_at_maps();
        self.page = Some(Page::Maps);
    }

    /// Opens the form for a test match.
    pub fn ask_test(&mut self) {
        self.page = Some(Page::Test);
    }

    /// The game closes. Unsaved work is there again next time.
    pub fn back_up(&self) {
        if let Some(bench) = &self.bench {
            bench.back_up();
        }
    }

    /// Opens the menu during a match. It stops a match on one device only.
    pub fn open(&mut self, desk: &mut Desk, rig: &Rig, link: &Link) {
        if self.place.is_none() || self.page.is_some() {
            return;
        }
        self.page = Some(self.top());
        let known = desk.screen.as_ref().map(|screen| &screen.known);
        let known = known.filter(|known| known.outcome.is_none());
        self.voice = known.map(|known| (known.you, known.next_command, known.draw.may_offer));
        if matches!(self.place, Some(Place::Shared | Place::Test)) {
            desk.pause(rig);
            link.send(FromDevice::Menu(true));
        }
    }

    fn close(&mut self, link: &Link) {
        self.page = None;
        if matches!(self.place, Some(Place::Shared | Place::Test)) {
            link.send(FromDevice::Menu(false));
        }
    }

    /// Closes the menu and sends an order that needs no turn.
    fn say(&mut self, order: Order<Handle>, link: &Link) {
        // Closing covers a shared screen until its player is ready, so the order goes first.
        if let Some((player, number, _)) = self.voice.take() {
            link.send(FromDevice::Order(Command {
                player,
                number,
                order,
            }));
        }
        self.close(link);
    }

    /// Shows the controls that fit what the player does now.
    pub fn help(&mut self, desk: &mut Desk, rig: &Rig, link: &Link) {
        match self.page {
            Some(Page::Help(_)) => return self.help_done(link),
            // A lobby on the network goes on by itself and must stay on the screen.
            Some(Page::Host | Page::Guest) => return,
            before => self.before = before,
        }
        if self.page.is_none() {
            self.open(desk, rig, link);
            if self.page.is_none() {
                return;
            }
        }
        let topic = match (self.building(), self.place, self.before) {
            (true, _, None) => Topic::Editor,
            (_, Some(_), None) => Topic::Match,
            _ => Topic::Menus,
        };
        (self.page, self.editing) = (Some(Page::Help(topic)), None);
    }

    fn help_done(&mut self, link: &Link) {
        match self.before.take() {
            Some(page) => self.page = Some(page),
            None => self.close(link),
        }
    }

    /// Steps back one level.
    pub fn back(&mut self, desk: &mut Desk, link: &mut Link, text: &Text) {
        if self.editing.take().is_some() {
            return;
        }
        self.take_name(text);
        match self.page {
            None | Some(Page::Main) => {}
            Some(Page::Pause | Page::Edit | Page::Test) => self.close(link),
            Some(Page::Help(_)) => self.help_done(link),
            Some(Page::Choose) => self.page = Some(self.lobby(link)),
            Some(Page::MapOf(_) | Page::NewMap) => self.page = Some(Page::Maps),
            Some(Page::Delete(index)) => self.page = Some(Page::MapOf(index)),
            Some(Page::Random) if !self.building() => self.page = Some(Page::NewMap),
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

    /// The lobby that is open.
    fn lobby(&self, link: &Link) -> Page {
        match link.is_open() {
            true => Page::Host,
            false => Page::Shared,
        }
    }

    /// Where a page leads back to.
    fn top(&self) -> Page {
        match self.place {
            Some(Place::Editor) => Page::Edit,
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
        if self.testing() {
            // Back to the map as it was, with all its steps.
            (self.place, self.page, self.alarm) = (Some(Place::Editor), None, None);
            self.rig = self.bench.as_mut().and_then(|bench| bench.rig.take());
            return;
        }
        (self.place, self.joined) = (None, false);
        self.guests.clear();
        self.people.clear();
        self.page = Some(Page::Main);
        self.look();
    }

    /// The first message of a network match closes the lobby.
    pub fn begun(&mut self) {
        self.place = match self.page {
            Some(Page::Host) => Some(Place::Host),
            Some(Page::Guest) => Some(Place::Guest),
            // The host may still be choosing a map when the guest's answer comes in.
            _ => return,
        };
        self.page = None;
    }

    pub fn news(&mut self, news: News, desk: &mut Desk, link: &mut Link, text: &Text) {
        let words = &text.words;
        match news {
            News::Device(_) => {}
            News::Guests(guests) => self.guests = guests,
            News::People(people) => self.people = people,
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
        self.take_name(text);
        match choice {
            Choice::Go(Page::Host) => {
                self.page = Some(Page::Host);
                link.host(PORT, settings.names[0].clone(), self.map.clone());
            }
            Choice::Go(page) => {
                if self.page == Some(Page::Host) || self.page == Some(Page::Guest) {
                    self.leave(desk, link, text);
                }
                match page {
                    Page::Help(_) if !matches!(self.page, Some(Page::Help(_))) => {
                        self.before = self.page;
                    }
                    Page::Main | Page::Saves => self.look(),
                    Page::Maps => self.look_at_maps(),
                    Page::NewMap => self.draft.name = text.words.menu_map_name_new.clone(),
                    _ => {}
                }
                self.page = Some(page);
            }
            Choice::HelpDone => self.help_done(link),
            Choice::Continue => {
                if let Some(index) = self.saves.iter().position(|save| save.header.is_ok()) {
                    self.resume(index, link, text);
                }
            }
            Choice::Open(index) => self.resume(index, link, text),
            Choice::Start if self.page == Some(Page::Host) => {
                if self.can_start() {
                    let guests = self.guests.iter().map(|(name, _)| name.as_str());
                    link.start(network_match(
                        settings,
                        &self.map,
                        &guests.collect::<Vec<_>>(),
                    ));
                }
            }
            Choice::Start => {
                let mut session = Session::start(shared_match(
                    settings,
                    &self.map,
                    playing(settings, &self.map),
                ))
                .expect("a checked map");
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
                let players = match self.page {
                    Some(Page::Host) => self.guests.len() + 1,
                    _ => playing(settings, &self.map),
                };
                settings.next_color(which, players);
            }
            Choice::Pace => settings.pace = settings.pace.next(),
            Choice::Base => settings.custom.base = after(&BASES, settings.custom.base),
            Choice::Bonus => settings.custom.bonus = after(&BONUSES, settings.custom.bonus),
            Choice::TickLimit => settings.tick_limit = after(&LIMITS, settings.tick_limit),
            Choice::Money => settings.money = after(&FUNDS, settings.money),
            Choice::Players => {
                let now = playing(settings, &self.map);
                let most = usize::from(self.map.seats());
                settings.players = if now < most { now + 1 } else { 2 };
            }
            Choice::DrawSeats => settings.draw_seats ^= true,
            Choice::Seats => self.draft.wild.seats = after(&COUNTS, self.draft.wild.seats),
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
            Choice::OpenMap(index) => {
                if let Some(Some(Ok(map))) = self.own.get(index).map(|own| &own.map) {
                    self.edit(map.clone(), true);
                }
            }
            Choice::Recover(index) => {
                if let Some(map) = self.own.get(index).and_then(|own| own.backup.clone()) {
                    self.edit(map, false);
                }
            }
            Choice::OpenBuiltIn(index) => {
                if let Some(map) = maps::built_in().get(index) {
                    self.copy(map, settings, text);
                }
            }
            Choice::CopyMap(index) => {
                if let Some(Some(Ok(map))) = self.own.get(index).map(|own| &own.map) {
                    self.copy(&map.clone(), settings, text);
                }
            }
            Choice::Forget(index) => self.remove(index, library::drop_backup, text),
            Choice::DeleteMap(index) => self.remove(index, library::delete, text),
            Choice::CreateMap => {
                if let Some(map) = self.blank(settings) {
                    self.edit(map, false);
                }
            }
            Choice::Wide => self.draft.wild.width = after(&SIDES, self.draft.wild.width),
            Choice::High => self.draft.wild.height = after(&SIDES, self.draft.wild.height),
            Choice::Forest => self.draft.wild.forest = after(&Amount::ALL, self.draft.wild.forest),
            Choice::Water => self.draft.wild.water = after(&Amount::ALL, self.draft.wild.water),
            Choice::Hills => self.draft.wild.hills = after(&Amount::ALL, self.draft.wild.hills),
            Choice::WithBuildings => self.draft.wild.buildings ^= true,
            Choice::WithUnits => self.draft.wild.units ^= true,
            Choice::Seed => self.draft.seed = seed().to_string(),
            Choice::Generate => {
                let seed_typed = self.draft.seed.parse().unwrap_or(0);
                let wild = Wild {
                    seed: seed_typed,
                    ..self.draft.wild
                };
                let editing = self.building();
                let base = match self.editor() {
                    Some(bench) => Some(bench.map().clone()),
                    None => self.blank(settings),
                };
                let made = base.and_then(|base| generate(&base, &wild, &skirmish::data()));
                match made {
                    None => self.alarm = Some(text.words.menu_random_none.clone()),
                    Some(map) if editing => {
                        let bench = self.bench.as_mut().expect("the editor is open");
                        bench.edit(&Edit::Replace(map), text);
                        let mut rig = Rig::default();
                        rig.start(None, &bench.board);
                        (self.rig, self.page) = (Some(rig), None);
                    }
                    Some(map) => self.edit(map, false),
                }
                // Another press gives another map.
                self.draft.seed = seed().to_string();
            }
            Choice::PickMap => {
                self.look_at_maps();
                self.page = Some(Page::Choose);
            }
            Choice::KeepMap => self.page = Some(self.lobby(link)),
            Choice::TakeMap(index) => {
                if let Some((map, true)) = self.choices.get(index) {
                    self.map = map.clone();
                    if link.is_open() {
                        link.change_map(map.clone());
                    }
                    self.page = Some(self.lobby(link));
                }
            }
            Choice::SaveMap | Choice::SaveLeave => {
                let Some(bench) = &mut self.bench else {
                    return;
                };
                bench.save(text);
                if !bench.editor.is_saved() {
                    self.alarm = bench.said().map(str::to_owned);
                } else if choice == Choice::SaveLeave {
                    self.leave_editor();
                } else {
                    self.page = None;
                }
            }
            Choice::LeaveEditor => {
                let saved = |bench: &Bench| bench.editor.is_saved();
                match self.bench.as_ref().is_some_and(saved) {
                    true => self.leave_editor(),
                    false => self.page = Some(Page::Unsaved),
                }
            }
            Choice::DropLeave => {
                if let Some(bench) = &self.bench {
                    bench.drop_backup();
                }
                self.leave_editor();
            }
            Choice::StartTest => {
                let Some(bench) = &self.bench else {
                    return;
                };
                let start = Session::start(test_match(settings, bench.map()));
                link.play(start.expect("the form opens only for a map without errors"));
                (self.place, self.page) = (Some(Place::Test), None);
            }
            Choice::Resume | Choice::Close => self.close(link),
            Choice::OfferDraw => self.say(Order::OfferDraw, link),
            Choice::Surrender => self.say(Order::Surrender, link),
            Choice::Leave => self.leave(desk, link, text),
            Choice::Quit => {
                self.leave(desk, link, text);
                if let Some(bench) = self.bench.as_ref().filter(|it| !it.editor.is_saved()) {
                    bench.back_up();
                    self.page = Some(Page::Unsaved);
                    return;
                }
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

    /// Plains with the drafted name and size.
    fn blank(&mut self, settings: &Settings) -> Option<Map> {
        let id = MapId::parse(&new_name()).expect("sixteen letters and digits");
        let maker = maps::clean(&settings.names[0], "Player");
        let Wild { width, height, .. } = self.draft.wild;
        Map::new(id, &self.draft.name, &maker, width, height)
    }

    fn copy(&mut self, map: &Map, settings: &Settings, text: &Text) {
        let id = MapId::parse(&new_name()).expect("sixteen letters and digits");
        let maker = maps::clean(&settings.names[0], "Player");
        let name = fill(&text.words.menu_copy_name, &[&map.name()]);
        let name = maps::clean(&name, map.name());
        if let Some(map) = map.copy(id, &name, &maker) {
            self.edit(map, false);
        }
    }

    fn remove(
        &mut self,
        index: usize,
        how: impl Fn(&std::path::Path, &MapId) -> std::io::Result<()>,
        text: &Text,
    ) {
        let Some(own) = self.own.get(index) else {
            return;
        };
        let done = how(&self.library(), &own.id);
        self.look_at_maps();
        self.page = Some(Page::Maps);
        if let Err(error) = done {
            self.alarm = Some(fill(&text.words.menu_map_failed, &[&error]));
        }
    }

    /// Adds typed text to the field being edited.
    pub fn write(&mut self, typed: &str, settings: &mut Settings) {
        let Some(field) = self.editing else {
            return;
        };
        let (value, most) = value(field, settings, &mut self.draft);
        let fits = |letter: &char| match field {
            Field::Seed => letter.is_ascii_digit(),
            _ => !letter.is_control(),
        };
        for letter in typed.chars().filter(fits) {
            if value.chars().count() < most {
                value.push(letter);
            }
        }
    }

    pub fn erase(&mut self, settings: &mut Settings) {
        if let Some(field) = self.editing {
            value(field, settings, &mut self.draft).0.pop();
        }
    }

    /// Editing without a keyboard: up and down change the last letter, right adds one and left
    /// takes one away.
    pub fn spell(&mut self, way: i32, settings: &mut Settings) {
        let Some(field) = self.editing else {
            return;
        };
        let letters = match field {
            Field::Name(_) | Field::Map => LETTERS,
            Field::Address => DIGITS,
            Field::Seed => " 0123456789",
        };
        let (value, most) = value(field, settings, &mut self.draft);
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
            let (mut copy, mut name) = (settings.clone(), self.draft.clone());
            Line::Input {
                label: label.to_owned(),
                value: value(field, &mut copy, &mut name).0.clone(),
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
        let person_line = |label: String, player: usize| {
            let field = Field::Name(player);
            Line::Person {
                label,
                name: settings.names[player].clone(),
                editing: self.editing == Some(field),
                color: settings.colors[player],
                choices: [Choice::Edit(field), Choice::Color(player)],
            }
        };
        let drawn = match settings.draw_seats {
            true => &words.menu_seats_drawn,
            false => &words.menu_seats_in_order,
        };
        let draw_seats = setting(&words.menu_seats, drawn.clone(), Choice::DrawSeats);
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
        let funds = match settings.money {
            400 => fill(&words.menu_money_low, &[&400]),
            800 => fill(&words.menu_money_standard, &[&800]),
            1600 => fill(&words.menu_money_high, &[&1600]),
            other => other.to_string(),
        };
        rules.push(setting(&words.menu_money, funds, Choice::Money));
        let switch = |on: bool| if on { &words.menu_on } else { &words.menu_off }.clone();
        let options = button(
            &words.menu_settings,
            Some(Choice::Go(Page::Settings(Group::Player))),
        );
        let topic = match self.place {
            Some(Place::Editor) => Topic::Editor,
            Some(_) => Topic::Match,
            None => Topic::Menus,
        };
        let controls = button(&words.help, Some(Choice::Go(Page::Help(topic))));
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
                lines.push(button(&words.menu_editor, Some(Choice::Go(Page::Maps))));
                lines.push(controls);
                lines.push(options);
                lines.push(button(&words.quit, Some(Choice::Quit)));
            }
            Page::Maps => {
                lines.push(title(&words.menu_editor));
                lines.push(button(&words.menu_new_map, Some(Choice::Go(Page::NewMap))));
                lines.push(plain(match self.own.is_empty() {
                    true => &words.menu_no_maps,
                    false => &words.menu_own_maps,
                }));
                for (index, own) in self.own.iter().enumerate() {
                    let go = Some(Choice::Go(Page::MapOf(index)));
                    lines.push(self.own_line(own, go, text));
                }
                lines.push(plain(&words.menu_built_in));
                for (index, map) in maps::built_in().iter().enumerate() {
                    let choice = Some(Choice::OpenBuiltIn(index));
                    let note = format!("{}. {}", map_size(map, text), words.menu_copy_open);
                    lines.push(map_line(map, note, choice, &colors()));
                }
                lines.push(back);
            }
            Page::MapOf(index) | Page::Delete(index) => {
                let Some(own) = self.own.get(index) else {
                    return Vec::new();
                };
                let fine = matches!(own.map, Some(Ok(_)));
                let name = match (&own.map, &own.backup) {
                    (Some(Ok(map)), _) | (_, Some(map)) => map.name(),
                    _ => &words.menu_map,
                };
                lines.push(title(name));
                lines.push(self.own_line(own, None, text));
                if page == Page::Delete(index) {
                    lines.push(Line::Alarm(words.menu_delete_sure.clone()));
                    lines.push(button(
                        &words.menu_back,
                        Some(Choice::Go(Page::MapOf(index))),
                    ));
                    lines.push(button(
                        &words.menu_delete_yes,
                        Some(Choice::DeleteMap(index)),
                    ));
                } else {
                    if own.backup.is_some() {
                        let when = ago(own.changed, text);
                        lines.push(Line::Alarm(fill(&words.menu_recovered, &[&when])));
                        lines.push(button(&words.menu_recover, Some(Choice::Recover(index))));
                        lines.push(button(&words.menu_forget, Some(Choice::Forget(index))));
                    }
                    let open = fine.then_some(Choice::OpenMap(index));
                    lines.push(button(&words.menu_open_map, open));
                    let copy = fine.then_some(Choice::CopyMap(index));
                    lines.push(button(&words.menu_copy_map, copy));
                    lines.push(button(
                        &words.menu_delete_map,
                        Some(Choice::Go(Page::Delete(index))),
                    ));
                    lines.push(button(&words.menu_back, Some(Choice::Go(Page::Maps))));
                }
            }
            Page::NewMap | Page::Random => {
                let wild = &self.draft.wild;
                let random = page == Page::Random;
                lines.push(title(match random {
                    true => &words.menu_random,
                    false => &words.menu_new_map,
                }));
                let named = maps::text_is_fine(&self.draft.name);
                if !random {
                    lines.push(input(&words.menu_map_name, Field::Map));
                    if !named {
                        lines.push(Line::Alarm(words.edit_name.clone()));
                    }
                }
                let tiles = |side: u8| fill(&words.menu_tiles, &[&side]);
                lines.push(setting(&words.menu_wide, tiles(wild.width), Choice::Wide));
                lines.push(setting(&words.menu_high, tiles(wild.height), Choice::High));
                if random {
                    let amount = |amount: Amount| match amount {
                        Amount::None => words.amount_none.clone(),
                        Amount::Little => words.amount_little.clone(),
                        Amount::Some => words.amount_some.clone(),
                        Amount::Much => words.amount_much.clone(),
                    };
                    lines.push(setting(
                        &words.menu_seats,
                        wild.seats.to_string(),
                        Choice::Seats,
                    ));
                    lines.push(setting(
                        &words.menu_forest,
                        amount(wild.forest),
                        Choice::Forest,
                    ));
                    lines.push(setting(
                        &words.menu_hills,
                        amount(wild.hills),
                        Choice::Hills,
                    ));
                    lines.push(setting(
                        &words.menu_water,
                        amount(wild.water),
                        Choice::Water,
                    ));
                    lines.push(setting(
                        &words.menu_with_buildings,
                        switch(wild.buildings),
                        Choice::WithBuildings,
                    ));
                    lines.push(setting(
                        &words.menu_with_units,
                        switch(wild.units),
                        Choice::WithUnits,
                    ));
                    lines.push(input(&words.menu_seed, Field::Seed));
                    lines.push(button(&words.menu_other_seed, Some(Choice::Seed)));
                    lines.push(plain(match self.building() {
                        true => &words.menu_random_replaces,
                        false => &words.menu_random_note,
                    }));
                    lines.push(button(&words.menu_generate, Some(Choice::Generate)));
                    let to = match self.building() {
                        true => Page::Edit,
                        false => Page::NewMap,
                    };
                    lines.push(button(&words.menu_back, Some(Choice::Go(to))));
                } else {
                    lines.push(button(
                        &words.menu_create,
                        named.then_some(Choice::CreateMap),
                    ));
                    lines.push(button(
                        &words.menu_random,
                        named.then_some(Choice::Go(Page::Random)),
                    ));
                    lines.push(button(&words.menu_back, Some(Choice::Go(Page::Maps))));
                }
            }
            Page::Choose => {
                lines.push(title(&words.menu_choose_map));
                for (index, (map, fine)) in self.choices.iter().enumerate() {
                    let note = match fine {
                        true => map_size(map, text),
                        false => words.menu_map_errors.clone(),
                    };
                    let choice = fine.then_some(Choice::TakeMap(index));
                    lines.push(map_line(map, note, choice, &colors()));
                }
                lines.push(button(&words.menu_back, Some(Choice::KeepMap)));
            }
            Page::Edit => {
                let bench = self.bench.as_ref();
                let saved = bench.is_some_and(|bench| bench.editor.is_saved());
                lines.push(title(&words.menu_editing));
                lines.push(input(&words.menu_map_name, Field::Map));
                if !maps::text_is_fine(&self.draft.name) {
                    lines.push(Line::Alarm(words.edit_name.clone()));
                }
                lines.push(button(&words.menu_go_on_editing, Some(Choice::Resume)));
                lines.push(button(
                    &words.menu_save_map,
                    (!saved).then_some(Choice::SaveMap),
                ));
                lines.push(button(&words.menu_random, Some(Choice::Go(Page::Random))));
                lines.push(controls);
                lines.push(options);
                lines.push(button(&words.menu_leave_editor, Some(Choice::LeaveEditor)));
            }
            Page::Unsaved => {
                lines.push(title(&words.menu_leave_editor));
                lines.push(plain(&words.menu_unsaved));
                lines.push(button(&words.menu_save_leave, Some(Choice::SaveLeave)));
                lines.push(button(&words.menu_drop_leave, Some(Choice::DropLeave)));
                lines.push(button(&words.menu_back, Some(Choice::Go(Page::Edit))));
            }
            Page::Test => {
                lines.push(title(&words.menu_test));
                lines.push(plain(&words.menu_test_note));
                lines.extend(rules);
                lines.push(button(&words.menu_test_start, Some(Choice::StartTest)));
                lines.push(button(&words.menu_back, Some(Choice::Close)));
            }
            Page::Shared => {
                lines.push(title(&words.menu_shared));
                let count = playing(settings, &self.map);
                lines.push(self.lobby_map(settings, count, text));
                let most = self.map.seats();
                if most > 2 {
                    let value = fill(&words.menu_players_of, &[&count, &most]);
                    lines.push(setting(&words.menu_players, value, Choice::Players));
                }
                for player in 0..count {
                    let label = fill(&words.menu_player, &[&(player + 1)]);
                    lines.push(person_line(label, player));
                }
                lines.push(draw_seats);
                lines.extend(rules);
                lines.extend(headphones);
                let names = &settings.names[..count];
                let twice = |name: &String| names.iter().filter(|it| *it == name).count() > 1;
                let fine = names_fine(names) && !names.iter().any(twice);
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
                let count = self.guests.len() + 1;
                lines.push(self.lobby_map(settings, count, text));
                let most = self.map.seats();
                lines.push(plain(&fill(&words.menu_people_of, &[&count, &most])));
                lines.push(color(&settings.names[0], 0));
                for (place, (name, fine)) in self.guests.iter().enumerate() {
                    let label = match fine {
                        true => name.clone(),
                        false => fill(&words.menu_guest_checks, &[name]),
                    };
                    lines.push(color(&label, place + 1));
                }
                if count > usize::from(most) {
                    lines.push(Line::Alarm(words.menu_too_many.clone()));
                }
                lines.push(draw_seats);
                lines.extend(rules);
                let start = self.can_start().then_some(Choice::Start);
                lines.push(button(&words.menu_start, start));
                lines.push(button(&words.menu_back, Some(Choice::Go(Page::Network))));
            }
            Page::Guest => {
                lines.push(title(&words.menu_join));
                lines.push(plain(match self.joined {
                    true => &words.menu_joined,
                    false => &words.menu_joining,
                }));
                if !self.people.is_empty() {
                    let names = self.people.join(", ");
                    lines.push(plain(&fill(&words.menu_people, &[&names])));
                }
                lines.push(button(&words.menu_back, Some(Choice::Go(Page::Network))));
            }
            Page::Pause => {
                let testing = self.testing();
                let shared = self.place == Some(Place::Shared) || testing;
                lines.push(title(if shared {
                    &words.menu_paused
                } else {
                    &words.menu_open
                }));
                lines.push(plain(match self.place {
                    Some(Place::Host) => &words.menu_leave_host,
                    Some(Place::Guest) => &words.menu_leave_guest,
                    Some(Place::Test) => &words.menu_test_open,
                    _ => &words.menu_saved,
                }));
                lines.push(button(&words.go_on, Some(Choice::Resume)));
                if let Some((_, _, may_offer)) = self.voice {
                    let offer = may_offer.then_some(Choice::OfferDraw);
                    lines.push(button(&words.menu_offer_draw, offer));
                    let give_up = Some(Choice::Go(Page::Surrender));
                    lines.push(button(&words.menu_surrender, give_up));
                }
                if shared && !testing {
                    lines.extend(headphones);
                }
                lines.push(controls);
                lines.push(options);
                lines.push(button(
                    match testing {
                        true => &words.menu_test_leave,
                        false => &words.menu_leave,
                    },
                    Some(Choice::Leave),
                ));
                lines.push(button(&words.quit, Some(Choice::Quit)));
            }
            Page::Surrender => {
                lines.push(title(&words.menu_surrender));
                lines.push(plain(&words.menu_surrender_note));
                // The first button is chosen already, so it is the harmless one.
                lines.push(button(&words.menu_back, Some(Choice::Go(Page::Pause))));
                lines.push(button(&words.menu_surrender_yes, Some(Choice::Surrender)));
            }
            Page::Help(open) => {
                lines.push(title(&words.help));
                let tab = |topic: Topic| {
                    let name = topic.name(text).to_owned();
                    (name, Choice::Go(Page::Help(topic)), topic == open)
                };
                lines.push(Line::Tabs(Topic::ALL.map(tab).into()));
                lines.extend(help::lines(open, self.device, text));
                lines.push(button(&words.menu_back, Some(Choice::HelpDone)));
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
        // Without a keyboard nobody would guess how to write.
        let field = lines.iter().position(|line| {
            matches!(
                line,
                Line::Input { editing: true, .. } | Line::Person { editing: true, .. }
            )
        });
        if let Some(place) = field.filter(|_| self.device.is_pad()) {
            let done = key(Action::Confirm, self.device).unwrap_or_default();
            let how = fill(&words.help_spell, &[&done]);
            let does = words.help_type.clone();
            lines.insert(place + 1, Line::Control { does, how });
        }
        if let Some(alarm) = &self.alarm {
            lines.insert(1, Line::Alarm(alarm.clone()));
        }
        lines
    }

    /// Whether everyone in the lobby has a seat and has checked the map.
    fn can_start(&self) -> bool {
        let room = 1..usize::from(self.map.seats());
        room.contains(&self.guests.len()) && self.guests.iter().all(|(_, fine)| *fine)
    }

    /// Seats that stay empty are grey, unless they are still to be drawn.
    fn lobby_map(&self, settings: &Settings, players: usize, text: &Text) -> Line {
        let words = &text.words;
        let sides = match settings.draw_seats {
            true => &settings.colors[..],
            false => &settings.colors[..players.min(self.map.seats().into())],
        };
        let note = format!("{}. {}", map_size(&self.map, text), words.menu_change_map);
        map_line(&self.map, note, Some(Choice::PickMap), sides)
    }

    fn own_line(&self, own: &Own, choice: Option<Choice>, text: &Text) -> Line {
        let words = &text.words;
        let when = ago(own.changed, text);
        match (&own.map, &own.backup) {
            (Some(Ok(map)), backup) => {
                let mut note = map_size(map, text);
                let version = fill(&words.menu_map_version, &[&map.version(), &when]);
                note = format!("{note}, {version}");
                if backup.is_some() {
                    note = fill(&words.menu_recovered, &[&when]);
                }
                map_line(map, note, choice, &colors())
            }
            (None, Some(map)) => {
                let note = fill(&words.menu_recovered, &[&when]);
                map_line(map, note, choice, &colors())
            }
            (Some(Err(error)), _) => Line::Button(fill(&words.menu_map_bad, &[error]), choice),
            (None, None) => Line::Button(fill(&words.menu_map_bad, &[&when]), choice),
        }
    }
}

/// For a random map, so its number is easy to read and to tell somebody.
fn seed() -> u32 {
    let [a, b, c, d, ..] = session::new_seed();
    u32::from_le_bytes([a, b, c, d]) % 1_000_000
}

fn map_size(map: &Map, text: &Text) -> String {
    let maker = map.maker();
    fill(
        &text.words.menu_map_line,
        &[&map.width(), &map.height(), &map.seats(), &maker],
    )
}

fn map_line(map: &Map, note: String, choice: Option<Choice>, sides: &[Color]) -> Line {
    Line::Map {
        picture: picture(map, sides),
        name: map.name().into(),
        note,
        choice,
    }
}

/// The text of a field and its greatest length.
fn value<'a>(
    field: Field,
    settings: &'a mut Settings,
    draft: &'a mut Draft,
) -> (&'a mut String, usize) {
    match field {
        Field::Map => (&mut draft.name, maps::NAME_LENGTH),
        // Nine digits always fit the number.
        Field::Seed => (&mut draft.seed, 9),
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

/// How many play on this device: never more than the map has seats.
fn playing(settings: &Settings, map: &Map) -> usize {
    settings.players.clamp(2, map.seats().into())
}

/// The seat of each player (10.16). Drawn ones are fair where the map allows it.
fn seating(settings: &Settings, map: &Map, players: usize) -> Vec<u8> {
    /// Draws until uneven seats are taken.
    const DRAWS: u32 = 60;
    let all: Vec<u8> = (0..map.seats()).collect();
    if !settings.draw_seats {
        return all[..players].into();
    }
    let data = skirmish::data();
    let mut last = Vec::new();
    for _ in 0..DRAWS {
        let mut left = all.clone();
        let seed = session::new_seed();
        let draw = seed.as_chunks().0.iter().take(players).map(|part| {
            let number = u32::from_le_bytes(*part);
            left.swap_remove(number as usize % left.len())
        });
        last = draw.collect();
        let found = maps::check(&map.with_players(&last), &data);
        if !found.iter().any(|it| it.what == maps::What::Uneven) {
            break;
        }
    }
    last
}

/// A match of these people, each on the device with this number.
fn seated(settings: &Settings, map: &Map, people: Vec<(Person, usize)>) -> Start {
    let mut seats = seating(settings, map, people.len()).into_iter().zip(people);
    let mut seats: Vec<(u8, (Person, usize))> = seats.by_ref().collect();
    // The match counts its players in the order of the map's seats.
    seats.sort_by_key(|(seat, _)| *seat);
    let order: Vec<u8> = seats.iter().map(|(seat, _)| *seat).collect();
    let count = seats.iter().map(|(_, (_, device))| device + 1).max();
    let mut devices = vec![Vec::new(); count.unwrap_or(0)];
    let mut players = Vec::new();
    for (place, (_, (person, device))) in seats.into_iter().enumerate() {
        devices[device].push(PlayerId(place as u8));
        players.push(person);
    }
    begin(settings, &map.with_players(&order), players, devices)
}

fn shared_match(settings: &Settings, map: &Map, players: usize) -> Start {
    let people = settings.names.iter().zip(&settings.colors).take(players);
    let people = people.map(|(name, &color)| (person(name, color), 0));
    seated(settings, map, people.collect())
}

/// Every seat of the map in its place.
fn test_match(settings: &Settings, map: &Map) -> Start {
    let settings = Settings {
        draw_seats: false,
        ..settings.clone()
    };
    shared_match(&settings, map, map.seats().into())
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
        money: settings.money,
        devices,
    };
    skirmish::start(map, lobby).expect("the lobby offers only maps without errors")
}

/// Each on their own computer, the host first.
fn network_match(settings: &Settings, map: &Map, guests: &[&str]) -> Start {
    let names = [settings.names[0].as_str()].into_iter();
    let people = names.chain(guests.iter().copied()).zip(&settings.colors);
    let people = people.enumerate();
    let people = people.map(|(device, (name, &color))| (person(name, color), device));
    seated(settings, map, people.collect())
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
        Color::Orange => &text.words.color_orange,
        Color::Yellow => &text.words.color_yellow,
        Color::Pink => &text.words.color_pink,
        Color::Black => &text.words.color_black,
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
                Line::Person { choices, .. } => choices.contains(&choice),
                Line::Map { choice: it, .. } => *it == Some(choice),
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
    fn the_controls_open_anywhere_and_lead_back() {
        let folder = std::env::temp_dir().join(format!("field-general-{}", new_name()));
        let mut game = Game::new(folder.clone());
        let call = |game: &mut Game| {
            let Game {
                menu,
                desk,
                rig,
                link,
                ..
            } = game;
            menu.help(desk, rig, link);
            menu.page
        };
        // From a page and back to it, also by the button and after another tab.
        game.choose(Choice::Go(Page::Maps));
        assert_eq!(call(&mut game), Some(Page::Help(Topic::Menus)));
        game.choose(Choice::Go(Page::Help(Topic::Match)));
        game.choose(Choice::HelpDone);
        assert_eq!(game.menu.page, Some(Page::Maps));
        // From the editor, which goes on afterwards.
        game.choose(Choice::Go(Page::NewMap));
        game.choose(Choice::CreateMap);
        assert_eq!(game.menu.page, None);
        assert_eq!(call(&mut game), Some(Page::Help(Topic::Editor)));
        assert_eq!(call(&mut game), None);
        assert!(game.menu.building());
        // During a match the board is covered, and the same player is asked again (M5).
        let mut game = Game::new(folder.clone());
        game.choose(Choice::Go(Page::Shared));
        game.choose(Choice::Start);
        let first = game.covered();
        // Before anyone is ready the cover simply stays.
        assert_eq!(call(&mut game), Some(Page::Help(Topic::Match)));
        game.choose(Choice::HelpDone);
        assert_eq!((game.menu.page, game.desk.cover), (None, Some(first)));
        game.link.send(FromDevice::Ready(first.unwrap()));
        while game.desk.screen.is_none() {
            for news in game.link.receive() {
                let News::Device(message) = news else {
                    panic!()
                };
                game.desk.receive(message, &game.text, &mut game.rig);
            }
        }
        assert_eq!(call(&mut game), Some(Page::Help(Topic::Match)));
        assert!(game.menu.covers() && game.desk.screen.is_none());
        game.choose(Choice::HelpDone);
        assert_eq!((game.menu.page, game.covered()), (None, first));
        std::fs::remove_dir_all(folder).unwrap();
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

    #[test]
    fn a_map_says_how_many_can_play_and_fewer_may() {
        let mut game = Game::new(PathBuf::from("/nowhere"));
        let wild = Wild {
            seats: 8,
            width: 48,
            height: 48,
            seed: 3,
            ..game.menu.draft.wild
        };
        let map = generate(&maps::crossroads(), &wild, &skirmish::data()).unwrap();
        game.choose(Choice::Go(Page::Shared));
        let offers = |game: &Game, choice| {
            let lines = game.menu.lines(&game.settings, &game.text);
            let mut settings = lines.iter();
            settings.any(|line| matches!(line, Line::Setting { choice: it, .. } if *it == choice))
        };
        // Two seats leave nothing to choose.
        assert!(!offers(&game, Choice::Players));
        game.menu.map = map.clone();
        for players in 2..=8 {
            assert_eq!(playing(&game.settings, &map), players);
            for drawn in [false, true] {
                game.settings.draw_seats = drawn;
                let start = shared_match(&game.settings, &map, players);
                assert_eq!(start.info.players.len(), players);
                assert_eq!(start.setup.seats.len(), players);
                let guests: Vec<String> = (1..players).map(|it| format!("G{it}")).collect();
                let guests: Vec<&str> = guests.iter().map(String::as_str).collect();
                let start = network_match(&game.settings, &map, &guests);
                assert_eq!(start.devices.len(), players);
                // Each device has the seat with its own player's name.
                for (device, name) in ["Player 1"].iter().chain(&guests).enumerate() {
                    let [seat] = start.devices[device][..] else {
                        panic!("one seat for each device");
                    };
                    assert_eq!(start.info.players[seat.index()].name, *name);
                }
                let colors = start.info.players.iter().map(|it| it.color as usize);
                let colors: std::collections::BTreeSet<_> = colors.collect();
                assert_eq!(colors.len(), players);
                Session::start(start).unwrap();
            }
            game.choose(Choice::Players);
        }
        assert_eq!(playing(&game.settings, &map), 2, "it goes round");
    }
}
