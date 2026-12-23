//! The map editor's workbench: which tool is in hand, what it would touch, and what the player is
//! told (12.51). Every change goes through `maps::edit`. Nothing here knows about windows.

use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};

use maps::{
    Building, HQ, Map, OIL_WELL, Problem, Unit, What, check,
    edit::{self, Edit, Editor, Refusal, Removed, brush, fill as flood, line, rectangle},
};
use rules::{
    actor::Kind,
    board::{Board, Tile},
    command::{Handle, PlayerId},
    data::{Building as Site, Data, READY_UNITS, Terrain, UnitId},
};
use session::{library, skirmish};
use view::message::Color as Side;

use crate::{
    camera::Rig,
    playback::Piece,
    text::{Text, fill},
};

/// Land in the palette. Beach follows with water.
pub const LANDS: [Terrain; 8] = [
    Terrain::Plains,
    Terrain::Road,
    Terrain::Forest,
    Terrain::Swamp,
    Terrain::Desert,
    Terrain::Hill,
    Terrain::Mountain,
    Terrain::Urban,
];
/// How long a short message stays.
const SAID: f32 = 5.;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tool {
    Land,
    Building,
    Unit,
    Owner,
    Erase,
    Pick,
}

impl Tool {
    pub const ALL: [Self; 6] = [
        Self::Land,
        Self::Building,
        Self::Unit,
        Self::Owner,
        Self::Erase,
        Self::Pick,
    ];

    pub fn name(self, text: &Text) -> &str {
        let words = &text.words;
        match self {
            Self::Land => &words.tool_land,
            Self::Building => &words.tool_building,
            Self::Unit => &words.tool_unit,
            Self::Owner => &words.tool_owner,
            Self::Erase => &words.tool_erase,
            Self::Pick => &words.tool_pick,
        }
    }

    /// Whether brush, line, rectangle and fill apply.
    pub fn shaped(self) -> bool {
        matches!(self, Self::Land | Self::Erase)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Form {
    Brush,
    Line,
    Rectangle,
    Fill,
}

impl Form {
    pub const ALL: [Self; 4] = [Self::Brush, Self::Line, Self::Rectangle, Self::Fill];

    pub fn name(self, text: &Text) -> &str {
        let words = &text.words;
        match self {
            Self::Brush => &words.form_brush,
            Self::Line => &words.form_line,
            Self::Rectangle => &words.form_rectangle,
            Self::Fill => &words.form_fill,
        }
    }
}

/// A press on something in the editor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tap {
    Tool(Tool),
    Form(Form),
    Size(u8),
    Land(Terrain),
    Unit(UnitId),
    Seat(u8),
    Undo,
    Redo,
    Save,
    Play,
    /// Goes to the tile of a problem.
    Problem(usize),
    /// Shows the next problems.
    More,
    /// Closes the notice about removed things, or takes the edit back.
    Dismiss,
    /// Adds tiles at a side, or cuts them: west, north, east and south.
    Grow(u8, i8),
    /// The wheel of tools for a gamepad.
    Wheel,
    /// The thing on the selected tile.
    Own(u8),
    Remove,
}

/// What the wheel offers, clockwise from the top.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Spoke {
    Tool(Tool),
    Form,
    Size,
}

pub const WHEEL: [Spoke; 8] = [
    Spoke::Tool(Tool::Land),
    Spoke::Tool(Tool::Building),
    Spoke::Tool(Tool::Unit),
    Spoke::Tool(Tool::Owner),
    Spoke::Tool(Tool::Erase),
    Spoke::Tool(Tool::Pick),
    Spoke::Form,
    Spoke::Size,
];

/// What the window has to do after a press.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum After {
    Nothing,
    Changed,
    Refused,
    Saved,
    /// Open the form for a test match.
    Play,
}

