//! What lies about loose, and what hangs: chairs that fall over, bottles that roll, chains that
//! swing. Only for the eye and the ear: each machine reckons its own, and nobody is held up by it.
//!
//! A [`Body`] is a stiff thing with a few points on its skin. Where a point gets into the floor, a
//! wall or furniture it is pushed out again, with a blow just strong enough and with friction; how
//! a thing turns and tumbles follows from where it was hit. Whoever walks into it pushes as well.

use crate::{
    place::{Kind, Place, Stuff, TILE, Tile, middle},
    scene::{BRASS, IRON, SHEET, VELVET, WOOD},
};
use oz_arcade::{
    easel::{Surface, around},
    prelude::*,
};
use oz_core::rng::Rng;
use std::f32::consts::{PI, TAU};

const FALL: f32 = 9.8;
/// One step of the reckoning, in seconds, and the most of them in one frame.
const STEP: f32 = 1.0 / 120.0;
const MOST_STEPS: usize = 8;
/// Slower than this for so many seconds and a thing sleeps until it is touched.
const STILL: f32 = 0.10;
const SLEEPY_SECONDS: f32 = 0.45;
/// Slower than this nothing bounces.
const BOUNCES: f32 = 0.7;
/// A blow has to be so hard to be heard, in metres per second.
const HEARD: f32 = 0.55;
/// Things farther from the eye than this wait.
const REACH_METRES: f32 = 16.0;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Sort {
    Chair,
    Bottle,
    Book,
    Ball,
    Block,
    Bucket,
    Can,
    Candlestick,
    Skull,
    Lock,
    Knife,
    Poker,
}

/// What it sounds like when it hits something.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Noise {
    Wood,
    Glass,
    Metal,
    Soft,
}

pub struct About {
    pub shape: &'static str,
    /// Half of how big it is each way, in metres.
    half: Vec3,
    mass: f32,
    bounce: f32,
    grip: f32,
    pub noise: Noise,
}

impl Sort {
    pub fn about(self) -> About {
        let of = |shape, half: [f32; 3], mass, bounce, grip, noise| About { shape, half: Vec3::from(half), mass, bounce, grip, noise };
        match self {
            Sort::Chair => of("loose chair", [0.21, 0.46, 0.21], 4.0, 0.18, 0.5, Noise::Wood),
            Sort::Bottle => of("loose bottle", [0.042, 0.15, 0.042], 0.5, 0.28, 0.35, Noise::Glass),
            Sort::Book => of("loose book", [0.09, 0.025, 0.125], 0.6, 0.05, 0.7, Noise::Soft),
            Sort::Ball => of("loose ball", [0.11, 0.11, 0.11], 0.25, 0.68, 0.5, Noise::Soft),
            Sort::Block => of("loose block", [0.055, 0.055, 0.055], 0.2, 0.25, 0.5, Noise::Wood),
            Sort::Bucket => of("loose bucket", [0.14, 0.14, 0.14], 1.2, 0.25, 0.4, Noise::Metal),
            Sort::Can => of("loose can", [0.045, 0.06, 0.045], 0.15, 0.35, 0.35, Noise::Metal),
            Sort::Candlestick => of("loose candlestick", [0.06, 0.16, 0.06], 0.9, 0.2, 0.4, Noise::Metal),
            Sort::Skull => of("loose skull", [0.075, 0.085, 0.095], 0.6, 0.25, 0.5, Noise::Wood),
            Sort::Lock => of("lock", [0.05, 0.07, 0.022], 0.5, 0.25, 0.5, Noise::Metal),
            Sort::Knife => of("loose knife", [0.02, 0.12, 0.012], 0.2, 0.3, 0.4, Noise::Metal),
            Sort::Poker => of("loose poker", [0.03, 0.3, 0.012], 0.8, 0.25, 0.4, Noise::Metal),
        }
    }

    /// The points of its skin that touch things, about its middle, and how thick each is.
    fn skin(self) -> (Vec<Vec3>, f32) {
        let h = self.about().half;
        match self {
            Sort::Ball => (vec![Vec3::ZERO], h.x),
            Sort::Skull => (vec![Vec3::new(0.0, 0.015, 0.0), Vec3::new(0.0, -0.045, -0.055), Vec3::new(0.0, -0.045, 0.03)], 0.04),
            // Round things roll on rings of points.
            Sort::Bottle => {
                let neck = around(6).map(|(_, out)| out * 0.016 + Vec3::Y * h.y);
                (ring(10, h.x, -h.y).chain(ring(10, h.x, 0.03)).chain(neck).collect(), 0.002)
            }
            Sort::Bucket => (ring(12, h.x * 0.78, -h.y).chain(ring(12, h.x, h.y)).collect(), 0.002),
            Sort::Can => (ring(10, h.x, -h.y).chain(ring(10, h.x, h.y)).collect(), 0.002),
            Sort::Candlestick => (ring(8, h.x, -h.y).chain(ring(6, 0.03, h.y)).collect(), 0.002),
            Sort::Chair => {
                let mut all: Vec<Vec3> = corners(Vec3::new(h.x, 0.0, h.z)).into_iter().step_by(2).flat_map(|c| [c.with_y(-h.y), c.with_y(0.02)]).collect();
                all.extend([-1.0, 1.0].into_iter().flat_map(|x| [0.25, h.y].map(|y| Vec3::new(x * 0.19, y, h.z))));
                (all, 0.012)
            }
            _ => (corners(h).to_vec(), 0.002),
        }
    }
}

