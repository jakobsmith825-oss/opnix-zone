//! Somebody who walks with a delver and fights for them: the armour of [`Perk::Company`], and
//! the one that falls in beside a party of its own accord ([`super::omen`]). They have no blow
//! for the delvers, are never in their way, and keep some way off when nothing is on.

use super::{
    game::Game,
    map::{ahead, toward, turn},
};
use crate::data::{foes::Kind, perks::Perk};
use glam::Vec2;

/// How far from whoever they walk with they stroll about, in metres.
const ROAMS: std::ops::Range<f32> = 6.5..12.0;
/// Nearer than this to any delver, they make room.
const MAKES_ROOM: f32 = 4.5;
/// Farther than this, they come after them; and farther than this they are lost, and are there again.
const CATCHES_UP: f32 = 14.0;
const LOST: f32 = 28.0;
/// How far off they see something to fight, and how far from the delver they will go for it.
const GOES_FOR: f32 = 13.0;
const LEASH: f32 = 20.0;
/// Metres a second, at a stroll and at most.
const STROLLS: f32 = 2.6;
const HURRIES: f32 = 7.0;
/// Seconds they stand at a place before they go on to another.
const LINGERS: std::ops::Range<f32> = 1.5..4.5;
/// Nearer than this, in metres, they are there.
const THERE: f32 = 0.5;
/// How many places they think of before they take the best of them.
const THOUGHTS: usize = 12;
/// Seconds after which they give up getting to one, and think of another.
const GIVES_UP: f32 = 4.0;
/// What a place is worth beside others when the way to it is not clear.
const WORTH_BLOCKED: f32 = 0.4;
/// How wide they are, in metres.
const WIDE: f32 = 0.35;
/// How fast they turn, in radians a second.
const TURNS: f32 = 6.0;

impl Game {
    /// Whoever has learned not to be alone is met at the stair. Only where the foes are kept.
    pub(super) fn meet_company(&mut self) {
        let before: Vec<u32> = self.beside.drain(..).map(|b| b.1).collect();
        self.foes.retain(|f| !before.contains(&f.id));
        if self.away || self.in_town() || self.in_camp() || self.is_gathering() {
            return;
        }
        let level = self.level();
        for id in self.ids() {
            let wants = self.with(id, |g| g.sum.has(Perk::Company).then_some((g.body.at, g.body.yaw)));
            if let Some((hero, yaw)) = wants {
                let at = self.behind(hero, yaw);
                let foe = self.add_foe(Kind::HollowSquire, at, level);
                if let Some(f) = self.foes.iter_mut().find(|f| f.id == foe) {
                    (f.tame, f.ally) = (true, true);
                    f.calm();
                }
                self.beside.push((id, foe));
            }
        }
    }

    /// A place behind somebody, as far as there is floor: never on the other side of a wall.
    fn behind(&self, hero: Vec2, yaw: f32) -> Vec2 {
        self.floor.go(hero, -ahead(yaw) * ROAMS.start, WIDE, false)
    }

    pub(super) fn company_step(&mut self, dt: f32) {
        for (id, foe) in self.beside.clone() {
            if let Some(i) = self.foes.iter().position(|f| f.id == foe && f.alive())
                && self.ids().contains(&id) {
                    self.keep_company(id, i, dt);
                }
        }
    }

