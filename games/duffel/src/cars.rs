//! Cars: bodies with a curve to them, glass all around, lamps, wheels in their arches. +Z is ahead.

use oz_arcade::{easel::Surface, prelude::*};
use std::f32::consts::TAU;

/// What a car is built like.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Make {
    Saloon,
    Hatchback,
    Estate,
    Pickup,
    /// With a lamp on its roof.
    Taxi,
}

impl Make {
    const ALL: [Self; 4] = [Self::Saloon, Self::Hatchback, Self::Estate, Self::Pickup];
    /// Which one a number thrown stands for.
    pub fn of(dice: u32) -> Self {
        if dice.is_multiple_of(5) { Self::Taxi } else { Self::ALL[dice as usize % Self::ALL.len()] }
    }
}

/// How many points go around a body.
const AROUND: usize = 28;

/// One cut through the body: how far ahead, half as wide, from how high to how high, and how square its corners are.
struct Cut(f32, f32, f32, f32, f32);

/// A point on a rounded rectangle, each way from -1 to 1.
pub fn rounded(a: f32, square: f32) -> Vec2 {
    let (s, c) = a.sin_cos();
    Vec2::new(c.signum() * c.abs().powf(2.0 / square), s.signum() * s.abs().powf(2.0 / square))
}

/// A lying body through these cuts.
fn hull(s: &mut Sculpt, cuts: &[Cut], tint: Vec3) {
    let rings: Vec<Vec<Vec3>> = cuts.iter().map(|Cut(z, wide, low, high, square)| (0..AROUND).map(|i| {
        let p = rounded(i as f32 / AROUND as f32 * TAU, *square);
        // (Its flanks lean in toward the top.)
        let lean = 1.0 - 0.06 * (p.y * 0.5 + 0.5);
        Vec3::new(p.x * wide * lean, (low + high) * 0.5 + p.y * (high - low) * 0.5, *z)
    }).collect()).collect();
    // Road dirt along the sills.
    s.loft(&rings, |p| tint * (0.45 + 0.55 * ((p.y - 0.18) / 0.35).clamp(0.0, 1.0)));
}

/// A standing one: for each height half its width, its back and its front.
fn cabin(s: &mut Sculpt, cuts: &[(f32, f32, f32, f32)], tint: Vec3) {
    let rings: Vec<Vec<Vec3>> = cuts.iter().map(|(y, wide, back, front)| (0..AROUND).map(|i| {
        // (The other way around, for it goes upward.)
        let p = rounded(-(i as f32) / AROUND as f32 * TAU, 7.0);
        Vec3::new(p.x * wide, *y, (back + front) * 0.5 + p.y * (front - back) * 0.5)
    }).collect()).collect();
    s.loft(&rings, |_| tint);
}

/// How large the wheels of a car are, from their middle.
const WHEEL_METRES: f32 = 0.33;

/// The dark arch a wheel stands in.
fn arch(s: &mut Sculpt, at: Vec3, out: f32) {
    let (x, high) = (Vec3::X * out, Vec3::Y * 0.02);
    s.plain().rod(at - x * 0.10 + high, at + x * 0.035 + high, WHEEL_METRES + 0.07, WHEEL_METRES + 0.07, Vec3::splat(0.006));
}

/// A wheel that stands still, in its arch.
fn wheel(s: &mut Sculpt, at: Vec3, out: f32) {
    const R: f32 = WHEEL_METRES;
    let x = Vec3::X * out;
    arch(s, at, out);
    s.of(Surface::Grime).rod(at - x * 0.14, at + x * 0.06, R, R * 0.94, Vec3::splat(0.05));
    s.metal(Surface::Plain).rod(at + x * 0.05, at + x * 0.068, 0.21, 0.19, Vec3::splat(0.36));
    for i in 0..5 {
        let a = i as f32 / 5.0 * TAU;
        s.plain().block_at(Transform::from_translation(at + x * 0.066 + Vec3::new(0.0, a.sin(), a.cos()) * 0.13).with_rotation(Quat::from_rotation_x(-a)), Vec3::new(0.012, 0.035, 0.09), Vec3::splat(0.02));
    }
}

