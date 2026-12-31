//! What moves, drawn between two steps of the rules: the picture comes round at other times than the
//! rules do, and whatever is drawn where the last step left it shivers against all that is not.

use crate::sim::{Game, game::Who, car::{Car, Lies}, foe::Foe};
use bevy::prelude::*;
use std::collections::HashMap;

/// Metres in one step that are a leap, and are not drawn as a way.
const LEAPS: f32 = 3.5;
/// How much of the way to where somebody else says their car is one that is shown goes in a step.
const FOLLOWS: f32 = 0.24;

/// Where someone was at the last two steps.
#[derive(Clone, Copy, Default)]
pub struct Glide { before: Vec3, after: Vec3 }
impl Glide {
    pub fn to(&mut self, now: Vec3, steps: u32, between: f32) -> Vec3 {
        if steps > 0 {
            self.before = if steps == 1 { self.after } else { self.after.lerp(now, 1.0 - 1.0 / steps as f32) };
            self.after = now;
            if self.before.distance(now) > LEAPS { self.before = now }
        }
        self.before.lerp(self.after, between.clamp(0.0, 1.0))
    }
}

/// How every car lies at the last two steps, where everybody else is, and how much of the way between them it
/// is now.
#[derive(Default)]
pub struct Rolling { cars: HashMap<u32, (Lies, Lies)>, foes: HashMap<u32, Glide>, k: f32 }

impl Rolling {
    /// Looks at them all, after so many steps.
    pub fn look(&mut self, game: &Game, steps: u32, between: f32) {
        self.k = between.clamp(0.0, 1.0);
        if steps > 0 {
            self.foes.retain(|id, _| game.foes.iter().any(|f| f.id == *id));
            for f in &game.foes { self.foes.entry(f.id).or_insert(Glide { before: f.at, after: f.at }).to(f.at, steps, between); }
        }
        if steps == 0 { return }
        let driven = |c: &Car| game.hero.seat == Some((c.id, 0));
        let theirs = |c: &Car, me: Who| !driven(c) && c.seats[0].is_some_and(|s| s != me);
        self.cars.retain(|id, _| game.cars.iter().any(|c| c.id == *id));
        for c in &game.cars {
            let now = c.lies();
            let (before, after) = self.cars.entry(c.id).or_insert((now, now));
            let to = if theirs(c, game.me) { (0..steps).fold(*after, |l, _| l.toward(&now, FOLLOWS)) } else { now };
            *before = if steps == 1 { *after } else { after.toward(&to, 1.0 - 1.0 / steps as f32) };
            *after = to;
            if before.at.distance(now.at) > LEAPS { (*before, *after) = (now, now) }
        }
    }

    /// Where one of them is in this picture.
    pub fn foe(&self, f: &Foe) -> Vec3 {
        self.foes.get(&f.id).map_or(f.at, |g| g.before.lerp(g.after, self.k))
    }

