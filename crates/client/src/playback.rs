//! Plays shown events in order (12.32–12.34). The pieces here are only a picture: orders use the
//! player's view, and when nothing is left to play the picture is taken from that view again.

use std::collections::{BTreeMap, VecDeque};

use rules::{
    actor::Kind,
    board::{Layer, Spot as Place, Tile},
    command::{Handle, Job, PlayerId},
    data::WeaponId,
};
use view::{Forecast, Seen, Shown, ShownEvent, View};

/// Tiles, with x east and y south.
pub type Spot = (f32, f32);

const STEP: f32 = 0.25;
const LONGEST_MOVE: f32 = 4.;
const AIM: f32 = 0.5;
const SHOT: f32 = 1.5;
/// Extra time when the target is destroyed.
const DESTROYED: f32 = 1.;
/// How long a shell flies before it falls on an area, and a missile or torpedo to its target.
const FLIGHT: f32 = 0.7;
const MISSILE: f32 = 0.55;
const SHORT: f32 = 0.5;
/// A sighting or contact holds the move this long unless the player goes on.
pub const PAUSE: f32 = 5.;
pub const PAUSE_BUTTON: f32 = 1.;

#[derive(Clone, Debug, PartialEq)]
pub struct Piece {
    pub owner: Option<PlayerId>,
    pub kind: Kind,
    pub at: Spot,
    pub layer: Layer,
    /// Direction of travel in radians, 0 east and growing toward south.
    pub facing: f32,
    /// Where the turret points, if not ahead.
    pub aim: Option<f32>,
    pub health: Option<u32>,
    /// Remembered, not in sight.
    pub marker: bool,
    pub rest: bool,
    pub suspended: bool,
    /// Holds the Oil Well it stands on.
    pub claims: bool,
    /// The clip of its work while it is at work, and whether a new building grows there.
    pub works: Option<&'static str>,
    pub site: bool,
    /// A producer with its upgrade, and one with an order.
    pub advanced: bool,
    pub busy: bool,
    /// Counts what it did once, with the clip of the last of it.
    pub act: (u32, &'static str),
    /// Tiles driven, for the tracks.
    pub driven: f32,
    /// Shots fired so far, so that the board notices a new one.
    pub shots: u32,
    /// What the last of them was fired with.
    pub weapon: Option<WeaponId>,
    /// From 1 down to 0 while it is being destroyed.
    pub left: f32,
}

/// A flash and burst for the board to draw.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Burst {
    pub at: Spot,
    /// Where the target is above or below that place.
    pub layer: Layer,
    pub weapon: WeaponId,
    /// The impact of an area weapon, which tears up the tiles around it too.
    pub wide: bool,
    /// What was hit and whose it was, if that destroyed it.
    pub killed: Option<(Kind, Option<PlayerId>)>,
}

/// A shell on its way, for the board to draw.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Flight {
    pub from: (Spot, Layer),
    pub to: (Spot, Layer),
    pub weapon: WeaponId,
    pub seconds: f32,
}

/// Something small to see and hear that is no weapon.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Puff {
    /// Someone works here.
    Work,
    Built,
    Cleared,
    Torn,
    Fixed,
    /// Money comes in. Only the first of several sources is heard.
    Money(bool),
    /// An order was paid for.
    Paid,
    /// Someone gets on or off.
    Door,
    /// A new unit comes out.
    Out,
    Upgraded,
    Claimed,
    Taken,
    /// A Radar looks around, a ship listens, and what they find.
    Scan,
    Ping,
    Found,
    TakeOff,
    TouchDown,
    Dive,
    Rise,
    /// A lander runs onto the beach or leaves it.
    Beach,
}

/// What the screen has to do because of the playback.
#[derive(Clone, Debug, PartialEq)]
pub enum Signal {
    /// Something worth following happens here.
    Look(Spot),
    Burst(Burst),
    Flight(Flight),
    Puff(Spot, Puff),
    /// A line in the notices.
    Note(ShownEvent),
    Paused(bool),
    Forecast(Forecast),
}

