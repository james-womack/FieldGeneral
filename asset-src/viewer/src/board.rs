//! A patch of board made of tiles, edges and props from `assets/models/terrain.ron`. The choices
//! depend on the seed and the tile only, so the same map always looks the same. The game can follow
//! the same steps.

use bevy::{
    gltf::{Gltf, GltfMesh},
    prelude::*,
};
use serde::Deserialize;

type Sides = (bool, bool, bool, bool);

#[derive(Deserialize)]
pub struct Piece {
    pub mesh: String,
    file: String,
    terrain: String,
    kind: String,
    /// The edges this piece joins at rest: +X, +Z, -X, -Z.
    sides: Sides,
    weight: f32,
    /// How many quarter turns look right, 4 for open ground.
    turns: u32,
    /// Height of the ground in the middle, where a unit stands.
    #[serde(default)]
    stand: f32,
}

#[derive(Deserialize)]
struct Loose {
    mesh: String,
    file: String,
    scale: (f32, f32),
}

#[derive(Deserialize)]
struct Scatter {
    terrain: String,
    count: (u32, u32),
    props: Vec<(String, f32)>,
}

#[derive(Deserialize, Resource)]
pub struct Land {
    /// Height of one elevation level, and of water below the land around it, in tiles.
    level: f32,
    water: f32,
    /// Terrains whose fringe lies over those further right.
    spread: Vec<String>,
    pieces: Vec<Piece>,
    props: Vec<Loose>,
    scatter: Vec<Scatter>,
}

/// Rows of letters for terrain and of digits for elevation. It lays itself out once loaded.
#[derive(Component, Clone)]
pub struct Patch {
    pub ground: &'static [&'static str],
    pub heights: &'static [&'static str],
    pub seed: u32,
    /// Show the looks of a terrain in order, on every second tile, instead of random ones.
    pub parade: bool,
}

#[derive(Resource)]
pub struct Paper(Handle<StandardMaterial>, Vec<(String, Handle<Gltf>)>);

const NAMES: [(char, &str); 11] = [
    ('p', "Plains"),
    ('r', "Road"),
    ('f', "Forest"),
    ('s', "Swamp"),
    ('d', "Desert"),
    ('b', "Beach"),
    ('h', "Hill"),
    ('m', "Mountain"),
    ('u', "Urban"),
    ('w', "Water"),
    ('=', "Bridge"),
];

/// East, south, west and north, in the order of clockwise quarter turns seen from above.
const WAYS: [(i32, i32); 4] = [(1, 0), (0, 1), (-1, 0), (0, -1)];

impl Patch {
    fn terrain(&self, x: i32, z: i32) -> Option<&'static str> {
        let row = self.ground.get(usize::try_from(z).ok()?)?;
        let letter = row.chars().nth(usize::try_from(x).ok()?)?;
        NAMES.iter().find(|(it, _)| *it == letter).map(|it| it.1)
    }

    fn level(&self, x: i32, z: i32) -> Option<i32> {
        self.terrain(x, z)?;
        let row = self.heights.get(z as usize);
        let digit = row.and_then(|row| row.chars().nth(x as usize)?.to_digit(10));
        Some(digit.unwrap_or(0) as i32)
    }

    pub fn middle(&self) -> Vec2 {
        Vec2::new(
            self.ground[0].len() as f32 - 1.,
            self.ground.len() as f32 - 1.,
        ) / 2.
    }

    /// The look of open ground and its quarter turns.
    fn pick<'a>(&self, land: &'a Land, name: &str, x: i32, z: i32) -> Option<(&'a Piece, usize)> {
        let fits = land.pieces.iter();
        let fits = fits.filter(|it| it.kind == "ground" && it.terrain == name);
        let fits: Vec<_> = fits.map(|it| (it, it.weight)).collect();
        if self.parade && name != "Plains" {
            let at = (x / 2 + z / 2 * (self.ground[0].len() as i32 / 2 + 1)) as usize;
            return Some((fits[at % fits.len()].0, 0));
        }
        let piece = pick(&fits, chance(self, x, z, 1))?;
        let turn = if piece.turns == 4 {
            chance(self, x, z, 2) * 4.
        } else {
            0.
        };
        Some((piece, turn as usize))
    }

    /// The ground at a tile, measured from the middle of the patch.
    pub fn place(&self, land: &Land, x: i32, z: i32) -> Vec3 {
        let mut y = self.level(x, z).unwrap_or(0) as f32 * land.level;
        if self.terrain(x, z) == Some("Water") {
            y += land.water;
        }
        let ground = self.terrain(x, z).and_then(|it| self.pick(land, it, x, z));
        y += ground.map_or(0., |it| it.0.stand);
        let middle = self.middle();
        Vec3::new(x as f32 - middle.x, y, z as f32 - middle.y)
    }
}

