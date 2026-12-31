//! The small ones: what they see, where they go, and how loud they are. They come to light, but
//! not into that of candles.

use crate::{
    house::FIRELIGHT_METRES,
    place::{Place, Tile, middle},
};
use bevy::math::Vec2;
use oz_core::rng::Rng;
use serde::{Deserialize, Serialize};
use std::f32::consts::{PI, TAU};

/// A little slower than whoever walks away from them (see `walker::PACE_METRES_PER_SECOND`).
pub const HUNT_METRES_PER_SECOND: f32 = 2.3;
pub const ROAM_METRES_PER_SECOND: f32 = 1.1;
/// How far off they see an open lantern, a hooded one, and somebody without any light.
pub const SEE_OPEN_METRES: f32 = 11.0;
pub const SEE_HOODED_METRES: f32 = 3.4;
pub const SEE_DARK_METRES: f32 = 2.4;
/// How long they go on to where they last saw somebody, once they do not any more.
pub const FORGET_SECONDS: f32 = 3.5;
/// They are heard from here on, and louder with every step.
pub const HEARD_METRES: f32 = 16.0;
/// At least this far away when they wake.
const WAKE_METRES: f32 = 12.0;
/// How often they think about the way.
const THINK_SECONDS: f32 = 0.25;

/// Somebody in the house, as they see them.
pub struct Prey {
    pub id: u8,
    pub at: Vec2,
    pub burning: bool,
    pub hooded: bool,
    /// By burning candles: there they do not go.
    pub safe: bool,
}

#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub enum Mood {
    Roam,
    /// After somebody, for so many more seconds without seeing them.
    Hunt(f32),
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
    /// Where it wants to be. (Only the host needs to know, here and below.)
    #[serde(skip)]
    goal: Vec2,
    #[serde(skip)]
    next: Vec2,
    #[serde(skip)]
    think: f32,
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
        Self { at, yaw, mood: Mood::Roam, walked: 0.0, goal: at, next: at, think: 0.0 }
    }

    pub fn hunts(&self) -> bool {
        matches!(self.mood, Mood::Hunt(_))
    }

    pub fn catches(&self) -> bool {
        !matches!(self.mood, Mood::Sated(_))
    }
    pub fn sate(&mut self, seconds: f32) {
        (self.mood, self.goal, self.think) = (Mood::Sated(seconds), self.at, 0.0);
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

    fn sees(&self, place: &Place, prey: &Prey) -> bool {
        let reach = if !prey.burning { SEE_DARK_METRES } else if prey.hooded { SEE_HOODED_METRES } else { SEE_OPEN_METRES };
        !prey.safe && self.at.distance(prey.at) < reach && place.sees(self.at, prey.at)
    }

    /// Says whom it noticed just now.
    pub fn step(&mut self, place: &Place, prey: &[Prey], fires: &[Vec2], dt: f32, rng: &mut Rng) -> Option<u8> {
        let before = self.hunts();
        // The nearest it sees, whoever it was after until now.
        let seen = prey.iter().filter(|p| self.sees(place, p)).min_by(|a, b| a.at.distance(self.at).total_cmp(&b.at.distance(self.at)));
        self.mood = match (self.mood, seen) {
            (Mood::Sated(left), _) if left > dt => Mood::Sated(left - dt),
            (_, Some(seen)) => {
                self.goal = seen.at;
                Mood::Hunt(FORGET_SECONDS)
            }
            // (Who made it to the candles is given up at once.)
            (Mood::Hunt(left), None) if left > dt && !fires.iter().any(|f| f.distance(self.goal) < FIRELIGHT_METRES) => Mood::Hunt(left - dt),
            _ => Mood::Roam,
        };
        self.think -= dt;
        if self.think <= 0.0 {
            self.think = THINK_SECONDS;
            self.plan(place, prey, fires, rng);
        }
        self.go(fires, dt);
        seen.filter(|_| self.hunts() && !before).map(|p| p.id)
    }

    fn plan(&mut self, place: &Place, prey: &[Prey], fires: &[Vec2], rng: &mut Rng) {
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
        let close = self.at.distance(self.goal) < 1.6 && place.sees(self.at, self.goal);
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

    fn go(&mut self, fires: &[Vec2], dt: f32) {
        let pace = if self.hunts() { HUNT_METRES_PER_SECOND } else { ROAM_METRES_PER_SECOND };
        let off = self.next - self.at;
        let to = self.at + off.clamp_length_max(pace * dt);
        // Not closer to candles; if they were lit in its face, away from them.
        if let Some(fire) = fires.iter().find(|f| f.distance(to) < FIRELIGHT_METRES && f.distance(to) <= f.distance(self.at)) {
            self.yaw = heading(*fire - self.at);
            return;
        }
        self.walked += self.at.distance(to);
        self.at = to;
        if off.length() > 0.05 {
            let turn = (heading(off) - self.yaw + PI).rem_euclid(TAU) - PI;
            self.yaw += turn * (1.0 - (-8.0 * dt).exp());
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
    fn a_hood_hides_and_candles_keep_them_off() {
        let place = Place::default();
        let mut rng = Rng::new(3);
        // Along the great passage.
        let (at, prey_at) = (middle(5, 8), middle(8, 8));
        let prey = |hooded: bool, safe: bool| [Prey { id: 0, at: prey_at, burning: true, hooded, safe }];
        let mut one = Small::wake(&place, &[place.start], &mut rng);
        one.at = at;
        assert!(one.step(&place, &prey(true, false), &[], 0.02, &mut rng).is_none(), "it sees a hooded lantern from afar");
        assert_eq!(one.step(&place, &prey(false, false), &[], 0.02, &mut rng), Some(0), "it does not see an open one");
        for _ in 0..600 {
            one.step(&place, &prey(false, true), &[prey_at], 0.02, &mut rng);
            assert!(one.at.distance(prey_at) > FIRELIGHT_METRES - 0.1);
        }
    }
}
