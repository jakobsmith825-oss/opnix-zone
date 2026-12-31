//! How everybody holds themself who sits in something, gets into it or out of it. There is one pose for each
//! moment, worked out from what the rules say: friends see it from outside, and whoever it is looks out
//! of its eyes and sees its hands on the wheel. Hands, feet and hips are put where they belong with
//! [`rig::reach`]; nothing here guesses an arm.

use super::vehicles::{self, PEDALS, TREAD};
use crate::{
    data::{bodies::{Body, Stance, man::*}, cabins::{Board, CUSHION, Door, Hinge, Place, Space, Way}, rig::{self, Limb}},
    sim::chunk::CarKind,
};
use glam::{EulerRot, Quat, Vec2, Vec3};
use std::f32::consts::{PI, TAU};

/// Metres from where a body stands up to where its hips turn.
const HIPS_UP: f32 = 0.94;
/// Metres its soles are over what it stands on, as [`rig::SOLE`] has them.
const SOLE_UP: f32 = 0.012;
/// Where the eyes are from where the head turns.
const EYES: Vec3 = Vec3::new(0.0, 0.155, -0.125);
/// How large a gun is that somebody holds.
pub const GUN_SIZE: f32 = 0.9;

/// What somebody holds: where on it the rear sight is and which way that looks, and where the other hand goes.
#[derive(Clone, Copy, Debug)]
pub struct Held { pub rear: Vec3, pub sees: Vec3, pub fore: Vec3 }

/// Everything a pose follows from.
#[derive(Clone, Copy, Debug, Default)]
pub struct How {
    /// What the car does: how its wheel is turned, what is trodden on, and how everybody in it is thrown
    /// about, in radians forward and to the right.
    pub steer: f32,
    pub gas: f32,
    pub brake: f32,
    pub sway: Vec2,
    /// Where they look: to the left of straight ahead, and up.
    pub look: Vec2,
    /// How far they have brought up what they hold.
    pub raise: f32,
    pub held: Option<Held>,
    pub board: Option<Board>,
}

/// Somebody in a car, as the car sees them.
#[derive(Clone, Copy, Debug)]
pub struct Rides {
    /// Where the body is put, and how it is turned.
    pub at: Vec3,
    pub turn: Quat,
    pub stance: Stance,
    /// Where they look out from.
    pub eyes: Vec3,
    /// Where what they hold is.
    pub gun: Option<(Vec3, Quat)>,
}

/// One moment of a movement: where everything is, as the car sees it. What is turned is given in radians round
/// X, Y and Z: forward is less than nothing, to the left more. Joints are told which way to point as the body
/// sees it.
#[derive(Clone, Copy, Debug, Default)]
struct Frame([Vec3; Self::N]);

/// What each of them is; of those there are two of, the left one comes first.
const HIP: usize = 0;
const TURN: usize = 1;
const BACK: usize = 2;
const FEET: usize = 3;
const HANDS: usize = 5;
const KNEES: usize = 7;
const ELBOWS: usize = 9;

/// Left and right.
const SIDES: [f32; 2] = [-1.0, 1.0];
fn v(x: f32, y: f32, z: f32) -> Vec3 { Vec3::new(x, y, z) }
fn turned(e: Vec3) -> Quat { Quat::from_euler(EulerRot::YXZ, e.y, e.x, e.z) }
fn smooth(k: f32) -> f32 { let k = k.clamp(0.0, 1.0); k * k * (3.0 - 2.0 * k) }
/// The same angle, given so that it is less than half a turn from `to`.
fn near(yaw: f32, to: f32) -> f32 { to + (yaw - to + PI).rem_euclid(TAU) - PI }

impl Frame {
    const N: usize = 11;

    /// The same with one thing somewhere else.
    fn with(mut self, what: usize, at: Vec3) -> Self { self.0[what] = at; self }
    fn both(self, what: usize, at: [Vec3; 2]) -> Self { self.with(what, at[0]).with(what + 1, at[1]) }