fn ring(count: usize, wide: f32, y: f32) -> impl Iterator<Item = Vec3> {
    around(count).map(move |(_, out)| out * wide + Vec3::Y * y)
}

/// (Every second one is the same with the other height.)
fn corners(h: Vec3) -> [Vec3; 8] {
    std::array::from_fn(|i| h * Vec3::new(if i & 2 == 0 { -1.0 } else { 1.0 }, if i & 1 == 0 { -1.0 } else { 1.0 }, if i & 4 == 0 { -1.0 } else { 1.0 }))
}

pub struct Body {
    pub sort: Sort,
    pub at: Vec3,
    pub turn: Quat,
    pub vel: Vec3,
    /// Radians in a second, about each axis of the world.
    pub spin: Vec3,
    skin: Vec<Vec3>,
    thick: f32,
    /// How far its farthest point is from its middle.
    reach: f32,
    /// One over its mass, and over how hard it is to turn about each of its own axes.
    light: f32,
    nimble: Vec3,
    bounce: f32,
    grip: f32,
    still: f32,
    pub asleep: bool,
    /// Until it may be heard again.
    hush: f32,
}

impl Body {
    pub fn new(sort: Sort, at: Vec3, turn: Quat) -> Self {
        let about = sort.about();
        let (skin, thick) = sort.skin();
        let h = about.half * 2.0;
        let inertia = Vec3::new(h.y * h.y + h.z * h.z, h.x * h.x + h.z * h.z, h.x * h.x + h.y * h.y) * about.mass / 12.0;
        Self {
            sort,
            at,
            turn,
            vel: Vec3::ZERO,
            spin: Vec3::ZERO,
            reach: skin.iter().map(|p| p.length()).fold(0.0, f32::max) + thick,
            skin,
            thick,
            light: 1.0 / about.mass,
            nimble: 1.0 / inertia,
            bounce: about.bounce,
            grip: about.grip,
            still: 0.0,
            asleep: true,
            hush: 0.0,
        }
    }
    pub fn moving(mut self, vel: Vec3, spin: Vec3) -> Self {
        (self.vel, self.spin, self.asleep) = (vel, spin, false);
        self
    }
    fn wake(&mut self) {
        (self.asleep, self.still) = (false, 0.0);
    }
    /// How a blow turns it.
    fn turned_by(&self, twist: Vec3) -> Vec3 {
        self.turn * (self.nimble * (self.turn.inverse() * twist))
    }
    fn speed_at(&self, arm: Vec3) -> Vec3 {
        self.vel + self.spin.cross(arm)
    }
    pub fn blow(&mut self, arm: Vec3, push: Vec3) {
        self.vel += push * self.light;
        self.spin += self.turned_by(arm.cross(push));
    }
    /// How much of a blow along this way it takes to change its speed there by 1.
    fn heft(&self, arm: Vec3, way: Vec3) -> f32 {
        1.0 / (self.light + self.turned_by(arm.cross(way)).cross(arm).dot(way)).max(1e-6)
    }

    /// Something that gives way for nothing is at this point of its skin. Says how hard it was hit.
    fn meet(&mut self, arm: Vec3, normal: Vec3) -> f32 {
        let speed = self.speed_at(arm);
        let into = -speed.dot(normal);
        if into <= 0.0 {
            return 0.0;
        }
        let back = if into > BOUNCES { self.bounce } else { 0.0 };
        let push = into * (1.0 + back) * self.heft(arm, normal);
        self.blow(arm, normal * push);
        // Friction holds it back sideways, at most as strong as it is pressed on.
        let speed = self.speed_at(arm);
        let slide = speed - normal * speed.dot(normal);
        let fast = slide.length();
        if fast > 1e-4 {
            let way = slide / fast;
            let hold = (fast * self.heft(arm, way)).min(push * self.grip);
            self.blow(arm, -way * hold);
        }
        into
    }

    fn step(&mut self, place: &Place, doors: &[bool]) -> f32 {
        self.vel.y -= FALL * STEP;
        self.at += self.vel * STEP;
        self.turn = (Quat::from_scaled_axis(self.spin * STEP) * self.turn).normalize();
        // The air, and the unevenness of floors.
        self.vel *= 1.0 - 0.15 * STEP;
        self.spin *= 1.0 - if self.sort == Sort::Ball { 0.5 } else { 0.9 } * STEP;
        let mut hardest: f32 = 0.0;
        let mut out = Vec3::ZERO;
        // Every other time from the other end, so that nothing drifts to one side.
        let count = self.skin.len();
        for i in 0..count {
            let point = self.turn * self.skin[if self.still.to_bits() & 1 == 0 { i } else { count - 1 - i }];
            let at = self.at + point;
            let mut touch = |body: &mut Self, normal: Vec3, deep: f32| {
                if deep > 0.0 {
                    hardest = hardest.max(body.meet(point - normal * body.thick, normal));
                    out = out + normal * (deep - out.dot(normal)).max(0.0);
                }
            };
            touch(self, Vec3::Y, self.thick - at.y);
            if let Some((way, deep, under)) = place.inside(Vec2::new(at.x, at.z), at.y - self.thick, doors) {
                // On top of it, or against its side: whichever is nearer.
                if under < deep.min(0.12) {
                    touch(self, Vec3::Y, under);
                } else {
                    touch(self, Vec3::new(way.x, 0.0, way.y), deep + self.thick);
                }
            }
        }
        // (A little may stay: pushed out altogether it would tremble.)
        const SLACK: f32 = 0.001;
        if out.length() > SLACK {
            self.at += out * 0.35;
        }
        let lively = self.vel.length() + self.spin.length() * self.reach.min(0.3);
        self.still = if lively < STILL { self.still + STEP } else { 0.0 };
        if self.still > SLEEPY_SECONDS {
            (self.asleep, self.vel, self.spin) = (true, Vec3::ZERO, Vec3::ZERO);
        }
        hardest
    }

