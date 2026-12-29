//! Getting in and out: over the side, up the ladder, down the hatch.
//!
//! A way in is a list of moments: where the hips, the feet and the hands are, on the vehicle
//! itself. In between, the hips go by smoothly, a foot or a hand lets go, travels and takes
//! hold again, and the limbs are worked out from there. Getting out runs the same way back.
//! Before (or after) that comes the walk round the vehicle to where one climbs in.
//!
//! Only ever something to look at: the host puts people in their seats at once.

use super::*;

/// How high hips stand, and how far a stretched leg reaches from them to the sole.
const TALL: f32 = 0.9;
const STRIDE: f32 = 0.84;

/// One moment of it, from the middle of the vehicle's foot: hips, soles and palms (left, right),
/// which way the body is turned and how far it leans forward.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Hold {
    secs: f32,
    /// Which of its way this is.
    pub step: usize,
    pub hips: Vec3,
    pub yaw: f32,
    pub lean: f32,
    pub feet: [Vec3; 2],
    pub hands: [Vec3; 2],
}

/// Somebody on their way into a seat, or out of it.
#[derive(Clone, Debug)]
pub(crate) struct Boarding {
    pub vehicle: u16,
    pub seat: usize,
    pub into: bool,
    /// How long they have been at it.
    pub t: f32,
    walk: Vec<Vec3>,
    walking: f32,
    way: Vec<Hold>,
    climbing: f32,
}

/// Where that has got them.
pub(crate) enum Stage {
    /// On foot: here (from the vehicle), going this way.
    Walk(Vec3, Vec3),
    /// Hands and feet; and how much of it is seat (0 stood beside it, 1 sat in it).
    Climb(Hold, f32),
    /// The last steps to wherever they really are by now: this much is left of the way there.
    Off(Vec3, f32),
}

fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

/// Standing at `at`, hands down.
fn stand(at: Vec3, yaw: f32) -> Hold {
    let turn = Quat::from_rotation_y(yaw);
    let hold = |x: f32, y: f32, z: f32| at + turn * v(x, y, z);
    Hold { secs: 0.0, step: 0, hips: hold(0.0, TALL, 0.0), yaw, lean: 0.0, feet: [hold(-0.13, 0.0, -0.05), hold(0.13, 0.0, 0.07)], hands: [hold(-0.34, 0.92, -0.2), hold(0.34, 0.92, -0.2)] }
}

const IN: f32 = -PI * 0.5;