pub struct Bench {
    pub editor: Editor,
    folder: PathBuf,
    data: Data,
    pub tool: Tool,
    pub form: Form,
    pub size: u8,
    pub land: Terrain,
    pub unit: UnitId,
    pub seat: u8,
    pub pointed: Option<Tile>,
    /// The first corner of a line or rectangle.
    from: Option<Tile>,
    /// The last tile of a stroke that goes on.
    stroke: Option<Tile>,
    /// Shown on the right.
    pub selected: Option<Tile>,
    pub problems: Vec<Problem>,
    /// The first problem in sight.
    pub first: usize,
    /// What the last edit removed.
    pub removed: Vec<Removed>,
    said: Option<(String, f32)>,
    /// The open wheel, with the spoke the stick points at.
    pub wheel: Option<Option<usize>>,
    /// The camera while a test match has it.
    pub rig: Option<Rig>,
    // Made from the map after every change.
    seen: u64,
    pub board: Board,
    pub pieces: BTreeMap<Handle, Piece>,
}

/// The colors of the seats while editing.
pub fn colors() -> Vec<Side> {
    Side::ALL.into()
}

impl Bench {
    pub fn new(map: Map, is_saved: bool, folder: &Path) -> Self {
        let data = skirmish::data();
        let unit = data.unit_id(READY_UNITS[0]).expect("ready units exist");
        let mut bench = Self {
            board: Board::filled(1, 1, Terrain::Plains),
            editor: Editor::new(map, is_saved),
            folder: folder.into(),
            data,
            tool: Tool::Land,
            form: Form::Brush,
            size: 1,
            land: Terrain::Forest,
            unit,
            seat: 0,
            pointed: None,
            from: None,
            stroke: None,
            selected: None,
            problems: Vec::new(),
            first: 0,
            removed: Vec::new(),
            said: None,
            wheel: None,
            rig: None,
            seen: 0,
            pieces: BTreeMap::new(),
        };
        bench.refresh();
        bench
    }

    pub fn map(&self) -> &Map {
        self.editor.map()
    }

    pub fn data(&self) -> &Data {
        &self.data
    }

    pub fn said(&self) -> Option<&str> {
        self.said.as_ref().map(|(text, _)| text.as_str())
    }

    pub fn say(&mut self, text: String) {
        self.said = Some((text, SAID));
    }

    pub fn errors(&self) -> usize {
        self.problems.iter().filter(|it| it.is_error()).count()
    }

    /// What stands on a tile, the unit first.
    pub fn things(&self, at: Tile) -> Vec<(String, Option<u8>, Option<Kind>)> {
        let map = self.map();
        let unit = map.units().get(&at).map(|unit| {
            let kind = self.data.unit_id(&unit.kind).map(Kind::Unit);
            (unit.kind.clone(), Some(unit.seat), kind)
        });
        let building = map.buildings().get(&at).map(|building| {
            let kind = Site::named(&building.kind).map(Kind::Building);
            (building.kind.clone(), building.seat, kind)
        });
        unit.into_iter().chain(building).collect()
    }

    /// Units a match accepts, in the order of the roster.
    pub fn units(&self) -> Vec<UnitId> {
        let units = self.data.units.iter().enumerate();
        let ready = units.filter(|(_, unit)| READY_UNITS.contains(&unit.id.as_str()));
        ready.map(|(index, _)| UnitId(index)).collect()
    }

    /// Lets time pass and keeps unsaved work for after a crash.
    pub fn pass(&mut self, seconds: f32) {
        if let Some((_, left)) = &mut self.said {
            *left -= seconds;
            if *left <= 0. {
                self.said = None;
            }
        }
        if self.editor.wait((seconds * 1000.).round() as u32) {
            self.back_up();
        }
    }

    pub fn back_up(&self) {
        if !self.editor.is_saved()
            && let Err(error) = library::back_up(&self.folder, self.map())
        {
            bevy::log::warn!("the map could not be backed up: {error}");
        }
    }

    pub fn drop_backup(&self) {
        if let Err(error) = library::drop_backup(&self.folder, self.map().id()) {
            bevy::log::warn!("the backup of a map could not be removed: {error}");
        }
    }

