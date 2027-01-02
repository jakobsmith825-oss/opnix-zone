// Light that goes from one thing to the next (see `cinema.rs`). All of it is worked out from the picture itself, with how
// far away everything is and which way it looks: what is not in the picture gives no light and is not mirrored.

import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput;
import bevy_render::view::View;

struct Cinema {
    // Where the map of the land begins, and one over how large it is.
    land: vec4<f32>,
    // Where the sun is, and how deep the shadows right beside things are.
    sun: vec4<f32>,
    // The sky low and high; their last numbers are how wet the land is, and how much of a mirror water is.
    low: vec4<f32>,
    high: vec4<f32>,
    // How much light is thrown back, how much of it hangs in the air, and how many lamps there are.
    much: vec4<f32>,
    // Where each lamp is and how far it reaches, and its color.
    lamps: array<vec4<f32>, 32>,
};

@group(0) @binding(0) var picture: texture_2d<f32>;
@group(0) @binding(1) var smooth_sampler: sampler;
@group(0) @binding(2) var depths: texture_depth_2d;
@group(0) @binding(3) var normals: texture_2d<f32>;
@group(0) @binding(4) var<uniform> view: View;
@group(0) @binding(5) var<uniform> cinema: Cinema;
@group(0) @binding(6) var noise: texture_2d<f32>;
@group(0) @binding(7) var noise_sampler: sampler;
@group(0) @binding(8) var land: texture_2d<f32>;
@group(0) @binding(9) var land_sampler: sampler;
// (Only the second pass has this: what the first one found.)
@group(0) @binding(10) var found: texture_2d<f32>;

const TURN: f32 = 6.2831853;
// Light that comes back from further than this is not looked for, in metres.
const BOUNCE_FAR: f32 = 3.2;
const BOUNCE_LOOKS: i32 = 14;
// A shadow right beside a thing is so long at most.
const TOUCH_FAR: f32 = 0.55;
const TOUCH_LOOKS: i32 = 10;
const MIRROR_LOOKS: i32 = 30;
const MIRROR_FAR: f32 = 16.0;
// As in `weather.wesl`: above this nothing is ground.
const GROUND_HIGH: f32 = 0.35;

fn pixel_of(uv: vec2<f32>) -> vec2<i32> {
    let size = vec2<i32>(textureDimensions(depths));
    return clamp(vec2<i32>(uv * vec2<f32>(size)), vec2<i32>(0), size - 1);
}
fn depth_at(uv: vec2<f32>) -> f32 {
    return textureLoad(depths, pixel_of(uv), 0);
}
// Depth is how near something is: this is how far, in metres.
fn far_of(depth: f32) -> f32 {
    return view.clip_from_view[3][2] / max(depth, 1e-7);
}
fn place_of(uv: vec2<f32>, depth: f32) -> vec3<f32> {
    let p = view.world_from_clip * vec4<f32>(uv * vec2<f32>(2.0, -2.0) + vec2<f32>(-1.0, 1.0), depth, 1.0);
    return p.xyz / p.w;
}
fn normal_at(uv: vec2<f32>) -> vec3<f32> {
    return normalize(textureLoad(normals, pixel_of(uv), 0).xyz * 2.0 - 1.0);
}
// Where a place is in the picture, and how far away.
fn seen_at(p: vec3<f32>) -> vec3<f32> {
    let c = view.clip_from_world * vec4<f32>(p, 1.0);
    return vec3<f32>(c.xy / c.w * vec2<f32>(0.5, -0.5) + 0.5, c.w);
}
// The same numbers in every square of four by four, so that a blur over four by four leaves nothing of them.
fn speckle(at: vec2<f32>) -> f32 {
    let p = vec2<u32>(at) % 4u;
    let row = array<vec4<f32>, 4>(vec4<f32>(0.0, 8.0, 2.0, 10.0), vec4<f32>(12.0, 4.0, 14.0, 6.0), vec4<f32>(3.0, 11.0, 1.0, 9.0), vec4<f32>(15.0, 7.0, 13.0, 5.0));
    return (row[p.y][p.x] + 0.5) / 16.0;
}

// ---- First: what light comes from near by, and what stands between here and the sun. Half as many points each way.

