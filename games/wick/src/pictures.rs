//! What hangs on the walls. No two alike, all of them wrong, and some are only as they seem until
//! the lightning.

use crate::scene::{BRASS, EYE, WOOD};
use oz_arcade::{easel::Surface, prelude::*};
use oz_core::rng::Rng;

/// What is painted.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Motif {
    /// She has no eyes, and has wept.
    Weeping,
    /// The mouth goes on too far, and is sewn.
    Sewn,
    /// Somebody did not want this face to be seen.
    Scratched,
    /// Mother, father, child, and something between them.
    Family,
    /// His eyes go with whoever walks by.
    Watcher,
    /// An empty chair, and small hands on the paint.
    Chair,
    /// This house. There is a light in one window.
    House,
    /// Two in white, hand in hand, without faces.
    Twins,
    /// The neck is too long.
    Neck,
}
use Motif::*;
const ALL: [Motif; 9] = [Weeping, Watcher, Sewn, Family, Scratched, House, Twins, Neck, Chair];

pub struct Picture {
    /// The middle of the canvas; +Z looks into the room.
    at: Transform,
    motif: Motif,
    /// Half its size.
    size: Vec2,
}

const PALE: Vec3 = Vec3::new(0.15, 0.13, 0.10);
const DARK: Vec3 = Vec3::splat(0.004);
const BLOOD: Vec3 = Vec3::new(0.10, 0.004, 0.004);

pub fn shapes(easel: &mut Easel) {
    // Flat and round, 1 from the middle to the rim, on what is painted.
    let mut s = Sculpt::new();
    s.add(Sphere::new(1.0).mesh().uv(12, 8), Transform::from_scale(Vec3::new(1.0, 1.0, 0.004)), Vec3::ONE);
    easel.shape("dab", s);
}

/// Hangs one more on a wall. `at`: on the wall and the floor, +Z into the room.
pub fn hang(s: &mut Sculpt, at: Transform, nth: usize, rng: &mut Rng) -> Picture {
    let motif = ALL[nth % ALL.len()];
    let size = match motif {
        Family | House => Vec2::new(0.62, 0.44),
        Twins | Chair => Vec2::new(0.40, 0.52),
        Neck => Vec2::new(0.27, 0.62),
        _ => Vec2::new(0.34, 0.45) * rng.range(0.85, 1.2),
    };
    // One in seven hangs the wrong way up, and none is quite straight.
    let turn = rng.range(-0.09, 0.09) + if rng.below(7) == 0 { std::f32::consts::PI } else { 0.0 };
    let at = at * Transform::from_xyz(0.0, rng.range(1.82, 2.0), 0.0).with_rotation(Quat::from_rotation_z(turn));
    let gilt = [BRASS * 0.8, WOOD * 0.6, Vec3::splat(0.012)][rng.below(3)];
    let wide = rng.range(0.05, 0.09);
    s.of(Surface::Grain);
    for side in [-1.0, 1.0] {
        s.block_at(at * Transform::from_xyz(side * (size.x + wide * 0.5), 0.0, 0.012), Vec3::new(wide, (size.y + wide) * 2.0, 0.06), gilt);
        s.block_at(at * Transform::from_xyz(0.0, side * (size.y + wide * 0.5), 0.012), Vec3::new((size.x + wide) * 2.0, wide, 0.055), gilt);
    }
    let ground = match motif {
        House => Vec3::new(0.035, 0.04, 0.055),
        Twins => Vec3::new(0.05, 0.055, 0.035),
        Family => Vec3::new(0.06, 0.04, 0.025),
        _ => [Vec3::new(0.05, 0.035, 0.022), Vec3::new(0.025, 0.035, 0.03), Vec3::new(0.055, 0.02, 0.018)][rng.below(3)],
    };
    s.of(Surface::Plaster).block_at(at, Vec3::new(size.x * 2.0, size.y * 2.0, 0.02), ground);
    s.plain();
    let mut brush = Brush { s, at, high: 0.0 };
    paint(&mut brush, motif, size, rng);
    Picture { at, motif, size }
}