/// Up the left side by its footholds (`[x, y]`, the last one its roof or sill), facing it, then
/// feet first into a hole of this radius in the roof, turning to face `yaw`.
fn climb(z: f32, out: f32, footholds: &[[f32; 2]], hole: Vec3, wide: f32, yaw: f32) -> Vec<Hold> {
    let mut way = vec![stand(v(out, 0.0, z), IN)];
    let mut under = [out, 0.0];
    let top = hole.y;
    let mut feet = way[0].feet;
    for (i, step) in footholds.iter().enumerate() {
        let foot = i % 2;
        let last = i + 1 == footholds.len();
        let along = |side: usize, by: f32| z + (side as f32 * 2.0 - 1.0) * by;
        feet[foot] = v(step[0], step[1], along(foot, 0.13));
        let hips = v((step[0] - 0.3).max(under[0] - 0.05), under[1] + STRIDE - 0.04, z);
        // Hands on the highest thing in reach, never lower than the hips.
        let grip = footholds[i..].iter().rev().find(|h| h[1] < hips.y + 0.95).unwrap_or(step);
        let grip = if last || grip[1] < hips.y - 0.1 { [(step[0] + 0.45).min(hole.x - wide), top] } else { [grip[0], grip[1]] };
        let hands = [0, 1].map(|side| v(grip[0] + 0.04, grip[1].max(hips.y - 0.05) + 0.03, along(side, 0.24)));
        way.push(Hold { step: 0, secs: 0.29, hips, yaw: IN, lean: 0.3 + 0.12 * f32::from(u8::from(last)), feet, hands });
        under = *step;
    }
    // Up on the roof with both feet, bent over the way in, if there is any roof to cross.
    let mut foot = footholds.len() % 2;
    while hole.x - wide - under[0] > 0.25 {
        let x = (under[0] + 0.62).min(hole.x - wide - 0.04);
        let z = z.lerp(hole.z, 0.7);
        feet[foot] = v(x, top, z + (foot as f32 * 2.0 - 1.0) * 0.14);
        let hands = [-0.3, 0.3].map(|side| v((x + 0.25).min(hole.x - wide), top + 0.12, z + side));
        way.push(Hold { step: 0, secs: 0.26 + 0.13 * under[1].max(0.0).mul_add(-1.0, top).min(1.2), hips: v((under[0] + x) * 0.5 + 0.05, top + 0.68, z), yaw: IN * 0.85 + yaw * 0.15, lean: 0.65, feet, hands });
        under = [x, top];
        foot = 1 - foot;
    }
    // Over the hole, legs in, then down with the hands on its rim.
    let turn = Quat::from_rotation_y((IN + yaw) * 0.5);
    let around = |x: f32, y: f32| hole + turn * v(x, y, 0.0);
    way.push(Hold { step: 0, secs: 0.42, hips: hole + turn * v(0.0, 0.42, 0.12), yaw: (IN + yaw) * 0.5, lean: 0.25, feet: [around(-0.1, -0.22), around(0.1, -0.18)], hands: [around(-wide, 0.1), around(wide, 0.1)] });
    let turn = Quat::from_rotation_y(yaw);
    let around = |x: f32, y: f32, z: f32| hole + turn * v(x, y, z);
    way.push(Hold { step: 0, secs: 0.3, hips: around(0.0, -0.3, 0.0), yaw, lean: 0.05, feet: [around(-0.1, -1.1, -0.05), around(0.1, -1.1, -0.05)], hands: [around(-wide, 0.04, 0.0), around(wide, 0.04, 0.0)] });
    way.push(Hold { step: 0, secs: 0.24, hips: around(0.0, -1.0, 0.0), yaw, lean: 0.0, feet: [around(-0.1, -1.7, -0.2), around(0.1, -1.7, -0.2)], hands: [around(-0.2, -0.3, -0.2), around(0.2, -0.3, -0.2)] });
    way
}

/// Turned round beside a bench or a doorway's edge on the left, and sat back onto it.
fn perch(at: Vec3) -> Vec<Hold> {
    let out = PI * 0.5;
    let start = stand(v(at.x - 0.42, 0.0, at.z), out);
    // (Facing out the left hand is towards the tail.)
    let back = [v(at.x - 0.02, at.y + 0.42, at.z + 0.3), v(at.x - 0.02, at.y + 0.42, at.z - 0.3)];
    let lift = (at.y + 0.44).max(TALL - 0.12);
    vec![start, Hold { secs: 0.26, hips: v(at.x - 0.24, lift, at.z), lean: 0.42, hands: back, ..start }, Hold { secs: 0.2, hips: v(at.x - 0.08, lift.max(at.y + 0.5), at.z), lean: 0.3, hands: back, feet: start.feet.map(|f| f + v(-0.05, (at.y * 0.6).max(0.05), 0.0)), ..start }]
}

