//! Explosions and what flies out of them. All of it is for show: it follows events that the player
//! on the screen has seen, never touches the match, and is gone after a few seconds.

use std::f32::consts::{PI, TAU};

use bevy::{light::NotShadowCaster, prelude::*};
use bevy_hanabi::prelude::{EffectAsset, EffectSimulation, EffectSimulationTime, EffectSpawner};
use rules::data::MovementClass;

use crate::{
    cast::cloud,
    desk::Desk,
    menu::Menu,
    playback::Puff,
    scenery::{Shape, chance, muzzle_flash},
    settings::Settings,
    smoke::{Smoke, WISP},
};

const PULL: f32 = 5.5;
/// Seconds in which something that lay around sinks away.
const SINK: f32 = 0.9;

/// How a weapon's hit looks.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Boom {
    /// Bullets throw up dirt.
    Dirt,
    /// Shells and rockets burst.
    Shell,
    /// Explosives raise a mushroom cloud.
    Mushroom,
}

impl Boom {
    pub fn of(damage_type: &str) -> Self {
        match damage_type {
            "bullets" | "anti_air_gun" | "rotary_cannon" => Self::Dirt,
            "explosive" | "torpedo" => Self::Mushroom,
            _ => Self::Shell,
        }
    }
}

/// Meshes and materials that every explosion shares.
#[derive(Resource)]
pub struct Kit {
    ball: Handle<Mesh>,
    ring: Handle<Mesh>,
    sheet: Handle<Mesh>,
    spikes: Handle<Mesh>,
    wheel: Handle<Mesh>,
    barrel: Handle<Mesh>,
    turret: Handle<Mesh>,
    plate: Handle<Mesh>,
    coin: Handle<Mesh>,
    helmet: Handle<Mesh>,
    rifle: Handle<Mesh>,
    pack: Handle<Mesh>,
    soft: Handle<Image>,
    /// Shows the colors of the mesh.
    plain: Handle<StandardMaterial>,
    glow: Handle<StandardMaterial>,
    soil: Handle<StandardMaterial>,
    burnt: Handle<StandardMaterial>,
    canvas: Handle<StandardMaterial>,
    gold: Handle<StandardMaterial>,
    foam: Handle<StandardMaterial>,
}

/// Rattles the camera, from 0 to 1.
#[derive(Default, Resource)]
pub struct Shake(pub f32);

/// One flying, rolling or drifting piece.
#[derive(Component)]
pub struct Bit {
    age: f32,
    life: f32,
    size: f32,
    place: Vec3,
    way: Way,
    /// Belongs to the map behind the menus and not to the board.
    menu: bool,
    /// The smoke that rises from it, if it burns.
    ember: Option<Entity>,
}

#[derive(Clone, Copy)]
enum Way {
    /// Thrown, falls, bounces and lies there.
    Throw {
        speed: Vec3,
        spin: Vec3,
        floor: f32,
        rests: bool,
    },
    /// Lies flat and spreads.
    Ring,
    Scorch,
    /// One short flash.
    Flash,
    /// From its place to another in an arc.
    Fly {
        to: Vec3,
        high: f32,
    },
}

/// Changes a material's color over time, for one explosion.
#[derive(Component)]
pub struct Tint {
    age: f32,
    life: f32,
    paint: Handle<StandardMaterial>,
    /// How strong it is at first.
    strong: f32,
}

/// Fire, smoke or dust with its remaining seconds.
#[derive(Component)]
pub struct Fume {
    left: f32,
    menu: bool,
}

