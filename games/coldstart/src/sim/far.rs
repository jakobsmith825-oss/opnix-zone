//! Playing together over a line, in words: what a guest says about themselves, and what the one who
//! keeps the world says about it. Everybody moves their own hero and answers for it, so nothing one
//! does ever waits for the line. How the words get there is [`crate::net`]'s business.

use super::{
    body::Life,
    car::Car,
    foe::{Foe, Side},
    game::{Ask, Game, Keep, MOST_PLAYERS, Named, Pose, Tell, Who},
    places::Changed,
};
use glam::{Vec2, Vec3};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

/// Steps between one telling and the next: twenty a second.
const EVERY: u64 = 3;
/// Metres within which somebody is told of what moves.
const TELLS: f32 = 150.0;
/// And of cars, which are seen from further off.
const TELLS_CARS: f32 = 240.0;
/// Seconds the clocks may be apart before one of them jumps.
const APART: f64 = 1.5;
/// How many times farther off than [`TELLS_CARS`] a car is forgotten: whoever stands right at the edge
/// is not told of it again and again.
const FORGETS_CARS: f32 = 1.15;
/// Metres under the ice from which a car is through it.
const THROUGH: f32 = 0.05;

/// How a car moves: all of it that changes from one moment to the next.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Moves {
    id: u32,
    at: Vec3,
    turns: [f32; 3],
    vel: Vec2,
    rise: f32,
    fuel: f32,
    parts: [f32; 4],
    steer: f32,
    skids: f32,
    lamps: bool,
    honks: bool,
}

impl Moves {
    fn of(c: &Car) -> Self {
        Self { id: c.id, at: c.at, turns: [c.yaw, c.pitch, c.roll], vel: c.vel, rise: c.rise, fuel: c.fuel, parts: c.parts, steer: c.steer, skids: c.skids, lamps: c.lamps, honks: c.honks }
    }
    fn sound(&self) -> bool {
        self.at.is_finite() && self.vel.is_finite() && self.turns.iter().chain(&self.parts).all(|v| v.is_finite()) && self.fuel.is_finite() && self.rise.is_finite() && self.steer.is_finite()
    }
    fn to(self, c: &mut Car) {
        (c.at, c.vel, c.rise, c.fuel, c.parts, c.steer, c.skids, c.lamps, c.honks) = (self.at, self.vel, self.rise, self.fuel, self.parts, self.steer, self.skids, self.lamps, self.honks);
        [c.yaw, c.pitch, c.roll] = self.turns;
    }
}

/// What a guest says.
#[derive(Serialize, Deserialize)]
pub enum Up {
    /// Only the newest matters.
    Here { step: u64, pose: Pose, level: u8, paint: u8, car: Option<Moves> },
    /// These all do.
    Asks(Vec<Ask>),
}

/// What the one who keeps the world says.
#[derive(Serialize, Deserialize)]
pub enum Word {
    /// Only the newest matters.
    Now { step: u64, clock: f64, who: Vec<(Who, Pose)>, foes: Vec<Foe>, cars: Vec<Moves> },
    /// These all do.
    Tells(Vec<Tell>),
}

fn sound(p: &Pose) -> bool {
    p.at.is_finite() && p.vel.is_finite() && [p.yaw, p.pitch, p.health, p.aim, p.t, p.seen, p.noise].iter().all(|v| v.is_finite()) && p.at.abs().max_element() < 1.0e6 && p.board.is_none_or(|b| b.k.is_finite() && b.yaw.is_finite() && b.spot.is_finite())
}

/// What is known of one of the guests.
struct Seat {
    who: Who,
    step: u64,
    cars: HashSet<u32>,
    out: Vec<Tell>,
}

/// The world's side of it.
#[derive(Default)]
pub struct Hosting {
    seats: Vec<Seat>,
    roster: Vec<Named>,
}

fn roster(game: &Game) -> Vec<Named> {
    let l = &game.hero.life;
    std::iter::once(Named { id: game.me, name: l.name.clone(), paint: l.paint, level: l.level }).chain(game.mates.iter().map(|m| Named { id: m.id, name: m.name.clone(), paint: m.paint, level: m.level })).collect()
}

