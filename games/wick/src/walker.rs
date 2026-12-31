//! One player: where they are, their lantern, and how they bear the dark. Each machine moves its
//! own; the others see its [`Pose`]. Nothing in here draws or sounds; it only says what happened
//! ([`Fx`]) and what the host must hear ([`Did`]).

use crate::{
    house::{Did, House, News},
    place::Place,
};
use bevy::math::Vec2;
use oz_arcade::room::Blend;
use serde::{Deserialize, Serialize};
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
/// What a friend gives of theirs.
pub const SHARED_OIL: f32 = 0.2;
/// How long one lasts with no light at all, and how quickly light mends it.
pub const DARK_SECONDS: f32 = 16.0;
pub const MEND_SECONDS: f32 = 4.0;
/// So close a friend's lantern is a light for two.
const BESIDE_METRES: f32 = 4.0;
pub const REACH_METRES: f32 = 2.0;
pub const CATCH_METRES: f32 = 0.8;
/// How long it takes to get a friend up, and how long nobody catches them after that.
pub const LIFT_SECONDS: f32 = 2.5;
const SPARED_SECONDS: f32 = 3.0;
pub const METRES_PER_STEP: f32 = 1.35;
/// How far up and down one can look, in radians.
const NECK: f32 = 1.35;
/// Where each player begins, beside the middle of the hall.
const PLACES: [Vec2; 4] = [Vec2::ZERO, Vec2::new(1.1, 0.0), Vec2::new(-1.1, 0.0), Vec2::new(0.0, -1.2)];

/// What the player does in one frame, whichever device it came from.
#[derive(Default, Clone, Copy)]
pub struct Hands {
    /// Right and forward, at most 1 long.
    pub step: Vec2,
    /// Radians: right, up.
    pub look: Vec2,
    pub touch: bool,
    /// The same button, for as long as it is down.
    pub holds: bool,
    pub hood: bool,
}

/// What is close enough to use.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Thing {
    Cold(usize),
    Burning(usize),
    Flask(usize),
    /// A friend on the floor.
    Fallen(u8),
    /// A friend with oil to spare, when one's own is gone.
    Light(u8),
}

/// What just happened to this player, for whoever shows and sounds it.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Fx {
    Step,
    Refilled,
    Flask,
    Hood(bool),
    /// The oil is nearly gone.
    Low,
    /// The lantern went out.
    Out,
    /// There is no flame to light it with.
    NoFlame,
    /// The candles in the nursery do not burn yet.
    NotYet,
    Fell(Fall),
    /// A friend got them up.
    Risen,
}

/// What brought them down.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Fall {
    Dark,
    Caught(usize),
}

/// What others see of a player.
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub struct Pose {
    pub at: Vec2,
    pub yaw: f32,
    pub pitch: f32,
    pub walked: f32,
    pub oil: f32,
    pub hooded: bool,
    pub down: bool,
}

impl Blend for Pose {
    fn blend(&self, to: &Self, k: f32) -> Self {
        let mix = |a: f32, b: f32| a + (b - a) * k;
        let turn = (to.yaw - self.yaw + PI).rem_euclid(PI * 2.0) - PI;
        Self { at: self.at.lerp(to.at, k), yaw: self.yaw + turn * k, pitch: mix(self.pitch, to.pitch), walked: mix(self.walked, to.walked), ..*to }
    }
}

pub struct Walker {
    pub at: Vec2,
    /// 0 looks north; it grows to the left.
    pub yaw: f32,
    pub pitch: f32,
    /// 0..1 of a full lantern.
    pub oil: f32,
    pub hooded: bool,
    /// 0 calm, 1 lost.
    pub dread: f32,
    pub walked: f32,
    pub seconds: f32,
    /// On the floor since so many seconds.
    pub fallen: Option<(Fall, f32)>,
    /// How far a friend is lifted, 0..1.
    pub lifting: f32,
    spared: f32,
}

impl Walker {
    pub fn new(place: &Place, id: u8) -> Self {
        // Looking south, at the front door: it is what this is all about.
        let at = place.start + PLACES[id as usize % PLACES.len()];
        Self { at, yaw: PI, pitch: 0.0, oil: 1.0, hooded: false, dread: 0.0, walked: 0.0, seconds: 0.0, fallen: None, lifting: 0.0, spared: 0.0 }
    }