    /// Somebody walks into it: a pillar from the floor up, `wide` thick.
    fn shoved(&mut self, by: &Shove) {
        if self.at.y - self.reach > by.high {
            return;
        }
        let off = Vec2::new(self.at.x, self.at.z) - by.at;
        if off.length() > by.wide + self.reach {
            return;
        }
        // The point of it that is deepest in them.
        let deepest = self.skin.iter().map(|p| self.turn * *p).filter(|p| self.at.y + p.y < by.high).map(|p| (p, Vec2::new(self.at.x + p.x, self.at.z + p.z) - by.at)).min_by(|a, b| a.1.length_squared().total_cmp(&b.1.length_squared()));
        let Some((arm, near)) = deepest else { return };
        let deep = by.wide + self.thick - near.length();
        if deep <= 0.0 {
            return;
        }
        // (Pushed the way from them to its middle, or it would be drawn through between their feet.)
        let way = (off.normalize_or(Vec2::X) * 0.7 + near.normalize_or(Vec2::X) * 0.3).normalize_or(Vec2::X);
        let normal = Vec3::new(way.x, 0.0, way.y);
        let wants = by.vel.dot(way).max(0.0) * 1.15 + deep * 5.0;
        let lacks = wants - self.speed_at(arm).dot(normal);
        self.wake();
        if lacks > 0.0 {
            // A foot lifts a little what it meets.
            self.blow(arm, (normal + Vec3::Y * 0.18) * lacks * self.heft(arm, normal));
            self.vel = self.vel.clamp_length_max(6.0);
            self.spin = self.spin.clamp_length_max(24.0);
        }
    }
}

/// Somebody who walks about among all that.
pub struct Shove {
    pub at: Vec2,
    pub vel: Vec2,
    pub wide: f32,
    pub high: f32,
}

/// A chain from the ceiling, as points that keep their distance, and what is at its end.
pub struct Hung {
    points: Vec<Vec3>,
    before: Vec<Vec3>,
    link: f32,
    pub end: End,
}

#[derive(Clone, Copy, PartialEq)]
pub enum End {
    Hook,
    Lamp,
    Cage,
}

impl Hung {
    fn new(from: Vec3, long: f32, end: End) -> Self {
        const LINKS: usize = 9;
        let link = long / LINKS as f32;
        let points: Vec<Vec3> = (0..=LINKS).map(|i| from - Vec3::Y * link * i as f32).collect();
        Self { before: points.clone(), points, link, end }
    }
    fn tip(&self) -> Vec3 {
        self.points[self.points.len() - 1]
    }
    fn step(&mut self, shoves: &[Shove], draught: Vec3) {
        let last = self.points.len() - 1;
        for i in 1..=last {
            let way = (self.points[i] - self.before[i]) * 0.9975;
            self.before[i] = self.points[i];
            self.points[i] += way + (Vec3::NEG_Y * FALL + draught * i as f32 / last as f32) * STEP * STEP;
            for by in shoves {
                let off = Vec2::new(self.points[i].x, self.points[i].z) - by.at;
                let wide = by.wide * 0.75 + if i == last { 0.08 } else { 0.0 };
                if self.points[i].y < by.high && off.length() < wide {
                    let out = off.normalize_or(Vec2::X) * (wide - off.length()) * 0.4;
                    self.points[i] += Vec3::new(out.x, 0.0, out.y);
                }
            }
        }
        // (What is at the end is heavy: the chain gives way, not it.)
        for _ in 0..10 {
            for i in 0..last {
                let off = self.points[i + 1] - self.points[i];
                let wrong = off * (1.0 - self.link / off.length().max(1e-5));
                let (up, down) = if i == 0 { (0.0, 1.0) } else if i + 1 == last { (0.85, 0.15) } else { (0.5, 0.5) };
                self.points[i] += wrong * up;
                self.points[i + 1] -= wrong * down;
            }
        }
    }
    fn blow(&mut self, by: Vec3) {
        let last = self.points.len() - 1;
        for i in 1..=last {
            self.before[i] -= by * STEP * i as f32 / last as f32;
        }
    }
}

/// Something on a spring: it follows, a little late and a little too far.
#[derive(Default, Clone, Copy)]
pub struct Spring {
    pub at: Vec3,
    pub vel: Vec3,
}

impl Spring {
    pub fn step(&mut self, to: Vec3, stiff: f32, damp: f32, dt: f32) {
        // (In small pieces: a stiff spring breaks loose in long ones.)
        let pieces = (dt / STEP).ceil().max(1.0);
        let dt = dt / pieces;
        for _ in 0..pieces as usize {
            self.vel += ((to - self.at) * stiff - self.vel * damp) * dt;
            self.at += self.vel * dt;
        }
    }
}