#[derive(Clone, Debug)]
enum Beat {
    Move {
        actor: Handle,
        path: Vec<Place>,
        /// Enemies found at a point of the path, which hold the move there.
        stops: Vec<(usize, Vec<(Handle, Piece)>)>,
        own: bool,
    },
    Place(Handle, Box<Piece>),
    Remove(Handle),
    Shot(view::SeenShot),
    Blast(view::SeenBlast),
    Note(ShownEvent),
    Forecast(Forecast),
    Rest(Handle, bool),
    /// Plays a clip once and holds everything else for so long.
    Act(Handle, &'static str, f32),
    Puff(Where, Puff),
    Set(Handle, Set),
}

/// Where a puff is, looked up only when it is shown.
#[derive(Clone, Copy, Debug)]
enum Where {
    Actor(Handle),
    Tile(Tile),
}

/// Something about a piece that changes on the spot.
#[derive(Clone, Copy, Debug)]
enum Set {
    Claims,
    Advanced,
    Busy(bool),
    Health(u32),
    Owner(PlayerId),
    Works(Option<&'static str>),
}

/// The clip of an Engineer or whoever captures.
fn clip(job: Job<Handle>) -> &'static str {
    match job {
        Job::Capture(_) => "Capture",
        Job::Build(_) => "Build",
        Job::Clear => "Clear",
        Job::Demolish(_) => "Demolish",
    }
}

#[derive(Debug, Default)]
pub struct Playback {
    pub pieces: BTreeMap<Handle, Piece>,
    beats: VecDeque<Beat>,
    /// Time spent in the first beat.
    time: f32,
    /// Seconds left of a pause, and how many stops of this move are done.
    pause: Option<f32>,
    stops: usize,
    /// Whether the first beat has begun.
    begun: bool,
    /// Which weapons launch something that takes its time to arrive.
    pub launches: Vec<bool>,
}

/// Whether a weapon fires something with an engine of its own.
pub fn launches(weapon: &str) -> bool {
    ["rocket", "missile", "torpedo"]
        .iter()
        .any(|it| weapon.contains(it))
}

/// What a change from one layer to another looks like.
fn change(from: Layer, to: Layer) -> Option<Puff> {
    Some(match (from, to) {
        (Layer::Air, Layer::Air) => return None,
        (_, Layer::Air) => Puff::TakeOff,
        (Layer::Air, _) => Puff::TouchDown,
        (Layer::Surface, Layer::Submerged) => Puff::Dive,
        (Layer::Submerged, Layer::Surface) => Puff::Rise,
        (Layer::Surface, Layer::Ground) | (Layer::Ground, Layer::Surface) => Puff::Beach,
        _ => return None,
    })
}

fn spot(tile: Tile) -> Spot {
    (tile.x.into(), tile.y.into())
}

fn angle(from: Spot, to: Spot) -> f32 {
    (to.1 - from.1).atan2(to.0 - from.0)
}

impl Piece {
    pub fn new(owner: Option<PlayerId>, kind: Kind, place: Place) -> Self {
        Self {
            owner,
            kind,
            at: spot(place.tile),
            layer: place.layer,
            facing: if owner.is_some_and(|owner| owner.0 % 2 == 1) {
                std::f32::consts::PI
            } else {
                0.
            },
            aim: None,
            health: None,
            marker: false,
            rest: false,
            suspended: false,
            claims: false,
            works: None,
            site: false,
            advanced: false,
            busy: false,
            act: (0, ""),
            driven: 0.,
            shots: 0,
            weapon: None,
            left: 1.,
        }
    }

