// Water with depth. The mesh gives the distance to the shore as uv.x, in tiles, and the bed lies under
// it as a mesh of its own. Everything repeats after 48 tiles along x, as the map behind the menu does.
import bevy_pbr::render::{
    forward_io::{Vertex, VertexOutput, FragmentOutput, decompress_vertex},
    mesh_functions,
    view_transformations::position_world_to_clip,
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing},
};

/// x is the time in seconds.
@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> sea: vec4<f32>;

const ROUND: f32 = 48.0;
const TURN: f32 = 0.13089969; // one full wave in 48 tiles

fn chance(at: vec2<i32>) -> f32 {
    var value = (u32(at.x) * 0x9E3779B1u) ^ (u32(at.y) * 0x85EBCA77u);
    value = (value ^ (value >> 15u)) * 0x2C1B3C6Du;
    value = (value ^ (value >> 12u)) * 0x297A2D39u;
    return f32((value ^ (value >> 15u)) >> 8u) / 16777216.0;
}

/// Soft noise from 0 to 1 with `fine` steps a tile, a whole number.
fn noise(at: vec2<f32>, fine: f32) -> f32 {
    let place = at * fine;
    let cell = floor(place);
    let part = place - cell;
    let ease = part * part * part * (part * (part * 6.0 - 15.0) + 10.0);
    let round = ROUND * fine;
    let left = i32(cell.x - floor(cell.x / round) * round);
    let right = select(left + 1, 0, f32(left) + 1.0 >= round);
    let top = i32(cell.y);
    return mix(
        mix(chance(vec2(left, top)), chance(vec2(right, top)), ease.x),
        mix(chance(vec2(left, top + 1)), chance(vec2(right, top + 1)), ease.x),
        ease.y,
    );
}

/// Long waves with narrow crests, from -1 to 1.
fn swell(at: vec2<f32>) -> f32 {
    let time = sea.x;
    let one = 0.5 + 0.5 * sin(TURN * 11.0 * at.x + 1.1 * at.y + 1.0 * time);
    let two = 0.5 + 0.5 * sin(TURN * 17.0 * at.x - 1.5 * at.y + 1.4 * time);
    let three = 0.5 + 0.5 * sin(TURN * 5.0 * at.x + 2.3 * at.y - 0.9 * time);
    return 2.0 * (0.5 * pow(one, 1.7) + 0.27 * pow(two, 1.7) + 0.23 * three) - 0.8;
}

/// Only wide water swells.
fn strength(shore: f32) -> f32 {
    return 0.11 * smoothstep(0.6, 2.6, shore);
}

/// Layers of noise that drift against each other, so no pattern shows, from 0 to 1.
fn ripple(at: vec2<f32>) -> f32 {
    let time = sea.x;
    // Bent by a slow, wide noise.
    let bent = at + 0.35 * vec2(noise(at + vec2(0.0, 0.07 * time), 1.0), noise(at + vec2(0.0, 31.0), 1.0));
    let one = noise(bent + vec2(0.0, 0.2 * time), 2.0);
    let two = noise(bent - vec2(0.0, 0.27 * time) + vec2(0.0, 17.0), 5.0);
    let three = noise(bent + vec2(0.0, 0.36 * time) + vec2(0.0, 5.0), 11.0);
    return 0.5 * one + 0.32 * two + 0.18 * three;
}

fn height(at: vec2<f32>, shore: f32) -> f32 {
    return swell(at) * strength(shore) + ripple(at) * mix(0.035, 0.085, smoothstep(0.0, 1.5, shore));
}

/// Torn, soft patches, from 0 to 1.
fn torn(at: vec2<f32>) -> f32 {
    return 0.45 * noise(at, 4.0) + 0.33 * noise(at + vec2(0.0, 9.0), 9.0)
        + 0.22 * noise(at + vec2(0.0, 23.0), 19.0);
}

/// Light that the waves gather on the bed.
fn caustics(at: vec2<f32>) -> f32 {
    let time = sea.x;
    let bent = at + 0.3 * vec2(ripple(at), ripple(at + vec2(0.0, 40.0)));
    let one = abs(noise(bent + vec2(0.0, 0.13 * time), 3.0) - 0.5);
    let two = abs(noise(bent - vec2(0.0, 0.17 * time) + vec2(0.0, 13.0), 4.0) - 0.5);
    return exp(-9.0 * (one + two));
}

