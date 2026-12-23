//! Explosions and what flies out of them. All of it is for show: it follows events that the player
//! on the screen has seen, never touches the match, and is gone after a few seconds.

use std::f32::consts::{PI, TAU};

use bevy::{light::NotShadowCaster, prelude::*};
use rules::data::MovementClass;

use crate::{
    camera::Gliding,
    cast::cloud,
    desk::Desk,
    menu::Menu,
    scenery::{Shape, chance, mix, muzzle_flash},
    settings::Settings,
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
    helmet: Handle<Mesh>,
    rifle: Handle<Mesh>,
    pack: Handle<Mesh>,
    soft: Handle<Image>,
    /// Shows the colors of the mesh.
    plain: Handle<StandardMaterial>,
    glow: Handle<StandardMaterial>,
    soil: Handle<StandardMaterial>,
    dust: Handle<StandardMaterial>,
    burnt: Handle<StandardMaterial>,
    canvas: Handle<StandardMaterial>,
    haze: Handle<StandardMaterial>,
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
    /// The seconds until it smokes again, if it does.
    embers: Option<f32>,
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
    /// Part of the rolling cap of a mushroom: around it, and around the roll itself.
    Cap(f32, f32),
    /// Fills its middle.
    Heart,
    /// Part of its stem, from 0 to 1 upward.
    Stem(f32, f32),
    /// Rolls out over the ground.
    Skirt(f32),
    /// Flies apart and slows down.
    Puff(Vec3),
    /// Lies flat and spreads.
    Ring,
    Scorch,
    /// One short flash.
    Flash,
    /// Smoke that always faces the camera.
    Drift(Vec3),
}

/// Changes a material's color over time, for one explosion.
#[derive(Component)]
pub struct Tint {
    age: f32,
    life: f32,
    paint: Handle<StandardMaterial>,
    look: Fade,
}

#[derive(Clone, Copy)]
enum Fade {
    /// From fire to smoke, with how long it glows.
    Fire(f32),
    /// Slowly turns clear, from this share.
    Clear(f32),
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
    let (soil, dust) = (rough(0.3, 0.22, 0.14), rough(0.68, 0.6, 0.45));
    let (burnt, canvas) = (rough(0.1, 0.095, 0.09), rough(0.36, 0.37, 0.22));
    let plain = rough(1., 1., 1.);
    let mut airy = |color: Color, texture: Option<&Handle<Image>>| {
        materials.add(StandardMaterial {
            base_color: color,
            base_color_texture: texture.cloned(),
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            ..default()
        })
    };
    let glow = airy(Color::srgb(1., 0.9, 0.62), None);
    let haze = airy(Color::srgba(0.17, 0.16, 0.16, 0.6), Some(&soft));
    commands.insert_resource(Kit {
        ball: meshes.add(ball),
        ring: meshes.add(Annulus::new(0.42, 0.5).mesh().resolution(40)),
        sheet: meshes.add(Rectangle::new(1., 1.)),
        spikes: meshes.add(muzzle_flash()),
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
        dust,
        burnt,
        canvas,
        haze,
    });
}

