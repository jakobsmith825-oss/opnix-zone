//! Cars, trucks and dirt bikes: how they go, slide, jump, drink, wear out and run things over. Driven
//! on the machine of whoever sits behind the wheel.

use super::{
    bag::Item,
    body::{Input, flat, xz},
    chunk::CarKind,
    foe::turn,
    game::{Ask, Blow, Game, News, Tell, Who},
    places::{Places, STEP as UP, What},
};
use crate::data::{cues::Cue, skills::{Perk, Skill}, stuff::{Element, Heap}};
use glam::{IVec2, Vec2, Vec3};
use oz_core::model::Paint;
use serde::{Deserialize, Serialize};

/// All there is to know of a kind.
pub struct Facts {
    pub name: &'static str,
    pub half: Vec3,
    /// Metres a second, every second, and the most it does.
    pub power: f32,
    pub top: f32,
    /// How well it holds the road, and how well it does without one.
    pub grip: f32,
    pub rough: f32,
    pub turn: f32,
    /// Litres.
    pub tank: f32,
    /// How much harder it hits than a small car.
    pub weight: f32,
    /// Where people sit: to the right, up, and back from the middle. The first one drives.
    pub seats: &'static [Vec3],
    /// Metres over the road from which the driver looks: over the wheel, the bars and the bonnet.
    pub eyes: f32,
    /// Kilograms that go in the back.
    pub boot: f32,
}

static FACTS: [Facts; 5] = [
    Facts { name: "HATCHBACK", eyes: 1.23, half: Vec3::new(0.86, 0.72, 1.95), power: 8.5, top: 26.0, grip: 7.5, rough: 0.5, turn: 1.9, tank: 32.0, weight: 1.0, boot: 90.0, seats: &[Vec3::new(-0.38, 0.35, -0.1), Vec3::new(0.38, 0.35, -0.1), Vec3::new(-0.38, 0.35, 0.8), Vec3::new(0.38, 0.35, 0.8)] },
    Facts { name: "PICKUP", eyes: 1.49, half: Vec3::new(0.98, 0.9, 2.45), power: 9.0, top: 25.0, grip: 6.6, rough: 0.82, turn: 1.6, tank: 50.0, weight: 1.5, boot: 220.0, seats: &[Vec3::new(-0.42, 0.6, -0.4), Vec3::new(0.42, 0.6, -0.4), Vec3::new(-0.5, 0.75, 1.3), Vec3::new(0.5, 0.75, 1.3)] },
    Facts { name: "VAN", eyes: 1.66, half: Vec3::new(1.0, 1.12, 2.55), power: 6.8, top: 22.0, grip: 5.8, rough: 0.55, turn: 1.4, tank: 55.0, weight: 1.8, boot: 380.0, seats: &[Vec3::new(-0.45, 0.6, -1.0), Vec3::new(0.45, 0.6, -1.0), Vec3::new(-0.5, 0.55, 0.6), Vec3::new(0.5, 0.55, 0.6)] },
    Facts { name: "TRUCK", eyes: 2.12, half: Vec3::new(1.2, 1.5, 3.7), power: 5.6, top: 20.0, grip: 5.4, rough: 0.75, turn: 1.1, tank: 110.0, weight: 3.4, boot: 900.0, seats: &[Vec3::new(-0.55, 1.05, -2.5), Vec3::new(0.55, 1.05, -2.5), Vec3::new(-0.7, 1.3, 1.0), Vec3::new(0.7, 1.3, 1.0)] },
    Facts { name: "DIRT BIKE", eyes: 1.66, half: Vec3::new(0.36, 0.6, 1.0), power: 13.0, top: 29.0, grip: 7.0, rough: 1.0, turn: 2.5, tank: 11.0, weight: 0.4, boot: 15.0, seats: &[Vec3::new(0.0, 0.42, 0.1), Vec3::new(0.0, 0.5, 0.62)] },
];

impl CarKind {
    pub fn facts(self) -> &'static Facts {
        &FACTS[self as usize]
    }
}
/// Steps in which a train that has hit somebody's car does not hurt whoever sits in it again.
const TRAIN_AGAIN: u64 = 180;

/// Steps between two sounds of a horn that is held down: about as long as one lasts.
const HONK_STEPS: u64 = 36;
/// Metres a car's horn carries.
const HONK_CARRIES: f32 = 120.0;
/// Metres from which the train warns whoever is ahead of it, and steps from one warning to the next.
const TRAIN_WARNS: f32 = 130.0;
const TRAIN_BLOWS: u64 = 60 * 8;
/// What can be worn out, in the order it is kept.
pub const PARTS: [&str; 4] = ["ENGINE", "TYRES", "BATTERY", "BODY"];
const ENGINE: usize = 0;
pub(super) const TYRES: usize = 1;
pub(super) const BATTERY: usize = 2;
pub(super) const BODY: usize = 3;
/// Below this it does not start.
pub(super) const DEAD: f32 = 0.08;
const DRINKS: f32 = 0.034;
const GRAVITY: f32 = 15.0;
/// How stiff the springs are, how soon they come to rest, and how far they give.
const SPRING: f32 = 130.0;
const DAMPS: f32 = 19.0;
const SAGS: f32 = 0.34;
/// Metres over the ground at which the wheels are still on it.
const TOUCHES: f32 = 0.16;
/// The fastest a slope carries it up or down, in metres a second.
const CLIMBS: f32 = 11.0;
/// How soon it lies as the ground does.
const TILTS: f32 = 7.0;
/// How soon the wheel is over, and back.
const WHEEL_OVER: f32 = 4.5;
const WHEEL_BACK: f32 = 7.5;
/// Of its grip, what it bears sideways in a bend, in metres a second, every second.
const BEARS: f32 = 1.9;
/// How much of its speed something it hits gives back, and how soon it comes round along that.
const BOUNCES: f32 = 0.12;
const SCRAPES: f32 = 3.5;
/// Metres a second at which it comes out of what it is stuck in.
const COMES_OUT: f32 = 1.5;
/// Seconds the ice holds a small car; heavier ones less. A bike it holds for as long as that is quick.
const ICE_HOLDS: f32 = 1.7;
const ICE_LIGHT: f32 = 0.5;
const ICE_QUICK: f32 = 7.0;
/// Metres a second at which something sinks, and how deep it is when nobody stays in it.
const SINKS: f32 = 0.85;
const TOO_DEEP: f32 = 0.7;
/// Of life and of warmth, what a bath costs.
const BATH_HARM: f32 = 14.0;
const BATH_COLD: f32 = 45.0;
/// Seconds without a word after which a car somebody else moves no longer goes on by itself.
const TOLD_WITHIN: f32 = 0.25;
/// Metres a second from which a bump moves a car that stands there.
const PUSHES: f32 = 0.8;
/// Metres a second from which something in the way is run over.
const RAMS: f32 = 3.0;