/// A whole car.
pub fn car(s: &mut Sculpt, make: Make, tint: Vec3) {
    let tint = if make == Make::Taxi { Vec3::new(0.27, 0.125, 0.007) } else { tint };
    let glass = Vec3::new(0.012, 0.018, 0.024);
    let black = Vec3::splat(0.018);
    // (Where the cabin ends behind, and how long its roof is.)
    let (back, roof_back) = match make {
        Make::Saloon | Make::Taxi => (-1.42, -0.98),
        Make::Hatchback => (-1.92, -1.55),
        Make::Estate => (-2.02, -1.82),
        Make::Pickup => (-0.62, -0.46),
    };
    let tail = if make == Make::Pickup { 0.90 } else { 0.94 };
    s.wet(Surface::Plain);
    hull(s, &[
        Cut(-2.16, 0.70, 0.34, 0.74, 4.0), Cut(-2.10, 0.80, 0.28, 0.86, 5.0), Cut(-1.95, 0.85, 0.24, tail, 6.0), Cut(-1.30, 0.88, 0.22, 0.95, 7.0), Cut(-0.4, 0.89, 0.20, 0.93, 7.0),
        Cut(0.60, 0.89, 0.20, 0.92, 7.0), Cut(0.95, 0.885, 0.21, 0.90, 7.0), Cut(1.55, 0.87, 0.23, 0.85, 6.0), Cut(1.95, 0.82, 0.26, 0.76, 5.0), Cut(2.12, 0.74, 0.30, 0.68, 4.0), Cut(2.18, 0.64, 0.34, 0.60, 4.0),
    ], tint);
    if make == Make::Pickup {
        // What it carries things in.
        s.of(Surface::Tread).block(Vec3::new(0.0, 0.935, -1.38), Vec3::new(1.44, 0.03, 1.36), Vec3::splat(0.05)).wet(Surface::Plain);
        for x in [-0.78, 0.78] {
            s.block(Vec3::new(x, 1.02, -1.36), Vec3::new(0.09, 0.20, 1.5), tint);
        }
        s.block(Vec3::new(0.0, 1.02, -2.07), Vec3::new(1.5, 0.20, 0.08), tint);
    }
    // Glass all around, and the roof on it.
    cabin(s, &[(0.88, 0.80, back, 1.02), (0.96, 0.785, back + 0.06, 0.90), (1.33, 0.635, roof_back, 0.26)], glass);
    cabin(s, &[(1.325, 0.655, roof_back - 0.03, 0.30), (1.365, 0.645, roof_back, 0.26), (1.395, 0.57, roof_back + 0.10, 0.14), (1.405, 0.40, roof_back + 0.24, 0.0)], tint);
    // Posts between the panes.
    for x in [-1.0, 1.0] {
        for (low, high) in [(0.97, 0.27), (-0.12, -0.16), (back + 0.06, roof_back + 0.02)] {
            s.rod(Vec3::new(x * 0.792, 0.92, low), Vec3::new(x * 0.642, 1.34, high), 0.036, 0.028, tint * 0.8);
        }
        // Mirrors, handles, and where the doors are.
        s.ball(Vec3::new(x * 0.94, 0.98, 0.66), Vec3::new(0.10, 0.07, 0.06), tint * 0.8);
        for z in [0.70, -0.14, back.max(-1.05)] {
            s.plain().block(Vec3::new(x * 0.882, 0.62, z), Vec3::new(0.012, 0.52, 0.012), black).wet(Surface::Plain);
        }
        for z in [0.02, -0.92] {
            s.metal(Surface::Plain).block(Vec3::new(x * 0.878, 0.79, z), Vec3::new(0.022, 0.025, 0.12), Vec3::splat(0.3)).wet(Surface::Plain);
        }
        for z in [-1.33, 1.36] {
            wheel(s, Vec3::new(x * 0.83, 0.33, z), x);
        }
        s.glow(0.55).ball(Vec3::new(x * 0.60, 0.60, 2.08), Vec3::new(0.17, 0.075, 0.07), Vec3::new(1.0, 0.95, 0.85));
        s.glow(0.50).ball(Vec3::new(x * 0.66, 0.70, -2.09), Vec3::new(0.14, 0.07, 0.05), Vec3::new(0.85, 0.05, 0.03));
        s.wet(Surface::Plain);
    }
    // Where the bonnet and the boot open, wipers, bumpers, grille and plates.
    s.plain();
    for (z, y, wide) in [(1.03, 0.905, 1.46), (if make == Make::Saloon || make == Make::Taxi { -1.47 } else { -2.09 }, 0.945, 1.40)] {
        s.block(Vec3::new(0.0, y, z), Vec3::new(wide, 0.014, 0.016), black);
    }
    for x in [-0.25, 0.28] {
        s.block_at(Transform::from_xyz(x, 0.965, 0.90).with_rotation(Quat::from_rotation_y(0.16) * Quat::from_rotation_x(0.5)), Vec3::new(0.52, 0.014, 0.02), black);
    }
    s.of(Surface::Grime).block(Vec3::new(0.0, 0.37, 2.15), Vec3::new(1.40, 0.13, 0.12), black * 1.6).block(Vec3::new(0.0, 0.38, -2.14), Vec3::new(1.46, 0.14, 0.10), black * 1.6);
    s.metal(Surface::Plain).block(Vec3::new(0.0, 0.57, 2.175), Vec3::new(0.62, 0.10, 0.03), Vec3::splat(0.12));
    s.plain().block(Vec3::new(0.0, 0.42, 2.22), Vec3::new(0.42, 0.09, 0.012), Vec3::splat(0.42)).block(Vec3::new(0.0, 0.56, -2.175), Vec3::new(0.42, 0.09, 0.03), Vec3::splat(0.42));
    if make == Make::Taxi {
        s.glow(1.2).block(Vec3::new(0.0, 1.47, -0.35), Vec3::new(0.46, 0.14, 0.17), Vec3::new(1.0, 0.72, 0.25)).plain();
        for i in 0..9 {
            for x in [-0.90, 0.90] {
                s.plain().block(Vec3::new(x, if i % 2 == 0 { 0.57 } else { 0.49 }, -0.72 + i as f32 * 0.16), Vec3::new(0.012, 0.08, 0.16), black);
            }
        }
    }
    // (It stands still: its shadow on the ground is darker right under it.)
    s.plain().block(Vec3::new(0.0, 0.16, 0.0), Vec3::new(1.5, 0.10, 3.9), black * 0.5);
}

