//! What each world looks like: sky, light, fog, colors and surfaces. All computed.

use crate::level::Skin;
use bevy::{
    asset::RenderAssetUsages,
    image::{ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor},
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat, TextureViewDescriptor, TextureViewDimension},
};
use std::f32::consts::{PI, TAU};

pub struct Look {
    pub zenith: Vec3,
    pub horizon: Vec3,
    /// Below the horizon.
    pub deep: Vec3,
    pub sun_dir: Vec3,
    pub sun: Vec3,
    /// How bright the sunlight is on the ground (lux).
    pub lux: f32,
    /// How much light the sky itself gives.
    pub sky_light: f32,
    pub fog: Vec3,
    pub fog_far: f32,
    pub track: Vec3,
    pub accent: Vec3,
    pub wall: Vec3,
    /// Glowing edges.
    pub trim: Vec3,
    pub trim_glow: f32,
    pub metal: f32,
    pub rough: f32,
    /// For menus.
    pub ui: Vec3,
}

pub fn look(world: u8) -> &'static Look {
    const V: fn(f32, f32, f32) -> Vec3 = Vec3::new;
    static LOOKS: std::sync::OnceLock<[Look; 5]> = std::sync::OnceLock::new();
    let all = LOOKS.get_or_init(|| {
        [
            // Sky Gardens: late morning above the clouds.
            Look { zenith: V(0.05, 0.19, 0.60), horizon: V(0.50, 0.74, 0.98), deep: V(0.30, 0.52, 0.86), sun_dir: V(-0.45, 0.62, 0.64), sun: V(1.0, 0.93, 0.78), lux: 9_500.0, sky_light: 0.75, fog: V(0.42, 0.62, 0.92), fog_far: 900.0, track: V(0.62, 0.53, 0.40), accent: V(0.16, 0.44, 0.12), wall: V(0.48, 0.38, 0.30), trim: V(1.0, 0.72, 0.22), trim_glow: 2.2, metal: 0.0, rough: 0.62, ui: V(0.45, 0.85, 0.35) },
            // Neon Harbor: two in the morning, everything lit from below.
            Look { zenith: V(0.010, 0.010, 0.045), horizon: V(0.16, 0.05, 0.24), deep: V(0.012, 0.016, 0.045), sun_dir: V(0.35, 0.55, 0.76), sun: V(0.50, 0.60, 1.0), lux: 4_200.0, sky_light: 3.6, fog: V(0.060, 0.030, 0.110), fog_far: 420.0, track: V(0.17, 0.18, 0.30), accent: V(0.42, 0.10, 0.52), wall: V(0.10, 0.12, 0.22), trim: V(0.05, 0.85, 1.0), trim_glow: 9.0, metal: 0.55, rough: 0.28, ui: V(0.10, 0.90, 1.0) },
            // Glasswind: a pale sun on ice, aurora overhead.
            Look { zenith: V(0.05, 0.14, 0.33), horizon: V(0.58, 0.74, 0.88), deep: V(0.36, 0.52, 0.68), sun_dir: V(0.62, 0.36, -0.70), sun: V(1.0, 0.86, 0.78), lux: 7_500.0, sky_light: 1.05, fog: V(0.52, 0.68, 0.84), fog_far: 460.0, track: V(0.66, 0.76, 0.86), accent: V(0.16, 0.42, 0.66), wall: V(0.45, 0.60, 0.76), trim: V(0.35, 0.85, 1.0), trim_glow: 3.5, metal: 0.05, rough: 0.38, ui: V(0.55, 0.88, 1.0) },
            // Cinderworks: smoke, and fire underneath.
            Look { zenith: V(0.035, 0.018, 0.022), horizon: V(0.42, 0.13, 0.05), deep: V(0.95, 0.24, 0.03), sun_dir: V(-0.60, 0.42, -0.68), sun: V(1.0, 0.55, 0.30), lux: 5_200.0, sky_light: 1.25, fog: V(0.20, 0.070, 0.040), fog_far: 380.0, track: V(0.23, 0.21, 0.21), accent: V(0.52, 0.22, 0.07), wall: V(0.20, 0.19, 0.20), trim: V(1.0, 0.33, 0.05), trim_glow: 8.0, metal: 0.65, rough: 0.42, ui: V(1.0, 0.48, 0.15) },
            // Far Orbit: hard sun, black sky, a nebula.
            Look { zenith: V(0.012, 0.008, 0.035), horizon: V(0.055, 0.025, 0.115), deep: V(0.010, 0.008, 0.030), sun_dir: V(0.70, 0.50, 0.50), sun: V(1.0, 0.97, 0.92), lux: 9_000.0, sky_light: 1.1, fog: V(0.030, 0.018, 0.070), fog_far: 900.0, track: V(0.70, 0.71, 0.77), accent: V(0.34, 0.20, 0.66), wall: V(0.30, 0.31, 0.38), trim: V(0.70, 0.35, 1.0), trim_glow: 7.0, metal: 0.25, rough: 0.35, ui: V(0.74, 0.50, 1.0) },
        ]
    });
    &all[(world as usize).min(4)]
}