@fragment
fn gather(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let depth = depth_at(in.uv);
    if (depth <= 0.0) {
        return vec4<f32>(0.0, 0.0, 0.0, 1.0);
    }
    let p = place_of(in.uv, depth);
    let n = normal_at(in.uv);
    let away = far_of(depth);
    let dice = speckle(in.position.xy);
    let shape = view.viewport.z / view.viewport.w;
    // (So large is that in the picture; near things do not get all of it, or the looks lie too far apart.)
    let wide = min(BOUNCE_FAR * view.clip_from_view[1][1] * 0.5 / away, 0.30);
    var light = vec3<f32>(0.0);
    for (var i = 0; i < BOUNCE_LOOKS; i++) {
        let k = (f32(i) + dice) / f32(BOUNCE_LOOKS);
        let turn = (f32(i) * 0.618034 + dice) * TURN;
        let uv = in.uv + vec2<f32>(cos(turn) / shape, sin(turn)) * wide * mix(0.06, 1.0, k);
        if (any(uv < vec2<f32>(0.0)) || any(uv > vec2<f32>(1.0))) {
            continue;
        }
        let there = depth_at(uv);
        if (there <= 0.0) {
            continue;
        }
        let between = place_of(uv, there) - p;
        let square = dot(between, between);
        let way = between / sqrt(max(square, 1e-5));
        // What looks at this place and is before it; all that is near counts alike, or corners would burn.
        let gets = max(dot(n, way) - 0.05, 0.0) * clamp(dot(normal_at(uv), -way) + 0.25, 0.0, 1.0);
        let color = min(textureSampleLevel(picture, smooth_sampler, uv, 0.0).rgb, vec3<f32>(3.0));
        light += color * gets * k / (0.35 + square * 0.55);
    }
    light *= 4.0 / f32(BOUNCE_LOOKS);

    var open = 1.0;
    let sun = cinema.sun.xyz;
    if (cinema.sun.w > 0.0 && dot(n, sun) > 0.0) {
        for (var i = 0; i < TOUCH_LOOKS; i++) {
            let k = (f32(i) + 0.3 + dice * 0.7) / f32(TOUCH_LOOKS);
            let at = seen_at(p + n * 0.012 + sun * TOUCH_FAR * k * k);
            let behind = at.z - far_of(depth_at(at.xy));
            if (behind > 0.012 + away * 0.0008 && behind < 0.30) {
                open = smoothstep(0.55, 1.0, k);
                break;
            }
        }
    }
    return vec4<f32>(light, open);
}

// ---- Then: all of it laid over the picture.

// (With clouds, which stay where they are when one walks by.)
fn sky(p: vec3<f32>, way: vec3<f32>) -> vec3<f32> {
    let clouds = textureSampleLevel(noise, noise_sampler, way.xz / (way.y + 0.25) * 0.11 + p.xz * 0.004, 1.5).r;
    let clear = mix(cinema.low.rgb, cinema.high.rgb, sqrt(clamp(way.y, 0.0, 1.0)));
    return mix(clear, vec3<f32>(dot(clear, vec3<f32>(0.25, 0.60, 0.15))), 0.40) * mix(0.55, 1.75, smoothstep(0.32, 0.72, clouds));
}

// How much water stands here, and how damp it is around it: word for word what `weather.wesl` paints.
fn water(p: vec3<f32>, away: f32) -> vec2<f32> {
    let here = textureSampleLevel(land, land_sampler, (p.xz - cinema.land.xy) * cinema.land.zw, 0.0);
    let fine_enough = log2(max(away / view.viewport.w * 1024.0 / view.clip_from_view[1][1] * 2.0 * 0.135, 1.0));
    let big = textureSampleLevel(noise, noise_sampler, p.xz * 0.023 + vec2<f32>(0.37, 0.11), max(fine_enough - 2.5, 0.0));
    let mid = textureSampleLevel(noise, noise_sampler, p.xz * 0.135, fine_enough);
    let low = here.b * cinema.low.w + (big.b - 0.5) * 0.45 + (mid.r - 0.5) * 0.35;
    let bare = 1.0 - smoothstep(0.30, 0.55, here.r);
    return vec2<f32>(smoothstep(0.50, 0.60, low), smoothstep(0.30, 0.58, low)) * bare;
}

// What is seen from here in that direction: its color, and how sure that is.
fn mirrored(p: vec3<f32>, way: vec3<f32>, dice: f32) -> vec4<f32> {
    var last = 0.0;
    for (var i = 0; i < MIRROR_LOOKS; i++) {
        let k = (f32(i) + 0.4 + dice * 0.6) / f32(MIRROR_LOOKS);
        let go = MIRROR_FAR * k * k;
        let at = seen_at(p + way * go);
        if (any(at.xy < vec2<f32>(0.0)) || any(at.xy > vec2<f32>(1.0)) || at.z <= 0.0) {
            break;
        }
        let behind = at.z - far_of(depth_at(at.xy));
        if (behind > 0.02 && behind < 0.25 + (go - last) * 1.3) {
            // (Somewhere in this step: half of it, and half of that, and so on.)
            var from_here = last;
            var to_there = go;
            for (var j = 0; j < 5; j++) {
                let half_way = (from_here + to_there) * 0.5;
                let look = seen_at(p + way * half_way);
                if (look.z > far_of(depth_at(look.xy)) + 0.01) { to_there = half_way; } else { from_here = half_way; }
            }
            let uv = seen_at(p + way * to_there).xy;
            let edge = min(min(uv.x, 1.0 - uv.x), min(uv.y, 1.0 - uv.y));
            return vec4<f32>(min(textureSampleLevel(picture, smooth_sampler, uv, 0.0).rgb, vec3<f32>(6.0)), smoothstep(0.0, 0.09, edge) * smoothstep(1.0, 0.7, k));
        }
        last = go;
    }
    return vec4<f32>(0.0);
}