/// The way into a seat from its left side, up to the moment before sitting in it. `ring`: how
/// far the turret is turned from ahead (for hatches on it).
fn way(kind: Kind, seat: usize, side: f32, ring: f32) -> Vec<Hold> {
    let spec = &kind.spec().seats[seat];
    let at = spec.at * v(-side, 1.0, 1.0);
    // A hatch on the turret, wherever that is turned (all of it as seen from the left).
    let hatch = |x: f32, y: f32, z: f32| {
        let p = Quat::from_rotation_y(ring) * v(x, y, z) + kind.spec().seats[kind.spec().turret].pivot.with_y(0.0);
        p * v(-side, 1.0, 1.0)
    };
    match (kind, seat) {
        // The gunner of a jeep: a foot on the tyre, over the side of the bed.
        (Kind::Jeep, 1) => {
            let rail = [v(-0.73, 1.03, 1.3), v(-0.73, 1.03, 1.85)];
            let start = stand(v(-1.35, 0.0, 1.55), IN);
            vec![
                start,
                Hold { secs: 0.26, hips: v(-1.18, 0.94, 1.52), lean: 0.25, feet: [v(-0.98, 0.77, 1.34), start.feet[1]], hands: rail, ..start },
                Hold { secs: 0.3, hips: v(-0.92, 1.56, 1.52), lean: 0.6, feet: [v(-0.94, 0.77, 1.34), v(-0.74, 1.04, 1.72)], hands: rail, ..start },
                Hold { secs: 0.28, hips: v(-0.36, 1.62, 1.6), yaw: -0.9, lean: 0.2, feet: [v(-0.62, 1.12, 1.5), v(-0.08, 0.72, 1.68)], hands: [v(-0.06, 1.85, 1.0), v(0.1, 1.8, 1.2)], ..start },
            ]
        }
        // Over the low side: inside foot first, hands on the windscreen's strut and the bar.
        (Kind::Jeep, _) => {
            let (strut, bar) = (v(-0.69, 1.4, -0.56), v(-0.67, 1.3, 0.44));
            let start = stand(v(-1.26, 0.0, -0.06), -0.45);
            vec![
                start,
                Hold { secs: 0.26, hips: v(-1.04, 0.92, -0.04), yaw: -0.3, lean: 0.12, feet: [v(-1.18, 0.0, 0.0), v(-0.76, 0.76, -0.3)], hands: [strut, bar], ..start },
                Hold { secs: 0.26, hips: v(-0.72, 1.14, 0.0), yaw: -0.2, lean: 0.32, feet: [v(-1.02, 0.42, 0.1), v(-0.34, 0.56, -0.42)], hands: [strut, bar], ..start },
                Hold { secs: 0.26, hips: v(-0.46, 1.0, 0.0), yaw: -0.05, lean: 0.16, feet: [v(-0.76, 0.86, -0.34), v(-0.3, 0.56, -0.58)], hands: [strut, v(-0.2, 0.98, 0.3)], ..start },
            ]
        }
        (Kind::Tank, _) => {
            let hole = if seat == 0 { hatch(-0.45, 2.44, 0.35) } else { hatch(0.45, 2.57, 0.4) };
            climb(0.3, -2.05, &[[-1.7, 0.62], [-1.42, 1.43], [-0.86, 2.42]], hole, 0.3, 0.0)
        }
        (Kind::Carrier, 0) => climb(-0.98, -1.95, &[[-1.52, 0.78], [-1.4, 1.32], [-1.0, 2.02]], v(at.x.signum() * 0.58, 2.04, -0.98), 0.3, 0.0),
        (Kind::Carrier, 1) => climb(0.3, -1.95, &[[-1.52, 0.78], [-1.4, 1.32], [-1.0, 2.03], [-0.4, 2.7]], hatch(0.16, 2.72, 0.2), 0.28, 0.0),
        // Up the ramp, head down.
        (Kind::Carrier, _) => {
            let x = at.x * 0.45;
            let start = stand(v(x, 0.0, 4.75), 0.0);
            let step = |secs: f32, y: f32, z: f32, lean: f32, feet: [Vec3; 2]| Hold { step: 0, secs, hips: v(x, y, z), yaw: 0.0, lean, feet, hands: [v(x - 0.34, y - 0.02, z - 0.5), v(x + 0.34, y + 0.1, z - 0.42)] };
            let foot = |side: f32, y: f32, z: f32| v(x + side * 0.12, y, z);
            vec![
                start,
                step(0.24, 0.94, 4.4, 0.25, [foot(-1.0, 0.24, 4.15), foot(1.0, 0.0, 4.72)]),
                step(0.24, 1.08, 3.85, 0.45, [foot(-1.0, 0.24, 4.15), foot(1.0, 0.5, 3.5)]),
                step(0.24, 1.18, 3.35, 0.85, [foot(-1.0, 0.71, 2.95), foot(1.0, 0.5, 3.5)]),
                step(0.24, 1.18, 2.8, 0.95, [foot(-1.0, 0.71, 2.95), foot(1.0, 0.71, 2.5)]),
                Hold { yaw: at.x.signum() * PI * 0.5, ..step(0.3, 1.12, 2.52, 0.6, [v(x - 0.1, 0.71, 2.6), v(x + 0.1, 0.71, 2.45)]) },
            ]
        }
        // Over the gun pod, by the frames of the doorway.
        (Kind::Scout, 0 | 1) => {
            let start = stand(v(-1.45, 0.0, -0.74), IN);
            let (front, top) = (v(-0.62, 1.36, -0.96), v(-0.6, 1.96, -0.3));
            vec![
                start,
                Hold { secs: 0.28, hips: v(-1.24, 0.93, -0.74), lean: 0.2, feet: [v(-0.97, 0.56, -0.86), start.feet[1]], hands: [front, v(-0.66, 1.3, -0.4)], ..start },
                Hold { secs: 0.3, hips: v(-0.94, 1.36, -0.74), lean: 0.42, feet: [v(-0.97, 0.56, -0.84), v(-0.5, 0.57, -0.52)], hands: [front, top], ..start },
                Hold { secs: 0.28, hips: v(-0.5, 1.22, -0.68), yaw: -0.7, lean: 0.34, feet: [v(-0.78, 0.74, -0.98), v(-0.3, 0.57, -0.95)], hands: [front, top], ..start },
            ]
        }
        (Kind::Scout, _) | (Kind::Transport, 3..=6) => perch(at),
        // Into the cabin by its big door, a hand on the gun's bracket.
        (Kind::Transport, 1 | 2) => {
            let start = stand(v(-1.95, 0.0, -0.5), IN);
            let (arm, rope) = (v(-1.32, 1.42, -1.0), v(-1.1, 2.12, 0.1));
            vec![
                start,
                Hold { secs: 0.28, hips: v(-1.6, 0.94, -0.5), lean: 0.25, feet: [start.feet[0], v(-1.16, 0.73, -0.34)], hands: [arm, v(-1.22, 1.3, -0.1)], ..start },
                Hold { secs: 0.3, hips: v(-1.12, 1.5, -0.5), lean: 0.5, feet: [v(-1.3, 0.5, -0.66), v(-1.0, 0.73, -0.34)], hands: [arm, rope], ..start },
                Hold { secs: 0.28, hips: v(-0.78, 1.6, -0.75), yaw: -0.4, lean: 0.25, feet: [v(-0.86, 0.75, -0.95), v(-0.66, 0.75, -0.55)], hands: [arm, rope], ..start },
            ]
        }
        // The cockpit's own door, up a step.
        (Kind::Transport, _) => {
            let start = stand(v(-1.95, 0.0, -2.36), IN);
            let (door, post) = (v(-1.22, 1.6, -2.86), v(-1.16, 1.7, -2.0));
            vec![
                start,
                Hold { secs: 0.28, hips: v(-1.66, 0.94, -2.4), lean: 0.2, feet: [v(-1.34, 0.64, -2.5), start.feet[1]], hands: [door, post], ..start },
                Hold { secs: 0.3, hips: v(-1.26, 1.45, -2.42), lean: 0.5, feet: [v(-1.34, 0.64, -2.5), v(-0.9, 0.9, -2.3)], hands: [door, post], ..start },
                Hold { secs: 0.28, hips: v(-0.8, 1.42, -2.45), yaw: -0.7, lean: 0.3, feet: [v(-0.9, 1.0, -2.7), v(-0.6, 0.9, -2.6)], hands: [v(-0.95, 1.7, -2.8), v(-0.5, 1.4, -2.9)], ..start },
                Hold { secs: 0.26, hips: v(-0.5, 1.28, -2.42), yaw: 0.0, lean: 0.05, feet: [v(-0.62, 0.88, -2.95), v(-0.38, 0.88, -2.95)], hands: [v(-0.7, 1.4, -2.8), v(-0.4, 1.4, -2.85)], ..start },
            ]
        }
        (Kind::Gunship, 0) => climb(-0.2, -1.35, &[[-0.66, 0.7], [-0.62, 1.28], [-0.44, 1.92]], v(0.0, 1.92, -0.12), 0.34, 0.0),
        (Kind::Gunship, _) => climb(-1.5, -1.3, &[[-0.6, 0.62], [-0.44, 1.52]], v(0.0, 1.52, -1.45), 0.34, 0.0),
        (Kind::Jet, _) => climb(-2.72, -1.35, &[[-0.62, 0.46], [-0.6, 0.98], [-0.36, 1.62]], v(0.0, 1.62, -2.6), 0.3, 0.0),
        // Guns on the ground: you just step up to them.
        (Kind::Nest | Kind::FieldGun, _) => Vec::new(),
    }
}

