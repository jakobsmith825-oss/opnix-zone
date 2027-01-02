//! People: what they wear, and how they stand, walk, aim, search, crawl home and fall.
//!
//! Nothing of this is sent between players. Whoever calls [`person`] says only where somebody is, which way
//! they look and what they are doing; a [`Gait`] kept from frame to frame sees from that how fast and which
//! way they go, and moves their feet accordingly. Each frame it works out a [`Posture`]: where hips, feet and
//! hands are to be. Knees and elbows follow from that. Between two doings the postures are blended.

use crate::{
    art::{self, up},
    city::{Body, Kind},
    items::{Arm, gun},
    looks::{self, ANKLE, BELLY, CHEST, GRASP, HIP, Hair, NECK, PELVIS, SHOULDER, Top},
};
use oz_arcade::prelude::*;
use std::{
    collections::HashMap,
    f32::consts::{FRAC_PI_2, PI, TAU},
};

/// People are drawn a little too large, to be read well from up there.
pub const TALLER: f32 = 1.17;
/// Nearer than this, in metres, hands have fingers and faces have eyes.
const CLOSE_METRES: f32 = 9.0;
/// Heads are made a little too large as well.
const HEAD: f32 = 1.10;
/// With so many stash bags in it the bag on somebody's back is as fat as it gets; and how thick its shape is.
const BULGES: usize = 6;
const DUFFEL_RADIUS: f32 = 0.2;

// ---- What they wear --------------------------------------------------------------------------------

/// What somebody wears, and who is inside.
#[derive(Clone, Copy)]
pub struct Dress {
    pub top: Top,
    pub jacket: Vec3,
    pub trousers: Vec3,
    pub skin: Vec3,
    pub hair: Vec3,
    pub style: Hair,
    pub beard: bool,
    /// A cap, a beanie, a helmet, or none.
    pub hat: Option<(&'static str, Vec3)>,
    pub scarf: Option<Vec3>,
    /// A cloth over mouth and nose.
    pub mask: Option<Vec3>,
    pub gloves: Option<Vec3>,
    pub vest: bool,
    pub size: f32,
    /// How broad they are for their size.
    pub broad: f32,
    /// What burns in the eyes of the dead.
    pub eyes: Option<Vec3>,
}

pub const SKINS: [Vec3; 5] = [Vec3::new(0.225, 0.115, 0.073), Vec3::new(0.155, 0.078, 0.046), Vec3::new(0.058, 0.028, 0.017), Vec3::new(0.255, 0.143, 0.098), Vec3::new(0.095, 0.047, 0.027)];
pub const HAIRS: [Vec3; 5] = [Vec3::new(0.02, 0.015, 0.012), Vec3::new(0.10, 0.05, 0.025), Vec3::new(0.38, 0.24, 0.09), Vec3::new(0.25, 0.25, 0.25), Vec3::new(0.30, 0.07, 0.03)];
const COATS: [Vec3; 9] = [Vec3::new(0.50, 0.36, 0.20), Vec3::new(0.12, 0.24, 0.40), Vec3::new(0.55, 0.52, 0.46), Vec3::new(0.42, 0.14, 0.14), Vec3::new(0.16, 0.32, 0.22), Vec3::new(0.55, 0.42, 0.10), Vec3::new(0.32, 0.20, 0.38), Vec3::new(0.10, 0.11, 0.14), Vec3::new(0.58, 0.30, 0.34)];
/// The three gangs, by their scarves.
pub const GANGS: [Vec3; 3] = [Vec3::new(0.85, 0.10, 0.06), Vec3::new(0.95, 0.60, 0.05), Vec3::new(0.62, 0.16, 0.75)];
const LEATHER: Vec3 = Vec3::new(0.030, 0.027, 0.025);

impl Default for Dress {
    fn default() -> Self {
        Self { top: Top::Jacket, jacket: COATS[7], trousers: COATS[7] * 0.5, skin: SKINS[0], hair: HAIRS[0], style: Hair::Short, beard: false, hat: None, scarf: None, mask: None, gloves: None, vest: false, size: 1.0, broad: 1.0, eyes: None }
    }
}

/// What somebody of the city wears: always the same for the same one.
pub fn dress(b: &Body) -> Dress {
    let n = b.id as usize + b.gang as usize;
    // (Another number for each thing, or all with black hair would wear the same coat.)
    let pick = |salt: usize, many: usize| (n.wrapping_mul(2_654_435_761).wrapping_add(salt.wrapping_mul(40_503)) >> 7) % many;
    let (skin, hair) = (SKINS[pick(1, 5)], HAIRS[pick(2, 5)]);
    let dark = Vec3::new(0.055, 0.055, 0.07);
    let who = Dress { skin, hair, style: Hair::ALL[pick(3, 6)], beard: pick(4, 3) == 0, broad: 0.95 + 0.03 * pick(5, 4) as f32, ..default() };
    match b.kind {
        Kind::Folk => Dress {
            top: [Top::Jacket, Top::Hoodie, Top::Coat, Top::Shirt][pick(6, 4)], jacket: COATS[b.gang as usize % 9], trousers: COATS[(b.gang as usize / 9 + 4) % 9] * 0.45,
            hat: match pick(7, 5) { 0 => Some(("cap", COATS[n % 9])), 1 => Some(("beanie", COATS[(n + 3) % 9] * 0.6)), _ => None }, scarf: (pick(8, 5) == 0).then_some(COATS[(n + 5) % 9]), size: 0.95 + 0.02 * pick(9, 4) as f32, ..who
        },
        Kind::Guard => Dress { jacket: Vec3::new(0.06, 0.10, 0.22), trousers: Vec3::new(0.04, 0.05, 0.08), hat: Some(("helmet", Vec3::new(0.10, 0.14, 0.24))), gloves: Some(LEATHER), vest: true, size: 1.04, broad: 1.06, ..who },
        // (White from head to foot: nobody else dares.)
        Kind::Boss => Dress { top: Top::Coat, jacket: Vec3::splat(0.72), trousers: Vec3::splat(0.55), beard: true, hat: Some(("cap", GANGS[b.gang as usize % 3])), scarf: Some(GANGS[b.gang as usize % 3]), gloves: Some(LEATHER), size: 1.24, broad: 1.12, ..who },
        Kind::Looter => Dress { top: if pick(6, 2) == 0 { Top::Hoodie } else { Top::Jacket }, jacket: Vec3::new(0.40, 0.42, 0.40), trousers: Vec3::new(0.11, 0.13, 0.10), hat: Some((if pick(7, 2) == 0 { "cap" } else { "beanie" }, Vec3::new(0.10, 0.12, 0.09))), scarf: Some(Vec3::new(0.04, 0.05, 0.05)), vest: true, ..who },
        // (In what they wore that day.)
        kind if kind.is_dead() => {
            let rot = [Vec3::new(0.085, 0.100, 0.058), Vec3::new(0.112, 0.110, 0.084), Vec3::new(0.068, 0.080, 0.058)][n % 3];
            let runs = kind == Kind::Runner;
            Dress {
                top: Top::Rags, jacket: if runs { Vec3::splat(0.10) + rot * 0.3 } else { COATS[n % 9] * 0.34 }, trousers: COATS[(n / 3 + 4) % 9] * 0.18, skin: rot, hair: hair * 0.6, style: if runs { Hair::Bald } else { who.style }, beard: false,
                size: if runs { 0.95 } else { 1.02 }, broad: if runs { 0.88 } else { who.broad }, eyes: Some(if runs { Vec3::new(1.0, 0.30, 0.05) } else { Vec3::new(0.65, 1.0, 0.15) }), ..who
            }
        }
        kind => {
            let gang = GANGS[b.gang as usize % 3];
            Dress {
                top: if kind == Kind::Thug { Top::Hoodie } else { Top::Jacket }, jacket: if kind == Kind::Gunner { dark * 1.6 } else { gang * 0.35 + 0.02 }, trousers: dark,
                hat: match kind {
                    Kind::Bruiser => Some(("helmet", dark * 1.5)),
                    Kind::Gunner => Some(("cap", gang)),
                    _ if pick(7, 2) == 0 => Some(("beanie", dark)),
                    _ => None,
                },
                // (Whoever they are, their gang is to be seen from above.)
                mask: (pick(8, 3) != 0).then_some(gang), scarf: (pick(8, 3) == 0 || kind == Kind::Thug).then_some(gang), gloves: (kind != Kind::Thug).then_some(LEATHER),
                vest: kind != Kind::Thug, size: if kind == Kind::Bruiser { 1.16 } else { 1.0 }, broad: if kind == Kind::Bruiser { 1.16 } else { who.broad }, ..who
            }
        }
    }
}

/// A player, in the color they chose.
pub fn player(color: Vec3, id: u8) -> Dress {
    Dress { jacket: color * 0.34 + Vec3::splat(0.012), trousers: Vec3::new(0.045, 0.050, 0.060), skin: SKINS[id as usize % 5], hair: HAIRS[id as usize % 5], beard: id % 3 == 1, hat: Some(("cap", color)), gloves: Some(LEATHER), vest: true, broad: 1.03, ..default() }
}

// ---- What they do ----------------------------------------------------------------------------------

/// What somebody is doing.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Stance {
    /// Stands or walks; with a gun, if there is one.
    Stands,
    /// On one knee over something, hands in it.
    Bent,
    /// Stands at something and works on it.
    Works,
    /// Looks after a wound of their own.
    Heals,
    /// Puts a new magazine in.
    Loads,
    /// Hands over the head.
    Scared,
    /// On the floor, hands behind the back.
    Tied,
    /// Dead on their feet, after nobody yet.
    Shambles,
    /// The same, with both arms out for whoever is in front.
    Reaches,
    /// On a ladder.
    Climbs,
    /// Shot down, but alive.
    Downed,
    Lies,
}

