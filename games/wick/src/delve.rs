//! The rules: a lantern that burns down, braziers to light, and what the dark does. Nothing in
//! here draws or sounds; it only says what happened ([`Fx`]).

use crate::place::{Place, TILE};
use bevy::math::Vec2;
use std::f32::consts::PI;

/// All that can be tuned.
pub const PACE_METRES_PER_SECOND: f32 = 2.7;
/// How long a full lantern burns, and what share of that it takes with the hood down.
pub const OIL_SECONDS: f32 = 75.0;
pub const HOODED_BURNS: f32 = 0.2;
/// What one flask holds, of a full lantern.
pub const FLASK: f32 = 0.5;
/// Below this share the flame gutters.
pub const LOW: f32 = 0.2;
/// How long one lasts with no light at all, and how quickly light mends it.
pub const DARK_SECONDS: f32 = 16.0;
pub const MEND_SECONDS: f32 = 4.0;
/// How far a burning brazier keeps the dark away.
pub const FIRELIGHT_METRES: f32 = 6.0;
pub const REACH_METRES: f32 = 2.0;
pub const GATE_SECONDS: f32 = 5.0;
/// How far up the gate has to be before one fits under it.
const GATE_CLEAR: f32 = 0.7;
const METRES_PER_STEP: f32 = 1.35;
/// How far up and down one can look, in radians.
const NECK: f32 = 1.35;

/// What the player does in one frame, whichever device it came from.
#[derive(Default, Clone, Copy)]
pub struct Hands {
    /// Right and forward, at most 1 long.
    pub step: Vec2,
    /// Radians: right, up.
    pub look: Vec2,
    pub touch: bool,
    pub hood: bool,
}

/// What is close enough to use.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Thing {
    Cold(usize),
    Burning(usize),
    Flask(usize),
}

/// What just happened, for whoever shows and sounds it.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Fx {
    Step,
    Kindled(usize),
    Refilled,
    Flask(usize),
    Hood(bool),
    /// The oil is nearly gone.
    Low,
    /// The lantern went out.
    Out,
    /// There is no flame to light it with.
    NoFlame,
    Gate,
    Free,
    Lost,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum End {
    Free,
    Lost,
}

pub struct Delve {
    pub at: Vec2,
    /// 0 looks north; it grows to the left.
    pub yaw: f32,
    pub pitch: f32,
    /// 0..1 of a full lantern.
    pub oil: f32,
    pub hooded: bool,
    pub lit: Vec<bool>,
    pub taken: Vec<bool>,
    /// 0 shut, 1 all the way up.
    pub gate: f32,
    /// 0 calm, 1 lost.
    pub dread: f32,
    pub walked: f32,
    pub seconds: f32,
    pub end: Option<End>,
}

impl Delve {
    pub fn new(place: &Place) -> Self {
        // Looking south, at the gate: it is what this is all about.
        Self { at: place.start, yaw: PI, pitch: 0.0, oil: 1.0, hooded: false, lit: vec![false; place.braziers.len()], taken: vec![false; place.flasks.len()], gate: 0.0, dread: 0.0, walked: 0.0, seconds: 0.0, end: None }
    }

    pub fn ahead(&self) -> Vec2 {
        Vec2::new(-self.yaw.sin(), -self.yaw.cos())
    }
    pub fn burning(&self) -> bool {
        self.oil > 0.0
    }
    pub fn all_lit(&self) -> bool {
        self.lit.iter().all(|lit| *lit)
    }

    /// The nearest thing in reach that one looks towards.
    pub fn reach(&self, place: &Place) -> Option<Thing> {
        let braziers = place.braziers.iter().enumerate().map(|(i, p)| (*p, if self.lit[i] { Thing::Burning(i) } else { Thing::Cold(i) }));
        let flasks = place.flasks.iter().enumerate().filter(|(i, _)| !self.taken[*i]).map(|(i, p)| (*p, Thing::Flask(i)));
        braziers
            .chain(flasks)
            .map(|(p, thing)| (p - self.at, thing))
            .filter(|(off, _)| off.length() < REACH_METRES && (off.length() < 0.6 || off.normalize().dot(self.ahead()) > 0.3))
            .min_by(|a, b| a.0.length().total_cmp(&b.0.length()))
            .map(|(_, thing)| thing)
    }

    pub fn step(&mut self, place: &Place, hands: &Hands, dt: f32) -> Vec<Fx> {
        let mut fx = Vec::new();
        if self.end.is_some() {
            return fx;
        }
        self.seconds += dt;
        self.look(hands.look);
        self.go(place, hands.step, dt, &mut fx);
        if hands.touch {
            self.touch(place, &mut fx);
        }
        self.burn(hands.hood, dt, &mut fx);
        if self.all_lit() {
            self.gate = (self.gate + dt / GATE_SECONDS).min(1.0);
        }
        self.fear(place, dt, &mut fx);
        if self.at.distance(place.exit) < TILE * 0.5 {
            self.end = Some(End::Free);
            fx.push(Fx::Free);
        }
        fx
    }

    fn look(&mut self, by: Vec2) {
        self.yaw = (self.yaw - by.x).rem_euclid(PI * 2.0);
        self.pitch = (self.pitch + by.y).clamp(-NECK, NECK);
    }