/// Everything about one of these as seen from the other side.
fn mirror(h: Hold) -> Hold {
    let flip = |p: Vec3| p * v(-1.0, 1.0, 1.0);
    Hold { hips: flip(h.hips), yaw: -h.yaw, feet: [flip(h.feet[1]), flip(h.feet[0])], hands: [flip(h.hands[1]), flip(h.hands[0])], ..h }
}

/// On foot from `a` to `b` without going through a box this big.
fn around(half: Vec3, a: Vec3, b: Vec3) -> Vec<Vec3> {
    let inside = |p: Vec3| p.x.abs() < half.x + 0.2 && p.z.abs() < half.z + 0.2;
    let clear = |a: Vec3, b: Vec3| (1..12).all(|i| !inside(a.lerp(b, i as f32 / 12.0)));
    if clear(a, b) {
        return vec![a, b];
    }
    let corner = |x: f32, z: f32| v(x * (half.x + 0.45), 0.0, z * (half.z + 0.45));
    let mut best = (f32::MAX, vec![a, b]);
    let corners = [corner(-1.0, -1.0), corner(1.0, -1.0), corner(1.0, 1.0), corner(-1.0, 1.0)];
    let long = |path: &[Vec3]| path.windows(2).map(|p| p[0].distance(p[1])).sum::<f32>();
    for i in 0..4 {
        for path in [vec![a, corners[i], b], vec![a, corners[i], corners[(i + 1) % 4], b], vec![a, corners[(i + 1) % 4], corners[i], b]] {
            let far = long(&path);
            // (Its ends may be right against the side: only what lies between has to be clear.)
            if far < best.0 && path[1..].windows(2).all(|p| clear(p[0], p[1])) && (inside(a) || clear(a, path[1])) {
                best = (far, path);
            }
        }
    }
    best.1
}