#[derive(Default)]
pub struct Loose {
    pub bodies: Vec<Body>,
    pub hung: Vec<Hung>,
    /// What is heard of it in this frame: where, what, and how hard (0..1).
    pub heard: Vec<(Vec3, Noise, f32)>,
    owed: f32,
    time: f32,
}

impl Loose {
    /// What was left lying about in each room. The same every time.
    pub fn new(place: &Place) -> Self {
        let mut rng = Rng::new(77 + place.level as u64);
        let mut all = Self::default();
        for y in 0..place.deep {
            for x in 0..place.wide {
                let at = middle(x, y);
                let kind = place.room(x, y);
                match place.tile(x, y) {
                    Tile::Floor => {}
                    // On tables there are bottles and cans still.
                    Tile::Stuff(stuff @ (Stuff::Table | Stuff::LongTable)) => {
                        // (Across from each other: they must not push one another off.)
                        let turn = rng.range(0.0, PI);
                        for i in 0..2 {
                            let sort = [Sort::Bottle, Sort::Can, Sort::Candlestick][rng.below(3)];
                            let out = Vec2::from_angle(turn + PI * i as f32) * rng.range(0.15, 0.3);
                            all.put(sort, at + out, stuff.high(), false, &mut rng);
                        }
                        continue;
                    }
                    _ => continue,
                }
                let taken = |p: &Vec2| p.distance(at) < 0.5;
                if place.start.distance(at) < TILE || place.weapons.iter().any(|(p, _)| taken(p)) || place.batteries.iter().any(taken) || place.stands.iter().any(|s| (*s + place.front(*s) * TILE).distance(at) < 0.5) {
                    continue;
                }
                let sorts: &[Sort] = match kind {
                    Kind::Kitchen => &[Sort::Can, Sort::Can, Sort::Bottle, Sort::Chair],
                    Kind::Dining => &[Sort::Chair, Sort::Candlestick, Sort::Bottle],
                    Kind::Library | Kind::Music => &[Sort::Book, Sort::Book, Sort::Chair, Sort::Candlestick],
                    Kind::Nursery => &[Sort::Ball, Sort::Block, Sort::Block, Sort::Block],
                    Kind::Bathroom => &[Sort::Bucket, Sort::Bottle],
                    Kind::Bedroom => &[Sort::Book, Sort::Bottle, Sort::Chair],
                    Kind::Storeroom | Kind::Conservatory => &[Sort::Bucket, Sort::Can, Sort::Bottle],
                    Kind::Cellar => &[Sort::Bottle, Sort::Bottle, Sort::Bucket],
                    Kind::Crypt => &[Sort::Skull, Sort::Skull, Sort::Candlestick],
                    Kind::Ward => &[Sort::Chair, Sort::Ball, Sort::Block, Sort::Bucket],
                    Kind::Chapel => &[Sort::Book, Sort::Candlestick, Sort::Chair],
                    Kind::Hall | Kind::Passage | Kind::Gallery => &[Sort::Candlestick, Sort::Bottle, Sort::Chair],
                };
                let many = if matches!(kind, Kind::Passage | Kind::Gallery | Kind::Hall) { 0.16 } else { 0.30 };
                if !rng.chance(many) {
                    continue;
                }
                let sort = sorts[rng.below(sorts.len())];
                let more = if matches!(sort, Sort::Block | Sort::Can | Sort::Bottle | Sort::Book) { 1 + rng.below(2) } else { 1 };
                let heap = at + Vec2::new(rng.range(-0.6, 0.6), rng.range(-0.6, 0.6));
                for i in 0..more {
                    let off = Vec2::from_angle(i as f32 * 2.4 + rng.range(0.0, 0.6)) * 0.22 * i as f32;
                    all.put(sort, heap + off, 0.0, true, &mut rng);
                }
            }
        }
        // Chains, where they would be: above what is cooked, stored and buried, and lamps in passages.
        for y in 0..place.deep {
            for x in 0..place.wide {
                if place.tile(x, y) != Tile::Floor {
                    continue;
                }
                let from = |rng: &mut Rng| { let p = middle(x, y) + Vec2::new(rng.range(-0.5, 0.5), rng.range(-0.5, 0.5)); Vec3::new(p.x, crate::scene::HIGH - 0.02, p.y) };
                match place.room(x, y) {
                    Kind::Kitchen | Kind::Storeroom | Kind::Cellar | Kind::Crypt | Kind::Ward if rng.chance(0.11) => {
                        let end = if rng.chance(0.25) { End::Cage } else { End::Hook };
                        all.hung.push(Hung::new(from(&mut rng), rng.range(1.5, 2.1), end));
                    }
                    Kind::Passage | Kind::Gallery | Kind::Hall if x % 6 == 1 && y % 4 == 3 => all.hung.push(Hung::new(from(&mut rng), 1.0, End::Lamp)),
                    _ => {}
                }
            }
        }
        all
    }

    fn put(&mut self, sort: Sort, at: Vec2, floor: f32, lies: bool, rng: &mut Rng) {
        let half = sort.about().half;
        // Some of it stands, some fell long ago.
        let fell = lies && !matches!(sort, Sort::Book | Sort::Ball | Sort::Block | Sort::Skull) && rng.chance(0.4);
        let yaw = Quat::from_rotation_y(rng.range(0.0, TAU));
        let (turn, high) = if fell { (yaw * Quat::from_rotation_z(PI * 0.5), half.x) } else { (yaw, half.y) };
        let mut body = Body::new(sort, Vec3::new(at.x, floor + high + 0.004, at.y), turn);
        // (What lies does so on whatever it touches first: it finds out when somebody comes near.)
        body.asleep = !fell;
        self.bodies.push(body);
    }

