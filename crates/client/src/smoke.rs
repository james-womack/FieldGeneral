//! Fire, smoke and dust, as particles that the graphics card moves. Solid pieces are in `blast`.

use std::f32::consts::TAU;

use bevy::{
    asset::RenderAssetUsages,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};
use bevy_hanabi::prelude::{
    Attribute, ColorOverLifetimeModifier, EffectAsset, EffectMaterial, EffectProperties,
    ExprWriter, Gradient, ImageSampleMapping, MotionIntegration, OrientMode, OrientModifier,
    ParticleEffect, ParticleTextureModifier, ScalarType, SetAttributeModifier, SimulationSpace,
    SlotDimension, SpawnerSettings, WriterExpr,
};

use crate::scenery::soft;

/// Seconds that one cloud of a smoldering wreck or an engine lasts.
pub const WISP: f32 = 1.5;

/// The looks of all smoke. An emitter's scale is the size of the effect, if not said otherwise.
#[derive(Resource)]
pub struct Smoke {
    cloud: Handle<Image>,
    /// A mushroom cloud 1.5 high: the rolling cap, the stem and the dust around its foot.
    pub cap: Handle<EffectAsset>,
    pub stem: Handle<EffectAsset>,
    pub skirt: Handle<EffectAsset>,
    /// A ball of fire that turns to smoke.
    pub fireball: Handle<EffectAsset>,
    /// Dust where someone fell.
    pub dust: Handle<EffectAsset>,
    /// Small fountains of dirt from bullets.
    pub dirt: Handle<EffectAsset>,
    /// Leaves a barrel along +x.
    pub muzzle: Handle<EffectAsset>,
    /// Rises from something that burns, for as long as the emitter is active.
    pub ember: Handle<EffectAsset>,
    /// Leaves an engine along +x. The property `size` is the size of its clouds.
    pub exhaust: Handle<EffectAsset>,
    /// Water that shoots up and rains down.
    pub spray: Handle<EffectAsset>,
    /// Foam that a ship leaves behind.
    pub wake: Handle<EffectAsset>,
}

impl Smoke {
    pub fn emitter(&self, look: &Handle<EffectAsset>) -> (ParticleEffect, EffectMaterial) {
        let images = vec![self.cloud.clone()];
        (ParticleEffect::new(look.clone()), EffectMaterial { images })
    }

    pub fn engine(&self, size: f32) -> (ParticleEffect, EffectMaterial, EffectProperties) {
        let (look, paint) = self.emitter(&self.exhaust);
        let size = [("size".to_owned(), size.into())];
        (
            look,
            paint,
            EffectProperties::default().with_properties(size),
        )
    }
}

pub fn setup(
    mut commands: Commands,
    mut looks: ResMut<Assets<EffectAsset>>,
    mut images: ResMut<Assets<Image>>,
) {
    let mut add = |look| looks.add(look);
    let smoke = Smoke {
        cloud: images.add(cloud()),
        cap: add(cap()),
        stem: add(stem()),
        skirt: add(skirt()),
        fireball: add(fireball()),
        dust: add(dust()),
        dirt: add(dirt()),
        muzzle: add(muzzle()),
        ember: add(ember()),
        exhaust: add(exhaust()),
        spray: add(spray()),
        wake: add(wake()),
    };
    commands.insert_resource(smoke);
}

/// A lumpy puff, lit from the upper left like everything on the board.
fn cloud() -> Image {
    const WIDE: i32 = 64;
    // Its rim bulges, so many together do not look like balls.
    let thick = |x: f32, y: f32| {
        let lumps = soft(x * 1.9 + 9., y * 1.9 + 3., 81, None) - 0.5;
        (1. - x.hypot(y) * (1. + 0.7 * lumps)).max(0.)
    };
    let pixels = (0..WIDE * WIDE).flat_map(|index| {
        let place = |at: i32| (at as f32 + 0.5) / WIDE as f32 * 2. - 1.;
        let (x, y) = (place(index % WIDE), place(index / WIDE));
        let here = thick(x, y);
        let up = (1. - x * x - y * y).max(0.).sqrt();
        let light = Vec3::new(x, y, up).dot(Vec3::new(-0.45, -0.7, 0.55));
        let grain = soft(x * 4.5, y * 4.5, 82, None) - 0.5;
        let light = (0.72 + 0.3 * light + 0.16 * grain).clamp(0.4, 1.);
        let edge = (1. - x.hypot(y)).max(0.) * 5.;
        let cover = (here * 2.6).min(1.) * edge.min(1.);
        let gray = (light * 255.) as u8;
        [gray, gray, gray, (cover * cover * 255.) as u8]
    });
    let size = Extent3d {
        width: WIDE as u32,
        height: WIDE as u32,
        depth_or_array_layers: 1,
    };
    Image::new(
        size,
        TextureDimension::D2,
        pixels.collect(),
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    )
}