/// Where the wheels of the van are, along it.
const VAN_AXLES: [f32; 2] = [-1.72, 1.78];

/// One wheel of the van, around its own middle, its outside along +X: it turns, so it is a shape of its own.
pub fn van_wheel(s: &mut Sculpt) {
    const R: f32 = WHEEL_METRES;
    const SPOKES: usize = 5;
    let (x, steel) = (Vec3::X, Vec3::splat(0.42));
    s.of(Surface::Grime).rod(x * -0.14, x * 0.06, R, R * 0.94, Vec3::splat(0.05));
    s.plain().rod(x * 0.05, x * 0.064, 0.225, 0.225, Vec3::splat(0.012));
    s.metal(Surface::Plain).ring(x * 0.066, Vec3::X, 0.215, 0.016, steel).rod(x * 0.05, x * 0.088, 0.065, 0.050, steel);
    for i in 0..SPOKES {
        let a = i as f32 / SPOKES as f32 * TAU;
        s.block_at(Transform::from_translation(x * 0.072 + Vec3::new(0.0, a.sin(), a.cos()) * 0.13).with_rotation(Quat::from_rotation_x(-a)), Vec3::new(0.020, 0.048, 0.19), steel);
    }
    // (White letters on one side of the rubber: by them one sees it turn, however fast.)
    for i in 0..4 {
        let a = i as f32 * 0.24;
        s.plain().block_at(Transform::from_translation(x * 0.060 + Vec3::new(0.0, a.sin(), a.cos()) * 0.265).with_rotation(Quat::from_rotation_x(-a)), Vec3::new(0.016, 0.045, 0.035), Vec3::splat(0.5));
    }
    s.plain();
}

/// The van, there, after so many metres: its wheels have turned as far as that.
pub fn put_van(easel: &mut Easel, at: Transform, metres: f32) {
    /// (As fast as they really do, they would seem to stand still or turn backwards in some frames.)
    const SEEMS: f32 = 0.5;
    easel.put("van", at, Paint::Own);
    let turned = Quat::from_rotation_x((metres * SEEMS / WHEEL_METRES).rem_euclid(TAU));
    for z in VAN_AXLES {
        for (x, side) in [(1.0, Quat::IDENTITY), (-1.0, Quat::from_rotation_y(std::f32::consts::PI))] {
            easel.put("van_wheel", at * Transform::from_xyz(x, WHEEL_METRES, z).with_rotation(turned * side), Paint::Own);
        }
    }
}

