//! Random maps (10.26, 10.27).
use maps::{
    MapId, Problem, check, crossroads,
    edit::{Edit, Editor},
    random::{Amount, Choices, generate},
    read, start, write,
};
use rules::{
    board::Tile,
    data::{BUILT_IN, Building, Data, Terrain},
};

fn data() -> Data {
    Data::load(&BUILT_IN).unwrap()
}

fn choices(seed: u32) -> Choices {
    let sizes = [12, 16, 20, 24, 32, 48, 64, 96];
    let pick =
        |salt: u32, count: usize| (seed.wrapping_mul(2_654_435_761) >> salt) as usize % count;
    Choices {
        width: sizes[pick(3, 8)],
        height: sizes[pick(9, 8)],
        forest: Amount::ALL[pick(15, 4)],
        hills: Amount::ALL[pick(20, 4)],
        water: Amount::ALL[pick(24, 4)],
        buildings: true,
        units: true,
        seed,
    }
}

#[test]
fn random_maps_can_be_played_and_are_fair() {
    let data = data();
    for seed in 0..200 {
        let choices = choices(seed);
        let map = generate(&crossroads(), &choices, &data);
        let map = map.unwrap_or_else(|| panic!("no map for {choices:?}"));
        assert_eq!(map, generate(&crossroads(), &choices, &data).unwrap());
        assert_eq!((map.width(), map.height()), (choices.width, choices.height));
        assert_eq!(read(&write(&map)).as_ref(), Ok(&map));
        assert!(!check(&map, &data).iter().any(Problem::is_error));
        let start = start(&map, &data).unwrap();
        let turned = |tile: Tile| Tile::new(map.width() - 1 - tile.x, map.height() - 1 - tile.y);
        for (tile, land) in start.board.tiles() {
            assert_eq!(start.board.terrain(turned(tile)), Some(land));
        }
        assert_eq!(turned(start.seats[0].hq), start.seats[1].hq);
        for side in &start.seats {
            let kinds: Vec<Building> = side.buildings.iter().map(|(kind, _)| *kind).collect();
            assert!(kinds.contains(&Building::Barracks), "{choices:?}");
        }
        assert!(!start.board.wells().is_empty(), "{choices:?}");
        let many = |amount: Terrain| start.board.tiles().filter(|it| it.1 == amount).count();
        assert_eq!(many(Terrain::Forest) > 0, choices.forest != Amount::None);
        assert_eq!(many(Terrain::Water) > 0, choices.water != Amount::None);
    }
}

#[test]
fn land_alone_has_nothing_on_it_and_stays_editable() {
    let data = data();
    let choices = Choices {
        buildings: false,
        units: false,
        ..choices(5)
    };
    let mut editor = Editor::new(crossroads(), true);
    let map = generate(editor.map(), &choices, &data).unwrap();
    assert!(map.buildings().is_empty() && map.units().is_empty());
    editor.apply(&Edit::Replace(map.clone()), &data).unwrap();
    assert_eq!(*editor.map(), map);
    let id = MapId::parse("c405500ad5000001").unwrap();
    assert_eq!(
        (editor.map().id(), editor.map().name()),
        (&id, "Crossroads")
    );
    let tiles = vec![Tile::new(0, 0)];
    let terrain = Terrain::Desert;
    editor
        .apply(&Edit::Paint { tiles, terrain }, &data)
        .unwrap();
    assert!(editor.undo() && editor.undo());
    assert_eq!(*editor.map(), crossroads());
}
