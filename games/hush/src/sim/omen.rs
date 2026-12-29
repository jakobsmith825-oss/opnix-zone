//! What happens on a floor that did not have to: something comes up the stair behind you, or
//! the lamps go out, or a bell begins that nobody is ringing. Told by the host, and only while
//! there is nothing worse going on. Those who live through one are owed something.

use super::{
    foe::State,
    game::{Fx, Game, Loot, Snd},
    map::{Floor, Placed, Prop, Tile},
};
use crate::data::{deeds, foes::{Able, Kind}, regions::{self, REGIONS}};
use glam::{IVec2, Vec2};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Strange {
    /// One of the two who walk the whole stair has your step in its ear.
    Hunted(Kind),
    /// Every lamp there is, one after another.
    Blackout,
    /// A bell that calls them, three times.
    Toll,
    RedHour,
    /// Something with a sack, in a hurry.
    Thief,
    /// They are carrying somebody. They would like it dark.
    Bearers,
}

impl Strange {
    /// All but the hunt, which is one of two.
    const PLAIN: [Strange; 5] = [Strange::Blackout, Strange::Toll, Strange::RedHour, Strange::Thief, Strange::Bearers];

    fn mark(self) -> u8 {
        match self {
            Strange::Hunted(Kind::TenthBell) => 60,
            Strange::Hunted(_) => 61,
            Strange::Blackout => 62,
            Strange::Toll => 63,
            Strange::RedHour => 64,
            Strange::Thief => 65,
            Strange::Bearers => 66,
        }
    }
}

/// How far it has got.
#[derive(Clone, Debug, Default)]
pub struct Night {
    /// What is to come, or is under way.
    pub what: Option<Strange>,
    /// Seconds until it begins, once they have gone far enough in.
    until: f32,
    pub under_way: bool,
    t: f32,
    n: u32,
    who: Vec<u32>,
    at: Vec2,
    way: Vec<u16>,
    seen: f32,
    /// Fallen on this floor, and how often its bell was rung again.
    pub felled: u32,
    pub rung: u32,
    /// Seconds since the guardian's fight began, and perfect blocks in it.
    pub fight: f32,
}

const DARK: f32 = 38.0;
const RED: f32 = 75.0;

impl Game {
    /// What is strange here just now, for the light and the music of it.
    pub fn strange(&self) -> Option<Strange> {
        self.night.what.filter(|_| self.night.under_way)
    }

    /// For the light of it: what it is, and how long it has been going on.
    pub fn strange_for(&self) -> Option<(Strange, f32)> {
        self.strange().map(|s| (s, self.night.t))
    }

    /// What the host says of it.
    pub(super) fn hear_strange(&mut self, odd: Option<(Strange, f32)>, felled: u32) {
        self.night.what = odd.map(|o| o.0);
        self.night.under_way = odd.is_some();
        self.night.t = odd.map_or(0.0, |o| o.1);
        self.night.felled = felled;
    }

    /// On coming to a floor: whether something is going to happen on it.
    pub(super) fn foretell(&mut self) {
        self.night = Night::default();
        let floor = self.floor.number;
        if self.away || self.in_town() || floor == super::world::BARN || self.floor.hall.is_some() || self.depth() < 2 {
            return;
        }
        // The longer nothing has happened, the sooner something will.
        if !self.rng.chance(0.30 + 0.22 * self.quiet as f32) {
            self.quiet += 1;
            return;
        }
        self.quiet = 0;
        let depth = self.depth();
        let mut all: Vec<Strange> = Strange::PLAIN.to_vec();
        if depth >= 5 {
            all.push(Strange::Hunted(Kind::TenthBell));
        }
        if depth >= 11 {
            all.push(Strange::Hunted(Kind::Collector));
        }
        // What they have not seen yet comes first.
        let new: Vec<Strange> = all.iter().copied().filter(|s| !self.save.deeds.contains(&s.mark())).collect();
        let from = if new.is_empty() || self.rng.chance(0.2) { &all } else { &new };
        self.night.what = self.rng.pick(from).copied();
        self.night.until = self.rng.range(14.0, 55.0);
    }

