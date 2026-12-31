//! The small ones: what they see, where they go, and how loud they are. They come to light, but
//! not into that of lamps on open cages.

use crate::{
    house::FIRELIGHT_METRES,
    place::{Place, Tile, middle},
};
use bevy::math::Vec2;
use oz_core::rng::Rng;
use serde::{Deserialize, Serialize};
use std::f32::consts::{PI, TAU};

/// Faster than whoever walks, slower than whoever runs (see `walker`). They do not walk evenly:
/// they dart, and stand quite still.
pub const HUNT_METRES_PER_SECOND: f32 = 3.4;
pub const ROAM_METRES_PER_SECOND: f32 = 2.6;
pub const FLEE_METRES_PER_SECOND: f32 = 3.4;
/// One dart and the stillness after it, in seconds, and how much of that is the dart.
const HUNT_DART: (f32, f32) = (0.75, 0.84);
const ROAM_DART: (f32, f32) = (1.15, 0.42);
/// When it sees somebody it stops, its head shakes, and it screeches. Then it comes.
pub const SPOT_SECONDS: f32 = 1.2;
/// How long it takes one to get a door open.
const DOOR_SECONDS: f32 = 1.5;
/// Running feet are heard so far, through walls and doors.
pub const HEARS_RUNNING_METRES: f32 = 9.0;
/// How far off they see a flashlight, and somebody without any light.
pub const SEE_OPEN_METRES: f32 = 9.0;
pub const SEE_DARK_METRES: f32 = 2.4;
/// How long they go on to where they last saw somebody, once they do not any more.
pub const FORGET_SECONDS: f32 = 3.5;
/// They are heard from here on, and louder with every step.
pub const HEARD_METRES: f32 = 16.0;
/// At least this far away when they wake.
const WAKE_METRES: f32 = 12.0;
/// How often they think about the way.
const THINK_SECONDS: f32 = 0.25;

/// The tall one. She only walks, but never stops, and no door keeps her long.
const TALL_METRES_PER_SECOND: f32 = 2.45;
const TALL_SEES_METRES: f32 = 15.0;
const TALL_DOOR_SECONDS: f32 = 0.7;
const TALL_SPOT_SECONDS: f32 = 1.8;
/// She comes no nearer than this to anybody at first.
const TALL_COMES_METRES: f32 = 9.0;
/// Where she is while she is not there.
const NOWHERE: Vec2 = Vec2::new(-500.0, -500.0);

/// Somebody in the house, as they see them.
pub struct Prey {
    pub id: u8,
    pub at: Vec2,
    pub shines: bool,
    pub runs: bool,
    /// By a lamp on an open cage: there they do not go.
    pub safe: bool,
}

#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub enum Mood {
    Roam,
    /// It has just seen somebody, and shakes for so many seconds more.
    Spot(f32),
    /// Struck down, for so many seconds.
    Stunned(f32),
    /// After somebody, for so many more seconds without seeing them.
    Hunt(f32),
    /// Not here at all, for so many seconds. (Only the tall one.)
    Away(f32),
    /// It caught somebody, and wants nothing for so many seconds.
    Sated(f32),
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Small {
    pub at: Vec2,
    /// 0 looks north; it grows to the left, as the player's does.
    pub yaw: f32,
    pub mood: Mood,
    pub walked: f32,
    /// The tall one: there is one of her, and she comes and goes.
    pub tall: bool,
    /// How many times as fast as in the first part of the house.
    #[serde(skip)]
    haste: f32,
    /// How long she stays yet.
    #[serde(skip)]
    stays: f32,
    /// Where it wants to be. (Only the host needs to know, here and below.)
    #[serde(skip)]
    goal: Vec2,
    #[serde(skip)]
    next: Vec2,
    #[serde(skip)]
    think: f32,
    /// How long it has been at a door.
    #[serde(skip)]
    push: f32,
    #[serde(skip)]
    clock: f32,
}

/// What one did in this frame that others must know of.
#[derive(Default, Debug, PartialEq)]
pub struct Act {
    /// Whom it noticed.
    pub noticed: Option<u8>,
    /// The door it began to work at, and the one it got open.
    pub pushes: Option<usize>,
    pub opens: Option<usize>,
}

/// 0..1: how loud one is from so far away.
pub fn loudness(metres: f32) -> f32 {
    (1.0 - metres / HEARD_METRES).clamp(0.0, 1.0).powi(2)
}

