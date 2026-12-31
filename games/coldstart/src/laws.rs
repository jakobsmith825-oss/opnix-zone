//! The laws of the world: what must hold in every step of every game, whatever anybody does. No test has to
//! think of a mistake beforehand to find it: a [`Watch`] looks on while somebody plays, a hand at random, a
//! player made of code or a person, and says which law was broken, where and since when.
//!
//! Add a law here whenever somebody tells of something that must never be. `tests/laws.rs` then plays for
//! hours against all of them; with `COLDSTART_LAWS=1` the game itself writes them to its log.

use crate::sim::{Game, body::{TALL, WIDE}, car::Car, foe::Foe};
use glam::{Quat, Vec3};
use std::collections::BTreeMap;

/// What must hold.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Law {
    /// The dead lie on something.
    TheDeadLieDown,
    /// Whoever cannot fly stands on something.
    NobodyHangsInTheAir,
    /// Nobody is in a wall, or under the ground.
    NobodyIsInAWall,
    /// Two bodies are not in one place.
    NobodyIsInsideAnother,
    /// Whoever does not sit in a car is not in it.
    NobodyIsInsideACar,
    /// One seat, one body; and both the car and whoever sits in it know.
    ASeatIsForOne,
    /// From one step to the next somebody one can see goes as far as they can, and no further.
    NobodyJumps,
    /// Nobody goes after somebody for good without being asked.
    NobodyFollowsForEver,
    /// A place is a place: no number is broken.
    NumbersAreNumbers,
    /// What two machines show of the same thing is the same.
    EverybodySeesTheSame,
}

/// How long it may be so before it is a fault, in seconds: a moment is a stumble.
fn patience(law: Law) -> f32 {
    match law {
        Law::TheDeadLieDown => 2.0,
        Law::NobodyHangsInTheAir => 2.0,
        Law::NobodyIsInAWall => 1.0,
        Law::NobodyIsInsideAnother => 1.5,
        Law::NobodyIsInsideACar => 0.5,
        Law::ASeatIsForOne => 1.0,
        Law::NobodyFollowsForEver => 150.0,
        Law::EverybodySeesTheSame => 1.5,
        Law::NobodyJumps | Law::NumbersAreNumbers => 0.0,
    }
}

/// One law, broken.
#[derive(Clone, Debug)]
pub struct Broken { pub law: Law, pub at: Vec3, pub step: u64, pub what: String }

/// Metres something may be over what it stands on.
const OFF_THE_GROUND: f32 = 0.45;
/// How much of its width and height has to be in something before it counts as in it.
const CORE: f32 = 0.45;
/// Metres from somebody who plays within which anything counts: beyond nobody looks.
const LOOKED_AT: f32 = 60.0;
/// Metres one step may take anybody, and those who sit in a car.
const A_STEP: f32 = 1.2;
/// Metres to whoever plays within which one goes after them.
const AT_ONES_HEELS: f32 = 14.0;
/// Metres two machines may differ by, and seconds of way on top of it: that long a word is under way.
const DIFFER: f32 = 1.2;
const UNDER_WAY: f32 = 0.45;
/// Metres within which what two machines show is held against each other.
const COMPARED: f32 = 45.0;

/// Whoever looks on.
#[derive(Default)]
pub struct Watch {
    /// Since how many seconds something is so, and whether it was so in the look just now.
    since: BTreeMap<(Law, u64), (f32, bool)>,
    /// Told once and not again.
    told: std::collections::BTreeSet<(Law, u64)>,
    last: BTreeMap<u32, Vec3>,
    pub broken: Vec<Broken>,
}

fn pair(a: u32, b: u32) -> u64 { u64::from(a.min(b)) << 32 | u64::from(a.max(b)) }

/// Whether a body at that place has its middle in the car, in the car's own measures.
fn in_car(c: &Car, at: Vec3, tall: f32) -> bool {
    let to = Quat::from_rotation_y(-c.yaw) * (at - c.at);
    let h = c.half() - Vec3::splat(0.12);
    to.x.abs() < h.x && to.z.abs() < h.z && to.y + tall * 0.8 > 0.0 && to.y < h.y
}

fn says(f: &Foe) -> String { format!("{} {:?} (no {}, {:?}, {:?})", f.name.as_deref().unwrap_or("A"), f.kind, f.id, f.mood, f.side) }

