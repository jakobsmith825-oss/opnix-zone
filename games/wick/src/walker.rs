//! One player: where they are, their flashlight, what they carry, and how they bear the dark. Each machine moves its
//! own; the others see its [`Pose`]. Nothing in here draws or sounds; it only says what happened
//! ([`Fx`]) and what the host must hear ([`Did`]).

use crate::{
    house::{Did, House, News},
    place::{Place, TILE, Weapon},
};
use bevy::math::Vec2;
use oz_arcade::room::Blend;
use serde::{Deserialize, Serialize};
use std::f32::consts::PI;

/// All that can be tuned.
pub const PACE_METRES_PER_SECOND: f32 = 2.7;
/// Running, and for how many seconds breath lasts and takes to come back.
pub const RUN_METRES_PER_SECOND: f32 = 4.4;
const BREATH_SECONDS: f32 = 4.5;
const REST_SECONDS: f32 = 7.0;
/// Who is out of breath runs again from this share on.
const WINDED: f32 = 0.35;
/// How far one can strike.
pub const STRIKE_METRES: f32 = 2.1;
/// Who holds a weapon when one grabs them has so long to use it.
pub const GRAB_SECONDS: f32 = 1.6;
pub const SWING_SECONDS: f32 = 0.35;
/// How long full batteries last. (Switched off they last for ever.)
pub const CHARGE_SECONDS: f32 = 75.0;
/// What one battery found holds, of all that go in.
pub const BATTERY: f32 = 0.5;
/// Below this share the light gutters.
pub const LOW: f32 = 0.2;
/// How many weapons one can carry.
pub const SLOTS: usize = 3;
/// What a friend gives of theirs.
pub const SHARED_CHARGE: f32 = 0.2;
/// How long one lasts with no light at all, and how quickly light mends it.
pub const DARK_SECONDS: f32 = 16.0;
pub const MEND_SECONDS: f32 = 4.0;
/// So close a friend's flashlight is a light for two.
const BESIDE_METRES: f32 = 4.0;
pub const REACH_METRES: f32 = 2.0;
pub const CATCH_METRES: f32 = 0.8;
/// How long it takes to get a friend up, and how long nobody catches them after that.
pub const LIFT_SECONDS: f32 = 2.5;
const SPARED_SECONDS: f32 = 3.0;
pub const METRES_PER_STEP: f32 = 1.35;
/// How long it takes to get the key in and to turn an old lock.
pub const FREE_SECONDS: f32 = 1.8;
/// How long it takes one to jump into a face.
pub const LUNGED_SECONDS: f32 = 0.35;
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
    /// The switch of the flashlight.
    pub light: bool,
    /// Which of the things carried comes into the hand, or the next one.
    pub draw: Option<usize>,
    pub next: bool,
    /// For as long as it is down.
    pub run: bool,
    pub strike: bool,
}

/// What is close enough to use.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Thing {
    /// A child in a cage, and one that was let out: a lamp burns on its cage.
    Caged(usize),
    Freed(usize),
    Battery(usize),
    Weapon(usize),
    Door(usize),
    /// A friend on the floor.
    Fallen(u8),
    /// A friend with charge to spare, when one's own is gone.
    Light(u8),
}

/// What just happened to this player, for whoever shows and sounds it.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Fx {
    Step,
    Refilled,
    /// Something was picked up.
    Battery,
    /// Another thing came into the hand.
    Draw,
    /// The flashlight went on, or off.
    Switch(bool),
    /// The batteries are nearly empty.
    Low,
    /// The flashlight died.
    Out,
    /// The key goes into a lock.
    Key,
    /// The cage in the nursery comes last.
    NotYet,
    /// Out of breath.
    Winded,
    /// The arm goes out, whether it hits or not.
    Swing,
    /// One has hold of this player, who can still strike.
    Grabbed(usize),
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
    /// Which part of the mansion they are in: they do not all get there in the same moment.
    pub level: u8,
    pub at: Vec2,
    pub yaw: f32,
    pub pitch: f32,
    pub walked: f32,
    pub charge: f32,
    pub unlit: bool,
    pub down: bool,
    pub runs: bool,
    pub weapon: Option<Weapon>,
}

