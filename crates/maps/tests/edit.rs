//! Editing steps (10.19, 10.22, 10.24).
use maps::{
    Building, HQ, Map, MapId, OIL_WELL, Problem, SIDES, Unit, What, check, crossroads,
    edit::{
        BACKUP_EVERY, BRUSHES, Edit, Editor, Refusal, STEPS, Suggested, brush, fill, line,
        rectangle,
    },
    read, write,
};
use rules::{
    board::Tile,
    data::{BUILT_IN, Data, Terrain},
};

fn data() -> Data {
    Data::load(&BUILT_IN).unwrap()
}

fn empty(width: u8, height: u8) -> Map {
    let id = MapId::parse("0123456789abcdef").unwrap();
    Map::new(id, "Test", "Me", width, height).unwrap()
}

fn paint(tiles: Vec<Tile>, terrain: Terrain) -> Edit {
    Edit::Paint { tiles, terrain }
}

fn hq(x: u8, y: u8, seat: u8) -> Edit {
    let building = Building {
        kind: HQ.into(),
        seat: Some(seat),
    };
    let tile = Tile::new(x, y);
    Edit::Building { tile, building }
}

fn site(kind: &str, x: u8, y: u8, seat: Option<u8>) -> Edit {
    let kind = kind.into();
    let tile = Tile::new(x, y);
    let building = Building { kind, seat };
    Edit::Building { tile, building }
}

fn unit(kind: &str, x: u8, y: u8, seat: u8) -> Edit {
    let kind = kind.into();
    let tile = Tile::new(x, y);
    let unit = Unit { kind, seat };
    Edit::Unit { tile, unit }
}

#[test]
fn shapes_cover_the_right_tiles() {
    let map = empty(12, 12);
    let sizes = BRUSHES.map(|size| brush(&map, Tile::new(5, 5), size).len());
    assert_eq!(sizes, [1, 9, 25]);
    assert_eq!(brush(&map, Tile::new(0, 11), 5).len(), 9);
    let (a, b) = (Tile::new(7, 2), Tile::new(3, 4));
    assert_eq!(rectangle(&map, a, b).len(), 15);
    let thin = line(&map, a, b, 1);
    // No gap and nothing extra: one tile for each side step.
    assert_eq!(thin.len(), 7);
    assert!(thin.contains(&a) && thin.contains(&b));
    assert_eq!(line(&map, a, a, 1), [a]);
    assert_eq!(fill(&map, a).len(), 144);
}

#[test]
fn a_fill_stops_at_other_land_and_corners() {
    let mut editor = Editor::new(empty(12, 12), true);
    let wall = line(editor.map(), Tile::new(0, 4), Tile::new(11, 4), 1);
    editor
        .apply(&paint(wall, Terrain::Forest), &data())
        .unwrap();
    assert_eq!(fill(editor.map(), Tile::new(3, 0)).len(), 48);
    assert_eq!(fill(editor.map(), Tile::new(3, 4)).len(), 12);
}

#[test]
fn a_stroke_with_its_removals_is_one_step() {
    let data = data();
    let mut editor = Editor::new(crossroads(), true);
    editor.begin();
    let mut seen = 0;
    for y in 0..12 {
        let row = rectangle(editor.map(), Tile::new(0, y), Tile::new(3, y));
        seen += editor
            .apply(&paint(row, Terrain::Mountain), &data)
            .unwrap()
            .len();
    }
    assert!(!editor.can_undo(), "the brush is still down");
    // Tanks and the HQ cannot be on mountains. Infantry can.
    let removed = editor.end();
    let mut kinds: Vec<_> = removed.iter().map(|gone| gone.kind.as_str()).collect();
    kinds.sort();
    assert_eq!((kinds, seen), (vec!["hq", "tank", "tank"], 3));
    assert!(editor.undo());
    assert_eq!(*editor.map(), crossroads());
    assert!(!editor.undo() && editor.redo());
    assert_eq!(editor.map().buildings().len(), 1);
}