    /// Somebody who stands there, looking that way.
    fn stands(at: Vec3, yaw: f32) -> Self {
        let q = Quat::from_rotation_y(yaw);
        let to = |p: Vec3| at + q * p;
        Self::default().with(HIP, to(Vec3::Y * (HIPS_UP - SOLE_UP))).with(TURN, Vec3::Y * yaw)
            .both(FEET, SIDES.map(|s| to(v(0.115 * s, SOLE_UP, 0.0)))).both(HANDS, SIDES.map(|s| to(v(0.33 * s, 0.91, -0.08))))
            .both(KNEES, SIDES.map(|s| v(0.05 * s, 0.0, -1.0))).both(ELBOWS, SIDES.map(|s| v(0.25 * s, -0.2, 1.0)))
    }

    /// Half of one and half of another.
    fn between(&self, o: &Frame) -> Frame {
        let mut f = *self;
        for (a, b) in f.0.iter_mut().zip(&o.0) { *a = a.lerp(*b, 0.5) }
        f
    }

    /// The body that is held like that, and looks there.
    fn takes(&self, body: &Body, look: Vec2) -> Rides {
        let f = &self.0;
        let yaw = Quat::from_rotation_y(f[TURN].y);
        let at = f[HIP] - Vec3::Y * HIPS_UP * body.size;
        let mut s = Stance::default();
        s.turns[HIPS] = Quat::from_euler(EulerRot::YXZ, 0.0, f[TURN].x, f[TURN].z);
        s.turns[CHEST] = turned(f[BACK]);
        // The head looks where they look, as far as a neck lets it, and stays upright.
        let over = yaw * s.turns[HIPS] * s.turns[CHEST];
        let ahead = over * Vec3::NEG_Z;
        let mine = (-ahead.x).atan2(-ahead.z);
        s.turns[HEAD] = over.inverse() * Quat::from_euler(EulerRot::YXZ, mine + (near(look.x, mine) - mine).clamp(-NECK_TURNS, NECK_TURNS), (look.y * 0.8).clamp(-0.6, 0.6), 0.0);
        let own = |p: Vec3| yaw.inverse() * (p - at);
        for (i, l) in Limb::FEET.into_iter().enumerate() { rig::reach(body, &mut s, l, own(f[FEET + i]), f[KNEES + i]); }
        for (i, l) in Limb::HANDS.into_iter().enumerate() { rig::reach(body, &mut s, l, own(f[HANDS + i]), f[ELBOWS + i]); }
        let head = body.place(&s)[HEAD];
        Rides { at, turn: yaw, stance: s, eyes: at + yaw * (head.0 + head.1 * EYES * body.size), gun: None }
    }
}
/// Radians a head turns on its shoulders.
const NECK_TURNS: f32 = 1.35;

/// Where everything is at `k`, of moments that each have their time. It goes through all of them without
/// stopping at any and without ever swinging past one.
fn along(keys: &[(f32, Frame)], k: f32) -> Frame {
    let last = keys.len() - 1;
    let i = keys.iter().rposition(|p| p.0 <= k).unwrap_or(0).min(last.max(1) - 1);
    let (a, b) = (&keys[i], &keys[(i + 1).min(last)]);
    let long = (b.0 - a.0).max(1e-4);
    let t = ((k - a.0) / long).clamp(0.0, 1.0);
    let slope = |j: usize, n: usize| -> Vec3 {
        if j == 0 || j == last { return Vec3::ZERO }
        let (p, q, r) = (&keys[j - 1], &keys[j], &keys[j + 1]);
        let (d, e) = ((q.1.0[n] - p.1.0[n]) / (q.0 - p.0).max(1e-4), (r.1.0[n] - q.1.0[n]) / (r.0 - q.0).max(1e-4));
        // Where it turns round it stands still for a moment; otherwise it goes on evenly.
        let one = |d: f32, e: f32| if d * e <= 0.0 { 0.0 } else { 2.0 * d * e / (d + e) };
        v(one(d.x, e.x), one(d.y, e.y), one(d.z, e.z))
    };
    let (t2, t3) = (t * t, t * t * t);
    let mut f = Frame::default();
    for n in 0..Frame::N {
        f.0[n] = a.1.0[n] * (2.0 * t3 - 3.0 * t2 + 1.0) + slope(i, n) * long * (t3 - 2.0 * t2 + t) + b.1.0[n] * (3.0 * t2 - 2.0 * t3) + slope((i + 1).min(last), n) * long * (t3 - t2);
    }
    f
}

// ---- Sitting ----