impl Watch {
    fn is(&mut self, law: Law, who: u64, at: Vec3, step: u64, dt: f32, what: impl FnOnce() -> String) {
        let e = self.since.entry((law, who)).or_insert((0.0, false));
        e.1 = true;
        e.0 += dt;
        if e.0 >= patience(law) && self.told.insert((law, who)) { self.broken.push(Broken { law, at, step, what: what() }) }
    }
    /// What was not so in this look is over.
    fn forget(&mut self, mine: impl Fn(Law) -> bool) {
        self.since.retain(|(law, _), e| !mine(*law) || std::mem::take(&mut e.1));
    }

    /// Looks at the world of one machine. To be called after every so many seconds.
    pub fn looks(&mut self, g: &Game, dt: f32) {
        let step = g.steps;
        let near = |p: Vec3| g.everybody().any(|e| e.distance(p) < LOOKED_AT);
        let there = |p: Vec3| g.places.at(p).is_some();
        let h = &g.hero;
        if !h.at.is_finite() || !h.vel.is_finite() || !h.life.health.is_finite() { self.is(Law::NumbersAreNumbers, 0, h.at, step, dt, || "THE HERO".into()) }
        if h.seat.is_none() && there(h.at) {
            if g.places.blocked(h.at + Vec3::Y * TALL * 0.3, WIDE * CORE, TALL * CORE).is_some() || h.at.y < g.places.ground(h.at.x, h.at.z) - 0.6 { self.is(Law::NobodyIsInAWall, 0, h.at, step, dt, || "THE HERO".into()) }
            for c in &g.cars { if in_car(c, h.at, TALL * 0.6) { self.is(Law::NobodyIsInsideACar, u64::from(c.id), h.at, step, dt, || format!("THE HERO, IN A {:?}", c.kind)) } }
        }
        if g.keeps {
            for c in &g.cars {
                for (n, who) in c.seats.iter().enumerate() {
                    let Some(who) = *who else { continue };
                    let sits = if who == g.me { h.seat } else { g.mates.iter().find(|m| m.id == who).and_then(|m| m.pose.seat) };
                    if sits != Some((c.id, n as u8)) || c.seats.iter().filter(|s| **s == Some(who)).count() > 1 { self.is(Law::ASeatIsForOne, u64::from(c.id) << 8 | n as u64, c.at, step, dt, || format!("SEAT {n} OF A {:?} HAS {who}, WHO SITS IN {sits:?}", c.kind)) }
                }
            }
        }
        for m in g.mates.iter().filter(|m| m.pose.seat.is_some()) {
            if m.pose.seat == h.seat { self.is(Law::ASeatIsForOne, 1 << 40 | u64::from(m.id), m.at, step, dt, || format!("{} SITS ON THE HERO", m.name)) }
        }
        for (n, f) in g.foes.iter().enumerate() {
            if !f.at.is_finite() || !f.health.is_finite() { self.is(Law::NumbersAreNumbers, u64::from(f.id), h.at, step, dt, || says(f)); continue }
            if !near(f.at) || !there(f.at) { continue }
            let facts = f.kind.facts();
            let id = u64::from(f.id);
            let stands = g.places.support(f.at, facts.wide * 0.8, 0.5);
            let drawn = f.at.y + if f.alive() { 0.0 } else { f.lift() };
            if !f.alive() {
                if drawn - stands > OFF_THE_GROUND { self.is(Law::TheDeadLieDown, id, f.at, step, dt, || format!("{} LIES {:.1} M UP", says(f), drawn - stands)) }
                continue;
            }
            if f.kind.aloft() == 0.0 && f.at.y - stands > OFF_THE_GROUND && !g.cars.iter().any(|c| c.at.distance(f.at) < 5.0) { self.is(Law::NobodyHangsInTheAir, id, f.at, step, dt, || format!("{} IS {:.1} M UP", says(f), f.at.y - stands)) }
            // The large ones step over things.
            if facts.wide < 0.8 && f.age > 3.0 && g.places.blocked(f.at + Vec3::Y * facts.tall * 0.35, facts.wide * CORE, facts.tall * 0.3).is_some() { self.is(Law::NobodyIsInAWall, id, f.at, step, dt, || says(f)) }
            for o in g.foes[n + 1..].iter().filter(|o| o.alive()) {
                let of = o.kind.facts();
                let apart = f.at.with_y(0.0).distance(o.at.with_y(0.0));
                if apart < (facts.wide + of.wide) * CORE && f.at.y + f.lift() < o.at.y + o.lift() + of.tall && o.at.y + o.lift() < f.at.y + f.lift() + facts.tall { self.is(Law::NobodyIsInsideAnother, pair(f.id, o.id), f.at, step, dt, || format!("{} AND {}, {apart:.2} M APART", says(f), says(o))) }
            }
            if facts.wide < 0.8 { for c in &g.cars { if in_car(c, f.at, facts.tall) && f.kind.aloft() == 0.0 { self.is(Law::NobodyIsInsideACar, pair(f.id, c.id) | 1 << 63, f.at, step, dt, || format!("{} IN A {:?}", says(f), c.kind)) } } }
            if !f.wild() && f.at.distance(h.at) < AT_ONES_HEELS && f.quest.is_none() && h.vel.length() > 1.0 { self.is(Law::NobodyFollowsForEver, id, f.at, step, dt, || says(f)) }
            else if let Some(e) = self.since.get_mut(&(Law::NobodyFollowsForEver, id)) { e.1 = f.at.distance(h.at) < AT_ONES_HEELS * 2.0 }
            if let Some(last) = self.last.get(&f.id) {
                let by = last.distance(f.at);
                let may = A_STEP + (facts.run * 4.0 + 24.0) * dt;
                if by > may && f.at.distance(h.at) < LOOKED_AT * 0.7 && f.age > 1.0 { self.is(Law::NobodyJumps, id, f.at, step, dt, || format!("{} WENT {by:.1} M AT ONCE", says(f))) }
            }
        }
        self.last = g.foes.iter().map(|f| (f.id, f.at)).collect();
        self.forget(|l| l != Law::EverybodySeesTheSame);
    }