@vertex
fn vertex(packed: Vertex) -> VertexOutput {
    let point = decompress_vertex(packed, packed.instance_index);
    var out: VertexOutput;
    let place = mesh_functions::get_world_from_local(packed.instance_index);
    out.world_position = mesh_functions::mesh_position_local_to_world(place, vec4(point.position, 1.0));
    out.world_position.y += swell(out.world_position.xz) * strength(point.uv.x);
    out.world_normal = vec3(0.0, 1.0, 0.0);
    out.uv = point.uv;
    out.position = position_world_to_clip(out.world_position.xyz);
    @if(VERTEX_OUTPUT_INSTANCE_INDEX)
    out.instance_index = packed.instance_index;
    return out;
}

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    let time = sea.x;
    let at = in.world_position.xz;
    let shore = in.uv.x;
    let wide = smoothstep(0.6, 2.6, shore);
    let wave = swell(at);

    let step = 0.035;
    let here = height(at, shore);
    let slope = vec2(
        height(at + vec2(step, 0.0), shore) - here,
        height(at + vec2(0.0, step), shore) - here,
    ) / step;
    let normal = normalize(vec3(-slope.x, 1.0, -slope.y));

    // Water swallows red first and blue last, so its color follows the depth without a border.
    let depth = 0.62 * (1.0 - exp(-0.75 * shore)) + 0.03 * wide * wave;
    let left = exp(-max(depth, 0.0) * vec3(11.0, 4.6, 3.4));
    var color = mix(vec3(0.008, 0.07, 0.165), vec3(0.2, 0.46, 0.44), left);
    // Light shines through crests, and troughs are dark.
    color *= 1.0 + 0.25 * (ripple(at) - 0.5) - 0.3 * wide * smoothstep(0.1, -0.75, wave);
    color += vec3(0.02, 0.13, 0.15) * wide * smoothstep(-0.1, 0.95, wave);
    var alpha = 1.0 - exp(-4.6 * max(depth, 0.0));

    let light = caustics(at) * exp(-1.9 * shore) * smoothstep(0.0, 0.25, shore);
    color += vec3(0.42, 0.5, 0.4) * light * 0.45;
    alpha += 0.22 * light;

    // A thin film of water runs up the shore and back, and leaves lace behind.
    let tear = torn(at + vec2(0.0, 0.06 * time));
    let wash = 0.09 + 0.05 * sin(0.8 * time + 7.0 * noise(at, 1.0));
    var foam = 0.85 * exp(-pow(shore / wash, 2.0)) * smoothstep(0.25, 0.7, tear + 0.15);
    // Low waves break on their way in and fade.
    let phase = fract(0.09 * time + 0.8 * shore + 0.5 * noise(at, 1.0));
    let breaker = exp(-pow((phase - 0.5) / 0.09, 2.0));
    foam += 0.4 * breaker * smoothstep(0.42, 0.75, tear) * smoothstep(0.08, 0.3, shore) * exp(-1.6 * shore);
    // Thin torn white along the highest crests.
    let crest = smoothstep(0.55, 1.05, wave + 0.5 * (noise(at, 2.0) - 0.5));
    foam += 0.55 * crest * smoothstep(0.5, 0.78, tear) * wide;
    foam = clamp(foam, 0.0, 1.0);
    color = mix(color, vec3(0.82, 0.88, 0.88), foam);
    alpha = clamp(max(alpha, foam * 0.9), 0.0, 1.0);

    var input = pbr_input_from_standard_material(in, is_front);
    input.material.base_color = vec4(color, alpha);
    input.material.perceptual_roughness = mix(0.2, 0.8, foam);
    input.world_normal = normal;
    input.N = normal;
    var out: FragmentOutput;
    out.color = apply_pbr_lighting(input);
    // The flatter the look at a wave, the more sky it mirrors.
    let glance = pow(1.0 - clamp(dot(normal, input.V), 0.0, 1.0), 4.0);
    let sky = vec3(0.5, 0.68, 0.85) * (0.05 + 1.5 * glance) * (1.0 - foam);
    out.color = vec4(out.color.rgb + sky * 0.5 * smoothstep(0.0, 0.5, shore), out.color.a);
    out.color = main_pass_post_lighting_processing(input, out.color);
    return out;
}