impl Stance {
    /// How long it takes to get into it, in seconds.
    fn takes(self) -> f32 {
        match self {
            Stance::Lies | Stance::Downed => 0.55,
            Stance::Loads | Stance::Climbs => 0.16,
            Stance::Stands => 0.26,
            _ => 0.30,
        }
    }
    fn is_down(self) -> bool {
        matches!(self, Stance::Lies | Stance::Downed | Stance::Tied)
    }
}

/// Somebody in this frame.
pub struct Figure {
    /// Who it is, to know them again in the next frame: see [`Crowd`].
    pub who: u32,
    pub at: Vec2,
    /// How high they stand.
    pub ground: f32,
    pub yaw: f32,
    pub stance: Stance,
    pub arm: Option<Arm>,
    pub bags: usize,
    /// 0..1: whoever has less than a moment ago was hit.
    pub health: f32,
    /// Somebody is within reach of their hands.
    pub claws: bool,
    /// What they climb, if they do.
    pub ladder: Ladder,
}

/// From rung to rung. There is one at every whole number of these over the ground of the world.
pub const RUNG_METRES: f32 = 0.31;
/// From the middle of a ladder to its sides.
pub const RAIL_X: f32 = 0.27;

/// A ladder, for whoever is on it.
#[derive(Clone, Copy, Debug)]
pub struct Ladder {
    /// So far before them it stands.
    pub ahead: f32,
    /// No foot goes lower or higher than this, and no hand higher than that.
    pub lowest: f32,
    pub highest: f32,
    pub hands: f32,
}

impl Default for Ladder {
    fn default() -> Self {
        Self { ahead: 0.42, lowest: 0.0, highest: f32::MAX, hands: f32::MAX }
    }
}

impl Default for Figure {
    fn default() -> Self {
        Self { who: 0, at: Vec2::ZERO, ground: 0.0, yaw: 0.0, stance: Stance::Stands, arm: None, bags: 0, health: 1.0, claws: false, ladder: Ladder::default() }
    }
}

/// So many players come after this number in [`Figure::who`]: those of the city have theirs below it.
pub const PLAYERS: u32 = 1 << 20;

/// Everybody who was drawn in the last frame, and how they moved.
#[derive(Default)]
pub struct Crowd {
    all: HashMap<u32, Gait>,
    frame: u32,
}

impl Crowd {
    /// To be called once in every frame, before anybody is drawn: forgets who is gone.
    pub fn begins(&mut self) {
        let last = self.frame;
        self.all.retain(|_, g| g.frame == last);
        self.frame = self.frame.wrapping_add(1);
    }
    /// Their gun went off, and throws them back so hard.
    pub fn fired(&mut self, who: u32, kick: f32) {
        if let Some(g) = self.all.get_mut(&who) {
            (g.kick, g.fired) = ((g.kick + kick).min(1.3), 0.0);
        }
    }
}

/// How somebody moves, kept from frame to frame.
struct Gait {
    frame: u32,
    at: Vec2,
    yaw: f32,
    /// Metres a second, as it was lately.
    vel: Vec2,
    /// How many times both feet were set down: the right one comes down at whole numbers.
    phase: f32,
    /// Where the feet point: they follow later than the rest.
    feet: f32,
    /// Steps on the spot, 0..1, to turn around.
    shuffles: f32,
    /// Leans into where it goes, and back when it stops.
    lean: Vec2,
    stance: Stance,
    /// Seconds in this stance, and since the last shot.
    since: f32,
    fired: f32,
    /// The gun is held before the chest and not aimed, 0..1.
    lowered: f32,
    armed: Option<u8>,
    from: Posture,
    blend: f32,
    shown: Posture,
    health: f32,
    flinch: f32,
    kick: f32,
    claws: f32,
}

/// The shorter way around from one direction to another.
fn turn(from: f32, to: f32) -> f32 {
    (to - from + PI).rem_euclid(TAU) - PI
}
fn mix(a: f32, b: f32, k: f32) -> f32 {
    a + (b - a) * k
}
fn soft(a: f32, b: f32, x: f32) -> f32 {
    let k = ((x - a) / (b - a)).clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}
fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}
fn rx(a: f32) -> Quat {
    Quat::from_rotation_x(a)
}
fn ry(a: f32) -> Quat {
    Quat::from_rotation_y(a)
}
fn rz(a: f32) -> Quat {
    Quat::from_rotation_z(a)
}

/// So many metres somebody gets with one step of each foot, at so many metres a second.
pub fn stride(pace: f32) -> f32 {
    (1.15 + 0.42 * pace).min(4.2)
}

impl Gait {
    fn new(f: &Figure, frame: u32) -> Self {
        Self { frame, at: f.at, yaw: f.yaw, vel: Vec2::ZERO, phase: (f.who % 7) as f32 / 7.0, feet: f.yaw, shuffles: 0.0, lean: Vec2::ZERO, stance: f.stance, since: 9.0, fired: 9.0, lowered: 0.0, armed: f.arm.map(|a| a.gun), from: Posture::default(), blend: 1.0, shown: Posture::default(), health: f.health, flinch: 0.0, kick: 0.0, claws: 0.0 }
    }