/// Where a car is and how it lies: at a step of the rules, or as it is drawn between two of them.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Lies { pub at: Vec3, pub yaw: f32, pub pitch: f32, pub roll: f32 }

impl Lies {
    /// How it is turned.
    pub fn turned(&self) -> glam::Quat {
        glam::Quat::from_euler(glam::EulerRot::YXZ, self.yaw, self.pitch, self.roll)
    }
    /// A place of the car's own, in the world.
    pub fn out(&self, p: Vec3) -> Vec3 {
        self.at + self.turned() * p
    }
    /// Part of the way from here to there.
    pub fn toward(&self, o: &Lies, k: f32) -> Lies {
        Lies { at: self.at.lerp(o.at, k), yaw: self.yaw + turn(self.yaw, o.yaw) * k, pitch: self.pitch + (o.pitch - self.pitch) * k, roll: self.roll + (o.roll - self.roll) * k }
    }
}

/// One car.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Car {
    pub id: u32,
    pub kind: CarKind,
    pub at: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub roll: f32,
    /// Where it is going, whatever way it points.
    pub vel: Vec2,
    pub rise: f32,
    pub fuel: f32,
    /// How good each of [`PARTS`] is, from 0 to 1.
    pub parts: [f32; 4],
    pub seats: [Option<Who>; 4],
    pub steer: f32,
    pub lamps: bool,
    pub honks: bool,
    pub skids: f32,
    pub paint: Paint2,
    pub heaps: Vec<u16>,
    pub items: Vec<Item>,
    /// Somebody has driven or mended it: it is kept.
    pub used: bool,
    /// Where it was found.
    pub spot: Option<(IVec2, u16)>,
}

/// The color of a car, as a number into [`Paint2::all`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Paint2(pub u8);
impl Paint2 {
    pub fn paint(self) -> Paint {
        [Paint::Rust, Paint::Mustard, Paint::Teal, Paint::Linen, Paint::Navy, Paint::Olive, Paint::Coral][usize::from(self.0) % 7]
    }
}