    /// Makes one begin now, on this floor.
    pub fn befall(&mut self, what: Strange) {
        self.night = Night { what: Some(what), ..Night::default() };
        self.night.until = 0.0;
        self.begin_strange();
    }

    pub(super) fn omen_step(&mut self, dt: f32) {
        if self.in_town() || self.away {
            return;
        }
        for o in self.others.iter_mut() {
            // Those who are elsewhere do not count their own seconds here.
            o.body.since_hurt += if o.far { dt } else { 0.0 };
        }
        if self.lord.is_some() {
            self.night.fight += dt;
        } else {
            self.night.fight = 0.0;
        }
        let Some(what) = self.night.what else { return };
        if self.night.under_way {
            self.night.t += dt;
            return self.strange_step(what, dt);
        }
        let far = self.bodies().all(|(_, b, _)| b.at.distance(self.floor.start) > 14.0);
        let calm = self.lord.is_none() && self.riddle.lit.is_empty() && !self.foes.iter().any(|f| f.awake() && f.alive() && f.at.distance(self.body.at) < 14.0);
        if far && calm && self.body.life > self.body.max_life * 0.35 {
            self.night.until -= dt;
            if self.night.until <= 0.0 {
                self.begin_strange();
            }
        }
    }

    /// A cell some steps from the delver, out of their sight if there is one.
    fn some_way_off(&mut self, near: u16, far: u16) -> Option<Vec2> {
        let here = Floor::cell(self.body.at);
        let steps = self.floor.distances(here, |t| t.walks() || t == Tile::Door);
        let w = self.floor.w;
        let all: Vec<IVec2> = (0..steps.len()).filter(|i| (near..=far).contains(&steps[*i]) && self.floor.tiles[*i].walks()).map(|i| IVec2::new(i as i32 % w, i as i32 / w)).collect();
        let unseen: Vec<IVec2> = all.iter().copied().filter(|c| self.bodies().all(|(_, b, _)| !self.floor.sees(b.at, Floor::middle(*c)))).collect();
        self.rng.pick(if unseen.is_empty() { &all } else { &unseen }).map(|c| Floor::middle(*c))
    }

    /// One of those who belong here, that can come running.
    fn local(&mut self) -> Kind {
        let fit: Vec<Kind> = REGIONS[self.floor.region].foes.iter().copied().filter(|k| !k.can(Able::Hides) && !k.can(Able::Stone) && !k.can(Able::Steals) && k.facts().pace >= 1.5).collect();
        self.rng.pick(&fit).copied().unwrap_or(Kind::Rattlebone)
    }

    fn send(&mut self, kind: Kind, at: Vec2) -> u32 {
        let level = self.level();
        let id = self.add_foe(kind, at, level);
        let to = self.body.at;
        if let Some(f) = self.foes.last_mut() {
            f.yaw = super::map::toward(to - at);
            f.wake();
        }
        id
    }

