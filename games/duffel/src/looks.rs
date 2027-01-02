//! What people are made of: clothes that are one skin over bones and bend with them, heads, hair, hats and hands.
//!
//! All stand as if somebody held their arms half out, feet together, facing +Z: that is how they are at rest.
//! Where the joints are then is in the constants here; [`crate::people`] moves them. What is worn is white
//! and dyed where it is put.

use oz_arcade::{
    easel::{Easel, Holders, Sculpt, Surface},
    prelude::*,
};
use std::{
    f32::consts::{FRAC_1_SQRT_2, TAU},
    sync::Arc,
};

/// Where the joints are at rest, in metres. Of pairs the one at -X comes first: that is the right one.
pub const PELVIS: Vec3 = Vec3::new(0.0, 0.93, 0.0);
pub const BELLY: Vec3 = Vec3::new(0.0, 1.05, 0.0);
pub const CHEST: Vec3 = Vec3::new(0.0, 1.18, 0.0);
pub const NECK: Vec3 = Vec3::new(0.0, 1.47, -0.005);
pub const SHOULDER: Vec3 = Vec3::new(0.170, 1.385, -0.005);
pub const HIP: Vec3 = Vec3::new(0.092, 0.93, 0.0);
/// From the hip to the knee, and on to the ankle; from the shoulder to the elbow, and on to the wrist.
pub const THIGH: f32 = 0.43;
pub const SHIN: f32 = 0.415;
pub const UPPER_ARM: f32 = 0.29;
pub const FOREARM: f32 = 0.265;
/// How high the ankle is over the ground.
pub const ANKLE: f32 = 0.085;
/// Where what a hand holds goes through it, from the wrist.
pub const GRASP: Vec3 = Vec3::new(0.0, -0.026, 0.078);

const WHITE: Vec3 = Vec3::ONE;
const DARK: Vec3 = Vec3::new(0.05, 0.052, 0.06);
/// Old blood on cloth of any color.
const STAIN: Vec3 = Vec3::new(0.60, 0.035, 0.028);

/// Which way the arms point at rest; `side` is -1 for the right one.
pub fn arm_way(side: f32) -> Vec3 {
    v(side * FRAC_1_SQRT_2, -FRAC_1_SQRT_2, 0.0)
}

fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}
/// From 0 at `a` to 1 at `b`, softly.
fn soft(a: f32, b: f32, x: f32) -> f32 {
    let k = ((x - a) / (b - a)).clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}
/// A bump of height 1 around nought, so wide.
fn bump(x: f32, wide: f32) -> f32 {
    (-(x / wide) * (x / wide)).exp()
}
/// Something uneven without a pattern to it, -1..1.
fn rough(p: Vec3) -> f32 {
    ((p.x * 31.0 + p.y * 17.0).sin() + (p.y * 43.0 - p.z * 29.0).sin() + (p.z * 37.0 + p.x * 11.0 + p.y * 7.0).sin()) / 3.0
}

/// A row of cuts read at any place between them, without a corner at each.
fn read<const N: usize>(cuts: &[[f32; N]], t: f32) -> [f32; N] {
    let i = cuts.partition_point(|c| c[0] <= t).clamp(1, cuts.len() - 1) - 1;
    let (a, b) = (cuts[i], cuts[i + 1]);
    let (before, after) = (cuts[i.saturating_sub(1)], cuts[(i + 2).min(cuts.len() - 1)]);
    let k = ((t - a[0]) / (b[0] - a[0])).clamp(0.0, 1.0);
    std::array::from_fn(|n| {
        let slope = |p: [f32; N], q: [f32; N]| if q[0] > p[0] { (q[n] - p[n]) / (q[0] - p[0]) * (b[0] - a[0]) } else { 0.0 };
        let (m0, m1) = (slope(before, b), slope(a, after));
        let (k2, k3) = (k * k, k * k * k);
        (2.0 * k3 - 3.0 * k2 + 1.0) * a[n] + (k3 - 2.0 * k2 + k) * m0 + (3.0 * k2 - 2.0 * k3) * b[n] + (k3 - k2) * m1
    })
}
/// So many places from the first cut to the last.
fn rows<const N: usize>(cuts: &[[f32; N]], many: usize) -> impl Iterator<Item = f32> {
    let (from, to) = (cuts[0][0], cuts[cuts.len() - 1][0]);
    (0..=many).map(move |i| from + (to - from) * i as f32 / many as f32)
}

/// Around the trunk: how high, half as wide, half as deep, and how far forward each cut is.
type Cut = [f32; 4];

/// A ring around the trunk, a little square. `off` moves each place out by so many metres.
fn ring([y, wide, deep, ahead]: Cut, off: impl Fn(Vec3) -> f32) -> Vec<Vec3> {
    const AROUND: usize = 28;
    (0..AROUND).map(|i| {
        let d = crate::cars::rounded(i as f32 / AROUND as f32 * TAU, 2.5);
        let p = v(d.y * wide, y, d.x * deep + ahead);
        let way = v(d.y, 0.0, d.x).normalize_or(Vec3::Z);
        p + way * off(p)
    }).collect()
}

/// A tube through these places, so thick at each.
fn tube(s: &mut Sculpt, path: &[(Vec3, f32)], around: usize, tint: impl Fn(Vec3) -> Vec3) {
    let whole = (path[path.len() - 1].0 - path[0].0).normalize_or(Vec3::Y);
    let side = if whole.x.abs() < 0.8 { Vec3::X } else { Vec3::Z };
    let rings: Vec<Vec<Vec3>> = (0..path.len()).map(|i| {
        let way = (path[(i + 1).min(path.len() - 1)].0 - path[i.saturating_sub(1)].0).normalize_or(whole);
        let a = side.reject_from(way).normalize_or(Vec3::Z);
        let b = way.cross(a);
        (0..around).map(|k| (k as f32 / around as f32 * TAU).sin_cos()).map(|(sin, cos)| path[i].0 + (a * cos + b * sin) * path[i].1).collect()
    }).collect();
    s.loft(&rings, tint);
}

