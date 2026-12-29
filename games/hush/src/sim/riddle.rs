//! Small locks with no key: bells to be rung in the order a verse gives, and candles that
//! have to be burning all at once. Quicker with friends, and never past one alone.

use super::{
    game::{Fx, Game, STEP, Snd},
    map::Prop,
};
use crate::data::arms::Element;

/// The orders three bells can be rung in; what is left of a casket's number is candles.
const ORDERS: [[u8; 3]; 6] = [[0, 1, 2], [0, 2, 1], [1, 0, 2], [1, 2, 0], [2, 0, 1], [2, 1, 0]];
pub const CANDLES: u8 = 6;
pub const CASKETS: u8 = 7;
/// Seconds one of the candles burns.
pub const BURNS: f32 = 42.0;
pub const TAPERS: usize = 3;

const FIRST: [&str; 3] = ["THE LOW ONE WAKES HER.", "THE MIDDLE ONE WAKES HER.", "THE HIGH ONE WAKES HER."];
const THEN: [&str; 3] = ["THE LOW ONE CALLS HER DOWN.", "THE MIDDLE ONE CALLS HER DOWN.", "THE HIGH ONE CALLS HER DOWN."];
const LAST: [&str; 3] = ["AND THE LOW ONE SENDS HER BACK TO BED.", "AND THE MIDDLE ONE SENDS HER BACK TO BED.", "AND THE HIGH ONE SENDS HER BACK TO BED."];

/// What is going on with the riddle of this floor. Only the host's counts.
#[derive(Clone, Debug, Default)]
pub struct Riddle {
    rung: Vec<u8>,
    /// Which candles are lit, and how long they have left.
    pub(super) lit: Vec<(usize, f32)>,
}

pub fn verse(casket: u8) -> Vec<String> {
    if casket >= CANDLES {
        return vec![
            "HANDS HOLD THE LID DOWN. THEY ARE COLD, AND QUITE STRONG.".into(),
            "UNDER THE FINGERS: SHE WILL NOT SLEEP WHILE IT IS DARK. LIGHT ALL THREE, AND BE QUICK. THEY ARE SHORT, AND SO IS SHE.".into(),
        ];
    }
    let [a, b, c] = ORDERS[usize::from(casket)].map(usize::from);
    vec!["HANDS HOLD THE LID DOWN. THEY ARE COLD, AND QUITE STRONG.".into(), format!("UNDER THE FINGERS: {} {} {}", FIRST[a], THEN[b], LAST[c])]
}

impl Game {
    fn casket(&self) -> Option<(usize, u8)> {
        self.floor.props.iter().enumerate().find_map(|(i, p)| if let Prop::Casket(n) = p.prop { (!p.used).then_some((i, n)) } else { None })
    }

    pub(super) fn ring_chime(&mut self, i: usize, note: u8) {
        let at = self.floor.props[i].at;
        self.sound_at([Snd::LowBell, Snd::MidBell, Snd::HighBell][usize::from(note) % 3], at);
        self.fx.push(Fx::Wave { at, radius: 2.5 + f32::from(2 - note.min(2)) * 1.5, element: Element::Toll });
        let Some((_, order)) = self.casket().filter(|(_, n)| *n < CANDLES) else { return };
        let order = ORDERS[usize::from(order)];
        self.riddle.rung.push(note);
        let n = self.riddle.rung.len();
        if self.riddle.rung[..] != order[..n] {
            self.riddle.rung.clear();
            self.note("NOT LIKE THAT. SOMETHING ELSE HEARD IT.");
            for foe in &mut self.foes {
                if foe.at.distance(at) < 16.0 && !foe.kind.is_lord() && !foe.hidden {
                    foe.wake();
                }
            }
        } else if n == order.len() {
            self.riddle.rung.clear();
            self.let_go();
        } else {
            self.note(if n == 1 { "SOMETHING TURNS OVER." } else { "SOMETHING COMES DOWN THE STAIRS." });
        }
    }

    pub(super) fn light_taper(&mut self, i: usize) {
        let at = self.floor.props[i].at;
        self.floor.props[i].used = true;
        self.fx.push(Fx::Changed);
        self.sound_at(Snd::Fire, at);
        self.riddle.lit.push((i, BURNS));
        let all = self.floor.props.iter().filter(|p| p.prop == Prop::Taper).count();
        let lit = self.riddle.lit.len();
        if lit >= all {
            // They stay lit now.
            self.riddle.lit.clear();
            if self.casket().is_some_and(|(_, n)| n >= CANDLES) {
                self.let_go();
            }
        } else {
            self.note(format!("{lit} OF {all}. IT IS ALREADY GUTTERING."));
        }
    }

    /// Candles burn down.
    pub(super) fn riddle_step(&mut self) {
        let mut out = Vec::new();
        self.riddle.lit.retain_mut(|(i, left)| {
            *left -= STEP;
            if *left <= 0.0 {
                out.push(*i);
            }
            *left > 0.0
        });
        for i in out {
            if let Some(p) = self.floor.props.get_mut(i) {
                p.used = false;
                let at = p.at;
                self.sound_at(Snd::LampOut, at);
                self.fx.push(Fx::Changed);
                self.note("ONE OF THE CANDLES GOES OUT.");
            }
        }
    }

