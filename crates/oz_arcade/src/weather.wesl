// What stands outside, as weather left it (see `weather.rs`). Everything here goes by where a point is in the
// world, so that no two places look the same although they are made of the same few pictures.

import bevy_pbr::render::{
    forward_io::{VertexOutput, FragmentOutput},
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{alpha_discard, apply_pbr_lighting, main_pass_post_lighting_processing},
};

struct Weather {
    // Where the map of the land begins, and one over how large it is.
    land: vec4<f32>,
    grass: vec4<f32>,
    // Its last number: how much dirt there is on everything.
    earth: vec4<f32>,
    // Its last number: how wet everything is.
    moss: vec4<f32>,
};

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var noise: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(101) var noise_sampler: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(102) var land: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(103) var land_sampler: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(104) var<uniform> weather: Weather;

// Above this nothing is ground.
const GROUND_HIGH: f32 = 0.35;

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    var pbr = pbr_input_from_standard_material(in, is_front);
    pbr.material.base_color = alpha_discard(pbr.material.flags, pbr.material.alpha_cutoff, pbr.material.base_color);
    let p = in.world_position.xyz;
    let n = normalize(in.world_normal);
    let flat_part = smoothstep(0.55, 0.8, n.y);

    // Along a wall and up it; or on the ground as on a map.
    let across = select(p.x, p.z, abs(n.x) > abs(n.z));
    let q = select(vec2<f32>(across, p.y), p.xz, n.y > 0.6);
    // (All pictures are asked for before any branch.) Red: clouds. Green: pebbles. Blue: fine grain. Alpha: cracks.
    let big = textureSample(noise, noise_sampler, q * 0.023 + vec2<f32>(0.37, 0.11));
    let mid = textureSample(noise, noise_sampler, q * 0.135);
    let fine = textureSample(noise, noise_sampler, q * 0.52);
    let fine_x = textureSample(noise, noise_sampler, q * 0.52 + vec2<f32>(0.006, 0.0));
    let fine_y = textureSample(noise, noise_sampler, q * 0.52 + vec2<f32>(0.0, 0.006));
    let streaks = textureSample(noise, noise_sampler, vec2<f32>(across * 0.21, p.y * 0.018 + across * 0.003));
    let here = textureSample(land, land_sampler, (p.xz - weather.land.xy) * weather.land.zw);

    var color = pbr.material.base_color.rgb;
    var rough = pbr.material.perceptual_roughness;
    let dirty = weather.earth.a;
    // Large, faint differences: nothing out of doors has one color all over.
    color *= mix(1.0, 0.62 + 0.76 * big.r, 0.75) * mix(1.0, 0.72 + 0.56 * mid.r, 0.55);
    // How uneven it is, in all.
    var bump = vec2<f32>(fine_x.b - fine.b, fine_y.b - fine.b) * 0.9;
    var puddle = 0.0;

    if (flat_part > 0.0 && p.y < GROUND_HIGH) {
        // (Dry ground does not shine: that is for the puddles.)
        rough = max(rough, 0.66);
        // Cracks, with something growing in the oldest.
        let crack = mid.a * smoothstep(0.42, 0.62, big.r + here.a * 0.25) * (1.0 - here.r);
        color = mix(color, color * 0.34, crack * 0.8);
        color = mix(color, weather.moss.rgb * (0.6 + 0.8 * fine.b), crack * smoothstep(0.35, 0.9, here.a + here.g) * 0.8);
        // Earth: it fills what is low first, and its edge is never a line.
        let ragged = (fine.b - 0.5) * 0.55 + (mid.b - 0.5) * 0.7 + (big.r - 0.5) * 0.5;
        let earth = smoothstep(0.34, 0.66, here.g + ragged * smoothstep(0.02, 0.3, here.g)) * dirty;
        let pebbles = smoothstep(0.35, 0.8, fine.g) * smoothstep(0.35, 0.65, mid.r);
        let soil = weather.earth.rgb * (0.45 + 0.9 * fine.b) * mix(0.75, 1.25, mid.r) + vec3<f32>(0.10, 0.095, 0.09) * pebbles;
        color = mix(color, soil, earth);
        bump = mix(bump, vec2<f32>(fine_x.g - fine.g, fine_y.g - fine.g) * 1.6 + bump, earth);
        rough = mix(rough, 0.92, earth);
        // Grass and moss over all of it.
        let green = smoothstep(0.36, 0.62, here.r + ((fine.b - 0.5) * 0.5 + (mid.b - 0.5) * 0.6) * smoothstep(0.02, 0.3, here.r));
        let blades = weather.grass.rgb * (0.40 + 1.1 * fine.b) * mix(vec3<f32>(0.62, 0.80, 0.80), vec3<f32>(1.50, 1.22, 0.80), smoothstep(0.25, 0.75, mid.r * 0.6 + big.b * 0.4));
        color = mix(color, blades, green * (1.0 - earth * 0.85));
        rough = mix(rough, 0.88, green);
        // Where nobody sweeps: along walls and under things.
        color *= 1.0 - 0.58 * here.a * (0.55 + 0.75 * mid.b);
        // Water stands where it is low.
        puddle = smoothstep(0.50, 0.60, here.b * weather.moss.a + (big.b - 0.5) * 0.45 + (mid.r - 0.5) * 0.35) * (1.0 - green);
        let damp = smoothstep(0.30, 0.58, here.b * weather.moss.a + (big.b - 0.5) * 0.45 + (mid.r - 0.5) * 0.35);
        color *= mix(1.0, 0.56, damp);
        rough = mix(rough, 0.5, damp * (1.0 - green));
    } else if (flat_part > 0.0) {
        // Roofs and the tops of things: stains, dust, a little moss.
        let stain = smoothstep(0.48, 0.72, mid.r + (fine.b - 0.5) * 0.4);
        color = mix(color, color * 0.55 + weather.earth.rgb * 0.10, stain * 0.7 * dirty);
        let green = smoothstep(0.60, 0.74, big.r + (fine.b - 0.5) * 0.45 + (mid.b - 0.5) * 0.3) * step(2.0, p.y);
        color = mix(color, weather.moss.rgb * (0.5 + 0.9 * fine.b), green * 0.7 * dirty);
        rough = mix(rough, 0.9, max(stain, green) * 0.6);
    } else {
        // Walls: what runs down them, what is splashed up, and what grows at the foot.
        let run = smoothstep(0.46, 0.78, streaks.r) * (0.55 + 0.6 * fine.b);
        color *= 1.0 - 0.42 * run * dirty;
        let foot = smoothstep(1.15, 0.0, p.y + (mid.r - 0.5) * 1.1);
        color = mix(color, color * 0.40 + weather.earth.rgb * 0.22, foot * 0.75 * dirty);
        let green = smoothstep(0.55, 0.0, p.y + (mid.b - 0.5) * 1.3) * smoothstep(0.45, 0.6, big.r);
        color = mix(color, weather.moss.rgb * (0.5 + 0.8 * fine.b), green * 0.6 * dirty);
        rough = mix(rough, 0.92, max(foot, run) * 0.5);
    }
    rough = clamp(rough + (fine.b - 0.5) * 0.22, 0.05, 1.0);

    // The bumps turn the way the surface looks.
    let side = normalize(select(vec3<f32>(1.0, 0.0, 0.0), vec3<f32>(0.0, 0.0, 1.0), abs(n.x) > 0.7));
    let other = select(vec3<f32>(0.0, 1.0, 0.0), vec3<f32>(0.0, 0.0, 1.0), n.y > 0.6);
    pbr.N = normalize(pbr.N - side * bump.x - other * bump.y);

    pbr.N = normalize(mix(pbr.N, n, puddle));
    color = mix(color, color * 0.55, puddle);
    rough = mix(rough, 0.05, puddle);
    pbr.material.reflectance = mix(pbr.material.reflectance, vec3<f32>(0.55), puddle);

    pbr.material.base_color = vec4<f32>(color, pbr.material.base_color.a);
    pbr.material.perceptual_roughness = rough;
    var out: FragmentOutput;
    out.color = main_pass_post_lighting_processing(pbr, apply_pbr_lighting(pbr));
    return out;
}