impl Car {
    /// Where the middle of the steering wheel is, as the car sees it: below the eyes, so that the road is
    /// seen over it.
    pub fn wheel_at(kind: CarKind) -> Vec3 {
        kind.facts().seats[0] + Vec3::new(0.0, 0.45, -0.52)
    }
    pub fn new(id: u32, kind: CarKind, at: Vec3, yaw: f32, state: f32) -> Self {
        let n = (at.x * 3.1 + at.z * 7.7) as i32;
        let r = |k: i32| oz_core::noise::hash3(n, k, id as i32);
        let part = |k: i32| (state * (0.45 + 0.75 * r(k))).clamp(0.0, 1.0);
        Self {
            id, kind, at, yaw, pitch: 0.0, roll: 0.0, vel: Vec2::ZERO, rise: 0.0, fuel: kind.facts().tank * state * (0.1 + 0.5 * r(1)), parts: [part(2), part(3), part(4), part(5).max(0.3)], seats: [None; 4], steer: 0.0, lamps: false, honks: false, skids: 0.0, paint: Paint2((r(6) * 7.0) as u8), heaps: Vec::new(), items: Vec::new(),
            used: false, spot: None,
        }
    }
    pub fn half(&self) -> Vec3 {
        self.kind.facts().half
    }
    pub fn runs(&self) -> bool {
        self.parts[..3].iter().all(|p| *p > DEAD) && self.fuel > 0.0
    }
    /// Why it does not.
    pub fn wrong(&self) -> Option<&'static str> {
        if self.fuel <= 0.0 { Some("NO FUEL") } else { (0..3).find(|i| self.parts[*i] <= DEAD).map(|i| ["THE ENGINE IS GONE", "THE TYRES ARE GONE", "THE BATTERY IS FLAT"][i]) }
    }
    /// Metres a second, ahead.
    pub fn pace(&self) -> f32 {
        self.vel.dot(flat(self.yaw))
    }
    /// A place of the car's own, in the world.
    pub fn out(&self, p: Vec3) -> Vec3 {
        self.lies().out(p)
    }
    pub fn seat_at(&self, n: u8) -> Vec3 {
        self.out(self.kind.facts().seats.get(usize::from(n)).copied().unwrap_or(Vec3::Y))
    }

    /// Where it is and how it lies.
    pub fn lies(&self) -> Lies {
        Lies { at: self.at, yaw: self.yaw, pitch: self.pitch, roll: self.roll }
    }
    /// The first thing that is in the way of either end of it, were it moved by so much.
    fn meets(&self, places: &Places, by: Vec2) -> Option<What> {
        let half = self.half();
        let ahead = flat(self.yaw) * (half.z - half.x);
        [ahead, -ahead].iter().find_map(|e| {
            let p = self.at + Vec3::new(e.x + by.x, UP, e.y + by.y);
            places.blocked(p, half.x * 0.92, (half.y * 2.0 - UP).max(0.5))
        })
    }

    /// Whether it can stand there: nothing sticks into it.
    pub fn fits(&self, places: &Places) -> bool {
        self.meets(places, Vec2::ZERO).is_none()
    }

    /// Where the eyes of whoever sits there are, as the car sees it.
    pub fn eyes(&self, seat: u8) -> Vec3 {
        let f = self.kind.facts();
        let at = f.seats.get(usize::from(seat)).copied().unwrap_or(f.seats[0]);
        at + Vec3::Y * (f.eyes - f.seats[0].y)
    }

    /// One step of driving. Returns how hard it hit something, and what.
    #[allow(clippy::too_many_arguments)]
    pub fn drive(&mut self, places: &Places, gas: f32, brake: f32, steer: f32, slide: bool, ground: Paint, dt: f32) -> (f32, Option<What>) {
        let f = self.kind.facts();
        let ahead = flat(self.yaw);
        let floor = self.floor(places);
        let on = self.at.y <= floor.0 + TOUCHES;
        let rough = match ground { Paint::Slate | Paint::Metal | Paint::Planks => 1.0, Paint::Haze | Paint::White => f.rough * 0.62, _ => f.rough };
        let tyres = 0.45 + 0.55 * self.parts[TYRES];
        let runs = self.runs() && self.seats[0].is_some();
        let mut pace = self.vel.dot(ahead);
        let mut side = self.vel - ahead * pace;
        if on {
            let power = if runs { f.power * (0.5 + 0.5 * self.parts[ENGINE]) * (0.55 + 0.45 * rough) } else { 0.0 };
            let top = f.top * (0.65 + 0.35 * self.parts[ENGINE]) * (0.62 + 0.38 * rough);
            pace += gas * power * (1.0 - (pace / top).clamp(0.0, 1.0).powi(2)) * dt;
            if brake > 0.0 {
                // First it stops, then it goes back.
                if pace > 0.4 { pace = (pace - brake * 15.0 * (0.5 + 0.5 * rough) * dt).max(0.0) } else { pace -= brake * power * 0.6 * (1.0 + pace / 8.0).max(0.0) * dt }
            }
            pace -= pace * (0.10 + 0.32 * (1.0 - rough)) * dt;
            if gas == 0.0 && brake == 0.0 { pace -= pace.clamp(-1.0, 1.0) * 1.5 * dt }
            // Downhill it goes by itself.
            pace -= self.pitch.sin() * 9.0 * dt * f32::from(u8::from(pace.abs() > 0.3 || self.pitch.abs() > 0.12));
        }
        // A key is all or nothing; a wheel is not. It goes back faster than it goes over.
        let hands = if steer.abs() < self.steer.abs() || steer * self.steer < 0.0 { WHEEL_BACK } else { WHEEL_OVER };
        self.steer += (steer - self.steer) * (1.0 - (-hands * dt).exp());
        // Slow, it turns as tight as its wheels do; fast, as tight as its tyres bear.
        let tight = f.turn * (pace / 5.0).clamp(-1.0, 1.0);
        let bears = f.grip * BEARS / pace.abs().max(1.0);
        let bites = tight.clamp(-bears, bears);
        let by = -self.steer * bites * if on { 1.0 } else { 0.25 } * if slide { 1.35 } else { 1.0 };
        let was_yaw = self.yaw;
        self.yaw += by * dt;
        if self.meets(places, Vec2::ZERO).is_some() {
            // No room to turn, or something was put where it stands: back, or a little out of it.
            self.yaw = was_yaw;
            if self.meets(places, Vec2::ZERO).is_some() {
                let out = (1..=12).flat_map(|r| (0..8).map(move |i| Vec2::from_angle(i as f32 * std::f32::consts::FRAC_PI_4) * r as f32 * 0.12)).find(|by| self.meets(places, *by).is_none());
                if let Some(by) = out { let by = by.clamp_length_max(COMES_OUT * dt); self.at.x += by.x; self.at.z += by.y }
            }
        }
        self.vel = ahead * pace + side;
        // Only so much of it follows round a bend; the rest slides.
        let ahead = flat(self.yaw);
        pace = self.vel.dot(ahead);
        side = self.vel - ahead * pace;
        let grip = f.grip * tyres * rough * if slide { 0.16 } else { 1.0 } * if on { 1.0 } else { 0.05 };
        let was = side.length();
        side *= (-grip * dt).exp();
        self.skids = if on { was } else { 0.0 };
        self.vel = ahead * pace + side;
        self.parts[TYRES] = (self.parts[TYRES] - was * was * 0.000_008 * dt - pace.abs() * (1.0 - rough) * 0.000_004).max(0.0);

        // Where the front and the back of it get to.
        let mut hit = None;
        let mut hard = 0.0;
        let step = self.vel * dt;
        let mut go = step;
        if let Some(what) = self.meets(places, step).filter(|_| self.meets(places, Vec2::ZERO).is_none()) {
            hit = Some(what);
            let (x, z) = (Vec2::new(step.x, 0.0), Vec2::new(0.0, step.y));
            let before = self.vel;
            // It goes on along whatever it scrapes, and comes round to that.
            if self.meets(places, x).is_none() { go = x; self.vel.y *= -BOUNCES } else if self.meets(places, z).is_none() { go = z; self.vel.x *= -BOUNCES } else { go = Vec2::ZERO; self.vel *= -BOUNCES }
            hard = (before - self.vel).length() * 0.8;
            if go != Vec2::ZERO && pace > 2.0 { self.yaw += turn(self.yaw, super::body::toward(go)) * (1.0 - (-SCRAPES * dt).exp()) }
        }
        if hard > 4.5 { self.parts[BODY] = (self.parts[BODY] - (hard - 4.0) * 0.012 / f.weight.sqrt()).max(0.0); self.parts[ENGINE] = (self.parts[ENGINE] - (hard - 4.0) * 0.004).max(0.0) }
        self.at.x += go.x;
        self.at.z += go.y;
        // Up and down, on springs: a kerb is felt and not flown over, a ramp is.
        let (height, pitch, roll) = self.floor(places);
        let was_over = self.at.y > height;
        let climbs = (pitch.tan() * self.pace()).clamp(-CLIMBS, CLIMBS);
        let falls = self.rise - climbs;
        let pushed = SPRING * (height - self.at.y) - DAMPS * falls;
        self.rise += pushed.max(-GRAVITY) * dt;
        self.at.y += self.rise * dt;
        let low = height - SAGS;
        if self.at.y < low { self.at.y = low; self.rise = self.rise.max(climbs) }
        if was_over && self.at.y <= height && falls < -7.5 { hard = hard.max(-falls * 0.45); self.parts[BODY] = (self.parts[BODY] + falls * 0.003).max(0.0) }
        if self.at.y <= height + TOUCHES {
            let k = 1.0 - (-TILTS * dt).exp();
            self.pitch += (pitch - self.pitch) * k;
            let leans = self.steer * bites / f.turn * if self.kind == CarKind::Bike { -0.62 } else { 0.05 };
            self.roll += (roll + leans - self.roll) * k;
        } else {
            self.pitch += (-0.12 - self.pitch) * (1.0 - (-0.8 * dt).exp());
        }
        if self.seats[0].is_some() && runs { self.parts[BATTERY] = (self.parts[BATTERY] + 0.002 * dt).min(1.0) }
        (hard, hit)
    }

    /// Through the ice, nose first.
    fn sinks(&mut self, dt: f32) {
        self.vel *= (-2.2 * dt).exp();
        self.at.x += self.vel.x * dt;
        self.at.z += self.vel.y * dt;
        self.rise += (-SINKS - self.rise) * (1.0 - (-3.0 * dt).exp());
        self.at.y += self.rise * dt;
        self.pitch += (-0.30 - self.pitch) * (1.0 - (-0.9 * dt).exp());
        self.roll += (0.10 - self.roll) * (1.0 - (-0.6 * dt).exp());
        self.parts[ENGINE] = 0.0;
    }

    /// Two that run into each other: both give way, the lighter one more. Returns how hard it was.
    fn bumps(&mut self, o: &mut Car, both: bool) -> f32 {
        if self.at.distance_squared(o.at) > 64.0 || (self.at.y - o.at.y).abs() > 1.6 { return 0.0 }
        // Each is three rounds in a row.
        let rounds = |c: &Car| { let h = c.half(); let along = flat(c.yaw) * (h.z - h.x); ([xz(c.at) - along, xz(c.at), xz(c.at) + along], h.x) };
        let ((a, wide), (b, theirs)) = (rounds(self), rounds(o));
        let deepest = a.iter().flat_map(|p| b.iter().map(move |q| *p - *q)).map(|d| (d, wide + theirs - d.length())).max_by(|x, y| x.1.total_cmp(&y.1));
        let Some((d, deep)) = deepest.filter(|d| d.1 > 0.0) else { return 0.0 };
        let way = d.normalize_or(Vec2::X);
        let (mine, other) = (self.kind.facts().weight, o.kind.facts().weight);
        let share = if both { other / (mine + other) } else { 1.0 };
        self.at.x += way.x * deep * share;
        self.at.z += way.y * deep * share;
        let meet = (self.vel - o.vel).dot(way);
        if both { o.at.x -= way.x * deep * (1.0 - share); o.at.z -= way.y * deep * (1.0 - share) }
        if meet >= 0.0 { return 0.0 }
        let push = -meet * 1.2;
        self.vel += way * push * share;
        if both {
            o.vel -= way * push * (1.0 - share);
            // Hit at a corner, it is turned.
            let ahead = flat(o.yaw);
            o.yaw += (ahead.x * way.y - ahead.y * way.x) * push * 0.012;
        }
        -meet * share
    }

    /// The ground under it: how high, how steep along, and across.
    fn floor(&self, places: &Places) -> (f32, f32, f32) {
        let f = self.kind.facts();
        let ahead = flat(self.yaw);
        let right = Vec2::new(-ahead.y, ahead.x);
        let (l, w) = (f.half.z * 0.72, f.half.x * 0.8);
        let h = |a: f32, b: f32| { let p = ahead * a + right * b; places.support(self.at + Vec3::new(p.x, 0.2, p.y), 0.15, UP) };
        let [fl, fr, bl, br] = [h(l, -w), h(l, w), h(-l, -w), h(-l, w)];
        let (front, back) = ((fl + fr) / 2.0, (bl + br) / 2.0);
        ((front + back) / 2.0, ((front - back) / (2.0 * l)).atan().clamp(-0.7, 0.7), (((fr + br) - (fl + bl)) / (4.0 * w)).atan().clamp(-0.5, 0.5))
    }
}