    fn seen(seen: &Seen, health: Option<u32>, marker: bool) -> Self {
        Self {
            health,
            marker,
            ..Self::new(seen.owner, seen.kind, Place::new(seen.tile, seen.layer))
        }
    }
}

/// What building, producing and paying looks like, before its notice.
fn economy(event: &ShownEvent, now: &View) -> Vec<Beat> {
    let puff = |actor: Handle, puff| Beat::Puff(Where::Actor(actor), puff);
    match event {
        ShownEvent::TurnStarted { received, .. } => {
            let from = received.iter().enumerate();
            from.map(|(index, (actor, _))| puff(*actor, Puff::Money(index == 0)))
                .collect()
        }
        ShownEvent::WorkOrdered { actor, job, .. } | ShownEvent::WorkStarted { actor, job } => {
            let mut beats = vec![Beat::Act(*actor, clip(*job), SHORT)];
            if job.shows() {
                beats.push(puff(*actor, Puff::Work));
                beats.push(Beat::Set(*actor, Set::Works(Some(clip(*job)))));
            }
            beats
        }
        ShownEvent::SeenWork { actor } => vec![
            puff(*actor, Puff::Work),
            Beat::Set(*actor, Set::Works(Some("Build"))),
            Beat::Act(*actor, "Build", 0.8),
        ],
        ShownEvent::WorkLost { actor, .. } => vec![Beat::Set(*actor, Set::Works(None))],
        ShownEvent::Built { actor, building } => {
            let health = None;
            vec![
                Beat::Set(*actor, Set::Works(None)),
                Beat::Place(
                    building.actor,
                    Box::new(Piece::seen(building, health, false)),
                ),
                puff(building.actor, Puff::Built),
                Beat::Act(building.actor, "Construct", 1.),
            ]
        }
        ShownEvent::Cleared { tile } => vec![Beat::Puff(Where::Tile(*tile), Puff::Cleared)],
        ShownEvent::Demolished { building } => vec![
            puff(*building, Puff::Torn),
            Beat::Act(*building, "Destroyed", 1.),
        ],
        ShownEvent::Claimed { actor } => vec![
            Beat::Set(*actor, Set::Claims),
            puff(*actor, Puff::Claimed),
            Beat::Act(*actor, "Capture", SHORT),
        ],
        ShownEvent::Repaired {
            actor,
            target,
            health,
            ..
        } => {
            let provider = actor.map(|actor| Beat::Act(actor, "Repair", 0.));
            let mut beats: Vec<_> = provider.into_iter().collect();
            beats.extend([
                puff(*target, Puff::Fixed),
                Beat::Set(*target, Set::Health(*health)),
                Beat::Act(*target, "", 0.8),
            ]);
            beats
        }
        ShownEvent::Ordered { producer, .. } => vec![
            Beat::Set(*producer, Set::Busy(true)),
            puff(*producer, Puff::Paid),
        ],
        ShownEvent::Deployed { producer, unit, .. } => vec![
            Beat::Act(*producer, "Deploy", SHORT),
            Beat::Place(unit.actor, Box::new(Piece::seen(unit, None, false))),
            puff(unit.actor, Puff::Out),
            Beat::Act(unit.actor, "", 0.6),
        ],
        ShownEvent::Upgraded { building, .. } => vec![
            Beat::Set(*building, Set::Advanced),
            puff(*building, Puff::Upgraded),
            Beat::Act(*building, "Upgrade", 0.8),
        ],
        ShownEvent::Scanned { actor, found } => {
            let ship = now
                .own
                .iter()
                .any(|it| it.actor == *actor && it.kind.is_unit());
            let (look, clip) = match ship {
                true => (Puff::Ping, "Scan"),
                false => (Puff::Scan, "Deploy"),
            };
            let mut beats = vec![puff(*actor, look), Beat::Act(*actor, clip, 1.2)];
            beats.extend(found.iter().map(|&enemy| puff(enemy, Puff::Found)));
            beats
        }
        ShownEvent::SeenScan { scanner } => {
            vec![Beat::Puff(Where::Tile(scanner.tile), Puff::Ping)]
        }
        ShownEvent::Captured { building } => vec![
            Beat::Set(*building, Set::Owner(now.you)),
            puff(*building, Puff::Taken),
            Beat::Act(*building, "Captured", 0.8),
        ],
        ShownEvent::BuildingLost { building } => vec![puff(*building, Puff::Taken)],
        _ => Vec::new(),
    }
}

impl Playback {
    /// Shows exactly what the view says. Pieces keep the way they face.
    pub fn settle(&mut self, view: &View) {
        let mut old = std::mem::take(&mut self.pieces);
        let own = view.own.iter().map(|own| {
            let piece = Piece {
                health: own.health,
                rest: own.rest,
                suspended: own.suspended,
                claims: own.claims,
                works: own.job.filter(|job| job.shows()).map(clip),
                site: matches!(own.job, Some(Job::Build(_))),
                advanced: own.advanced,
                busy: !own.orders.is_empty(),
                ..Piece::new(Some(view.you), own.kind, own.placed().spot)
            };
            (own.actor, piece)
        });
        let others = view.others.iter().map(|other| {
            let piece = Piece {
                health: other.health,
                marker: !other.in_sight,
                claims: other.claims,
                works: other.working.then_some("Build"),
                advanced: other.advanced,
                ..Piece::new(other.owner, other.kind, other.placed().spot)
            };
            (other.actor, piece)
        });
        self.pieces = own.chain(others).collect();
        for (actor, piece) in &mut self.pieces {
            if let Some(old) = old.remove(actor) {
                (piece.facing, piece.aim) = (old.facing, old.aim);
                (piece.driven, piece.shots) = (old.driven, old.shots);
                (piece.weapon, piece.act) = (old.weapon, old.act);
            }
        }
    }