/// An even value from 0 to 1 that depends on the tile, the seed and what it is for.
fn chance(patch: &Patch, x: i32, z: i32, salt: u32) -> f32 {
    let mut h = patch.seed.wrapping_mul(0x9e37_79b9) ^ salt.wrapping_mul(0x85eb_ca6b);
    for part in [x as u32, z as u32] {
        h = (h ^ part).wrapping_mul(0xc2b2_ae35);
        h ^= h >> 15;
    }
    h = h.wrapping_mul(0x27d4_eb2f);
    h ^= h >> 13;
    (h & 0xffff) as f32 / 65536.
}

fn pick<T>(all: &[(T, f32)], at: f32) -> Option<&T> {
    let mut left = at * all.iter().map(|it| it.1).sum::<f32>();
    let found = all.iter().find(|it| {
        left -= it.1;
        left < 0.
    });
    found.or(all.last()).map(|it| &it.0)
}

pub fn prepare(
    mut commands: Commands,
    server: Res<AssetServer>,
    mut looks: ResMut<Assets<StandardMaterial>>,
) {
    let path = crate::root().join("models/terrain.ron");
    let text = std::fs::read_to_string(&path).expect("terrain.ron");
    let land: Land = ron::from_str(&text).unwrap_or_else(|e| panic!("terrain.ron: {e}"));
    let files = land.pieces.iter().map(|it| &it.file);
    let mut files: Vec<String> = files
        .chain(land.props.iter().map(|it| &it.file))
        .cloned()
        .collect();
    files.sort();
    files.dedup();
    let files = files.into_iter().map(|it| (it.clone(), server.load(it)));
    // One material for all of it. The colors are in the meshes.
    let look = looks.add(StandardMaterial {
        perceptual_roughness: 0.95,
        reflectance: 0.2,
        ..default()
    });
    commands.insert_resource(Paper(look, files.collect()));
    commands.insert_resource(land);
}