    fn begin_strange(&mut self) {
        let Some(what) = self.night.what else { return };
        let hero = self.body.at;
        self.night.at = hero;
        self.night.t = 0.0;
        match what {
            Strange::Hunted(kind) => {
                self.sound(Snd::Knell);
                if kind == Kind::TenthBell {
                    self.banner("", "THEY MADE NINE BELLS. YOU CAN HEAR A TENTH, AND IT IS WALKING.");
                } else {
                    self.banner("", "SOMETHING IS COMING DOWN THE STAIR BEHIND YOU. IT IS TRYING YOUR FOOTSTEPS.");
                }
            }
            Strange::Blackout => {
                self.sound(Snd::LampOut);
                self.banner("", "THE LAMPS ARE GOING OUT. SOMETHING IS PUTTING THEM OUT. STAY ALIVE UNTIL THEY COME BACK.");
            }
            Strange::Toll => {
                self.sound(Snd::Knell);
                self.fx.push(Fx::Wave { at: hero, radius: 12.0, element: crate::data::arms::Element::Toll });
                self.banner("THE TOLL", "SOMEBODY IS RINGING FOR THEM. THREE TIMES. STAND YOUR GROUND.");
            }
            Strange::RedHour => {
                self.sound(Snd::LordWake);
                self.banner("THE RED HOUR", "THEY HIT HARDER, AND THEY CARRY TWICE THE GOLD. IT DOES NOT LAST.");
                for f in &mut self.foes {
                    f.harm *= 1.25;
                }
            }
            Strange::Thief => {
                let Some(at) = self.some_way_off(3, 5) else { return self.end_strange() };
                let id = self.send(Kind::Taxman, at);
                let sack = (90.0 + 34.0 * self.level()) as u32;
                if let Some(f) = self.foes.last_mut() {
                    f.loot = sack;
                    f.max *= 1.4;
                    f.life = f.max;
                }
                self.night.who = vec![id];
                self.sound_at(Snd::Gold, at);
                self.banner("", "SOMETHING RUNS BY WITH A SACK ON ITS BACK. IT IS HEAVY. IT IS NOT ITS SACK.");
            }
            Strange::Bearers => {
                if !self.begin_bearers() {
                    return self.end_strange();
                }
                self.sound(Snd::Bell);
                self.banner("", "FOUR OF THEM, CARRYING A FIFTH. PUT OUT YOUR LAMP. LET THEM PASS.");
            }
        }
        self.night.under_way = true;
        let mark = what.mark();
        self.everyone(|g| {
            if !g.save.deeds.contains(&mark) {
                g.save.deeds.push(mark);
            }
        });
    }

    fn end_strange(&mut self) {
        self.night.what = None;
        self.night.under_way = false;
        self.night.who.clear();
        self.fx.push(Fx::Changed);
    }

    /// Everybody finds something where they stand.
    fn owed(&mut self, luck: u32) {
        let at = self.body.at + self.body.ahead() * 1.2;
        let at = if self.floor.tile_at(at).walks() { at } else { self.body.at };
        self.fx.push(Fx::Chips { at, high: 0.5, element: crate::data::arms::Element::Light, many: 30, from: Vec2::ZERO });
        self.drop_find(at, luck);
        let gold = (40.0 + 16.0 * self.level()) as u32;
        self.drop_loot(at, Loot::Gold(gold));
    }