/// Where somebody sits in it and what their hands and feet do there.
fn sits(kind: CarKind, seat: u8, how: &How) -> Frame {
    let p = kind.place(seat);
    let q = Quat::from_rotation_y(p.faces);
    let to = |o: Vec3| p.hips + q * o;
    let sole = p.floor - p.hips.y + SOLE_UP;
    let drives = seat == 0;
    // What throws the car about throws those in it, from the hips up, whatever way they sit.
    let sway = q.inverse() * v(how.sway.y, 0.0, -how.sway.x);
    let mut f = Frame::default().with(HIP, p.hips).with(TURN, v(p.leans, p.faces, 0.0)).with(BACK, v(sway.z, 0.0, -sway.x))
        .both(KNEES, SIDES.map(|s| v(0.10 * s, 1.0, -0.6))).both(ELBOWS, SIDES.map(|s| v(0.55 * s, -1.0, 0.30)));
    let lap = SIDES.map(|s| to(v(0.125 * s, 0.155, -0.27)));
    match p.space {
        Space::Front if drives => {
            f = f.both(FEET, feet_on_pedals(p, how)).both(HANDS, SIDES.map(|s| vehicles::grip(kind, s, how.steer))).both(ELBOWS, SIDES.map(|s| v(0.42 * s, -1.0, 0.2)));
            // The shoulders go a little with the wheel.
            f.0[BACK].y += vehicles::turned(kind, how.steer) * 0.10;
        }
        Space::Front => f = f.both(FEET, [to(v(-p.apart, sole + 0.075, -p.ahead)), to(v(p.apart, sole + 0.07, -p.ahead + 0.06))]).both(HANDS, lap),
        Space::Rear | Space::Bed => f = f.both(FEET, [to(v(-p.apart, sole, -p.ahead)), to(v(p.apart, sole, -p.ahead + 0.02))]).both(HANDS, lap),
        Space::Saddle => {
            f = f.both(FEET, SIDES.map(|s| to(v(p.apart * s, sole, -p.ahead)))).both(KNEES, SIDES.map(|s| v(0.35 * s, 0.3, -1.0)));
            // Into the bend, not out of it.
            f.0[BACK].z *= -0.6;
            if drives {
                f.0[BACK] += v(-0.04 - 0.05 * how.gas, vehicles::turned(kind, how.steer) * 0.5, 0.0);
                f = f.both(HANDS, SIDES.map(|s| vehicles::grip(kind, s, how.steer))).both(ELBOWS, SIDES.map(|s| v(0.9 * s, -0.5, 0.35)));
            } else {
                // Hands round whoever drives: on their sides, over the belt.
                let front = kind.place(0).hips;
                f = f.both(HANDS, SIDES.map(|s| front + v(0.285 * s, 0.17, 0.02))).both(ELBOWS, SIDES.map(|s| v(s, -0.5, 0.4)));
            }
        }
    }
    f
}

/// Which way a pedal goes when it is trodden on.
const TREADS: Vec3 = Vec3::new(0.0, -0.5 * TREAD, -0.85 * TREAD);
/// Radians a pedal leans away from the foot.
const PEDAL_LIES: f32 = 0.86;

/// The left foot rests on the clutch, the right one treads on the gas or the brake.
fn feet_on_pedals(p: &Place, how: &How) -> [Vec3; 2] {
    let (gas, brake) = (pedal_at(p, 2) + TREADS * how.gas, pedal_at(p, 1) + TREADS * how.brake);
    [pedal_at(p, 0), gas.lerp(brake, smooth(how.brake * 3.0))]
}
/// Where the sole of a foot is that rests on a pedal.
fn pedal_at(p: &Place, n: usize) -> Vec3 { v(p.hips.x + PEDALS[n], p.floor + 0.105, p.hips.z - p.ahead) }
/// Where a pedal is drawn and how it lies: square to the shin above it, right under the sole.
pub fn pedal(kind: CarKind, n: usize, how: &How) -> (Vec3, Quat) {
    let down = TREADS * match n { 1 => how.brake, 2 => how.gas, _ => 0.0 };
    let q = Quat::from_rotation_x(-PEDAL_LIES);
    (pedal_at(kind.place(0), n) + down + q * v(0.0, 0.03, -0.012), q)
}