/// The parts of a look that every one needs. Four random numbers from 0 to 1 belong to each
/// particle, and place and size follow from them and its age.
struct Plan {
    w: ExprWriter,
}

type Value = WriterExpr;

impl Plan {
    fn new() -> Self {
        Self {
            w: ExprWriter::new(),
        }
    }

    fn n(&self, value: f32) -> Value {
        self.w.lit(value)
    }

    fn age(&self) -> Value {
        self.w.attr(Attribute::AGE)
    }

    /// One of the four random numbers.
    fn odd(&self, index: usize) -> Value {
        const ALL: [Attribute; 4] = [
            Attribute::F32_0,
            Attribute::F32_1,
            Attribute::F32_2,
            Attribute::F32_3,
        ];
        self.w.attr(ALL[index])
    }

    /// From 0 toward 1.
    fn ease(&self, age: Value, rate: f32) -> Value {
        self.n(1.) - (age * self.n(-rate)).exp()
    }

    /// Grows at once and thins out at the end of its life.
    fn swell(&self, age: Value) -> Value {
        (age * self.n(8.)).clamp(self.n(0.), self.n(1.))
    }

    /// A direction all around, flat on the ground.
    fn around(&self, turn: Value) -> (Value, Value) {
        let angle = turn * self.n(TAU);
        (angle.clone().cos(), angle.sin())
    }

    /// `place` and `size` are worked out anew all the time.
    fn build(
        self,
        name: &str,
        (count, life): (u32, (f32, f32)),
        place: Value,
        size: Value,
        colors: &[(f32, [f32; 4])],
    ) -> EffectAsset {
        let spawner = SpawnerSettings::once((count as f32).into());
        let place = SetAttributeModifier::new(Attribute::POSITION, place.expr());
        let still = self.w.lit(Vec3::ZERO).expr();
        self.finish(name, (count, spawner), life, size, colors)
            .init(SetAttributeModifier::new(Attribute::POSITION, still))
            .update(place)
            .with_simulation_space(SimulationSpace::Local)
            .with_motion_integration(MotionIntegration::None)
    }

    fn finish(
        self,
        name: &str,
        (most, spawner): (u32, SpawnerSettings),
        (least, longest): (f32, f32),
        size: Value,
        colors: &[(f32, [f32; 4])],
    ) -> EffectAsset {
        let random = || self.w.rand(ScalarType::Float);
        let life = self.n(least) + random() * self.n(longest - least);
        let turn = (self.odd(3) - self.n(0.5)) * self.n(0.9) + self.age() * self.n(0.15);
        let set = SetAttributeModifier::new;
        let (life, age) = (set(Attribute::LIFETIME, life.expr()), self.n(0.).expr());
        let age = set(Attribute::AGE, age);
        let odds = [
            set(Attribute::F32_0, random().expr()),
            set(Attribute::F32_1, random().expr()),
            set(Attribute::F32_2, random().expr()),
            set(Attribute::F32_3, random().expr()),
        ];
        let none = set(Attribute::SIZE, self.n(0.).expr());
        let size = set(Attribute::SIZE, size.expr());
        let turn = turn.expr();
        let mut module = self.w.finish();
        module.add_texture_slot("cloud", SlotDimension::D2);
        let colors = colors.iter().map(|&(at, color)| (at, Vec4::from(color)));
        let mut look = EffectAsset::new(most, spawner, module)
            .with_name(name)
            .init(age)
            .init(life)
            .init(none);
        for odd in odds {
            look = look.init(odd);
        }
        look.update(size)
            .render(ParticleTextureModifier {
                texture_slot: 0,
                sample_mapping: ImageSampleMapping::Modulate,
            })
            .render(ColorOverLifetimeModifier::new(Gradient::from_keys(colors)))
            .render(OrientModifier::new(OrientMode::ParallelCameraDepthPlane).with_rotation(turn))
    }
}