/// A limb straight along `way`: how far along, half as thick one way and the other, and how far that second way it is off.
fn limb(s: &mut Sculpt, from: Vec3, way: Vec3, side: Vec3, cuts: &[Cut], many: usize, off: impl Fn(Vec3, f32) -> f32, tint: impl Fn(Vec3) -> Vec3) {
    const AROUND: usize = 18;
    let other = way.cross(side);
    let rings: Vec<Vec<Vec3>> = rows(cuts, many).map(|t| {
        let [_, a, b, ahead] = read(cuts, t);
        (0..AROUND).map(|i| {
            let (sin, cos) = (i as f32 / AROUND as f32 * TAU).sin_cos();
            let out = side * cos + other * sin;
            let p = from + way * t + side * cos * a + other * (sin * b + ahead);
            p + out * off(p, t)
        }).collect()
    }).collect();
    s.loft(&rings, tint);
}

/// What holds a coat: hips, belly and chest by height, and what hangs down goes some way with each thigh.
fn trunk_bones() -> Holders {
    Arc::new(|p| {
        let (belly, chest) = (soft(0.97, 1.08, p.y), soft(1.08, 1.24, p.y));
        let hang = (1.0 - soft(0.60, 0.96, p.y)) * 0.9;
        let left = soft(-0.06, 0.06, p.x);
        // (Above the hips there is no thigh, below them no chest: four are enough.)
        if p.y > 0.97 { [(0, 1.0 - belly), (1, belly * (1.0 - chest)), (2, chest), (0, 0.0)] } else { [(0, 1.0 - hang), (3, hang * (1.0 - left)), (4, hang * left), (0, 0.0)] }
    })
}
fn arm_bones() -> Holders {
    Arc::new(|p| {
        let side = p.x.signum();
        let t = (p - v(SHOULDER.x * side, SHOULDER.y, SHOULDER.z)).dot(arm_way(side));
        let (upper, fore) = (soft(-0.06, 0.06, t), soft(UPPER_ARM - 0.055, UPPER_ARM + 0.055, t));
        let first = if side < 0.0 { 1 } else { 3 };
        [(0, 1.0 - upper), (first, upper * (1.0 - fore)), (first + 1, upper * fore), (0, 0.0)]
    })
}
fn leg_bones() -> Holders {
    Arc::new(|p| {
        let (thigh, shin) = (1.0 - soft(0.82, 1.0, p.y), 1.0 - soft(PELVIS.y - THIGH - 0.065, PELVIS.y - THIGH + 0.065, p.y));
        let left = soft(-0.03, 0.03, p.x);
        if p.y > 0.62 { [(0, 1.0 - thigh), (1, thigh * (1.0 - left)), (3, thigh * left), (0, 0.0)] } else { let first = if p.x < 0.0 { 1 } else { 3 }; [(first, 1.0 - shin), (first + 1, shin), (0, 0.0), (0, 0.0)] }
    })
}

/// What is worn over the chest.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Top {
    /// A zip, a collar, pockets.
    Jacket,
    /// A hood on the back, a pouch in front.
    Hoodie,
    /// Down to the knees, open at the bottom.
    Coat,
    /// Short sleeves.
    Shirt,
    /// What is left of it.
    Rags,
}

impl Top {
    pub const ALL: [Top; 5] = [Top::Jacket, Top::Hoodie, Top::Coat, Top::Shirt, Top::Rags];
    pub fn trunk(self) -> &'static str {
        ["jacket", "hoodie", "coat", "shirt", "rags"][self as usize]
    }
    pub fn sleeves(self) -> &'static str {
        match self {
            Top::Jacket | Top::Hoodie | Top::Coat => "sleeves",
            Top::Shirt => "short sleeves",
            Top::Rags => "torn sleeves",
        }
    }
    /// Whether one sees bare arms.
    pub fn is_bare(self) -> bool {
        matches!(self, Top::Shirt | Top::Rags)
    }
}

const TRUNK: [Cut; 11] = [[0.930, 0.174, 0.122, 0.0], [1.02, 0.164, 0.114, 0.004], [1.12, 0.165, 0.115, 0.008], [1.22, 0.180, 0.122, 0.010], [1.31, 0.190, 0.122, 0.006], [1.37, 0.186, 0.112, 0.0], [1.41, 0.162, 0.098, -0.006], [1.44, 0.118, 0.082, -0.010], [1.465, 0.082, 0.070, -0.010], [1.485, 0.068, 0.064, -0.006], [1.492, 0.060, 0.058, -0.005]];