impl Game {
    pub fn my_car(&self) -> Option<&Car> {
        let (id, _) = self.hero.seat?;
        self.cars.iter().find(|c| c.id == id)
    }

    /// Where whoever sits in one is.
    pub(super) fn ride(&mut self) {
        let Some((id, seat)) = self.hero.seat else { return };
        let Some(c) = self.cars.iter().find(|c| c.id == id) else { self.hero.seat = None; self.hero.at.y = self.hero.at.y.max(self.places.ground(self.hero.at.x, self.hero.at.z)); return };
        let (at, vel, deep) = (c.seat_at(seat), c.vel, self.places.ground(c.at.x, c.at.z) - c.at.y);
        if deep > TOO_DEEP && self.places.ice(c.at) { self.bathes(); return }
        self.hero.at = at - Vec3::Y * 0.35;
        self.hero.vel = Vec3::new(vel.x, 0.0, vel.y);
        self.hero.on_ground = true;
        self.hero.run = false;
        self.hero.crouch = false;
    }

    pub(super) fn drive_step(&mut self, input: &Input, dt: f32) {
        let driving = self.hero.seat.filter(|s| s.1 == 0).map(|s| s.0);
        let (engines, roadie) = (self.hero.skill(Skill::Engines), self.hero.perk(Perk::Roadie) + self.mates.iter().filter(|m| m.pose.roadie && driving.is_some() && m.pose.seat.map(|s| s.0) == driving).count() as f32);
        let mut cars = std::mem::take(&mut self.cars);
        let me = self.me;
        let (mut gone, mut pushed, mut shoves) = (Vec::new(), Vec::new(), Vec::new());
        for n in 0..cars.len() {
            let (before, rest) = cars.split_at_mut(n);
            let Some((c, after)) = rest.split_first_mut() else { continue };
            let mine = driving == Some(c.id);
            // Another's is where they say it is.
            if !mine && (!self.keeps || c.seats[0].is_some_and(|s| s != me)) {
                // Between two tellings it goes on as it went, for as long as there are any.
                let teller = c.seats[0].unwrap_or(0);
                if self.mates.iter().any(|m| m.id == teller && m.since < TOLD_WITHIN) { c.at += Vec3::new(c.vel.x, 0.0, c.vel.y) * dt }
                continue;
            }
            // Through the ice: whoever keeps it says how deep it is.
            let level = self.places.ground(c.at.x, c.at.z);
            let ice = self.places.ice(c.at);
            if ice && (c.at.y < level - 0.12 - SAGS || self.director.ice.get(&c.id).is_some_and(|k| *k >= 1.0)) {
                c.sinks(dt);
                if self.steps.is_multiple_of(9) { self.news.push(News::Sinks { at: Vec3::new(c.at.x, level, c.at.z) }) }
                if self.keeps && c.at.y < level - c.half().y * 2.0 - 0.5 { gone.push(c.id) }
                continue;
            }
            if !mine && c.vel.length() < 0.05 && c.rise.abs() < 0.3 && c.used { c.honks = false; continue }
            if !mine && !c.used { continue }
            let ground = self.surface(c.at);
            let (gas, brake, steer, slide) = if mine { (input.gas, input.brake, input.go.x, input.jump || input.dodge) } else { (0.0, 0.35, 0.0, false) };
            let (mut hard, what) = c.drive(&self.places, gas, brake, steer, slide, ground, dt);
            if mine || c.vel.length() > 0.5 {
                for o in before.iter_mut().chain(after) {
                    let theirs = o.seats[0].is_some_and(|s| s != me);
                    let k = c.bumps(o, !theirs);
                    // Where it goes from there is for whoever keeps the world to say.
                    if k > PUSHES && !theirs { if self.keeps { pushed.push(o.id) } else { shoves.push((o.id, o.vel)) } }
                    hard = hard.max(k);
                }
                // It is hit once, and has a moment to get clear: every wagon after it is the same blow.
                let struck = self.by_train(c);
                if struck > 0.0 && self.steps >= self.train_struck { hard = hard.max(struck); self.train_struck = self.steps + TRAIN_AGAIN }
            }
            if ice { self.on_ice(c, mine, dt) } else { self.director.ice.remove(&c.id); }
            if mine {
                let pace = c.pace().abs();
                c.honks = input.horn && c.parts[BATTERY] > DEAD;
                if input.horn && !c.honks && !self.honked.contains_key(&c.id) {
                    self.honked.insert(c.id, self.steps + HONK_STEPS * 3);
                    self.news.push(News::Toast("THE BATTERY IS FLAT".into()));
                    self.news.push(News::Cue(Cue::Click));
                }
                if input.lamp { c.lamps = !c.lamps; self.news.push(News::Cue(Cue::Click)) }
                c.lamps &= c.parts[BATTERY] > DEAD;
                if c.runs() {
                    let less = (1.0 - 0.022 * engines) * (1.0 - 0.35 * roadie.min(1.0));
                    c.fuel = (c.fuel - (0.12 + gas) * DRINKS * c.kind.facts().tank / 40.0 * less * dt).max(0.0);
                    c.parts[ENGINE] = (c.parts[ENGINE] - 0.00012 * gas * less * dt).max(0.0);
                    if c.fuel <= 0.0 { self.news.push(News::Toast("OUT OF FUEL".into())); self.news.push(News::Cue(Cue::Stall)) }
                }
                self.hero.life.driven += pace * dt;
                if self.steps.is_multiple_of(60) && pace > 3.0 { self.learn(Skill::Engines, pace * 0.012) }
                self.make_noise(if c.runs() { 24.0 + pace * 0.9 + gas * 8.0 } else { 4.0 } + if c.honks { 45.0 } else { 0.0 });
                if hard > 4.5 {
                    self.news.push(News::Crash(hard));
                    self.hero.shake = self.hero.shake.max((hard * 0.05).min(0.9));
                    if hard > 11.0 { let at = c.at; self.hurt((hard - 11.0) * 2.4, at) }
                    match what { Some(What::Placed(k, id)) => self.ask(Ask::Damage { chunk: k, id, harm: hard * 22.0 }), Some(What::Gate(k, n)) => self.ask(Ask::Batter { chunk: k, gate: n, harm: hard * 20.0 }), _ => {} }
                }
                self.runs_over(c, dt);
            }
        }
        // What was pushed is where it was pushed to from now on.
        for c in cars.iter_mut().filter(|c| pushed.contains(&c.id) && !c.used) {
            c.used = true;
            if let Some((chunk, n)) = c.spot.take() { self.change(chunk, |k| if !k.driven.contains(&n) { k.driven.push(n) }) }
        }
        cars.append(&mut self.cars);
        self.cars = cars;
        if self.steps.is_multiple_of(super::cover::LAMPS_EVERY) { self.lamps_drink() }
        for id in gone { self.is_lost(id) }
        for (car, vel) in shoves { self.ask(Ask::Shove { car, vel }) }
        if self.hero.seat.is_some() { self.ride() }
    }