#[test]
fn an_hq_moves_and_owners_change() {
    let data = data();
    let mut editor = Editor::new(empty(12, 12), false);
    editor.apply(&hq(1, 1, 0), &data).unwrap();
    editor.apply(&hq(2, 2, 0), &data).unwrap();
    assert_eq!(editor.map().buildings().len(), 1);
    editor.apply(&hq(9, 9, 1), &data).unwrap();
    // Taking over the other HQ leaves its new owner with one.
    let owner = |x, y, seat| Edit::Owner {
        tile: Tile::new(x, y),
        seat: Some(seat),
    };
    editor.apply(&owner(9, 9, 0), &data).unwrap();
    let left: Vec<_> = editor.map().buildings().keys().copied().collect();
    assert_eq!(left, [Tile::new(9, 9)]);
    assert_eq!(editor.apply(&owner(0, 0, 0), &data), Err(Refusal::Nothing));
    assert_eq!(editor.apply(&owner(9, 9, 2), &data), Err(Refusal::Seat));
}

#[test]
fn neutral_sites_and_oil_wells_belong_to_nobody() {
    let data = data();
    let mut editor = Editor::new(empty(12, 12), false);
    let mut apply = |edit: Edit| editor.apply(&edit, &data).map(|_| ());
    assert_eq!(apply(site("city", 2, 2, None)), Ok(()));
    let owner = |x, y, seat| Edit::Owner {
        tile: Tile::new(x, y),
        seat,
    };
    assert_eq!(apply(owner(2, 2, Some(1))), Ok(()));
    assert_eq!(apply(owner(2, 2, None)), Ok(()));
    assert_eq!(apply(site(OIL_WELL, 4, 4, None)), Ok(()));
    assert_eq!(apply(site(OIL_WELL, 5, 5, Some(0))), Err(Refusal::Seat));
    assert_eq!(apply(owner(4, 4, Some(0))), Err(Refusal::Nothing));
    // Units may start on an Oil Well, but not on a neutral building.
    assert_eq!(apply(unit("tank", 4, 4, 1)), Ok(()));
    assert_eq!(apply(unit("tank", 2, 2, 1)), Err(Refusal::Taken));
    assert_eq!(apply(site(HQ, 7, 7, None)), Err(Refusal::Seat));
    // Hills carry an Oil Well but no building.
    let removed = editor.apply(
        &paint(vec![Tile::new(2, 2), Tile::new(4, 4)], Terrain::Hill),
        &data,
    );
    assert_eq!(removed.unwrap().len(), 1);
}

#[test]
fn what_a_match_refuses_cannot_be_placed() {
    let data = data();
    let mut editor = Editor::new(empty(12, 12), false);
    let peak = vec![Tile::new(3, 3)];
    editor
        .apply(&paint(peak, Terrain::Mountain), &data)
        .unwrap();
    editor.apply(&hq(1, 1, 0), &data).unwrap();
    editor.apply(&unit("infantry", 2, 2, 0), &data).unwrap();
    for (edit, why) in [
        (unit("tank", 3, 3, 0), Refusal::Ground),
        (hq(3, 3, 0), Refusal::Ground),
        (unit("tank", 1, 1, 1), Refusal::Taken),
        (hq(2, 2, 1), Refusal::Taken),
        (unit("tank", 12, 1, 0), Refusal::Outside),
        (unit("walker", 1, 2, 0), Refusal::NotReady),
        (unit("tank", 1, 2, 2), Refusal::Seat),
        (Edit::Rename("  ".into()), Refusal::Name),
    ] {
        assert_eq!(editor.apply(&edit, &data), Err(why), "{edit:?}");
    }
    assert!(editor.apply(&unit("infantry", 3, 3, 0), &data).is_ok());
}

#[test]
fn a_new_size_moves_everything_along() {
    let data = data();
    let mut editor = Editor::new(crossroads(), true);
    let resize = |west, north, east, south| Edit::Resize {
        west,
        north,
        east,
        south,
    };
    assert_eq!(
        editor.apply(&resize(-1, 0, 0, 0), &data),
        Err(Refusal::Size)
    );
    assert_eq!(
        editor.apply(&resize(99, 0, 0, 0), &data),
        Err(Refusal::Size)
    );
    editor.apply(&resize(2, 0, 0, 3), &data).unwrap();
    let map = editor.map();
    assert_eq!((map.width(), map.height()), (14, 15));
    assert!(map.buildings().contains_key(&Tile::new(3, 5)));
    let removed = editor.apply(&resize(-2, 0, 0, -3), &data).unwrap();
    assert_eq!((removed.len(), editor.map()), (0, &crossroads()));
    editor.apply(&resize(0, 0, 2, 0), &data).unwrap();
    let removed = editor.apply(&resize(-2, 0, 0, 0), &data).unwrap();
    assert_eq!(removed.len(), 3, "the HQ and two Infantry were at the edge");
}