fn trunk(s: &mut Sculpt, top: Top) {
    let hem: &[Cut] = match top {
        Top::Coat => &[[0.520, 0.196, 0.160, -0.004], [0.535, 0.204, 0.168, -0.004], [0.72, 0.194, 0.148, -0.002]],
        Top::Shirt | Top::Rags => &[[0.845, 0.172, 0.122, 0.0], [0.855, 0.178, 0.128, 0.0]],
        _ => &[[0.840, 0.166, 0.118, 0.0], [0.850, 0.180, 0.130, 0.0], [0.885, 0.184, 0.132, 0.0], [0.900, 0.176, 0.124, 0.0]],
    };
    let cuts: Vec<Cut> = hem.iter().chain(&TRUNK).copied().collect();
    let thick = match top { Top::Hoodie => 0.008, Top::Jacket | Top::Coat => 0.004, _ => -0.004 };
    // (It lies in folds where one bends, and is smooth over the chest.)
    let folds = move |p: Vec3| {
        let waist = bump(p.y - 1.03, 0.13) + 0.35;
        thick + 0.0045 * waist * ((p.y * 62.0 + (p.x * 24.0).sin() * 1.6 + p.z * 9.0).sin() + 0.5 * rough(p * 1.3))
    };
    let torn = top == Top::Rags;
    s.over(trunk_bones()).of(Surface::Fabric);
    let many = if top == Top::Coat { 46 } else { 34 };
    let rings: Vec<Vec<Vec3>> = rows(&cuts, many).map(|y| {
        let mut r = ring(read(&cuts, y), folds);
        if torn {
            r.iter_mut().for_each(|p| p.y += 0.055 * rough(*p * v(2.2, 0.0, 2.2)) * (1.0 - soft(0.85, 1.0, p.y)));
        }
        r
    }).collect();
    s.loft(&rings, move |p| {
        let fold = (p.y * 62.0 + (p.x * 24.0).sin() * 1.6 + p.z * 9.0).sin();
        let shade = (0.90 + 0.08 * fold) * (0.66 + 0.34 * soft(0.80, 1.28, p.y)) * (1.0 - 0.30 * bump(p.x.abs() - 0.185, 0.030) * bump(p.y - 1.25, 0.10));
        let blood = if torn { soft(-0.02, 0.22, rough(p * 1.7 + 0.6) - 0.36 + 0.35 * bump(p.y - 1.32, 0.15) * soft(0.0, 0.05, p.z)) } else { 0.0 };
        WHITE.lerp(STAIN, blood) * shade
    });
    let front = |x: f32, y: f32, out: f32| {
        let [_, wide, deep, ahead] = read(&cuts, y);
        v(x, y, ahead + deep * (1.0 - (x.abs() / wide).powf(2.5)).max(0.0).powf(0.4) + thick + 0.005 + out)
    };
    // A narrow strip that follows the front, from so high to so high.
    let strip = |s: &mut Sculpt, x: f32, low: f32, high: f32, wide: f32, out: f32, tint: Vec3| {
        let rings: Vec<Vec<Vec3>> = (0..=14).map(|i| {
            let y = low + (high - low) * i as f32 / 14.0;
            [(-wide, -0.012), (wide, -0.012), (wide, out), (-wide, out)].map(|(dx, dz)| front(x + dx, y, dz)).into_iter().rev().collect::<Vec<_>>()
        }).collect();
        s.loft(&rings, |_| tint);
    };
    let collar = |s: &mut Sculpt, high: f32, flare: f32| {
        let cuts: [Cut; 4] = [[1.440, 0.090, 0.082, -0.008], [1.470, 0.086, 0.084, -0.004], [1.470 + high * 0.7, 0.080 + flare * 0.7, 0.082 + flare * 0.5, 0.002], [1.470 + high, 0.074 + flare, 0.076 + flare, 0.002]];
        let rings: Vec<Vec<Vec3>> = rows(&cuts, 8).map(|y| ring(read(&cuts, y), |_| 0.0)).collect();
        s.loft(&rings, |p| WHITE * if p.y > 1.462 + high { 0.30 } else { 0.74 });
    };
    match top {
        Top::Jacket => {
            strip(s, 0.0, 0.86, 1.43, 0.016, 0.004, WHITE * 0.55);
            strip(s, 0.0, 0.86, 1.43, 0.005, 0.008, WHITE * 0.18);
            collar(s, 0.050, 0.012);
            for x in [-0.095, 0.095] {
                strip(s, x, 1.235, 1.315, 0.036, 0.007, WHITE * 0.80);
                strip(s, x, 1.300, 1.325, 0.039, 0.011, WHITE * 0.60);
                strip(s, x * 1.1, 0.93, 1.01, 0.006, 0.003, WHITE * 0.25);
            }
        }
        Top::Hoodie => {
            collar(s, 0.030, 0.006);
            strip(s, 0.0, 0.925, 1.060, 0.100, 0.009, WHITE * 0.82);
            // The hood lies on the back, and its two strings hang in front.
            s.ball(v(0.0, 1.435, -0.095), v(0.105, 0.070, 0.052), WHITE * 0.80).ball(v(0.0, 1.475, -0.088), v(0.078, 0.030, 0.030), WHITE * 0.34);
            for x in [-0.035, 0.035] {
                strip(s, x, 1.29, 1.43, 0.004, 0.006, WHITE * 1.3);
            }
        }
        Top::Coat => {
            strip(s, 0.012, 0.54, 1.40, 0.012, 0.005, WHITE * 0.45);
            collar(s, 0.048, 0.022);
            for x in [-0.045, 0.045] {
                strip(s, x, 1.22, 1.43, 0.024, 0.010, WHITE * 0.68);
            }
            for y in [1.00, 1.09, 1.18] {
                strip(s, 0.040, y, y + 0.016, 0.008, 0.008, WHITE * 0.15);
            }
            strip(s, 0.0, 0.985, 1.015, 0.120, 0.006, WHITE * 0.40);
        }
        Top::Shirt | Top::Rags => {
            collar(s, 0.008, 0.002);
        }
    }
}

/// From the shoulder: how far along, how thick both ways.
const SLEEVE: [Cut; 12] = [[-0.062, 0.022, 0.022, 0.0], [-0.050, 0.046, 0.044, 0.0], [-0.020, 0.064, 0.060, 0.0], [0.02, 0.069, 0.064, 0.0], [0.09, 0.064, 0.060, 0.0], [0.18, 0.056, 0.054, 0.0], [0.28, 0.050, 0.050, 0.0], [0.35, 0.050, 0.049, 0.0], [0.45, 0.043, 0.042, 0.0], [0.515, 0.039, 0.036, 0.0], [0.535, 0.041, 0.038, 0.0], [0.540, 0.034, 0.031, 0.0]];

fn sleeves(s: &mut Sculpt, ends: [f32; 2], torn: bool) {
    s.over(arm_bones()).of(Surface::Fabric);
    for (side, end) in [-1.0, 1.0].into_iter().zip(ends) {
        let from = v(SHOULDER.x * side, SHOULDER.y, SHOULDER.z);
        let mut cuts: Vec<Cut> = SLEEVE.iter().copied().filter(|c| c[0] < end - 0.02).collect();
        if end < SLEEVE[11][0] {
            let [_, a, b, _] = read(&SLEEVE, end);
            cuts.extend([[end - 0.01, a + 0.005, b + 0.005, 0.0], [end, a + 0.004, b + 0.004, 0.0]]);
        } else {
            cuts = SLEEVE.to_vec();
        }
        let fold = |t: f32, p: Vec3| (t * 78.0 + p.z * 40.0).sin() * (bump(t - UPPER_ARM, 0.09) + 0.30 + 0.5 * bump(t - 0.47, 0.05));
        limb(s, from, arm_way(side), Vec3::Z, &cuts, if end < 0.3 { 12 } else { 30 }, |p, t| 0.0036 * fold(t, p) * soft(-0.02, 0.06, t), |p| {
            let t = (p - from).dot(arm_way(side));
            let shade = 0.84 + 0.09 * fold(t, p) - if t > end - 0.028 { 0.18 } else { 0.0 };
            WHITE.lerp(STAIN, if torn { soft(0.25, 0.50, rough(p * 1.5 + side)) } else { 0.0 }) * shade
        });
    }
}