/// The van that leads out: dark, high, with its lamps on and something green on its roof.
pub fn van(s: &mut Sculpt) {
    let (tint, glass, black) = (Vec3::new(0.050, 0.056, 0.068), Vec3::new(0.012, 0.018, 0.024), Vec3::splat(0.016));
    s.wet(Surface::Plain);
    hull(s, &[
        Cut(-2.62, 0.98, 0.42, 2.02, 8.0), Cut(-2.55, 1.05, 0.34, 2.10, 9.0), Cut(-1.0, 1.08, 0.28, 2.14, 10.0), Cut(0.95, 1.08, 0.28, 2.12, 10.0), Cut(1.20, 1.06, 0.28, 2.02, 8.0),
        Cut(1.80, 1.04, 0.28, 1.42, 7.0), Cut(1.95, 1.03, 0.28, 1.26, 7.0), Cut(2.35, 0.98, 0.30, 1.12, 6.0), Cut(2.55, 0.90, 0.34, 0.98, 5.0), Cut(2.62, 0.80, 0.38, 0.86, 5.0),
    ], tint);
    // The windscreen and the side windows.
    s.block_at(Transform::from_xyz(0.0, 1.735, 1.525).with_rotation(Quat::from_rotation_x(0.785)), Vec3::new(1.78, 0.03, 0.80), glass);
    for x in [-1.0, 1.0] {
        s.block(Vec3::new(x * 1.035, 1.58, 0.85), Vec3::new(0.03, 0.52, 0.86), glass);
        s.ball(Vec3::new(x * 1.20, 1.45, 1.42), Vec3::new(0.10, 0.16, 0.07), tint * 0.8);
        for z in VAN_AXLES {
            arch(s, Vec3::new(x, WHEEL_METRES, z), x);
        }
        s.plain();
        for z in [0.38, 1.34, -0.95] {
            s.block(Vec3::new(x * 1.066, 1.05, z), Vec3::new(0.012, 1.25, 0.014), black);
        }
        s.block(Vec3::new(x * 1.07, 0.98, -0.7), Vec3::new(0.02, 0.05, 3.3), black);
        s.glow(5.0).ball(Vec3::new(x * 0.74, 0.80, 2.57), Vec3::new(0.17, 0.11, 0.06), Vec3::new(1.0, 0.95, 0.8)).glow(3.0).block(Vec3::new(x * 0.86, 1.05, -2.61), Vec3::new(0.14, 0.36, 0.04), Vec3::new(1.0, 0.06, 0.03));
        // Bars of a rack on the roof.
        s.metal(Surface::Grime).rod(Vec3::new(x * 0.80, 2.24, -2.2), Vec3::new(x * 0.80, 2.24, 0.7), 0.025, 0.025, Vec3::splat(0.16));
        s.wet(Surface::Plain);
    }
    for z in [-2.0, -1.1, -0.2, 0.6] {
        s.metal(Surface::Grime).rod(Vec3::new(-0.82, 2.24, z), Vec3::new(0.82, 2.24, z), 0.022, 0.022, Vec3::splat(0.16)).rod(Vec3::new(-0.80, 2.10, z), Vec3::new(-0.80, 2.24, z), 0.02, 0.02, Vec3::splat(0.16)).rod(Vec3::new(0.80, 2.10, z), Vec3::new(0.80, 2.24, z), 0.02, 0.02, Vec3::splat(0.16));
    }
    s.of(Surface::Fabric).block_at(Transform::from_xyz(0.2, 2.40, -1.4).with_rotation(Quat::from_rotation_y(0.06)), Vec3::new(1.0, 0.26, 1.1), Vec3::new(0.13, 0.12, 0.09));
    s.of(Surface::Grime).block(Vec3::new(0.0, 0.42, 2.62), Vec3::new(1.84, 0.20, 0.14), black * 1.8).block(Vec3::new(0.0, 0.42, -2.66), Vec3::new(1.96, 0.20, 0.12), black * 1.8);
    s.plain().block(Vec3::new(0.0, 0.70, 2.63), Vec3::new(0.95, 0.16, 0.03), black).block(Vec3::new(0.0, 1.2, -2.635), Vec3::new(0.014, 1.5, 0.012), black).block(Vec3::new(0.0, 0.16, 0.0), Vec3::new(1.8, 0.10, 4.9), black * 0.5);
    s.glow(3.0).block(Vec3::new(0.0, 2.30, 0.30), Vec3::new(0.9, 0.07, 0.16), Vec3::new(0.2, 1.0, 0.5)).plain();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn its_sides_all_look_outward() {
        for a in 0..8 {
            let p = rounded(a as f32 * TAU / 8.0, 7.0);
            assert!(p.abs().max_element() <= 1.0001 && p.length() > 0.9, "{p}");
        }
    }
}