    /// What happened since the last frame.
    fn goes_on(&mut self, f: &Figure, dt: f32) {
        /// Nobody runs so far in one frame: they were put somewhere else.
        const JUMP: f32 = 1.5;
        if self.at.distance(f.at) > JUMP {
            (self.at, self.feet, self.vel) = (f.at, f.yaw, Vec2::ZERO);
        }
        if dt <= 0.0 {
            return;
        }
        let ease = |rate: f32| 1.0 - (-dt * rate).exp();
        let went = f.at - self.at;
        let before = self.vel;
        self.vel += ((went / dt).clamp_length_max(12.0) - self.vel) * ease(14.0);
        self.lean += (((self.vel - before) / dt * 0.020).clamp_length_max(0.20) - self.lean) * ease(9.0);
        let pace = self.vel.length();
        // Backwards is the same the other way around.
        let heads = self.vel.x.atan2(self.vel.y);
        let off = turn(f.yaw, heads);
        let backs = off.abs() > if turn(f.yaw, self.feet).abs() > 1.2 { 1.5 } else { 1.9 };
        if pace > MOVES {
            let off = if backs { turn(PI, off) } else { off };
            let to = f.yaw + off.clamp(-1.15, 1.15) * if self.stance.is_down() { 0.0 } else { 0.85 };
            self.feet += turn(self.feet, to) * ease(11.0);
            self.phase += pace * dt / stride(pace);
            self.shuffles *= 1.0 - ease(12.0);
        } else {
            // Whoever turns where they stand takes their feet along after a while, with a step.
            let behind = turn(self.feet, f.yaw);
            if behind.abs() > 0.75 || self.shuffles > 0.05 && behind.abs() > 0.06 {
                self.shuffles += (1.0 - self.shuffles) * ease(20.0);
                self.feet += behind * ease(9.0);
                self.phase += dt * 1.9;
            } else {
                self.shuffles *= 1.0 - ease(10.0);
            }
            self.feet = f.yaw - turn(self.feet, f.yaw).clamp(-1.1, 1.1);
        }
        self.phase = self.phase.rem_euclid(1024.0);
        (self.at, self.yaw) = (f.at, f.yaw);
        (self.since, self.fired) = (self.since + dt, self.fired + dt);
        if f.stance != self.stance || f.arm.map(|a| a.gun) != self.armed {
            (self.from, self.blend, self.since, self.stance, self.armed) = (self.shown, 0.0, 0.0, f.stance, f.arm.map(|a| a.gun));
        }
        self.blend = (self.blend + dt / self.stance.takes()).min(1.0);
        // (Nobody aims while they run as fast as they can, unless they shoot.)
        let lowers = pace > SPRINT && !backs && self.fired > 0.7;
        self.lowered += (lowers as u8 as f32 - self.lowered) * ease(if lowers { 7.0 } else { 20.0 });
        if f.health < self.health - 0.004 {
            self.flinch = (self.flinch + 0.35 + (self.health - f.health) * 2.5).min(1.0);
        }
        self.health = f.health;
        self.flinch *= 1.0 - ease(7.0);
        self.kick *= 1.0 - ease(13.0);
        self.claws += (f.claws as u8 as f32 - self.claws) * ease(6.0);
    }
}

/// Slower than this is standing; faster than that is running for one's life. In metres a second.
const MOVES: f32 = 0.25;
const SPRINT: f32 = 5.6;

/// Where everything is to be: over the ground between the feet, +Z ahead. Of pairs the right one comes first.
#[derive(Clone, Copy, Debug)]
struct Posture {
    pelvis: Vec3,
    hips: Quat,
    chest: Quat,
    head: Quat,
    /// The ankles, how the soles lie, and where the knees go.
    feet: [Vec3; 2],
    soles: [Quat; 2],
    knees: [Vec3; 2],
    /// What the hands are at, how they lie, and where the elbows go.
    hands: [Vec3; 2],
    palms: [Quat; 2],
    elbows: [Vec3; 2],
    /// 1: a hand lies as `palms` says; 0: it hangs as the arm does.
    firm: [f32; 2],
    /// Over a half the hand is closed.
    fist: [f32; 2],
    gun: Vec3,
    aim: Quat,
}

impl Default for Posture {
    fn default() -> Self {
        Self {
            pelvis: PELVIS, hips: Quat::IDENTITY, chest: Quat::IDENTITY, head: Quat::IDENTITY, feet: [v(-0.1, ANKLE, 0.0), v(0.1, ANKLE, 0.0)], soles: [Quat::IDENTITY; 2], knees: [Vec3::Z; 2],
            hands: [v(-0.26, 0.86, 0.06), v(0.26, 0.86, 0.06)], palms: [Quat::IDENTITY; 2], elbows: [v(-0.5, -0.3, -1.0), v(0.5, -0.3, -1.0)], firm: [0.0; 2], fist: [0.0; 2], gun: v(-0.08, 1.2, 0.3), aim: Quat::IDENTITY,
        }
    }
}

impl Posture {
    fn lerp(&self, to: &Self, k: f32) -> Self {
        let p = |a: [Vec3; 2], b: [Vec3; 2]| [a[0].lerp(b[0], k), a[1].lerp(b[1], k)];
        let q = |a: [Quat; 2], b: [Quat; 2]| [a[0].slerp(b[0], k), a[1].slerp(b[1], k)];
        let f = |a: [f32; 2], b: [f32; 2]| [mix(a[0], b[0], k), mix(a[1], b[1], k)];
        Self {
            pelvis: self.pelvis.lerp(to.pelvis, k), hips: self.hips.slerp(to.hips, k), chest: self.chest.slerp(to.chest, k), head: self.head.slerp(to.head, k), feet: p(self.feet, to.feet), soles: q(self.soles, to.soles), knees: p(self.knees, to.knees),
            hands: p(self.hands, to.hands), palms: q(self.palms, to.palms), elbows: p(self.elbows, to.elbows), firm: f(self.firm, to.firm), fist: f(self.fist, to.fist), gun: self.gun.lerp(to.gun, k), aim: self.aim.slerp(to.aim, k),
        }
    }
    /// Belly, chest and neck, as they follow from hips and chest.
    fn spine(&self) -> [Transform; 3] {
        let middle = self.hips.slerp(self.chest, 0.5);
        let belly = self.pelvis + self.hips * (BELLY - PELVIS);
        let chest = belly + middle * (CHEST - BELLY);
        [bone(BELLY, belly, middle), bone(CHEST, chest, self.chest), bone(NECK, chest + self.chest * (NECK - CHEST), self.head)]
    }
    /// Takes everything above the hips along that was said as if somebody stood upright.
    fn on_chest(&self, p: Vec3) -> Vec3 {
        self.spine()[1].transform_point(p)
    }
}

/// A bone that was at `rest` is now there, and turned so.
fn bone(rest: Vec3, at: Vec3, turned: Quat) -> Transform {
    Transform::from_translation(at - turned * rest).with_rotation(turned)
}

/// +Z along `way`, and +Y as near as can be to `high`.
fn facing(way: Vec3, high: Vec3) -> Quat {
    let z = way.normalize_or(Vec3::Z);
    let x = high.cross(z).normalize_or(if z.y.abs() > 0.9 { Vec3::X } else { Vec3::Y.cross(z).normalize_or(Vec3::X) });
    Quat::from_mat3(&Mat3::from_cols(x, z.cross(x), z))
}