    pub fn add(&mut self, events: Vec<Shown>, now: &View) {
        let me = now.you;
        for shown in events {
            let note = shown.event.clone();
            match shown.event {
                ShownEvent::Forecast(forecast) => self.beats.push_back(Beat::Forecast(forecast)),
                ShownEvent::Moved {
                    actor,
                    steps,
                    contact,
                    stop,
                    ..
                } => {
                    // The enemies that stopped the move must be on the board during the pause.
                    // Their own events come later, but the view already knows them.
                    let find = |enemy: Handle| {
                        let other = now.others.iter().find(|other| other.actor == enemy)?;
                        let piece = Piece {
                            health: other.health,
                            ..Piece::new(other.owner, other.kind, other.placed().spot)
                        };
                        Some((enemy, piece))
                    };
                    let mut path: Vec<Place> = steps.iter().map(|step| step.spot).collect();
                    let mut stops: Vec<_> = steps
                        .iter()
                        .enumerate()
                        .filter(|(_, step)| !step.sighted.is_empty())
                        .map(|(index, step)| {
                            let found = step.sighted.iter().filter_map(|&enemy| find(enemy));
                            (index + 1, found.collect())
                        })
                        .collect();
                    if let Some(enemy) = contact {
                        stops.push((path.len(), find(enemy).into_iter().collect()));
                    }
                    if path.last().is_some_and(|&last| last != stop) {
                        path.push(stop);
                    }
                    let own = true;
                    self.beats.push_back(Beat::Move {
                        actor,
                        path,
                        stops,
                        own,
                    });
                    self.beats.push_back(Beat::Note(note));
                }
                ShownEvent::SeenMove {
                    actor,
                    owner,
                    kind,
                    parts,
                } => {
                    let last = parts.len();
                    for (index, part) in parts.into_iter().enumerate() {
                        let mut piece = Piece::new(Some(owner), kind, part[0]);
                        let known = now.others.iter().find(|other| other.actor == actor);
                        piece.health = known.and_then(|known| known.health);
                        self.beats.push_back(Beat::Place(actor, Box::new(piece)));
                        self.beats.push_back(Beat::Move {
                            actor,
                            path: part[1..].to_vec(),
                            stops: Vec::new(),
                            own: false,
                        });
                        if index + 1 < last {
                            self.beats.push_back(Beat::Remove(actor));
                        }
                    }
                }
                ShownEvent::Shot(shot) => {
                    self.beats.push_back(Beat::Shot(shot));
                    self.beats.push_back(Beat::Note(note));
                }
                ShownEvent::Blast(blast) => {
                    self.beats.push_back(Beat::Blast(blast));
                    self.beats.push_back(Beat::Note(note));
                }
                ShownEvent::Spotted { seen, health, .. } => {
                    let piece = Piece::seen(&seen, health, false);
                    self.beats
                        .push_back(Beat::Place(seen.actor, Box::new(piece)));
                    self.beats.push_back(Beat::Note(note));
                }
                ShownEvent::LostSight { actor, marker } => {
                    self.beats.push_back(match marker {
                        Some(seen) => Beat::Place(actor, Box::new(Piece::seen(&seen, None, true))),
                        None => Beat::Remove(actor),
                    });
                }
                ShownEvent::MarkerCleared { actor } => self.beats.push_back(Beat::Remove(actor)),
                ShownEvent::RestSet { actor, on } => self.beats.push_back(Beat::Rest(actor, on)),
                ShownEvent::Undone { actor, .. } => {
                    // Straight back, since it never happened.
                    if let Some(own) = now.own.iter().find(|own| own.actor == actor) {
                        let mut piece = Piece::new(Some(me), own.kind, own.placed().spot);
                        piece.health = own.health;
                        self.beats.push_back(Beat::Place(actor, Box::new(piece)));
                    }
                }
                ShownEvent::Woke { actor, .. } => {
                    self.beats.push_back(Beat::Rest(actor, false));
                    self.beats.push_back(Beat::Note(note));
                }
                ShownEvent::Boarded {
                    passenger, craft, ..
                } => {
                    let place = now.own.iter().find(|own| own.actor == craft);
                    let place = place.map(|own| own.tile);
                    self.boards(passenger, place, Some(craft));
                    self.beats.push_back(Beat::Note(note));
                }
                ShownEvent::SeenBoarding { passenger, craft } => {
                    let place = craft.map(|craft| craft.tile);
                    self.boards(passenger.actor, place, craft.map(|craft| craft.actor));
                    self.beats.push_back(Beat::Note(note));
                }
                ShownEvent::Unloaded {
                    craft,
                    contact: Some(enemy),
                    ..
                } => {
                    self.beats.push_back(Beat::Act(craft, "Unload", SHORT));
                    let found = now.others.iter().find(|other| other.actor == enemy);
                    let found = found.map(|other| {
                        let piece = Piece {
                            health: other.health,
                            ..Piece::new(other.owner, other.kind, other.placed().spot)
                        };
                        (enemy, piece)
                    });
                    self.beats.push_back(Beat::Move {
                        actor: craft,
                        path: Vec::new(),
                        stops: vec![(0, found.into_iter().collect())],
                        own: true,
                    });
                    self.beats.push_back(Beat::Note(note));
                }
                ShownEvent::Unloaded {
                    craft, passenger, ..
                } => {
                    let place = now.own.iter().find(|own| own.actor == craft);
                    let place = place.map(|own| own.tile);
                    self.unloads(&passenger, place.map(|tile| (craft, tile)));
                    self.beats.push_back(Beat::Note(note));
                }
                ShownEvent::SeenUnloading { passenger, craft } => {
                    self.unloads(&passenger, craft.map(|craft| (craft.actor, craft.tile)));
                    self.beats.push_back(Beat::Note(note));
                }
                other => {
                    self.beats.extend(economy(&other, now));
                    self.beats.push_back(Beat::Note(note));
                }
            }
        }
    }

    /// A unit walks up to its craft, if that is in sight, and is gone.
    fn boards(&mut self, passenger: Handle, place: Option<Tile>, craft: Option<Handle>) {
        if let Some(craft) = craft {
            self.beats.push_back(Beat::Act(craft, "Load", 0.));
        }
        if let Some(tile) = place {
            self.beats.push_back(Beat::Move {
                actor: passenger,
                path: vec![Place::ground(tile)],
                stops: Vec::new(),
                own: false,
            });
        }
        let place = Where::Actor(craft.unwrap_or(passenger));
        self.beats.push_back(Beat::Puff(place, Puff::Door));
        self.beats.push_back(Beat::Remove(passenger));
    }

    fn unloads(&mut self, passenger: &Seen, craft: Option<(Handle, Tile)>) {
        let mut piece = Piece::seen(passenger, None, false);
        if let Some((craft, tile)) = craft {
            piece.at = spot(tile);
            self.beats.push_back(Beat::Act(craft, "Unload", SHORT));
            let place = Where::Actor(craft);
            self.beats.push_back(Beat::Puff(place, Puff::Door));
        }
        self.beats
            .push_back(Beat::Place(passenger.actor, Box::new(piece)));
        if craft.is_some() {
            self.beats.push_back(Beat::Move {
                actor: passenger.actor,
                path: vec![Place::ground(passenger.tile)],
                stops: Vec::new(),
                own: false,
            });
        }
    }