    pub fn ahead(&self) -> Vec2 {
        Vec2::new(-self.yaw.sin(), -self.yaw.cos())
    }
    pub fn burning(&self) -> bool {
        self.oil > 0.0
    }
    pub fn down(&self) -> bool {
        self.fallen.is_some()
    }
    pub fn pose(&self) -> Pose {
        Pose { at: self.at, yaw: self.yaw, pitch: self.pitch, walked: self.walked, oil: self.oil, hooded: self.hooded, down: self.down() }
    }

    /// The nearest thing in reach that one looks towards. A friend on the floor comes first.
    pub fn reach(&self, place: &Place, house: &House, friends: &[(u8, Pose)]) -> Option<Thing> {
        let stands = place.stands.iter().zip(&house.lit).enumerate().map(|(i, (p, lit))| (*p, if *lit { Thing::Burning(i) } else { Thing::Cold(i) }));
        let flasks = place.flasks.iter().enumerate().filter(|(i, _)| !house.taken[*i]).map(|(i, p)| (*p, Thing::Flask(i)));
        let friends = friends.iter().filter_map(|(id, p)| match p.down {
            true => Some((p.at, Thing::Fallen(*id))),
            false => (!self.burning() && p.oil > SHARED_OIL).then_some((p.at, Thing::Light(*id))),
        });
        stands
            .chain(flasks)
            .chain(friends)
            .map(|(p, thing)| (p - self.at, thing))
            .filter(|(off, _)| off.length() < REACH_METRES && (off.length() < 0.6 || off.normalize().dot(self.ahead()) > 0.3))
            .min_by(|a, b| {
                let far = |(off, thing): &(Vec2, Thing)| off.length() - if matches!(thing, Thing::Fallen(_)) { REACH_METRES } else { 0.0 };
                far(a).total_cmp(&far(b))
            })
            .map(|(_, thing)| thing)
    }

    pub fn step(&mut self, place: &Place, house: &House, friends: &[(u8, Pose)], hands: &Hands, dt: f32) -> (Vec<Fx>, Vec<Did>) {
        let (mut fx, mut dids) = (Vec::new(), Vec::new());
        if house.end.is_some() {
            if let Some((_, since)) = &mut self.fallen {
                *since += dt;
            }
            return (fx, dids);
        }
        self.seconds += dt;
        self.look(hands.look);
        if let Some((_, since)) = &mut self.fallen {
            *since += dt;
            return (fx, dids);
        }
        self.spared = (self.spared - dt).max(0.0);
        self.go(place, house, hands.step, dt, &mut fx);
        self.touch(house, self.reach(place, house, friends), hands, dt, &mut fx, &mut dids);
        self.burn(hands.hood, dt, &mut fx);
        self.fear(place, house, friends, dt);
        let caught = || house.small.iter().position(|s| s.catches() && s.at.distance(self.at) < CATCH_METRES);
        let fall = if self.dread >= 1.0 {
            Some(Fall::Dark)
        } else if self.spared > 0.0 || house.by_a_fire(place, self.at) || place.outside(self.at) {
            None
        } else {
            caught().map(Fall::Caught)
        };
        if let Some(fall) = fall {
            (self.fallen, self.oil, self.hooded, self.lifting) = (Some((fall, 0.0)), 0.0, false, 0.0);
            self.dread = self.dread.min(1.0);
            fx.push(Fx::Fell(fall));
            dids.push(Did::Fell(match fall {
                Fall::Dark => None,
                Fall::Caught(i) => Some(i as u8),
            }));
        }
        (fx, dids)
    }