/// Puts one color on top of the other.
struct Brush<'a> {
    s: &'a mut Sculpt,
    at: Transform,
    high: f32,
}

impl Brush<'_> {
    fn next(&mut self) -> f32 {
        self.high += 0.0007;
        0.011 + self.high
    }
    fn dab(&mut self, x: f32, y: f32, rx: f32, ry: f32, ink: Vec3) {
        let z = self.next();
        self.s.add(Sphere::new(1.0).mesh().uv(14, 8), self.at * Transform::from_xyz(x, y, z).with_scale(Vec3::new(rx, ry, 0.002)), ink);
    }
    fn stroke(&mut self, from: Vec2, to: Vec2, thick: f32, ink: Vec3) {
        let z = self.next();
        let way = to - from;
        let mid = (from + to) * 0.5;
        self.s.block_at(self.at * Transform::from_xyz(mid.x, mid.y, z).with_rotation(Quat::from_rotation_z(way.to_angle())), Vec3::new(way.length(), thick, 0.002), ink);
    }
}

/// Shoulders, a neck, hair and a pale face.
fn bust(b: &mut Brush, at: Vec2, k: f32, hair: Vec3) {
    b.dab(at.x, at.y - 0.38 * k, 0.24 * k, 0.17 * k, DARK);
    b.dab(at.x, at.y + 0.02 * k, 0.15 * k, 0.21 * k, hair);
    b.dab(at.x, at.y - 0.20 * k, 0.045 * k, 0.09 * k, PALE * 0.7);
    b.dab(at.x, at.y, 0.105 * k, 0.15 * k, PALE);
    // Hollow cheeks.
    for side in [-1.0, 1.0] {
        b.dab(at.x + side * 0.055 * k, at.y - 0.055 * k, 0.022 * k, 0.045 * k, PALE * 0.62);
    }
    b.stroke(at + Vec2::new(0.0, 0.02) * k, at + Vec2::new(0.006, -0.045) * k, 0.012 * k, PALE * 0.6);
}

fn sockets(b: &mut Brush, at: Vec2, k: f32) {
    for side in [-1.0, 1.0] {
        b.dab(at.x + side * 0.042 * k, at.y + 0.028 * k, 0.027 * k, 0.034 * k, DARK);
    }
}