pub fn lay(
    mut commands: Commands,
    patches: Query<(Entity, &Patch), Without<Children>>,
    land: Res<Land>,
    paper: Res<Paper>,
    files: Res<Assets<Gltf>>,
    shapes: Res<Assets<GltfMesh>>,
) {
    for (root, patch) in &patches {
        if paper.1.iter().any(|(_, file)| files.get(file).is_none()) {
            return;
        }
        let mut spawn = |file: &str, mesh: &str, place: Transform| {
            let file = paper.1.iter().find(|it| it.0 == file).expect("listed file");
            let shape = &files.get(&file.1).expect("loaded").named_meshes[mesh];
            let shape = shapes.get(shape).expect("loaded with its file");
            commands.entity(root).with_child((
                Mesh3d(shape.primitives[0].mesh.clone()),
                MeshMaterial3d(paper.0.clone()),
                place,
            ));
        };
        let find = |kind: &str, terrain: &str, sides: [bool; 4], at: f32, turned: f32| {
            let mut fits = vec![];
            for piece in &land.pieces {
                if piece.kind != kind || (!terrain.is_empty() && piece.terrain != terrain) {
                    continue;
                }
                let (a, b, c, d) = piece.sides;
                // A quarter turn clockwise moves east to south.
                for turn in 0..4 {
                    let own = [a, b, c, d];
                    if (0..4).all(|i| own[i] == sides[(i + turn) % 4]) {
                        let turn = if piece.turns == 4 {
                            (turned * 4.) as usize
                        } else {
                            turn
                        };
                        fits.push(((piece, turn), piece.weight));
                        break;
                    }
                }
            }
            pick(&fits, at).copied()
        };
        let quarter =
            |turn: usize| Quat::from_rotation_y(-(turn as f32) * std::f32::consts::FRAC_PI_2);
        let (width, height) = (patch.ground[0].len() as i32, patch.ground.len() as i32);
        // Roads and bridges take the ground of the land beside them.
        let under = |x: i32, z: i32| {
            let own = patch.terrain(x, z)?;
            if own != "Road" {
                return Some(own);
            }
            let near = (-2..=2).flat_map(|dz| (-2..=2).map(move |dx| (dx, dz)));
            let desert = near.map(|(dx, dz)| patch.terrain(x + dx, z + dz));
            let (sand, green) = desert.fold((0, 0), |(a, b), it| match it {
                Some("Desert" | "Beach") => (a + 1, b),
                Some("Plains" | "Forest" | "Swamp" | "Hill") => (a, b + 1),
                _ => (a, b),
            });
            Some(if sand > green { "Desert" } else { "Plains" })
        };
        for (x, z) in (0..height).flat_map(|z| (0..width).map(move |x| (x, z))) {
            let own = patch.terrain(x, z).expect("inside");
            let mut at = Transform::from_translation(patch.place(&land, x, z));
            // Pieces start at the level of the tile, not where its unit stands.
            at.translation.y = patch.level(x, z).unwrap_or(0) as f32 * land.level;
            if own == "Water" {
                at.translation.y += land.water;
            }
            let luck = |salt: u32| chance(patch, x, z, salt);
            let side = |test: &dyn Fn(&str) -> bool| {
                WAYS.map(|(dx, dz)| patch.terrain(x + dx, z + dz).is_none_or(test))
            };
            let wet = |it: &str| it == "Water" || it == "Bridge";
            if wet(own) {
                let mut low = at;
                if own == "Bridge" {
                    low.translation.y += land.water;
                }
                if let Some((piece, turn)) = find("water", "", side(&wet), luck(1), luck(2)) {
                    spawn(&piece.file, &piece.mesh, low.with_rotation(quarter(turn)));
                }
                for turn in 0..4 {
                    // The corner between this way and the next one.
                    let ((ax, az), (bx, bz)) = (WAYS[turn], WAYS[(turn + 1) % 4]);
                    let dry = |x: i32, z: i32| patch.terrain(x, z).is_some_and(|it| !wet(it));
                    if !dry(x + ax, z + az)
                        && !dry(x + bx, z + bz)
                        && dry(x + ax + bx, z + az + bz)
                        && let Some((piece, _)) = find("point", "", [false; 4], luck(3), 0.)
                    {
                        spawn(&piece.file, &piece.mesh, low.with_rotation(quarter(turn)));
                    }
                }
                if own == "Bridge" {
                    // The deck runs toward land or more deck.
                    let deck = |x: i32, z: i32| patch.terrain(x, z).is_none_or(|it| it != "Water");
                    let along = usize::from(!(deck(x + 1, z) && deck(x - 1, z)));
                    for kind in ["deck", "pier"] {
                        if let Some((piece, _)) = find(kind, "", [false; 4], luck(4), 0.) {
                            spawn(&piece.file, &piece.mesh, at.with_rotation(quarter(along)));
                        }
                    }
                    for turn in [along + 1, along + 3] {
                        let (dx, dz) = WAYS[turn % 4];
                        if patch.terrain(x + dx, z + dz) != Some("Bridge")
                            && let Some((piece, _)) = find("rail", "", [false; 4], luck(5), 0.)
                        {
                            spawn(&piece.file, &piece.mesh, at.with_rotation(quarter(turn)));
                        }
                    }
                }
                continue;
            }
            let base = under(x, z).expect("inside");
            let ground = patch.pick(&land, base, x, z);
            let ground = ground.or_else(|| patch.pick(&land, "Plains", x, z));
            if let Some((piece, turn)) = ground {
                spawn(&piece.file, &piece.mesh, at.with_rotation(quarter(turn)));
            }
            if own == "Road" {
                let joins = WAYS.map(|(dx, dz)| {
                    matches!(
                        patch.terrain(x + dx, z + dz),
                        Some("Road" | "Bridge" | "Urban")
                    )
                });
                if let Some((piece, turn)) = find("path", "Road", joins, luck(6), 0.) {
                    spawn(&piece.file, &piece.mesh, at.with_rotation(quarter(turn)));
                }
            }
            let level = patch.level(x, z).unwrap_or(0);
            let rank = |it: &str| land.spread.iter().position(|name| name == it);
            for (turn, (dx, dz)) in WAYS.into_iter().enumerate() {
                let Some(next) = patch.level(x + dx, z + dz) else {
                    continue;
                };
                let salt = 10 + turn as u32;
                if next == level
                    && let (Some(a), Some(b)) = (rank(base), under(x + dx, z + dz).and_then(rank))
                    && a < b
                    && let Some((piece, _)) = find("fringe", base, [false; 4], luck(salt), 0.)
                {
                    spawn(&piece.file, &piece.mesh, at.with_rotation(quarter(turn)));
                }
                let kind = if level - next > 1 { "cliff" } else { "bank" };
                for step in 0..(level - next).max(0) {
                    let salt = salt + 10 * (step as u32 + 1);
                    if let Some((piece, _)) = find(kind, "", [false; 4], luck(salt), 0.) {
                        let mut at = at.with_rotation(quarter(turn));
                        at.translation.y -= step as f32 * land.level;
                        spawn(&piece.file, &piece.mesh, at);
                    }
                }
            }
            let Some(scatter) = land.scatter.iter().find(|it| it.terrain == own) else {
                continue;
            };
            let (low, high) = scatter.count;
            let count = low + (luck(50) * (high - low + 1) as f32) as u32;
            for n in 0..count {
                let luck = |salt: u32| chance(patch, x, z, 60 + 10 * n + salt);
                let name = pick(&scatter.props, luck(0)).expect("listed props");
                let prop = land
                    .props
                    .iter()
                    .find(|it| it.mesh == *name)
                    .expect("listed prop");
                // In a ring near the edge, clear of the middle where units stand.
                let turn = (luck(1) * 4.) as usize;
                let spot = Vec3::new(0.36 + luck(2) * 0.09, 0., luck(3) * 0.88 - 0.44);
                let mut place = at;
                place.translation += quarter(turn) * spot;
                place.rotation = Quat::from_rotation_y(luck(4) * std::f32::consts::TAU);
                let (small, large) = prop.scale;
                place.scale = Vec3::splat(small + luck(5) * (large - small));
                spawn(&prop.file, &prop.mesh, place);
            }
        }
    }
}