pub fn color(v: Vec3) -> Color {
    Color::linear_rgb(v.x, v.y, v.z)
}

// ---- Noise --------------------------------------------------------------------------------

fn hash(p: IVec3, seed: u32) -> f32 {
    let mut h = seed ^ (p.x as u32).wrapping_mul(0x8da6_b343) ^ (p.y as u32).wrapping_mul(0xd816_3841) ^ (p.z as u32).wrapping_mul(0xcb1a_b31f);
    h = (h ^ (h >> 15)).wrapping_mul(0x2c1b_3c6d);
    h = (h ^ (h >> 12)).wrapping_mul(0x297a_2d39);
    (h ^ (h >> 15)) as f32 / u32::MAX as f32
}

pub fn noise(p: Vec3, seed: u32) -> f32 {
    let cell = p.floor();
    let f = p - cell;
    let f = f * f * (3.0 - 2.0 * f);
    let i = cell.as_ivec3();
    let at = |x, y, z| hash(i.wrapping_add(IVec3::new(x, y, z)), seed);
    let mix = |a: f32, b: f32, t: f32| a + (b - a) * t;
    let layer = |z| mix(mix(at(0, 0, z), at(1, 0, z), f.x), mix(at(0, 1, z), at(1, 1, z), f.x), f.y);
    mix(layer(0), layer(1), f.z)
}

pub fn fbm(mut p: Vec3, seed: u32, octaves: u32) -> f32 {
    let (mut sum, mut size, mut total) = (0.0, 0.5, 0.0);
    for i in 0..octaves {
        sum += noise(p, seed + i) * size;
        total += size;
        size *= 0.5;
        p = p * 2.03 + 7.1;
    }
    sum / total
}