const WHITE_HOT: [f32; 4] = [1., 0.88, 0.5, 1.];
const FLAME: [f32; 4] = [1., 0.42, 0.06, 1.];
const GLOW: [f32; 4] = [0.5, 0.12, 0.025, 0.95];
const SOOT: [f32; 4] = [0.115, 0.1, 0.095, 0.9];
const ASH: [f32; 4] = [0.27, 0.25, 0.24, 0.6];
const GONE: [f32; 4] = [0.3, 0.28, 0.27, 0.];
const SAND: [f32; 4] = [0.5, 0.42, 0.28, 0.75];
const SAND_GONE: [f32; 4] = [0.55, 0.48, 0.35, 0.];

/// Height of a mushroom's cap over time.
fn top(plan: &Plan) -> Value {
    plan.n(0.3) + plan.n(1.2) * plan.ease(plan.age(), 1.7) + plan.n(0.07) * plan.age()
}

fn cap() -> EffectAsset {
    let plan = Plan::new();
    let (n, age) = (|value| plan.n(value), plan.age());
    let wide = n(0.1) + n(0.25) * plan.ease(plan.age(), 2.2) + n(0.03) * plan.age();
    let tube = (n(0.08) + n(0.15) * plan.ease(plan.age(), 1.8)) * plan.odd(2).sqrt();
    // Up on the inside, out over the top and down on the outside.
    let roll = plan.odd(1) * n(TAU) - n(5.) * plan.ease(plan.age(), 0.55);
    let out = wide + tube.clone() * roll.clone().cos();
    let (x, z) = plan.around(plan.odd(0));
    let wind = age.clone() * age.clone() * n(0.03);
    let place = (x * out.clone() + wind).vec3(top(&plan) + tube * roll.sin(), z * out);
    let size = (n(0.2) + n(0.3) * plan.ease(plan.age(), 2.)) * (n(0.75) + n(0.5) * plan.odd(3));
    let size = size * plan.swell(age);
    let colors = [
        (0., WHITE_HOT),
        (0.09, FLAME),
        (0.24, GLOW),
        (0.36, SOOT),
        (0.72, ASH),
        (1., GONE),
    ];
    plan.build("cap", (150, (3.4, 4.8)), place, size, &colors)
}

fn stem() -> EffectAsset {
    let plan = Plan::new();
    let n = |value| plan.n(value);
    let high = plan.odd(0);
    // Wide at the foot and narrow in the middle.
    let foot = n(1.) - high.clone();
    let out = n(0.04) + n(0.13) * foot.clone() * foot.clone() * foot;
    let angle = plan.odd(1) * n(TAU) + n(0.9) * plan.age();
    let (x, z) = (angle.clone().cos(), angle.sin());
    let place = (x * out.clone()).vec3(high * top(&plan), z * out);
    let size = (n(0.16) + n(0.16) * plan.ease(plan.age(), 2.)) * plan.swell(plan.age());
    let colors = [
        (0., WHITE_HOT),
        (0.08, FLAME),
        (0.2, GLOW),
        (0.3, SOOT),
        (0.7, ASH),
        (1., GONE),
    ];
    plan.build("stem", (55, (2.6, 4.)), place, size, &colors)
}

fn skirt() -> EffectAsset {
    let plan = Plan::new();
    let n = |value| plan.n(value);
    let out = n(0.1) + (n(0.4) + n(0.4) * plan.odd(1)) * plan.ease(plan.age(), 2.6);
    let (x, z) = plan.around(plan.odd(0));
    let up = n(0.06) + n(0.1) * plan.odd(2) * plan.age();
    let place = (x * out.clone()).vec3(up, z * out);
    let size = (n(0.12) + n(0.2) * plan.ease(plan.age(), 2.)) * plan.swell(plan.age());
    let colors = [(0., SAND), (0.4, SAND), (1., SAND_GONE)];
    plan.build("skirt", (60, (1.2, 2.4)), place, size, &colors)
}