/// Where the joint between two bones is, and how far the second one gets, if it is bent toward `pole`.
fn joint(from: Vec3, to: Vec3, first: f32, second: f32, pole: Vec3) -> (Vec3, Vec3) {
    let way = (to - from).normalize_or(Vec3::NEG_Y);
    let far = (to - from).length().clamp((first - second).abs() + 0.02, (first + second) * 0.998);
    let along = (first * first - second * second + far * far) / (2.0 * far);
    let out = (first * first - along * along).max(0.0).sqrt();
    let side = pole.reject_from(way).normalize_or(way.any_orthonormal_vector());
    (from + way * along + side * out, from + way * far)
}

/// How a gun is held: where its handle is, and where the other hand is on it.
struct Hold {
    at: Vec3,
    /// Along the gun, and how high on it.
    front: Option<(f32, f32)>,
    /// The left shoulder goes ahead, in radians.
    side: f32,
}

fn hold(n: u8) -> Hold {
    match gun(n).name {
        "RPG" => Hold { at: v(-0.17, 1.44, 0.20), front: Some((0.20, 0.0)), side: 0.35 },
        "MINIGUN" => Hold { at: v(-0.12, 0.98, 0.22), front: Some((0.24, 0.10)), side: 0.55 },
        "FLAMETHROWER" | "LMG" => Hold { at: v(-0.12, 1.14, 0.24), front: Some((0.27, -0.05)), side: 0.55 },
        _ if art::two_hands(n) => Hold { at: v(-0.085, 1.285, 0.30), front: Some((0.25, -0.05)), side: 0.50 },
        _ => Hold { at: v(-0.020, 1.335, 0.47), front: None, side: 0.06 },
    }
}

/// How the hands lie on a gun that points along +Z: the right one around its handle, the left one under it in front.
fn on_gun(p: &mut Posture, h: &Hold) {
    let firm = |y: Vec3, z: Vec3| facing(z, y);
    p.hands[0] = p.gun + p.aim * v(0.0, -0.085, -0.015);
    p.palms[0] = p.aim * firm(Vec3::NEG_X, v(0.0, -0.20, 1.0));
    match h.front {
        Some((z, y)) => {
            p.hands[1] = p.gun + p.aim * v(0.005, y - 0.012, z);
            p.palms[1] = p.aim * firm(v(0.45, -0.89, 0.0), v(-0.62, 0.20, 0.75));
        }
        None => {
            p.hands[1] = p.gun + p.aim * v(0.022, -0.098, 0.004);
            p.palms[1] = p.aim * firm(v(0.90, -0.40, 0.0), v(-0.25, 0.0, 1.0));
        }
    }
    (p.firm, p.fist) = ([1.0; 2], [1.0; 2]);
    p.elbows = [v(-0.75, -1.0, -0.35), v(0.55, -1.0, -0.10)];
}

/// Legs that stand or go, and what the hips do with them.
fn legs(g: &Gait, f: &Figure, scale: f32, now: f32) -> Posture {
    let seed = f.who as f32 * 1.7;
    let dead = matches!(f.stance, Stance::Reaches | Stance::Shambles);
    let pace = g.vel.length();
    let goes = soft(MOVES * 0.5, 1.3, pace);
    let runs = soft(2.6, 5.2, pace);
    let away = turn(g.yaw, g.feet);
    // (As somebody sees it who looks ahead: where it goes.)
    let way = Quat::from_rotation_y(-g.yaw) * up(g.vel.normalize_or_zero(), 0.0);
    let feet_way = ry(away) * Vec3::Z;
    let whole = stride(pace.max(MOVES));
    /// Longer than this nobody's legs are, from where a foot comes down to where it leaves.
    const SPAN: f32 = 0.74;
    let span = (0.62 * whole / scale).min(SPAN - 0.08 * runs);
    let down = span * scale / whole;
    let mut p = Posture::default();
    let step = g.phase * TAU;
    let middle = down * PI;
    for (i, side) in [(0, -1.0_f32), (1, 1.0)] {
        // One of the dead drags a foot behind.
        let drags = dead && g.armed.is_none() && (f.who as usize + i).is_multiple_of(2) && runs < 0.5;
        let u = (g.phase + i as f32 * 0.5).fract();
        let (mut along, mut high, mut tip) = if u < down {
            let k = u / down;
            (0.5 - 0.10 * runs - k, 0.0, -0.22 * (1.0 - soft(0.0, 0.18, k)) + mix(0.55, 0.85, runs) * soft(0.58, 1.0, k))
        } else {
            let k = (u - down) / (1.0 - down);
            (-0.5 - 0.10 * runs + k * k * (3.0 - 2.0 * k), (k.powf(0.75) * PI).sin() * mix(0.07, 0.27, runs), mix(0.55, 1.05, runs) * (1.0 - soft(0.1, 0.62, k)) - 0.22 * soft(0.6, 1.0, k))
        };
        if drags {
            (along, high, tip) = (along * 0.55 - 0.12, high * 0.15, 0.25);
        }
        // Standing with a gun one foot is ahead of the other; turning around, each is lifted in its turn.
        let ready = if f.arm.is_some() { -side * 0.13 } else { side * 0.02 * (seed.sin()) };
        let stands = ry(away) * v(side * if f.arm.is_some() { 0.135 } else { 0.110 }, 0.0, -ready) + Vec3::Y * g.shuffles * 0.07 * ((g.phase + i as f32 * 0.5) * TAU).sin().max(0.0);
        // (Going, they come down nearly in one line; going sideways they must not.)
        let apart = mix(0.085, 0.045, runs) + 0.05 * (way.x * feet_way.z - way.z * feet_way.x).abs();
        let moves = ry(away) * v(side * apart, 0.0, 0.0) + way * along * span + Vec3::Y * high;
        let backs = way.dot(feet_way) < -0.1;
        let tip = if backs { -tip * 0.4 } else { tip } * goes;
        // (On its toes the ankle is higher.)
        p.feet[i] = stands.lerp(moves, goes) + Vec3::Y * (ANKLE + 0.13 * tip.max(0.0).sin());
        p.soles[i] = ry(away + side * 0.16 * (1.0 - 0.7 * goes)) * rx(tip);
        p.knees[i] = ry(away + side * 0.14) * Vec3::Z;
    }
    let bob = (step * 2.0 - middle * 2.0).cos() * mix(0.014, -0.034, runs) * goes;
    let sways = -(step - middle).cos() * 0.022 * goes;
    let idle = (1.0 - goes) * (now * 0.45 + seed).sin();
    p.pelvis = PELVIS + v(0.0, -0.028 - mix(0.052, 0.022, runs) * goes + bob - 0.02 * g.shuffles - if f.arm.is_some() { 0.022 * (1.0 - goes) } else { 0.0 }, 0.0) + ry(away) * v(sways + idle * 0.016, 0.0, 0.0);
    let swing = step.cos() * mix(0.12, 0.20, runs) * goes;
    p.hips = ry(away + swing) * rz((step - middle).cos() * 0.045 * goes - idle * 0.03) * rx(0.05 * runs);
    p
}