    pub fn done(&self) -> bool {
        self.beats.is_empty()
    }

    /// Seconds a pause has left, for the **Continue** button.
    pub fn pause(&self) -> Option<f32> {
        self.pause
    }

    /// Whether an own move still has a pause to come, which no order can skip (M10).
    pub fn must_pause(&self) -> bool {
        self.pause.is_some()
            || self
                .beats
                .iter()
                .enumerate()
                .any(|(index, beat)| match beat {
                    Beat::Move { stops, .. } => {
                        stops.len() > if index == 0 { self.stops } else { 0 }
                    }
                    _ => false,
                })
    }

    /// Ends the pause and goes on.
    pub fn go_on(&mut self) -> Vec<Signal> {
        let mut signals = Vec::new();
        if self.pause.take().is_some() {
            signals.push(Signal::Paused(false));
        }
        signals
    }

    /// Finishes everything up to the next pause at once, or everything if `pauses` is false.
    pub fn skip(&mut self, pauses: bool) -> Vec<Signal> {
        let mut signals = Vec::new();
        if !pauses {
            signals.extend(self.go_on());
        }
        while !self.done() && self.pause.is_none() {
            self.advance(f32::INFINITY, pauses, &mut signals);
        }
        // Only the last place matters after a skip.
        let look = signals.iter().rposition(|it| matches!(it, Signal::Look(_)));
        let mut index = 0;
        signals.retain(|signal| {
            index += 1;
            let old = matches!(signal, Signal::Look(_)) && Some(index - 1) != look;
            !old && !matches!(signal, Signal::Burst(_) | Signal::Flight(_))
        });
        signals
    }

    /// Lets time pass. `speed` 1 is Normal, and pauses always keep their length.
    pub fn play(&mut self, seconds: f32, speed: f32) -> Vec<Signal> {
        let mut signals = Vec::new();
        let mut left = seconds;
        if let Some(pause) = &mut self.pause {
            *pause -= left;
            if *pause > 0. {
                return signals;
            }
            left = -*pause;
            signals.extend(self.go_on());
        }
        let mut time = left * speed;
        while !self.done() && self.pause.is_none() && time >= 0. {
            let rest = self.advance(time, true, &mut signals);
            if rest <= 0. {
                break;
            }
            time = rest;
        }
        signals
    }