/// Flies apart in all directions upward and slows down.
fn spread(plan: &Plan, far: f32, rise: f32) -> Value {
    let n = |value| plan.n(value);
    let (x, z) = plan.around(plan.odd(0));
    let up = plan.odd(1);
    let flat = (n(1.) - up.clone() * up.clone()).sqrt();
    let out = n(far) * (n(0.35) + n(0.65) * plan.odd(2)) * plan.ease(plan.age(), 3.);
    let rise = n(0.08) + n(rise) * plan.age();
    (x * flat.clone() * out.clone()).vec3(up * out.clone() + rise, z * flat * out)
}

fn fireball() -> EffectAsset {
    let plan = Plan::new();
    let n = |value| plan.n(value);
    let place = spread(&plan, 0.42, 0.28);
    let size = (n(0.16) + n(0.26) * plan.ease(plan.age(), 3.)) * (n(0.7) + n(0.5) * plan.odd(3));
    let size = size * plan.swell(plan.age());
    let colors = [
        (0., WHITE_HOT),
        (0.1, FLAME),
        (0.26, GLOW),
        (0.4, SOOT),
        (0.7, ASH),
        (1., GONE),
    ];
    plan.build("fireball", (70, (0.9, 2.1)), place, size, &colors)
}

fn dust() -> EffectAsset {
    let plan = Plan::new();
    let n = |value| plan.n(value);
    let place = spread(&plan, 0.34, 0.12);
    let size = (n(0.12) + n(0.2) * plan.ease(plan.age(), 3.)) * plan.swell(plan.age());
    let colors = [(0., SAND), (0.3, SAND), (1., SAND_GONE)];
    plan.build("dust", (34, (0.7, 1.4)), place, size, &colors)
}

fn dirt() -> EffectAsset {
    let plan = Plan::new();
    let n = |value| plan.n(value);
    // Six bullets strike one after another, each at a place of its own.
    let shot = (plan.odd(0) * n(6.)).floor();
    let since = (plan.age() - shot.clone() * n(0.07)).max(n(0.));
    let (x, z) = plan.around(shot.clone() * n(0.38));
    let out = n(0.1) + n(0.2) * (shot * n(0.62)).fract();
    let (aside, ahead) = (plan.odd(1) - n(0.5), plan.odd(3) - n(0.5));
    let far = plan.ease(since.clone(), 5.) * n(0.16);
    let up = n(0.42) * plan.odd(2) * plan.ease(since.clone(), 6.);
    let place = (x * out.clone() + aside * far.clone()).vec3(up + n(0.03), z * out + ahead * far);
    let size = (n(0.05) + n(0.16) * plan.ease(since.clone(), 4.)) * plan.swell(since);
    let colors = [(0., SAND), (0.5, SAND), (1., SAND_GONE)];
    plan.build("dirt", (60, (0.7, 1.2)), place, size, &colors)
}

fn muzzle() -> EffectAsset {
    let plan = Plan::new();
    let n = |value| plan.n(value);
    let far = n(1.5) * plan.odd(0) * plan.ease(plan.age(), 4.);
    let (y, z) = plan.around(plan.odd(1));
    let wide = far.clone() * n(0.28) * plan.odd(2);
    let place = far.vec3(y * wide.clone() + n(0.25) * plan.age(), z * wide);
    let size = (n(0.25) + n(0.5) * plan.ease(plan.age(), 3.)) * plan.swell(plan.age());
    let colors = [
        (0., WHITE_HOT),
        (0.08, FLAME),
        (0.16, [0.3, 0.26, 0.23, 0.6]),
        (0.5, [0.4, 0.38, 0.36, 0.3]),
        (1., GONE),
    ];
    plan.build("muzzle", (26, (0.6, 1.2)), place, size, &colors)
}