/// What they do with everything else. `p` is how their legs are, if they stand.
fn posture(g: &Gait, f: &Figure, scale: f32, now: f32) -> Posture {
    let mut p = legs(g, f, scale, now);
    let seed = f.who as f32 * 1.7;
    let (pace, step) = (g.vel.length(), g.phase * TAU);
    let (goes, runs) = (soft(MOVES * 0.5, 1.3, pace), soft(2.6, 5.2, pace));
    let (sin, cos) = step.sin_cos();
    let local = Quat::from_rotation_y(-g.yaw) * up(g.vel.normalize_or_zero(), 0.0);
    let pushed = Quat::from_rotation_y(-g.yaw) * up(g.lean, 0.0);
    let breath = (now * mix(1.7, 3.4, runs) + seed).sin();
    // Leaning into the way they go, and the chest turned against the hips.
    let leans = (0.05 + 0.15 * runs * local.z.max(-0.4) + pushed.z + 0.012 * breath, -(0.08 * runs * local.x + pushed.x));
    p.chest = ry(-cos * mix(0.07, 0.16, runs) * goes) * rx(leans.0) * rz(leans.1);
    let looks = (now * 0.31 + seed * 2.3).sin() * (now * 0.13 + seed).sin();
    p.head = ry(looks * 0.55 * (1.0 - goes) * f.arm.is_none() as u8 as f32) * rx(0.02 + 0.05 * runs);
    match f.stance {
        Stance::Stands | Stance::Loads if f.arm.is_some() => {
            let h = hold(f.arm.map_or(0, |a| a.gun));
            let aims = 1.0 - g.lowered;
            let fast = goes * mix(0.35, 1.0, runs);
            p.chest = ry(-h.side * mix(0.55, 1.0, aims) - cos * 0.05 * fast) * rx(leans.0 + 0.06 * aims - 0.05 * g.kick) * rz(leans.1 + 0.02 * sin * fast);
            p.head = rx(0.04 + 0.05 * aims) * rz(-0.06 * aims);
            p.gun = h.at.lerp(v(-0.02, 1.10, 0.27), g.lowered) + v(0.010 * sin, 0.010 * (step * 2.0).cos(), 0.0) * fast + v(0.0, 0.004 * breath, -0.055 * g.kick);
            // (Lowered it points ahead of the left foot, and swings with the steps.)
            p.aim = Quat::IDENTITY.slerp(ry(0.95 + 0.10 * cos) * rx(0.50), g.lowered) * rx(-0.12 * g.kick);
            // The hands keep up with the hips.
            p.gun.y += (p.pelvis.y - PELVIS.y) * 0.8;
            if f.stance == Stance::Loads {
                let (tilt, two) = (soft(0.0, 0.2, g.since), h.front.is_some());
                p.gun += v(0.02, -0.07, -0.05) * tilt;
                p.aim *= ry(0.22 * tilt) * rx(-0.30 * tilt) * rz(-0.45 * tilt);
                on_gun(&mut p, &h);
                // Old one out, down to the belt for a new one, and in with a slap.
                const ROUND_SECONDS: f32 = 1.15;
                let k = (g.since / ROUND_SECONDS).fract();
                let magazine = p.gun + p.aim * if two { v(0.01, -0.20, 0.15) } else { v(0.01, -0.19, -0.02) };
                let belt = p.on_chest(v(0.17, 0.98, 0.13));
                let gets = soft(0.10, 0.38, k) * (1.0 - soft(0.52, 0.82, k));
                p.hands[1] = magazine.lerp(belt, gets) + Vec3::Y * (0.030 * soft(0.84, 0.92, k) * (1.0 - soft(0.92, 1.0, k)));
                p.palms[1] = p.aim * facing(v(-0.3, 1.0, 0.2), v(0.9, -0.2, 0.3));
                p.firm[1] = 0.35;
                p.head = rx(0.34 * tilt) * ry(-0.1);
            } else {
                on_gun(&mut p, &h);
            }
        }
        Stance::Stands | Stance::Loads => {
            for (i, side) in [(0, -1.0_f32), (1, 1.0)] {
                // (Each arm goes with the other foot.)
                let swing = -cos * -side * goes;
                let hangs = v(side * (0.222 + 0.005 * breath), 0.838, 0.04 + swing * 0.20);
                let pumps = v(side * 0.185, 1.10 + swing * 0.15, 0.16 + swing * 0.27);
                p.hands[i] = p.on_chest(hangs.lerp(pumps, runs));
                p.elbows[i] = v(side * 0.45, -0.35, -1.0);
                p.fist[i] = runs;
            }
        }
        Stance::Scared => {
            p.chest = ry(-cos * 0.10 * goes) * rx(leans.0 + 0.10 * goes) * rz(0.02 * (now * 9.0 + seed).sin());
            p.head = rx(0.14) * ry(0.12 * (now * 2.1 + seed).sin());
            for (i, side) in [(0, -1.0_f32), (1, 1.0)] {
                let shakes = (now * 17.0 + seed + side).sin() * 0.006;
                p.hands[i] = p.on_chest(v(side * mix(0.24, 0.13, goes), mix(1.70, 1.74, goes) + shakes, 0.10 - 0.06 * goes));
                p.elbows[i] = v(side, -0.55, 0.15);
            }
        }
        Stance::Works => {
            let (a, b) = ((now * 7.0 + seed).sin(), (now * 5.3 + seed).cos());
            p.chest = ry(0.10 * b) * rx(0.38);
            p.head = rx(0.52);
            p.hands = [v(-0.13 + 0.03 * a, 1.05 + 0.03 * b, 0.48 + 0.03 * a), v(0.12, 1.07 - 0.03 * a, 0.46 + 0.03 * b)];
            p.elbows = [v(-0.8, -1.0, -0.2), v(0.8, -1.0, -0.2)];
            p.fist = [1.0, 0.0];
        }
        Stance::Bent if goes < 0.5 => {
            // On the right knee, and both hands go through what is there.
            let (a, b) = ((now * 6.5 + seed).sin(), (now * 5.1 + seed * 2.0).sin());
            p.pelvis = v(0.0, 0.535 + 0.006 * a, -0.10);
            p.hips = ry(0.12) * rx(0.16);
            p.feet = [v(-0.115, 0.125, -0.47), v(0.125, ANKLE, 0.20)];
            p.soles = [rx(1.15), ry(0.12)];
            p.knees = [v(-0.25, 0.1, 1.0), v(0.25, 0.3, 1.0)];
            p.chest = ry(0.12 * b) * rx(0.62 + 0.03 * a);
            p.head = ry(0.18 * b) * rx(0.60);
            p.hands = [v(-0.12 + 0.05 * b, 0.50 + 0.07 * a, 0.46 + 0.05 * b), v(0.13 + 0.04 * a, 0.48 - 0.07 * b, 0.44 - 0.05 * a)];
            p.elbows = [v(-0.9, -0.3, -0.3), v(0.9, -0.3, -0.3)];
        }
        Stance::Bent => {
            p.chest = rx(0.45);
            p.head = rx(0.25);
            p.hands = [p.on_chest(v(-0.17, 1.02, 0.30)), p.on_chest(v(0.17, 1.02, 0.30))];
        }
        Stance::Heals => {
            // The left arm is held out before the chest, and the right hand winds something around it.
            let around = now * 6.0;
            p.chest = ry(0.10) * rx(0.16 + 0.05 * goes);
            p.head = ry(0.20) * rx(0.50);
            p.hands = [p.on_chest(v(0.055 + 0.035 * around.cos(), 1.155 + 0.060 * around.sin(), 0.30 + 0.02 * around.cos())), p.on_chest(v(-0.085, 1.150, 0.300))];
            p.elbows = [v(-1.0, -0.5, 0.0), v(1.0, -0.6, 0.25)];
            p.fist = [1.0, 1.0];
        }
        Stance::Tied => {
            let tries = (now * 1.3).sin().max(0.0).powi(6) * (now * 23.0).sin();
            p.pelvis = v(0.0, 0.125, -0.12);
            p.hips = rx(-0.22);
            p.chest = ry(0.10 * tries) * rx(0.10 + 0.02 * breath);
            p.head = ry(0.25 * (now * 0.7).sin()) * rx(0.16);
            p.feet = [v(-0.10, ANKLE, 0.40), v(0.10, ANKLE, 0.44)];
            p.knees = [v(-0.15, 1.0, 0.2), v(0.15, 1.0, 0.2)];
            p.hands = [p.on_chest(v(-0.045, 0.94, -0.20)), p.on_chest(v(0.045, 0.94, -0.20))];
            p.elbows = [v(-1.0, 0.0, -0.8), v(1.0, 0.0, -0.8)];
            p.fist = [1.0; 2];
        }
        Stance::Climbs => {
            // Each hand and each foot holds on to one rung for as long as the body goes past, and then takes
            // the next but one; a hand goes together with the other foot. All of it follows from how high
            // they are, so that it is right up and down, and however fast.
            const HOLDS: f32 = 0.66;
            /// Where in it they are when they stand on the ground.
            const BEGINS: f32 = 0.30;
            let two = RUNG_METRES * 2.0;
            let climbed = f.ground / two + BEGINS;
            // So high that one holds, and how far it is on the way to the next, 0 to 1.
            let limb = |late: f32, rung: f32| {
                let u = (climbed + late).fract();
                let u = if u < 0.0 { u + 1.0 } else { u };
                let on = ((u - HOLDS) / (1.0 - HOLDS)).max(0.0);
                ((climbed + late - u) * two + (rung + 2.0 * soft(0.0, 1.0, on)) * RUNG_METRES, on)
            };
            let ladder = f.ladder;
            let (here, ahead) = (|high: f32| (high - f.ground) / scale, ladder.ahead / scale);
            let sways = (climbed * TAU).sin();
            p.pelvis = PELVIS + v(-0.030 * sways, -0.045, (ahead - 0.47).clamp(-0.12, 0.0));
            p.hips = rz(0.07 * sways) * rx(0.05);
            p.chest = ry(0.10 * sways) * rx(0.10) * rz(-0.05 * sways);
            p.head = rx(-0.16);
            for (i, side) in [(0, -1.0_f32), (1, 1.0)] {
                let (foot, steps) = limb(i as f32 * 0.5, 1.0 - i as f32);
                let (hand, reaches) = limb(0.5 - i as f32 * 0.5, 4.0 + i as f32);
                let (foot, off) = (foot.clamp(ladder.lowest, ladder.highest), (steps * PI).sin());
                p.feet[i] = v(side * 0.115, here(foot) + ANKLE + 0.012 + 0.02 * off, ahead - 0.095 - 0.10 * off);
                p.soles[i] = rx(0.10 + 0.35 * off);
                p.knees[i] = v(side * 0.55, 0.1, 1.0);
                // (Over the last rung they hold on to the sides.)
                let sides = soft(-0.25, 0.0, hand - ladder.hands);
                let lets_go = (reaches * PI).sin();
                p.hands[i] = v(side * mix(0.17, RAIL_X / scale, sides), here(hand.min(ladder.hands)), ahead - 0.07 * lets_go * (1.0 - sides));
                p.palms[i] = facing(v(0.0, 0.20, 1.0), v(0.0, 1.0, -0.20)).slerp(facing(v(0.0, 0.10, 1.0), v(side, 0.0, 0.0)), sides);
                (p.firm[i], p.fist[i]) = (1.0, if lets_go > 0.5 && sides < 0.5 { 0.0 } else { 1.0 });
                p.elbows[i] = v(side * 0.8, -1.0, -0.25);
            }
        }
        Stance::Shambles | Stance::Reaches => {
            let (limp, sick) = (sin * goes, (now * 1.1 + seed).sin());
            let hunts = f.stance == Stance::Reaches;
            let low = 0.30 + 0.25 * runs;
            let side = if f.who.is_multiple_of(2) { -1.0 } else { 1.0 };
            p.pelvis.y -= 0.035;
            p.chest = ry(0.14 * limp + 0.10 * sick) * rx(low * if hunts { 1.0 } else { 1.15 } + 0.05 * cos * goes) * rz(side * 0.12 + 0.10 * limp);
            p.head = ry(0.25 * sick) * rx(if hunts { 0.10 } else { 0.50 }) * rz(side * -0.22 + 0.10 * (now * 2.3 + seed).sin());
            // Some have both arms up, some only one.
            let arms: [f32; 2] = match (hunts, f.who % 3) { (false, _) => [0.0, 0.0], (_, 0) => [1.0, 0.95], (_, 1) => [1.0, 0.25], _ => [0.35, 1.0] };
            for (i, side) in [(0, -1.0_f32), (1, 1.0)] {
                let waves = (now * 2.9 + seed + side * 1.4).sin();
                let hangs = p.on_chest(v(side * 0.25, 0.86, 0.10 + 0.05 * waves + 0.10 * cos * -side * goes));
                let out = v(side * 0.17, 1.30 + 0.05 * waves, 0.60);
                // (Running they throw their arms about.)
                let flails = v(side * (0.30 + 0.10 * cos), 1.18 + 0.22 * sin * side, 0.34 - 0.26 * cos * side);
                let reach = mix(arms[i], 1.0, g.claws);
                let mut to = hangs.lerp(out, reach).lerp(flails, runs * 0.75 * (1.0 - g.claws));
                // At somebody: one claw after the other, from above.
                let strikes = (now * 1.25 + seed + i as f32 * 0.5).fract();
                let blow = soft(0.0, 0.45, strikes) * (1.0 - soft(0.55, 0.70, strikes));
                to += v(-side * 0.10 * (1.0 - blow), 0.34 * blow - 0.14, 0.06 - 0.22 * blow) * g.claws;
                p.hands[i] = to;
                p.elbows[i] = v(side * 0.9, -0.8, -0.2);
            }
        }
        Stance::Downed => {
            // On their back, one hand on the wound, one knee up.
            let pain = (now * 2.2 + seed).sin();
            p.pelvis = v(0.0, 0.120, 0.05);
            p.hips = rx(-1.50);
            p.chest = ry(0.05 * pain) * rx(-1.25 + 0.03 * breath);
            p.head = ry(0.35 * (now * 0.9 + seed).sin()) * rx(-0.80 + 0.05 * pain);
            p.feet = [v(-0.16, ANKLE, 0.50 + 0.05 * pain), v(0.19, 0.075, 0.84)];
            p.soles = [rx(0.0), ry(0.5) * rx(-0.9)];
            p.knees = [v(-0.3, 1.0, 0.0), v(0.6, 1.0, 0.0)];
            p.hands = [p.on_chest(v(0.015, 1.06, 0.155)), v(0.52, 0.045, -0.20 + 0.03 * pain)];
            p.elbows = [v(-1.0, 0.4, 0.3), v(0.6, 0.2, -0.6)];
        }
        Stance::Lies => {
            let twist = (seed.sin()) * 0.25;
            (p.knees, p.fist) = ([v(-0.5, 1.0, 0.0), v(0.5, 1.0, 0.0)], [0.0; 2]);
            match f.who % 3 {
                0 => {
                    p.pelvis = v(0.0, 0.120, 0.05);
                    (p.hips, p.chest, p.head) = (ry(twist * 0.4) * rx(-FRAC_PI_2), ry(twist) * rx(-FRAC_PI_2), ry(0.6 * twist.signum()) * rx(-1.50));
                    p.feet = [v(-0.20, 0.070, 0.83), v(0.30, 0.070, 0.76)];
                    p.soles = [ry(-0.7) * rx(-0.9), ry(0.8) * rx(-0.9)];
                    p.hands = [v(-0.62, 0.045, -0.40), v(0.46, 0.045, -0.86)];
                    p.elbows = [v(-0.4, 0.1, 0.7), v(1.0, 0.1, 0.2)];
                }
                1 => {
                    // On the face.
                    p.pelvis = v(0.0, 0.120, -0.05);
                    (p.hips, p.chest, p.head) = (ry(twist * 0.4) * rx(FRAC_PI_2), ry(twist) * rx(1.52), ry(1.1) * rx(1.35));
                    p.feet = [v(-0.15, 0.100, -0.84), v(0.34, 0.100, -0.70)];
                    p.soles = [ry(0.5) * rx(1.45), ry(-0.5) * rx(1.45)];
                    p.knees = [v(-0.8, -0.2, 0.3), v(1.0, -0.1, 0.5)];
                    p.hands = [v(-0.36, 0.045, 0.30), v(0.42, 0.045, 0.84)];
                    p.elbows = [v(-1.0, 0.1, 0.2), v(1.0, 0.1, -0.2)];
                }
                _ => {
                    // Curled up on one side.
                    p.pelvis = v(0.02, 0.165, 0.0);
                    (p.hips, p.chest, p.head) = (rx(-FRAC_PI_2) * ry(1.25), rx(-FRAC_PI_2) * ry(1.0), rx(-1.45) * ry(1.3));
                    p.feet = [v(0.34, 0.20, 0.52), v(0.12, 0.075, 0.68)];
                    p.soles = [ry(1.3) * rx(0.5), ry(1.3) * rx(0.6)];
                    p.knees = [v(1.0, 0.3, 0.1), v(1.0, 0.0, 0.2)];
                    p.hands = [v(0.42, 0.06, -0.30), v(0.50, 0.045, -0.52)];
                    p.elbows = [v(0.5, 0.6, 0.4), v(0.4, 0.0, 0.5)];
                }
            }
        }
    }
    if g.flinch > 0.01 && !f.stance.is_down() {
        let side = if (seed * 3.0).sin() > 0.0 { 1.0 } else { -1.0 };
        let back = rx(-0.30 * g.flinch) * rz(side * 0.16 * g.flinch);
        (p.chest, p.head) = (back * p.chest, back * p.head);
        p.pelvis.y -= 0.03 * g.flinch;
    }
    p
}