fn bare_arms(s: &mut Sculpt) {
    const ARM: [Cut; 9] = [[0.06, 0.044, 0.042, 0.0], [0.11, 0.046, 0.044, 0.004], [0.17, 0.043, 0.043, 0.006], [0.26, 0.035, 0.037, 0.0], [0.30, 0.036, 0.036, 0.0], [0.35, 0.041, 0.037, 0.0], [0.42, 0.035, 0.031, 0.0], [0.53, 0.026, 0.022, 0.0], [0.56, 0.025, 0.020, 0.0]];
    s.over(arm_bones()).plain();
    for side in [-1.0, 1.0] {
        limb(s, v(SHOULDER.x * side, SHOULDER.y, SHOULDER.z), arm_way(side), Vec3::Z, &ARM, 20, |_, _| 0.0, |p| WHITE * (0.94 + 0.06 * rough(p)));
    }
}

fn trousers(s: &mut Sculpt, torn: bool) {
    const SEAT: [Cut; 6] = [[0.795, 0.050, 0.050, 0.0], [0.825, 0.118, 0.092, 0.0], [0.88, 0.160, 0.112, -0.004], [0.95, 0.164, 0.112, -0.002], [1.01, 0.154, 0.106, 0.0], [1.02, 0.140, 0.098, 0.0]];
    // (From the hip down.)
    const LEG: [Cut; 15] = [[-0.03, 0.070, 0.084, 0.0], [0.0, 0.086, 0.100, 0.0], [0.08, 0.088, 0.102, 0.0], [0.18, 0.081, 0.092, 0.002], [0.30, 0.071, 0.079, 0.004], [0.39, 0.065, 0.071, 0.004], [0.43, 0.064, 0.070, 0.003], [0.47, 0.061, 0.065, -0.002], [0.55, 0.063, 0.067, -0.010], [0.65, 0.058, 0.061, -0.010], [0.75, 0.054, 0.058, -0.004], [0.81, 0.058, 0.065, 0.0], [0.835, 0.060, 0.070, 0.002], [0.850, 0.061, 0.072, 0.003], [0.855, 0.052, 0.062, 0.003]];
    s.over(leg_bones()).of(Surface::Fabric);
    let shade = move |p: Vec3, fold: f32| {
        let c = (0.88 + 0.09 * fold) * (1.0 - 0.3 * (1.0 - soft(0.0, 0.05, p.x.abs())) * (p.y < 0.9) as u8 as f32);
        WHITE.lerp(STAIN, if torn { soft(0.32, 0.55, rough(p * 1.4 + 2.0)) } else { 0.0 }) * c
    };
    let rings: Vec<Vec<Vec3>> = rows(&SEAT, 12).map(|y| ring(read(&SEAT, y), |_| 0.0)).collect();
    s.loft(&rings, |p| shade(p, 0.0));
    for side in [-1.0, 1.0] {
        let fold = |p: Vec3| {
            let knee = bump(p.y - 0.50, 0.07) * if p.z < 0.0 { 1.0 } else { 0.35 };
            (p.y * 74.0 + p.x * 30.0 * side + p.z * 12.0).sin() * (0.28 + knee + 1.1 * bump(p.y - 0.15, 0.06))
        };
        limb(s, v(HIP.x * side, HIP.y, HIP.z), Vec3::NEG_Y, Vec3::X, &LEG, 40, |p, t| 0.0042 * fold(p) * soft(0.0, 0.1, t), |p| shade(p, fold(p)));
        // A pocket on the thigh.
        let out = v((HIP.x + 0.070) * side, 0.69, 0.0);
        s.block(out, v(0.022, 0.13, 0.095), WHITE * 0.80).block(out + v(0.004 * side, 0.052, 0.0), v(0.024, 0.036, 0.101), WHITE * 0.66);
    }
}

/// Its ankle is in the middle.
fn boot(s: &mut Sculpt) {
    let leather = v(0.050, 0.036, 0.028);
    // How far ahead, half as wide, how high its top and its bottom are.
    const UPPER: [Cut; 9] = [[-0.080, 0.022, 0.020, -0.055], [-0.072, 0.036, 0.050, -0.068], [-0.040, 0.043, 0.075, -0.070], [0.010, 0.044, 0.068, -0.070], [0.050, 0.045, 0.018, -0.070], [0.095, 0.049, -0.012, -0.070], [0.140, 0.047, -0.024, -0.070], [0.170, 0.034, -0.036, -0.069], [0.182, 0.014, -0.050, -0.066]];
    const AROUND: usize = 16;
    let lying = |cuts: &[Cut], many: usize, square: f32| -> Vec<Vec<Vec3>> {
        rows(cuts, many).map(|z| {
            let [_, wide, high, low] = read(cuts, z);
            (0..AROUND).map(|i| {
                let d = crate::cars::rounded(i as f32 / AROUND as f32 * TAU, square);
                v(d.x * wide, (high + low) * 0.5 + d.y * (high - low) * 0.5, z)
            }).collect()
        }).collect()
    };
    s.of(Surface::Grain).loft(&lying(&UPPER, 18, 2.4), |p| leather * (0.8 + 0.5 * soft(0.06, 0.14, p.z)));
    limb(s, v(0.0, 0.105, -0.018), Vec3::NEG_Y, Vec3::X, &[[0.0, 0.046, 0.052, 0.0], [0.06, 0.044, 0.050, 0.0], [0.13, 0.042, 0.052, 0.0]], 4, |_, _| 0.0, |_| leather * 0.9);
    const SOLE: [Cut; 5] = [[-0.086, 0.030, -0.064, -0.0845], [-0.070, 0.044, -0.062, -0.0850], [0.030, 0.047, -0.062, -0.0850], [0.110, 0.054, -0.062, -0.0850], [0.190, 0.022, -0.056, -0.0800]];
    s.of(Surface::Grime).loft(&lying(&SOLE, 12, 5.0), |_| leather * 0.42);
    for i in 0..4 {
        let k = i as f32 / 3.0;
        s.block_at(Transform::from_xyz(0.0, 0.060 - 0.058 * k, 0.032 + 0.048 * k).with_rotation(Quat::from_rotation_x(0.85)), v(0.052, 0.005, 0.008), Vec3::splat(0.16));
    }
}