    pub fn drop(&mut self, body: Body) {
        const MOST: usize = 160;
        if self.bodies.len() < MOST {
            self.bodies.push(body);
        }
    }

    /// An arm goes by there and takes along what is in its way.
    pub fn struck(&mut self, from: Vec3, way: Vec3, reach: f32) {
        for body in &mut self.bodies {
            let off = body.at - from;
            if off.length() < reach + body.reach && off.normalize_or_zero().dot(way) > 0.45 {
                let hit = 3.2 / body.light.max(0.4);
                let arm = (from - body.at).normalize_or_zero() * body.reach * 0.6 + Vec3::Y * 0.04;
                body.wake();
                body.blow(arm, (way + Vec3::Y * 0.35).normalize() * hit);
                body.spin = body.spin.clamp_length_max(24.0);
            }
        }
        for hung in &mut self.hung {
            let off = hung.tip() - from;
            if off.length() < reach + 0.5 && off.normalize_or_zero().dot(way) > 0.2 {
                hung.blow(way * 3.0);
            }
        }
    }

    /// The house itself trembles: 1 is the front door.
    pub fn quake(&mut self, how: f32, rng: &mut Rng) {
        for hung in &mut self.hung {
            hung.blow(Vec3::new(rng.range(-1.0, 1.0), 0.0, rng.range(-1.0, 1.0)) * how);
        }
        for body in self.bodies.iter_mut().filter(|body| body.at.y > 0.4 || body.sort == Sort::Ball) {
            body.wake();
            body.vel += Vec3::new(rng.range(-0.4, 0.4), rng.range(0.2, 0.7), rng.range(-0.4, 0.4)) * how;
            body.spin += Vec3::new(rng.range(-2.0, 2.0), 0.0, rng.range(-2.0, 2.0)) * how;
        }
    }

    pub fn step(&mut self, place: &Place, doors: &[bool], shoves: &[Shove], eye: Vec2, dt: f32) {
        self.heard.clear();
        self.owed += dt;
        self.time += dt;
        let near = |p: Vec3| Vec2::new(p.x, p.z).distance(eye) < REACH_METRES;
        for _ in 0..MOST_STEPS {
            if self.owed < STEP {
                break;
            }
            self.owed -= STEP;
            for body in self.bodies.iter_mut().filter(|b| near(b.at)) {
                for by in shoves {
                    body.shoved(by);
                }
                if body.asleep {
                    continue;
                }
                let hard = body.step(place, doors);
                body.hush -= STEP;
                if hard > HEARD && body.hush <= 0.0 {
                    body.hush = 0.09;
                    self.heard.push((body.at, body.sort.about().noise, (hard / 4.5).min(1.0)));
                }
            }
            self.meet();
            // The house is never quite without a draught.
            for (i, hung) in self.hung.iter_mut().enumerate().filter(|(_, h)| near(h.points[0])) {
                let t = self.time * 0.7 + i as f32 * 2.1;
                hung.step(shoves, Vec3::new(t.sin(), 0.0, (t * 0.83).cos()) * 0.12);
            }
        }
        // (After a hitch it does not hurry.)
        self.owed = self.owed.min(STEP);
    }

    /// Things against things. (As balls that fit in them: nobody sees the difference in the dark.)
    fn meet(&mut self) {
        for i in 0..self.bodies.len() {
            if self.bodies[i].asleep {
                continue;
            }
            for j in 0..self.bodies.len() {
                if i == j || (j < i && !self.bodies[j].asleep) {
                    continue;
                }
                let core = |b: &Body| { let h = b.sort.about().half; (h.x + h.y + h.z) / 3.0 };
                let off = self.bodies[j].at - self.bodies[i].at;
                let (a, b) = (core(&self.bodies[i]), core(&self.bodies[j]));
                let deep = a + b - off.length();
                if deep <= 0.0 {
                    continue;
                }
                let normal = off.normalize_or(Vec3::Y);
                let speed = self.bodies[i].speed_at(normal * a) - self.bodies[j].speed_at(-normal * b);
                let into = speed.dot(normal);
                let heft = 1.0 / (self.bodies[i].light + self.bodies[j].light);
                let push = normal * (into.max(0.0) * 1.2 + deep * 2.0) * heft;
                // (Two that only lean on each other let one another sleep.)
                if into < 0.15 && self.bodies[j].asleep {
                    continue;
                }
                self.bodies[i].blow(normal * a, -push);
                self.bodies[j].wake();
                self.bodies[j].blow(-normal * b, push);
            }
        }
    }

    pub fn draw(&self, easel: &mut Easel) {
        let eye = easel.eye.translation;
        for body in self.bodies.iter().filter(|b| b.at.distance(eye) < REACH_METRES + 2.0) {
            easel.put(body.sort.about().shape, Transform::from_translation(body.at).with_rotation(body.turn), Paint::Own);
        }
        for hung in self.hung.iter().filter(|h| h.points[0].distance(eye) < REACH_METRES + 2.0) {
            let mut way = Vec3::NEG_Y;
            for (i, pair) in hung.points.windows(2).enumerate() {
                way = (pair[1] - pair[0]).normalize_or(Vec3::NEG_Y);
                let turn = Quat::from_rotation_arc(Vec3::NEG_Y, way) * Quat::from_rotation_y(i as f32 * PI * 0.5);
                easel.put("chain", Transform::from_translation(pair[0]).with_rotation(turn).with_scale(Vec3::new(1.0, hung.link, 1.0)), Paint::Own);
            }
            let shape = match hung.end {
                End::Hook => "hung hook",
                End::Lamp => "hung lamp",
                End::Cage => "hung cage",
            };
            easel.put(shape, Transform::from_translation(hung.tip()).with_rotation(Quat::from_rotation_arc(Vec3::NEG_Y, way)), Paint::Own);
        }
    }
}