fn ease(k: f32) -> f32 {
    let k = k.clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}

impl Boarding {
    /// `feet`: where they stand (or will), from the vehicle; `ring`: how far its turret is turned.
    pub fn new(vehicle: u16, kind: Kind, seat: usize, ring: f32, feet: Vec3, into: bool) -> Self {
        let spec = kind.spec();
        let own = if spec.seats[seat].at.x > 0.0 { 1.0 } else { -1.0 };
        // Some seats are got into from either side, whichever is nearer.
        let either = matches!((kind, seat), (Kind::Tank | Kind::Gunship | Kind::Jet, _) | (Kind::Carrier, 0 | 1) | (Kind::Jeep, 1));
        let side = if either && feet.x.abs() > spec.half.x * 0.7 { feet.x.signum() } else { own };
        let mut way = way(kind, seat, side, ring);
        if side > 0.0 {
            way.iter_mut().for_each(|h| *h = mirror(*h));
        }
        if !spec.seats[seat].shut && !way.is_empty() {
            way.push(seated(kind, seat, *way.last().expect("not empty")));
        }
        let beside = way.first().map_or(spec.seats[seat].at, |h| h.hips.with_y(0.0));
        let walk = if into { around(spec.half, feet.with_y(0.0), beside) } else { Vec::new() };
        let far: f32 = walk.windows(2).map(|p| p[0].distance(p[1])).sum();
        // The last stretch before the climb begins is short; right round it takes a run.
        let walking = if into { (far / 4.6).min(0.35 + far / 9.0) } else { 0.3 };
        let climbing = way.iter().map(|h| h.secs).sum::<f32>() / if into { 1.0 } else { 1.25 };
        Self { vehicle, seat, into, t: 0.0, walk, walking, way, climbing }
    }

    /// The hatch comes open before anyone comes out of it.
    fn wait(&self, shut: bool) -> f32 {
        if !self.into && shut { 0.22 } else { 0.0 }
    }

    pub fn secs(&self, shut: bool) -> f32 {
        self.wait(shut) + self.walking + self.climbing
    }

    /// Which side of it they climb: -1 left, 1 right.
    pub fn side(&self) -> f32 {
        self.way.first().map_or(-1.0, |h| if h.hips.x > 0.0 { 1.0 } else { -1.0 })
    }