fn step(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn stars(d: Vec3, density: f32) -> Vec3 {
    let mut out = Vec3::ZERO;
    for (scale, bright) in [(70.0, 1.0), (130.0, 0.45)] {
        let p = d * scale;
        let cell = p.floor().as_ivec3();
        let h = hash(cell, 5);
        if h > 1.0 - density {
            let centre = cell.as_vec3() + 0.5 + (Vec3::new(hash(cell, 6), hash(cell, 7), hash(cell, 8)) - 0.5) * 0.5;
            let k = 1.0 - (p - centre).length() * 2.6;
            if k > 0.0 {
                let tint = Vec3::new(0.8, 0.9, 1.0).lerp(Vec3::new(1.0, 0.85, 0.7), hash(cell, 9));
                out += tint * k * k * bright * (0.4 + 3.0 * hash(cell, 10).powi(3));
            }
        }
    }
    out
}

/// The sky in a direction, linear light; the sun is far brighter than 1.
pub fn sky(world: u8, d: Vec3) -> Vec3 {
    let l = look(world);
    let sun_dir = l.sun_dir.normalize();
    let up = d.y;
    let mut c = if up >= 0.0 { l.horizon.lerp(l.zenith, up.powf(0.5)) } else { l.horizon.lerp(l.deep, step(0.0, 0.25, -up)) };
    let toward = d.dot(sun_dir).max(0.0);
    match world {
        0 => {
            if up > 0.0 {
                // High cloud, thin and combed.
                let p = Vec3::new(d.x, 0.0, d.z) / (up + 0.12);
                let k = step(0.48, 0.78, fbm(p * Vec3::new(1.1, 1.0, 2.6) + 3.0, 21, 5)) * step(0.02, 0.2, up);
                c = c.lerp(Vec3::new(1.0, 0.98, 0.95), k * 0.8);
            } else {
                // The sea of clouds below.
                let p = Vec3::new(d.x, 0.0, d.z) / (-up + 0.10);
                let k = fbm(p * 1.8, 31, 5);
                c = Vec3::new(0.10, 0.30, 0.62).lerp(Vec3::new(0.86, 0.90, 0.96), step(0.40, 0.72, k)).lerp(l.horizon, step(0.22, 0.0, -up));
            }
            c += l.sun * (toward.powi(8) * 0.10 + toward.powi(90) * 0.5);
        }
        1 => {
            c += stars(d, 0.012) * step(0.05, 0.5, up);
            // City glow from below, patchy.
            c += Vec3::new(0.42, 0.10, 0.42) * step(0.35, -0.05, up.abs()) * (0.35 + 0.9 * fbm(d * 3.0, 41, 4)) * 0.6;
            c += Vec3::new(0.0, 0.18, 0.28) * step(0.25, 0.0, up.abs()) * fbm(d * 4.0 + 9.0, 42, 3);
            // A big low moon.
            let edge = (toward - 0.9965) / 0.0012;
            if edge > 0.0 {
                c = c.lerp(Vec3::new(1.2, 1.25, 1.5) * (0.7 + 0.5 * fbm(d * 60.0, 43, 4)), edge.min(1.0));
            }
            c += Vec3::new(0.25, 0.30, 0.60) * toward.powi(60) * 0.4;
        }
        2 => {
            if up > 0.02 {
                // Aurora: curtains, bright at the hem.
                let bend = fbm(Vec3::new(d.x, 0.0, d.z) * 2.2, 51, 4) * 2.4;
                let wave = ((d.x * 1.4 + d.z * 2.6 + bend) * 3.1).sin().abs();
                let curtain = (1.0 - wave).powi(4) * step(0.10, 0.35, up) * step(0.95, 0.45, up);
                let ray = 0.6 + 0.4 * noise(Vec3::new(d.x * 60.0, up * 4.0, d.z * 60.0), 52);
                c += Vec3::new(0.10, 0.95, 0.55).lerp(Vec3::new(0.55, 0.25, 0.95), step(0.25, 0.7, up)) * curtain * ray * 0.75;
                c += stars(d, 0.006) * step(0.3, 0.8, up) * 0.6;
            } else {
                let p = Vec3::new(d.x, 0.0, d.z) / (-up + 0.10);
                c = c.lerp(Vec3::new(0.78, 0.88, 0.97), step(0.45, 0.75, fbm(p * 1.4, 53, 5)) * 0.7);
            }
            c += l.sun * (toward.powi(6) * 0.25 + toward.powi(120) * 0.8);
        }
        3 => {
            let p = d / (up.abs() + 0.25);
            let smoke = fbm(p * Vec3::new(1.6, 2.5, 1.6) + 2.0, 61, 5);
            if up > 0.0 {
                c = c * (0.45 + smoke) + Vec3::new(0.55, 0.15, 0.03) * step(0.55, 0.85, smoke) * step(0.6, 0.0, up);
            } else {
                // The fire sea: dark crust, bright cracks.
                let p = Vec3::new(d.x, 0.0, d.z) / (-up + 0.08);
                let crack = 1.0 - (fbm(p * 1.7, 62, 5) - 0.5).abs() * 9.0;
                c = Vec3::new(0.16, 0.035, 0.012) + Vec3::new(2.6, 0.62, 0.07) * crack.max(0.0).powi(2) * step(0.0, 0.12, -up) + Vec3::new(0.55, 0.14, 0.02) * step(0.12, 0.0, -up);
            }
            c += l.sun * (toward.powi(10) * 0.25 + toward.powi(200) * 1.2);
        }
        _ => {
            c += stars(d, 0.02);
            let n = fbm(d * 2.2 + 5.0, 71, 6);
            let band = (1.0 - (d.dot(Vec3::new(0.35, 0.80, -0.48))).abs() * 1.7).max(0.0);
            c += Vec3::new(0.40, 0.10, 0.60).lerp(Vec3::new(0.05, 0.35, 0.65), fbm(d * 3.1, 72, 4)) * step(0.42, 0.85, n) * band * 1.3;
            c += Vec3::new(0.9, 0.55, 0.35) * step(0.62, 0.9, n) * band * 0.6;
            // A ringed world, low in the sky.
            let centre = Vec3::new(-0.62, 0.10, -0.78).normalize();
            let (right, high) = (centre.cross(Vec3::Y).normalize(), Vec3::new(0.18, 1.0, 0.0).normalize());
            if d.dot(centre) > 0.5 {
                let q = Vec2::new(d.dot(right), (d - centre * d.dot(centre)).dot(high)) / 0.21;
                let r = q.length();
                let ring = Vec2::new(q.x + q.y * 0.25, (q.y - q.x * 0.25) * 4.6);
                let rr = ring.length();
                let ring_at = |c: &mut Vec3| {
                    if (1.35..2.25).contains(&rr) {
                        let k = 0.35 + 0.65 * noise(Vec3::new(rr * 22.0, 0.0, 0.0), 74);
                        *c = c.lerp(Vec3::new(0.80, 0.66, 0.52), k * 0.8 * step(1.35, 1.42, rr) * step(2.25, 2.1, rr));
                    }
                };
                if r < 1.0 {
                    let n = Vec3::new(q.x, q.y, (1.0 - r * r).sqrt());
                    let light = n.dot(Vec3::new(0.72, 0.45, 0.35).normalize()).max(0.0);
                    let bands = fbm(Vec3::new(0.0, q.y * 7.0 + q.x * 1.6 + fbm(n * 3.0, 75, 3) * 1.3, 0.0), 76, 4);
                    let body = Vec3::new(0.86, 0.50, 0.28).lerp(Vec3::new(0.40, 0.22, 0.46), bands) * (0.015 + light * 1.1) + Vec3::new(0.3, 0.4, 0.9) * (1.0 - n.z).powi(4) * light;
                    c = c.lerp(body, step(1.0, 0.985, r));
                    if (q.y - q.x * 0.25) < 0.0 {
                        ring_at(&mut c);
                    }
                } else {
                    ring_at(&mut c);
                }
            }
            c += l.sun * toward.powi(300) * 0.8;
        }
    }
    // The sun itself.
    let size = [0.9994, 2.0, 0.9993, 0.9990, 0.99975][world.min(4) as usize];
    if toward > size {
        c += l.sun * 24.0 * step(size, size + (1.0 - size) * 0.4, toward);
    }
    c.max(Vec3::ZERO)
}

// ---- Cubemaps -----------------------------------------------------------------------------

fn face_dir(face: usize, u: f32, v: f32) -> Vec3 {
    match face {
        0 => Vec3::new(1.0, -v, -u),
        1 => Vec3::new(-1.0, -v, u),
        2 => Vec3::new(u, 1.0, v),
        3 => Vec3::new(u, -1.0, -v),
        4 => Vec3::new(u, -v, 1.0),
        _ => Vec3::new(-u, -v, -1.0),
    }
    .normalize()
}

fn half_float(f: f32) -> u16 {
    let bits = f.clamp(0.0, 60_000.0).to_bits();
    let exp = (bits >> 23) as i32 - 112;
    if exp <= 0 { 0 } else { ((exp as u32) << 10 | (bits >> 13 & 0x3ff)) as u16 }
}

fn cube_face(size: usize, face: usize, at: &(dyn Fn(Vec3) -> Vec3 + Sync)) -> Vec<Vec3> {
    let mut out = Vec::with_capacity(size * size);
    for y in 0..size {
        for x in 0..size {
            let f = |n: usize| 2.0 * (n as f32 + 0.5) / size as f32 - 1.0;
            out.push(at(face_dir(face, f(x), f(y))));
        }
    }
    out
}

/// All six faces, worked out side by side.
fn cube(size: usize, at: &(dyn Fn(Vec3) -> Vec3 + Sync)) -> Vec<Vec<Vec3>> {
    std::thread::scope(|scope| {
        let faces: Vec<_> = (0..6).map(|face| scope.spawn(move || cube_face(size, face, at))).collect();
        faces.into_iter().map(|f| f.join().unwrap_or_default()).collect()
    })
}

fn look_up(cube: &[Vec<Vec3>], size: usize, d: Vec3) -> Vec3 {
    let a = d.abs();
    let (face, u, v) = if a.x >= a.y && a.x >= a.z {
        if d.x > 0.0 { (0, -d.z / a.x, -d.y / a.x) } else { (1, d.z / a.x, -d.y / a.x) }
    } else if a.y >= a.z {
        if d.y > 0.0 { (2, d.x / a.y, d.z / a.y) } else { (3, d.x / a.y, -d.z / a.y) }
    } else if d.z > 0.0 {
        (4, d.x / a.z, -d.y / a.z)
    } else {
        (5, -d.x / a.z, -d.y / a.z)
    };
    let n = |t: f32| (((t + 1.0) * 0.5 * size as f32) as usize).min(size - 1);
    cube[face][n(v) * size + n(u)]
}

/// `levels[mip][face]`.
fn cube_image(size: usize, levels: &[Vec<Vec<Vec3>>]) -> Image {
    let mut data = Vec::new();
    for face in 0..6 {
        for level in levels {
            for c in &level[face] {
                for n in [c.x, c.y, c.z, 1.0] {
                    data.extend(half_float(n).to_le_bytes());
                }
            }
        }
    }
    let mut image = Image::new_uninit(Extent3d { width: size as u32, height: size as u32, depth_or_array_layers: 6 }, TextureDimension::D2, TextureFormat::Rgba16Float, RenderAssetUsages::RENDER_WORLD);
    image.data = Some(data);
    image.texture_descriptor.mip_level_count = levels.len() as u32;
    image.texture_view_descriptor = Some(TextureViewDescriptor { dimension: Some(TextureViewDimension::Cube), ..default() });
    image.sampler = ImageSampler::linear();
    image
}

/// The blurred light arriving around `d` within a lobe of this roughness.
fn blurred(source: &[Vec<Vec3>], size: usize, d: Vec3, rough: f32, samples: u32) -> Vec3 {
    let (side, up) = d.any_orthonormal_pair();
    let mut sum = Vec3::ZERO;
    let a = (rough * rough).max(1e-3);
    for i in 0..samples {
        let u = (i as f32 + 0.5) / samples as f32;
        let phi = i as f32 * 2.399_963;
        // GGX, mirrored about d: close enough to what the lookup expects.
        let cos = ((1.0 - u) / (1.0 + (a * a - 1.0) * u)).sqrt();
        let angle = (2.0 * cos.acos()).min(PI * 0.5);
        let dir = d * angle.cos() + (side * phi.cos() + up * phi.sin()) * angle.sin();
        // (Capped: a sun-sized speck would sparkle.)
        sum += look_up(source, size, dir).min(Vec3::splat(6.0));
    }
    sum / samples as f32
}

pub struct SkyMaps {
    pub sky: Image,
    pub specular: Image,
    pub diffuse: Image,
}

/// The sky to look at, and the light it casts, sharp to blurred.
pub fn sky_maps(world: u8, size: usize) -> SkyMaps {
    let shown = cube(size, &|d| sky(world, d));
    const BASE: usize = 128;
    let base = cube(BASE, &|d| sky(world, d));
    let small = cube(32, &|d| blurred(&base, BASE, d, 0.2, 24));
    let mips = 8;
    let mut levels = vec![base];
    for mip in 1..mips {
        let rough = mip as f32 / (mips - 1) as f32;
        let from = if rough < 0.5 { &levels[0] } else { &small };
        let from_size = if rough < 0.5 { BASE } else { 32 };
        let level = cube(BASE >> mip, &|d| blurred(from, from_size, d, rough, 96));
        levels.push(level);
    }
    let diffuse = cube(8, &|d| {
        let (side, up) = d.any_orthonormal_pair();
        (0..256)
            .map(|i| {
                let (u, phi) = ((i as f32 + 0.5) / 256.0, i as f32 * 2.399_963);
                let r = u.sqrt();
                look_up(&small, 32, d * (1.0 - u).sqrt() + (side * phi.cos() + up * phi.sin()) * r).min(Vec3::splat(4.0))
            })
            .sum::<Vec3>()
            / 256.0
    });
    SkyMaps { sky: cube_image(size, &[shown]), specular: cube_image(BASE, &levels), diffuse: cube_image(8, &[diffuse]) }
}

// ---- Surfaces -----------------------------------------------------------------------------

/// Makes smaller and smaller copies, so far-off tiles do not shimmer.
pub fn with_mips(mut pixels: Vec<u8>, size: usize, format: TextureFormat) -> Image {
    let mut data = pixels.clone();
    let (mut s, mut mips) = (size, 1);
    while s > 1 {
        let half = s / 2;
        let mut next = Vec::with_capacity(half * half * 4);
        for y in 0..half {
            for x in 0..half {
                for c in 0..4 {
                    let at = |dx: usize, dy: usize| pixels[((y * 2 + dy) * s + x * 2 + dx) * 4 + c] as u32;
                    next.push(((at(0, 0) + at(1, 0) + at(0, 1) + at(1, 1) + 2) / 4) as u8);
                }
            }
        }
        data.extend(&next);
        pixels = next;
        s = half;
        mips += 1;
    }
    let mut image = Image::new_uninit(Extent3d { width: size as u32, height: size as u32, depth_or_array_layers: 1 }, TextureDimension::D2, format, RenderAssetUsages::RENDER_WORLD);
    image.data = Some(data);
    image.texture_descriptor.mip_level_count = mips;
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::Repeat,
        mag_filter: ImageFilterMode::Linear,
        min_filter: ImageFilterMode::Linear,
        mipmap_filter: ImageFilterMode::Linear,
        anisotropy_clamp: 8,
        ..default()
    });
    image
}