    /// Plays the first beat for some time. Returns what is left once it is over, or 0.
    fn advance(&mut self, time: f32, pauses: bool, signals: &mut Vec<Signal>) -> f32 {
        let Some(beat) = self.beats.front().cloned() else {
            return 0.;
        };
        let begins = !std::mem::replace(&mut self.begun, true);
        let before = self.time;
        self.time += time;
        let length = match beat {
            Beat::Move {
                actor,
                path,
                stops,
                own,
            } => {
                let Some(piece) = self.pieces.get_mut(&actor) else {
                    return self.next(before + time);
                };
                // `path` holds tiles to enter, so the start is where the piece stood.
                if begins {
                    piece.aim = None;
                    signals.push(Signal::Look(piece.at));
                }
                let step = STEP.min(LONGEST_MOVE / path.len().max(1) as f32);
                let stop = stops.get(self.stops).filter(|_| pauses);
                let limit = stop.map_or(path.len(), |(index, _)| *index);
                let end = limit as f32 * step;
                let at = self.time.min(end);
                let mut done = (before / step).floor() as usize;
                let mut within = before - done as f32 * step;
                let mut moved = at - before;
                let (was, mut puffs) = (piece.at, Vec::new());
                while moved > 0. && done < path.len() {
                    let goal = spot(path[done].tile);
                    let layer = std::mem::replace(&mut piece.layer, path[done].layer);
                    let look = change(layer, piece.layer);
                    puffs.extend(look.map(|look| Signal::Puff(piece.at, look)));
                    let rest = step - within;
                    let part = moved.min(rest);
                    let share = if rest > 0. { part / rest } else { 1. };
                    if piece.at != goal {
                        piece.facing = angle(piece.at, goal);
                    }
                    let way = (goal.0 - piece.at.0, goal.1 - piece.at.1);
                    piece.at.0 += way.0 * share;
                    piece.at.1 += way.1 * share;
                    piece.driven += way.0.hypot(way.1) * share;
                    moved -= part;
                    within = 0.;
                    if part >= rest {
                        piece.at = goal;
                        done += 1;
                    } else {
                        break;
                    }
                }
                let place = piece.at;
                let carries = piece.layer == Layer::Surface;
                signals.append(&mut puffs);
                if carries && was != place {
                    // Aircraft on its deck come along.
                    let riders = self.pieces.values_mut();
                    for rider in riders.filter(|it| it.layer == Layer::Aboard && it.at == was) {
                        rider.at = place;
                    }
                }
                if let Some((_, found)) = stop {
                    if self.time < end {
                        return 0.;
                    }
                    self.time = end;
                    self.stops += 1;
                    for (enemy, piece) in found {
                        self.pieces.insert(*enemy, piece.clone());
                    }
                    if own {
                        self.pause = Some(PAUSE);
                        signals.push(Signal::Paused(true));
                        signals.push(Signal::Look(place));
                    }
                    return 0.;
                }
                if self.time >= end {
                    signals.push(Signal::Look(place));
                }
                end
            }
            Beat::Shot(shot) => {
                let from = shot.shooter.map(|seen| spot(seen.tile));
                let at = shot.target.map(|(seen, ..)| spot(seen.tile));
                if begins && let Some(place) = at.or(from) {
                    signals.push(Signal::Look(place));
                }
                if let (Some(seen), Some(from), Some(at)) = (shot.shooter, from, at)
                    && let Some(piece) = self.pieces.get_mut(&seen.actor)
                {
                    piece.aim = Some(angle(from, at));
                }
                let flight = match self.launches.get(shot.weapon.0) {
                    Some(true) if from.is_some() && at.is_some() => MISSILE,
                    _ => 0.,
                };
                if before < AIM
                    && self.time >= AIM
                    && let Some(seen) = shot.shooter
                {
                    let kept = self.pieces.entry(seen.actor);
                    let piece = kept.or_insert_with(|| Piece::seen(&seen, None, false));
                    piece.shots += 1;
                    piece.weapon = Some(shot.weapon);
                    if let (Some(from), Some(to), true) = (from, at, flight > 0.) {
                        let target = shot.target.map_or(seen.layer, |(target, ..)| target.layer);
                        signals.push(Signal::Flight(Flight {
                            from: (from, seen.layer),
                            to: (to, target),
                            weapon: shot.weapon,
                            seconds: flight,
                        }));
                    }
                }
                let lands = AIM + flight;
                if before < lands
                    && self.time >= lands
                    && let Some((seen, _, left)) = shot.target
                {
                    if let Some(piece) = self.pieces.get_mut(&seen.actor) {
                        piece.health = Some(left);
                        if left > 0 {
                            piece.act = (piece.act.0 + 1, "Hit");
                        }
                    }
                    signals.push(Signal::Burst(Burst {
                        at: spot(seen.tile),
                        layer: seen.layer,
                        weapon: shot.weapon,
                        wide: false,
                        killed: (left == 0).then_some((seen.kind, seen.owner)),
                    }));
                }
                let killed = shot.target.filter(|(_, _, left)| *left == 0);
                if let Some((seen, ..)) = killed {
                    let gone = (self.time - lands) / DESTROYED;
                    if let Some(piece) = self.pieces.get_mut(&seen.actor) {
                        piece.left = (1. - gone).clamp(0., 1.);
                    }
                    if self.time >= SHOT + flight + DESTROYED {
                        self.pieces.remove(&seen.actor);
                    }
                    SHOT + flight + DESTROYED
                } else {
                    SHOT + flight
                }
            }
            Beat::Blast(blast) => {
                let from = blast.shooter.map(|seen| spot(seen.tile));
                let first = blast.hits.first().map(|(seen, ..)| seen.tile);
                let at = blast.at.or(first).map(spot);
                if begins && let Some(place) = at.or(from) {
                    signals.push(Signal::Look(place));
                }
                if let (Some(seen), Some(from), Some(at)) = (blast.shooter, from, at)
                    && let Some(piece) = self.pieces.get_mut(&seen.actor)
                {
                    piece.aim = Some(angle(from, at));
                }
                if before < AIM && self.time >= AIM {
                    if let Some(seen) = blast.shooter {
                        let kept = self.pieces.entry(seen.actor);
                        let piece = kept.or_insert_with(|| Piece::seen(&seen, None, false));
                        piece.shots += 1;
                        piece.weapon = Some(blast.weapon);
                    }
                    let ends = from.zip(blast.shooter).zip(blast.at);
                    if let Some(((from, seen), at)) = ends {
                        let to = (spot(at), Layer::Ground);
                        let from = (from, seen.layer);
                        signals.push(Signal::Flight(Flight {
                            from,
                            to,
                            weapon: blast.weapon,
                            seconds: FLIGHT,
                        }));
                    }
                }
                let lands = AIM + FLIGHT;
                if before < lands && self.time >= lands {
                    let burst = |tile, layer, wide, killed| {
                        Signal::Burst(Burst {
                            at: spot(tile),
                            layer,
                            weapon: blast.weapon,
                            wide,
                            killed,
                        })
                    };
                    if let Some(at) = blast.at {
                        signals.push(burst(at, Layer::Ground, true, None));
                    }
                    for (seen, _, left) in &blast.hits {
                        if let Some(piece) = self.pieces.get_mut(&seen.actor) {
                            piece.health = Some(*left);
                            if *left > 0 {
                                piece.act = (piece.act.0 + 1, "Hit");
                            }
                        }
                        if *left == 0 {
                            let killed = Some((seen.kind, seen.owner));
                            signals.push(burst(seen.tile, seen.layer, false, killed));
                        } else if blast.at.is_none() {
                            signals.push(burst(seen.tile, seen.layer, false, None));
                        }
                    }
                }
                let mut killed = false;
                let gone = (self.time - lands) / DESTROYED;
                for (seen, ..) in blast.hits.iter().filter(|(.., left)| *left == 0) {
                    killed = true;
                    if let Some(piece) = self.pieces.get_mut(&seen.actor) {
                        piece.left = (1. - gone).clamp(0., 1.);
                    }
                    if self.time >= SHOT + FLIGHT + DESTROYED {
                        self.pieces.remove(&seen.actor);
                    }
                }
                SHOT + FLIGHT + if killed { DESTROYED } else { 0. }
            }
            Beat::Place(actor, mut piece) => {
                if let Some(old) = self.pieces.get(&actor) {
                    (piece.facing, piece.aim) = (old.facing, old.aim);
                    (piece.driven, piece.shots) = (old.driven, old.shots);
                    (piece.weapon, piece.act) = (old.weapon, old.act);
                }
                self.pieces.insert(actor, *piece);
                0.
            }
            Beat::Remove(actor) => {
                self.pieces.remove(&actor);
                0.
            }
            Beat::Rest(actor, on) => {
                if let Some(piece) = self.pieces.get_mut(&actor) {
                    piece.rest = on;
                }
                0.
            }
            Beat::Act(actor, clip, wait) => {
                if begins
                    && !clip.is_empty()
                    && let Some(piece) = self.pieces.get_mut(&actor)
                {
                    piece.act = (piece.act.0 + 1, clip);
                }
                if self.time >= wait && clip == "Destroyed" {
                    self.pieces.remove(&actor);
                }
                wait
            }
            Beat::Puff(place, puff) => {
                let at = match place {
                    Where::Actor(actor) => self.pieces.get(&actor).map(|piece| piece.at),
                    Where::Tile(tile) => Some(spot(tile)),
                };
                if let Some(at) = at {
                    if !matches!(puff, Puff::Money(_) | Puff::Found) {
                        signals.push(Signal::Look(at));
                    }
                    signals.push(Signal::Puff(at, puff));
                }
                0.
            }
            Beat::Set(actor, what) => {
                if let Some(piece) = self.pieces.get_mut(&actor) {
                    match what {
                        Set::Claims => piece.claims = true,
                        Set::Advanced => piece.advanced = true,
                        Set::Busy(on) => piece.busy = on,
                        Set::Health(health) => piece.health = Some(health),
                        Set::Owner(owner) => piece.owner = Some(owner),
                        Set::Works(works) => {
                            piece.works = works;
                            piece.site &= works.is_some();
                        }
                    }
                }
                0.
            }
            Beat::Forecast(forecast) => {
                signals.push(Signal::Forecast(forecast));
                0.
            }
            Beat::Note(event) => {
                let waits = matches!(
                    event,
                    ShownEvent::CaptureWarning { .. }
                        | ShownEvent::Captured { .. }
                        | ShownEvent::BuildingLost { .. }
                        | ShownEvent::Eliminated { .. }
                );
                if begins {
                    signals.push(Signal::Note(event));
                }
                if waits { SHORT } else { 0. }
            }
        };
        match self.time >= length {
            true => self.next(self.time - length),
            false => 0.,
        }
    }

