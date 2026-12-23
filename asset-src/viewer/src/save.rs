//! Pictures for the notes and for checking by eye.

use bevy::{
    camera::{RenderTarget, ScalingMode},
    core_pipeline::tonemapping::DebandDither,
    prelude::*,
    render::{
        render_resource::TextureFormat,
        view::screenshot::{Screenshot, save_to_disk},
    },
};

use crate::{
    Actor, Catalog, Entry, Rig,
    board::{self, Land, Patch, SAMPLE},
    guest,
};

#[derive(Resource)]
pub struct Job {
    kind: String,
    folder: String,
    ids: Vec<String>,
    next: usize,
    wait: u32,
    target: Handle<Image>,
}

impl Job {
    pub fn new(words: &[String]) -> Self {
        let [kind, folder, ids @ ..] = words else {
            panic!("--save <kind> <folder> <id>…");
        };
        Self {
            kind: kind.clone(),
            folder: folder.clone(),
            ids: ids.to_vec(),
            next: 0,
            wait: 0,
            target: default(),
        }
    }
}

/// Everything belonging to the current picture.
#[derive(Component)]
pub struct Prop;

const FRAMES: usize = 8;

/// One model on a sheet: column, row, model, quarter turn in degrees and height.
struct Cell(usize, usize, Actor, f32, f32);

struct Sheet {
    cells: Vec<Cell>,
    columns: usize,
    rows: usize,
    /// Pixels per tile, and the size of a cell in tiles.
    zoom: f32,
    cell: Vec2,
    names: Vec<String>,
    left: f32,
}

/// Aircraft hover over their shadow, except on the ground.
fn lift(entry: &Entry, clip: &str) -> f32 {
    let flies = entry.domain == "air" && !clip.ends_with("Parked");
    if flies { 0.25 } else { 0. }
}

fn plan(kind: &str, ids: &[String], catalog: &Catalog) -> Sheet {
    let index = |id: &String| catalog.index(id).unwrap_or_else(|| panic!("no model {id}"));
    let mut cells = vec![];
    let mut names = vec![];
    match kind {
        "clips" => {
            let i = index(&ids[0]);
            let entry = &catalog.entries[i];
            for (row, clip) in entry.clips.iter().enumerate() {
                names.push(format!("{}\n{:.2} s", clip.name, clip.seconds));
                let last = if clip.loops { FRAMES } else { FRAMES - 1 };
                for column in 0..FRAMES {
                    let share = column as f32 / last as f32;
                    let mut actor = Actor::new(i, 0);
                    actor.clip = clip.name.clone();
                    actor.at = Some(share * clip.seconds);
                    actor.driven = share * clip.distance;
                    cells.push(Cell(column, row, actor, 0., lift(entry, &clip.name)));
                }
            }
            let (wide, high, zoom) = match entry.domain.as_str() {
                "air" => (1.08, 1.15, 150.),
                "building" => (1.4, 1.45, 112.),
                _ => (1.05, 0.92, 150.),
            };
            Sheet {
                cells,
                columns: FRAMES,
                rows: entry.clips.len(),
                zoom,
                cell: Vec2::new(wide, high),
                names,
                left: 110.,
            }
        }
        "zoom" => {
            let i = index(&ids[0]);
            let entry_is_site = catalog.entries[i].domain == "building";
            for row in 0..4 {
                let turn = 90. * row as f32;
                let up = lift(&catalog.entries[i], "");
                for team in 0..4 {
                    cells.push(Cell(team, row, Actor::new(i, team), turn, up));
                }
                if let Some(tank) = catalog.index("tank") {
                    cells.push(Cell(4, row, Actor::new(tank, 0), turn, 0.));
                }
            }
            Sheet {
                cells,
                columns: 5,
                rows: 4,
                zoom: 88.,
                cell: Vec2::splat(if entry_is_site { 1.45 } else { 1.1 }),
                names,
                left: 0.,
            }
        }
        "family" => {
            let sites = catalog.entries[index(&ids[0])].domain == "building";
            let columns = if sites { 5 } else { 7 };
            for (n, id) in ids.iter().enumerate() {
                let i = index(id);
                let up = lift(&catalog.entries[i], "");
                cells.push(Cell(n % columns, n / columns, Actor::new(i, n % 4), 0., up));
            }
            Sheet {
                cells,
                columns,
                rows: ids.len().div_ceil(columns),
                zoom: 150.,
                cell: if sites {
                    Vec2::splat(1.45)
                } else {
                    Vec2::new(1.12, 1.05)
                },
                names,
                left: 0.,
            }
        }
        _ => panic!("kinds are teams, clips, zoom and family"),
    }
}