/// A hand from its wrist along +Z, its back up. `side` is -1 for the right one; closed around something, or open.
fn hand(s: &mut Sculpt, side: f32, closed: bool) {
    const PALM: [Cut; 6] = [[-0.022, 0.024, 0.020, 0.0], [0.000, 0.026, 0.020, 0.0], [0.030, 0.036, 0.019, 0.0], [0.065, 0.041, 0.016, 0.0], [0.088, 0.039, 0.012, 0.0], [0.096, 0.030, 0.007, 0.0]];
    s.plain();
    limb(s, Vec3::ZERO, Vec3::Z, Vec3::X, &PALM, 9, |_, _| 0.0, |_| WHITE);
    for (i, long) in [0.92_f32, 1.06, 1.0, 0.80].into_iter().enumerate() {
        // (The first finger is the one beside the thumb.)
        let x = -side * (0.0295 - 0.0195 * i as f32);
        let bend: &[(f32, f32, f32)] = if closed { &[(0.000, 0.082, 0.0105), (-0.012, 0.110, 0.0100), (-0.034, 0.118, 0.0095), (-0.054, 0.104, 0.0090), (-0.056, 0.078, 0.0080), (-0.049, 0.064, 0.0050)] } else { &[(0.000, 0.082, 0.0105), (-0.002, 0.108, 0.0098), (-0.010, 0.132, 0.0092), (-0.022, 0.152, 0.0080), (-0.029, 0.160, 0.0045)] };
        let path: Vec<(Vec3, f32)> = bend.iter().map(|(y, z, r)| (v(x * if closed { 1.0 } else { 1.0 + (z - 0.08) * 2.0 }, *y * long, 0.082 + (z - 0.082) * long), *r)).collect();
        tube(s, &path, 8, |p| WHITE * if p.z > 0.12 { 0.92 } else { 0.97 });
    }
    let t = -side;
    let thumb: [(Vec3, f32); 4] = if closed { [(v(t * 0.026, -0.006, 0.022), 0.014), (v(t * 0.046, -0.022, 0.050), 0.0125), (v(t * 0.040, -0.044, 0.078), 0.0110), (v(t * 0.026, -0.050, 0.092), 0.0060)] } else { [(v(t * 0.026, -0.004, 0.018), 0.014), (v(t * 0.050, -0.012, 0.048), 0.0125), (v(t * 0.058, -0.018, 0.082), 0.0105), (v(t * 0.056, -0.020, 0.097), 0.0055)] };
    tube(s, &thumb, 8, |_| WHITE * 0.95);
}

// ---- Heads -----------------------------------------------------------------------------------------

/// How high, half as wide, and where it ends before and behind.
const SKULL: [Cut; 14] = [[1.530, 0.018, 0.076, 0.022], [1.536, 0.034, 0.088, -0.004], [1.548, 0.046, 0.093, -0.030], [1.565, 0.056, 0.093, -0.052], [1.585, 0.064, 0.092, -0.068], [1.605, 0.070, 0.092, -0.080], [1.630, 0.074, 0.092, -0.092], [1.655, 0.077, 0.092, -0.100], [1.680, 0.078, 0.092, -0.103], [1.705, 0.076, 0.087, -0.102], [1.730, 0.067, 0.073, -0.091], [1.748, 0.052, 0.054, -0.073], [1.760, 0.033, 0.030, -0.048], [1.766, 0.010, 0.006, -0.020]];
const EYE: Vec3 = Vec3::new(0.031, 1.650, 0.0765);
const MOUTH: f32 = 1.588;

/// On the skull: `turn` 0 looks ahead and grows toward +X.
fn skull(turn: f32, y: f32) -> Vec3 {
    let [_, wide, front, back] = read(&SKULL, y);
    let (sin, cos) = turn.sin_cos();
    let round = (sin.abs().powf(2.3) + cos.abs().powf(2.3)).powf(-1.0 / 2.3);
    v(sin * round * wide, y, (front + back) * 0.5 + cos * round * (front - back) * 0.5)
}

/// What makes a face of it: so far out of the skull there.
fn features(p: Vec3, dead: bool) -> f32 {
    if p.z < 0.0 {
        return 0.0;
    }
    let (x, y) = (p.x.abs(), p.y);
    let down = ((1.660 - y) / 0.044).clamp(0.0, 1.0);
    let nose = (0.003 + 0.019 * down) * soft(1.606, 1.616, y) * soft(1.676, 1.655, y) * bump(x, 0.0085 + 0.006 * down * down);
    let hollow = if dead { 2.0 } else { 1.0 };
    nose - 0.009 * hollow * bump(x - EYE.x, 0.016) * bump(y - EYE.y, 0.011) + 0.005 * bump(x - 0.027, 0.024) * bump(y - 1.670, 0.007)
        + 0.004 * bump(x - 0.046, 0.018) * bump(y - 1.626, 0.014) - 0.003 * hollow * bump(x - 0.046, 0.016) * bump(y - 1.594, 0.014)
        + 0.006 * bump(x, 0.020) * bump(y - MOUTH, 0.0095) - 0.0035 * bump(x, 0.022) * bump(y - MOUTH, 0.0022)
        + 0.005 * bump(x, 0.018) * bump(y - 1.547, 0.011)
}

#[derive(Clone, Copy, PartialEq)]
enum Near {
    /// Somebody may stand right before it.
    Close,
    /// Only seen from over the roofs.
    Far,
}