    /// What the host said that is about this player.
    pub fn hear(&mut self, news: &News, me: u8) -> Option<Fx> {
        match *news {
            // There is oil at its foot: enough for the lantern too.
            News::Kindled { by, .. } if by == me && !self.down() => self.oil = 1.0,
            News::Taken { by, .. } if by == me && !self.down() => {
                self.oil = (self.oil + FLASK).min(1.0);
                return Some(Fx::Flask);
            }
            News::Shared { from, .. } if from == me => self.oil = (self.oil - SHARED_OIL).max(0.0),
            News::Shared { to, .. } if to == me && !self.down() => {
                self.oil = (self.oil + SHARED_OIL).min(1.0);
                return Some(Fx::Refilled);
            }
            News::Lifted { who, .. } if who == me && self.down() => {
                (self.fallen, self.dread, self.spared, self.oil) = (None, 0.0, SPARED_SECONDS, SHARED_OIL);
                return Some(Fx::Risen);
            }
            _ => {}
        }
        None
    }

    fn look(&mut self, by: Vec2) {
        self.yaw = (self.yaw - by.x).rem_euclid(PI * 2.0);
        self.pitch = (self.pitch + by.y).clamp(-NECK, NECK);
    }

    fn go(&mut self, place: &Place, house: &House, step: Vec2, dt: f32, fx: &mut Vec<Fx>) {
        let ahead = self.ahead();
        let right = Vec2::new(-ahead.y, ahead.x);
        let by = (right * step.x + ahead * step.y).clamp_length_max(1.0) * PACE_METRES_PER_SECOND * dt;
        let to = place.walk(self.at, by, house.open());
        let before = self.walked;
        self.walked += self.at.distance(to);
        self.at = to;
        if (before / METRES_PER_STEP).floor() < (self.walked / METRES_PER_STEP).floor() {
            fx.push(Fx::Step);
        }
    }