fn paint(b: &mut Brush, motif: Motif, size: Vec2, rng: &mut Rng) {
    let k = size.y / 0.45;
    let face = Vec2::new(0.0, 0.1 * k);
    match motif {
        Weeping => {
            bust(b, face, k, DARK * 3.0);
            sockets(b, face, k);
            for side in [-1.0, 1.0] {
                for i in 0..3 {
                    let x = side * (0.042 + (i as f32 - 1.0) * 0.012) * k;
                    b.stroke(face + Vec2::new(x, 0.01 * k), face + Vec2::new(x * 1.12, -rng.range(0.12, 0.42) * k), 0.006 * k, DARK);
                }
            }
            b.stroke(face + Vec2::new(-0.03, -0.09) * k, face + Vec2::new(0.03, -0.093) * k, 0.008 * k, BLOOD);
        }
        Watcher => {
            bust(b, face, k, Vec3::splat(0.03));
            for side in [-1.0, 1.0] {
                b.dab(face.x + side * 0.042 * k, face.y + 0.028 * k, 0.029 * k, 0.021 * k, DARK);
                b.dab(face.x + side * 0.042 * k, face.y + 0.028 * k, 0.025 * k, 0.017 * k, PALE * 1.7);
            }
            b.stroke(face + Vec2::new(-0.035, -0.09) * k, face + Vec2::new(0.035, -0.085) * k, 0.007 * k, DARK);
        }
        Sewn => {
            bust(b, face, k, Vec3::new(0.05, 0.02, 0.01));
            sockets(b, face, k * 0.9);
            // From ear to ear, and a stitch every so often.
            let mouth = |t: f32| face + Vec2::new(t * 0.095, -0.095 + 0.07 * t * t) * k;
            for i in 0..10 {
                let t = i as f32 / 5.0 - 1.0;
                b.stroke(mouth(t), mouth(t + 0.2), 0.016 * k, BLOOD);
                b.stroke(mouth(t + 0.1) + Vec2::Y * 0.02 * k, mouth(t + 0.1) - Vec2::Y * 0.02 * k, 0.004 * k, DARK);
            }
        }
        Scratched => {
            bust(b, face, k, DARK * 3.0);
            for _ in 0..26 {
                let way = Vec2::from_angle(rng.range(0.7, 1.3)) * rng.range(0.08, 0.2) * k;
                let mid = face + Vec2::new(rng.range(-0.08, 0.08), rng.range(-0.11, 0.12)) * k;
                b.stroke(mid - way, mid + way, rng.range(0.003, 0.009) * k, [DARK, PALE * 1.5, DARK, BLOOD][rng.below(4)]);
            }
        }
        Family => {
            for (x, y, k) in [(-0.33, 0.12, 0.85), (0.02, 0.17, 0.95), (0.38, -0.02, 0.62)] {
                bust(b, Vec2::new(x, y), k, DARK * 4.0);
                sockets(b, Vec2::new(x, y), k);
            }
            // Behind the child.
            b.dab(0.20, -0.02, 0.055, 0.075, DARK);
            b.dab(0.20, -0.24, 0.05, 0.2, DARK);
            for side in [-1.0, 1.0] {
                b.dab(0.20 + side * 0.022, -0.01, 0.009, 0.010, EYE * 0.35);
            }
            for i in 0..4 {
                b.stroke(Vec2::new(0.22, -0.12), Vec2::new(0.33 + i as f32 * 0.018, -0.16 - i as f32 * 0.012), 0.006, DARK);
            }
        }
        Chair => {
            let wood = Vec3::new(0.12, 0.06, 0.03);
            b.stroke(Vec2::new(-0.16, -0.12), Vec2::new(0.16, -0.12), 0.05, wood);
            for x in [-0.15, 0.15] {
                b.stroke(Vec2::new(x, -0.42), Vec2::new(x, 0.22), 0.025, wood);
            }
            for y in [0.02, 0.11, 0.2] {
                b.stroke(Vec2::new(-0.15, y), Vec2::new(0.15, y), 0.02, wood);
            }
            // Small hands, from the inside or the outside: who knows.
            for _ in 0..6 {
                let at = Vec2::new(rng.range(-0.3, 0.3), rng.range(-0.4, 0.42));
                b.dab(at.x, at.y, 0.026, 0.03, BLOOD);
                for i in 0..5 {
                    let way = Vec2::from_angle(0.5 + i as f32 * 0.52);
                    b.stroke(at + way * 0.02, at + way * 0.062, 0.010, BLOOD);
                }
            }
        }
        House => {
            b.dab(0.32, 0.27, 0.07, 0.07, PALE * 1.2);
            b.stroke(Vec2::new(-0.6, -0.3), Vec2::new(0.6, -0.3), 0.27, DARK * 2.0);
            b.stroke(Vec2::new(-0.33, -0.06), Vec2::new(0.24, -0.06), 0.32, DARK);
            for x in [-0.24, 0.0, 0.17] {
                b.dab(x, 0.10, 0.09, 0.15, DARK);
            }
            for (i, x) in [-0.26, -0.13, 0.0, 0.13].into_iter().enumerate() {
                for y in [-0.12, 0.02] {
                    b.stroke(Vec2::new(x, y), Vec2::new(x + 0.04, y), 0.06, if i == 2 && y > 0.0 { Vec3::new(0.6, 0.36, 0.08) } else { Vec3::splat(0.02) });
                }
            }
            // Somebody stands in it.
            b.dab(0.02, 0.01, 0.009, 0.022, DARK);
        }
        Twins => {
            for side in [-1.0, 1.0] {
                let x = side * 0.15;
                b.dab(x, -0.22, 0.12, 0.25, PALE * 1.1);
                b.dab(x, 0.0, 0.07, 0.12, PALE * 1.1);
                b.dab(x, 0.17, 0.085, 0.11, DARK * 2.0);
                b.dab(x, 0.15, 0.058, 0.078, PALE * 1.3);
                b.stroke(Vec2::new(side * 0.10, 0.02), Vec2::new(0.0, -0.14), 0.026, PALE * 1.2);
            }
        }
        Neck => {
            b.dab(0.0, -0.56, 0.25, 0.14, DARK * 2.0);
            b.stroke(Vec2::new(0.0, -0.45), Vec2::new(0.03, -0.1), 0.055, PALE * 0.8);
            b.stroke(Vec2::new(0.03, -0.12), Vec2::new(-0.02, 0.2), 0.05, PALE * 0.8);
            b.dab(-0.02, 0.32, 0.12, 0.17, DARK * 2.0);
            b.dab(-0.02, 0.31, 0.085, 0.125, PALE);
            // Its face is the wrong way up.
            for side in [-1.0, 1.0] {
                b.dab(-0.02 + side * 0.034, 0.28, 0.02, 0.026, DARK);
            }
            b.stroke(Vec2::new(-0.05, 0.38), Vec2::new(0.012, 0.385), 0.012, BLOOD);
        }
    }
}

