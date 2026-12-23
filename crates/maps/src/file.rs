//! Map files as text (13.31): RON with rows of symbols, one object on a line, always written the
//! same way, so two versions can be compared.
//!
//! Every file counts as hostile. Reading limits its size first, checks each value and never trusts
//! a length, a name or a place.

use alloc::{
    collections::BTreeMap,
    format,
    string::{String, ToString},
    vec::Vec,
};
use core::fmt;

use rules::{board::Tile, data::Terrain};
use serde::Deserialize;

use crate::{Building, Ground, MAKERS, Map, MapId, SEATS, SIDES, Unit, text_is_fine};

/// Raise this with every change of the format, and add the step from the one before to [`read`].
/// Later formats bring heights, bridges and team areas.
pub const FORMAT: u32 = 1;
/// Bytes. The largest map with a unit on every tile takes less than half.
pub const LARGEST: usize = 1024 * 1024;
/// Letters in the name of a kind of unit or building.
const KIND_LENGTH: usize = 40;

const SYMBOLS: [(Terrain, char); 10] = [
    (Terrain::Plains, '.'),
    (Terrain::Road, '='),
    (Terrain::Forest, 'f'),
    (Terrain::Swamp, 's'),
    (Terrain::Desert, ':'),
    (Terrain::Beach, 'b'),
    (Terrain::Hill, 'h'),
    (Terrain::Mountain, '^'),
    (Terrain::Urban, 'u'),
    (Terrain::Water, '~'),
];

/// Why a file is refused. Nothing of it is used then.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReadError {
    TooLarge,
    /// Not a map, or damaged, with what is wrong and where.
    NotAMap(String),
    /// Made by a newer version of the game.
    Newer(u32),
}

impl fmt::Display for ReadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooLarge => f.write_str("the file is too large for a map"),
            Self::NotAMap(why) => write!(f, "the map is damaged: {why}"),
            Self::Newer(format) => {
                write!(
                    f,
                    "the map is from a newer version of the game, format {format}"
                )
            }
        }
    }
}

impl core::error::Error for ReadError {}

/// Read first, since other formats may differ in everything else.
#[derive(Deserialize)]
#[serde(rename = "Map")]
struct Front {
    format: u32,
}

#[derive(Deserialize)]
#[serde(rename = "Map", deny_unknown_fields)]
struct File {
    #[serde(rename = "format")]
    _format: u32,
    id: String,
    version: u32,
    name: String,
    maker: String,
    earlier: Vec<String>,
    seats: u8,
    width: u8,
    height: u8,
    terrain: Vec<String>,
    buildings: Vec<FileBuilding>,
    units: Vec<FileUnit>,
    /// Kept free for scenarios.
    triggers: Vec<String>,
}

#[derive(Deserialize)]
#[serde(rename = "Building", deny_unknown_fields)]
struct FileBuilding {
    kind: String,
    /// Counted from 1.
    seat: Option<u8>,
    x: u8,
    y: u8,
}

#[derive(Deserialize)]
#[serde(rename = "Unit", deny_unknown_fields)]
struct FileUnit {
    kind: String,
    /// Counted from 1.
    seat: u8,
    x: u8,
    y: u8,
}

fn wrong<T>(why: impl Into<String>) -> Result<T, ReadError> {
    Err(ReadError::NotAMap(why.into()))
}

/// Reads a map of this or an older format. It may still break the rules of the game, which
/// [`check`](crate::check()) finds.
pub fn read(text: &str) -> Result<Map, ReadError> {
    if text.len() > LARGEST {
        return Err(ReadError::TooLarge);
    }
    let damaged = |error: ron::error::SpannedError| {
        // The parser may quote what it found, which can be long.
        let what: String = error.code.to_string().chars().take(120).collect();
        ReadError::NotAMap(format!("line {}: {what}", error.span.start.line))
    };
    let front: Front = ron::from_str(text).map_err(damaged)?;
    match front.format {
        // The step from format 1 to 2 will stand here.
        FORMAT => build(ron::from_str(text).map_err(damaged)?),
        0 => wrong("format 0 does not exist"),
        newer => Err(ReadError::Newer(newer)),
    }
}