    fn refresh(&mut self) {
        self.seen = self.editor.revision();
        let map = self.editor.map();
        let land = map.tiles().map(|(tile, _)| {
            // Land of another version looks plain, and an error names it.
            map.terrain(tile).unwrap_or(Terrain::Plains)
        });
        self.board = Board::new(map.width(), land.collect()).expect("a map has whole rows");
        let name = |tile: Tile, unit: bool| {
            Handle(u32::from(unit) << 16 | u32::from(tile.x) << 8 | u32::from(tile.y))
        };
        let mut pieces = BTreeMap::new();
        for (&tile, building) in map.buildings() {
            if let Some(kind) = Site::named(&building.kind) {
                let owner = building.seat.map(PlayerId);
                let piece = Piece::new(owner, Kind::Building(kind), tile);
                pieces.insert(name(tile, false), piece);
            }
        }
        for (&tile, unit) in map.units() {
            if let Some(kind) = self.data.unit_id(&unit.kind) {
                let piece = Piece::new(Some(PlayerId(unit.seat)), Kind::Unit(kind), tile);
                pieces.insert(name(tile, true), piece);
            }
        }
        self.pieces = pieces;
        self.problems = check(map, &self.data);
        self.first = self.first.min(self.problems.len().saturating_sub(1));
        let holds = |tile: &Tile| self.board.terrain(*tile).is_some();
        self.selected = self.selected.filter(holds);
        self.pointed = self.pointed.filter(holds);
        self.from = self.from.filter(holds);
    }

    /// The tiles that a press at the pointed tile would touch.
    pub fn aim(&self) -> Vec<Tile> {
        let Some(at) = self.pointed else {
            return Vec::new();
        };
        let map = self.map();
        if !self.tool.shaped() {
            return vec![at];
        }
        match (self.form, self.from) {
            (Form::Line, Some(from)) => line(map, from, at, self.size),
            (Form::Rectangle, Some(from)) => rectangle(map, from, at),
            (Form::Rectangle, None) => vec![at],
            (Form::Fill, _) => flood(map, at),
            _ => brush(map, at, self.size),
        }
    }

    /// Moves the cursor. While a stroke goes on it paints along the way.
    pub fn point(&mut self, tile: Option<Tile>, text: &Text) -> After {
        self.pointed = tile;
        let (Some(last), Some(at)) = (self.stroke, tile) else {
            return After::Nothing;
        };
        if last == at {
            return After::Nothing;
        }
        self.stroke = Some(at);
        let tiles = line(self.map(), last, at, self.size);
        self.lay(tiles, text)
    }

    pub fn stroking(&self) -> bool {
        self.stroke.is_some()
    }

    /// Presses the pointed tile.
    pub fn press(&mut self, text: &Text) -> After {
        let Some(at) = self.pointed else {
            return After::Nothing;
        };
        self.removed.clear();
        let seat = self.seat;
        match self.tool {
            Tool::Land | Tool::Erase => match (self.form, self.from) {
                (Form::Brush, _) => {
                    self.editor.begin();
                    self.stroke = Some(at);
                    self.lay(self.aim(), text)
                }
                (Form::Line | Form::Rectangle, None) => {
                    self.from = Some(at);
                    After::Changed
                }
                (Form::Line | Form::Rectangle, Some(_)) => {
                    let tiles = self.aim();
                    self.from = None;
                    self.lay(tiles, text)
                }
                (Form::Fill, _) => self.lay(self.aim(), text),
            },
            Tool::Building => {
                let building = Building {
                    kind: HQ.into(),
                    seat: Some(seat),
                };
                self.edit(&Edit::Building { tile: at, building }, text)
            }
            Tool::Unit => {
                let kind = self.data.unit_values(self.unit).id.clone();
                let unit = Unit { kind, seat };
                self.edit(&Edit::Unit { tile: at, unit }, text)
            }
            Tool::Owner => {
                let seat = Some(seat);
                self.edit(&Edit::Owner { tile: at, seat }, text)
            }
            Tool::Pick => {
                self.selected = Some(at);
                After::Changed
            }
        }
    }

    /// The button was let go. A line or rectangle that was dragged ends here.
    pub fn release(&mut self, text: &Text) -> After {
        if self.stroke.take().is_some() {
            self.removed = self.editor.end();
            return After::Changed;
        }
        if self.from.is_some() && self.pointed.is_some() && self.from != self.pointed {
            return self.press(text);
        }
        After::Nothing
    }

    /// Whether something open was closed instead.
    pub fn cancel(&mut self) -> bool {
        if self.wheel.take().is_some() || self.from.take().is_some() {
            return true;
        }
        if !self.removed.is_empty() {
            self.removed.clear();
            return true;
        }
        self.selected.take().is_some()
    }