    fn strange_step(&mut self, what: Strange, dt: f32) {
        let t = self.night.t;
        let due = |every: f32| (t / every).floor() != ((t - dt) / every).floor();
        match what {
            Strange::Hunted(kind) => {
                if self.night.who.is_empty() {
                    // It is heard before it is seen, and each time it is nearer.
                    if due(2.6) && t < 9.0 {
                        if let Some(at) = self.some_way_off(12, 18) {
                            self.sound_at(Snd::Knell, at);
                        }
                        self.fx.push(Fx::Shake(0.15 + t * 0.03));
                    }
                    if t > 9.5 {
                        let Some(at) = self.some_way_off(5, 9) else { return self.end_strange() };
                        let id = self.send(kind, at);
                        // It is met with nothing shut behind you: it may be run from.
                        if let Some(f) = self.foes.last_mut() {
                            f.max *= 0.72;
                            f.life = f.max;
                        }
                        self.night.who = vec![id];
                        self.make_entrance(self.foes.len() - 1);
                        self.note("YOU CAN RUN. IT KNOWS THE WAY AS WELL AS YOU DO.");
                    }
                } else if !self.foes.iter().any(|f| f.id == self.night.who[0] && f.alive()) {
                    // Its fall is told of where all of theirs are.
                    self.deed(if kind == Kind::TenthBell { deeds::TENTH } else { deeds::COLLECTOR });
                    self.end_strange();
                }
            }
            Strange::Blackout => {
                if due(8.5) && t < DARK - 6.0 {
                    if let Some(at) = self.some_way_off(4, 8) {
                        let kind = self.local();
                        let id = self.send(kind, at);
                        self.night.who.push(id);
                        self.sound_at(Snd::Wake, at);
                    }
                }
                if t > DARK {
                    self.sound(Snd::Secret);
                    self.banner("", "ONE LAMP. THEN ANOTHER. IT IS OVER, AND YOU ARE STILL HERE.");
                    self.owed(6);
                    self.deed_if(deeds::BLACKOUT, |g| g.down.is_none() && g.body.since_hurt > DARK - 1.0);
                    self.end_strange();
                }
            }
            Strange::Toll => {
                let left = self.foes.iter().filter(|f| f.alive() && self.night.who.contains(&f.id)).count();
                if self.night.n < 3 && (left == 0 && t > 2.2 || t > 26.0) {
                    self.night.n += 1;
                    self.night.t = 0.0;
                    self.sound(Snd::Knell);
                    self.fx.push(Fx::Shake(0.5));
                    let many = 2 + self.night.n as usize + self.others.len() * 2;
                    for i in 0..many {
                        let a = i as f32 / many as f32 * std::f32::consts::TAU + self.night.n as f32;
                        let hero = self.body.at;
                        let near = (0..5).map(|k| hero + Vec2::from_angle(a) * (6.5 - k as f32)).find(|p| self.floor.tile_at(*p).walks() && self.floor.sees(hero, *p));
                        let Some(at) = near.or_else(|| self.some_way_off(3, 7)) else { continue };
                        let kind = self.local();
                        let id = self.send(kind, at);
                        if let Some(f) = self.foes.last_mut() {
                            f.max *= 0.7;
                            f.life = f.max;
                            f.state = State::Rise { t: 1.1 + i as f32 * 0.25 };
                        }
                        self.fx.push(Fx::Chips { at, high: 0.3, element: crate::data::arms::Element::Toll, many: 14, from: Vec2::ZERO });
                        self.night.who.push(id);
                    }
                    self.banner("", ["ONE.", "TWO.", "THREE. ALL OF THEM."][self.night.n as usize - 1]);
                } else if self.night.n == 3 && left == 0 && t > 2.0 {
                    let at = self.body.at + self.body.ahead() * 2.0;
                    let at = if self.floor.tile_at(at).walks() { Floor::middle(Floor::cell(at)) } else { self.body.at };
                    self.floor.props.push(Placed { prop: Prop::Chest { rich: true }, at, yaw: self.body.yaw + std::f32::consts::PI, used: false });
                    self.sound_at(Snd::Secret, at);
                    self.banner("", "NOBODY RINGS A FOURTH. THERE IS A CHEST WHERE THERE WAS NOT ONE.");
                    self.deed_if(deeds::TOLL, |g| g.down.is_none());
                    self.end_strange();
                }
            }
            Strange::RedHour => {
                if due(9.0) && t < RED - 12.0 {
                    if let Some(at) = self.some_way_off(6, 12) {
                        let kind = self.local();
                        self.send(kind, at);
                        if let Some(f) = self.foes.last_mut() {
                            f.harm *= 1.25;
                        }
                    }
                }
                if t > RED {
                    for f in &mut self.foes {
                        f.harm /= 1.25;
                    }
                    let n = self.night.n;
                    self.banner("", if n >= 8 { "THE HOUR IS OVER. IT WAS YOURS." } else { "THE HOUR IS OVER." });
                    self.sound(Snd::Bell);
                    if n >= 8 {
                        self.owed(5);
                        self.deed(deeds::RED);
                    }
                    self.end_strange();
                }
            }
            Strange::Thief => {
                let id = self.night.who.first().copied().unwrap_or(0);
                match self.foes.iter().find(|f| f.id == id) {
                    Some(f) if f.alive() => {
                        if due(1.4) {
                            let at = f.at;
                            self.sound_at(Snd::Gold, at);
                        }
                        // One cannot run for ever with that on one's back.
                        if t > 20.0 {
                            if let Some(f) = self.foes.iter_mut().find(|f| f.id == id) {
                                f.slow = (0.6, 0.5);
                            }
                        }
                    }
                    Some(f) if f.life <= 0.0 => {
                        let at = f.at;
                        self.sound_at(Snd::Secret, at);
                        self.banner("", "IT DROPS THE SACK. EVERYTHING IN IT WAS SOMEBODY'S.");
                        self.drop_find(at, 7);
                        self.drop_find(at, 3);
                        self.deed(deeds::THIEF);
                        self.end_strange();
                    }
                    _ => self.end_strange(),
                }
            }
            Strange::Bearers => self.bearers_step(dt),
        }
    }