    /// They stroll about some way from this delver, and go for what goes for them.
    pub(super) fn keep_company(&mut self, id: u8, i: usize, dt: f32) {
        let (hero, yaw) = self.with(id, |g| (g.body.at, g.body.yaw));
        let at = self.foes[i].at;
        let far = at.distance(hero);
        if far > LOST {
            let to = self.behind(hero, yaw);
            let foe = &mut self.foes[i];
            (foe.quarrel, foe.at, foe.pace) = (None, to, Vec2::ZERO);
            return foe.calm();
        }
        if let Some(prey) = self.foes[i].quarrel {
            // Not away after something and out of the fight, nor for ever at the other side of a wall.
            let to = self.foes.iter().find(|f| f.id == prey).map(|f| f.at);
            if to.is_some_and(|to| to.distance(hero) > LEASH || !self.floor.sees(at, to)) {
                self.foes[i].quarrel = None;
                self.foes[i].calm();
            }
            return;
        }
        let near = |f: &&super::foe::Foe| f.awake() && f.solid() && !f.tame && f.at.distance(at) < GOES_FOR && f.at.distance(hero) < LEASH && self.floor.sees(at, f.at);
        let prey = self.foes.iter().filter(near).min_by(|a, b| a.at.distance(at).total_cmp(&b.at.distance(at))).map(|f| f.id);
        if prey.is_some() {
            self.foes[i].quarrel = prey;
            return;
        }

        // `home` is the place they have a mind to go to, and `wait` how long they stay there.
        let crowded = self.bodies().map(|(_, b, _)| b.at).min_by(|a, b| a.distance(at).total_cmp(&b.distance(at))).filter(|b| b.distance(at) < MAKES_ROOM);
        let there = at.distance(self.foes[i].home) < THERE;
        let stale = self.foes[i].home.distance(hero) > CATCHES_UP || self.foes[i].home.distance(hero) < MAKES_ROOM;
        let slow = self.foes[i].wait < -GIVES_UP;
        if stale || slow || there && self.foes[i].wait <= 0.0 {
            let to = self.somewhere_near(hero, at);
            let linger = self.rng.range(LINGERS.start, LINGERS.end);
            (self.foes[i].home, self.foes[i].wait) = (to, linger);
        }
        let home = self.foes[i].home;
        let mut wish = Vec2::ZERO;
        if far > CATCHES_UP || !self.floor.sees(at, hero) {
            // By the way one would walk, round corners and through doors.
            let next = self.with(id, |g| if g.flow.is_empty() { None } else { g.floor.downhill(&g.flow, at) });
            wish = (next.unwrap_or(hero) - at).normalize_or_zero() * (far * 0.8).clamp(STROLLS, HURRIES);
        } else if !there {
            wish = (home - at).normalize_or_zero() * STROLLS;
        }
        // Round whoever stands in the way, not at them.
        let to = hero - at;
        if to.length() < MAKES_ROOM + 1.0 && wish.dot(to) > 0.0 {
            let side = to.normalize_or(Vec2::X).perp();
            wish = side * if wish.dot(side) < 0.0 { -STROLLS } else { STROLLS };
        }
        if let Some(body) = crowded {
            wish += (at - body).normalize_or(-ahead(yaw)) * (MAKES_ROOM - body.distance(at) + 1.0) * 2.0;
        }
        let step = wish.clamp_length_max(HURRIES);
        let to = self.floor.go(at, step * dt, WIDE, false);
        // Up against something: somewhere else, then.
        if step != Vec2::ZERO && to.distance(at) < step.length() * dt * 0.2 {
            self.foes[i].home = at;
            self.foes[i].wait = 0.0;
        }
        let foe = &mut self.foes[i];
        (foe.pace, foe.at) = ((to - at) / dt.max(1e-4), to);
        if foe.pace.length() > 0.3 {
            foe.yaw += turn(foe.yaw, toward(foe.pace)).clamp(-TURNS * dt, TURNS * dt);
        }
    }

    /// One of a few places round about, with a clear way there that does not lead past the
    /// delver's face; or if there is none, the farthest of them.
    fn somewhere_near(&mut self, hero: Vec2, from: Vec2) -> Vec2 {
        let room = MAKES_ROOM.min(from.distance(hero));
        let mut best = (0.0, hero);
        for _ in 0..THOUGHTS {
            let way = Vec2::from_angle(self.rng.range(-3.1, 3.1)) * self.rng.range(ROAMS.start, ROAMS.end);
            let to = self.floor.go(hero, way, WIDE, false);
            let gap = to.distance(hero);
            let walk = to - from;
            let nearest = from + walk * ((hero - from).dot(walk) / walk.length_squared().max(0.01)).clamp(0.0, 1.0);
            let open = nearest.distance(hero) >= room - 0.1 && self.floor.clear(from, to, WIDE);
            if open && gap >= ROAMS.start {
                return to;
            }
            // Farther is better, and a clear way there better still.
            let worth = if open { gap } else { gap * WORTH_BLOCKED };
            if worth > best.0 {
                best = (worth, to);
            }
        }
        best.1
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        data::skills::SKILLS,
        sim::{Input, foe::State, save::Save},
    };

    /// Somebody who is not alone, on this floor with nobody else about, and their company's id.
    fn not_alone(floor: u16, seed: u64) -> (Game, u32) {
        let mut save = Save::new("ANN", 0, 0, seed);
        save.level = 5;
        save.skills.fill(0);
        let skill = SKILLS.iter().position(|s| s.perks.iter().any(|(p, _)| *p == Perk::Company)).expect("somebody teaches it");
        save.skills[skill] = 1;
        let mut game = Game::new(save);
        game.pages.clear();
        game.enter(floor);
        let id = game.beside[0].1;
        game.foes.retain(|f| f.id == id);
        (game, id)
    }

    fn whole(game: &mut Game) {
        game.body.life = game.body.max_life;
        game.step(&Input::default());
    }