    /// Takes the tool, land or unit from the pointed tile, and shows the tile.
    pub fn pick(&mut self) {
        let Some(at) = self.pointed else {
            return;
        };
        self.selected = Some(at);
        let map = self.editor.map();
        if let Some(unit) = map.units().get(&at) {
            if let Some(kind) = self.data.unit_id(&unit.kind)
                && READY_UNITS.contains(&unit.kind.as_str())
            {
                (self.tool, self.unit, self.seat) = (Tool::Unit, kind, unit.seat);
            }
        } else if let Some(building) = map.buildings().get(&at) {
            (self.tool, self.seat) = (Tool::Building, building.seat.unwrap_or(self.seat));
        } else if let Some(land) = map.terrain(at).filter(|land| LANDS.contains(land)) {
            (self.tool, self.land) = (Tool::Land, land);
        }
    }

    fn lay(&mut self, tiles: Vec<Tile>, text: &Text) -> After {
        let edit = match self.tool {
            Tool::Erase => Edit::Erase { tiles },
            _ => Edit::Paint {
                tiles,
                terrain: self.land,
            },
        };
        self.edit(&edit, text)
    }

    pub fn edit(&mut self, edit: &Edit, text: &Text) -> After {
        match self.editor.apply(edit, &self.data) {
            Ok(removed) => {
                if self.stroke.is_none() {
                    self.removed = removed;
                }
                self.said = None;
                if self.seen == self.editor.revision() {
                    return After::Nothing;
                }
                self.refresh();
                After::Changed
            }
            Err(why) => {
                self.say(refusal(why, text).to_owned());
                After::Refused
            }
        }
    }

    pub fn tap(&mut self, tap: Tap, rig: &mut Rig, text: &Text) -> After {
        let words = &text.words;
        match tap {
            Tap::Tool(tool) => (self.tool, self.from) = (tool, None),
            Tap::Form(form) => (self.form, self.from) = (form, None),
            Tap::Size(size) => self.size = size,
            Tap::Land(land) => (self.tool, self.land) = (Tool::Land, land),
            Tap::Unit(unit) => (self.tool, self.unit) = (Tool::Unit, unit),
            Tap::Seat(seat) => self.seat = seat,
            Tap::Undo | Tap::Redo => {
                self.removed.clear();
                self.from = None;
                let done = match tap {
                    Tap::Undo => self.editor.undo(),
                    _ => self.editor.redo(),
                };
                if !done {
                    self.say(words.undo_nothing.clone());
                    return After::Refused;
                }
                self.refresh();
                rig.resize(&self.board);
            }
            Tap::Save => return self.save(text),
            Tap::Play if self.errors() > 0 => {
                self.say(words.edit_errors_first.clone());
                return After::Refused;
            }
            Tap::Play => return After::Play,
            Tap::Problem(index) => {
                if let Some(tile) = self.problems.get(index).and_then(|it| it.tile) {
                    self.pointed = Some(tile);
                    self.selected = Some(tile);
                    rig.look((tile.x.into(), tile.y.into()));
                }
            }
            Tap::More => {
                let next = self.first + 3;
                self.first = if next < self.problems.len() { next } else { 0 };
            }
            Tap::Dismiss => self.removed.clear(),
            Tap::Grow(side, more) => {
                let mut sides = [0; 4];
                sides[usize::from(side)] = i16::from(more);
                let [west, north, east, south] = sides;
                let edit = Edit::Resize {
                    west,
                    north,
                    east,
                    south,
                };
                let after = self.edit(&edit, text);
                rig.resize(&self.board);
                return after;
            }
            Tap::Wheel => {
                self.wheel = match self.wheel {
                    Some(_) => None,
                    None => Some(None),
                }
            }
            Tap::Own(seat) => {
                let Some(tile) = self.selected else {
                    return After::Nothing;
                };
                let seat = Some(seat);
                return self.edit(&Edit::Owner { tile, seat }, text);
            }
            Tap::Remove => {
                let tiles = self.selected.into_iter().collect();
                return self.edit(&Edit::Erase { tiles }, text);
            }
        }
        After::Changed
    }