impl Small {
    /// Climbs out of a crib, if none is too near.
    pub fn wake(place: &Place, away_from: &[Vec2], rng: &mut Rng) -> Self {
        let far = |p: Vec2| away_from.iter().all(|a| p.distance(*a) > WAKE_METRES);
        let cribs: Vec<Vec2> = place.cribs.iter().copied().filter(|p| far(*p)).collect();
        let at = rng.pick(&cribs).copied().unwrap_or_else(|| somewhere(place, rng, far));
        Self::standing(at, 0.0)
    }

    /// One that only stands there, to be looked at.
    pub fn standing(at: Vec2, yaw: f32) -> Self {
        Self { at, yaw, mood: Mood::Roam, walked: 0.0, tall: false, haste: 1.0, stays: 0.0, goal: at, next: at, think: 0.0, push: 0.0, clock: 0.0 }
    }

    /// The tall one, before she comes for the first time.
    pub fn tall(seconds: f32, haste: f32) -> Self {
        Self { mood: Mood::Away(seconds), tall: true, haste, ..Self::standing(NOWHERE, 0.0) }
    }
    /// Here already, for scripts.
    pub fn tall_at(at: Vec2, yaw: f32) -> Self {
        Self { tall: true, stays: 25.0, ..Self::standing(at, yaw) }
    }
    pub fn hasty(self, haste: f32) -> Self {
        Self { haste, ..self }
    }
    pub fn away(&self) -> bool {
        matches!(self.mood, Mood::Away(_))
    }
    /// She comes, out of everybody's sight, and stays so long; or she goes again.
    pub fn comes(&mut self, place: &Place, doors: &[bool], prey: &[Prey], fires: &[Vec2], stays: f32, rng: &mut Rng) {
        let hidden = |p: Vec2| prey.iter().all(|w| w.at.distance(p) > TALL_COMES_METRES && !place.sees(w.at, p, doors)) && fires.iter().all(|f| f.distance(p) > FIRELIGHT_METRES);
        let at = somewhere(place, rng, hidden);
        (self.at, self.goal, self.next, self.mood, self.stays, self.think) = (at, at, at, Mood::Roam, stays, 0.0);
    }
    pub fn goes(&mut self, seconds: f32) {
        (self.at, self.mood) = (NOWHERE, Mood::Away(seconds));
    }
    /// Her time is over, and she has nobody.
    pub fn tires(&self) -> bool {
        self.tall && self.stays <= 0.0 && !self.away() && !self.shakes()
    }

    pub fn hunts(&self) -> bool {
        matches!(self.mood, Mood::Hunt(_))
    }

    pub fn catches(&self) -> bool {
        matches!(self.mood, Mood::Hunt(_))
    }
    pub fn sate(&mut self, seconds: f32) {
        if !matches!(self.mood, Mood::Stunned(_)) {
            (self.mood, self.goal, self.think) = (Mood::Sated(seconds), self.at, 0.0);
        }
    }
    pub fn stun(&mut self, seconds: f32) {
        self.mood = Mood::Stunned(seconds);
    }
    pub fn shakes(&self) -> bool {
        matches!(self.mood, Mood::Spot(_))
    }
    /// A guest: as the host said, but on the way there from where it was shown.
    pub fn ease_from(&mut self, had: &Small, k: f32) {
        // Farther than this it did not walk.
        const JUMP_METRES: f32 = 4.0;
        if had.at.distance(self.at) < JUMP_METRES {
            let turn = (self.yaw - had.yaw + PI).rem_euclid(TAU) - PI;
            (self.at, self.yaw, self.walked) = (had.at.lerp(self.at, k), had.yaw + turn * k, had.walked + (self.walked - had.walked) * k);
        }
    }

    fn sees(&self, place: &Place, doors: &[bool], prey: &Prey) -> bool {
        let reach = if !prey.shines { SEE_DARK_METRES } else if self.tall { TALL_SEES_METRES } else { SEE_OPEN_METRES };
        !prey.safe && self.at.distance(prey.at) < reach && place.sees(self.at, prey.at, doors)
    }