pub fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let (white, iron, rubber) = ([1., 1., 1.], [0.12, 0.12, 0.12], [0.03, 0.03, 0.03]);
    let mut shaped = |build: &dyn Fn(&mut Shape)| {
        let mut shape = Shape::default();
        build(&mut shape);
        meshes.add(shape.mesh())
    };
    let v = Vec3::new;
    let wheel = shaped(&|shape| {
        shape.round(v(0., -0.035, 0.), v(0., 0.035, 0.), (0.1, 0.1), 10, rubber);
        shape.round(
            v(0., -0.045, 0.),
            v(0., 0.045, 0.),
            (0.05, 0.05),
            6,
            [0.3, 0.3, 0.28],
        );
    });
    let barrel = shaped(&|shape| {
        shape.round(v(-0.18, 0., 0.), v(0.16, 0., 0.), (0.026, 0.02), 7, iron);
        shape.round(v(0.12, 0., 0.), v(0.19, 0., 0.), (0.034, 0.034), 7, iron);
    });
    let turret = shaped(&|shape| {
        shape.round(v(0., -0.05, 0.), v(0., 0.05, 0.), (0.19, 0.14), 8, white);
        shape.round(
            v(-0.03, 0.05, 0.03),
            v(-0.03, 0.08, 0.03),
            (0.05, 0.04),
            7,
            iron,
        );
        shape.round(v(0.12, 0., 0.), v(0.27, 0.02, 0.), (0.028, 0.024), 7, iron);
    });
    let helmet = shaped(&|shape| {
        shape.round(v(0., -0.03, 0.), v(0., -0.015, 0.), (0.105, 0.1), 9, white);
        shape.round(v(0., -0.015, 0.), v(0., 0.03, 0.), (0.085, 0.072), 9, white);
        shape.round(v(0., 0.03, 0.), v(0., 0.055, 0.), (0.072, 0.03), 9, white);
    });
    let rifle = shaped(&|shape| {
        shape.round(v(-0.02, 0., 0.), v(0.17, 0., 0.), (0.012, 0.01), 5, iron);
        shape.round(
            v(-0.15, -0.01, 0.),
            v(0.03, 0., 0.),
            (0.026, 0.02),
            5,
            [0.2, 0.09, 0.03],
        );
    });
    // Flat faces, like the models.
    let ball = Sphere::new(0.5).mesh().ico(2).expect("a small sphere");
    let ball = ball.with_duplicated_vertices().with_computed_flat_normals();
    let soft = images.add(cloud());
    let mut rough = |r, g, b| {
        materials.add(StandardMaterial {
            base_color: Color::srgb(r, g, b),
            perceptual_roughness: 0.95,
            ..default()
        })
    };
    let soil = rough(0.3, 0.22, 0.14);
    let (burnt, canvas) = (rough(0.1, 0.095, 0.09), rough(0.36, 0.37, 0.22));
    let gold = rough(1., 0.72, 0.16);
    let foam = rough(0.8, 0.92, 1.);
    let plain = rough(1., 1., 1.);
    let glow = materials.add(StandardMaterial {
        base_color: Color::srgb(1., 0.9, 0.62),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        ..default()
    });
    commands.insert_resource(Kit {
        ball: meshes.add(ball),
        ring: meshes.add(Annulus::new(0.42, 0.5).mesh().resolution(40)),
        sheet: meshes.add(Rectangle::new(1., 1.)),
        spikes: meshes.add(muzzle_flash()),
        coin: meshes.add(Cylinder::new(0.06, 0.02)),
        plate: meshes.add(Cuboid::new(0.21, 0.025, 0.14)),
        pack: meshes.add(Cuboid::new(0.12, 0.07, 0.1)),
        wheel,
        barrel,
        turret,
        helmet,
        rifle,
        soft,
        plain,
        glow,
        soil,
        burnt,
        canvas,
        gold,
        foam,
    });
}

/// Builds one explosion.
pub struct Blaster<'a, 'w, 's> {
    pub commands: &'a mut Commands<'w, 's>,
    pub kit: &'a Kit,
    pub smoke: &'a Smoke,
    pub materials: &'a mut Assets<StandardMaterial>,
    pub shake: &'a mut Shake,
    /// Height of the ground at a place.
    pub ground: &'a dyn Fn(f32, f32) -> f32,
    pub menu: bool,
    /// Makes every explosion a little different.
    pub seed: i32,
}

