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
    /// Kilograms that go in the back.
    pub boot: f32,
}

static FACTS: [Facts; 5] = [
    Facts { name: "HATCHBACK", half: Vec3::new(0.86, 0.72, 1.95), power: 8.5, top: 26.0, grip: 7.5, rough: 0.5, turn: 1.9, tank: 32.0, weight: 1.0, boot: 90.0, seats: &[Vec3::new(-0.38, 0.35, -0.1), Vec3::new(0.38, 0.35, -0.1), Vec3::new(-0.38, 0.35, 0.8), Vec3::new(0.38, 0.35, 0.8)] },
    Facts { name: "PICKUP", half: Vec3::new(0.98, 0.9, 2.45), power: 9.0, top: 25.0, grip: 6.6, rough: 0.82, turn: 1.6, tank: 50.0, weight: 1.5, boot: 220.0, seats: &[Vec3::new(-0.42, 0.6, -0.4), Vec3::new(0.42, 0.6, -0.4), Vec3::new(-0.5, 0.75, 1.3), Vec3::new(0.5, 0.75, 1.3)] },
    Facts { name: "VAN", half: Vec3::new(1.0, 1.12, 2.55), power: 6.8, top: 22.0, grip: 5.8, rough: 0.55, turn: 1.4, tank: 55.0, weight: 1.8, boot: 380.0, seats: &[Vec3::new(-0.45, 0.6, -1.0), Vec3::new(0.45, 0.6, -1.0), Vec3::new(-0.5, 0.55, 0.6), Vec3::new(0.5, 0.55, 0.6)] },
    Facts { name: "TRUCK", half: Vec3::new(1.2, 1.5, 3.7), power: 5.6, top: 20.0, grip: 5.4, rough: 0.75, turn: 1.1, tank: 110.0, weight: 3.4, boot: 900.0, seats: &[Vec3::new(-0.55, 1.05, -2.5), Vec3::new(0.55, 1.05, -2.5), Vec3::new(-0.7, 1.3, 1.0), Vec3::new(0.7, 1.3, 1.0)] },
    Facts { name: "DIRT BIKE", half: Vec3::new(0.36, 0.6, 1.0), power: 13.0, top: 29.0, grip: 7.0, rough: 1.0, turn: 2.5, tank: 11.0, weight: 0.4, boot: 15.0, seats: &[Vec3::new(0.0, 0.42, 0.1), Vec3::new(0.0, 0.5, 0.62)] },
];

impl CarKind {
    pub fn facts(self) -> &'static Facts {
        &FACTS[self as usize]
    }
}