    /// Does its hatch (its canopy, its ramp) have to be open now?
    pub fn open(&self, shut: bool) -> bool {
        if self.into { self.t > self.walking - 0.3 && self.t < self.secs(shut) - 0.1 } else { self.t < self.wait(shut) + self.climbing - 0.3 }
    }

    pub fn stage(&self, shut: bool) -> Stage {
        let Self { t, walking, climbing, .. } = *self;
        if self.into {
            if t < walking {
                let far: f32 = self.walk.windows(2).map(|p| p[0].distance(p[1])).sum();
                let mut left = far * (t / walking);
                for p in self.walk.windows(2) {
                    let long = p[0].distance(p[1]);
                    if left <= long {
                        let way = (p[1] - p[0]).normalize_or_zero();
                        return Stage::Walk(p[0] + way * left, way * (far / walking));
                    }
                    left -= long;
                }
                return Stage::Walk(*self.walk.last().expect("it has ends"), Vec3::ZERO);
            }
            return if self.way.is_empty() { Stage::Off(Vec3::ZERO, 0.0) } else { Stage::Climb(self.at((t - walking).min(climbing)), ease((t - walking) / climbing.max(0.01))) };
        }
        let t = (t - self.wait(shut)).max(0.0);
        if t < climbing {
            let left = climbing - t;
            return Stage::Climb(self.at(left * 1.25), ease(left / climbing));
        }
        let beside = self.way.first().map_or(Vec3::ZERO, |h| h.hips.with_y(0.0));
        let left = if self.way.is_empty() { 0.0 } else { 1.0 - ease((t - climbing) / walking) };
        Stage::Off(beside, left)
    }

    /// The moment `t` seconds up the way in.
    fn at(&self, mut t: f32) -> Hold {
        let way = &self.way;
        let mut i = 1;
        while i + 1 < way.len() && t > way[i].secs {
            t -= way[i].secs;
            i += 1;
        }
        let (a, b) = (way[i - 1], way[i.min(way.len() - 1)]);
        let k = (t / b.secs.max(0.01)).clamp(0.0, 1.0);
        // The hips never stop on the way, so neither does the body.
        let (before, after) = (way[i.saturating_sub(2)].hips, way[(i + 1).min(way.len() - 1)].hips);
        let (m0, m1) = ((b.hips - before) * 0.5, (after - a.hips) * 0.5);
        let (k2, k3) = (k * k, k * k * k);
        let hips = a.hips * (2.0 * k3 - 3.0 * k2 + 1.0) + m0 * (k3 - 2.0 * k2 + k) + b.hips * (3.0 * k2 - 2.0 * k3) + m1 * (k3 - k2);
        // One after the other: hands before feet, and what holds on stays where it is.
        let reach = |from: Vec3, to: Vec3, start: f32, end: f32, lift: f32| {
            let k = ease((k - start) / (end - start));
            from.lerp(to, k) + Vec3::Y * (k * PI).sin() * (from.distance(to) * lift).min(0.2)
        };
        // (The foot with the furthest to go sets off first; the other one carries.)
        let first = usize::from(a.feet[1].distance(b.feet[1]) > a.feet[0].distance(b.feet[0]));
        let feet = [0, 1].map(|i| if i == first { reach(a.feet[i], b.feet[i], 0.0, 0.8, 0.35) } else { reach(a.feet[i], b.feet[i], 0.2, 1.0, 0.35) });
        let hands = [reach(a.hands[0], b.hands[0], 0.0, 0.7, 0.2), reach(a.hands[1], b.hands[1], 0.15, 0.85, 0.2)];
        let round = (b.yaw - a.yaw + PI).rem_euclid(TAU) - PI;
        Hold { secs: 0.0, step: i, hips, yaw: a.yaw + round * ease(k), lean: a.lean + (b.lean - a.lean) * ease(k), feet, hands }
    }
}