impl Pose {
    pub fn shines(&self) -> bool {
        self.charge > 0.0 && !self.unlit
    }
}

impl Blend for Pose {
    fn blend(&self, to: &Self, k: f32) -> Self {
        let mix = |a: f32, b: f32| a + (b - a) * k;
        let turn = (to.yaw - self.yaw + PI).rem_euclid(PI * 2.0) - PI;
        Self { at: self.at.lerp(to.at, k), yaw: self.yaw + turn * k, pitch: mix(self.pitch, to.pitch), walked: mix(self.walked, to.walked), ..*to }
    }
}

pub struct Walker {
    pub level: u8,
    pub at: Vec2,
    /// 0 looks north; it grows to the left.
    pub yaw: f32,
    pub pitch: f32,
    /// 0..1 of full batteries.
    pub charge: f32,
    pub unlit: bool,
    /// 0 calm, 1 lost.
    pub dread: f32,
    pub walked: f32,
    pub seconds: f32,
    /// On the floor since so many seconds.
    pub fallen: Option<(Fall, f32)>,
    /// How far a friend is lifted, 0..1.
    pub lifting: f32,
    /// What is carried, and which of it is in the other hand.
    pub bag: [Option<Weapon>; SLOTS],
    pub hand: usize,
    /// Seconds since the arm went out.
    pub swing: f32,
    /// Which one has hold of them, and for how long already.
    pub grab: Option<(usize, f32)>,
    /// 0 out of it, 1 full.
    pub breath: f32,
    winded: bool,
    pub runs: bool,
    spared: f32,
}

impl Walker {
    pub fn new(place: &Place, id: u8) -> Self {
        // Looking south, at the front door: it is what this is all about.
        let at = place.start + PLACES[id as usize % PLACES.len()];
        Self { level: place.level as u8, at, yaw: PI, pitch: 0.0, charge: 1.0, unlit: false, dread: 0.0, walked: 0.0, seconds: 0.0, fallen: None, lifting: 0.0, bag: [None; SLOTS], hand: 0, swing: 9.0, grab: None, breath: 1.0, winded: false, runs: false, spared: 0.0 }
    }

    /// The same one in the next part of the mansion: with what they carry, and on their feet again.
    pub fn on(&self, place: &Place, id: u8) -> Self {
        Self { charge: if self.down() { SHARED_CHARGE } else { self.charge }, bag: self.bag, hand: self.hand, walked: self.walked, spared: SPARED_SECONDS, ..Self::new(place, id) }
    }

    pub fn ahead(&self) -> Vec2 {
        Vec2::new(-self.yaw.sin(), -self.yaw.cos())
    }
    /// There is something left in the batteries.
    pub fn charged(&self) -> bool {
        self.charge > 0.0
    }
    /// The flashlight is on.
    pub fn shines(&self) -> bool {
        self.charged() && !self.unlit
    }
    /// What is in the other hand.
    pub fn weapon(&self) -> Option<Weapon> {
        self.bag[self.hand]
    }
    /// The slot in hand if it is so (full, or empty), else the first that is.
    fn slot(&self, full: bool) -> Option<usize> {
        [self.hand].into_iter().chain(0..SLOTS).find(|i| self.bag[*i].is_some() == full)
    }
    /// Puts something away: into the hand, if that is empty.
    pub fn carry(&mut self, weapon: Weapon) {
        if let Some(slot) = self.slot(false) {
            self.bag[slot] = Some(weapon);
        }
    }
    pub fn down(&self) -> bool {
        self.fallen.is_some()
    }
    pub fn pose(&self) -> Pose {
        Pose { level: self.level, at: self.at, yaw: self.yaw, pitch: self.pitch, walked: self.walked, charge: self.charge, unlit: self.unlit, down: self.down(), runs: self.runs, weapon: self.weapon() }
    }