impl Hosting {
    /// Somebody comes in: gives them a number, if there is room.
    pub fn welcome(&mut self, game: &mut Game, life: &Life) -> Option<Who> {
        if game.players() >= MOST_PLAYERS { return None }
        let who = (1..MOST_PLAYERS as Who).find(|n| game.mates.iter().all(|m| m.id != *n))?;
        // Two of one name are told apart.
        let taken = |n: &str| game.hero.life.name == n || game.mates.iter().any(|m| m.name == n);
        let name = if taken(&life.name) { format!("{} {}", life.name, who + 1) } else { life.name.clone() };
        let mut all = roster(game);
        all.push(Named { id: who, name, paint: life.paint, level: life.level });
        game.hear(Tell::Roster(all.clone()));
        // Everything that is not as it was made.
        for s in &mut self.seats { s.out.push(Tell::Roster(all.clone())) }
        let mut out = vec![Tell::Roster(all)];
        out.extend(game.places.changed.iter().filter(|(_, c)| **c != Changed::default()).map(|(c, k)| Tell::Chunk(*c, k.clone())));
        out.extend(game.drops.iter().map(|d| Tell::Drop(*d)));
        out.extend(game.patches.iter().map(|p| Tell::Patch(*p)));
        out.push(game.chart());
        out.push(Tell::Quests(game.quests.clone(), game.chapter));
        out.push(Tell::Events(game.events.clone()));
        out.push(Tell::Encounters(game.encounters.clone()));
        out.push(Tell::Hearth(game.embers));
        out.push(Tell::Bout { now: game.bout, best: game.best_round });
        out.append(&mut game.pastimes_now());
        out.push(Tell::Shared(game.kept.shared.clone()));
        out.extend(game.touches.iter().map(|(k, s)| Tell::Touched { chunk: k.0, n: k.1, how: super::touch::How::Rests, state: *s, words: String::new() }));
        out.push(Tell::Marks(game.marks.clone()));
        out.push(Tell::Notes(game.notes.clone()));
        out.push(Tell::Keep(Keep::Stash, game.stash.0.clone(), game.stash.1.clone()));
        self.seats.push(Seat { who, step: 0, cars: HashSet::new(), out });
        self.roster = roster(game);
        Some(who)
    }

    pub fn part(&mut self, game: &mut Game, who: Who) {
        self.seats.retain(|s| s.who != who);
        let name = game.name_of(who);
        game.leaves_us(who);
        game.tell(Tell::Toast(format!("{name} WENT HOME")));
        let all = roster(game);
        game.tell(Tell::Roster(all.clone()));
        game.tell(Tell::Marks(game.marks.clone()));
        self.roster = all;
    }

    /// Takes in what one of them said.
    pub fn hear(&mut self, game: &mut Game, who: Who, up: Up) {
        let Some(s) = self.seats.iter_mut().find(|s| s.who == who) else { return };
        match up {
            Up::Here { step, pose, level, paint, car } => {
                if step <= s.step || !sound(&pose) { return }
                s.step = step;
                game.posed(who, pose);
                if let Some(m) = game.mates.iter_mut().find(|m| m.id == who) { (m.level, m.paint) = (level.clamp(1, super::fair::LEVEL_MOST), paint) }
                if let Some(c) = car.filter(Moves::sound) && let Some(o) = game.cars.iter_mut().find(|o| o.id == c.id && o.seats[0] == Some(who)) {
                    c.to(o);
                    // Once it is through the ice it goes down, whoever still sits in it.
                    if c.parts[0] == 0.0 && game.places.ice(c.at) && c.at.y < game.places.ground(c.at.x, c.at.z) - THROUGH { game.director.ice.insert(c.id, 1.0); }
                }
            }
            Up::Asks(all) => for a in all.into_iter().take(super::fair::ASKS) {
                let held = super::fair::held_out(game, &a);
                if let Some(a) = game.fair(who, a) { game.settle(who, a) } else { game.gives_back(who, held) }
            },
        }
    }