/// What changes: eyes that follow, and other faces for as long as a stroke of lightning lasts.
pub fn haunt(all: &[Picture], easel: &mut Easel, flash: f32, time: f32) {
    const REACH: f32 = 14.0;
    const SEEN_FROM: f32 = 0.12;
    for (i, p) in all.iter().enumerate() {
        let eye = p.at.compute_affine().inverse().transform_point3(easel.eye.translation);
        if eye.z < 0.0 || eye.length() > REACH {
            continue;
        }
        let k = p.size.y / 0.45;
        let mut dab = |x: f32, y: f32, z: f32, r: Vec2, paint: Paint| easel.put_light("dab", p.at * Transform::from_xyz(x, y, z).with_scale(Vec3::new(r.x, r.y, 1.0)), paint);
        if p.motif == Watcher {
            let look = (Vec2::new(eye.x, eye.y) / eye.z.max(0.3)).clamp_length_max(1.0) * Vec2::new(0.013, 0.006) * k;
            for side in [-1.0, 1.0] {
                dab(side * 0.042 * k + look.x, 0.128 * k + look.y, 0.024, Vec2::splat(0.0095 * k), Paint::Tint(DARK));
            }
        }
        // For a moment they are all of the same kind.
        if flash > SEEN_FROM && (i + (time * 0.1) as usize).is_multiple_of(2) {
            let faces: &[(f32, f32, f32)] = match p.motif {
                Family => &[(-0.33, 0.12, 0.85), (0.02, 0.17, 0.95), (0.38, -0.02, 0.62)],
                Twins => &[(-0.15, 0.13, 0.55), (0.15, 0.13, 0.55)],
                Neck => &[(-0.02, 0.30, 0.8)],
                House | Chair => &[],
                _ => &[(0.0, 0.1, 1.0)],
            };
            for (x, y, size) in faces {
                let k = if faces.len() == 1 && p.motif != Neck { k } else { *size };
                let y = if faces.len() == 1 && p.motif != Neck { y * k } else { *y };
                dab(*x, y - 0.085 * k, 0.027, Vec2::new(0.062, 0.075) * k, Paint::Tint(DARK));
                for side in [-1.0, 1.0] {
                    dab(x + side * 0.042 * k, y + 0.028 * k, 0.027, Vec2::new(0.034, 0.042) * k, Paint::Tint(DARK));
                    dab(x + side * 0.042 * k, y + 0.028 * k, 0.029, Vec2::splat(0.012 * k), Paint::Light(EYE * 2.5 * flash.min(1.0)));
                }
            }
        }
    }
}