#[test]
fn saving_and_backups() {
    let data = data();
    let mut editor = Editor::new(crossroads(), true);
    assert!(editor.is_saved() && !editor.wait(BACKUP_EVERY));
    editor.apply(&Edit::Rename("Other".into()), &data).unwrap();
    assert!(!editor.is_saved());
    // The time already passed, so new work is kept at once and then every three minutes.
    assert!(editor.wait(1) && !editor.wait(BACKUP_EVERY));
    editor.apply(&Edit::Rename("Third".into()), &data).unwrap();
    assert!(editor.wait(1));
    editor.saved(7);
    assert!(editor.is_saved() && !editor.wait(BACKUP_EVERY));
    // Undo goes back past the save, and the map keeps its number.
    editor.undo();
    assert_eq!((editor.map().name(), editor.map().version()), ("Other", 7));
    assert!(!editor.is_saved());
    editor.redo();
    assert!(editor.is_saved());
}

/// A small generator, so the crate needs no other one.
struct Random(u64);

impl Random {
    fn below(&mut self, limit: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        ((self.0 >> 16) % limit as u64) as usize
    }
}

#[test]
fn random_edits_undo_and_redo_exactly() {
    let data = data();
    for seed in 1..=150 {
        let mut random = Random(0x9e37_79b9_7f4a_7c15_u64.wrapping_mul(seed));
        let mut editor = Editor::new(crossroads(), true);
        let mut before = vec![editor.map().clone()];
        for _ in 0..140 {
            let map = editor.map().clone();
            let tile = |random: &mut Random| {
                let x = random.below(usize::from(map.width()) + 1) as u8;
                Tile::new(x, random.below(usize::from(map.height()) + 1) as u8)
            };
            let (a, b) = (tile(&mut random), tile(&mut random));
            let seat = random.below(3) as u8;
            let terrain = Terrain::ALL[random.below(Terrain::ALL.len())];
            let size = BRUSHES[random.below(3)];
            let kind = &data.units[random.below(data.units.len())].id;
            let mut side = || random.below(7) as i16 - 3;
            let sides = [side(), side(), side(), side()];
            let edit = match random.below(9) {
                0 => paint(brush(&map, a, size), terrain),
                1 => paint(line(&map, a, b, size), terrain),
                2 => paint(rectangle(&map, a, b), terrain),
                3 => paint(fill(&map, a), terrain),
                4 if random.below(3) == 0 => hq(a.x, a.y, seat),
                4 => {
                    let kinds = [
                        "barracks",
                        "factory",
                        "airfield",
                        "naval_yard",
                        "refinery",
                        "radar",
                        OIL_WELL,
                    ];
                    let kind = kinds[random.below(kinds.len())];
                    site(kind, a.x, a.y, Some(seat).filter(|seat| *seat < 2))
                }
                5 if random.below(4) == 0 => {
                    let all = Suggested::ALL;
                    let start = all[random.below(all.len())];
                    Edit::Start {
                        tile: a,
                        seat,
                        start,
                    }
                }
                5 => unit(kind, a.x, a.y, seat),
                6 => {
                    let seat = Some(seat).filter(|seat| *seat < 2);
                    Edit::Owner { tile: a, seat }
                }
                7 => Edit::Erase {
                    tiles: brush(&map, a, size),
                },
                _ => {
                    let [west, north, east, south] = sides;
                    Edit::Resize {
                        west,
                        north,
                        east,
                        south,
                    }
                }
            };
            let result = editor.apply(&edit, &data);
            if *editor.map() == map {
                continue;
            }
            assert!(result.is_ok(), "a refused edit changed the map");
            let now = editor.map();
            assert!(SIDES.contains(&now.width()) && SIDES.contains(&now.height()));
            assert_eq!(read(&write(now)).as_ref(), Ok(now));
            // Only a neighbor or the whole map can be wrong after editing, never the tile itself.
            for problem in check(now, &data) {
                let shut = matches!(
                    problem.what,
                    What::Shut(_) | What::NoWater | What::CutOff(_)
                );
                assert!(
                    !problem.is_error() || problem.tile.is_none() || shut,
                    "{edit:?} left {problem:?}"
                );
            }
            before.push(now.clone());
        }
        let last = before.len() - 1;
        let steps = last.min(STEPS);
        for step in 1..=steps {
            assert!(editor.undo());
            assert_eq!(*editor.map(), before[last - step]);
        }
        assert!(!editor.undo());
        for step in (0..steps).rev() {
            assert!(editor.redo());
            assert_eq!(*editor.map(), before[last - step]);
        }
        assert!(!editor.redo());
    }
}