    /// Something of theirs fell, while something strange was going on.
    pub(super) fn omen_felled(&mut self) {
        self.night.felled += 1;
        if self.strange() == Some(Strange::RedHour) {
            self.night.n += 1;
        }
    }

    /// From one side of the delver to the other, by a way that goes past them.
    fn begin_bearers(&mut self) -> bool {
        let here = Floor::cell(self.body.at);
        let walks = |t: Tile| t.walks() || t == Tile::Door;
        let from_here = self.floor.distances(here, walks);
        let w = self.floor.w;
        let cell = |i: usize| IVec2::new(i as i32 % w, i as i32 / w);
        let ends: Vec<usize> = (0..from_here.len()).filter(|i| (12..=26).contains(&from_here[*i]) && self.floor.tiles[*i].walks()).collect();
        for _ in 0..24 {
            let Some(end) = self.rng.pick(&ends).copied() else { return false };
            let way = self.floor.distances(cell(end), walks);
            let through = way[self.floor.index(here).unwrap_or(0)];
            let starts: Vec<usize> = (0..way.len()).filter(|i| (8..=13).contains(&from_here[*i]) && way[*i] != u16::MAX && self.floor.tiles[*i].walks() && way[*i] + 3 >= from_here[*i] + through).collect();
            let Some(start) = self.rng.pick(&starts).copied() else { continue };
            let at = Floor::middle(cell(start));
            self.night.way = way;
            for i in 0..4 {
                let to = self.floor.slide(at + Vec2::new((i % 2) as f32 * 0.9 - 0.45, (i / 2) as f32 * 1.5 - 0.75), 0.35, false);
                let level = self.level();
                let id = self.add_foe(Kind::Pallbearer, to, level);
                if let Some(f) = self.foes.last_mut() {
                    f.tame = true;
                }
                self.night.who.push(id);
            }
            return true;
        }
        false
    }