    #[test]
    fn company_never_hurts_whoever_it_walks_with() {
        for seed in 1..5 {
            let (mut game, id) = not_alone(2, seed);
            for tick in 0..60 * 20 {
                // However it is roused, and in the middle of whatever blow, right beside them.
                let at = game.floor.go(game.body.at, game.body.ahead() * 0.9, WIDE, false);
                if let Some(f) = game.foes.iter_mut().find(|f| f.id == id) {
                    let moves = f.kind.moves(0);
                    let mv = moves[tick % moves.len()];
                    match tick % 90 {
                        0 => f.wake(),
                        30 => (f.at, f.state) = (at, State::Wind { mv, blow: 0, t: mv.wind, long: mv.wind }),
                        60 => (f.at, f.state) = (at, State::Hunt),
                        _ => {}
                    }
                }
                game.foes.retain(|f| f.id == id);
                game.body.life = game.body.max_life;
                game.step(&Input::default());
                assert!(game.body.life >= game.body.max_life, "it hurt them on {tick}");
            }
            let i = game.foes.iter().position(|f| f.id == id).expect("it is there");
            for mv in Kind::HollowSquire.moves(0) {
                game.foes[i].at = game.body.at;
                game.foe_reaches(i, *mv, 0);
                assert!(game.body.life >= game.body.max_life, "its blow reached them");
            }
        }
    }

    #[test]
    fn company_strolls_about_and_keeps_out_of_the_way() {
        let (mut gaps, mut went) = (Vec::new(), 0.0);
        for seed in 1..9 {
            let (mut game, id) = not_alone(2, seed);
            let mut last = None;
            for tick in 0..60 * 30 {
                game.foes.retain(|f| f.id == id);
                whole(&mut game);
                let at = game.foes.iter().find(|f| f.id == id).expect("it is there").at;
                if tick > 60 * 5 {
                    gaps.push(at.distance(game.body.at));
                    went += last.map_or(0.0, |l: Vec2| l.distance(at));
                }
                last = Some(at);
            }
        }
        gaps.sort_by(f32::total_cmp);
        let (few, middle, most) = (gaps[gaps.len() / 20], gaps[gaps.len() / 2], gaps[gaps.len() - 1]);
        println!("gaps {few} {middle} {most}, went {went}");
        assert!(middle > 5.0, "half the time it is nearer than {middle}");
        assert!(few > 4.0, "it stands on their toes: {few}");
        assert!(most < LOST, "it is lost: {most}");
        assert!(went > 100.0, "it only stands there: {went}");
    }

    #[test]
    fn company_comes_along() {
        for seed in 1..7 {
            let (mut game, id) = not_alone(3, seed);
            let mut far: f32 = 0.0;
            for tick in 0..60 * 40 {
                game.foes.retain(|f| f.id == id);
                game.body.life = game.body.max_life;
                // Off through the floor, turning at whatever is in the way.
                let before = game.body.at;
                game.step(&Input { walk: Vec2::Y, ..Input::default() });
                if game.body.at.distance(before) < 0.01 && tick % 20 == 0 {
                    game.body.yaw += 1.9;
                }
                let at = game.foes.iter().find(|f| f.id == id).expect("it is there").at;
                far = far.max(at.distance(game.body.at));
                assert!(game.floor.sees(at, at), "it is in {:?}", game.floor.tile_at(at));
            }
            assert!(far < LOST + 1.0, "it was left {far} behind");
        }
    }

    #[test]
    fn nobody_aims_at_their_own_company() {
        let (mut game, id) = not_alone(2, 3);
        let at = game.floor.go(game.body.at, game.body.ahead() * 2.0, WIDE, false);
        game.foes[0].at = at;
        game.step(&Input { lock: true, ..Input::default() });
        assert_ne!(game.body.lock, Some(id));
        assert!(!game.foes[0].is_a_mark());
    }

    #[test]
    fn nobodys_company_hurts_a_friend_of_theirs() {
        let (mut game, id) = not_alone(2, 5);
        let bea = game.join(Save::new("BEA", 1, 1, 9)).expect("there is room");
        for tick in 0..60 * 20 {
            game.foes.retain(|f| f.id == id);
            let to = game.with(bea, |g| g.body.at);
            if let Some(f) = game.foes.iter_mut().find(|f| f.id == id) && tick % 40 == 0 {
                let mv = f.kind.moves(0)[0];
                (f.at, f.whom, f.state) = (to, bea, State::Wind { mv, blow: 0, t: mv.wind, long: mv.wind });
            }
            game.step(&Input::default());
            assert!(game.with(bea, |g| g.body.life >= g.body.max_life), "it hurt a friend on {tick}");
        }
    }
}