/// Two of the same start, far apart on open land, make a map that can be played at once.
#[test]
fn every_suggested_start_can_be_played() {
    let data = data();
    for start in Suggested::ALL {
        let mut editor = Editor::new(empty(24, 24), false);
        // Only the coastal one needs it.
        let lake = paint(
            rectangle(editor.map(), Tile::new(7, 7), Tile::new(16, 16)),
            Terrain::Water,
        );
        editor.apply(&lake, &data).unwrap();
        for (seat, tile) in [(0, Tile::new(4, 4)), (1, Tile::new(19, 19))] {
            let edit = Edit::Start { tile, seat, start };
            editor.apply(&edit, &data).unwrap();
        }
        let map = editor.map();
        assert_eq!(map.buildings().len(), 2 * (1 + start.buildings().len()));
        assert_eq!(map.units().len(), 2 * start.units().len());
        let errors = check(map, &data).into_iter().filter(Problem::is_error);
        assert_eq!(errors.count(), 0, "{start:?}");
        assert!((0..3).all(|_| editor.undo()) && !editor.undo());
    }
}

#[test]
fn ships_need_water_and_aircraft_need_nothing() {
    let data = data();
    let mut editor = Editor::new(empty(12, 12), false);
    let sea = paint(
        rectangle(editor.map(), Tile::new(0, 0), Tile::new(3, 3)),
        Terrain::Water,
    );
    editor.apply(&sea, &data).unwrap();
    let mut apply = |edit: &Edit| editor.apply(edit, &data).map(|_| ());
    assert_eq!(apply(&unit("tank", 1, 1, 0)), Err(Refusal::Ground));
    assert_eq!(apply(&unit("cruiser", 6, 6, 0)), Err(Refusal::Ground));
    assert_eq!(apply(&unit("cruiser", 1, 1, 0)), Ok(()));
    assert_eq!(apply(&unit("fighter", 2, 2, 0)), Ok(()));
    assert_eq!(
        apply(&site("naval_yard", 6, 6, Some(0))),
        Err(Refusal::NoWater)
    );
    assert_eq!(apply(&site("naval_yard", 4, 2, Some(0))), Ok(()));
    // An aircraft starts above whatever is there.
    assert_eq!(apply(&site("city", 7, 7, Some(1))), Ok(()));
    assert_eq!(apply(&unit("fighter", 7, 7, 0)), Ok(()));
    assert_eq!(apply(&unit("tank", 7, 7, 0)), Err(Refusal::Taken));
    // Drained land takes the ship along, but the building stays to be seen as an error.
    let dry = paint(
        rectangle(editor.map(), Tile::new(0, 0), Tile::new(3, 3)),
        Terrain::Plains,
    );
    let removed = editor.apply(&dry, &data).unwrap();
    assert_eq!(removed.len(), 1);
    let wrong = check(editor.map(), &data);
    assert!(wrong.iter().any(|it| it.what == What::NoWater));
}

#[test]
fn a_seat_that_goes_leaves_its_buildings_to_nobody() {
    let data = data();
    let mut editor = Editor::new(empty(24, 24), false);
    let three = Edit::Seats(3);
    assert_eq!(editor.apply(&three, &data), Ok(Vec::new()));
    let (tile, start) = (Tile::new(12, 12), Suggested::Standard);
    let place = Edit::Start {
        tile,
        seat: 2,
        start,
    };
    editor.apply(&place, &data).unwrap();
    let removed = editor.apply(&Edit::Seats(2), &data).unwrap();
    assert_eq!(removed.len(), 1 + start.units().len());
    assert!(editor.map().units().is_empty());
    let left: Vec<_> = editor.map().buildings().values().collect();
    assert_eq!(left.len(), start.buildings().len());
    assert!(left.iter().all(|it| it.seat.is_none()));
    assert!(editor.undo());
    assert_eq!((editor.map().seats(), editor.map().units().len()), (3, 3));
    for wrong in [1, 9] {
        assert_eq!(
            editor.apply(&Edit::Seats(wrong), &data),
            Err(Refusal::Seats)
        );
    }
}