/// How far to either side of straight ahead (to the left is more) somebody there can hold a gun without
/// holding it into somebody else or the wall behind.
fn field(kind: CarKind, seat: u8) -> (f32, f32) {
    let p = kind.place(seat);
    let right = match p.space { Space::Front => (-1.9, 0.12), Space::Rear => (-2.0, -0.75), Space::Bed => (-0.55, 2.6), Space::Saddle => (-2.4, 2.4) };
    if p.hips.x < 0.0 { (-right.1, -right.0) } else { right }
}

/// Where on a gun the hand is that fires it.
const GRIP: Vec3 = Vec3::new(0.0, -0.06, 0.03);
/// Metres from the eye to the rear sight.
const RELIEF: f32 = 0.30;
/// Radians the shoulders turn on the hips, and the hips on a seat.
const CHEST_TURNS: f32 = 0.75;
const HIPS_TURN: f32 = 0.55;

/// Somebody who holds a gun: upright between the knees, or up at the eye and out over the sill.
fn holds(kind: CarKind, seat: u8, mut f: Frame, how: &How, held: &Held, body: &Body) -> Rides {
    let p = kind.place(seat);
    let saddle = p.space == Space::Saddle;
    let raise = smooth(how.raise);
    // On a bike one holds on, for as long as there is nothing to aim at.
    if saddle && raise < 0.02 { return f.takes(body, how.look) }
    let (least, most) = field(kind, seat);
    let look = Vec2::new(near(how.look.x, p.faces), how.look.y.max(-0.55));
    let aim = Vec2::new(look.x.clamp(least, most), look.y);
    let own = aim.x - p.faces;
    // Off the back of the seat, and round toward where they aim: first the shoulders, then all of them.
    let round = if saddle { 0.0 } else { (own.abs() - CHEST_TURNS).clamp(0.0, HIPS_TURN).copysign(own) };
    f.0[TURN].y += round * raise;
    f.0[TURN].x *= 1.0 - 0.7 * raise;
    f.0[BACK].y += (own - round).clamp(-CHEST_TURNS, CHEST_TURNS) * raise;
    f.0[BACK].x += look.y * 0.25 * raise;
    let first = f.takes(body, look.lerp(aim, raise));
    // Over the one before them it points up.
    let over = if saddle { smooth(1.0 - own.abs() / 0.6) * 0.9 } else { 0.0 };
    let straight = Quat::from_rotation_arc(held.sees, Vec3::NEG_Z);
    let q = Quat::from_euler(EulerRot::YXZ, aim.x, aim.y + over, 0.0);
    let up = (first.eyes + q * (v(0.0, 0.0, -RELIEF) - straight * held.rear * GUN_SIZE), q * straight);
    let (side, faces) = (if p.hips.x < 0.0 { -1.0 } else { 1.0 }, Quat::from_rotation_y(p.faces));
    let rest = (p.hips + faces * v(0.055, 0.17, -0.31), faces * Quat::from_euler(EulerRot::YXZ, 0.12 * side, 1.15, 0.0));
    let gun = (rest.0.lerp(up.0, raise), rest.1.slerp(up.1, raise));
    let hands = [held.fore, GRIP].map(|o| gun.0 + gun.1 * o * GUN_SIZE);
    let hands = if saddle { [0, 1].map(|i| f.0[HANDS + i].lerp(hands[i], raise)) } else { hands };
    let r = f.both(HANDS, hands).both(ELBOWS, SIDES.map(|s| v(0.35 * s, -1.0, 0.25))).takes(body, look.lerp(aim, raise));
    Rides { gun: Some(gun), ..r }
}

// ---- In and out ----

/// Where a hand is on a door that is open so far: outside or inside of it.
fn on_door(kind: CarKind, d: &Door, open: f32, inside: bool) -> Vec3 {
    let (by, q) = d.hinge.opened(open);
    q * vehicles::handles(kind, d)[usize::from(inside)] + by
}

/// The side of a car somebody comes from: what is said of the right side, said of that one.
#[derive(Clone, Copy)]
struct Side(f32);
impl Side {
    /// So far out from the middle of the car, up, and back.
    fn to(self, out: f32, up: f32, back: f32) -> Vec3 { v(out * self.0, up, back) }
    /// Of a pair, the one nearer to the car and the one farther off, for somebody who looks ahead.
    fn pair(self, inner: Vec3, outer: Vec3) -> [Vec3; 2] {
        let (i, o) = (v(inner.x * self.0, inner.y, inner.z), v(outer.x * self.0, outer.y, outer.z));
        if self.0 < 0.0 { [o, i] } else { [i, o] }
    }
    /// Which of a pair is the outer one.
    fn outer(self) -> usize { usize::from(self.0 > 0.0) }
}

