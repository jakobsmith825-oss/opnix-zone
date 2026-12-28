//! Chance that is the same every time: for scattering what is only looked at.

use bevy::math::Vec3;

pub fn hash(x: i32, y: i32, z: i32) -> f32 {
    let mut h = (x as u32).wrapping_mul(0x9E37_79B1) ^ (y as u32).wrapping_mul(0x85EB_CA77) ^ (z as u32).wrapping_mul(0xC2B2_AE3D);
    h = (h ^ (h >> 15)).wrapping_mul(0x2C1B_3C6D);
    h = (h ^ (h >> 12)).wrapping_mul(0x297A_2D39);
    ((h ^ (h >> 15)) >> 8) as f32 / 16_777_216.0
}

/// Smooth, -1..1, about one bump to a metre.
pub fn noise(p: Vec3) -> f32 {
    let base = p.floor();
    let f = p - base;
    let f = f * f * (Vec3::splat(3.0) - 2.0 * f);
    let (x, y, z) = (base.x as i32, base.y as i32, base.z as i32);
    let at = |i: i32, j: i32, k: i32| hash(x + i, y + j, z + k);
    let lerp = |a: f32, b: f32, t: f32| a + (b - a) * t;
    let face = |k: i32| lerp(lerp(at(0, 0, k), at(1, 0, k), f.x), lerp(at(0, 1, k), at(1, 1, k), f.x), f.y);
    lerp(face(0), face(1), f.z) * 2.0 - 1.0
}