fn head(s: &mut Sculpt, near: Near, dead: bool) {
    let around = if near == Near::Close { 44 } else { 18 };
    let highs: Vec<f32> = if near == Near::Close {
        (0..=26).map(|i| 1.530 + 0.0058 * i as f32).chain((1..=9).map(|i| 1.6808 + (1.766 - 1.6808) * i as f32 / 9.0)).collect()
    } else {
        SKULL.iter().map(|c| c[0]).collect()
    };
    let rings: Vec<Vec<Vec3>> = highs.iter().map(|y| (0..around).map(|i| {
        // (Most of them in front, where there is something to see.)
        let a = i as f32 / around as f32 * TAU;
        let turn = a - 0.45 * a.sin();
        let p = skull(turn, *y);
        p + v(turn.sin(), 0.0, turn.cos()) * features(p, dead)
    }).collect()).collect();
    s.plain().loft(&rings, |p| {
        let (x, y) = (p.x.abs(), p.y);
        let mut c = WHITE * (1.0 - 0.12 * soft(1.56, 1.53, y));
        if p.z > 0.03 {
            let socket = bump(x - EYE.x, 0.018) * bump(y - EYE.y, 0.012);
            c *= 1.0 - if dead { 0.80 } else { 0.28 } * socket;
            c = c.lerp(v(1.06, 0.80, 0.76), 0.6 * bump(x - 0.046, 0.018) * bump(y - 1.622, 0.016));
            if x < 0.024 && (y - MOUTH).abs() < 0.008 {
                c = if dead { v(0.30, 0.03, 0.03) } else if (y - MOUTH).abs() < 0.003 { WHITE * 0.30 } else { v(0.92, 0.58, 0.55) };
            }
            if (0.010..0.046).contains(&x) && (y - 1.6705 + (x - 0.03).powi(2) * 6.0).abs() < 0.0045 {
                c = WHITE * 0.16;
            }
        }
        if !dead { return c; }
        // (It ran down from the mouth, and there is more of it here and there.)
        let chin = soft(1.604, 1.580, y) * soft(0.02, 0.05, p.z) * soft(-0.5, 0.1, rough(p * 1.3) + 0.25 - x * 9.0 + 0.2);
        c.lerp(v(0.40, 0.028, 0.022), chin.max(soft(0.45, 0.75, rough(p * 1.5 + 4.0)) * 0.9))
    });
    // The neck goes down into what is worn.
    tube(s, &[(v(0.0, 1.415, -0.018), 0.060), (v(0.0, 1.47, -0.014), 0.052), (v(0.0, 1.53, -0.010), 0.050), (v(0.0, 1.585, -0.010), 0.052)], 16, |_| WHITE * 0.80);
    for side in [-1.0, 1.0] {
        s.ball(v(side * 0.079, 1.640, -0.006), v(0.008, 0.031, 0.019), WHITE * 0.92);
        if near == Near::Close {
            s.ball(v(side * 0.0845, 1.643, -0.004), v(0.005, 0.019, 0.010), WHITE * 0.55);
            // (A lid over each eye.)
            s.ball(v(side * EYE.x, EYE.y + 0.0035, EYE.z - 0.0015), v(0.0150, 0.0128, 0.0140), WHITE * 0.80);
        }
    }
}

fn eyes(s: &mut Sculpt) {
    s.wet(Surface::Plain);
    for side in [-1.0, 1.0] {
        let at = v(side * EYE.x, EYE.y - 0.001, EYE.z + 0.0005);
        s.ball(at, v(0.0135, 0.0095, 0.0135), v(0.17, 0.16, 0.15)).ball(at + v(0.0, 0.0, 0.0095), v(0.0068, 0.0066, 0.0045), v(0.030, 0.019, 0.010)).ball(at + v(0.0, 0.0, 0.0125), v(0.0034, 0.0034, 0.0022), Vec3::splat(0.004));
    }
}

/// Something that lies close around the head from so high up: `off` says how far from the skin, and where that is
/// less than nought there is none of it.
fn around_head(s: &mut Sculpt, low: f32, many: usize, off: impl Fn(Vec3, f32) -> f32, tint: impl Fn(Vec3) -> Vec3) {
    const AROUND: usize = 36;
    const MIDDLE: Vec3 = Vec3::new(0.0, 1.655, -0.006);
    let rings: Vec<Vec<Vec3>> = (0..=many).map(|i| {
        let y = low + (1.766 - low) * (i as f32 / many as f32).powf(0.85);
        (0..AROUND).map(|k| {
            let turn = k as f32 / AROUND as f32 * TAU;
            let p = skull(turn, y);
            p + (p - MIDDLE).normalize_or(Vec3::Y) * off(p, turn.cos())
        }).collect()
    }).collect();
    s.loft(&rings, tint);
}

/// How it grows on somebody's head.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Hair {
    Short,
    /// What is left of it under a hat.
    Cropped,
    Long,
    Bun,
    Mohawk,
    Curls,
    Bald,
}

impl Hair {
    /// Those one can be seen with that wear nothing over it.
    pub const ALL: [Hair; 6] = [Hair::Short, Hair::Long, Hair::Curls, Hair::Bun, Hair::Mohawk, Hair::Bald];
    pub fn shape(self) -> Option<&'static str> {
        match self {
            Hair::Short => Some("hair short"),
            Hair::Cropped => Some("hair cropped"),
            Hair::Long => Some("hair long"),
            Hair::Bun => Some("hair bun"),
            Hair::Mohawk => Some("hair mohawk"),
            Hair::Curls => Some("hair curls"),
            Hair::Bald => None,
        }
    }
}