    fn bearers_step(&mut self, dt: f32) {
        let ids = self.night.who.clone();
        let theirs = |f: &super::foe::Foe| ids.contains(&f.id);
        let angry = self.foes.iter().any(|f| theirs(f) && (!f.tame || f.awake() || !f.alive()));
        if angry {
            for f in self.foes.iter_mut().filter(|f| ids.contains(&f.id)) {
                f.tame = false;
                if f.alive() {
                    f.wake();
                }
            }
            self.sound(Snd::Slam);
            self.fx.push(Fx::Shake(0.5));
            self.banner("", "THEY PUT IT DOWN.");
            return self.end_strange();
        }
        // They go the way they are going. One of them turns its head to a light.
        let mut arrived = false;
        let mut lead = Vec2::ZERO;
        for i in 0..self.foes.len() {
            if !theirs(&self.foes[i]) {
                continue;
            }
            let at = self.foes[i].at;
            lead += at / ids.len() as f32;
            let Some(next) = self.floor.downhill(&self.night.way, at) else { arrived = true; continue };
            let cell = Floor::cell(next);
            if self.floor.tile(cell) == Tile::Door {
                self.floor.set(cell, Tile::Open);
                self.sound_at(Snd::Door, next);
                self.fx.push(Fx::Changed);
            }
            let step = (next - at).normalize_or_zero() * 1.5;
            let foe = &mut self.foes[i];
            foe.pace = step;
            foe.at = self.floor.slide(at + step * dt, 0.35, false);
            let to = super::map::toward(step);
            foe.yaw += super::map::turn(foe.yaw, to).clamp(-2.5 * dt, 2.5 * dt);
        }
        let lit = self.save.lamp && self.save.oil > 0.0 || self.others.iter().any(|o| o.save.lamp && o.save.oil > 0.0);
        let near = self.bodies().any(|(_, b, _)| b.at.distance(lead) < 7.0 && self.floor.sees(b.at, lead));
        if near && lit {
            self.night.seen += dt;
            if self.night.seen > 1.0 && self.night.seen - dt <= 1.0 {
                self.sound_at(Snd::Wake, lead);
                self.note("ONE OF THEM HAS TURNED ITS HEAD. YOUR LAMP.");
            }
            if self.night.seen > 3.4 {
                if let Some(f) = self.foes.iter_mut().find(|f| ids.contains(&f.id)) {
                    f.tame = false;
                    f.wake();
                }
            }
        } else if near {
            self.night.n = 1;
        }
        if arrived || self.night.t > 75.0 {
            // Through the wall, or into the floor. They were not here.
            for f in self.foes.iter_mut().filter(|f| ids.contains(&f.id)) {
                f.state = State::Dead { t: 9.0 };
                f.life = 1.0;
            }
            self.sound_at(Snd::Blink, lead);
            self.fx.push(Fx::Chips { at: lead, high: 1.0, element: crate::data::arms::Element::Light, many: 40, from: Vec2::ZERO });
            if self.night.n > 0 {
                self.banner("", "THEY ARE GONE. THEY HAVE LEFT SOMETHING FOR WHOEVER HELD THEIR BREATH.");
                self.owed(7);
                self.deed(deeds::BEARERS);
            }
            self.end_strange();
        }
    }

    // ---- deeds -------------------------------------------------------------------------

    /// Everyone here did it.
    pub fn deed(&mut self, which: usize) {
        self.deed_if(which, |_| true);
    }

    /// Whoever is in hand did it, by themselves.
    pub(super) fn own_deed(&mut self, which: usize) {
        let deed = &deeds::DEEDS[which];
        if self.save.named_found.contains(&deed.gives) {
            return;
        }
        self.give_named(deed.gives);
        self.fx.push(Fx::Banner(deed.name().into(), deed.done.into()));
        self.sound(Snd::Secret);
    }

    /// Those who did it get what is only got that way, once.
    pub fn deed_if(&mut self, which: usize, did: impl Fn(&Self) -> bool) {
        self.everyone(|g| {
            if did(g) {
                g.own_deed(which);
            }
        });
    }

    /// A guardian is down: how was it done?
    pub(super) fn how_it_fell(&mut self) {
        let long = self.night.fight.max(3.0);
        self.deed_if(deeds::UNTOUCHED, |g| g.down.is_none() && g.body.since_hurt > long);
        self.deed_if(deeds::BLIND, |g| g.down.is_none() && !(g.save.lamp && g.save.oil > 0.0));
        self.deed_if(deeds::THREAD, |g| g.down.is_none() && g.body.life < g.body.max_life * 0.12);
        self.everyone(|g| g.body.turned_aside = 0);
    }

    /// Whether that was the last of those who wait aside.
    pub(super) fn all_corners(&mut self) {
        let aside = |k: usize| self.save.beaten.contains(&regions::lords_floor(regions::COUNT + k));
        if (0..regions::WAYS_ASIDE.len()).all(aside) {
            self.deed(deeds::CORNERS);
        }
    }
}