    fn next(&mut self, rest: f32) -> f32 {
        self.beats.pop_front();
        (self.time, self.stops, self.begun) = (0., 0, false);
        // Exactly nothing left would look like an unfinished beat.
        rest.max(f32::MIN_POSITIVE)
    }
}

#[cfg(test)]
mod tests {
    use rules::command::ActionNumber;
    use view::ShownStep;

    use super::*;

    fn view(tile: Tile) -> View {
        View {
            you: PlayerId(0),
            board: rules::board::Board::filled(9, 1, rules::data::Terrain::Plains),
            own: vec![view::Own {
                actor: Handle(0),
                kind: Kind::Unit(rules::data::UnitId(0)),
                tile,
                layer: Layer::Ground,
                health: Some(100),
                rest: false,
                suspended: false,
                job: None,
                claims: false,
                advanced: false,
                aboard: vec![],
                landed: false,
                ordered: false,
                orders: vec![],
                activation: None,
            }],
            others: vec![view::Other {
                actor: Handle(1),
                owner: Some(PlayerId(1)),
                kind: Kind::Unit(rules::data::UnitId(0)),
                tile: Tile::new(6, 0),
                layer: Layer::Ground,
                health: Some(100),
                in_sight: true,
                claims: false,
                working: false,
                advanced: false,
            }],
            forecast: Forecast::default(),
            turn: None,
            next_command: 0,
            hq: Handle(9),
            money: 0,
            draw: view::DrawOffer::default(),
            eliminated: vec![],
            outcome: None,
        }
    }