/// One texel of a surface: height, shade, roughness factor.
fn surface(skin: Skin, u: f32, v: f32) -> (f32, f32, f32) {
    let grain = |scale: f32, seed: u32| {
        // Wraps round, so tiles join.
        let (a, b) = (u * TAU, v * TAU);
        fbm(Vec3::new(a.cos(), a.sin(), b.cos()) * scale + Vec3::Y * b.sin() * scale * 1.3, seed, 4)
    };
    // Distance to the nearest line of an n-by-n grid, in tiles.
    let grid = |n: f32| {
        let f = |t: f32| (0.5 - ((t * n).fract() - 0.5).abs()) / n;
        f(u).min(f(v))
    };
    match skin {
        Skin::Track => {
            let checker = ((u * 2.0).floor() + (v * 2.0).floor()) as i32 % 2 == 0;
            let line = grid(1.0).min(1.0);
            let groove = step(0.010, 0.022, line);
            let g = grain(2.5, 3);
            (groove * 0.9 + g * 0.05, (if checker { 1.0 } else { 0.80 }) * (0.94 + 0.12 * g) * (0.55 + 0.45 * groove), 0.85 + 0.3 * g)
        }
        Skin::Accent => {
            // Chevrons, pressed in.
            let t = (v * 2.0 + (u * 2.0 - 1.0).abs()).rem_euclid(1.0);
            let k = step(0.0, 0.05, t) * step(0.5, 0.45, t);
            let g = grain(2.0, 4);
            (0.5 + 0.35 * k + g * 0.05, 0.78 + 0.28 * k + g * 0.06, 0.9 + 0.2 * g)
        }
        Skin::Ice => {
            let g = grain(1.6, 5);
            let crack = (1.0 - (grain(1.1, 8) - 0.5).abs() * 26.0).max(0.0);
            (g * 0.35 + 0.4 * crack, 0.82 + 0.22 * g + crack * 0.35, 0.22 + 0.4 * crack + 0.15 * g)
        }
        Skin::Grip => {
            // Tread plate.
            let (a, b) = ((u * 8.0).fract() - 0.5, (v * 8.0).fract() - 0.5);
            let lean = if ((u * 8.0).floor() + (v * 8.0).floor()) as i32 % 2 == 0 { 1.0 } else { -1.0 };
            let (p, q) = (a + b * lean, a - b * lean);
            let k = step(1.0, 0.8, ((p / 0.62).powi(2) + (q / 0.20).powi(2)).sqrt());
            (k, 0.72 + 0.3 * k, 1.35 - 0.3 * k)
        }
        Skin::Wall => {
            let groove = step(0.006, 0.020, grid(2.0));
            let g = grain(3.0, 6);
            let bolt = {
                let f = |t: f32| (t * 2.0).fract() - 0.5;
                let (x, y) = (f(u).abs() - 0.40, f(v).abs() - 0.40);
                step(0.045, 0.03, (x * x + y * y).sqrt())
            };
            (groove * 0.7 + bolt * 0.3 + g * 0.08, (0.5 + 0.45 * groove) * (0.9 + 0.2 * g) + bolt * 0.1, 0.9 + 0.3 * g)
        }
        Skin::Bouncy => {
            let (a, b) = ((u * 4.0).fract() - 0.5, (v * 4.0).fract() - 0.5);
            let k = (1.0 - (a * a + b * b) * 4.4).max(0.0).sqrt();
            (k, 0.66 + 0.40 * k, 0.6)
        }
        Skin::Wood => {
            // Four planks, joints staggered, grain along them.
            let plank = (u * 4.0).floor();
            let along = (v + plank * 0.37).fract();
            let gap = step(0.008, 0.022, (0.5 - ((u * 4.0).fract() - 0.5).abs()) / 4.0) * step(0.004, 0.012, (0.5 - (along - 0.5).abs()).min(1.0));
            let g = grain(1.4, 11 + plank as u32);
            let rings = ((u * 42.0 + g * 7.0 + (v * TAU).sin() * 0.6).sin() * 0.5 + 0.5).powf(1.6);
            let tone = 0.80 + 0.2 * ((plank * 2.4).sin() * 0.5 + 0.5);
            (gap * 0.8 + rings * 0.07, tone * (0.72 + 0.28 * rings) * (0.45 + 0.55 * gap), 0.95 - 0.15 * rings)
        }
        Skin::Stone => {
            // Bricks, every other row shifted.
            let row = (v * 4.0).floor();
            let x = (u * 2.0 + (row as i32 % 2) as f32 * 0.5).rem_euclid(2.0);
            let edge = (0.5 - (x.fract() - 0.5).abs()) * 0.5;
            let rise = (0.5 - ((v * 4.0).fract() - 0.5).abs()) * 0.25;
            let k = step(0.006, 0.030, edge.min(rise));
            let g = grain(3.6, 21);
            let tone = 0.78 + 0.26 * (((x.floor() * 3.7 + row * 5.3).sin() * 91.7).fract().abs());
            (k * 0.9 + g * 0.22, tone * (0.42 + 0.58 * k) * (0.8 + 0.35 * g), 1.25)
        }
        Skin::Grass => {
            let (g, fine) = (grain(2.2, 31), grain(9.0, 32));
            let blades = ((u * TAU * 40.0 + fine * 9.0).sin() * (v * TAU * 28.0 + g * 8.0).sin()).abs();
            let mown = if ((u * 2.0).floor() as i32) % 2 == 0 { 1.0 } else { 0.86 };
            (blades * 0.6 + fine * 0.4, mown * (0.62 + 0.30 * blades + 0.22 * g), 1.4)
        }
        Skin::Sand => {
            let g = grain(1.6, 41);
            let ripple = ((v * 9.0 + g * 1.5 + (u * TAU).sin() * 0.22) * TAU).sin() * 0.5 + 0.5;
            (ripple * 0.55 + grain(11.0, 42) * 0.2, 0.82 + 0.16 * ripple + 0.08 * g, 1.4)
        }
        Skin::Metal => {
            // Brushed plates with a rivet in each corner.
            let edge = grid(1.0);
            let groove = step(0.006, 0.014, edge);
            let brushed = (v * TAU * 90.0 + grain(1.0, 51) * 30.0).sin() * 0.5 + 0.5;
            let f = |t: f32| 0.5 - (t.fract() - 0.5).abs() - 0.07;
            let rivet = step(0.026, 0.016, f(u).hypot(f(v)));
            (groove * 0.7 + rivet * 0.35 + brushed * 0.03, (0.45 + 0.55 * groove) * (0.86 + 0.1 * brushed) + rivet * 0.12, 0.42 + 0.22 * brushed)
        }
        Skin::Glass => {
            let line = step(0.012, 0.020, grid(1.0));
            (line * 0.5, if line > 0.5 { 0.86 } else { 1.0 }, if line > 0.5 { 0.12 } else { 0.7 })
        }
        Skin::Candy => {
            let t = (u + v).rem_euclid(0.5) * 2.0;
            let k = step(0.48, 0.52, t) * step(1.0, 0.96, t) + step(0.02, 0.0, t);
            (0.5, 0.30 + 0.70 * k.min(1.0), 0.30)
        }
        Skin::Neon => {
            let line = step(0.020, 0.010, grid(2.0));
            (0.5 - 0.3 * line, 0.06 + 0.94 * line, 0.55)
        }
        Skin::Honey => {
            // Comb.
            let (x, y) = (u * 4.0, v * 4.0);
            let hex = |x: f32, y: f32| {
                let (px, py) = (x.rem_euclid(1.0) - 0.5, y.rem_euclid(2.0) - 1.0);
                (px.abs()).max(px.abs() * 0.5 + py.abs() * 0.75)
            };
            let k = step(0.50, 0.42, hex(x, y).min(hex(x + 0.5, y + 1.0)));
            let g = grain(2.0, 61);
            (1.0 - k * 0.6 + g * 0.1, 1.0 - 0.38 * k + 0.1 * g, 0.18 + 0.2 * (1.0 - k))
        }
        Skin::Trim => (0.5, 1.0, 1.0),
    }
}