fn build(file: File) -> Result<Map, ReadError> {
    let Some(id) = MapId::parse(&file.id) else {
        return wrong("the ID is not sixteen of 0-9 and a-f");
    };
    if !SIDES.contains(&file.width) || !SIDES.contains(&file.height) {
        let (width, height) = (file.width, file.height);
        return wrong(format!("a size of {width} × {height} is not allowed"));
    }
    if !SEATS.contains(&file.seats) {
        return wrong(format!("{} seats are not allowed", file.seats));
    }
    if file.earlier.len() > MAKERS {
        return wrong("too many earlier makers");
    }
    let texts = [&file.name, &file.maker];
    if !texts
        .into_iter()
        .chain(&file.earlier)
        .all(|text| text_is_fine(text))
    {
        return wrong("a name is empty, too long or has signs that cannot be shown");
    }
    if !file.triggers.is_empty() {
        return wrong("triggers do not exist yet");
    }

    if file.terrain.len() != usize::from(file.height) {
        return wrong(format!(
            "{} rows instead of {}",
            file.terrain.len(),
            file.height
        ));
    }
    let mut ground = Vec::new();
    for (row, symbols) in file.terrain.iter().enumerate() {
        // Every symbol takes one byte, so this is checked before anything is copied.
        if !symbols.bytes().all(|byte| byte.is_ascii_graphic()) || symbols.contains(['"', '\\']) {
            return wrong(format!("row {} has signs that are no terrain", row + 1));
        }
        if symbols.len() != usize::from(file.width) {
            return wrong(format!(
                "row {} has {} tiles instead of {}",
                row + 1,
                symbols.len(),
                file.width
            ));
        }
        ground.extend(symbols.chars().map(|symbol| {
            let known = SYMBOLS.iter().find(|(_, it)| *it == symbol);
            known.map_or(Ground::Unknown(symbol), |(terrain, _)| {
                Ground::Land(*terrain)
            })
        }));
    }

    let mut map = Map {
        id,
        version: file.version,
        name: file.name,
        maker: file.maker,
        earlier: file.earlier,
        seats: file.seats,
        width: file.width,
        ground,
        buildings: BTreeMap::new(),
        units: BTreeMap::new(),
    };
    for building in file.buildings {
        let tile = object(&map, &building.kind, building.x, building.y)?;
        let seat = match building.seat {
            Some(seat) => Some(seat_index(&map, seat)?),
            None => None,
        };
        let kind = building.kind;
        if map
            .buildings
            .insert(tile, Building { kind, seat })
            .is_some()
        {
            return wrong(format!("two buildings at {}, {}", tile.x, tile.y));
        }
    }
    for unit in file.units {
        let tile = object(&map, &unit.kind, unit.x, unit.y)?;
        let seat = seat_index(&map, unit.seat)?;
        let kind = unit.kind;
        if map.units.insert(tile, Unit { kind, seat }).is_some() {
            return wrong(format!("two units at {}, {}", tile.x, tile.y));
        }
    }
    Ok(map)
}

/// The tile of an object, if its name and place can be true.
fn object(map: &Map, kind: &str, x: u8, y: u8) -> Result<Tile, ReadError> {
    let plain = |byte: u8| matches!(byte, b'a'..=b'z' | b'0'..=b'9' | b'_');
    if kind.is_empty() || kind.len() > KIND_LENGTH || !kind.bytes().all(plain) {
        return wrong("a unit or building has a name that cannot be one");
    }
    let tile = Tile::new(x, y);
    match map.holds(tile) {
        true => Ok(tile),
        false => wrong(format!("something stands at {x}, {y}, outside the map")),
    }
}

fn seat_index(map: &Map, seat: u8) -> Result<u8, ReadError> {
    match (1..=map.seats).contains(&seat) {
        true => Ok(seat - 1),
        false => wrong(format!("seat {seat} does not exist")),
    }
}

/// The whole file. Reading it gives the same map, and writing that gives the same text.
pub fn write(map: &Map) -> String {
    let quoted = |text: &str| {
        let text = text.replace('\\', "\\\\").replace('"', "\\\"");
        format!("\"{text}\"")
    };
    let mut lines = Vec::new();
    lines.push("(".to_string());
    lines.push(format!("    format: {FORMAT},"));
    lines.push(format!("    id: {},", quoted(map.id.as_str())));
    lines.push(format!("    version: {},", map.version));
    lines.push(format!("    name: {},", quoted(&map.name)));
    lines.push(format!("    maker: {},", quoted(&map.maker)));
    let earlier: Vec<String> = map.earlier.iter().map(|name| quoted(name)).collect();
    lines.push(format!("    earlier: [{}],", earlier.join(", ")));
    lines.push(format!("    seats: {},", map.seats));
    lines.push(format!("    width: {},", map.width));
    lines.push(format!("    height: {},", map.height()));
    lines.push("    terrain: [".to_string());
    for row in map.ground.chunks(map.width.into()) {
        let symbols: String = row.iter().map(|ground| symbol(*ground)).collect();
        lines.push(format!("        \"{symbols}\","));
    }
    lines.push("    ],".to_string());
    // Rows from north to south, like the terrain.
    let by_row = |tile: &Tile| (tile.y, tile.x);
    lines.push("    buildings: [".to_string());
    let mut buildings: Vec<_> = map.buildings.iter().collect();
    buildings.sort_by_key(|(tile, _)| by_row(tile));
    for (tile, building) in buildings {
        let seat = match building.seat {
            Some(seat) => format!("Some({})", seat + 1),
            None => "None".to_string(),
        };
        let (kind, Tile { x, y }) = (&building.kind, tile);
        lines.push(format!(
            "        (kind: \"{kind}\", seat: {seat}, x: {x}, y: {y}),"
        ));
    }
    lines.push("    ],".to_string());
    lines.push("    units: [".to_string());
    let mut units: Vec<_> = map.units.iter().collect();
    units.sort_by_key(|(tile, _)| by_row(tile));
    for (tile, unit) in units {
        let (kind, seat, Tile { x, y }) = (&unit.kind, unit.seat + 1, tile);
        lines.push(format!(
            "        (kind: \"{kind}\", seat: {seat}, x: {x}, y: {y}),"
        ));
    }
    lines.push("    ],".to_string());
    lines.push("    triggers: [],".to_string());
    lines.push(")".to_string());
    lines.join("\n") + "\n"
}

fn symbol(ground: Ground) -> char {
    match ground {
        Ground::Land(terrain) => {
            let found = SYMBOLS.iter().find(|(it, _)| *it == terrain);
            found.expect("every terrain has a symbol").1
        }
        Ground::Unknown(symbol) => symbol,
    }
}