    /// The horns of everybody's cars, and of the train to whoever is ahead of it. Every machine hears for itself.
    pub(super) fn horns_step(&mut self) {
        let (now, ears) = (self.steps, self.hero.at);
        self.honked.retain(|_, next| *next > now);
        for c in self.cars.iter().filter(|c| c.honks && c.seats[0].is_some() && c.at.distance(ears) < HONK_CARRIES) {
            if self.honked.contains_key(&c.id) { continue }
            self.honked.insert(c.id, now + HONK_STEPS);
            self.news.push(if self.hero.seat.is_some_and(|s| s.0 == c.id) { News::Cue(Cue::CarHorn) } else { News::CueAt(Cue::CarHorn, c.at + Vec3::Y) });
        }
        if now < self.train_blew { return }
        if let Some((front, _)) = super::world::train::near(ears, self.clock).next() && front.distance(ears) < TRAIN_WARNS && front.z < ears.z + super::world::train::WAGON.z {
            self.train_blew = now + TRAIN_BLOWS;
            self.news.push(News::CueAt(Cue::TrainHorn, front));
        }
    }

    /// Somebody else has run into it.
    pub(super) fn shoved(&mut self, id: u32, vel: Vec2) {
        let Some(c) = self.cars.iter_mut().find(|c| c.id == id && c.seats[0].is_none()) else { return };
        c.vel = vel;
        let first = !std::mem::replace(&mut c.used, true);
        if let Some((chunk, n)) = c.spot.take() { self.change(chunk, |k| if !k.driven.contains(&n) { k.driven.push(n) }) }
        if first { self.show_car(id) }
    }