/// Smoke that stays where it was made while its source moves on.
fn trail(
    name: &str,
    plan: Plan,
    rate: f32,
    way: Value,
    size: Value,
    colors: &[(f32, [f32; 4])],
) -> EffectAsset {
    let start = plan.w.lit(Vec3::ZERO).expr();
    let start = SetAttributeModifier::new(Attribute::POSITION, start);
    let way = SetAttributeModifier::new(Attribute::VELOCITY, way.expr());
    let spawner = SpawnerSettings::rate(rate.into());
    let life = (WISP * 0.7, WISP);
    plan.finish(name, (20, spawner), life, size, colors)
        .init(start)
        .init(way)
        .with_simulation_space(SimulationSpace::Global)
}

fn ember() -> EffectAsset {
    let plan = Plan::new();
    let n = |value| plan.n(value);
    let random = || plan.w.rand(ScalarType::Float) - plan.n(0.5);
    let way = (random() * n(0.16) + n(0.06)).vec3(n(0.5) + random() * n(0.2), random() * n(0.16));
    let size = (n(0.06) + n(0.2) * plan.ease(plan.age(), 1.4)) * plan.swell(plan.age());
    let colors = [
        (0., FLAME),
        (0.1, GLOW),
        (0.22, [0.07, 0.065, 0.06, 0.6]),
        (1., GONE),
    ];
    trail("ember", plan, 10., way, size, &colors)
}

fn exhaust() -> EffectAsset {
    let plan = Plan::new();
    let n = |value| plan.n(value);
    let wide = plan.w.add_property("size", 0.2.into());
    let wide = plan.w.prop(wide);
    let random = || plan.w.rand(ScalarType::Float) - plan.n(0.5);
    let way = (n(1.4) + random() * n(0.5)).vec3(n(0.5) + random() * n(0.4), random() * n(0.5));
    let size = wide * (n(0.4) + n(0.8) * plan.ease(plan.age(), 1.5)) * plan.swell(plan.age());
    let gray = [0.42, 0.41, 0.4];
    let colors = [
        (0., [gray[0], gray[1], gray[2], 0.5]),
        (0.3, [gray[0], gray[1], gray[2], 0.34]),
        (1., [0.5, 0.49, 0.48, 0.]),
    ];
    trail("exhaust", plan, 4., way, size, &colors)
}

fn spray() -> EffectAsset {
    let plan = Plan::new();
    let n = |value| plan.n(value);
    let (x, z) = plan.around(plan.odd(0));
    let out = (n(0.05) + n(0.3) * plan.odd(1)) * plan.ease(plan.age(), 2.);
    // Up fast, and down again under its own weight.
    let speed = n(1.6) + n(1.8) * plan.odd(2);
    let up = plan.age() * (speed - plan.age() * n(2.6));
    let place = (x * out.clone()).vec3(up.max(n(0.02)), z * out);
    let size = (n(0.1) + n(0.16) * plan.ease(plan.age(), 2.5)) * plan.swell(plan.age());
    let colors = [
        (0., [0.92, 0.97, 1., 0.95]),
        (0.5, [0.8, 0.91, 0.97, 0.7]),
        (1., [0.75, 0.88, 0.95, 0.]),
    ];
    plan.build("spray", (60, (0.8, 1.5)), place, size, &colors)
}

fn wake() -> EffectAsset {
    let plan = Plan::new();
    let n = |value| plan.n(value);
    let random = || plan.w.rand(ScalarType::Float) - plan.n(0.5);
    let way = (random() * n(0.35)).vec3(n(0.), random() * n(0.35));
    let size = (n(0.1) + n(0.16) * plan.ease(plan.age(), 1.5)) * plan.swell(plan.age());
    let colors = [
        (0., [0.93, 0.98, 1., 0.75]),
        (0.4, [0.88, 0.95, 1., 0.45]),
        (1., [0.85, 0.94, 1., 0.]),
    ];
    trail("wake", plan, 14., way, size, &colors)
}

#[cfg(test)]
mod tests {
    use bevy_hanabi::EffectShaderSources;

    use super::*;

    #[test]
    fn every_look_gives_correct_shaders() {
        let all = [
            cap(),
            stem(),
            skirt(),
            fireball(),
            dust(),
            dirt(),
            muzzle(),
            ember(),
            exhaust(),
            spray(),
            wake(),
        ];
        for look in all {
            if let Err(error) = EffectShaderSources::generate(&look, None, 0) {
                panic!("{}: {error}", look.name);
            }
        }
    }
}