/// Through a door that is as far open as `board` has it.
fn by_door(kind: CarKind, door: u8, board: &Board, seated: Frame) -> Vec<(f32, Frame)> {
    let d = &kind.doors()[usize::from(door)];
    let p = kind.place(door);
    let s = Side(d.mid.x.signum());
    let slides = matches!(d.hinge, Hinge::Slides { .. });
    let (wall, seat, z, sill) = (d.mid.x.abs(), p.hips.x.abs(), p.hips.z, p.floor);
    let spot = Frame::stands(board.spot, near(board.yaw, s.0));
    // One hand on the handle: the one that is nearer to it.
    let mut ready = Frame::stands(kind.stands(door, s.0), s.0 * if slides { 1.35 } else { 0.8 }).with(BACK, v(-0.35, 0.0, 0.0));
    ready.0[HANDS + s.outer()] = on_door(kind, d, 0.0, false);
    // A high floor has a step before it.
    let high = sill > 0.8;
    let (step, lift) = if high { (0.56, 0.44) } else { (0.0, 0.0) };
    // Beside the open door, ducking under the roof; then in with the head and one leg, and down.
    let before = Frame::stands(Vec3::ZERO, s.0 * 0.45).with(HIP, s.to(wall + 0.34, 0.88 + lift, z + 0.10)).with(TURN, v(-0.10, s.0 * 0.40, s.0 * 0.20)).with(BACK, v(-0.35, 0.0, s.0 * 0.15))
        .both(FEET, s.pair(v(wall + if high { 0.07 } else { 0.20 }, step + SOLE_UP, z - 0.02), v(wall + 0.42, SOLE_UP + step * 0.4, z + 0.10)))
        .both(HANDS, s.pair(v(wall + 0.10, 1.05 + lift, z - 0.22), v(wall + 0.50, 1.02 + lift, z - 0.14)));
    let within = Frame::default().with(HIP, s.to(wall + 0.10, p.hips.y + 0.14, z + 0.05)).with(TURN, v(-0.12, s.0 * 0.28, s.0 * 0.50)).with(BACK, v(-0.40, 0.0, s.0 * 0.35))
        .both(FEET, s.pair(v(seat + 0.08, sill + 0.08, z - 0.42), v(wall + if high { 0.08 } else { 0.24 }, step + 0.03, z - 0.08)))
        .both(HANDS, s.pair(v(seat - 0.10, p.hips.y + 0.36, z - 0.42), v(wall + 0.20, p.hips.y + 0.36, z - 0.30)))
        .both(KNEES, s.pair(v(0.0, 1.0, -0.8), v(0.25, 0.3, -1.0))).both(ELBOWS, s.pair(v(-0.2, -1.0, 0.2), v(0.3, -1.0, 0.3)));
    let down = seated.with(HIP, seated.0[HIP] + s.to(0.07, 0.05, 0.0)).with(TURN, v(0.0, s.0 * 0.10, s.0 * 0.10)).with(BACK, v(-0.30, 0.0, 0.0))
        .both(FEET, s.pair(v(seat - 0.02, sill + 0.09, z - 0.50), v(wall - 0.06, sill + 0.20, z - 0.36)))
        .both(HANDS, s.pair(v(seat - 0.14, p.hips.y + 0.34, z - 0.36), v(wall - 0.12, p.hips.y + 0.36, z - 0.34)));
    // It is pulled shut by a strap.
    let mut shut = seated;
    if !slides { shut.0[HANDS + s.outer()] = on_door(kind, d, board.opens(kind, door), true) }
    vec![(0.0, spot), (0.10, ready), (0.30, before), (0.48, within), (0.66, down), (0.86, shut), (1.0, seated)]
}

/// Metres over the road of the step on the side of a bed.
pub const STEP_UP: f32 = 0.44;
/// A bed whose side is higher than this takes another rung to get over.
const ANOTHER_RUNG: f32 = 1.4;