/// Puts somebody there, and remembers how for the next frame.
pub fn person(easel: &mut Easel, crowd: &mut Crowd, d: &Dress, f: &Figure, now: f32, dt: f32) {
    let frame = crowd.frame;
    let scale = d.size * TALLER;
    let g = crowd.all.entry(f.who).or_insert_with(|| Gait::new(f, frame));
    // (Drawn twice in one frame, somebody does not go twice as far.)
    g.goes_on(f, if g.frame == frame { 0.0 } else { dt });
    g.frame = frame;
    let mut p = posture(g, f, scale, now);
    if g.blend < 1.0 {
        // Whoever falls falls faster and faster; everything else comes to rest.
        let k = if f.stance == Stance::Lies || f.stance == Stance::Downed { g.blend * g.blend } else { soft(0.0, 1.0, g.blend) };
        p = g.from.lerp(&p, k);
    }
    g.shown = p;
    draw(easel, d, f, &p, scale);
}

/// Somebody who goes `way` from where they began, but is shown where they stand: for looking at how they go.
pub fn on_the_spot(easel: &mut Easel, crowd: &mut Crowd, d: &Dress, f: &Figure, way: Vec2, now: f32, dt: f32) {
    let stays = easel.eye;
    let at = f.at;
    let goes = Figure { at: at + way, ..*f };
    let frame = crowd.frame;
    let scale = d.size * TALLER;
    let g = crowd.all.entry(f.who).or_insert_with(|| Gait::new(&goes, frame));
    (g.frame, easel.eye) = (frame, stays);
    g.goes_on(&goes, dt);
    let mut p = posture(g, f, scale, now);
    if g.blend < 1.0 {
        p = g.from.lerp(&p, g.blend * g.blend);
    }
    g.shown = p;
    draw(easel, d, f, &p, scale);
}