impl Blaster<'_, '_, '_> {
    /// From 0 to 1.
    fn roll(&self, index: i32, salt: u32) -> f32 {
        chance(self.seed, index, 200 + salt)
    }

    fn add(
        &mut self,
        mesh: &Handle<Mesh>,
        paint: &Handle<StandardMaterial>,
        (place, size, life): (Vec3, f32, f32),
        way: Way,
        late: f32,
    ) -> Entity {
        let flat = !matches!(way, Way::Throw { .. });
        let turn = Quat::from_rotation_y(self.roll(place.x.to_bits() as i32, 0) * TAU);
        let mut bit = self.commands.spawn((
            Bit {
                age: -late,
                life,
                size,
                place,
                way,
                menu: self.menu,
                ember: None,
            },
            Mesh3d(mesh.clone()),
            MeshMaterial3d(paint.clone()),
            Transform::from_translation(place)
                .with_rotation(turn)
                .with_scale(Vec3::ZERO),
        ));
        if flat {
            bit.insert(NotShadowCaster);
        }
        bit.id()
    }

    /// A see-through material of its own that fades away.
    fn tint(
        &mut self,
        color: Color,
        texture: bool,
        life: f32,
        strong: f32,
    ) -> Handle<StandardMaterial> {
        let paint = self.materials.add(StandardMaterial {
            base_color: color,
            base_color_texture: texture.then(|| self.kit.soft.clone()),
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            ..default()
        });
        self.commands.spawn(Tint {
            age: 0.,
            life,
            paint: paint.clone(),
            strong,
        });
        paint
    }

    /// Starts fire, smoke or dust of this size, which lasts for some seconds.
    fn fume(&mut self, look: &Handle<EffectAsset>, place: Transform, left: f32) -> Entity {
        let menu = self.menu;
        let fume = (self.smoke.emitter(look), place, Fume { left, menu });
        self.commands.spawn(fume).id()
    }

    /// Throws something out in a high curve. It comes down on whatever ground is there.
    fn throw(
        &mut self,
        mesh: &Handle<Mesh>,
        paint: &Handle<StandardMaterial>,
        index: i32,
        from: Vec3,
        (out, up): (f32, f32),
        (size, life): (f32, f32),
        thick: f32,
    ) -> Entity {
        let around = (index as f32 * 0.382 + 0.2 * self.roll(index, 1)) * TAU;
        let speed = Vec3::new(around.cos() * out, up, around.sin() * out);
        let end = from + speed * (2. * up / PULL);
        let floor = (self.ground)(end.x, end.z) + thick * size;
        let spin = |salt| (self.roll(index, salt) - 0.5) * 22.;
        let way = Way::Throw {
            speed,
            spin: Vec3::new(spin(2), spin(3), spin(4)),
            floor,
            rests: false,
        };
        self.add(mesh, paint, (from, size, life), way, 0.)
    }

    /// The spikes of fire at a barrel that fires toward `angle`.
    pub fn muzzle(&mut self, at: Vec3, angle: f32, size: f32) {
        let kit = self.kit;
        let bit = self.add(&kit.spikes, &kit.glow, (at, size, 0.13), Way::Flash, 0.);
        let turn = Quat::from_rotation_y(-angle);
        let place = Transform::from_translation(at).with_rotation(turn);
        self.commands
            .entity(bit)
            .insert(place.with_scale(Vec3::ZERO));
        self.fume(&self.smoke.muzzle, place.with_scale(Vec3::splat(size)), 1.3);
    }

    /// A shell or rocket on its way, with smoke behind it. Speed 1 flies high.
    pub fn shell_flight(&mut self, from: Vec3, to: Vec3, high: f32, seconds: f32) {
        let kit = self.kit;
        let from = from + Vec3::Y * 0.4;
        let way = Way::Fly {
            to,
            high: high * (0.8 + from.distance(to) * 0.22),
        };
        let shell = self.add(&kit.ball, &kit.burnt, (from, 0.12, seconds), way, 0.);
        self.smolder(shell, from, seconds + WISP);
    }

    /// The hit of a weapon.
    pub fn hit(&mut self, boom: Boom, at: Vec3) {
        match boom {
            Boom::Dirt => self.dirt(at),
            Boom::Shell => self.shell(at, 1.),
            Boom::Mushroom => self.mushroom(at, 0.8),
        }
    }

    /// The end of a unit.
    pub fn kill(&mut self, class: MovementClass, at: Vec3, team: &Handle<StandardMaterial>) {
        match class {
            MovementClass::Foot => self.kit_of_a_soldier(at, team),
            // It comes apart up there, and the pieces fall.
            MovementClass::Air => {
                self.fireball(at, 1.2);
                self.shake.0 = (self.shake.0 + 0.5).min(1.);
                self.wreck(class, at, team);
            }
            _ => {
                self.mushroom(at, 1.);
                self.wreck(class, at, team);
            }
        }
    }

    /// A hit up in the air leaves the ground alone.
    pub fn air_hit(&mut self, at: Vec3, boom: Boom) {
        let kit = self.kit;
        let size = if boom == Boom::Dirt { 0.35 } else { 0.7 };
        self.add(&kit.ball, &kit.glow, (at, size, 0.14), Way::Flash, 0.);
        if boom == Boom::Dirt {
            return self.sparks(at, 6);
        }
        self.fireball(at, size);
    }

    /// A torpedo runs just under the surface and leaves a line of bubbles.
    pub fn torpedo(&mut self, from: Vec3, to: Vec3, seconds: f32) {
        let kit = self.kit;
        let [from, to] = [from, to].map(|it| Vec3::new(it.x, crate::water::LEVEL + 0.01, it.z));
        let way = Way::Fly { to, high: 0. };
        self.add(&kit.ball, &kit.foam, (from, 0.09, seconds), way, 0.);
        let bubbles = (from.distance(to) * 9.).ceil().max(4.) as i32;
        for index in 0..bubbles {
            let part = index as f32 / bubbles as f32;
            let aside = |salt| (self.roll(index, salt) - 0.5) * 0.07;
            let place = from.lerp(to, part) + Vec3::new(aside(43), 0.012, aside(44));
            let foam = self.tint(
                Color::srgb(0.86, 0.95, 1.),
                true,
                1.3 + part * seconds,
                0.75,
            );
            let size = 0.12 + 0.1 * self.roll(index, 45);
            self.add(
                &kit.sheet,
                &foam,
                (place, size, 1.3),
                Way::Scorch,
                part * seconds,
            );
        }
    }

    /// A column of water with rings around it.
    pub fn splash(&mut self, at: Vec3, size: f32) {
        let kit = self.kit;
        let place = Transform::from_translation(at).with_scale(Vec3::splat(size));
        self.fume(&self.smoke.spray, place, 1.8);
        for index in 0..(12. * size) as i32 {
            let force = (
                (0.25 + 0.4 * self.roll(index, 46)) * size,
                (1.7 + 1.3 * self.roll(index, 47)) * size.max(0.7),
            );
            let shape = (0.035 + 0.045 * self.roll(index, 48), 0.9);
            self.throw(&kit.ball, &kit.foam, index, at, force, shape, 0.);
        }
        let foam = Color::srgb(0.85, 0.95, 1.);
        self.circle(at, foam, 1.5 * size, 1., 0.);
        self.circle(at, foam, 1.9 * size, 1.2, 0.25);
        self.shake.0 = (self.shake.0 + 0.3 * size).min(1.);
    }

    /// A ship burns, breaks and goes down among bubbles. Its own clip takes the hull below.
    pub fn sink(&mut self, at: Vec3, team: &Handle<StandardMaterial>) {
        let kit = self.kit;
        self.fireball(at + Vec3::Y * 0.2, 1.1);
        self.splash(at, 1.1);
        self.rubble(at, team, 9);
        let foam = Color::srgb(0.85, 0.95, 1.);
        for index in 0..14 {
            let late = 0.3 + index as f32 * 0.09;
            let aside = |salt| (self.roll(index, salt) - 0.5) * 0.7;
            let place = at + Vec3::new(aside(49), 0.02, aside(50));
            let paint = self.tint(foam, true, late + 1.2, 0.8);
            let size = 0.15 + 0.2 * self.roll(index, 51);
            self.add(&kit.sheet, &paint, (place, size, 1.2), Way::Scorch, late);
        }
        self.circle(at, foam, 2.4, 1.6, 0.5);
    }

    /// A building comes down in dust, with its walls all around.
    pub fn collapse(&mut self, at: Vec3, team: &Handle<StandardMaterial>) {
        self.mushroom(at, 1.15);
        self.rubble(at, team, 16);
    }

    fn rubble(&mut self, at: Vec3, team: &Handle<StandardMaterial>, pieces: i32) {
        let kit = self.kit;
        for index in 0..pieces {
            let paint = match index % 4 {
                0 => team,
                1 => &kit.burnt,
                _ => &kit.plain,
            };
            let (out, up) = (
                0.25 + 0.6 * self.roll(index, 31),
                1. + 1.7 * self.roll(index, 32),
            );
            let shape = (
                0.6 + 0.8 * self.roll(index, 33),
                4. + 2. * self.roll(index, 34),
            );
            let from = at + Vec3::Y * 0.35;
            self.throw(&kit.plate, paint, index, from, (out, up), shape, 0.02);
        }
    }

    /// Clouds of dust around a tile.
    fn dusty(&mut self, at: Vec3, clouds: i32) {
        for index in 0..clouds {
            let angle = index as f32 / clouds as f32 * TAU;
            let place = at + Vec3::new(angle.cos(), 0.1, angle.sin()) * 0.34;
            let place = Transform::from_translation(place);
            self.fume(&self.smoke.dust, place, 1.5);
        }
    }

    /// Glowing bits that spray up.
    fn sparks(&mut self, at: Vec3, count: i32) {
        let kit = self.kit;
        for index in 0..count {
            let aside = |salt| (self.roll(index, salt) - 0.5) * 0.4;
            let from = at + Vec3::new(aside(35), 0.3, aside(36));
            let (out, up) = (0.5 + 0.5 * self.roll(index, 37), 1.2 + self.roll(index, 38));
            let bit = self.throw(
                &kit.ball,
                &kit.glow,
                index,
                from,
                (out, up),
                (0.035, 0.8),
                0.4,
            );
            self.delay(bit, index as f32 * 0.05);
        }
    }

    fn circle(&mut self, at: Vec3, color: Color, size: f32, life: f32, late: f32) {
        let kit = self.kit;
        let ring = self.tint(color, false, life + late, 0.75);
        let place = at + Vec3::Y * 0.05;
        self.add(&kit.ring, &ring, (place, size, life), Way::Ring, late);
    }

    /// Shows something of the economy. `radius` is how far a Radar sees.
    pub fn puff(&mut self, puff: Puff, at: Vec3, team: &Handle<StandardMaterial>, radius: f32) {
        let kit = self.kit;
        let warm = Color::srgb(1., 0.8, 0.35);
        let green = Color::srgb(0.45, 1., 0.6);
        match puff {
            Puff::Work => {
                self.dusty(at, 2);
                self.sparks(at, 5);
            }
            Puff::Built => {
                self.dusty(at, 6);
                self.circle(at, warm, 2.2, 0.8, 0.);
            }
            Puff::Cleared => {
                self.dusty(at, 5);
                for index in 0..8 {
                    let shape = (0.05 + 0.04 * self.roll(index, 39), 2.);
                    let from = at + Vec3::Y * 0.2;
                    let force = (0.5, 1.2 + self.roll(index, 40));
                    self.throw(&kit.ball, &kit.soil, index, from, force, shape, 0.4);
                }
            }
            Puff::Torn => {
                self.dusty(at, 7);
                self.rubble(at, team, 12);
                self.shake.0 = (self.shake.0 + 0.3).min(1.);
            }
            Puff::Fixed => {
                self.sparks(at, 12);
                self.circle(at, green, 1.6, 0.7, 0.2);
            }
            Puff::Money(_) => {
                for index in 0..6 {
                    let force = (0.22 + 0.2 * self.roll(index, 41), 2. + self.roll(index, 42));
                    let from = at + Vec3::Y * 0.7;
                    let coin =
                        self.throw(&kit.coin, &kit.gold, index, from, force, (1., 1.6), 0.02);
                    self.delay(coin, index as f32 * 0.06);
                }
            }
            Puff::Paid => self.circle(at, warm, 1.7, 0.6, 0.),
            Puff::Door => self.dusty(at, 2),
            Puff::Out => {
                self.dusty(at, 4);
                self.circle(at, warm, 1.8, 0.7, 0.);
            }
            Puff::Upgraded => {
                self.sparks(at, 14);
                self.circle(at, warm, 2.4, 0.8, 0.);
                self.circle(at, warm, 2.4, 0.8, 0.3);
            }
            Puff::Claimed | Puff::Taken => self.circle(at, warm, 2.2, 0.8, 0.),
            Puff::Scan => {
                for turn in 0..3 {
                    let late = turn as f32 * 0.45;
                    self.circle(at, green, 2. * radius + 1., 1.1, late);
                }
            }
            Puff::Ping => {
                for turn in 0..3 {
                    let late = turn as f32 * 0.4;
                    let blue = Color::srgb(0.45, 0.85, 1.);
                    self.circle(at, blue, 2. * radius + 1., 1.2, late);
                }
            }
            Puff::TakeOff => self.dusty(at, 4),
            Puff::TouchDown => self.dusty(at, 3),
            Puff::Dive | Puff::Rise => {
                self.splash(at + Vec3::Y * crate::water::LEVEL, 0.45);
            }
            Puff::Beach => {
                self.splash(at + Vec3::Y * crate::water::LEVEL, 0.35);
                self.dusty(at, 3);
            }
            Puff::Found => self.circle(at, Color::srgb(1., 0.4, 0.3), 1.8, 1.2, 0.),
        }
    }

    fn dirt(&mut self, at: Vec3) {
        let kit = self.kit;
        self.fume(&self.smoke.dirt, Transform::from_translation(at), 1.3);
        for index in 0..6 {
            let aside = |salt| (self.roll(index, salt) - 0.5) * 0.6;
            let place = at + Vec3::new(aside(5), 0.03, aside(6));
            let bit = self.throw(
                &kit.ball,
                &kit.soil,
                index,
                place,
                (0.5, 1.3),
                (0.035, 1.3),
                0.4,
            );
            self.delay(bit, index as f32 * 0.07);
        }
    }

    fn delay(&mut self, bit: Entity, late: f32) {
        let mut bit = self.commands.entity(bit);
        bit.entry::<Bit>()
            .and_modify(move |mut bit| bit.age = -late);
    }

    /// Flash, ring and burnt ground, which every larger explosion has.
    fn base(&mut self, at: Vec3, size: f32) {
        let kit = self.kit;
        let low = at + Vec3::Y * 0.2 * size;
        self.add(
            &kit.ball,
            &kit.glow,
            (low, 0.85 * size, 0.16),
            Way::Flash,
            0.,
        );
        let ring = self.tint(Color::srgb(1., 0.93, 0.8), false, 0.5, 0.55);
        let place = at + Vec3::Y * 0.03;
        self.add(&kit.ring, &ring, (place, 2.3 * size, 0.5), Way::Ring, 0.);
        let burn = self.tint(Color::srgb(0.03, 0.025, 0.02), true, 9., 0.8);
        let place = at + Vec3::Y * 0.022;
        self.add(&kit.sheet, &burn, (place, 1.15 * size, 9.), Way::Scorch, 0.);
        self.shake.0 = (self.shake.0 + 0.7 * size).min(1.);
    }

    fn shell(&mut self, at: Vec3, size: f32) {
        let kit = self.kit;
        self.base(at, 0.62 * size);
        self.fireball(at, size);
        for index in 0..9 {
            let (out, up) = (0.4 + 0.7 * self.roll(index, 11), 1.6 + self.roll(index, 12));
            let clod = (0.05 + 0.05 * self.roll(index, 13), 2.6);
            self.throw(
                &kit.ball,
                &kit.soil,
                index,
                at + Vec3::Y * 0.1,
                (out, up),
                clod,
                0.4,
            );
        }
    }

    fn fireball(&mut self, at: Vec3, size: f32) {
        let place = Transform::from_translation(at).with_scale(Vec3::splat(size));
        self.fume(&self.smoke.fireball, place, 2.2);
    }

    fn mushroom(&mut self, at: Vec3, size: f32) {
        let kit = self.kit;
        self.base(at, size);
        let place = Transform::from_translation(at).with_scale(Vec3::splat(size));
        for look in [&self.smoke.skirt, &self.smoke.stem, &self.smoke.cap] {
            self.fume(look, place, 5.);
        }
        for index in 0..10 {
            let (out, up) = (
                0.5 + 0.9 * self.roll(index, 19),
                2. + 1.2 * self.roll(index, 20),
            );
            let clod = (0.05 + 0.06 * self.roll(index, 21), 3.4);
            self.throw(
                &kit.ball,
                &kit.soil,
                index,
                at + Vec3::Y * 0.1,
                (out, up),
                clod,
                0.4,
            );
        }
    }

    /// Lets something smoke from now until shortly before it is gone.
    fn smolder(&mut self, bit: Entity, at: Vec3, life: f32) {
        let ember = self.fume(&self.smoke.ember, Transform::from_translation(at), life);
        let mut bit = self.commands.entity(bit);
        bit.entry::<Bit>()
            .and_modify(move |mut bit| bit.ember = Some(ember));
    }

    fn wreck(&mut self, class: MovementClass, at: Vec3, team: &Handle<StandardMaterial>) {
        let kit = self.kit;
        let from = at + Vec3::Y * 0.25;
        let stays = |this: &Self, index| 6. + 3.5 * this.roll(index, 22);
        let ground = matches!(class, MovementClass::Wheeled | MovementClass::Tracked);
        if ground {
            // The turret pops off and turns over in the air.
            let stay = stays(self, 0);
            let first = self.throw(&kit.turret, team, 0, from, (0.32, 4.3), (1., stay), 0.05);
            self.smolder(first, from, stay);
            let stay = stays(self, 1);
            self.throw(
                &kit.barrel,
                &kit.plain,
                1,
                from,
                (0.65, 3.),
                (1., stay),
                0.03,
            );
            for index in 2..6 {
                let (out, stay) = (0.6 + 0.5 * self.roll(index, 23), stays(self, index));
                let up = 1.7 + self.roll(index, 24);
                self.throw(
                    &kit.wheel,
                    &kit.plain,
                    index,
                    from,
                    (out, up),
                    (1., stay),
                    0.04,
                );
            }
        }
        for index in 6..if ground { 13 } else { 18 } {
            let paint = if index % 3 == 0 { &kit.burnt } else { team };
            let (out, up) = (
                0.35 + 0.8 * self.roll(index, 25),
                1.9 + 1.7 * self.roll(index, 26),
            );
            let shape = (0.55 + 0.7 * self.roll(index, 27), stays(self, index));
            let plate = self.throw(&kit.plate, paint, index, from, (out, up), shape, 0.02);
            if index % 4 == 0 {
                self.smolder(plate, from, shape.1);
            }
        }
    }

    /// Only what they carried is left.
    fn kit_of_a_soldier(&mut self, at: Vec3, team: &Handle<StandardMaterial>) {
        let kit = self.kit;
        self.fume(&self.smoke.dust, Transform::from_translation(at), 1.5);
        let from = at + Vec3::Y * 0.4;
        self.throw(&kit.helmet, team, 0, from, (0.3, 2.7), (1.1, 7.5), 0.03);
        self.throw(
            &kit.rifle,
            &kit.plain,
            1,
            from,
            (0.42, 2.1),
            (1.2, 7.),
            0.02,
        );
        self.throw(
            &kit.pack,
            &kit.canvas,
            2,
            from,
            (0.36, 1.6),
            (1., 6.5),
            0.035,
        );
    }
}

