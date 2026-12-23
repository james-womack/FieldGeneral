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
    let ease = part * part * (3.0 - 2.0 * part);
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

fn ripple(at: vec2<f32>) -> f32 {
    let time = sea.x;
    let one = noise(at + vec2(0.0, 0.22 * time), 3.0);
    let two = noise(at - vec2(0.0, 0.31 * time) + vec2(0.0, 17.0), 6.0);
    return 0.65 * one + 0.35 * two;
}

fn height(at: vec2<f32>, shore: f32) -> f32 {
    return swell(at) * strength(shore) + ripple(at) * 0.05 * smoothstep(0.0, 0.5, shore);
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

    let step = 0.05;
    let here = height(at, shore);
    let slope = vec2(
        height(at + vec2(step, 0.0), shore) - here,
        height(at + vec2(0.0, step), shore) - here,
    ) / step;
    let normal = normalize(vec3(-slope.x, 1.0, -slope.y));

    // From clear shallows to dark depths.
    let shallow = vec3(0.13, 0.45, 0.46);
    let middle = vec3(0.035, 0.235, 0.36);
    let deep = vec3(0.012, 0.085, 0.19);
    var color = mix(shallow, middle, smoothstep(0.0, 0.9, shore));
    color = mix(color, deep, smoothstep(0.8, 3.4, shore));
    // Crests let light through and troughs are dark.
    color *= 1.0 + 0.3 * (ripple(at) - 0.5) - 0.35 * wide * smoothstep(0.0, -0.75, wave);
    color = mix(color, middle * 1.5, 0.75 * wide * smoothstep(0.0, 0.95, wave));
    var alpha = mix(0.32, 0.95, smoothstep(0.0, 1.9, shore));

    // A net of light on the bed where it is shallow.
    let web = 1.0 - abs(2.0 * noise(at + 0.2 * vec2(0.0, time) + 0.25 * ripple(at), 4.0) - 1.0);
    let light = pow(web, 7.0) * (1.0 - smoothstep(0.15, 1.1, shore));
    color += vec3(0.3, 0.42, 0.36) * light * 0.5;
    alpha += 0.25 * light;

    // Foam laps at the shore, and thin lines roll in toward it.
    let rough = noise(at + vec2(0.0, 0.1 * time), 7.0);
    let edge = shore + 0.05 * (rough - 0.5) + 0.018 * sin(0.9 * time + 9.0 * noise(at, 1.0));
    var foam = 1.0 - smoothstep(0.03, 0.075, edge);
    let line = abs(fract(1.7 * shore + 0.13 * time + 0.35 * noise(at, 1.0)) - 0.5);
    foam += smoothstep(0.44, 0.49, line) * smoothstep(0.35, 0.6, rough) * 0.55
        * (1.0 - smoothstep(0.15, 0.85, shore));
    // Thin torn white along the highest crests.
    let torn = noise(at + vec2(0.0, 0.05 * time), 13.0);
    let crest = wave + 0.35 * (rough - 0.5);
    foam += smoothstep(0.7, 0.95, crest) * smoothstep(0.45, 0.8, torn) * 0.5 * wide;
    foam = clamp(foam, 0.0, 1.0);
    color = mix(color, vec3(0.8, 0.88, 0.88), foam);
    alpha = clamp(max(alpha, foam * 0.9), 0.0, 1.0);

    var input = pbr_input_from_standard_material(in, is_front);
    input.material.base_color = vec4(color, alpha);
    input.material.perceptual_roughness = mix(0.24, 0.8, foam);
    input.world_normal = normal;
    input.N = normal;
    var out: FragmentOutput;
    out.color = apply_pbr_lighting(input);
    out.color = main_pass_post_lighting_processing(input, out.color);
    return out;
}