    /// `doors`: which are open.
    pub fn step(&mut self, place: &Place, doors: &[bool], prey: &[Prey], fires: &[Vec2], dt: f32, rng: &mut Rng) -> Act {
        let mut act = Act::default();
        self.clock += dt;
        self.stays -= dt;
        if self.away() {
            return act;
        }
        // The nearest it sees, whoever it was after until now.
        let seen = prey.iter().filter(|p| self.sees(place, doors, p)).min_by(|a, b| a.at.distance(self.at).total_cmp(&b.at.distance(self.at)));
        self.mood = match (self.mood, seen) {
            (Mood::Stunned(left), _) if left > dt => Mood::Stunned(left - dt),
            (Mood::Sated(left), _) if left > dt => Mood::Sated(left - dt),
            (Mood::Spot(left), _) if left > dt => Mood::Spot(left - dt),
            (Mood::Spot(_), _) => Mood::Hunt(FORGET_SECONDS),
            (Mood::Hunt(_), Some(_)) => Mood::Hunt(FORGET_SECONDS),
            (_, Some(seen)) => {
                act.noticed = Some(seen.id);
                Mood::Spot(if self.tall { TALL_SPOT_SECONDS } else { SPOT_SECONDS })
            }
            // (Who made it to a lamp is given up at once.)
            (Mood::Hunt(left), None) if left > dt && !fires.iter().any(|f| f.distance(self.goal) < FIRELIGHT_METRES) => Mood::Hunt(left - dt),
            _ => Mood::Roam,
        };
        if matches!(self.mood, Mood::Stunned(_)) {
            return act;
        }
        if let Some(seen) = seen.filter(|_| self.hunts() || self.shakes()) {
            self.goal = seen.at;
        }
        if self.shakes() {
            self.yaw = heading(self.goal - self.at);
            return act;
        }
        // Somebody runs: it wants to know who.
        if self.mood == Mood::Roam
            && let Some(loud) = prey.iter().find(|p| p.runs && !p.safe && p.at.distance(self.at) < HEARS_RUNNING_METRES)
        {
            self.goal = loud.at;
        }
        self.think -= dt;
        if self.think <= 0.0 {
            self.think = THINK_SECONDS;
            self.plan(place, doors, prey, fires, rng);
        }
        self.go(place, doors, fires, dt, &mut act);
        act
    }

    fn plan(&mut self, place: &Place, doors: &[bool], prey: &[Prey], fires: &[Vec2], rng: &mut Rng) {
        let lit = |p: Vec2| fires.iter().any(|f| f.distance(p) < FIRELIGHT_METRES);
        if !self.hunts() && (self.at.distance(self.goal) < 0.3 || lit(self.goal)) {
            // Somewhere else; of three places the one nearest to anybody, so that they are never far.
            let places: [Vec2; 3] = std::array::from_fn(|_| somewhere(place, rng, |p| !lit(p)));
            let far = |p: &Vec2| prey.iter().map(|w| w.at.distance(*p)).fold(f32::MAX, f32::min);
            let by_far = |a: &Vec2, b: &Vec2| far(a).total_cmp(&far(b));
            // (And who has had enough goes to the one farthest from everybody.)
            let sated = matches!(self.mood, Mood::Sated(_));
            self.goal = if sated { places.into_iter().max_by(by_far) } else { places.into_iter().min_by(by_far) }.unwrap_or(self.at);
        }
        // Whoever is close is walked up to; else from tile to tile.
        let close = self.at.distance(self.goal) < 1.6 && place.sees(self.at, self.goal, doors);
        self.next = if close {
            self.goal
        } else {
            match place.way_around(self.at, self.goal, false, lit) {
                Some(way) => way.get(1).or(way.first()).copied().unwrap_or(self.at),
                None => {
                    if !self.hunts() {
                        self.goal = self.at;
                    }
                    self.at
                }
            }
        };
    }

    fn go(&mut self, place: &Place, doors: &[bool], fires: &[Vec2], dt: f32, act: &mut Act) {
        let (pace, (beat, dart)) = match self.mood {
            Mood::Hunt(_) => (HUNT_METRES_PER_SECOND, HUNT_DART),
            Mood::Sated(_) => (FLEE_METRES_PER_SECOND, HUNT_DART),
            _ => (ROAM_METRES_PER_SECOND, ROAM_DART),
        };
        let pace = self.haste * if self.tall { TALL_METRES_PER_SECOND } else if (self.clock / beat).fract() < dart { pace } else { 0.0 };
        let off = self.next - self.at;
        let to = self.at + off.clamp_length_max(pace * dt);
        // A shut door in the way.
        let tile = Place::under(to);
        if let Some(i) = place.door(tile).filter(|i| !doors.get(*i).copied().unwrap_or(true) && Place::under(self.at) != tile) {
            if self.push == 0.0 {
                act.pushes = Some(i);
            }
            self.push += dt;
            self.yaw = heading(off);
            if self.push >= if self.tall { TALL_DOOR_SECONDS } else { DOOR_SECONDS } {
                (act.opens, self.push) = (Some(i), 0.0);
            }
            return;
        }
        if pace > 0.0 {
            self.push = 0.0;
        }
        // Not closer to those flames; if they were lit in its face, away from them.
        if let Some(fire) = fires.iter().find(|f| f.distance(to) < FIRELIGHT_METRES && f.distance(to) <= f.distance(self.at)) {
            self.yaw = heading(*fire - self.at);
            return;
        }
        self.walked += self.at.distance(to);
        self.at = to;
        if off.length() > 0.05 {
            let turn = (heading(off) - self.yaw + PI).rem_euclid(TAU) - PI;
            // (All at once, never in a curve.)
            self.yaw += turn * (1.0 - (-22.0 * dt).exp());
        }
    }
}