/// Over the side of a bed: a foot on the step, one on the bench, down, and onto it.
fn over_side(kind: CarKind, door: u8, board: &Board, seated: Frame) -> Vec<(f32, Frame)> {
    let d = &kind.doors()[usize::from(door)];
    let p = kind.place(door);
    let s = Side(d.mid.x.signum());
    let (wall, z, top, seat, bench) = (d.mid.x.abs() + d.half.x, p.hips.z, d.mid.y + d.half.y, p.hips.x.abs(), p.hips.y - CUSHION + SOLE_UP);
    let yaw = p.faces;
    // They look inward, so that of a pair one is toward the front of the car and one toward the back.
    let pair = |front: Vec3, back: Vec3| { let (f, b) = (s.to(front.x, front.y, front.z), s.to(back.x, back.y, back.z)); if s.0 < 0.0 { [f, b] } else { [b, f] } };
    let rail = |out: f32, up: f32| pair(v(wall - out, top + 0.055 + up, z - 0.27), v(wall - out, top + 0.055 + up, z + 0.27));
    let knees = [v(0.0, 0.6, -1.0); 2];
    let spot = Frame::stands(board.spot, near(board.yaw, yaw));
    let ready = Frame::stands(kind.stands(door, s.0), yaw).both(HANDS, rail(0.02, 0.0)).with(BACK, v(-0.15, 0.0, 0.0)).both(ELBOWS, SIDES.map(|s| v(0.5 * s, -0.8, 0.5)));
    let on_step = ready.with(HIP, s.to(wall + 0.30, STEP_UP + 0.80, z)).both(FEET, pair(v(wall + 0.12, STEP_UP + SOLE_UP, z - 0.08), v(wall + 0.34, 0.24, z + 0.14))).both(KNEES, knees).with(BACK, v(-0.35, 0.0, 0.0));
    let mut keys = vec![(0.0, spot), (0.09, ready), (0.22, on_step)];
    let more = if top > ANOTHER_RUNG { 0.10 } else { 0.0 };
    if more > 0.0 { keys.push((0.32, on_step.with(HIP, s.to(wall + 0.30, STEP_UP + 1.16, z)).both(FEET, pair(v(wall + 0.13, STEP_UP + 0.06, z - 0.08), v(wall + 0.15, STEP_UP + 0.44, z + 0.14))))) }
    let astride = ready.with(HIP, s.to(wall + 0.10, top + 0.34, z)).with(BACK, v(-0.60, 0.0, 0.0)).with(TURN, v(-0.15, yaw, 0.0)).both(KNEES, knees)
        .both(FEET, pair(v(wall + 0.20, top - 0.42, z - 0.10), v(wall - 0.10, top + 0.15, z + 0.13))).both(HANDS, rail(0.0, 0.0));
    let on_bench = astride.with(HIP, s.to(seat + 0.06, bench + 0.72, z)).with(BACK, v(-0.55, 0.0, 0.0))
        .both(FEET, pair(v(wall + 0.05, top + 0.18, z - 0.13), v(seat + 0.02, bench, z + 0.12))).both(HANDS, rail(0.02, 0.10));
    let over = on_bench.with(HIP, s.to(seat - 0.20, bench + 0.62, z)).with(BACK, v(-0.35, 0.0, 0.0))
        .both(FEET, pair(v(seat - 0.40, bench + 0.10, z - 0.13), v(seat, bench, z + 0.12))).both(HANDS, pair(v(seat - 0.35, bench + 0.60, z - 0.35), v(seat - 0.35, bench + 0.60, z + 0.35)));
    let mut sinks = seated.with(HIP, seated.0[HIP] + s.to(-0.12, 0.20, 0.0)).with(BACK, v(-0.35, 0.0, 0.0)).with(TURN, v(-0.1, yaw, 0.0));
    sinks.0[FEET + usize::from(s.0 < 0.0)] += s.to(0.10, 0.12, 0.0);
    keys.extend([(0.34 + more, astride), (0.50 + more, on_bench), (0.64 + more * 0.7, over), (0.82 + more * 0.3, sinks), (1.0, seated)]);
    keys
}