/// Units and buildings on the sample patch: model, tile and quarter turns.
const BOARD: [(&str, i32, i32, f32); 20] = [
    ("tank", 3, 2, 0.),
    ("infantry", 1, 3, 0.),
    ("hq", 2, 9, 0.),
    ("sniper", 4, 0, 0.),
    ("engineer", 4, 3, 3.),
    ("humvee", 5, 8, 2.),
    ("stealth_fighter", 9, 5, 0.),
    ("helicopter", 8, 2, 2.),
    ("battle_tank", 10, 8, 2.),
    ("mortar", 7, 1, 0.),
    ("rocket_man", 10, 0, 3.),
    ("machine_gunner", 4, 7, 0.),
    ("barracks", 0, 7, 0.),
    ("airfield", 9, 9, 0.),
    ("factory", 5, 9, 0.),
    ("gun_boat", 5, 6, 0.),
    ("destroyer", 1, 11, 0.),
    ("oil_well", 10, 10, 0.),
    ("artillery", 8, 4, 2.),
    ("howitzer", 2, 1, 3.),
];

fn target(size: UVec2) -> Image {
    Image::new_target_texture(size.x, size.y, TextureFormat::Rgba8UnormSrgb, None)
}

#[allow(clippy::too_many_arguments)]
pub fn step(
    mut commands: Commands,
    mut job: ResMut<Job>,
    catalog: Res<Catalog>,
    actors: Query<Has<Rig>, With<Actor>>,
    props: Query<Entity, With<Prop>>,
    patches: Query<(), (With<Patch>, Without<Children>)>,
    land: Res<Land>,
    shots: Query<(), With<Screenshot>>,
    mut images: ResMut<Assets<Image>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut exit: MessageWriter<AppExit>,
) {
    let family = job.kind == "family";
    if job.wait > 0 {
        if actors.iter().any(|ready| !ready) || !patches.is_empty() {
            return;
        }
        job.wait += 1;
        // New kinds of mesh first have to wait for their shaders.
        let ready = if job.next == 0 { 200 } else { 100 };
        if job.wait == ready {
            let name = if family { "family" } else { &job.ids[job.next] };
            let suffix = if job.kind == "teams" {
                "bevy"
            } else {
                &job.kind
            };
            let folder = job.folder.replace("{id}", name);
            commands
                .spawn(Screenshot::image(job.target.clone()))
                .observe(save_to_disk(format!("{folder}/{name}-{suffix}.png")));
        }
        if job.wait > ready + 2 && shots.is_empty() {
            for it in &props {
                commands.entity(it).despawn();
            }
            job.next = if family { job.ids.len() } else { job.next + 1 };
            job.wait = 0;
        }
        return;
    }
    if job.next >= job.ids.len() {
        // Give the last picture time to reach the disk.
        job.next += 1;
        if job.next > job.ids.len() + 30 {
            exit.write(AppExit::Success);
        }
        return;
    }
    job.wait = 1;
    if job.kind == "board" || job.kind == "land" {
        // Here the names are seeds, or views as <name>-<seed>-<quarter turns of the camera>.
        let mut words = job.ids[job.next].split('-');
        let (patch, units, eye, aim) = if job.kind == "board" {
            let seed = words.next().and_then(|it| it.parse().ok());
            let patch = Patch {
                seed: seed.expect("a seed"),
                ..SAMPLE
            };
            let aim = Vec3::new(0.7, 0., 0.7);
            (patch, &BOARD[..], Vec3::new(12.5, 15., 12.5), aim)
        } else {
            let name = words.next().expect("a view");
            let mut number = || words.next().and_then(|it| it.parse::<u32>().ok());
            let (seed, turn) = (number().unwrap_or(1), number().unwrap_or(0));
            let (patch, units) = board::close(name, seed);
            // As high above the ground as the camera of the game.
            let (pitch, yaw) = (52f32.to_radians(), (45. + 90. * turn as f32).to_radians());
            let way = Vec3::new(
                yaw.sin() * pitch.cos(),
                pitch.sin(),
                yaw.cos() * pitch.cos(),
            );
            let far = 3. + 2.6 * patch.middle().length();
            (patch, units, way * far, Vec3::Y * 0.2)
        };
        job.target = images.add(target(UVec2::new(1500, 1000)));
        commands.spawn((
            Prop,
            Camera3d::default(),
            DebandDither::Disabled,
            Projection::Perspective(PerspectiveProjection {
                fov: 0.5,
                ..default()
            }),
            RenderTarget::Image(job.target.clone().into()),
            Transform::from_translation(eye).looking_at(aim, Vec3::Y),
        ));
        for (n, &(id, x, z, turn)) in units.iter().enumerate() {
            let Some(index) = catalog.index(id) else {
                continue;
            };
            let entry = &catalog.entries[index];
            let at = patch.place(&land, x, z) + Vec3::Y * lift(entry, "") * 2.;
            let place = Transform::from_translation(at)
                .with_rotation(Quat::from_rotation_y(turn * std::f32::consts::FRAC_PI_2))
                .with_scale(Vec3::splat(entry.scale));
            let mut actor = Actor::new(index, n % 4);
            actor.at = Some(0.);
            commands.spawn((Prop, actor, place, Visibility::default()));
        }
        commands.spawn((Prop, patch, Transform::default(), Visibility::default()));
        return;
    }
    let ids = if family {
        job.ids.clone()
    } else {
        vec![job.ids[job.next].clone()]
    };
    let index = catalog
        .index(&ids[0])
        .unwrap_or_else(|| panic!("no model {}", ids[0]));
    let first = &catalog.entries[index];
    let color = if first.domain == "sea" && !family {
        Color::srgb_u8(74, 128, 158)
    } else {
        Color::srgb_u8(176, 190, 146)
    };
    commands.spawn((
        Prop,
        Mesh3d(meshes.add(Plane3d::default().mesh().size(80., 80.))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: color,
            perceptual_roughness: 0.95,
            ..default()
        })),
        Transform::from_xyz(0., -0.002, 0.),
    ));
    let sheet = (job.kind != "teams").then(|| plan(&job.kind, &ids, &catalog));
    // Sheets are seen from the front right, 40 degrees above the ground.
    let (pitch, yaw) = (40f32.to_radians(), 45f32.to_radians());
    let toward = Vec3::new(yaw.cos(), 0., yaw.sin());
    let right = Vec3::new(yaw.sin(), 0., -yaw.cos());
    let (size, place, projection) = if let Some(sheet) = &sheet {
        let grid = Vec2::new(sheet.columns as f32, sheet.rows as f32);
        let size = grid * sheet.cell * sheet.zoom + Vec2::new(sheet.left, 0.);
        let back = toward * pitch.cos() + Vec3::Y * pitch.sin();
        let view = OrthographicProjection {
            scaling_mode: ScalingMode::Fixed {
                width: size.x / sheet.zoom,
                height: size.y / sheet.zoom,
            },
            far: 100.,
            ..OrthographicProjection::default_3d()
        };
        let place = Transform::from_translation(back * 30.).looking_at(Vec3::ZERO, Vec3::Y);
        (size, place, Projection::Orthographic(view))
    } else {
        let middle = match first.domain.as_str() {
            "foot" => 0.3,
            "building" => 0.26,
            "air" => 0.3,
            _ => 0.14,
        };
        let place = Transform::from_xyz(1.55, 1.45, 1.75)
            .looking_at(Vec3::new(0.05, middle, -0.05), Vec3::Y);
        let view = PerspectiveProjection {
            // Foot units are small, so look closer.
            fov: match first.domain.as_str() {
                "foot" => 0.36,
                "building" => 0.66,
                "air" => 0.58,
                _ => 0.54,
            },
            ..default()
        };
        (Vec2::new(1200., 720.), place, Projection::Perspective(view))
    };
    let size = size.as_uvec2();
    job.target = images.add(target(size));
    let onto = RenderTarget::Image(job.target.clone().into());
    let eye = commands
        .spawn((
            Prop,
            Camera3d::default(),
            // Dithering would make the files several times larger.
            DebandDither::Disabled,
            projection,
            onto,
            place,
        ))
        .id();

    let Some(sheet) = sheet else {
        let active = ["Fire", "Unload", "Launch", "Produce", "Scan"]
            .iter()
            .find_map(|name| first.clip(name));
        let gap = match first.domain.as_str() {
            "foot" => 0.3,
            "building" => 0.55,
            "air" => 0.48,
            _ => 0.42,
        };
        for (team, x, z) in [(0, -gap, gap), (1, gap, -gap)] {
            let mut actor = Actor::new(index, team);
            actor.at = Some(0.);
            if team == 1
                && let Some(clip) = active
            {
                actor.clip = clip.name.clone();
                let half = clip.seconds / 2.;
                let shot = first.weapons.first().map_or(half, |it| it.shots[0] + 0.05);
                actor.at = Some(shot);
            }
            // Both tiers in one picture.
            actor.advanced = team == 1;
            let at = Vec3::new(x, lift(first, ""), z);
            let place = Transform::from_translation(at).with_scale(Vec3::splat(first.scale));
            commands.spawn((Prop, actor, place, Visibility::default()));
            let unit = catalog.index(["tank", "infantry"][team]);
            if let Some(unit) = unit
                && let Some(place) = guest(first, &catalog.entries[unit], at)
            {
                let mut unit = Actor::new(unit, team);
                unit.at = Some(0.);
                commands.spawn((Prop, unit, place, Visibility::default()));
            }
        }
        return;
    };
    let middle = Vec2::new(sheet.columns as f32 - 1., sheet.rows as f32 - 1.) / 2.;
    for Cell(column, row, mut actor, turn, up) in sheet.cells {
        let x = (column as f32 - middle.x) * sheet.cell.x + sheet.left / sheet.zoom / 2.;
        // Lower in the cell, since models stand on the ground.
        let y = (row as f32 - middle.y) * sheet.cell.y + sheet.cell.y * 0.2;
        let at = right * x + toward * (y / pitch.sin()) + Vec3::Y * up;
        let place = Transform::from_translation(at)
            .with_rotation(Quat::from_rotation_y(turn.to_radians()))
            .with_scale(Vec3::splat(catalog.entries[actor.entry].scale));
        actor.at = actor.at.or(Some(0.));
        commands.spawn((Prop, actor, place, Visibility::default()));
    }
    for (row, name) in sheet.names.iter().enumerate() {
        commands.spawn((
            Prop,
            UiTargetCamera(eye),
            Text::new(name.clone()),
            TextFont {
                font_size: FontSize::Px(14.),
                ..default()
            },
            TextColor(Color::BLACK),
            Node {
                position_type: PositionType::Absolute,
                left: px(6),
                top: px((row as f32 + 0.4) * sheet.cell.y * sheet.zoom),
                ..default()
            },
        ));
    }
}