// What hangs in the air shines around every lamp, as far as one sees.
fn shine(from_here: vec3<f32>, way: vec3<f32>, far: f32) -> vec3<f32> {
    var all = vec3<f32>(0.0);
    for (var i = 0; i < i32(cinema.much.z); i++) {
        let lamp = cinema.lamps[i * 2];
        let to = lamp.xyz - from_here;
        let along = dot(to, way);
        let beside = sqrt(max(dot(to, to) - along * along, 0.0) + 0.20);
        if (beside > lamp.w) {
            continue;
        }
        let lit = (atan((far - along) / beside) - atan(-along / beside)) / beside;
        // (Lamps shine downwards.)
        let over = (from_here + way * clamp(along, 0.0, far)).y - lamp.y;
        let fade = (1.0 - beside / lamp.w) * mix(1.0, 0.45, smoothstep(-0.2, 0.9, over));
        all += cinema.lamps[i * 2 + 1].rgb * max(lit, 0.0) * fade * fade;
    }
    return all;
}

@fragment
fn compose(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let was = textureSampleLevel(picture, smooth_sampler, in.uv, 0.0);
    var color = was.rgb;
    let depth = depth_at(in.uv);
    let eye = view.world_position;
    let p = place_of(in.uv, max(depth, 1e-6));
    let way = normalize(p - eye);
    if (depth > 0.0) {
        let n = normal_at(in.uv);
        let away = far_of(depth);
        // (What was found near by on the same surface: four by four, the size of the speckle.)
        let size = vec2<i32>(textureDimensions(found));
        let middle = in.uv * vec2<f32>(size) - 0.5;
        var sum = vec4<f32>(0.0);
        var weight = 0.0;
        for (var y = -1; y <= 2; y++) {
            for (var x = -1; x <= 2; x++) {
                let at = clamp(vec2<i32>(floor(middle)) + vec2<i32>(x, y), vec2<i32>(0), size - 1);
                let uv = (vec2<f32>(at) + 0.5) / vec2<f32>(size);
                let w = exp(-abs(far_of(depth_at(uv)) - away) * 26.0 / (1.0 + away * 0.08)) + 1e-4;
                sum += textureLoad(found, at, 0) * w;
                weight += w;
            }
        }
        let got = sum / weight;
        // (Nobody knows any more what color a thing has by itself: this is near enough. Dark things throw back little.)
        let bright = max(max(color.r, color.g), color.b);
        let own = color / (bright + 0.10);
        color *= mix(1.0, got.a, cinema.sun.w);
        color += own * got.rgb * cinema.much.x * (0.25 + 0.75 * clamp(bright * 5.0, 0.0, 1.0));

        if (n.y > 0.6 && p.y < GROUND_HIGH && cinema.high.w > 0.0) {
            let wet = water(p, away);
            if (wet.y > 0.01) {
                let dice = speckle(in.position.xy);
                // Still water is smooth; what is only damp has the stone in it.
                let rough = mix(0.22, 0.012, wet.x);
                let uneven = textureSampleLevel(noise, noise_sampler, p.xz * 0.52, 1.0).bg - 0.5;
                let up = normalize(vec3<f32>(uneven.x * rough, 1.0, uneven.y * rough + (dice - 0.5) * rough * 0.7));
                let back = reflect(way, up);
                let hit = mirrored(p + vec3<f32>(0.0, 0.015, 0.0), back, dice);
                let slant = pow(1.0 - clamp(dot(-way, up), 0.0, 1.0), 5.0);
                let share = clamp((0.38 + 0.62 * slant) * mix(0.42 * wet.y, 1.0, wet.x) * cinema.high.w, 0.0, 1.0);
                color = mix(color, mix(sky(p, back), hit.rgb, hit.a), share);
            }
        }
    }
    let far = select(60.0, distance(p, eye), depth > 0.0);
    color += shine(eye, way, min(far, 60.0)) * cinema.much.y;
    return vec4<f32>(color, was.a);
}