/// The hands of somebody who looks along their own gun, whose handle is at `grip`.
pub fn own_hands(easel: &mut Easel, grip: Transform, gun: u8, worn: &Dress) {
    let h = hold(gun);
    let mut p = Posture { gun: Vec3::ZERO, ..default() };
    on_gun(&mut p, &h);
    // (In here +X is to the left.)
    let elbows = [v(-0.16, -0.42, -0.42), if h.front.is_some() { v(0.34, -0.42, -0.30) } else { v(0.32, -0.42, -0.38) }];
    for (i, name) in ["right fist", "left fist"].into_iter().enumerate() {
        let wrist = p.hands[i] - p.palms[i] * GRASP;
        easel.put(name, grip * Transform::from_translation(wrist).with_rotation(p.palms[i]), Paint::Tint(worn.gloves.unwrap_or(worn.skin)));
        let way = wrist - elbows[i];
        easel.put("arm", grip * Transform::from_translation(elbows[i]).with_rotation(facing(way, Vec3::Y)).with_scale(v(0.8, 0.8, way.length() * 1.05)), Paint::Tint(worn.jacket * 0.85));
    }
}

fn draw(easel: &mut Easel, d: &Dress, f: &Figure, p: &Posture, scale: f32) {
    let root = Transform::from_translation(up(f.at, f.ground)).with_rotation(ry(f.yaw)).with_scale(v(scale * d.broad, scale, scale * d.broad));
    let close = easel.eye.translation.distance(root.translation) < CLOSE_METRES;
    let [belly, chest, head] = p.spine();
    let hips = bone(PELVIS, p.pelvis, p.hips);

    // Legs.
    let mut thighs = [Transform::IDENTITY; 2];
    let mut shins = thighs;
    for (i, side) in [(0, -1.0_f32), (1, 1.0)] {
        let rest = v(HIP.x * side, HIP.y, HIP.z);
        let from = hips.transform_point(rest);
        let (knee, ankle) = joint(from, p.feet[i], looks::THIGH, looks::SHIN, p.knees[i]);
        let held = facing(Vec3::NEG_Y, Vec3::Z).inverse();
        thighs[i] = bone(rest, from, facing(knee - from, p.knees[i]) * held);
        shins[i] = bone(rest - Vec3::Y * looks::THIGH, knee, facing(ankle - knee, p.knees[i]) * held);
        easel.put("boot", root * Transform::from_translation(ankle).with_rotation(p.soles[i]), Paint::Own);
    }
    let torn = d.top == Top::Rags;
    easel.put_bent(if torn { "torn trousers" } else { "trousers" }, root, vec![hips, thighs[0], shins[0], thighs[1], shins[1]], Paint::Tint(d.trousers), true);
    easel.put_bent(d.top.trunk(), root, vec![hips, belly, chest, thighs[0], thighs[1]], Paint::Tint(d.jacket), true);

    // Arms and hands.
    let mut arms = vec![chest];
    for (i, side) in [(0, -1.0_f32), (1, 1.0)] {
        let rest = v(SHOULDER.x * side, SHOULDER.y, SHOULDER.z);
        let way = looks::arm_way(side);
        let from = chest.transform_point(rest);
        let firm = p.palms[i];
        // (What is held goes through the hand, not through the wrist.)
        let wrist = p.hands[i] - firm * GRASP * p.firm[i];
        let (elbow, wrist) = joint(from, wrist, looks::UPPER_ARM, looks::FOREARM, p.elbows[i]);
        let held = facing(way, Vec3::NEG_Z).inverse();
        let pole = (elbow - (from + wrist) * 0.5).normalize_or(p.elbows[i]);
        arms.push(bone(rest, from, facing(elbow - from, pole) * held));
        arms.push(bone(rest + way * looks::UPPER_ARM, elbow, facing(wrist - elbow, pole) * held));
        // A hand that holds nothing has its back outward.
        let hangs = facing(wrist - elbow, (chest.rotation * v(side, 0.15, 0.35)).lerp(Vec3::Y, 0.25));
        let at = root * Transform::from_translation(wrist).with_rotation(hangs.slerp(firm, p.firm[i]));
        let name = match (close, i, p.fist[i] > 0.5) { (false, ..) => "mitten", (_, 0, false) => "right open", (_, 0, true) => "right fist", (_, _, false) => "left open", _ => "left fist" };
        easel.put(name, at, Paint::Tint(d.gloves.unwrap_or(d.skin)));
    }
    if d.top.is_bare() {
        easel.put_bent("bare arms", root, arms.clone(), Paint::Tint(d.skin), true);
    }
    easel.put_bent(d.top.sleeves(), root, arms, Paint::Tint(d.jacket), true);

    // The head, and what is on it.
    let on_chest = root * chest;
    let head = root * head * Transform::from_translation(NECK) * Transform::from_scale(Vec3::splat(HEAD)) * Transform::from_translation(-NECK);
    let dead = d.eyes.is_some();
    easel.put(match (dead, close) { (false, true) => "head", (false, false) => "head far", (true, true) => "dead head", _ => "dead head far" }, head, Paint::Tint(d.skin));
    let style = if d.hat.is_some() && d.style != Hair::Bald { Hair::Cropped } else { d.style };
    if let Some(name) = style.shape() {
        easel.put(name, head, Paint::Tint(d.hair));
    }
    if let Some((hat, tint)) = d.hat {
        easel.put(hat, head, Paint::Tint(tint));
    }
    if let Some(tint) = d.mask {
        easel.put("mask", head, Paint::Tint(tint * 0.7));
    } else if d.beard && close {
        easel.put("beard", head, Paint::Tint(d.hair));
    }
    if close && !dead {
        easel.put("eyes", head, Paint::Own);
    }
    if let Some(color) = d.eyes.filter(|_| f.stance != Stance::Lies) {
        for x in [-0.031, 0.031] {
            easel.put_light("ball", head * Transform::from_xyz(x, 1.650, 0.080).with_scale(Vec3::splat(if close { 0.0125 } else { 0.022 })), Paint::Light(color * if close { 3.0 } else { 5.0 }));
        }
    }
    if let Some(tint) = d.scarf {
        easel.put("scarf", on_chest, Paint::Tint(tint));
    }
    if d.vest {
        easel.put("vest", on_chest, Paint::Own);
    }

    // What is carried home: all in one duffel bag, slung across the back. The more is in it, the fatter it is.
    if f.bags > 0 {
        let full = ((f.bags - 1) as f32 / (BULGES - 1) as f32).min(1.0);
        let (long, thick) = (0.80 + 0.22 * full, 0.56 + 0.52 * full);
        const SLANT: f32 = 0.62;
        let turn = rz(SLANT) * rx(-1.15);
        // (Its middle; its shape stands on the ground.)
        let middle = v(0.0, 1.20, -0.135 - DUFFEL_RADIUS * thick);
        let at = Transform::from_translation(middle - turn * Vec3::Y * DUFFEL_RADIUS * thick).with_rotation(turn).with_scale(v(long, thick, thick));
        easel.put("duffel", on_chest * at, Paint::Tint(v(0.16, 0.17, 0.12)));
        easel.put("strap", on_chest * Transform::from_xyz(0.0, 1.24, 0.0).with_rotation(rz(SLANT + FRAC_PI_2)).with_scale(v(1.0, 0.76, 0.54)), Paint::Tint(v(0.07, 0.07, 0.055)));
    }
    if let Some(arm) = f.arm.filter(|_| matches!(f.stance, Stance::Stands | Stance::Loads)) {
        easel.put(&format!("gun{}", arm.gun), root * Transform::from_translation(p.gun).with_rotation(p.aim), Paint::Tint(arm.rarity.color()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: [Stance; 12] = [Stance::Stands, Stance::Bent, Stance::Works, Stance::Heals, Stance::Loads, Stance::Scared, Stance::Tied, Stance::Shambles, Stance::Reaches, Stance::Climbs, Stance::Downed, Stance::Lies];

    /// Whatever somebody does and however they go, nothing of them is nowhere, and feet stay out of the ground.
    #[test]
    fn everybody_stays_in_one_piece() {
        for who in 0..6 {
            for stance in ALL {
                for pace in [0.0, 1.0, 4.5, 7.2] {
                    for heading in [0.0_f32, 1.6, 3.1] {
                        let mut g = None;
                        for i in 0..90 {
                            let t = i as f32 / 60.0;
                            let f = Figure { who, at: Vec2::new(heading.sin(), heading.cos()) * pace * t, stance, arm: (who % 2 == 0).then(|| Arm::plain(crate::items::RIFLE)), ..default() };
                            let g = g.get_or_insert_with(|| Gait::new(&f, 0));
                            g.goes_on(&f, 1.0 / 60.0);
                            let p = posture(g, &f, 1.1, t);
                            assert!(p.pelvis.is_finite() && p.chest.is_finite() && p.hands.iter().chain(&p.feet).all(|h| h.is_finite()), "{stance:?} at {pace}");
                            assert!(p.feet.iter().all(|h| h.y > 0.05) || stance == Stance::Climbs, "{stance:?} at {pace}: {:?}", p.feet);
                            assert!(p.hips.is_normalized() && p.chest.is_normalized() && p.head.is_normalized(), "{stance:?}");
                        }
                    }
                }
            }
        }
    }

    /// A foot that carries somebody stays where it was set down.
    #[test]
    fn feet_do_not_slide() {
        const SCALE: f32 = 1.1;
        for pace in [1.4, 2.7, 4.5, 7.2] {
            let at = |t: f32| Vec2::Y * pace * t;
            let mut g = Gait::new(&Figure { who: 7, ..default() }, 0);
            let mut slid: f32 = 0.0;
            let mut last: Option<[Vec3; 2]> = None;
            for i in 0..240 {
                let t = i as f32 / 120.0;
                let f = Figure { who: 7, at: at(t), ..default() };
                g.goes_on(&f, 1.0 / 120.0);
                let feet = legs(&g, &f, SCALE, t).feet.map(|p| p * SCALE + up(f.at, 0.0));
                // (Once it has found its pace.)
                if let Some(last) = last.filter(|_| t > 1.0) {
                    for (a, b) in last.iter().zip(&feet) {
                        if a.y.max(b.y) < (ANKLE + 0.001) * SCALE {
                            slid = slid.max((b.z - a.z).abs() * 120.0);
                        }
                    }
                }
                last = Some(feet);
            }
            assert!(slid < 0.25 * pace, "at {pace} m/s a foot on the ground goes {slid} m/s");
        }
    }

    /// Arms and legs are as long as they are, however far somebody reaches.
    #[test]
    fn limbs_keep_their_length() {
        for to in [v(0.0, -0.3, 0.1), v(0.0, -5.0, 2.0), v(0.001, 0.0, 0.0), v(0.3, 0.3, 0.3)] {
            let (knee, end) = joint(Vec3::ZERO, to, 0.43, 0.415, Vec3::Z);
            assert!((knee.length() - 0.43).abs() < 1e-3 && (end.distance(knee) - 0.415).abs() < 1e-3, "{to}");
        }
    }
}