    /// What the ice says to that. A bike it bears, for as long as nobody stops.
    fn on_ice(&mut self, c: &Car, mine: bool, dt: f32) {
        let weight = c.kind.facts().weight;
        if weight < ICE_LIGHT && c.vel.length() > ICE_QUICK { return }
        let k = self.director.ice.entry(c.id).or_insert(0.0);
        let was = *k;
        *k += weight.sqrt() / ICE_HOLDS * dt;
        let now = *k;
        let at = Vec3::new(c.at.x, self.places.ground(c.at.x, c.at.z), c.at.z);
        if (was * 4.0).floor() < (now * 4.0).floor() || was == 0.0 { self.news.push(News::Ice { at, how: now }) }
        if mine && was == 0.0 { self.toast(if weight < ICE_LIGHT { "THE ICE CRACKS. KEEP MOVING." } else { "THE ICE CRACKS. GET OFF IT." }) }
        if mine && was < 1.0 && now >= 1.0 { self.toast("THROUGH THE ICE. GET OUT."); self.hero.shake = self.hero.shake.max(0.7) }
    }

    /// Out of a car that is under water, cold and wet.
    fn bathes(&mut self) {
        self.leave_car();
        let at = self.hero.at;
        self.hero.at.y = self.places.ground(at.x, at.z).max(at.y);
        self.hero.life.warmth = (self.hero.life.warmth - BATH_COLD).max(0.0);
        self.news.push(News::Cue(Cue::Splash));
        self.toast("SOAKED. FIND A FIRE.");
        self.hurt(BATH_HARM, at);
    }

    /// It is at the bottom of the lake. What was in the back comes up.
    fn is_lost(&mut self, id: u32) {
        let Some(n) = self.cars.iter().position(|c| c.id == id) else { return };
        let c = self.cars.remove(n);
        self.director.ice.remove(&id);
        let at = Vec3::new(c.at.x, self.places.ground(c.at.x, c.at.z) + 0.3, c.at.z);
        let heaps: Vec<Heap> = crate::data::stuff::Stuff::ALL.into_iter().zip(&c.heaps).filter(|(_, n)| **n > 0).map(|(s, n)| crate::data::stuff::heap(s, *n)).collect();
        if !heaps.is_empty() { self.ask(Ask::Leave { at, heaps }) }
        for (i, item) in c.items.into_iter().enumerate() { let a = i as f32 * 2.4; self.ask(Ask::Toss { at, vel: Vec3::new(a.sin() * 2.2, 3.0, a.cos() * 2.2), item }) }
        self.news.push(News::Sinks { at });
    }