/// Builds one explosion.
pub struct Blaster<'a, 'w, 's> {
    pub commands: &'a mut Commands<'w, 's>,
    pub kit: &'a Kit,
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
        let flat = !matches!(way, Way::Throw { .. } | Way::Cap(..) | Way::Heart);
        let turn = Quat::from_rotation_y(self.roll(place.x.to_bits() as i32, 0) * TAU);
        let mut bit = self.commands.spawn((
            Bit {
                age: -late,
                life,
                size,
                place,
                way,
                menu: self.menu,
                embers: None,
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

    /// A material of its own that burns out or fades.
    fn tint(
        &mut self,
        color: Color,
        texture: bool,
        life: f32,
        look: Fade,
    ) -> Handle<StandardMaterial> {
        let clear = matches!(look, Fade::Clear(_));
        let paint = self.materials.add(StandardMaterial {
            base_color: color,
            base_color_texture: texture.then(|| self.kit.soft.clone()),
            perceptual_roughness: 1.,
            alpha_mode: if clear {
                AlphaMode::Blend
            } else {
                AlphaMode::Opaque
            },
            unlit: clear,
            ..default()
        });
        self.commands.spawn(Tint {
            age: 0.,
            life,
            paint: paint.clone(),
            look,
        });
        paint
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
        for index in 0..3 {
            let out = 0.35 + 0.5 * index as f32;
            let speed = turn * Vec3::new(out, 0.12, 0.15 * (index as f32 - 1.));
            let puff = (at, size * 0.5, 0.7 + 0.2 * index as f32);
            self.add(&kit.sheet, &kit.haze, puff, Way::Drift(speed), 0.03);
        }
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
                let high = at + Vec3::Y * 0.7;
                self.fireball(high, 1.2);
                self.wreck(class, high, team);
            }
            _ => {
                self.mushroom(at, 1.);
                self.wreck(class, at, team);
            }
        }
    }

    fn dirt(&mut self, at: Vec3) {
        let kit = self.kit;
        for index in 0..6 {
            let late = index as f32 * 0.07;
            let aside = |salt| (self.roll(index, salt) - 0.5) * 0.6;
            let place = at + Vec3::new(aside(5), 0.03, aside(6));
            let up = Vec3::Y * (0.7 + 0.5 * self.roll(index, 7));
            self.add(
                &kit.ball,
                &kit.dust,
                (place, 0.13, 0.55),
                Way::Puff(up),
                late,
            );
            let bit = self.throw(
                &kit.ball,
                &kit.soil,
                index,
                place,
                (0.5, 1.3),
                (0.035, 1.3),
                0.4,
            );
            self.delay(bit, late);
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
        let ring = self.tint(Color::srgb(1., 0.93, 0.8), false, 0.5, Fade::Clear(0.55));
        let place = at + Vec3::Y * 0.03;
        self.add(&kit.ring, &ring, (place, 2.3 * size, 0.5), Way::Ring, 0.);
        let burn = self.tint(Color::srgb(0.03, 0.025, 0.02), true, 9., Fade::Clear(0.8));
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
        let kit = self.kit;
        let fire = self.tint(Color::WHITE, false, 1.7, Fade::Fire(0.45));
        for index in 0..13 {
            let around = index as f32 * 2.4;
            let out = 0.35 + 0.6 * self.roll(index, 8);
            let speed = Vec3::new(
                around.cos() * out,
                0.5 + self.roll(index, 9),
                around.sin() * out,
            );
            let life = 0.8 + 0.8 * self.roll(index, 10);
            let puff = (at + Vec3::Y * 0.12, 0.27 * size, life);
            self.add(&kit.ball, &fire, puff, Way::Puff(speed), 0.);
        }
    }

    fn mushroom(&mut self, at: Vec3, size: f32) {
        let kit = self.kit;
        self.base(at, size);
        let life = 4.4;
        // Hotter inside than outside.
        let cap =
            [2.1, 1.5, 1.].map(|glows| self.tint(Color::WHITE, false, life, Fade::Fire(glows)));
        let stem = self.tint(Color::WHITE, false, life, Fade::Fire(0.8));
        const AROUND: i32 = 10;
        for index in 0..AROUND * 3 {
            let (step, roll) = (index % AROUND, index / AROUND);
            let around = (step as f32 + 0.5 * roll as f32) / AROUND as f32 * TAU;
            let curl = roll as f32 / 3. * TAU + 0.6 * self.roll(index, 14);
            let last = life * (0.72 + 0.25 * self.roll(index, 15));
            let puff = (at, size * (0.85 + 0.35 * self.roll(index, 16)), last);
            self.add(
                &kit.ball,
                &cap[roll as usize],
                puff,
                Way::Cap(around, curl),
                0.,
            );
        }
        self.add(&kit.ball, &cap[0], (at, size, life * 0.9), Way::Heart, 0.);
        for index in 0..9 {
            let (high, side) = (index as f32 / 9., self.roll(index, 17) * TAU);
            // It thins out from below.
            let puff = (at, size, life * (0.5 + 0.35 * high));
            self.add(&kit.ball, &stem, puff, Way::Stem(high, side), 0.);
        }
        for index in 0..11 {
            let around = index as f32 / 11. * TAU;
            let puff = (at, size, 1.2 + 0.7 * self.roll(index, 18));
            self.add(&kit.ball, &kit.dust, puff, Way::Skirt(around), 0.05);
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

    /// Lets something that lies around smoke.
    fn smolder(&mut self, bit: Entity) {
        let mut bit = self.commands.entity(bit);
        bit.entry::<Bit>()
            .and_modify(|mut bit| bit.embers = Some(0.2));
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
            self.smolder(first);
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
                self.smolder(plate);
            }
        }
    }

    /// Only what they carried is left.
    fn kit_of_a_soldier(&mut self, at: Vec3, team: &Handle<StandardMaterial>) {
        let kit = self.kit;
        for index in 0..8 {
            let around = index as f32 / 8. * TAU;
            let speed = Vec3::new(around.cos() * 0.5, 0.45, around.sin() * 0.5);
            let puff = (at + Vec3::Y * 0.2, 0.24, 0.7 + 0.4 * self.roll(index, 28));
            self.add(&kit.ball, &kit.dust, puff, Way::Puff(speed), 0.);
        }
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

/// Where a part of a mushroom of this size is, and how large.
fn mushroom(way: Way, age: f32, size: f32) -> (Vec3, f32) {
    let top = 0.3 + 1.2 * ease(age, 1.7) + 0.07 * age;
    match way {
        Way::Cap(around, curl) => {
            let wide = 0.1 + 0.24 * ease(age, 2.2) + 0.03 * age;
            let tube = 0.08 + 0.13 * ease(age, 1.8);
            // Up on the inside, out over the top and down on the outside.
            let roll = curl - 5. * ease(age, 0.55);
            let out = wide + tube * roll.cos();
            let place = Vec3::new(
                around.cos() * out,
                top + tube * roll.sin(),
                around.sin() * out,
            );
            (place * size, (0.16 + 0.3 * ease(age, 2.)) * size)
        }
        Way::Heart => {
            let wide = 0.25 + 0.4 * ease(age, 2.);
            (Vec3::Y * (top + 0.05) * size, wide * size)
        }
        Way::Stem(high, side) => {
            // Wide at the foot and narrow in the middle.
            let out = 0.05 + 0.1 * (1. - high).powi(3);
            let turn = side + 0.8 * age;
            let place = Vec3::new(turn.cos() * out, high * top, turn.sin() * out);
            (place * size, (0.18 + 0.14 * ease(age, 2.)) * size)
        }
        Way::Skirt(around) => {
            let out = 0.12 + 0.62 * ease(age, 2.6);
            let place = Vec3::new(around.cos() * out, 0.05 + 0.05 * age, around.sin() * out);
            (place * size, (0.1 + 0.1 * ease(age, 3.)) * size)
        }
        _ => (Vec3::ZERO, 0.),
    }
}

/// Moves everything that explosions left behind, and clears it away in time.
pub fn live(
    time: Res<Time>,
    menu: Res<Menu>,
    settings: Res<Settings>,
    desk: Res<Desk>,
    kit: Res<Kit>,
    eye: Single<&GlobalTransform, With<Gliding>>,
    mut shake: ResMut<Shake>,
    mut bits: Query<(Entity, &mut Bit, &mut Transform)>,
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
    let facing = eye.rotation();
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
        // Grows at once and shrinks away at the end.
        let swell = (age * 7.).min(1.) * ((1. - part) / 0.3).min(1.).sqrt();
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
                if let Some(wait) = &mut bit.embers {
                    *wait -= past;
                    if *wait <= 0. && left >= 1. {
                        *wait = 0.16;
                        let from = place.translation;
                        let aside = chance(entity.index_u32() as i32, (age * 60.) as i32, 230);
                        let up = Vec3::new(aside * 0.3 - 0.05, 0.55, 0.1 - aside * 0.2);
                        commands.spawn((
                            Bit {
                                age: 0.,
                                life: 1.5,
                                size: 0.24,
                                place: from,
                                way: Way::Drift(up),
                                menu: bit.menu,
                                embers: None,
                            },
                            Mesh3d(kit.sheet.clone()),
                            MeshMaterial3d(kit.haze.clone()),
                            NotShadowCaster,
                            Transform::from_translation(from).with_scale(Vec3::ZERO),
                        ));
                    }
                }
            }
            Way::Cap(..) | Way::Heart | Way::Stem(..) | Way::Skirt(_) => {
                let (at, wide) = mushroom(bit.way, age, size);
                // A light wind takes it along.
                let wind = Vec3::new(0.05, 0., 0.03) * age * age * 0.5 * at.y;
                place.translation = bit.place + at + wind;
                place.scale = Vec3::splat(wide * swell);
            }
            Way::Puff(speed) => {
                place.translation = bit.place + speed * ease(age, 2.6) / 2.6 * 1.4;
                place.scale = Vec3::splat(size * swell * (0.7 + 0.8 * part));
            }
            Way::Drift(speed) => {
                place.translation = bit.place + speed * age;
                place.rotation = facing;
                place.scale = Vec3::splat(size * swell * (0.6 + 1.6 * part));
            }
            Way::Ring => {
                place.rotation = Quat::from_rotation_x(-PI / 2.);
                place.scale = Vec3::splat(size * (0.15 + 0.85 * ease(age, 7.)));
            }
            Way::Scorch => {
                place.rotation = Quat::from_rotation_x(-PI / 2.);
                place.scale = Vec3::splat(size * (age * 9.).min(1.));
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
        match tint.look {
            Fade::Fire(glows) => {
                let (color, heat) = burning(tint.age / glows);
                paint.base_color = Color::linear_rgb(color[0], color[1], color[2]);
                paint.emissive = LinearRgba::rgb(1.6 * heat, 0.55 * heat * heat, 0.08 * heat);
            }
            Fade::Clear(from) => {
                let left = 1. - tint.age / tint.life;
                paint.base_color.set_alpha(from * (left * 2.).min(1.));
            }
        }
    }
}

/// The color of fire that turns to smoke, and how much it still glows. At 1 it only smokes.
fn burning(age: f32) -> ([f32; 3], f32) {
    let (fire, soot, smoke) = ([1., 0.38, 0.05], [0.055, 0.048, 0.045], [0.2, 0.185, 0.17]);
    let color = mix(fire, soot, age.min(1.));
    let color = mix(color, smoke, ((age - 0.8) / 2.5).clamp(0., 1.));
    (color, (1. - age).max(0.))
}

#[cfg(test)]
mod tests {
    use rules::data::{BUILT_IN, Data};

    use super::*;

    #[test]
    fn a_mushroom_rises_and_spreads_over_its_stem() {
        let cap = |age| mushroom(Way::Cap(0., 0.), age, 1.).0;
        assert!(cap(2.).y > cap(0.3).y && cap(3.).y > 1.2);
        let stem = mushroom(Way::Stem(0.5, 0.), 2., 1.).0;
        assert!(stem.y < cap(2.).y && stem.xz().length() < 0.1);
        // It stays over its own tile and the ones beside it.
        for step in 0..45 {
            let at = cap(step as f32 / 10.);
            assert!(at.xz().length() < 0.9 && at.y > 0.);
        }
    }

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