    fn go(&mut self, place: &Place, step: Vec2, dt: f32, fx: &mut Vec<Fx>) {
        let ahead = self.ahead();
        let right = Vec2::new(-ahead.y, ahead.x);
        let by = (right * step.x + ahead * step.y).clamp_length_max(1.0) * PACE_METRES_PER_SECOND * dt;
        let to = place.walk(self.at, by, self.gate > GATE_CLEAR);
        let before = self.walked;
        self.walked += self.at.distance(to);
        self.at = to;
        if (before / METRES_PER_STEP).floor() < (self.walked / METRES_PER_STEP).floor() {
            fx.push(Fx::Step);
        }
    }

    fn touch(&mut self, place: &Place, fx: &mut Vec<Fx>) {
        match self.reach(place) {
            Some(Thing::Cold(_)) if !self.burning() => fx.push(Fx::NoFlame),
            Some(Thing::Cold(i)) => {
                // There is oil in the bowl: enough for the lantern too.
                (self.lit[i], self.oil) = (true, 1.0);
                fx.push(Fx::Kindled(i));
                if self.all_lit() {
                    fx.push(Fx::Gate);
                }
            }
            Some(Thing::Burning(_)) => {
                self.oil = 1.0;
                fx.push(Fx::Refilled);
            }
            Some(Thing::Flask(i)) => {
                self.taken[i] = true;
                self.oil = (self.oil + FLASK).min(1.0);
                fx.push(Fx::Flask(i));
            }
            None => {}
        }
    }

    fn burn(&mut self, hood: bool, dt: f32, fx: &mut Vec<Fx>) {
        if hood && self.burning() {
            self.hooded = !self.hooded;
            fx.push(Fx::Hood(self.hooded));
        }
        let before = self.oil;
        self.oil = (self.oil - dt / OIL_SECONDS * if self.hooded { HOODED_BURNS } else { 1.0 }).max(0.0);
        if before > LOW && self.oil <= LOW {
            fx.push(Fx::Low);
        }
        if before > 0.0 && self.oil == 0.0 {
            self.hooded = false;
            fx.push(Fx::Out);
        }
    }

    fn fear(&mut self, place: &Place, dt: f32, fx: &mut Vec<Fx>) {
        let by_a_fire = place.braziers.iter().zip(&self.lit).any(|(p, lit)| *lit && p.distance(self.at) < FIRELIGHT_METRES);
        self.dread = if self.burning() || by_a_fire { (self.dread - dt / MEND_SECONDS).max(0.0) } else { self.dread + dt / DARK_SECONDS };
        if self.dread >= 1.0 {
            self.end = Some(End::Lost);
            fx.push(Fx::Lost);
        }
    }
}

/// Plays by itself: to the nearest cold brazier, and out. For tests, and for taking pictures.
pub fn autopilot(delve: &Delve, place: &Place) -> Hands {
    const TURN_PER_FRAME: f32 = 0.12;
    let open = delve.gate > GATE_CLEAR;
    let goals: Vec<Vec2> = if delve.all_lit() { vec![place.exit] } else { place.braziers.iter().zip(&delve.lit).filter(|(_, lit)| !**lit).map(|(p, _)| *p).collect() };
    let Some(way) = goals.iter().filter_map(|goal| place.way(delve.at, *goal, open)).min_by_key(Vec::len) else { return Hands::default() };
    let to = way.get(1).or(way.first()).copied().unwrap_or(delve.at) - delve.at;
    let turn = (delve.yaw - f32::atan2(-to.x, -to.y) + PI).rem_euclid(PI * 2.0) - PI;
    Hands {
        look: Vec2::new(turn.clamp(-TURN_PER_FRAME, TURN_PER_FRAME), 0.0),
        step: if turn.abs() < 0.5 { Vec2::Y } else { Vec2::ZERO },
        touch: matches!(delve.reach(place), Some(Thing::Cold(_))),
        hood: false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FRAME: f32 = 1.0 / 60.0;

    #[test]
    fn it_can_be_won_with_oil_to_spare() {
        let place = Place::default();
        let mut delve = Delve::new(&place);
        let mut least = 1.0f32;
        while delve.end.is_none() && delve.seconds < 600.0 {
            let hands = autopilot(&delve, &place);
            delve.step(&place, &hands, FRAME);
            least = least.min(delve.oil);
        }
        assert_eq!(delve.end, Some(End::Free), "still at {:?} after {} s", Place::under(delve.at), delve.seconds);
        // Whoever does not know the way needs far longer than this.
        assert!(least > 0.4, "even by the shortest way only {least} of the oil was left");
    }

    #[test]
    fn whoever_stands_still_is_lost_and_a_hood_saves_oil() {
        let place = Place::default();
        let last = |hood: bool| {
            let mut delve = Delve::new(&place);
            delve.step(&place, &Hands { hood, ..Default::default() }, FRAME);
            while delve.end.is_none() {
                delve.step(&place, &Hands::default(), FRAME);
            }
            assert_eq!(delve.end, Some(End::Lost));
            delve.seconds
        };
        assert!((last(false) - OIL_SECONDS - DARK_SECONDS).abs() < 0.5);
        assert!(last(true) > last(false) * 3.0);
    }

    #[test]
    fn a_dead_lantern_lights_nothing_until_it_is_lit_at_a_fire() {
        let place = Place::default();
        let mut delve = Delve::new(&place);
        let touch = Hands { touch: true, ..Default::default() };
        // South of the first brazier, looking north at it.
        (delve.at, delve.yaw, delve.oil) = (place.braziers[0] + Vec2::Y * 1.2, 0.0, 0.0);
        assert_eq!(delve.step(&place, &touch, FRAME), [Fx::NoFlame]);
        delve.lit[0] = true;
        assert_eq!(delve.step(&place, &touch, FRAME), [Fx::Refilled]);
        assert!(delve.oil > 0.9);
    }
}