fn ease(age: f32, rate: f32) -> f32 {
    1. - (-rate * age).exp()
}

/// Moves everything that explosions left behind, and clears it away in time.
pub fn live(
    time: Res<Time>,
    menu: Res<Menu>,
    settings: Res<Settings>,
    desk: Res<Desk>,
    mut clock: ResMut<Time<EffectSimulation>>,
    mut shake: ResMut<Shake>,
    mut bits: Query<(Entity, &mut Bit, &mut Transform)>,
    mut fumes: Query<
        (
            Entity,
            &mut Fume,
            &mut Transform,
            Option<&mut EffectSpawner>,
        ),
        Without<Bit>,
    >,
    mut tints: Query<(Entity, &mut Tint)>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut commands: Commands,
) {
    let covers = menu.covers();
    // Under the cover between two players nothing stays that only the first one saw.
    let board = desk.drawn(&menu).is_some();
    let scenic = menu.scenic(&desk);
    if !settings.shake || covers {
        shake.0 = 0.;
    }
    shake.0 *= (-5. * time.delta_secs()).exp();
    // A pause stops what is in the air.
    let still = covers && (board || !settings.moving_menu);
    let past = if still {
        0.
    } else {
        time.delta_secs().min(0.05)
    };
    if still != clock.is_paused() {
        if still {
            clock.pause();
        } else {
            clock.unpause();
        }
    }
    for (entity, mut fume, _, spawner) in &mut fumes {
        fume.left -= past;
        if fume.left <= 0. || !(if fume.menu { scenic } else { board }) {
            commands.entity(entity).despawn();
        } else if let Some(mut spawner) = spawner
            && fume.left < WISP
            && spawner.settings.is_forever()
        {
            // The last smoke still rises.
            spawner.active = false;
        }
    }
    for (entity, mut bit, mut place) in &mut bits {
        bit.age += past;
        if bit.age >= bit.life || !(if bit.menu { scenic } else { board }) {
            commands.entity(entity).despawn();
            continue;
        }
        if bit.age < 0. {
            continue;
        }
        let (age, part, size) = (bit.age, bit.age / bit.life, bit.size);
        match bit.way {
            Way::Throw {
                mut speed,
                spin,
                floor,
                mut rests,
            } => {
                if rests {
                    // Comes to lie flat.
                    let yaw = place.rotation.to_euler(EulerRot::YXZ).0;
                    let flat = Quat::from_rotation_y(yaw);
                    place.rotation = place.rotation.slerp(flat, (9. * past).min(1.));
                } else {
                    speed.y -= PULL * past;
                    bit.place += speed * past;
                    let turn = Quat::from_scaled_axis(spin * past * (speed.length() / 3.).min(1.));
                    place.rotation = (turn * place.rotation).normalize();
                    if bit.place.y <= floor && speed.y < 0. {
                        bit.place.y = floor;
                        speed = Vec3::new(speed.x * 0.5, -speed.y * 0.32, speed.z * 0.5);
                        rests = speed.y < 0.35;
                    }
                }
                bit.way = Way::Throw {
                    speed,
                    spin,
                    floor,
                    rests,
                };
                let left = ((bit.life - age) / SINK).min(1.);
                place.translation = bit.place - Vec3::Y * 0.05 * (1. - left);
                place.scale = Vec3::splat(size * left);
                if let Some(ember) = bit.ember
                    && let Ok((_, _, mut from, _)) = fumes.get_mut(ember)
                {
                    from.translation = place.translation;
                }
            }
            Way::Ring => {
                place.rotation = Quat::from_rotation_x(-PI / 2.);
                place.scale = Vec3::splat(size * (0.15 + 0.85 * ease(age, 7.)));
            }
            Way::Scorch => {
                place.rotation = Quat::from_rotation_x(-PI / 2.);
                place.scale = Vec3::splat(size * (age * 9.).min(1.));
            }
            Way::Fly { to, high } => {
                let up = Vec3::Y * high * 4. * part * (1. - part);
                place.translation = bit.place.lerp(to, part) + up;
                place.scale = Vec3::splat(size);
                if let Some(ember) = bit.ember
                    && let Ok((_, _, mut from, _)) = fumes.get_mut(ember)
                {
                    from.translation = place.translation;
                }
            }
            Way::Flash => {
                place.scale = Vec3::splat(size * (part * PI).sin().max(0.));
            }
        }
    }
    for (entity, mut tint) in &mut tints {
        tint.age += past;
        if tint.age >= tint.life {
            commands.entity(entity).despawn();
            continue;
        }
        let Some(mut paint) = materials.get_mut(&tint.paint) else {
            continue;
        };
        let left = 1. - tint.age / tint.life;
        paint
            .base_color
            .set_alpha(tint.strong * (left * 2.).min(1.));
    }
}

#[cfg(test)]
mod tests {
    use rules::data::{BUILT_IN, Data};

    use super::*;

    #[test]
    fn every_weapon_has_a_fitting_hit() {
        let data = Data::load(&BUILT_IN).expect("the built-in data is correct");
        for weapon in &data.weapons {
            let kind = &data.damage_types[weapon.damage_type.0].id;
            let boom = Boom::of(kind);
            assert_eq!(
                boom == Boom::Dirt,
                kind.contains("bullets") || kind.contains("gun") || kind == "rotary_cannon"
            );
            assert!(
                weapon.blast.is_none() || boom == Boom::Mushroom,
                "{}",
                weapon.id
            );
        }
    }
}