pub struct SurfaceMaps {
    pub color: Image,
    pub normal: Image,
    pub rough: Image,
}

pub fn surface_maps(skin: Skin) -> SurfaceMaps {
    const N: usize = 256;
    let at = |x: usize, y: usize| surface(skin, (x % N) as f32 / N as f32, (y % N) as f32 / N as f32);
    let texels: Vec<_> = (0..N * N).map(|i| at(i % N, i / N)).collect();
    let depth = match skin {
        Skin::Track | Skin::Accent => 2.2,
        Skin::Ice => 1.0,
        Skin::Bouncy => 6.0,
        Skin::Wood => 2.0,
        Skin::Metal | Skin::Glass | Skin::Candy | Skin::Neon => 1.4,
        _ => 3.0,
    };
    let (mut color, mut normal, mut rough) = (Vec::new(), Vec::new(), Vec::new());
    let byte = |f: f32| (f.clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
    for y in 0..N {
        for x in 0..N {
            let (_, shade, r) = texels[y * N + x];
            let h = |x: usize, y: usize| texels[(y % N) * N + x % N].0;
            let slope = Vec2::new(h(x + 1, y) - h(x + N - 1, y), h(x, y + 1) - h(x, y + N - 1)) * depth;
            let n = Vec3::new(-slope.x, -slope.y, 1.0).normalize() * 0.5 + 0.5;
            let s = byte(shade.powf(1.0 / 2.2) * 0.98);
            color.extend([s, s, s, 255]);
            normal.extend([byte(n.x), byte(n.y), byte(n.z), 255]);
            // (Roughness in green, metal in blue.)
            rough.extend([255, byte(r * 0.7), 255, 255]);
        }
    }
    SurfaceMaps { color: with_mips(color, N, TextureFormat::Rgba8UnormSrgb), normal: with_mips(normal, N, TextureFormat::Rgba8Unorm), rough: with_mips(rough, N, TextureFormat::Rgba8Unorm) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn skies_are_finite_and_cubemaps_look_the_right_way() {
        for world in 0..5 {
            for i in 0..500 {
                let d = Vec3::new((i as f32 * 1.7).sin(), (i as f32 * 0.31).sin(), (i as f32 * 0.77).cos()).normalize();
                assert!(sky(world, d).is_finite());
            }
        }
        let c = cube(16, &|d| d);
        for d in [Vec3::X, Vec3::NEG_X, Vec3::Y, Vec3::NEG_Y, Vec3::Z, Vec3::NEG_Z, Vec3::new(0.3, -0.5, 0.8).normalize()] {
            assert!(look_up(&c, 16, d).dot(d) > 0.97, "{d}");
        }
        assert_eq!(half_float(1.0), 0x3c00);
        assert_eq!(half_float(0.0), 0);
    }
}