/// All of these are made about their middle, as big as [`About::half`] says.
pub fn shapes(easel: &mut Easel) {
    let mut make = |name: &str, f: &dyn Fn(&mut Sculpt)| {
        let mut s = Sculpt::new();
        f(&mut s);
        easel.shape(name, s);
    };
    make("loose chair", &|s| {
        s.of(Surface::Grain).block(Vec3::Y * -0.01, Vec3::new(0.42, 0.045, 0.42), WOOD * 1.2);
        for (x, z) in [(-0.18, -0.18), (0.18, -0.18), (-0.18, 0.18), (0.18, 0.18)] {
            s.rod(Vec3::new(x, -0.46, z), Vec3::new(x, -0.02, z), 0.016, 0.022, WOOD);
            if z > 0.0 {
                s.rod(Vec3::new(x, 0.0, z), Vec3::new(x, 0.46, z + 0.03), 0.02, 0.016, WOOD);
            }
        }
        for y in [0.18, 0.30, 0.42] {
            s.block(Vec3::new(0.0, y, 0.195 + y * 0.03), Vec3::new(0.36, 0.05, 0.018), WOOD * 1.2);
        }
        s.rod(Vec3::new(-0.18, -0.30, -0.18), Vec3::new(-0.18, -0.30, 0.18), 0.01, 0.01, WOOD).rod(Vec3::new(0.18, -0.30, -0.18), Vec3::new(0.18, -0.30, 0.18), 0.01, 0.01, WOOD);
    });
    make("loose bottle", &|s| {
        let glass = Vec3::new(0.02, 0.055, 0.03);
        s.wet(Surface::Plain).rod(Vec3::Y * -0.15, Vec3::Y * 0.03, 0.042, 0.042, glass).rod(Vec3::Y * 0.03, Vec3::Y * 0.075, 0.042, 0.016, glass).rod(Vec3::Y * 0.075, Vec3::Y * 0.15, 0.016, 0.015, glass).ring(Vec3::Y * 0.14, Vec3::Y, 0.016, 0.005, glass);
        s.plain().rod(Vec3::Y * -0.10, Vec3::Y * -0.02, 0.0428, 0.0428, SHEET * 0.5);
    });
    make("loose book", &|s| {
        s.of(Surface::Fabric).block(Vec3::Y * 0.021, Vec3::new(0.18, 0.008, 0.25), VELVET).block(Vec3::Y * -0.021, Vec3::new(0.18, 0.008, 0.25), VELVET).block(Vec3::X * -0.087, Vec3::new(0.008, 0.05, 0.25), VELVET);
        s.plain().block(Vec3::X * -0.004, Vec3::new(0.165, 0.035, 0.235), SHEET * 0.8);
    });
    make("loose ball", &|s| {
        s.plain().ball(Vec3::ZERO, Vec3::splat(0.108), Vec3::new(0.30, 0.035, 0.03)).ring(Vec3::ZERO, Vec3::Y, 0.104, 0.008, SHEET).ring(Vec3::ZERO, Vec3::X, 0.104, 0.008, SHEET);
    });
    make("loose block", &|s| {
        s.of(Surface::Grain).block(Vec3::ZERO, Vec3::splat(0.11), Vec3::new(0.30, 0.22, 0.12));
        for (way, ink) in [(Vec3::X, VELVET * 1.3), (Vec3::Y, Vec3::new(0.05, 0.12, 0.2)), (Vec3::Z, Vec3::new(0.08, 0.2, 0.09))] {
            s.plain().block(Vec3::ZERO, Vec3::splat(0.07) + way * 0.042, ink);
        }
    });
    make("loose bucket", &|s| {
        // (Open above: one sees into it when it lies.)
        s.of(Surface::Corroded);
        for (a, out) in around(12) {
            let next = Vec3::new((a + TAU / 12.0).cos(), 0.0, (a + TAU / 12.0).sin());
            let (b, t) = (0.109, 0.138);
            s.plate(&[out * b - Vec3::Y * 0.14, next * b - Vec3::Y * 0.14, next * t + Vec3::Y * 0.14, out * t + Vec3::Y * 0.14], IRON * 3.0);
            s.plate(&[out * t + Vec3::Y * 0.14, next * t + Vec3::Y * 0.14, next * b - Vec3::Y * 0.14, out * b - Vec3::Y * 0.14], IRON * 1.5);
        }
        s.rod(Vec3::Y * -0.14, Vec3::Y * -0.13, 0.108, 0.108, IRON * 2.0).ring(Vec3::Y * 0.138, Vec3::Y, 0.138, 0.006, IRON * 3.0);
    });
    make("loose can", &|s| {
        s.of(Surface::Corroded).rod(Vec3::Y * -0.06, Vec3::Y * 0.06, 0.043, 0.043, IRON * 4.0).ring(Vec3::Y * 0.057, Vec3::Y, 0.043, 0.003, IRON * 6.0).ring(Vec3::Y * -0.057, Vec3::Y, 0.043, 0.003, IRON * 6.0);
        s.plain().rod(Vec3::Y * -0.04, Vec3::Y * 0.04, 0.0438, 0.0438, VELVET);
    });
    make("loose candlestick", &|s| {
        s.wet(Surface::Plain).rod(Vec3::Y * -0.16, Vec3::Y * -0.14, 0.06, 0.05, BRASS).rod(Vec3::Y * -0.14, Vec3::Y * 0.05, 0.014, 0.011, BRASS).ball(Vec3::Y * -0.05, Vec3::splat(0.022), BRASS).rod(Vec3::Y * 0.05, Vec3::Y * 0.065, 0.03, 0.034, BRASS);
        s.plain().rod(Vec3::Y * 0.065, Vec3::Y * 0.16, 0.014, 0.012, SHEET);
    });
    make("loose skull", &|s| {
        let bone = Vec3::new(0.26, 0.23, 0.17);
        s.ball(Vec3::new(0.0, 0.02, 0.012), Vec3::new(0.07, 0.066, 0.082), bone).ball(Vec3::new(0.0, -0.035, -0.045), Vec3::new(0.045, 0.045, 0.045), bone).block(Vec3::new(0.0, -0.075, -0.05), Vec3::new(0.055, 0.02, 0.05), bone * 0.8);
        for side in [-1.0, 1.0] {
            s.ball(Vec3::new(side * 0.027, 0.004, -0.068), Vec3::new(0.018, 0.018, 0.014), Vec3::splat(0.004));
        }
        s.ball(Vec3::new(0.0, -0.028, -0.085), Vec3::new(0.007, 0.012, 0.008), Vec3::splat(0.004));
    });
    // What is left of a weapon that was used.
    make("loose knife", &|s| {
        s.of(Surface::Grain).rod(Vec3::Y * -0.12, Vec3::Y * 0.01, 0.014, 0.012, WOOD);
        s.plain().block(Vec3::Y * 0.015, Vec3::new(0.05, 0.01, 0.02), BRASS);
        s.wet(Surface::Sheet).plate(&[Vec3::new(-0.015, 0.02, 0.002), Vec3::new(0.015, 0.02, 0.002), Vec3::new(0.015, 0.09, 0.002), Vec3::new(-0.015, 0.12, 0.002)], Vec3::splat(0.4)).plate(&[Vec3::new(-0.015, 0.12, -0.002), Vec3::new(0.015, 0.09, -0.002), Vec3::new(0.015, 0.02, -0.002), Vec3::new(-0.015, 0.02, -0.002)], Vec3::splat(0.4));
    });
    make("loose poker", &|s| {
        s.of(Surface::Grime).rod(Vec3::Y * -0.3, Vec3::new(0.0, 0.05, 0.0), 0.011, 0.01, IRON * 2.0).rod(Vec3::Y * 0.05, Vec3::new(0.12, 0.27, 0.0), 0.01, 0.009, IRON * 2.0).ring(Vec3::Y * -0.3, Vec3::Z, 0.026, 0.008, BRASS);
    });
    // One link, 1 long, downwards.
    make("chain", &|s| {
        s.of(Surface::Corroded).rod(Vec3::new(-0.012, 0.0, 0.0), Vec3::new(-0.012, -1.0, 0.0), 0.004, 0.004, IRON * 2.5).rod(Vec3::new(0.012, 0.0, 0.0), Vec3::new(0.012, -1.0, 0.0), 0.004, 0.004, IRON * 2.5);
    });
    make("hung hook", &|s| {
        s.of(Surface::Corroded).rod(Vec3::ZERO, Vec3::Y * -0.10, 0.009, 0.009, IRON * 2.5);
        let at = |a: f32| Vec3::new(0.05 - a.cos() * 0.05, -0.10 - a.sin() * 0.055, 0.0);
        for i in 0..8 {
            s.rod(at(i as f32 * 0.5), at((i + 1) as f32 * 0.5), 0.009 - i as f32 * 0.0008, 0.0082 - i as f32 * 0.0008, IRON * 2.5);
        }
    });
    make("hung lamp", &|s| {
        s.of(Surface::Corroded).rod(Vec3::ZERO, Vec3::Y * -0.10, 0.02, 0.05, IRON * 2.0).rod(Vec3::Y * -0.22, Vec3::Y * -0.10, 0.21, 0.05, IRON * 2.0).ring(Vec3::Y * -0.22, Vec3::Y, 0.21, 0.008, BRASS);
        // Its bulb has long been dead.
        s.wet(Surface::Plain).ball(Vec3::Y * -0.24, Vec3::new(0.035, 0.05, 0.035), Vec3::splat(0.03));
    });
    make("hung cage", &|s| {
        s.of(Surface::Corroded).ring(Vec3::Y * -0.02, Vec3::Z, 0.02, 0.004, IRON * 2.0);
        for (_, out) in around(10) {
            s.rod(Vec3::Y * -0.04, out * 0.13 + Vec3::Y * -0.14, 0.004, 0.004, BRASS * 0.6).rod(out * 0.13 + Vec3::Y * -0.14, out * 0.13 + Vec3::Y * -0.38, 0.004, 0.004, BRASS * 0.6);
        }
        s.rod(Vec3::Y * -0.40, Vec3::Y * -0.38, 0.135, 0.135, IRON * 2.0).ring(Vec3::Y * -0.14, Vec3::Y, 0.13, 0.005, BRASS * 0.6);
        // Whatever sang in there.
        s.ball(Vec3::new(0.03, -0.37, 0.01), Vec3::new(0.045, 0.014, 0.025), Vec3::splat(0.03));
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: [Sort; 12] = [Sort::Chair, Sort::Bottle, Sort::Book, Sort::Ball, Sort::Block, Sort::Bucket, Sort::Can, Sort::Candlestick, Sort::Skull, Sort::Lock, Sort::Knife, Sort::Poker];

    fn run(loose: &mut Loose, place: &Place, shoves: &[Shove], seconds: f32) {
        (0..(seconds * 60.0) as usize).for_each(|_| loose.step(place, &[], shoves, place.start, 1.0 / 60.0));
    }

    #[test]
    fn everything_falls_and_comes_to_rest_on_the_floor() {
        let place = Place::default();
        for sort in ALL {
            for i in 0..6 {
                let turn = Quat::from_euler(EulerRot::XYZ, i as f32, i as f32 * 1.7, i as f32 * 0.6);
                let at = Vec3::new(place.start.x, 1.2, place.start.y);
                let mut loose = Loose::default();
                loose.drop(Body::new(sort, at, turn).moving(Vec3::new(0.8, 0.0, -0.5), Vec3::new(3.0, 1.0, -4.0)));
                run(&mut loose, &place, &[], 9.0);
                let body = &loose.bodies[0];
                let lowest = body.skin.iter().map(|p| (body.at + body.turn * *p).y - body.thick).fold(f32::MAX, f32::min);
                assert!(body.asleep || body.vel.length() < 0.25, "{sort:?} {i} is still going: {} {}", body.vel, body.spin);
                assert!(lowest.abs() < 0.02, "{sort:?} {i} is {lowest} above the floor");
            }
        }
    }

    #[test]
    fn a_chair_falls_over_when_somebody_runs_into_it() {
        let place = Place::default();
        let mut loose = Loose::default();
        let at = place.start;
        loose.drop(Body::new(Sort::Chair, Vec3::new(at.x, 0.475, at.y), Quat::IDENTITY));
        run(&mut loose, &place, &[], 1.0);
        assert!((loose.bodies[0].turn * Vec3::Y).y > 0.99, "it does not even stand");
        for i in 0..40 {
            let vel = Vec2::new(4.4, 0.0);
            let shove = Shove { at: at + Vec2::new(-1.2, 0.0) + vel * i as f32 / 60.0, vel, wide: 0.35, high: 1.7 };
            loose.step(&place, &[], &[shove], at, 1.0 / 60.0);
        }
        let heard = loose.heard.len();
        run(&mut loose, &place, &[], 4.0);
        let chair = &loose.bodies[0];
        assert!((chair.turn * Vec3::Y).y < 0.7, "it stands as before ({heard})");
        assert!(chair.at.x > at.x + 0.3 && chair.asleep);
    }

    #[test]
    fn nothing_gets_out_of_the_house_and_tables_hold() {
        for level in 0..crate::place::LEVELS.len() {
            let place = Place::level(level);
            let mut loose = Loose::new(&place);
            assert!(loose.bodies.len() > 25 && loose.bodies.len() < 160, "{}", loose.bodies.len());
            let on_tables: Vec<usize> = loose.bodies.iter().enumerate().filter(|(_, b)| b.at.y > 0.7).map(|(i, _)| i).collect();
            let mut rng = Rng::new(5);
            for body in &mut loose.bodies {
                body.wake();
            }
            for _ in 0..240 {
                loose.step(&place, &[], &[], loose.bodies[rng.below(loose.bodies.len())].at.xz(), 1.0 / 60.0);
            }
            for i in &on_tables {
                let (body, (x, y)) = (&loose.bodies[*i], Place::under(loose.bodies[*i].at.xz()));
                assert!(body.at.y > 0.7, "{:?} fell off a table by itself, to {} ({:?}) in level {level}", body.sort, body.at, place.tile(x, y));
            }
            // And now everything is thrown.
            for body in &mut loose.bodies {
                body.wake();
                body.vel = Vec3::new(rng.range(-5.0, 5.0), rng.range(0.0, 3.0), rng.range(-5.0, 5.0));
            }
            for spot in 0..240 {
                let eye = loose.bodies[spot % loose.bodies.len()].at.xz();
                (0..6).for_each(|_| loose.step(&place, &[], &[], eye, 1.0 / 60.0));
            }
            for body in &loose.bodies {
                let (x, y) = Place::under(body.at.xz());
                assert!(body.at.is_finite() && body.at.y > -0.1 && !matches!(place.tile(x, y), Tile::Wall | Tile::Window | Tile::Outside), "{:?} got to {} in level {level}", body.sort, body.at);
            }
        }
    }

    #[test]
    fn chains_swing_and_hold() {
        let mut hung = Hung::new(Vec3::Y * 3.5, 1.8, End::Hook);
        hung.blow(Vec3::X * 2.5);
        let (mut widest, mut long): (f32, f32) = (0.0, 0.0);
        for _ in 0..360 {
            hung.step(&[], Vec3::ZERO);
            widest = widest.max(hung.tip().x.abs());
            long = long.max(hung.tip().distance(Vec3::Y * 3.5));
        }
        assert!(widest > 0.3 && widest < 1.8 && long < 1.8 * 1.06, "{widest} {long}");
    }
}