/// Sat (or stood at the gun): about how the crew's own pose has them, to come to rest in.
fn seated(kind: Kind, seat: usize, last: Hold) -> Hold {
    let spec = &kind.spec().seats[seat];
    let facing = aircraft::facing(kind, seat);
    let yaw = facing.to_euler(EulerRot::YXZ).0;
    let sat = |x: f32, y: f32, z: f32| spec.at + facing * v(x, y, z);
    if sits(kind, seat) {
        Hold { step: 0, secs: 0.26, hips: sat(SAT.x, SAT.y, SAT.z), yaw, lean: 0.05, feet: [sat(-0.14, -0.05, -0.46), sat(0.14, -0.05, -0.46)], hands: [sat(-0.24, 0.72, -0.42), sat(0.24, 0.72, -0.42)] }
    } else {
        Hold { step: 0, secs: 0.26, hips: sat(0.0, TALL, 0.0), yaw, lean: 0.2, feet: [sat(-0.13, 0.0, -0.05), sat(0.13, 0.0, 0.07)], hands: last.hands }
    }
}

/// Hips of somebody sitting, from their feet.
pub(crate) const SAT: Vec3 = Vec3::new(0.0, 0.44, 0.06);
pub(crate) const STOOD: Vec3 = Vec3::new(0.0, TALL, 0.0);

/// Is this seat one to sit in (or on)?
pub(crate) fn sits(kind: Kind, seat: usize) -> bool {
    matches!((kind, seat), (Kind::Jeep, 0 | 2) | (Kind::Scout, _) | (Kind::Transport, 3..=6))
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: [Kind; 9] = [Kind::Jeep, Kind::Tank, Kind::Carrier, Kind::Nest, Kind::FieldGun, Kind::Scout, Kind::Gunship, Kind::Transport, Kind::Jet];

    fn every(mut look: impl FnMut(Kind, usize, bool, &Boarding)) {
        for kind in ALL {
            for seat in 0..kind.spec().seats.len() {
                for into in [true, false] {
                    for feet in [v(-kind.spec().half.x - 0.9, 0.0, 0.4), v(kind.spec().half.x + 0.9, 0.0, -0.6), v(0.3, 0.0, kind.spec().half.z + 1.0)] {
                        look(kind, seat, kind.spec().seats[seat].shut, &Boarding::new(1, kind, seat, 0.7, feet, into));
                    }
                }
            }
        }
    }

    /// Quick enough to watch, and never a jump: not the hips, not a hand, not a foot.
    #[test]
    fn everyone_climbs_in_smoothly() {
        every(|kind, seat, shut, b| {
            assert!(b.secs(shut) < 3.4, "{kind:?} {seat}: {:.1} s", b.secs(shut));
            let mut b = b.clone();
            let mut last: Option<[Vec3; 5]> = None;
            while b.t < b.secs(shut) {
                let now = match b.stage(shut) {
                    Stage::Climb(h, _) => Some([h.hips, h.feet[0], h.feet[1], h.hands[0], h.hands[1]]),
                    _ => None,
                };
                if let (Some(a), Some(c)) = (last, now) {
                    for i in 0..5 {
                        assert!(a[i].distance(c[i]) < 20.0 / 120.0, "{kind:?} {seat} into {}: part {i} jumps {:.2} m at {:.2} s ({:?})", b.into, a[i].distance(c[i]), b.t, b.way.iter().map(|h| h.feet).collect::<Vec<_>>());
                    }
                }
                last = now;
                b.t += 1.0 / 120.0;
            }
        });
    }

    /// Legs and arms are never asked to stretch much further than they go.
    #[test]
    fn holds_are_within_reach() {
        every(|kind, seat, shut, b| {
            let mut b = b.clone();
            while b.t < b.secs(shut) {
                if let Stage::Climb(h, _) = b.stage(shut) {
                    for i in 0..2 {
                        let leg = h.hips.distance(h.feet[i]);
                        let arm = (h.hips + Vec3::Y * 0.5).distance(h.hands[i]);
                        assert!(leg < 1.12 && arm < 1.32, "{kind:?} {seat} at {:.2}: leg {i} {leg:.2}, arm {arm:.2} ({h:?})", b.t);
                    }
                }
                b.t += 0.03;
            }
        });
    }

    /// Nobody walks through the vehicle to get to its other side.
    #[test]
    fn they_walk_round_it() {
        let half = Kind::Tank.spec().half;
        let path = around(half, v(-2.4, 0.0, 0.0), v(2.4, 0.0, 0.5));
        assert!(path.len() == 4, "{path:?}");
        assert!(around(half, v(-2.4, 0.0, 1.0), v(-2.1, 0.0, 0.0)).len() == 2);
    }
}