fn hair(s: &mut Sculpt, style: Hair) {
    // Where it begins: over the brow, before the ears, and low on the neck.
    let line = |ahead: f32| 1.708 - 0.050 * soft(0.55, 0.15, ahead) - 0.085 * soft(0.05, -0.35, ahead);
    let strand = |p: Vec3| (p.x * 210.0 + p.z * 90.0 + (p.y * 60.0).sin() * 2.0).sin();
    s.of(Surface::Fabric);
    let thick = match style { Hair::Cropped => 0.0055, Hair::Curls => 0.034, Hair::Mohawk => 0.004, Hair::Long => 0.017, _ => 0.014 };
    around_head(s, 1.558, 20, |p, ahead| {
        let grows = ((p.y - line(ahead)) / 0.016).clamp(-1.0, 1.0);
        let more = match style {
            Hair::Mohawk => 0.046 * soft(0.026, 0.010, p.x.abs()) * soft(-0.95, -0.2, ahead + p.y * 0.0),
            Hair::Curls => 0.007 * rough(p * 4.5),
            Hair::Short => 0.008 * soft(1.70, 1.76, p.y) * soft(-0.4, 0.6, ahead) + 0.0016 * strand(p),
            _ => 0.0016 * strand(p),
        };
        if grows > 0.0 { thick * grows.sqrt() + more * grows } else { 0.012 * grows }
    }, |p| WHITE * (0.78 + 0.26 * strand(p).abs()));
    match style {
        Hair::Long => {
            const FALLS: [Cut; 6] = [[1.400, 0.060, 0.022, -0.098], [1.415, 0.078, 0.030, -0.096], [1.50, 0.082, 0.034, -0.082], [1.58, 0.085, 0.046, -0.062], [1.66, 0.086, 0.062, -0.046], [1.68, 0.070, 0.050, -0.046]];
            let rings: Vec<Vec<Vec3>> = rows(&FALLS, 14).map(|y| ring(read(&FALLS, y), |p| 0.003 * (p.x * 150.0).sin())).collect();
            s.loft(&rings, |p| WHITE * (0.72 + 0.28 * (p.x * 150.0).sin().abs()));
        }
        Hair::Bun => {
            s.ball(v(0.0, 1.715, -0.130), v(0.036, 0.034, 0.032), WHITE * 0.9).ring(v(0.0, 1.708, -0.108), v(0.0, 0.3, -1.0), 0.024, 0.007, WHITE * 0.25);
        }
        _ => {}
    }
}

fn hats(add: &mut impl FnMut(&str, &dyn Fn(&mut Sculpt))) {
    add("beard", &|s| {
        s.of(Surface::Fabric);
        around_head(s, 1.531, 34, |p, ahead| {
            let (x, y) = (p.x.abs(), p.y);
            let top = 1.604 + 0.055 * soft(0.05, 0.078, x);
            let grows = soft(top + 0.006, top - 0.006, y) * soft(0.02, 0.20, ahead) - 1.5 * bump(x, 0.024) * bump(y - MOUTH, 0.0075);
            if grows > 0.1 { 0.010 * grows + features(p, false).max(0.0) * 0.8 } else { -0.010 }
        }, |p| WHITE * (0.72 + 0.28 * (p.x * 260.0 + p.y * 90.0).sin().abs()));
    });
    add("mask", &|s| {
        // A cloth over mouth and nose, tied behind.
        s.of(Surface::Fabric);
        around_head(s, 1.531, 30, |p, ahead| {
            let top = 1.632 + 0.008 * bump(p.x, 0.02) - 0.012 * soft(0.0, -0.6, ahead);
            if p.y < top { 0.007 + features(p, false).max(0.0) + 0.0016 * (p.y * 210.0 + p.x * 60.0).sin() } else { -0.012 }
        }, |p| WHITE * (0.86 + 0.14 * (p.y * 210.0 + p.x * 60.0).sin()));
        s.block_at(Transform::from_xyz(0.0, 1.600, -0.100).with_rotation(Quat::from_rotation_z(0.2)), v(0.045, 0.022, 0.018), WHITE * 0.7).block_at(Transform::from_xyz(0.016, 1.560, -0.100).with_rotation(Quat::from_rotation_z(0.3)), v(0.020, 0.070, 0.008), WHITE * 0.8);
    });
    add("cap", &|s| {
        s.of(Surface::Fabric);
        around_head(s, 1.668, 14, |p, _| if p.y < 1.676 { 0.004 } else { 0.0115 }, |p| {
            let seam = ((p.x.atan2(p.z) * 3.0).cos().abs() < 0.10) as u8 as f32;
            WHITE * (1.0 - 0.28 * seam) * if p.y < 1.690 { 0.74 } else { 1.0 }
        });
        s.ball(v(0.0, 1.783, -0.006), v(0.010, 0.006, 0.010), WHITE * 0.6);
        // Its peak: a thin sheet, curved down at the sides.
        const AROUND: usize = 20;
        const PEAK: [[f32; 2]; 6] = [[0.060, 0.074], [0.095, 0.074], [0.125, 0.069], [0.150, 0.055], [0.165, 0.032], [0.170, 0.010]];
        let rings: Vec<Vec<Vec3>> = rows(&PEAK, 12).map(|z| {
            let [_, wide] = read(&PEAK, z);
            (0..AROUND).map(|i| {
                let (sin, cos) = (i as f32 / AROUND as f32 * TAU).sin_cos();
                let x = cos * wide;
                v(x, 1.692 - x * x * 5.0 - (z - 0.08) * 0.20 + sin * 0.0045, z)
            }).collect()
        }).collect();
        s.loft(&rings, |_| WHITE * 0.70);
    });
    add("beanie", &|s| {
        s.of(Surface::Fabric);
        around_head(s, 1.668, 18, |p, turn| {
            let rib = 0.0016 * (p.x.atan2(p.z) * 34.0).cos();
            (if p.y < 1.712 { 0.023 } else { 0.015 + 0.010 * soft(1.73, 1.766, p.y) * (1.2 - turn).max(0.0) }) + rib
        }, |p| WHITE * (0.82 + 0.18 * (p.x.atan2(p.z) * 34.0).cos()) * if p.y < 1.712 { 0.80 } else { 1.0 });
    });
    add("helmet", &|s| {
        s.of(Surface::Chipped);
        around_head(s, 1.600, 20, |p, ahead| {
            let line = 1.690 - 0.075 * soft(0.45, -0.05, ahead);
            if p.y > line { 0.030 + 0.006 * soft(line + 0.02, line, p.y) } else { -0.004 }
        }, |_| WHITE);
        s.of(Surface::Grime).block(v(0.0, 1.738, 0.118), v(0.045, 0.040, 0.026), DARK);
        for side in [-1.0, 1.0] {
            s.block_at(Transform::from_xyz(side * 0.110, 1.690, 0.0).with_rotation(Quat::from_rotation_z(side * 0.12)), v(0.012, 0.022, 0.110), DARK);
            tube(s, &[(v(side * 0.085, 1.640, 0.030), 0.005), (v(side * 0.068, 1.570, 0.050), 0.005), (v(0.0, 1.526, 0.078), 0.005)], 6, |_| DARK);
        }
        // What it sees with in the dark.
        s.block_at(Transform::from_xyz(0.0, 1.705, 0.124).with_rotation(Quat::from_rotation_x(-0.25)), v(0.120, 0.034, 0.020), DARK * 0.8).glow(1.2);
        for side in [-1.0, 1.0] {
            s.block_at(Transform::from_xyz(side * 0.030, 1.708, 0.136).with_rotation(Quat::from_rotation_x(-0.25)), v(0.046, 0.022, 0.008), v(1.0, 0.25, 0.1));
        }
    });
    add("scarf", &|s| {
        s.of(Surface::Fabric).ring(v(0.0, 1.495, 0.000), v(0.0, 1.0, 0.16), 0.072, 0.030, WHITE).ring(v(0.0, 1.462, 0.004), v(0.06, 1.0, -0.06), 0.090, 0.030, WHITE * 0.82);
        tube(s, &[(v(0.045, 1.465, 0.088), 0.022), (v(0.055, 1.40, 0.122), 0.030), (v(0.050, 1.30, 0.142), 0.028), (v(0.048, 1.235, 0.142), 0.026)], 8, |p| WHITE * (0.80 + 0.14 * (p.y * 120.0).sin()));
    });
    add("vest", &|s| {
        let (cloth, pouch) = (v(0.060, 0.066, 0.058), v(0.088, 0.090, 0.074));
        // Plates before and behind, a belt of it around the waist, straps over the shoulders.
        const PLATES: [Cut; 7] = [[1.035, 0.184, 0.136, 0.006], [1.045, 0.192, 0.145, 0.006], [1.14, 0.194, 0.149, 0.008], [1.24, 0.202, 0.153, 0.010], [1.31, 0.192, 0.151, 0.006], [1.365, 0.134, 0.136, 0.0], [1.375, 0.122, 0.122, 0.0]];
        let rings: Vec<Vec<Vec3>> = rows(&PLATES, 18).map(|y| ring(read(&PLATES, y), |_| 0.0)).collect();
        s.of(Surface::Fabric).loft(&rings, |p| cloth * if (p.y * 32.0).fract() < 0.25 { 0.62 } else { 1.0 });
        for x in [-0.105, 0.0, 0.105] {
            s.block(v(x, 1.100, 0.168), v(0.080, 0.125, 0.045), pouch).block(v(x, 1.152, 0.171), v(0.084, 0.042, 0.050), pouch * 0.68).block(v(x, 1.130, 0.198), v(0.016, 0.050, 0.004), pouch * 0.4);
        }
        s.block(v(0.0, 1.19, -0.158), v(0.22, 0.19, 0.045), pouch).block(v(0.0, 1.265, -0.162), v(0.224, 0.045, 0.050), pouch * 0.68);
        s.block(v(-0.100, 1.285, 0.160), v(0.046, 0.095, 0.030), DARK);
        tube(s, &[(v(-0.112, 1.32, 0.156), 0.004), (v(-0.128, 1.48, 0.120), 0.003)], 6, |_| DARK);
        s.block(v(0.095, 1.290, 0.157), v(0.085, 0.034, 0.010), pouch * 0.5);
        for x in [-0.105, 0.105] {
            tube(s, &[(v(x, 1.33, 0.140), 0.017), (v(x, 1.405, 0.095), 0.019), (v(x, 1.440, 0.0), 0.019), (v(x, 1.405, -0.100), 0.019), (v(x, 1.33, -0.135), 0.017)], 8, |_| cloth * 0.8);
        }
    });
}