    /// The chosen spoke of the wheel.
    pub fn spin(&mut self) {
        let Some(Some(index)) = self.wheel.take() else {
            return;
        };
        match WHEEL[index] {
            Spoke::Tool(tool) => (self.tool, self.from) = (tool, None),
            Spoke::Form => self.next_form(),
            Spoke::Size => self.next_size(),
        }
    }

    pub fn next_form(&mut self) {
        let place = Form::ALL.iter().position(|it| *it == self.form);
        self.form = Form::ALL[(place.unwrap_or(0) + 1) % Form::ALL.len()];
        self.from = None;
    }

    pub fn next_size(&mut self) {
        let place = edit::BRUSHES.iter().position(|it| *it == self.size);
        self.size = edit::BRUSHES[(place.unwrap_or(0) + 1) % edit::BRUSHES.len()];
    }

    pub fn next_seat(&mut self) {
        self.seat = (self.seat + 1) % self.map().seats();
    }

    /// The next thing the tool can place.
    pub fn step(&mut self, ahead: bool) {
        fn next<T: PartialEq + Copy>(all: &[T], now: T, ahead: bool) -> T {
            let place = all.iter().position(|it| *it == now).unwrap_or(0);
            let step = if ahead { 1 } else { all.len() - 1 };
            all[(place + step) % all.len()]
        }
        match self.tool {
            Tool::Land => self.land = next(&LANDS, self.land, ahead),
            Tool::Unit => self.unit = next(&self.units(), self.unit, ahead),
            Tool::Building | Tool::Owner => self.next_seat(),
            Tool::Erase | Tool::Pick => {}
        }
    }

    pub fn save(&mut self, text: &Text) -> After {
        let words = &text.words;
        match library::save(&self.folder, self.map()) {
            Ok(map) => {
                self.editor.saved(map.version());
                self.say(fill(&words.edit_saved, &[&map.version()]));
                After::Saved
            }
            Err(error) => {
                self.say(fill(&words.edit_not_saved, &[&error]));
                After::Refused
            }
        }
    }
}

pub fn refusal(why: Refusal, text: &Text) -> &str {
    let words = &text.words;
    match why {
        Refusal::Outside => &words.edit_outside,
        Refusal::Ground => &words.edit_ground,
        Refusal::NotReady => &words.edit_not_ready,
        Refusal::Taken => &words.edit_taken,
        Refusal::Seat => &words.edit_seat,
        Refusal::Size => &words.edit_size,
        Refusal::Name => &words.edit_name,
        Refusal::Nothing => &words.edit_nothing,
    }
}

/// The name of a unit or building in a file, also if this game does not know it.
pub fn thing_name(kind: &str, data: &Data, text: &Text) -> String {
    match data.unit_id(kind) {
        Some(unit) => text.names.units[unit.0].clone(),
        None if kind == OIL_WELL => text.words.oil_well.clone(),
        None => match Site::named(kind) {
            Some(site) => text.names.buildings[site as usize].clone(),
            None => kind.to_owned(),
        },
    }
}