/// The patch for pictures: every terrain, elevation, roads, a river, a bridge and a coast.
pub const SAMPLE: Patch = Patch {
    ground: &[
        "pppfffhhmmmm",
        "ppffffphhmmh",
        "prrrrrrrpphh",
        "prppupprpppp",
        "wrpuuupr=rrr",
        "w=wwpppwwwpp",
        "prppwwwwpppd",
        "prppssppprdd",
        "prrrrrrrrrdd",
        "ppsspprpdddd",
        "wwbbpprddddd",
        "wwwwbbrbbddd",
    ],
    heights: &[
        "000001112233",
        "000000112232",
        "000000000111",
        "000000000000",
        "000000000000",
        "000000000000",
        "000000000000",
        "000000000000",
        "000000000000",
        "000000000000",
        "000000000000",
        "000000000000",
    ],
    seed: 1,
    parade: false,
};

type Units = &'static [(&'static str, i32, i32, f32)];

/// Views from the angle of the game, to judge the land beside units.
pub fn close(name: &str, seed: u32) -> (Patch, Units) {
    let (ground, units): (&[&str], Units) = match name {
        "wood" => (
            &["ppppp", "pfffp", "pfffp", "pfffp", "ppppp"],
            &[
                ("tank", 2, 2, 0.),
                ("infantry", 1, 2, 0.),
                ("sniper", 3, 1, 1.),
                ("infantry", 4, 4, 0.),
            ],
        ),
        "range" => (
            &["pppp", "pmmp", "pmmp", "pmmp", "pppp"],
            &[
                ("infantry", 1, 1, 0.),
                ("rocket_man", 2, 2, 0.),
                ("sniper", 1, 3, 3.),
                ("infantry", 0, 4, 0.),
            ],
        ),
        "mix" => (
            &["pffmmh", "ffmmhh", "pfhmhp", "uuphhp", "uurpsb", "pprddw"],
            &[
                ("tank", 1, 1, 0.),
                ("infantry", 3, 1, 0.),
                ("battle_tank", 4, 1, 0.),
                ("infantry", 0, 3, 0.),
                ("mortar", 4, 3, 0.),
                ("tank", 2, 4, 1.),
                ("humvee", 1, 4, 0.),
                ("infantry", 4, 4, 0.),
                ("infantry", 3, 5, 0.),
            ],
        ),
        "low" => (
            &["ubusus", "uubbss", "ddrbsw", "dd=www", "dprbbb"],
            &[
                ("infantry", 0, 0, 0.),
                ("tank", 1, 1, 0.),
                ("infantry", 3, 1, 0.),
                ("infantry", 5, 1, 0.),
                ("humvee", 2, 3, 1.),
                ("infantry", 0, 3, 0.),
                ("infantry", 4, 4, 0.),
            ],
        ),
        "woods" => (
            &["fpfpf", "ppppp", "fpfpf", "ppppp", "fpfpf"],
            &[
                ("infantry", 0, 0, 0.),
                ("tank", 2, 0, 0.),
                ("infantry", 2, 4, 0.),
            ],
        ),
        "peaks" => (
            &["mpmpmpm", "ppppppp", "mpmpmpm"],
            &[
                ("infantry", 0, 0, 0.),
                ("infantry", 4, 0, 0.),
                ("mortar", 2, 2, 0.),
            ],
        ),
        "hills" => (
            &["hphphph", "ppppppp", "hphphph"],
            &[
                ("tank", 0, 0, 0.),
                ("infantry", 4, 0, 0.),
                ("humvee", 2, 2, 0.),
            ],
        ),
        _ => panic!("no view {name}"),
    };
    let patch = Patch {
        ground,
        heights: &[],
        seed,
        parade: ["woods", "peaks", "hills"].contains(&name),
    };
    (patch, units)
}