    /// What there is to say after a step, to whom, and whether only the newest matters.
    pub fn after(&mut self, game: &mut Game) -> Vec<(Who, Word, bool)> {
        for (to, tell) in std::mem::take(&mut game.told) {
            for s in self.seats.iter_mut().filter(|s| to.is_none_or(|t| t == s.who)) {
                if let Tell::Car(c) = &tell { s.cars.insert(c.id); }
                s.out.push(tell.clone());
            }
        }
        let mut all = Vec::new();
        if game.steps.is_multiple_of(EVERY) {
            let now = roster(game);
            if now != self.roster {
                for s in &mut self.seats { s.out.push(Tell::Roster(now.clone())) }
                self.roster = now;
            }
            let own = game.pose();
            for s in &mut self.seats {
                let at = game.of(s.who);
                // Cars are told of once in full, and from then on only how they move.
                let near: Vec<&Car> = game.cars.iter().filter(|c| c.at.distance(at) < TELLS_CARS || c.seats.contains(&Some(s.who))).collect();
                for c in &near { if s.cars.insert(c.id) { s.out.push(Tell::Car(Box::new((*c).clone()))) } }
                // One that is far off, nobody tells them of any more: it would stand there for ever as it stood.
                let gone: Vec<u32> = s.cars.iter().filter(|id| !game.cars.iter().any(|c| c.id == **id && (c.at.distance(at) < TELLS_CARS * FORGETS_CARS || c.seats.contains(&Some(s.who))))).copied().collect();
                for id in gone { s.cars.remove(&id); s.out.push(Tell::CarGone(id)) }
                let cars = near.iter().filter(|c| c.used && c.seats[0] != Some(s.who)).map(|c| Moves::of(c)).collect();
                let who = std::iter::once((game.me, own)).chain(game.mates.iter().filter(|m| m.id != s.who).map(|m| (m.id, m.pose))).collect();
                let foes = game.foes.iter().filter(|f| f.at.distance(at) < TELLS || f.side == Side::Friend).cloned().collect();
                all.push((s.who, Word::Now { step: game.steps, clock: game.clock, who, foes, cars }, true));
            }
        }
        for s in &mut self.seats {
            if !s.out.is_empty() { all.push((s.who, Word::Tells(std::mem::take(&mut s.out)), false)) }
        }
        all
    }
}

/// A guest's side of it.
#[derive(Default)]
pub struct Visiting {
    step: u64,
}

impl Visiting {
    pub fn hear(&mut self, game: &mut Game, word: Word) {
        match word {
            Word::Tells(all) => for t in all {
                // A car somebody else moves: where it is shown stays where it was, so that it does not jump.
                game.hear(t);
            },
            Word::Now { step, clock, who, foes, cars } => {
                if step <= self.step { return }
                self.step = step;
                if clock > game.clock || game.clock - clock > APART { game.clock = clock }
                for (id, p) in who { game.posed(id, p) }
                game.shown(foes);
                let mine = game.hero.seat.filter(|s| s.1 == 0).map(|s| s.0);
                for c in cars { if mine != Some(c.id) && let Some(o) = game.cars.iter_mut().find(|o| o.id == c.id) { c.to(o) } }
            }
        }
    }

    /// What there is to say after a step.
    pub fn after(&mut self, game: &mut Game) -> Vec<(Up, bool)> {
        let mut all = Vec::new();
        if !game.asked.is_empty() { all.push((Up::Asks(std::mem::take(&mut game.asked)), false)) }
        if game.steps.is_multiple_of(EVERY) {
            let car = game.hero.seat.filter(|s| s.1 == 0).and_then(|_| game.my_car()).map(Moves::of);
            all.push((Up::Here { step: game.steps, pose: game.pose(), level: game.hero.life.level, paint: game.hero.life.paint, car }, true));
        }
        all
    }
}

impl Game {
    /// Somebody has gone: out of their seat, and off the map.
    pub fn leaves_us(&mut self, who: Who) {
        self.rise(who);
        self.mates.retain(|m| m.id != who);
        self.marks.retain(|m| m.0 != who);
        self.leaves_table(who);
        self.told.retain(|t| t.0 != Some(who));
    }

    /// The others, as the one who keeps the world says they are.
    fn shown(&mut self, now: Vec<Foe>) {
        let mut old = std::mem::take(&mut self.foes);
        for mut f in now {
            f.told = Some((f.at, f.yaw));
            if let Some(n) = old.iter().position(|o| o.id == f.id) {
                let o = old.swap_remove(n);
                // From where it is seen it goes to where it is: unless that is far away.
                if o.at.distance(f.at) < 6.0 { (f.at, f.yaw) = (o.at, o.yaw) }
                if o.mood == f.mood && (o.t - f.t).abs() < 0.25 { f.t = o.t }
            }
            self.foes.push(f);
        }
        // Who has fallen lies there a while yet.
        self.foes.extend(old.into_iter().filter(|o| !o.alive()));
    }
}

/// What a guest needs to begin with.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Begin {
    pub who: Who,
    pub seed: u64,
    pub clock: f64,
    /// Where the one who keeps the world is.
    pub at: Vec3,
}