    fn touch(&mut self, house: &House, thing: Option<Thing>, hands: &Hands, dt: f32, fx: &mut Vec<Fx>, dids: &mut Vec<Did>) {
        // To get somebody up takes a while, and both hands.
        self.lifting = match thing {
            Some(Thing::Fallen(id)) if hands.holds => {
                let far = self.lifting + dt / LIFT_SECONDS;
                if far >= 1.0 {
                    dids.push(Did::Lift(id));
                }
                far % 1.0
            }
            _ => 0.0,
        };
        if !hands.touch {
            return;
        }
        match thing {
            Some(Thing::Cold(_)) if !self.burning() => fx.push(Fx::NoFlame),
            Some(Thing::Cold(i)) if !house.takes_flame(i) => fx.push(Fx::NotYet),
            Some(Thing::Cold(i)) => dids.push(Did::Kindle(i as u8)),
            Some(Thing::Burning(_)) => {
                self.oil = 1.0;
                fx.push(Fx::Refilled);
            }
            Some(Thing::Flask(i)) => dids.push(Did::Take(i as u8)),
            Some(Thing::Light(id)) => dids.push(Did::Ask(id)),
            Some(Thing::Fallen(_)) | None => {}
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

    fn fear(&mut self, place: &Place, house: &House, friends: &[(u8, Pose)], dt: f32) {
        let beside = friends.iter().any(|(_, p)| p.oil > 0.0 && p.at.distance(self.at) < BESIDE_METRES && place.sees(self.at, p.at));
        let light = self.burning() || beside || house.by_a_fire(place, self.at) || place.outside(self.at);
        self.dread = if light { (self.dread - dt / MEND_SECONDS).max(0.0) } else { self.dread + dt / DARK_SECONDS };
    }
}

/// Plays by itself: gets friends up, goes to the nearest cold candelabra that no friend is nearer
/// to, around the small ones, and out. For tests, and for taking pictures.
pub fn autopilot(me: &Walker, house: &House, friends: &[(u8, Pose)], place: &Place) -> Hands {
    const TURN_PER_FRAME: f32 = 0.12;
    /// It hoods the lantern when one is this near, and keeps this far away if it can.
    const WARY_METRES: f32 = 11.0;
    const SHUN_METRES: f32 = 5.0;
    let hood = me.burning() && house.nearest(me.at).is_some_and(|(far, _)| far < WARY_METRES) != me.hooded;
    if place.outside(me.at) {
        return Hands::default();
    }
    let reach = me.reach(place, house, friends);
    if matches!(reach, Some(Thing::Fallen(_))) {
        return Hands { holds: true, hood, ..Default::default() };
    }
    let up: Vec<Vec2> = friends.iter().filter(|(_, p)| !p.down).map(|(_, p)| p.at).collect();
    let mine = |goal: Vec2| up.iter().all(|p| p.distance(goal) > me.at.distance(goal));
    let fallen: Vec<Vec2> = friends.iter().filter(|(_, p)| p.down).map(|(_, p)| p.at).filter(|p| mine(*p)).collect();
    let cold: Vec<Vec2> = place.stands.iter().zip(&house.lit).enumerate().filter(|(i, (_, lit))| !**lit && house.takes_flame(*i)).map(|(_, (p, _))| *p).collect();
    let own: Vec<Vec2> = cold.iter().copied().filter(|p| mine(*p)).collect();
    let goals = if !me.burning() && house.lit.contains(&true) && !house.all_lit() {
        house.fires(place)
    } else if !fallen.is_empty() {
        fallen
    } else if house.all_lit() {
        vec![place.exit]
    } else if !own.is_empty() {
        own
    } else {
        cold
    };
    let shun = |p: Vec2| house.small.iter().any(|s| s.at.distance(p) < SHUN_METRES);
    let around = goals.iter().filter_map(|goal| place.way_around(me.at, *goal, house.open(), shun)).min_by_key(Vec::len);
    let Some(way) = around.or_else(|| goals.iter().filter_map(|goal| place.way(me.at, *goal, house.open())).min_by_key(Vec::len)) else { return Hands { hood, ..Default::default() } };
    let to = way.get(1).or(way.first()).copied().unwrap_or(me.at) - me.at;
    let turn = (me.yaw - f32::atan2(-to.x, -to.y) + PI).rem_euclid(PI * 2.0) - PI;
    let touch = match reach {
        Some(Thing::Cold(_)) => me.burning(),
        Some(Thing::Burning(_)) => me.oil < 0.5,
        Some(Thing::Flask(_)) => me.oil < 0.5,
        Some(Thing::Light(_)) => true,
        _ => false,
    };
    Hands { look: Vec2::new(turn.clamp(-TURN_PER_FRAME, TURN_PER_FRAME), 0.0), step: if turn.abs() < 0.5 { Vec2::Y } else { Vec2::ZERO }, touch, holds: false, hood }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::house::End;

    const FRAME: f32 = 1.0 / 60.0;

    /// A whole night in one place: what `round` does, without the lines between machines.
    struct Night {
        place: Place,
        house: House,
        all: Vec<Walker>,
    }

    impl Night {
        fn new(players: u8, seed: u64) -> Self {
            let place = Place::default();
            Self { house: House::new(&place, players as usize, seed), all: (0..players).map(|id| Walker::new(&place, id)).collect(), place }
        }
        fn poses(&self) -> Vec<(u8, Pose)> {
            self.all.iter().enumerate().map(|(i, w)| (i as u8, w.pose())).collect()
        }
        fn step(&mut self, hands: impl Fn(&Walker, &House, &[(u8, Pose)], &Place) -> Hands) -> (Vec<Fx>, Vec<News>) {
            let poses = self.poses();
            let (mut all_fx, mut all_dids) = (Vec::new(), Vec::new());
            for (i, w) in self.all.iter_mut().enumerate() {
                let friends: Vec<_> = poses.iter().filter(|(id, _)| *id != i as u8).copied().collect();
                let hands = hands(w, &self.house, &friends, &self.place);
                let (fx, dids) = w.step(&self.place, &self.house, &friends, &hands, FRAME);
                all_fx.extend(fx);
                all_dids.extend(dids.into_iter().map(|d| (i as u8, d)));
            }
            let poses = self.poses();
            let news = self.house.step(&self.place, &poses, poses.len(), all_dids, FRAME);
            for (i, w) in self.all.iter_mut().enumerate() {
                all_fx.extend(news.iter().filter_map(|n| w.hear(n, i as u8)));
            }
            (all_fx, news)
        }
    }

    #[test]
    fn it_can_be_won_but_not_always_alone_and_together() {
        for players in 1..=4 {
            let (mut won, mut lifted, mut all_out) = (0, 0, 0);
            const NIGHTS: u64 = 40;
            for seed in 0..NIGHTS {
                let mut night = Night::new(players, seed);
                while night.house.end.is_none() && night.house.seconds < 600.0 {
                    let (_, news) = night.step(autopilot);
                    lifted += news.iter().filter(|n| matches!(n, News::Lifted { .. })).count();
                }
                assert!(night.house.end.is_some(), "{players} players, night {seed}: it never ended");
                won += (night.house.end == Some(End::Free)) as u32;
                all_out += (night.house.end == Some(End::Free) && night.all.iter().all(|w| !w.down())) as u32;
            }
            println!("{players} players: {won} of {NIGHTS} nights won, {all_out} with everybody, {lifted} got up again");
            assert!((8..=39).contains(&won), "{players} players: {won} of {NIGHTS}");
            assert_eq!(lifted > 0, players > 1);
        }
    }

    #[test]
    fn whoever_stands_still_is_found_or_lost() {
        for seed in 0..8 {
            let mut night = Night::new(1, seed);
            while night.house.end.is_none() {
                night.step(|_, _, _, _| Hands::default());
            }
            assert!(night.house.end == Some(End::Lost) && night.house.seconds < OIL_SECONDS + DARK_SECONDS + 1.0);
        }
    }

    #[test]
    fn a_friend_gets_one_up_and_only_both_down_is_the_end() {
        let mut night = Night::new(2, 1);
        night.all[1].at = night.all[0].at + Vec2::Y * 1.2;
        // (More than all of it: a lantern close by mends a little in the same frame.)
        night.all[1].dread = 2.0;
        let (fx, _) = night.step(|_, _, _, _| Hands::default());
        assert!(fx.contains(&Fx::Fell(Fall::Dark)) && night.all[1].down() && night.house.end.is_none());
        // Letting go too early does nothing.
        let hold = |w: &Walker, _: &House, _: &[(u8, Pose)], _: &Place| Hands { holds: !w.down(), ..Default::default() };
        (0..60).for_each(|_| drop(night.step(hold)));
        night.step(|_, _, _, _| Hands::default());
        assert!(night.all[1].down() && night.all[0].lifting == 0.0);
        (0..(LIFT_SECONDS / FRAME) as usize + 2).for_each(|_| drop(night.step(hold)));
        assert!(!night.all[1].down() && night.all[1].burning());
        night.all.iter_mut().for_each(|w| w.dread = 2.0);
        night.step(|_, _, _, _| Hands::default());
        assert_eq!(night.house.end, Some(End::Lost));
    }

    #[test]
    fn oil_shared_is_oil_given() {
        let mut night = Night::new(2, 1);
        night.all[1].at = night.all[0].at + Vec2::Y * 1.2;
        night.all[0].oil = 0.0;
        night.step(|w, _, _, _| Hands { touch: !w.burning(), ..Default::default() });
        assert!((night.all[0].oil - SHARED_OIL).abs() < 0.01 && (night.all[1].oil - (1.0 - SHARED_OIL)).abs() < 0.01);
    }

    #[test]
    fn a_hood_saves_oil() {
        let left = |hood: bool| {
            let mut night = Night::new(1, 1);
            night.all[0].hooded = hood;
            (0..300).for_each(|_| drop(night.step(|_, _, _, _| Hands::default())));
            1.0 - night.all[0].oil
        };
        assert!(left(false) > left(true) * 4.0);
    }

    #[test]
    fn a_dead_lantern_lights_nothing_until_it_is_lit_at_a_fire() {
        let mut night = Night::new(1, 1);
        let touch = |_: &Walker, _: &House, _: &[(u8, Pose)], _: &Place| Hands { touch: true, ..Default::default() };
        // South of the first candelabra, looking north at it.
        (night.all[0].at, night.all[0].yaw, night.all[0].oil) = (night.place.stands[0] + Vec2::Y * 1.2, 0.0, 0.0);
        assert_eq!(night.step(touch).0, [Fx::NoFlame]);
        night.house.lit[0] = true;
        assert_eq!(night.step(touch).0, [Fx::Refilled]);
        assert!(night.all[0].oil > 0.9);
    }
}