    fn let_go(&mut self) {
        let Some((i, _)) = self.casket() else { return };
        let at = self.floor.props[i].at;
        self.banner("", "THE HANDS LET GO.");
        self.sound_at(Snd::Secret, at);
        let lesson = 40.0 * self.level();
        self.teach(lesson);
        self.open_casket(i);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_verse_tells_the_three_apart() {
        let all: Vec<_> = (0..CASKETS).map(|n| verse(n).pop()).collect();
        assert!(all.iter().enumerate().all(|(i, a)| all[..i].iter().all(|b| a != b)));
    }

    fn floor_with(want: impl Fn(u8) -> bool) -> Game {
        (0..60).find_map(|seed| {
            let mut game = Game::new(super::super::save::Save::new("A", 0, 0, seed));
            game.enter(2);
            game.casket().is_some_and(|(_, n)| want(n)).then_some(game)
        }).expect("most floors have a box")
    }

    fn all(game: &Game, want: impl Fn(Prop) -> bool) -> Vec<usize> {
        (0..game.floor.props.len()).filter(|i| want(game.floor.props[*i].prop)).collect()
    }

    #[test]
    fn a_box_opens_to_the_right_order_and_to_no_other() {
        let mut game = floor_with(|n| n < CANDLES);
        let (casket, n) = game.casket().unwrap();
        let bells = all(&game, |p| matches!(p, Prop::Chime(_)));
        assert_eq!(bells.len(), 3);
        for order in ORDERS.iter().filter(|o| **o != ORDERS[usize::from(n)]) {
            for note in order {
                let i = *bells.iter().find(|i| game.floor.props[**i].prop == Prop::Chime(*note)).unwrap();
                game.ring_chime(i, *note);
            }
            assert!(!game.floor.props[casket].used);
            // Whatever was half right is forgotten.
            game.riddle.rung.clear();
        }
        for note in ORDERS[usize::from(n)] {
            let i = *bells.iter().find(|i| game.floor.props[**i].prop == Prop::Chime(note)).unwrap();
            game.ring_chime(i, note);
        }
        assert!(game.floor.props[casket].used);
        assert!(game.drops.len() >= 3);
    }

    #[test]
    fn candles_burn_down_and_can_be_lit_in_time_on_foot() {
        let mut game = floor_with(|n| n == CANDLES);
        let (casket, _) = game.casket().unwrap();
        let tapers = all(&game, |p| p == Prop::Taper);
        game.light_taper(tapers[0]);
        for _ in 0..(BURNS / STEP) as usize + 2 {
            game.riddle_step();
        }
        assert!(!game.floor.props[tapers[0]].used, "it should have gone out");
        for i in &tapers {
            game.light_taper(*i);
        }
        assert!(game.floor.props[casket].used);

        // From any one to the others, the long way about, at a walk.
        for seed in 0..12 {
            for number in [2, 5, 8, 11, 14, 17, 20, 23, 26] {
                let mut game = Game::new(super::super::save::Save::new("A", 0, 0, seed));
                game.enter(number);
                let at: Vec<_> = all(&game, |p| p == Prop::Taper).into_iter().map(|i| super::super::map::Floor::cell(game.floor.props[i].at)).collect();
                if at.is_empty() {
                    continue;
                }
                let leg = |a: glam::IVec2, b: glam::IVec2| f32::from(game.floor.distances(a, |t| t.walks() || t == super::super::map::Tile::Door)[game.floor.index(b).unwrap()]);
                let [a, b, c] = [at[0], at[1], at[2]];
                let best = (leg(a, b) + leg(b, c)).min(leg(b, a) + leg(a, c)).min(leg(a, c) + leg(c, b));
                let secs = best * super::super::map::CELL / 4.0;
                assert!(secs < BURNS - 5.0, "floor {number} seed {seed}: {secs:.0} s on foot");
            }
        }
    }

    #[test]
    fn the_old_ones_are_there_and_leave_something() {
        for number in [2, 7, 13, 25] {
            let mut game = Game::new(super::super::save::Save::new("A", 0, 0, 3));
            game.enter(number);
            let i = game.foes.iter().position(|f| f.great).expect("there is one on every floor");
            assert!(game.foes[i].name().len() > game.foes[i].kind.facts().name.len());
            game.foe_dies(i, true, false);
            assert!(game.drops.iter().filter(|d| matches!(d.loot, super::super::game::Loot::Thing(..))).count() >= 2);
        }
    }

    #[test]
    fn a_door_is_not_shut_on_anyone() {
        use super::super::{game::Target, map::{Floor, Tile}};
        let mut game = Game::new(super::super::save::Save::new("A", 0, 0, 3));
        game.enter(2);
        game.foes.clear();
        let id = game.join(super::super::save::Save::new("B", 1, 0, 4)).unwrap();
        let i = game.floor.tiles.iter().position(|t| *t == Tile::Door).expect("a door");
        let cell = glam::IVec2::new(i as i32 % game.floor.w, i as i32 / game.floor.w);
        game.act_on(Target::Tile(cell));
        assert_eq!(game.floor.tile(cell), Tile::Open);
        let friend = game.others.iter_mut().find(|o| o.id == id).unwrap();
        let was = std::mem::replace(&mut friend.body.at, Floor::middle(cell));
        game.act_on(Target::Tile(cell));
        assert_eq!(game.floor.tile(cell), Tile::Open, "it shut on them");
        game.others[0].body.at = was;
        game.act_on(Target::Tile(cell));
        assert_eq!(game.floor.tile(cell), Tile::Door);
    }
}