fn heading(way: Vec2) -> f32 {
    f32::atan2(-way.x, -way.y)
}

fn somewhere(place: &Place, rng: &mut Rng, fits: impl Fn(Vec2) -> bool) -> Vec2 {
    const TRIES: usize = 200;
    let tile = |rng: &mut Rng| (rng.below(place.wide as usize) as i32, rng.below(place.deep as usize) as i32);
    (0..TRIES)
        .map(|_| tile(rng))
        .find(|(x, y)| place.tile(*x, *y) == Tile::Floor && fits(middle(*x, *y)))
        .map_or(place.cribs.first().copied().unwrap_or(place.start), |(x, y)| middle(x, y))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_closer_the_louder() {
        let all: Vec<f32> = (0..=20).map(|m| loudness(m as f32)).collect();
        assert!(all.windows(2).all(|w| w[0] >= w[1]) && all[0] == 1.0 && all[20] == 0.0);
        assert!(loudness(2.0) > loudness(8.0) * 2.0);
    }

    #[test]
    fn the_dark_hides_and_lamps_keep_them_off() {
        let place = Place::default();
        let mut rng = Rng::new(3);
        // Along the great passage.
        let (at, prey_at) = (middle(4, 7), middle(7, 7));
        let prey = |shines: bool, safe: bool| [Prey { id: 0, at: prey_at, shines, runs: false, safe }];
        let mut one = Small::wake(&place, &[place.start], &mut rng);
        one.at = at;
        assert!(one.step(&place, &[], &prey(false, false), &[], 0.02, &mut rng).noticed.is_none(), "it sees in the dark");
        assert_eq!(one.step(&place, &[], &prey(true, false), &[], 0.02, &mut rng).noticed, Some(0), "it does not see a flashlight");
        for _ in 0..600 {
            one.step(&place, &[], &prey(true, true), &[prey_at], 0.02, &mut rng);
            assert!(one.at.distance(prey_at) > FIRELIGHT_METRES - 0.1);
        }
    }

    #[test]
    fn the_tall_one_comes_unseen_walks_and_goes() {
        let place = Place::level(1);
        let mut rng = Rng::new(3);
        let mut she = Small::tall(1.0, 1.0);
        let prey = [Prey { id: 0, at: place.start, shines: true, runs: false, safe: false }];
        assert!(she.step(&place, &[], &prey, &[], 0.02, &mut rng) == Act::default() && she.away());
        she.comes(&place, &[], &prey, &[], 5.0, &mut rng);
        assert!(!she.away() && !she.tires() && she.at.distance(place.start) > TALL_COMES_METRES && !place.sees(place.start, she.at, &[]));
        let from = she.at;
        for _ in 0..100 {
            she.step(&place, &[], &prey, &[], 0.02, &mut rng);
        }
        assert!(she.at != from);
        for _ in 0..400 {
            she.step(&place, &[], &[], &[], 0.02, &mut rng);
        }
        assert!(she.tires());
    }

    #[test]
    fn it_shakes_before_it_comes_and_a_door_holds_it_for_a_moment() {
        let place = Place::default();
        let mut rng = Rng::new(3);
        // From the passage into the library, whose door is the first.
        let door = &place.doors[0];
        let prey = [Prey { id: 0, at: door.at + Vec2::new(0.0, 2.4), shines: true, runs: false, safe: false }];
        let mut one = Small::standing(door.at + Vec2::new(4.8, 2.4), 0.0);
        let before = one.at;
        assert_eq!(one.step(&place, &[], &prey, &[], 0.02, &mut rng).noticed, Some(0));
        assert!(one.shakes() && !one.catches() && one.at == before);
        for _ in 0..100 {
            one.step(&place, &[], &prey, &[], 0.02, &mut rng);
        }
        assert!(one.hunts() && one.at != before);
        let shut = vec![false; place.doors.len()];
        let mut one = Small::standing(door.at + Vec2::new(0.0, 2.4), 0.0);
        one.goal = door.at - Vec2::new(0.0, 2.4);
        let acts: Vec<Act> = (0..400).map(|_| one.step(&place, &shut, &[], &[], 0.02, &mut rng)).collect();
        let (pushes, opens) = (acts.iter().position(|a| a.pushes == Some(0)), acts.iter().position(|a| a.opens == Some(0)));
        assert!(pushes.is_some() && opens > pushes, "{pushes:?} {opens:?}");
    }
}