/// One problem in words the maker can act on.
pub fn problem(problem: &Problem, data: &Data, text: &Text) -> String {
    let words = &text.words;
    let seat = |seat: &u8| fill(&words.seat, &[&(seat + 1)]);
    let thing = |kind: &str| thing_name(kind, data, text);
    let said = match &problem.what {
        What::NoHq(it) => fill(&words.wrong_no_hq, &[&seat(it)]),
        What::ExtraHq(it) => fill(&words.wrong_extra_hq, &[&seat(it)]),
        What::HqWithoutSeat => words.wrong_hq_seat.clone(),
        What::BuildingGround(kind) => fill(&words.wrong_building_ground, &[&thing(kind)]),
        What::WellGround => words.wrong_well_ground.clone(),
        What::WellWithSeat => words.wrong_well_seat.clone(),
        What::Shut(kind) => fill(&words.wrong_shut, &[&thing(kind)]),
        What::Supply(it) => fill(&words.wrong_supply, &[&seat(it)]),
        What::OneExit(kind) => fill(&words.warn_one_exit, &[&thing(kind)]),
        What::UnitGround(kind) => fill(&words.wrong_unit_ground, &[&thing(kind)]),
        What::UnitOnBuilding(kind) => fill(&words.wrong_unit_building, &[&thing(kind)]),
        What::SeatsNotReady(count) => fill(&words.wrong_seats, &[count]),
        What::UnitNotReady(kind) => fill(&words.wrong_not_ready, &[&thing(kind)]),
        What::UnknownGround(sign) => fill(&words.wrong_unknown, &[sign]),
        What::UnknownUnit(kind) | What::UnknownBuilding(kind) => {
            fill(&words.wrong_unknown, &[kind])
        }
        What::Threatened(it) => fill(&words.warn_threatened, &[&seat(it)]),
        What::Uneven => words.warn_uneven.clone(),
    };
    match problem.tile {
        Some(tile) => fill(&words.wrong_at, &[&said, &(tile.x + 1), &(tile.y + 1)]),
        None => said,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bench() -> (Bench, Rig, Text) {
        let bench = Bench::new(maps::crossroads(), true, Path::new("/nowhere"));
        (bench, Rig::default(), Text::load())
    }

    #[test]
    fn a_drag_is_one_step_without_gaps() {
        let (mut bench, mut rig, text) = bench();
        bench.point(Some(Tile::new(0, 0)), &text);
        bench.press(&text);
        // A fast mouse skips tiles.
        bench.point(Some(Tile::new(6, 0)), &text);
        bench.point(None, &text);
        bench.point(Some(Tile::new(11, 0)), &text);
        bench.release(&text);
        let row = (0..12).map(|x| bench.map().terrain(Tile::new(x, 0)));
        assert!(row.into_iter().all(|land| land == Some(Terrain::Forest)));
        bench.tap(Tap::Undo, &mut rig, &text);
        assert_eq!(*bench.map(), maps::crossroads());
        assert_eq!(bench.tap(Tap::Undo, &mut rig, &text), After::Refused);
    }

    #[test]
    fn lines_work_by_drag_and_by_two_presses() {
        for drag in [true, false] {
            let (mut bench, mut rig, text) = bench();
            bench.tap(Tap::Form(Form::Rectangle), &mut rig, &text);
            bench.point(Some(Tile::new(4, 0)), &text);
            bench.press(&text);
            if !drag {
                bench.release(&text);
            }
            bench.point(Some(Tile::new(6, 1)), &text);
            assert_eq!(bench.aim().len(), 6);
            if !drag {
                bench.press(&text);
            }
            bench.release(&text);
            let forest = |tile: &Tile| bench.map().terrain(*tile) == Some(Terrain::Forest);
            let all = bench.map().tiles().map(|(tile, _)| tile);
            assert_eq!(all.filter(forest).count(), 6, "drag {drag}");
        }
    }

    #[test]
    fn removals_are_told_and_taken_back() {
        let (mut bench, mut rig, text) = bench();
        bench.tap(Tap::Land(Terrain::Mountain), &mut rig, &text);
        bench.point(Some(Tile::new(1, 5)), &text);
        bench.press(&text);
        bench.release(&text);
        assert_eq!(bench.removed.len(), 1);
        assert_eq!(bench.errors(), 1);
        assert_eq!(bench.tap(Tap::Play, &mut rig, &text), After::Refused);
        bench.tap(Tap::Undo, &mut rig, &text);
        assert!(bench.removed.is_empty() && bench.errors() == 0);
        assert_eq!(bench.tap(Tap::Play, &mut rig, &text), After::Play);
    }

    #[test]
    fn picking_takes_what_stands_there() {
        let (mut bench, _, _) = bench();
        for (x, y, tool) in [
            (3, 2, Tool::Unit),
            (1, 5, Tool::Building),
            (3, 1, Tool::Land),
        ] {
            bench.pointed = Some(Tile::new(x, y));
            bench.pick();
            assert_eq!(bench.tool, tool);
        }
        assert_eq!(bench.land, Terrain::Desert);
        assert_eq!(bench.data.unit_values(bench.unit).id, "tank");
    }

    #[test]
    fn every_problem_has_words() {
        let (bench, _, text) = bench();
        for found in &bench.problems {
            assert!(!problem(found, &bench.data, &text).contains("{}"));
        }
    }
}