    /// Holds what one machine shows against what the one that keeps the world has.
    pub fn compares(&mut self, keeper: &Game, guest: &Game, dt: f32) {
        const SAME: Law = Law::EverybodySeesTheSame;
        let (me, step) = (guest.hero.at, keeper.steps);
        let tag = |kind: u64, id: u64| kind << 56 | u64::from(guest.me) << 48 | id;
        let name = &guest.hero.life.name;
        let off = (keeper.clock - guest.clock).abs();
        if off > 1.0 { self.is(SAME, tag(1, 0), me, step, dt, || format!("{name}: THE CLOCK IS {off:.1} S OFF")) }
        let far = |a: Vec3, b: Vec3, pace: f32| a.distance(b) > DIFFER + pace * UNDER_WAY;
        // Who is there, and what they are doing.
        for m in &guest.mates {
            let (at, vel, seat, down, resting, hand) = if m.id == keeper.me {
                let h = &keeper.hero;
                (h.at, h.vel, h.seat, h.down.is_some(), h.resting, h.gun().is_some())
            } else if let Some(k) = keeper.mates.iter().find(|k| k.id == m.id) {
                (k.at, k.pose.vel, k.pose.seat, k.pose.down.is_some(), k.pose.resting, k.pose.gun.is_some())
            } else { self.is(SAME, tag(2, u64::from(m.id)), m.at, step, dt, || format!("{name} SEES {}, WHO IS NOT THERE", m.name)); continue };
            let id = u64::from(m.id);
            let pace = keeper.cars.iter().find(|c| seat.is_some_and(|s| s.0 == c.id)).map_or(vel.length(), |c| c.vel.length());
            if far(at, m.at, pace) { self.is(SAME, tag(3, id), at, step, dt, || format!("{name} SEES {} {:.1} M FROM WHERE THEY ARE", m.name, at.distance(m.at))) }
            if seat != m.pose.seat { self.is(SAME, tag(4, id), at, step, dt, || format!("{name} SEES {} IN SEAT {:?}, NOT {seat:?}", m.name, m.pose.seat)) }
            if down != m.pose.down.is_some() { self.is(SAME, tag(5, id), at, step, dt, || format!("{name} SEES {} {}", m.name, if down { "STAND, WHO LIES THERE" } else { "LIE THERE, WHO STANDS" })) }
            if resting != m.pose.resting { self.is(SAME, tag(6, id), at, step, dt, || format!("{name} SEES {} REST, OR NOT, AND IT IS THE OTHER WAY", m.name)) }
            if hand != m.pose.gun.is_some() { self.is(SAME, tag(7, id), at, step, dt, || format!("{name} SEES {} WITH THE WRONG THING IN HAND", m.name)) }
        }
        // Oneself, as the others have one.
        if let Some(k) = keeper.mates.iter().find(|k| k.id == guest.me) {
            let h = &guest.hero;
            if h.down.is_some() != k.pose.down.is_some() { self.is(SAME, tag(8, 0), me, step, dt, || format!("{name} LIES THERE FOR ONE AND STANDS FOR THE OTHER")) }
            if h.seat != k.pose.seat { self.is(SAME, tag(8, 1), me, step, dt, || format!("{name} SITS IN {:?}, FOR THE KEEPER IN {:?}", h.seat, k.pose.seat)) }
        }
        // Foes and friends, the living and the dead.
        for f in keeper.foes.iter().filter(|f| f.at.distance(me) < COMPARED) {
            let id = u64::from(f.id);
            match guest.foes.iter().find(|o| o.id == f.id) {
                None => if f.alive() { self.is(SAME, tag(9, id), f.at, step, dt, || format!("{name} DOES NOT SEE {}", says(f))) },
                Some(o) => {
                    if o.alive() != f.alive() { self.is(SAME, tag(10, id), f.at, step, dt, || format!("{name} SEES {}, WHO IS {}", says(o), if f.alive() { "ALIVE" } else { "DEAD" })) }
                    if f.alive() && far(f.at, o.at, f.kind.facts().run) { self.is(SAME, tag(11, id), f.at, step, dt, || format!("{name} SEES {} {:.1} M FROM WHERE IT IS", says(f), f.at.distance(o.at))) }
                }
            }
        }
        for o in guest.foes.iter().filter(|o| o.alive() && o.at.distance(me) < COMPARED && !keeper.foes.iter().any(|f| f.id == o.id)) { self.is(SAME, tag(12, u64::from(o.id)), o.at, step, dt, || format!("{name} SEES {}, WHO IS NOT THERE", says(o))) }
        // Cars.
        for c in keeper.cars.iter().filter(|c| c.at.distance(me) < COMPARED) {
            let id = u64::from(c.id);
            let Some(o) = guest.cars.iter().find(|o| o.id == c.id) else { self.is(SAME, tag(13, id), c.at, step, dt, || format!("{name} DOES NOT SEE THE {:?}", c.kind)); continue };
            if far(c.at, o.at, c.vel.length()) { self.is(SAME, tag(14, id), c.at, step, dt, || format!("{name} SEES THE {:?} {:.1} M FROM WHERE IT IS", c.kind, c.at.distance(o.at))) }
            if c.seats != o.seats { self.is(SAME, tag(15, id), c.at, step, dt, || format!("{name} SEES {:?} IN THE {:?}, NOT {:?}", o.seats, c.kind, c.seats)) }
            if c.lamps != o.lamps { self.is(SAME, tag(16, id), c.at, step, dt, || format!("{name} SEES THE LAMPS OF THE {:?} WRONG", c.kind)) }
        }
        // Doors, boards, and what has been opened, put up or taken.
        for (k, ours) in keeper.places.changed.iter().filter(|(k, _)| (**k - crate::sim::world::chunk_of(me)).abs().max_element() <= 1) {
            let same = guest.places.changed.get(k).is_some_and(|t| t.gates.iter().all(|(n, s)| ours.gates.get(n) == Some(s)) && ours.gates.iter().all(|(n, s)| t.gates.get(n) == Some(s)) && t.placed.len() == ours.placed.len() && t.cleared == ours.cleared && t.taken == ours.taken);
            if !same && *ours != crate::sim::places::Changed::default() { self.is(SAME, tag(17, u64::from(k.x as u16) << 16 | u64::from(k.y as u16)), me, step, dt, || format!("{name} SEES OTHER DOORS, BOARDS OR THINGS IN {k}")) }
        }
        let who = guest.me;
        self.since.retain(|(law, id), e| *law != SAME || (*id >> 48 & 0xff) != u64::from(who) || std::mem::take(&mut e.1));
    }
}