    /// The train does not stop for a car.
    fn by_train(&self, c: &mut Car) -> f32 {
        use super::world::train;
        for (mid, pace) in train::near(c.at, self.clock) {
            let (d, wide) = (c.at - mid, train::WAGON + Vec3::new(c.half().x, 0.0, c.half().z * 0.8));
            if d.x.abs() < wide.x && d.z.abs() < wide.z && c.at.y < mid.y {
                let out = if d.x < 0.0 { -1.0 } else { 1.0 };
                c.at.x = mid.x + out * (wide.x + 0.05);
                c.vel = Vec2::new(out * 7.0, pace * 0.8);
                c.yaw += out * 0.02 * pace;
                return pace * 1.1;
            }
        }
        0.0
    }

    /// Whoever is in the way of it.
    fn runs_over(&mut self, c: &mut Car, _dt: f32) {
        let speed = c.vel.length();
        if speed < RAMS { return }
        let f = c.kind.facts();
        let ahead = flat(c.yaw);
        let right = Vec2::new(-ahead.y, ahead.x);
        let hit: Vec<Blow> = self.foes.iter().filter(|e| e.alive() && e.wild() && e.kind.aloft() == 0.0).filter_map(|e| {
            let d = xz(e.at - c.at);
            let wide = e.kind.facts().wide;
            let (a, b) = (d.dot(ahead), d.dot(right));
            if a.abs() > f.half.z + wide || b.abs() > f.half.x + wide || (e.at.y - c.at.y).abs() > 1.6 || d.dot(c.vel) < 0.0 { return None }
            let harm = speed * speed * 0.9 * f.weight * super::foe::Foe::strength(e.level).powi(2);
            Some(Blow { foe: e.id, harm, shake: speed * f.weight, element: Element::None, takes: false, push: c.vel * 1.15 + right * b.signum() * speed * 0.4, head: false, at: e.middle(), blade: false })
        }).collect();
        for b in hit {
            // Once for each time: it is thrown clear.
            if self.director.run_over.iter().any(|(id, t)| *id == b.foe && self.steps < t + 24) { continue }
            self.director.run_over.retain(|(id, t)| *id != b.foe && self.steps < t + 60);
            self.director.run_over.push((b.foe, self.steps));
            let heavy = self.foes.iter().find(|e| e.id == b.foe).map_or(1.0, |e| e.kind.facts().poise * 0.09);
            c.vel *= (1.0 - heavy * 0.35 / f.weight).clamp(0.15, 0.97);
            c.parts[BODY] = (c.parts[BODY] - 0.006 * heavy).max(0.0);
            self.hero.shake = self.hero.shake.max((0.16 + speed * 0.014 + heavy * 0.05).min(0.6));
            self.news.push(News::Ram { at: b.at, way: Vec3::new(c.vel.x, 2.0, c.vel.y), hard: (speed / 18.0).min(1.0) });
            self.news.push(News::Harm { at: b.at, amount: b.harm, head: false, element: Element::None, foe: b.foe });
            self.cue(Cue::Crunch);
            self.ask(Ask::Blow(b));
        }
    }

    // ---- In and out ----

    pub(super) fn sit(&mut self, who: Who, car: u32, seat: u8) {
        let Some(c) = self.cars.iter_mut().find(|c| c.id == car) else { return };
        let many = c.kind.facts().seats.len();
        let want = usize::from(seat).min(many - 1);
        // Their own seat is free for them too: whoever asks twice stays where they are.
        let Some(free) = std::iter::once(want).chain(0..many).find(|i| c.seats[*i].is_none_or(|w| w == who)) else { self.tell_one(who, Tell::Toast("NO SEAT IS FREE".into())); return };
        for s in &mut c.seats { if *s == Some(who) { *s = None } }
        c.seats[free] = Some(who);
        c.used = true;
        let spot = c.spot.take();
        if let Some((chunk, n)) = spot { self.change(chunk, |k| if !k.driven.contains(&n) { k.driven.push(n) }) }
        self.tell_one(who, Tell::Seat(Some((car, free as u8))));
        self.show_car(car);
    }

    pub(super) fn rise(&mut self, who: Who) {
        let ids: Vec<u32> = self.cars.iter_mut().filter_map(|c| { let n = c.seats.iter().position(|s| *s == Some(who))?; c.seats[n] = None; Some(c.id) }).collect();
        for id in ids { self.show_car(id) }
    }

    pub(super) fn show_car(&mut self, id: u32) {
        if self.mates.is_empty() { return }
        if let Some(c) = self.cars.iter().find(|c| c.id == id).cloned() { self.told.push((None, Tell::Car(Box::new(c)))) }
    }

    pub(super) fn seated(&mut self, s: Option<(u32, u8)>) {
        self.hero.seat = s;
        self.hero.arms.reload = None;
        if let Some((id, seat)) = s {
            let runs = self.cars.iter().find(|c| c.id == id).map(|c| (c.runs(), c.wrong(), c.yaw));
            self.cue(Cue::CarDoor);
            if seat == 0 && let Some((runs, wrong, _)) = runs {
                self.cue(if runs { Cue::Start } else { Cue::Stall });
                if let Some(w) = wrong { self.toast(w) }
                if let Some(c) = self.cars.iter_mut().find(|c| c.id == id) { c.lamps = c.parts[BATTERY] > DEAD }
            }
        }
    }