/// Onto a bike: the leg on its side goes over the saddle, the other one stays.
fn astride(kind: CarKind, seat: u8, board: &Board, seated: Frame) -> Vec<(f32, Frame)> {
    let p = kind.place(seat);
    let s = Side(if board.spot.x > 0.0 { 1.0 } else { -1.0 });
    let (z, h) = (p.hips.z, p.hips.y);
    let spot = Frame::stands(board.spot, near(board.yaw, 0.0));
    // The near hand takes hold first, the other one once the leg is over.
    let far = s.pair(v(0.30, h + 0.12, z - 0.24), v(0.42, h + 0.30, z - 0.32));
    let grips = SIDES.map(|side| vehicles::grip(kind, side, 0.0));
    let first = if seat == 0 { let mut n = far; n[s.outer()] = grips[s.outer()]; n } else { far };
    let ready = Frame::stands(kind.stands(seat, s.0), 0.0).both(HANDS, first);
    let raised = ready.with(HIP, s.to(0.40, h + 0.09, z + 0.03)).with(TURN, v(-0.05, 0.0, -s.0 * 0.30)).with(BACK, v(-0.15, 0.0, -s.0 * 0.1))
        .both(FEET, s.pair(v(0.20, h + 0.02, z - 0.08), v(0.50, SOLE_UP, z + 0.02))).both(KNEES, s.pair(v(-0.1, 1.0, -0.8), v(0.1, 0.0, -1.0)));
    let over = raised.with(HIP, s.to(0.24, h + 0.10, z + 0.01)).with(TURN, v(-0.1, 0.0, -s.0 * 0.22))
        .both(FEET, s.pair(v(-0.12, h + 0.13, z - 0.08), v(0.46, SOLE_UP, z))).both(HANDS, if seat == 0 { grips } else { far });
    let sinks = seated.with(HIP, s.to(0.06, h + 0.05, z)).both(FEET, s.pair(v(-0.30, h - 0.20, z - 0.14), v(0.42, 0.05, z - 0.02)));
    vec![(0.0, spot), (0.12, ready), (0.34, raised), (0.54, over), (0.76, sinks), (1.0, seated)]
}

/// Over to the seat beside.
fn across(from: Frame, to: Frame) -> [(f32, Frame); 3] {
    let mut mid = from.between(&to);
    mid.0[HIP].y += 0.10;
    mid.0[BACK].x -= 0.35;
    for i in 0..2 { mid.0[FEET + i].y += 0.09 }
    [(0.0, from), (0.5, mid), (1.0, to)]
}

/// The part of the way in that is by the door when it is not that of their own seat.
const OVER_FIRST: f32 = 0.72;

/// Somebody in that seat, or on the way to it.
pub fn pose(body: &Body, kind: CarKind, seat: u8, how: &How) -> Rides {
    let Some(board) = how.board.filter(|b| b.k < 1.0) else {
        let f = sits(kind, seat, how);
        if seat != 0 && let Some(h) = &how.held { return holds(kind, seat, f, how, h, body) }
        return f.takes(body, how.look);
    };
    // Whoever is on the way holds nothing but the car.
    let quiet = How { sway: how.sway * board.k * board.k, ..*how };
    let seated = sits(kind, seat, &quiet);
    let door = match board.way {
        Way::Across(from) => return along(&across(sits(kind, from, &quiet), seated), smooth(board.k)).takes(body, how.look),
        Way::Door(door) => door,
    };
    let by = if door == seat { seated } else { sits(kind, door, &quiet) };
    let mut keys = match kind.place(door).space { Space::Bed => over_side(kind, door, &board, by), Space::Saddle => astride(kind, door, &board, by), _ => by_door(kind, door, &board, by) };
    // By the door beside: in there, and then over.
    if door != seat {
        for k in &mut keys { k.0 *= OVER_FIRST }
        keys.extend(across(by, seated).into_iter().skip(1).map(|(k, f)| (OVER_FIRST + k * (1.0 - OVER_FIRST), f)));
    }
    // The first of them is where they stood; the steps to the second are as long as they are.
    let walks = board.takes(kind).0;
    for k in keys.iter_mut().skip(1) { k.0 = walks + k.0 * (1.0 - walks) }
    along(&keys, board.k).takes(body, how.look)
}

/// The body of somebody who sits in something: what they carry on their back is off, and under a roof what
/// stands up from their head is folded.
pub fn seated(body: &Body) -> Body {
    let mut b = body.clone();
    b.limbs[CHEST].model.parts.retain(|p| p.pos.z < BACK_ROOM);
    b.limbs[HEAD].model.parts.retain(|p| p.pos.y < HEAD_ROOM);
    b
}
/// Metres behind the spine and over the neck up to which there is room.
const BACK_ROOM: f32 = 0.2;
const HEAD_ROOM: f32 = 0.36;