    /// The nearest thing in reach that one looks towards. A friend on the floor comes first.
    pub fn reach(&self, place: &Place, house: &House, friends: &[(u8, Pose)]) -> Option<Thing> {
        let stands = place.stands.iter().zip(&house.lit).enumerate().map(|(i, (p, lit))| (*p, if *lit { Thing::Freed(i) } else { Thing::Caged(i) }));
        let batteries = place.batteries.iter().enumerate().filter(|(i, _)| !house.taken[*i]).map(|(i, p)| (*p, Thing::Battery(i)));
        let friends = friends.iter().filter_map(|(id, p)| match p.down {
            true => Some((p.at, Thing::Fallen(*id))),
            false => (!self.charged() && p.charge > SHARED_CHARGE).then_some((p.at, Thing::Light(*id))),
        });
        // (Three, and no more.)
        let weapons = place.weapons.iter().enumerate().filter(|(i, _)| self.slot(false).is_some() && !house.armed[*i]).map(|(i, (p, _))| (*p, Thing::Weapon(i)));
        let doors = place.doors.iter().enumerate().map(|(i, door)| (door.at, Thing::Door(i)));
        stands
            .chain(batteries)
            .chain(weapons)
            .chain(doors)
            .chain(friends)
            .map(|(p, thing)| (p - self.at, thing))
            .filter(|(off, _)| off.length() < REACH_METRES && (off.length() < 0.6 || off.normalize().dot(self.ahead()) > 0.3))
            .min_by(|a, b| {
                let far = |(off, thing): &(Vec2, Thing)| off.length() - match thing {
                    Thing::Fallen(_) => REACH_METRES,
                    // (A door is never in the way of something smaller.)
                    Thing::Door(_) => -1.0,
                    _ => 0.0,
                };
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
        self.swing += dt;
        self.draw(hands, &mut fx);
        self.strike(house, hands.strike, &mut fx, &mut dids);
        if let Some((i, since)) = self.grab {
            // Held: nothing helps but to strike, and that at once.
            self.grab = Some((i, since + dt));
            if since + dt > GRAB_SECONDS {
                self.fall(Fall::Caught(i), &mut fx, &mut dids);
            }
            return (fx, dids);
        }
        self.go(place, house, hands, dt, &mut fx);
        self.touch(place, house, self.reach(place, house, friends), hands, dt, &mut fx, &mut dids);
        self.burn(hands.light, dt, &mut fx);
        self.fear(place, house, friends, dt);
        let caught = || house.small.iter().position(|s| s.catches() && s.at.distance(self.at) < CATCH_METRES && place.sees(s.at, self.at, &house.doors));
        let fall = if self.dread >= 1.0 {
            Some(Fall::Dark)
        } else if self.spared > 0.0 || house.by_a_fire(place, self.at) || place.outside(self.at) {
            None
        } else {
            caught().map(Fall::Caught)
        };
        if let Some(fall) = fall {
            match fall {
                Fall::Caught(i) if self.slot(true).is_some() => {
                    self.grab = Some((i, 0.0));
                    fx.push(Fx::Grabbed(i));
                }
                _ => self.fall(fall, &mut fx, &mut dids),
            }
        }
        (fx, dids)
    }

    /// What the host said that is about this player.
    pub fn hear(&mut self, place: &Place, news: &News, me: u8) -> Option<Fx> {
        match *news {
            // With its lamp there are fresh batteries.
            News::Freed { by, .. } if by == me && !self.down() => self.charge = 1.0,
            News::Taken { by, .. } if by == me && !self.down() => {
                self.charge = (self.charge + BATTERY).min(1.0);
                return Some(Fx::Battery);
            }
            News::Armed { which, by } if by == me && !self.down() => {
                if let Some((_, weapon)) = place.weapons.get(which as usize) {
                    self.carry(*weapon);
                }
                return Some(Fx::Battery);
            }
            News::Shared { from, .. } if from == me => self.charge = (self.charge - SHARED_CHARGE).max(0.0),
            News::Shared { to, .. } if to == me && !self.down() => {
                self.charge = (self.charge + SHARED_CHARGE).min(1.0);
                return Some(Fx::Refilled);
            }
            News::Lifted { who, .. } if who == me && self.down() => {
                (self.fallen, self.dread, self.spared, self.charge) = (None, 0.0, SPARED_SECONDS, SHARED_CHARGE);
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

    fn fall(&mut self, fall: Fall, fx: &mut Vec<Fx>, dids: &mut Vec<Did>) {
        // (Who was held first has it in their face already.)
        let since = if self.grab.take().is_some() { LUNGED_SECONDS } else { 0.0 };
        (self.fallen, self.charge, self.unlit, self.lifting, self.runs) = (Some((fall, since)), 0.0, false, 0.0, false);
        self.dread = self.dread.min(1.0);
        fx.push(Fx::Fell(fall));
        dids.push(Did::Fell(match fall {
            Fall::Dark => None,
            Fall::Caught(i) => Some(i as u8),
        }));
    }

    fn draw(&mut self, hands: &Hands, fx: &mut Vec<Fx>) {
        // (The next that is not empty.)
        let next = || (1..SLOTS).map(|i| (self.hand + i) % SLOTS).find(|i| self.bag[*i].is_some());
        let to = hands.draw.or_else(|| hands.next.then(next).flatten()).filter(|to| *to < SLOTS && *to != self.hand);
        if let Some(to) = to.filter(|_| self.swing > SWING_SECONDS) {
            self.hand = to;
            fx.push(Fx::Draw);
        }
    }

    fn strike(&mut self, house: &House, strike: bool, fx: &mut Vec<Fx>, dids: &mut Vec<Did>) {
        // (An empty hand finds what else there is.)
        let Some(slot) = self.slot(true).filter(|_| strike && self.swing > SWING_SECONDS) else { return };
        let Some(with) = self.bag[slot] else { return };
        self.hand = slot;
        self.swing = 0.0;
        fx.push(Fx::Swing);
        let ahead = self.ahead();
        let near = house.small.iter().enumerate().map(|(i, s)| (i, s.at - self.at)).filter(|(_, off)| off.length() < STRIKE_METRES && (off.length() < 0.7 || off.normalize().dot(ahead) > 0.5));
        let hit = self.grab.map(|(i, _)| i).or_else(|| near.min_by(|a, b| a.1.length().total_cmp(&b.1.length())).map(|(i, _)| i));
        if let Some(i) = hit {
            // It is good for one time.
            (self.bag[slot], self.grab, self.spared) = (None, None, SPARED_SECONDS);
            self.hand = self.slot(true).unwrap_or(slot);
            dids.push(Did::Strike { small: i as u8, with });
        }
    }

    fn go(&mut self, place: &Place, house: &House, hands: &Hands, dt: f32, fx: &mut Vec<Fx>) {
        let step = hands.step;
        self.runs = hands.run && !self.winded && step.y > 0.3;
        self.breath = (self.breath + if self.runs { -dt / BREATH_SECONDS } else { dt / REST_SECONDS }).clamp(0.0, 1.0);
        if self.breath == 0.0 && !self.winded {
            self.winded = true;
            fx.push(Fx::Winded);
        }
        self.winded &= self.breath < WINDED;
        let pace = if self.runs { RUN_METRES_PER_SECOND } else { PACE_METRES_PER_SECOND };
        let ahead = self.ahead();
        let right = Vec2::new(-ahead.y, ahead.x);
        let by = (right * step.x + ahead * step.y).clamp_length_max(1.0) * pace * dt;
        let to = place.walk(self.at, by, house.open(), &house.doors);
        let before = self.walked;
        self.walked += self.at.distance(to);
        self.at = to;
        if (before / METRES_PER_STEP).floor() < (self.walked / METRES_PER_STEP).floor() {
            fx.push(Fx::Step);
        }
    }

    fn touch(&mut self, place: &Place, house: &House, thing: Option<Thing>, hands: &Hands, dt: f32, fx: &mut Vec<Fx>, dids: &mut Vec<Did>) {
        // To get somebody up takes a while, and both hands.
        self.lifting = match thing {
            Some(Thing::Fallen(id)) if hands.holds => {
                let far = self.lifting + dt / LIFT_SECONDS;
                if far >= 1.0 {
                    dids.push(Did::Lift(id));
                }
                far % 1.0
            }
            Some(Thing::Caged(i)) if hands.holds && house.ready(i) && place.at_lock(place.stands[i], self.at) => {
                if self.lifting == 0.0 {
                    fx.push(Fx::Key);
                }
                let far = self.lifting + dt / FREE_SECONDS;
                if far >= 1.0 {
                    dids.push(Did::Free(i as u8));
                }
                // (Just above nothing: it is the same key in the same lock until the host has heard.)
                if far >= 1.0 { 1e-3 } else { far }
            }
            _ => 0.0,
        };
        if !hands.touch {
            return;
        }
        match thing {
            Some(Thing::Caged(i)) if !house.ready(i) => fx.push(Fx::NotYet),
            Some(Thing::Freed(_)) => {
                self.charge = 1.0;
                fx.push(Fx::Refilled);
            }
            Some(Thing::Battery(i)) => dids.push(Did::Take(i as u8)),
            Some(Thing::Weapon(i)) => dids.push(Did::Arm(i as u8)),
            Some(Thing::Door(i)) => dids.push(Did::Door { which: i as u8, open: !house.doors[i] }),
            Some(Thing::Light(id)) => dids.push(Did::Ask(id)),
            Some(Thing::Caged(_) | Thing::Fallen(_)) | None => {}
        }
    }

    fn burn(&mut self, switch: bool, dt: f32, fx: &mut Vec<Fx>) {
        if switch && self.charged() {
            self.unlit = !self.unlit;
            fx.push(Fx::Switch(!self.unlit));
        }
        if !self.shines() {
            return;
        }
        let before = self.charge;
        self.charge = (self.charge - dt / CHARGE_SECONDS).max(0.0);
        if before > LOW && self.charge <= LOW {
            fx.push(Fx::Low);
        }
        if self.charge == 0.0 {
            fx.push(Fx::Out);
        }
    }

    fn fear(&mut self, place: &Place, house: &House, friends: &[(u8, Pose)], dt: f32) {
        let beside = friends.iter().any(|(_, p)| p.shines() && p.at.distance(self.at) < BESIDE_METRES && place.sees(self.at, p.at, &house.doors));
        let light = self.shines() || beside || house.by_a_fire(place, self.at) || place.outside(self.at);
        self.dread = if light { (self.dread - dt / MEND_SECONDS).max(0.0) } else { self.dread + dt / DARK_SECONDS };
    }
}

/// Plays by itself: gets friends up, goes to the nearest cage that no friend is nearer
/// to, around the small ones, and out. For tests, and for taking pictures.
pub fn autopilot(me: &Walker, house: &House, friends: &[(u8, Pose)], place: &Place) -> Hands {
    const TURN_PER_FRAME: f32 = 0.12;
    /// It switches the light off when one is this near, for as long as it can bear that, and keeps this far away if it can.
    const WARY_METRES: f32 = 10.0;
    const SHUN_METRES: f32 = 5.0;
    let bears = me.dread < if me.unlit { 0.7 } else { 0.2 };
    let light = me.charged() && (bears && house.nearest(me.at).is_some_and(|(far, _)| far < WARY_METRES)) != me.unlit;
    if place.outside(me.at) {
        return Hands::default();
    }
    let reach = me.reach(place, house, friends);
    // (Nobody turns a key with one of them at their heels.)
    const HEELS_METRES: f32 = 4.0;
    let hunted = house.small.iter().any(|s| s.hunts() && s.at.distance(me.at) < HEELS_METRES);
    let unlocks = matches!(reach, Some(Thing::Caged(i)) if house.ready(i) && !hunted && place.at_lock(place.stands[i], me.at));
    if unlocks || matches!(reach, Some(Thing::Fallen(_))) {
        return Hands { holds: true, light, ..Default::default() };
    }
    let up: Vec<Vec2> = friends.iter().filter(|(_, p)| !p.down).map(|(_, p)| p.at).collect();
    let mine = |goal: Vec2| up.iter().all(|p| p.distance(goal) > me.at.distance(goal));
    let fallen: Vec<Vec2> = friends.iter().filter(|(_, p)| p.down).map(|(_, p)| p.at).filter(|p| mine(*p)).collect();
    let cold: Vec<Vec2> = place.stands.iter().zip(&house.lit).enumerate().filter(|(i, (_, lit))| !**lit && house.ready(*i)).map(|(_, (p, _))| *p + place.front(*p) * TILE).collect();
    let own: Vec<Vec2> = cold.iter().copied().filter(|p| mine(*p)).collect();
    let goals = if !me.charged() && house.lit.contains(&true) && !house.all_lit() {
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
    let Some(way) = around.or_else(|| goals.iter().filter_map(|goal| place.way(me.at, *goal, house.open())).min_by_key(Vec::len)) else { return Hands { light, ..Default::default() } };
    // Before a cage: up to it.
    let cage = place.stands.iter().zip(&house.lit).enumerate().find(|(i, (p, lit))| !**lit && house.ready(*i) && Place::under(**p + place.front(**p) * TILE) == Place::under(me.at)).map(|(_, (p, _))| *p);
    let to = cage.or(way.get(1).or(way.first()).copied()).unwrap_or(me.at) - me.at;
    let turn = (me.yaw - f32::atan2(-to.x, -to.y) + PI).rem_euclid(PI * 2.0) - PI;
    // Shut doors are opened when one gets to them.
    let next = way.get(1).and_then(|p| place.door(Place::under(*p))).or(place.door(Place::under(me.at)));
    let chased = house.small.iter().filter(|s| s.hunts()).map(|s| s.at.distance(me.at)).fold(f32::MAX, f32::min);
    let touch = match reach {
        Some(Thing::Door(i)) => !house.doors[i] && next == Some(i),
        Some(Thing::Weapon(_)) => true,
        Some(Thing::Freed(_)) => me.charge < 0.5,
        Some(Thing::Battery(_)) => me.charge < 0.5,
        Some(Thing::Light(_)) => true,
        _ => false,
    };
    Hands { look: Vec2::new(turn.clamp(-TURN_PER_FRAME, TURN_PER_FRAME), 0.0), step: if turn.abs() < 0.5 { Vec2::Y } else { Vec2::ZERO }, touch, light, run: chased < 7.0, strike: me.grab.is_some() || chased < 1.6, ..Default::default() }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{house::End, place::LEVELS};

    const FRAME: f32 = 1.0 / 60.0;

    /// A whole night in one place: what `round` does, without the lines between machines.
    struct Night {
        place: Place,
        house: House,
        all: Vec<Walker>,
    }

    impl Night {
        fn new(players: u8, seed: u64) -> Self {
            Self::at(0, players, seed)
        }
        fn at(level: usize, players: u8, seed: u64) -> Self {
            let place = Place::level(level);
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
                all_fx.extend(news.iter().filter_map(|n| w.hear(&self.place, n, i as u8)));
            }
            (all_fx, news)
        }
    }

    /// Each part of the mansion by itself, alone and together: `won` is how many of the nights, at
    /// least and at most.
    fn plays(level: usize, won: (u32, u32)) {
        const NIGHTS: u64 = 24;
        for players in 1..=4 {
            let (mut through, mut lifted, mut tall) = (0, 0, 0);
            for seed in 0..NIGHTS {
                let mut night = Night::at(level, players, seed);
                let mut on = false;
                while night.house.end.is_none() && !on && night.house.seconds < 600.0 {
                    let (_, news) = night.step(autopilot);
                    lifted += news.iter().filter(|n| matches!(n, News::Lifted { .. })).count();
                    tall += news.iter().filter(|n| matches!(n, News::Tall(true))).count();
                    on = news.iter().any(|n| matches!(n, News::Level(_)));
                }
                assert!(on || night.house.end.is_some(), "level {level}, {players} players, night {seed}: it never ended");
                assert!(!on || level + 1 < LEVELS.len());
                through += (on || night.house.end == Some(End::Free)) as u32;
            }
            println!("level {level}, {players} players: {through} of {NIGHTS} nights won, {lifted} got up again, the tall one came {tall} times");
            assert!(std::env::var("TUNE").is_ok() || (won.0..=won.1).contains(&through), "{players} players: {through} of {NIGHTS}");
            assert!(tall > 0 && (lifted > 0) == (players > 1));
        }
    }

    // (One for each, so that they are played at the same time.)
    #[test]
    fn the_first_part_can_be_won() {
        plays(0, (15, 24));
    }
    #[test]
    fn the_second_part_can_be_won() {
        plays(1, (10, 24));
    }
    #[test]
    fn the_third_part_can_be_won() {
        plays(2, (5, 24));
    }
    #[test]
    fn the_last_part_can_be_won_but_not_always() {
        plays(3, (4, 22));
    }

    #[test]
    fn who_goes_on_keeps_what_they_carry_and_stands_again() {
        let mut night = Night::new(2, 1);
        night.all[0].carry(Weapon::Poker);
        night.house.lit.fill(true);
        night.house.gate = 1.0;
        night.all[1].dread = 2.0;
        night.step(|_, _, _, _| Hands::default());
        night.all[0].at = night.place.exit;
        let (_, news) = night.step(|_, _, _, _| Hands::default());
        assert!(news.contains(&News::Level(1)) && night.house.end.is_none());
        let place = Place::level(1);
        let (one, two) = (night.all[0].on(&place, 0), night.all[1].on(&place, 1));
        assert!(one.weapon() == Some(Weapon::Poker) && !two.down() && two.charged() && two.level == 1);
        let house = night.house.next(&place, 2);
        assert!(house.freed() == 5 && house.night > 0.0 && house.seconds == 0.0 && house.fits(&place) && !house.fits(&night.place));
    }

    #[test]
    fn whoever_stands_still_is_found_or_lost() {
        for seed in 0..8 {
            let mut night = Night::new(1, seed);
            while night.house.end.is_none() {
                night.step(|_, _, _, _| Hands::default());
            }
            assert!(night.house.end == Some(End::Lost) && night.house.seconds < CHARGE_SECONDS + DARK_SECONDS + 1.0);
        }
    }

    #[test]
    fn a_friend_gets_one_up_and_only_both_down_is_the_end() {
        let mut night = Night::new(2, 1);
        night.all[1].at = night.all[0].at + Vec2::Y * 1.2;
        // (More than all of it: a light close by mends a little in the same frame.)
        night.all[1].dread = 2.0;
        let (fx, _) = night.step(|_, _, _, _| Hands::default());
        assert!(fx.contains(&Fx::Fell(Fall::Dark)) && night.all[1].down() && night.house.end.is_none());
        // Letting go too early does nothing.
        let hold = |w: &Walker, _: &House, _: &[(u8, Pose)], _: &Place| Hands { holds: !w.down(), ..Default::default() };
        (0..60).for_each(|_| drop(night.step(hold)));
        night.step(|_, _, _, _| Hands::default());
        assert!(night.all[1].down() && night.all[0].lifting == 0.0);
        (0..(LIFT_SECONDS / FRAME) as usize + 2).for_each(|_| drop(night.step(hold)));
        assert!(!night.all[1].down() && night.all[1].charged());
        night.all.iter_mut().for_each(|w| w.dread = 2.0);
        night.step(|_, _, _, _| Hands::default());
        assert_eq!(night.house.end, Some(End::Lost));
    }

    #[test]
    fn oil_shared_is_oil_given() {
        let mut night = Night::new(2, 1);
        night.all[1].at = night.all[0].at + Vec2::Y * 1.2;
        night.all[0].charge = 0.0;
        night.step(|w, _, _, _| Hands { touch: !w.charged(), ..Default::default() });
        assert!((night.all[0].charge - SHARED_CHARGE).abs() < 0.01 && (night.all[1].charge - (1.0 - SHARED_CHARGE)).abs() < 0.01);
    }

    #[test]
    fn switched_off_it_lasts() {
        let left = |unlit: bool| {
            let mut night = Night::new(1, 1);
            night.all[0].unlit = unlit;
            (0..300).for_each(|_| drop(night.step(|_, _, _, _| Hands::default())));
            1.0 - night.all[0].charge
        };
        assert!(left(false) > 0.05 && left(true) == 0.0);
    }

    #[test]
    fn a_key_frees_a_child_and_its_lamp_fills_the_flashlight() {
        let mut night = Night::new(1, 1);
        let touch = |_: &Walker, _: &House, _: &[(u8, Pose)], _: &Place| Hands { touch: true, ..Default::default() };
        let stand = night.place.stands[0];
        let front = night.place.front(stand);
        (night.all[0].at, night.all[0].yaw) = (stand + front * 1.4, f32::atan2(front.x, front.y));
        // The key takes a hand, and a moment; letting go too early does nothing.
        let hold = |_: &Walker, _: &House, _: &[(u8, Pose)], _: &Place| Hands { holds: true, ..Default::default() };
        assert_eq!(night.step(hold).0, [Fx::Key]);
        (0..(FREE_SECONDS / FRAME) as usize - 5).for_each(|_| drop(night.step(hold)));
        night.step(|_, _, _, _| Hands::default());
        assert!(!night.house.lit[0] && night.all[0].lifting == 0.0);
        (0..(FREE_SECONDS / FRAME) as usize + 5).for_each(|_| drop(night.step(hold)));
        assert!(night.house.lit[0]);
        // From behind there is no lock.
        night.house.lit[0] = false;
        (night.all[0].at, night.all[0].yaw) = (stand - front * 1.4, f32::atan2(-front.x, -front.y));
        (0..(FREE_SECONDS / FRAME) as usize + 5).for_each(|_| drop(night.step(hold)));
        assert!(!night.house.lit[0]);
        night.house.lit[0] = true;
        night.all[0].charge = 0.0;
        assert_eq!(night.step(touch).0, [Fx::Refilled]);
        assert!(night.all[0].charge > 0.9);
    }

    #[test]
    fn a_weapon_saves_once() {
        for with in [Weapon::Knife, Weapon::Poker] {
            let mut night = Night::new(1, 1);
            night.all[0].carry(with);
            // One comes from behind, twice.
            for time in 0..2 {
                night.all[0].spared = 0.0;
                night.house.small = vec![crate::small::Small::standing(night.all[0].at + Vec2::new(0.0, -2.0), 0.0)];
                let mut seen = Vec::new();
                for _ in 0..240 {
                    let (fx, _) = night.step(|w, _, _, _| Hands { strike: w.grab.is_some(), ..Default::default() });
                    seen.extend(fx);
                }
                let grabbed = seen.iter().any(|f| matches!(f, Fx::Grabbed(_)));
                assert_eq!((grabbed, night.all[0].down()), (time == 0, time == 1), "{with:?} {seen:?}");
            }
        }
    }

    #[test]
    fn three_are_carried_and_each_is_drawn_and_used_by_itself() {
        let mut night = Night::new(1, 1);
        for weapon in [Weapon::Knife, Weapon::Poker, Weapon::Knife, Weapon::Poker] {
            night.all[0].carry(weapon);
        }
        assert_eq!(night.all[0].bag, [Some(Weapon::Knife), Some(Weapon::Poker), Some(Weapon::Knife)]);
        assert_eq!(night.all[0].weapon(), Some(Weapon::Knife));
        assert_eq!(night.step(|_, _, _, _| Hands { draw: Some(1), ..Default::default() }).0, [Fx::Draw]);
        assert_eq!(night.all[0].weapon(), Some(Weapon::Poker));
        // The poker is used up, and the knife after it comes into the hand.
        night.house.small = vec![crate::small::Small::standing(night.all[0].at + night.all[0].ahead(), 0.0)];
        night.step(|_, _, _, _| Hands { strike: true, ..Default::default() });
        assert_eq!((night.all[0].bag, night.all[0].weapon()), ([Some(Weapon::Knife), None, Some(Weapon::Knife)], Some(Weapon::Knife)));
        // The next one goes past the empty place.
        night.all[0].hand = 0;
        night.all[0].swing = 9.0;
        night.step(|_, _, _, _| Hands { next: true, ..Default::default() });
        assert_eq!(night.all[0].hand, 2);
    }

    #[test]
    fn breath_runs_out_and_comes_back() {
        let mut night = Night::new(1, 1);
        let run = |_: &Walker, _: &House, _: &[(u8, Pose)], _: &Place| Hands { step: Vec2::Y, run: true, ..Default::default() };
        let fx: Vec<Fx> = (0..(BREATH_SECONDS * 60.0) as usize + 5).flat_map(|_| night.step(run).0).collect();
        assert!(fx.contains(&Fx::Winded) && !night.all[0].runs);
        (0..(REST_SECONDS * 30.0) as usize).for_each(|_| drop(night.step(|_, _, _, _| Hands::default())));
        night.step(run);
        assert!(night.all[0].runs);
    }
}