/// All of it, by name.
pub fn shapes(easel: &mut Easel) {
    let mut add = |name: &str, make: &dyn Fn(&mut Sculpt)| {
        let mut s = Sculpt::new();
        make(&mut s);
        easel.shape(name, s);
    };
    for top in Top::ALL {
        add(top.trunk(), &|s| trunk(s, top));
    }
    const WHOLE: f32 = 0.54;
    const SHORT: f32 = 0.17;
    add("sleeves", &|s| sleeves(s, [WHOLE, WHOLE], false));
    add("short sleeves", &|s| sleeves(s, [SHORT, SHORT], false));
    add("torn sleeves", &|s| sleeves(s, [0.43, 0.21], true));
    add("bare arms", &|s| bare_arms(s));
    add("trousers", &|s| trousers(s, false));
    add("torn trousers", &|s| trousers(s, true));
    add("boot", &|s| boot(s));
    for (side, name) in [(-1.0, "right"), (1.0, "left")] {
        add(&format!("{name} open"), &|s| hand(s, side, false));
        add(&format!("{name} fist"), &|s| hand(s, side, true));
    }
    // (From far away a hand is only a hand.)
    add("mitten", &|s| { s.ball(v(0.0, -0.010, 0.060), v(0.038, 0.024, 0.056), WHITE); });
    add("head", &|s| head(s, Near::Close, false));
    add("head far", &|s| head(s, Near::Far, false));
    add("dead head", &|s| head(s, Near::Close, true));
    add("dead head far", &|s| head(s, Near::Far, true));
    add("eyes", &|s| eyes(s));
    for style in Hair::ALL.into_iter().chain([Hair::Cropped]) {
        if let Some(name) = style.shape() {
            add(name, &|s| hair(s, style));
        }
    }
    hats(&mut add);
    // (A forearm of one metre along +Z, for hands seen by their owner.)
    add("arm", &|s| {
        s.of(Surface::Fabric);
        const ARM: [Cut; 6] = [[0.0, 0.066, 0.066, 0.0], [0.45, 0.056, 0.056, 0.0], [0.86, 0.044, 0.042, 0.0], [0.925, 0.046, 0.044, 0.0], [0.935, 0.040, 0.038, 0.0], [0.94, 0.030, 0.028, 0.0]];
        let fold = |p: Vec3| (p.z * 44.0 + p.x * 40.0).sin();
        limb(s, Vec3::ZERO, Vec3::Z, Vec3::X, &ARM, 40, |p, _| 0.0030 * fold(p), |p| WHITE * (0.86 + 0.10 * fold(p)) * if p.z > 0.88 { 0.75 } else { 1.0 });
    });
}