    /// How one lies in this picture.
    pub fn lies(&self, c: &Car) -> Lies {
        self.cars.get(&c.id).map_or_else(|| c.lies(), |(a, b)| a.toward(b, self.k))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_goes_evenly_is_seen_to_whatever_the_clock_says() {
        // A screen shows pictures at an even pace; the time measured between two of them is not even, and now and then
        // one is missed. All that moves goes by the same clock: one's own feet, foes, cars, and the eye with them.
        const PACE: f32 = 6.0;
        for screen in [60.0_f32, 75.0, 90.0, 120.0, 144.0, 165.0, 240.0] {
            let mut rng = oz_core::rng::Rng::new(screen as u64);
            let (mut even, mut glide) = (super::super::Even::default(), Glide::default());
            let (mut owed, mut at, mut last) = (0.0_f32, Vec3::ZERO, None::<f32>);
            let (mut worst, mut far, mut slip) = (0.0_f32, 0.0_f32, 0.0_f32);
            for n in 0..(20.0 * screen) as u32 {
                // As late as a busy machine is: a tenth of a picture, or a millisecond, either way.
                let off = rng.range(-1.0, 1.0) * (0.1 / screen).max(0.001);
                slip = off - slip;
                let dt = even.tick(1.0 / screen + slip);
                slip = off;
                owed += dt;
                let steps = (owed / crate::sim::game::STEP) as u32;
                owed -= steps as f32 * crate::sim::game::STEP;
                at.x += PACE * crate::sim::game::STEP * steps as f32;
                let seen = glide.to(at, steps, owed / crate::sim::game::STEP).x;
                if let Some(l) = last && n > screen as u32 {
                    // Against how far it goes in one picture.
                    worst = worst.max(((seen - l) / (PACE / screen) - 1.0).abs());
                    far += seen - l;
                }
                last = Some(seen);
            }
            println!("at {screen}: {:.1} % off at worst, {:.2} m/s", worst * 100.0, far / 19.0);
            assert!(worst < 0.05, "at {screen} pictures a second a step on the screen is {} % off", worst * 100.0);
            assert!((far / 19.0 - PACE).abs() < 0.05, "at {screen}: {} m/s", far / 19.0);
        }
    }

    #[test]
    fn a_car_is_drawn_evenly_whatever_the_screen_does() {
        let mut g = Game::open(crate::sim::game::WorldSave::default(), crate::sim::body::Life::new("X"));
        let mut c = Car::new(77, crate::sim::chunk::CarKind::Hatch, Vec3::ZERO, 0.0, 1.0);
        c.used = true;
        g.cars.push(c);
        let mut r = Rolling::default();
        // Pictures at 144 a second, rules at 60: as far from one picture to the next every time.
        let (mut owed, mut last, mut went) = (0.0_f32, None, Vec::new());
        for _ in 0..200 {
            owed += 60.0 / 144.0;
            let steps = owed as u32;
            owed -= steps as f32;
            if let Some(c) = g.cars.iter_mut().find(|c| c.id == 77) { c.at.x += 0.3 * steps as f32 }
            r.look(&g, steps, owed);
            let at = r.lies(g.cars.iter().find(|c| c.id == 77).unwrap()).at.x;
            if let Some(l) = last { went.push(at - l) }
            last = Some(at);
        }
        for w in &went[8..] { assert!((w - 0.125).abs() < 0.01, "{w}") }
    }

    #[test]
    fn a_long_drive_is_drawn_without_a_shiver() {
        use crate::sim::{Input, chunk::Chunk, game::Ask, world::Land};
        for (kind, screen) in [(crate::sim::chunk::CarKind::Hatch, 144.0), (crate::sim::chunk::CarKind::Bike, 144.0), (crate::sim::chunk::CarKind::Truck, 50.0)] {
            let mut g = Game::open(crate::sim::game::WorldSave::default(), crate::sim::body::Life::new("X"));
            for x in -14..=14 { for z in -14..=14 { let at = IVec2::new(x, z); let mut k = Chunk::new(at, Land::Farms, 1); k.sort(); g.places.made.insert(at, std::sync::Arc::new(k)); } }
            let mut c = Car::new(77, kind, Vec3::new(20.0, 0.0, 20.0), 0.0, 1.0);
            (c.used, c.fuel, c.parts) = (true, 20.0, [1.0; 4]);
            (g.cars, g.hero.at) = (vec![c], Vec3::new(21.0, 0.0, 20.0));
            g.foes.clear();
            g.settle(0, Ask::Sit { car: 77, seat: 0 });
            let (mut r, mut owed, mut last, mut went) = (Rolling::default(), 0.0_f32, None::<Lies>, None::<Vec3>);
            let (mut top, mut worst, mut turned) = (0.0_f32, 0.0_f32, 0.0_f32);
            for n in 0..(40.0 * screen) as u32 {
                owed += 60.0 / screen;
                let steps = owed as u32;
                owed -= steps as f32;
                let t = n as f32 / screen;
                let input = Input { gas: if t % 9.0 < 7.0 { 1.0 } else { 0.0 }, go: Vec2::new(if t % 5.0 > 3.6 { 1.0 } else if t % 5.0 < 0.8 { -0.6 } else { 0.0 }, 0.0), ..Input::default() };
                for _ in 0..steps { g.drive_step(&input, 1.0 / 60.0) }
                r.look(&g, steps, owed);
                let l = r.lies(&g.cars[0]);
                if let Some(was) = last {
                    let by = (l.at - was.at) * screen;
                    // How much faster or slower from one picture to the next, in metres a second.
                    if let Some(w) = went { worst = worst.max((by - w).length()) }
                    turned = turned.max((crate::sim::foe::turn(was.yaw, l.yaw) * screen).abs());
                    top = top.max(by.length());
                    went = Some(by);
                }
                last = Some(l);
            }
            println!("{kind:?} at {screen}: {top} m/s, {worst} m/s from one picture to the next, {turned} rad/s");
            assert!(top > 12.0 && worst < 0.9 && turned < 3.0, "{kind:?}: {top} {worst} {turned}");
        }
    }
}