    /// Three tiles east, with an enemy sighted at the second.
    fn walk() -> Playback {
        let mut before = view(Tile::new(0, 0));
        before.others.clear();
        let mut play = Playback::default();
        play.settle(&before);
        let step = |x, sighted| ShownStep {
            spot: Place::ground(Tile::new(x, 0)),
            sighted,
        };
        let event = ShownEvent::Moved {
            action: ActionNumber(1),
            actor: Handle(0),
            steps: vec![step(1, vec![]), step(2, vec![Handle(1)]), step(3, vec![])],
            contact: None,
            stop: Place::ground(Tile::new(3, 0)),
        };
        play.add(vec![Shown { number: 0, event }], &view(Tile::new(3, 0)));
        play
    }

    #[test]
    fn a_move_takes_its_time_and_holds_at_a_sighting() {
        let mut play = walk();
        play.play(0.125, 1.);
        assert!((play.pieces[&Handle(0)].at.0 - 0.5).abs() < 1e-3);
        assert!(!play.pieces.contains_key(&Handle(1)));
        let signals = play.play(1., 1.);
        assert!(signals.contains(&Signal::Paused(true)));
        assert_eq!(play.pieces[&Handle(0)].at, (2., 0.));
        assert!(
            play.pieces.contains_key(&Handle(1)),
            "seen during the pause"
        );
        play.play(PAUSE - 0.1, 3.);
        assert!(
            play.pause().is_some(),
            "a faster speed never shortens a pause"
        );
        let signals = play.play(1., 1.);
        assert!(signals.contains(&Signal::Paused(false)));
        assert_eq!(play.pieces[&Handle(0)].at, (3., 0.));
        assert!(play.done());
    }

    #[test]
    fn an_order_skips_the_move_but_never_the_pause() {
        let mut play = walk();
        assert!(play.must_pause());
        play.skip(true);
        assert_eq!(play.pieces[&Handle(0)].at, (2., 0.));
        assert!(play.must_pause());
        play.go_on();
        assert!(!play.must_pause());
        play.skip(true);
        assert!(play.done());
        assert_eq!(play.pieces[&Handle(0)].at, (3., 0.));
    }

    /// Of three players, one may see only the shooter, only the target or both (12.42).
    #[test]
    fn only_a_target_in_sight_explodes() {
        let me = view(Tile::new(0, 0));
        let seen = |name, x| view::Seen {
            actor: Handle(name),
            owner: Some(PlayerId(1)),
            kind: Kind::Unit(rules::data::UnitId(0)),
            tile: Tile::new(x, 0),
            layer: Layer::Ground,
        };
        let bursts = |shooter, target| {
            let mut play = Playback::default();
            play.settle(&me);
            let event = ShownEvent::Shot(view::SeenShot {
                shooter,
                weapon: WeaponId(0),
                target,
            });
            play.add(vec![Shown { number: 0, event }], &me);
            let signals = play.play(AIM + 0.1, 1.).into_iter();
            let bursts = signals.filter_map(|signal| match signal {
                Signal::Burst(burst) => Some(burst),
                _ => None,
            });
            bursts.collect::<Vec<_>>()
        };
        assert!(bursts(Some(seen(1, 6)), None).is_empty());
        let hit = bursts(None, Some((seen(1, 6), 40, 60)));
        assert!(hit.len() == 1 && hit[0].killed.is_none());
        let end = bursts(None, Some((seen(1, 6), 60, 0)));
        assert!(end[0].killed.is_some() && end[0].at == (6., 0.));
    }

    #[test]
    fn a_landing_goes_down_on_its_last_tile_and_a_deck_takes_its_aircraft_along() {
        let mut before = view(Tile::new(0, 0));
        before.others.clear();
        let mut rider = before.own[0].clone();
        (rider.actor, rider.layer) = (Handle(5), Layer::Aboard);
        before.own[0].layer = Layer::Surface;
        before.own.push(rider);
        let mut play = Playback::default();
        play.settle(&before);
        let step = |x, layer| ShownStep {
            spot: Place::new(Tile::new(x, 0), layer),
            sighted: vec![],
        };
        let moved = |actor, steps: Vec<ShownStep>| ShownEvent::Moved {
            action: ActionNumber(1),
            actor: Handle(actor),
            stop: steps.last().unwrap().spot,
            steps,
            contact: None,
        };
        let sail = moved(0, vec![step(1, Layer::Surface), step(2, Layer::Surface)]);
        play.add(
            vec![Shown {
                number: 0,
                event: sail,
            }],
            &before,
        );
        play.play(1., 1.);
        assert_eq!(play.pieces[&Handle(5)].at, (2., 0.));
        let fly = moved(5, vec![step(3, Layer::Air), step(3, Layer::Ground)]);
        play.add(
            vec![Shown {
                number: 1,
                event: fly,
            }],
            &before,
        );
        let puffs = play
            .play(2., 1.)
            .into_iter()
            .filter_map(|signal| match signal {
                Signal::Puff(at, puff) => Some((at, puff)),
                _ => None,
            });
        let wanted = [((2., 0.), Puff::TakeOff), ((3., 0.), Puff::TouchDown)];
        assert_eq!(puffs.collect::<Vec<_>>(), wanted);
        assert_eq!(play.pieces[&Handle(5)].layer, Layer::Ground);
    }
}