    /// Out of it, on a side where there is room.
    pub fn leave_car(&mut self) {
        let Some((id, _)) = self.hero.seat.take() else { return };
        self.ask(Ask::Rise);
        self.cue(Cue::CarDoor);
        let Some(c) = self.cars.iter().find(|c| c.id == id).cloned() else { return };
        let out = c.half().x + 0.55;
        let ways = [Vec3::new(-out, 0.3, -0.2), Vec3::new(out, 0.3, -0.2), Vec3::new(0.0, 0.3, c.half().z + 0.6), Vec3::new(0.0, 0.3, -c.half().z - 0.6), Vec3::new(0.0, c.half().y * 2.0 + 0.1, 0.0)];
        // Not through the wall it stands at.
        let from = c.at + Vec3::Y;
        let open = |p: Vec3| { let d = p + Vec3::Y * 0.7 - from; self.places.ray(from, d.normalize_or(Vec3::Y), d.length()).is_none() };
        let to = ways.iter().map(|w| c.out(*w)).find(|p| self.places.blocked(*p, 0.3, 1.75).is_none() && open(*p)).unwrap_or_else(|| c.out(ways[4]));
        self.hero.at = to;
        self.hero.vel = Vec3::ZERO;
        self.hero.on_ground = false;
    }

    /// The next seat that is free.
    pub fn change_seat(&mut self) {
        let Some((id, seat)) = self.hero.seat else { return };
        let Some(c) = self.cars.iter().find(|c| c.id == id) else { return };
        let many = c.kind.facts().seats.len() as u8;
        if let Some(n) = (1..many).map(|k| (seat + k) % many).find(|n| c.seats[usize::from(*n)].is_none()) { self.ask(Ask::Sit { car: id, seat: n }) }
    }

    /// Everything in the back of one.
    pub fn boot(&self, id: u32) -> Option<(&[u16], &[Item])> {
        self.cars.iter().find(|c| c.id == id).map(|c| (c.heaps.as_slice(), c.items.as_slice()))
    }
}

/// What it takes to mend a part, and how much better that makes it.
pub fn fix_price(part: usize) -> Heap {
    use crate::data::stuff::{Stuff, heap};
    match part { ENGINE => heap(Stuff::Parts, 2), TYRES => heap(Stuff::Parts, 1), BATTERY => heap(Stuff::Battery, 1), _ => heap(Stuff::Scrap, 6) }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn open_road() -> (Places, Car) {
        let mut p = Places::new(5);
        // Nothing but flat ground.
        for x in -2..=9 { for z in -2..=2 { let at = IVec2::new(x, z); let mut k = crate::sim::chunk::Chunk::new(at, crate::sim::world::Land::Farms, 1); k.sort(); p.made.insert(at, std::sync::Arc::new(k)); } }
        let mut c = Car::new(1, CarKind::Hatch, Vec3::new(80.0, 0.3, 0.0), -std::f32::consts::FRAC_PI_2, 1.0);
        c.parts = [1.0; 4];
        c.fuel = 30.0;
        c.seats[0] = Some(0);
        (p, c)
    }

    #[test]
    fn a_car_goes_stops_and_turns() {
        let (p, mut c) = open_road();
        for _ in 0..60 * 5 { c.drive(&p, 1.0, 0.0, 0.0, false, Paint::Slate, 1.0 / 60.0); }
        assert!(c.pace() > 12.0, "{}", c.pace());
        assert!(c.at.x > 100.0 && c.at.is_finite());
        let yaw = c.yaw;
        for _ in 0..30 { c.drive(&p, 0.3, 0.0, 1.0, false, Paint::Slate, 1.0 / 60.0); }
        assert!(c.yaw < yaw - 0.2, "right is right");
        for _ in 0..60 * 4 { c.drive(&p, 0.0, if c.pace() > 0.3 { 1.0 } else { 0.0 }, 0.0, false, Paint::Slate, 1.0 / 60.0); }
        assert!(c.pace().abs() < 0.6);
    }

    #[test]
    fn nobody_gets_out_through_a_wall() {
        let mut g = Game::open(crate::sim::game::WorldSave::default(), crate::sim::body::Life::new("X"));
        g.places = open_road().0;
        let at = IVec2::new(1, 0);
        let mut k = crate::sim::chunk::Chunk::new(at, crate::sim::world::Land::Farms, 1);
        let (mid, wide) = (Vec3::new(90.0, 0.0, 30.0), CarKind::Hatch.facts().half.x);
        // A thin wall right along its left side.
        k.solid(Vec3::new(mid.x - wide - 0.24, 0.0, 10.0), Vec3::new(mid.x - wide, 3.0, 50.0), 0);
        k.sort();
        g.places.made.insert(at, std::sync::Arc::new(k));
        g.cars = vec![Car::new(7, CarKind::Hatch, mid, 0.0, 1.0)];
        g.hero.seat = Some((7, 0));
        g.leave_car();
        assert!(g.hero.at.x > mid.x, "{}", g.hero.at);
    }

    #[test]
    fn without_fuel_it_does_not() {
        let (p, mut c) = open_road();
        c.fuel = 0.0;
        for _ in 0..60 { c.drive(&p, 1.0, 0.0, 0.0, false, Paint::Slate, 1.0 / 60.0); }
        assert!(c.pace().abs() < 0.5);
        assert_eq!(c.wrong(), Some("NO FUEL"));
    }
}