/// What can be worn out, in the order it is kept.
pub const PARTS: [&str; 4] = ["ENGINE", "TYRES", "BATTERY", "BODY"];
const ENGINE: usize = 0;
const TYRES: usize = 1;
const BATTERY: usize = 2;
const BODY: usize = 3;
/// Below this it does not start.
const DEAD: f32 = 0.08;
const DRINKS: f32 = 0.034;
const GRAVITY: f32 = 15.0;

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
        self.at + glam::Quat::from_euler(glam::EulerRot::YXZ, self.yaw, self.pitch, self.roll) * p
    }
    pub fn seat_at(&self, n: u8) -> Vec3 {
        self.out(self.kind.facts().seats.get(usize::from(n)).copied().unwrap_or(Vec3::Y))
    }

    /// One step of driving. Returns how hard it hit something, and what.
    #[allow(clippy::too_many_arguments)]
    pub fn drive(&mut self, places: &Places, gas: f32, brake: f32, steer: f32, slide: bool, ground: Paint, dt: f32) -> (f32, Option<What>) {
        let f = self.kind.facts();
        let ahead = flat(self.yaw);
        let floor = self.floor(places);
        let on = self.at.y <= floor.0 + 0.12;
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
        self.steer += (steer - self.steer) * (1.0 - (-9.0 * dt).exp());
        let bites = (pace / 5.0).clamp(-1.0, 1.0) * (1.0 - (pace.abs() / f.top * 0.52).min(0.6));
        let by = -self.steer * f.turn * bites * if on { 1.0 } else { 0.25 } * if slide { 1.35 } else { 1.0 };
        self.yaw += by * dt;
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
        self.parts[TYRES] = (self.parts[TYRES] - was * was * 0.000_008 * dt * 60.0 / 60.0 - pace.abs() * (1.0 - rough) * 0.000_004).max(0.0);

        // Where the front and the back of it get to.
        let mut hit = None;
        let mut hard = 0.0;
        let step = self.vel * dt;
        let ends = [ahead * (f.half.z - f.half.x), -ahead * (f.half.z - f.half.x)];
        let free = |by: Vec2| ends.iter().find_map(|e| {
            let p = self.at + Vec3::new(e.x + by.x, UP, e.y + by.y);
            places.blocked(p, f.half.x * 0.92, (f.half.y * 2.0 - UP).max(0.5))
        });
        let mut go = step;
        if let Some(what) = free(step) {
            hit = Some(what);
            let (x, z) = (Vec2::new(step.x, 0.0), Vec2::new(0.0, step.y));
            let before = self.vel;
            if free(x).is_none() { go = x; self.vel.y *= -0.22 } else if free(z).is_none() { go = z; self.vel.x *= -0.22 } else { go = Vec2::ZERO; self.vel *= -0.25 }
            hard = (before - self.vel).length() * 0.8;
        }
        if hard > 4.5 { self.parts[BODY] = (self.parts[BODY] - (hard - 4.0) * 0.012 / f.weight.sqrt()).max(0.0); self.parts[ENGINE] = (self.parts[ENGINE] - (hard - 4.0) * 0.004).max(0.0) }
        self.at.x += go.x;
        self.at.z += go.y;
        // Up and down.
        let (height, pitch, roll) = self.floor(places);
        self.rise -= GRAVITY * dt;
        let falls = self.at.y + self.rise * dt;
        if falls <= height + 0.02 {
            let climbs = ((height - self.at.y) / dt).clamp(-9.0, 9.0);
            if self.rise < -7.5 { hard = hard.max(-self.rise * 0.45); self.parts[BODY] = (self.parts[BODY] + self.rise * 0.003).max(0.0) }
            // What a bump gives it, it keeps: this is how it jumps.
            self.rise = if climbs > 1.0 { climbs * 0.8 } else { climbs.max(-2.5) };
            self.at.y += (height - self.at.y) * (1.0 - (-22.0 * dt).exp());
            if self.at.y < height - 0.3 { self.at.y = height - 0.3 }
            let k = 1.0 - (-10.0 * dt).exp();
            self.pitch += (pitch - self.pitch) * k;
            let leans = if self.kind == CarKind::Bike { self.steer * bites * -0.62 } else { self.steer * bites * 0.055 };
            self.roll += (roll + leans - self.roll) * k;
        } else {
            self.at.y = falls;
            self.pitch += (-0.12 - self.pitch) * (1.0 - (-0.8 * dt).exp());
        }
        if self.seats[0].is_some() && runs { self.parts[BATTERY] = (self.parts[BATTERY] + 0.002 * dt).min(1.0) }
        (hard, hit)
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
        let Some(c) = self.cars.iter().find(|c| c.id == id) else { self.hero.seat = None; return };
        let (at, vel) = (c.seat_at(seat), c.vel);
        self.hero.at = at - Vec3::Y * 0.35;
        self.hero.vel = Vec3::new(vel.x, 0.0, vel.y);
        self.hero.on_ground = true;
        self.hero.run = false;
        self.hero.crouch = false;
    }

    pub(super) fn drive_step(&mut self, input: &Input, dt: f32) {
        let driving = self.hero.seat.filter(|s| s.1 == 0).map(|s| s.0);
        let (engines, roadie) = (self.hero.skill(Skill::Engines), self.hero.perk(Perk::Roadie) + self.mates.iter().filter(|m| m.pose.seat.map(|s| s.0) == driving && driving.is_some()).count() as f32 * 0.0);
        let mut cars = std::mem::take(&mut self.cars);
        let me = self.me;
        for c in &mut cars {
            let mine = driving == Some(c.id);
            // Another's is where they say it is.
            if !mine && c.seats[0].is_some_and(|s| s != me) { continue }
            if !mine && !self.keeps { continue }
            if !mine && c.vel.length() < 0.05 && c.rise.abs() < 0.3 && c.used { c.honks = false; continue }
            if !mine && !c.used { continue }
            let ground = self.surface(c.at);
            let (gas, brake, steer, slide) = if mine { (input.gas, input.brake, input.go.x, input.jump || input.dodge) } else { (0.0, 0.35, 0.0, false) };
            let (hard, what) = c.drive(&self.places, gas, brake, steer, slide, ground, dt);
            if mine {
                let pace = c.pace().abs();
                c.honks = input.horn;
                if input.lamp { c.lamps = !c.lamps; self.news.push(News::Cue(Cue::Click)) }
                if c.runs() {
                    let less = (1.0 - 0.022 * engines) * (1.0 - 0.35 * roadie.min(1.0));
                    c.fuel = (c.fuel - (0.12 + gas) * DRINKS * c.kind.facts().tank / 40.0 * less * dt).max(0.0);
                    c.parts[ENGINE] = (c.parts[ENGINE] - 0.00012 * gas * less * dt).max(0.0);
                    if c.fuel <= 0.0 { self.news.push(News::Toast("OUT OF FUEL".into())); self.news.push(News::Cue(Cue::Stall)) }
                }
                self.hero.life.driven += pace * dt;
                if self.steps.is_multiple_of(60) && pace > 3.0 { self.learn(Skill::Engines, pace * 0.012) }
                self.make_noise(if c.runs() { 24.0 + pace * 0.9 + gas * 8.0 } else { 4.0 } + if input.horn { 45.0 } else { 0.0 });
                if hard > 4.5 {
                    self.news.push(News::Crash(hard));
                    self.hero.shake = self.hero.shake.max((hard * 0.05).min(0.9));
                    if hard > 11.0 { let at = c.at; self.hurt((hard - 11.0) * 2.4, at) }
                    match what { Some(What::Placed(k, id)) => self.ask(Ask::Damage { chunk: k, id, harm: hard * 22.0 }), Some(What::Gate(k, n)) => self.ask(Ask::Batter { chunk: k, gate: n, harm: hard * 20.0 }), _ => {} }
                }
                self.runs_over(c, dt);
            }
        }
        cars.append(&mut self.cars);
        self.cars = cars;
        if self.hero.seat.is_some() { self.ride() }
    }

    /// Whoever is in the way of it.
    fn runs_over(&mut self, c: &mut Car, _dt: f32) {
        let speed = c.vel.length();
        if speed < 3.5 { return }
        let f = c.kind.facts();
        let ahead = flat(c.yaw);
        let right = Vec2::new(-ahead.y, ahead.x);
        let hit: Vec<Blow> = self.foes.iter().filter(|e| e.alive() && e.wild() && e.kind.aloft() == 0.0).filter_map(|e| {
            let d = xz(e.at - c.at);
            let wide = e.kind.facts().wide;
            let (a, b) = (d.dot(ahead), d.dot(right));
            if a.abs() > f.half.z + wide || b.abs() > f.half.x + wide || (e.at.y - c.at.y).abs() > 1.6 || d.dot(c.vel) < 0.0 { return None }
            let harm = speed * speed * 0.9 * f.weight * super::foe::Foe::strength(e.level).powi(2);
            Some(Blow { foe: e.id, harm, shake: speed * f.weight, element: Element::None, takes: false, push: c.vel * 0.9 + right * b.signum() * speed * 0.4, head: false, at: e.middle(), blade: false })
        }).collect();
        for b in hit {
            // Once for each time: it is thrown clear.
            if self.director.run_over.iter().any(|(id, t)| *id == b.foe && self.steps < t + 24) { continue }
            self.director.run_over.retain(|(id, t)| *id != b.foe && self.steps < t + 60);
            self.director.run_over.push((b.foe, self.steps));
            let heavy = self.foes.iter().find(|e| e.id == b.foe).map_or(1.0, |e| e.kind.facts().poise * 0.09);
            c.vel *= (1.0 - heavy * 0.35 / f.weight).clamp(0.15, 0.97);
            c.parts[BODY] = (c.parts[BODY] - 0.006 * heavy).max(0.0);
            self.hero.shake = self.hero.shake.max(0.35);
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
        let Some(free) = std::iter::once(want).chain(0..many).find(|i| c.seats[*i].is_none()) else { return };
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
                if let Some(c) = self.cars.iter_mut().find(|c| c.id == id) { c.lamps = true }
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
        let to = ways.iter().map(|w| c.out(*w)).find(|p| self.places.blocked(*p, 0.3, 1.75).is_none()).unwrap_or_else(|| c.out(ways[4]));
        self.hero.at = to;
        self.hero.vel = Vec3::ZERO;
        self.hero.on_ground = false;
        // It rolls on, if nobody stopped it.
        let _ = turn(0.0, 0.0);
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
    fn without_fuel_it_does_not() {
        let (p, mut c) = open_road();
        c.fuel = 0.0;
        for _ in 0..60 { c.drive(&p, 1.0, 0.0, 0.0, false, Paint::Slate, 1.0 / 60.0); }
        assert!(c.pace().abs() < 0.5);
        assert_eq!(c.wrong(), Some("NO FUEL"));
    }
}