/// Seconds a blackout has the lamps going out over, from its beginning; and coming back.
pub fn lamplight(t: f32) -> f32 {
    ((3.0 - t) / 3.0).clamp(0.0, 1.0).max(((t - DARK + 0.5) / 0.5).clamp(0.0, 1.0))
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::game::STEP;
    use crate::sim::{game::Input, save::Save};

    fn deep(floor: u16, seed: u64) -> Game {
        let mut game = Game::new(Save::new("A", 0, 0, seed));
        game.pages.clear();
        game.enter(floor);
        game.pages.clear();
        // Somewhere with room round it.
        if let Some(at) = game.some_way_off(14, 24) {
            game.body.at = at;
        }
        game.foes.retain(|f| f.at.distance(game.body.at) > 40.0);
        game
    }

    fn run(game: &mut Game, secs: f32, mut each: impl FnMut(&mut Game)) {
        for _ in 0..(secs / STEP) as usize {
            game.body.life = game.body.max_life;
            game.pages.clear();
            each(game);
            game.step(&Input::default());
        }
    }

    fn kill_the_strange(g: &mut Game) {
        for i in 0..g.foes.len() {
            if g.foes[i].awake() && matches!(g.foes[i].state, State::Hunt) {
                g.foe_dies(i, true, false);
            }
        }
    }

    fn has(g: &Game, deed: usize) -> bool {
        g.save.named_found.contains(&deeds::DEEDS[deed].gives)
    }

    #[test]
    fn something_happens_sooner_or_later_and_not_the_same_twice() {
        let mut seen = Vec::new();
        for seed in 0..40 {
            let mut game = Game::new(Save::new("A", 0, 0, seed));
            let mut quiet = 0;
            for floor in [2, 4, 5, 7, 8, 10, 11, 13] {
                game.enter(floor);
                quiet = if game.night.what.is_some() { 0 } else { quiet + 1 };
                assert!(quiet <= 4, "{quiet} floors with nothing");
                seen.extend(game.night.what);
            }
            game.enter(3);
            assert!(game.night.what.is_none(), "not in a guardian's hall");
        }
        for what in Strange::PLAIN.into_iter().chain([Strange::Hunted(Kind::TenthBell), Strange::Hunted(Kind::Collector)]) {
            assert!(seen.contains(&what), "{what:?} never comes");
        }
    }

    #[test]
    fn every_one_of_them_begins_ends_and_is_paid_for() {
        for seed in 1..4 {
            for (what, deed) in [(Strange::Toll, deeds::TOLL), (Strange::RedHour, deeds::RED), (Strange::Hunted(Kind::TenthBell), deeds::TENTH), (Strange::Hunted(Kind::Collector), deeds::COLLECTOR), (Strange::Thief, deeds::THIEF)] {
                let mut game = deep(11, seed);
                game.befall(what);
                assert_eq!(game.strange(), Some(what));
                run(&mut game, 100.0, |g| {
                    g.body.since_hurt = 0.0;
                    if g.night.t > 0.2 || !matches!(what, Strange::Thief) {
                        kill_the_strange(g);
                    }
                });
                assert_eq!(game.strange(), None, "{what:?} goes on for ever");
                assert!(has(&game, deed) || what == Strange::RedHour, "{what:?} seed {seed} gave nothing");
            }
            let mut game = deep(8, seed);
            game.befall(Strange::Blackout);
            // (Blows that find the delver hold the clock a little.)
            run(&mut game, DARK + 8.0, |g| g.body.since_hurt = 99.0);
            assert!(game.strange().is_none() && has(&game, deeds::BLACKOUT));
        }
    }

    #[test]
    fn the_bearers_pass_those_in_the_dark_and_not_those_with_a_lamp() {
        let (mut passed, mut turned) = (0, 0);
        for seed in 1..7 {
            for lamp in [false, true] {
                let mut game = deep(7, seed);
                game.save.lamp = lamp;
                game.save.oil = 1.0;
                game.befall(Strange::Bearers);
                if game.strange().is_none() {
                    continue;
                }
                run(&mut game, 80.0, |g| g.foes.retain(|f| f.kind == Kind::Pallbearer));
                assert!(game.strange().is_none());
                let given = has(&game, deeds::BEARERS);
                if lamp {
                    turned += u32::from(!given);
                } else {
                    passed += u32::from(given);
                }
            }
        }
        assert!(passed >= 4, "only {passed} went by");
        assert!(turned >= 4, "only {turned} minded the lamp");
    }
}
