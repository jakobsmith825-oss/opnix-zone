//! Behind the menus: one looter who plays by itself, and never for long alone. What comes for it, it shoots,
//! so that whoever looks at the title sees what the game is like.

use crate::{
    city::{City, Did, Kind, Mood, News},
    items::{Arm, SHOTGUN, SMG},
    kit::Kit,
    place::{Place, Tile},
    round::Round,
    shots::{Who, fly},
    walker::{Fx, Hands, Held, Pose, State, Walker},
};
use bevy::prelude::*;
use oz_arcade::room::Room;
use oz_core::rng::Rng;

/// After so many seconds it begins anew somewhere else, with another gun.
const ACT_SECONDS: f32 = 50.0;
/// One comes every so often, as long as fewer than that are near.
const NEXT_SECONDS: f32 = 0.7;
const MOST_NEAR: usize = 6;
const NEAR_METRES: f32 = 30.0;
/// From how far they come: the first ones are there already, all others from where one does not see them yet.
const FIRST_METRES: (f32, f32) = (7.0, 10.0);
const COME_METRES: (f32, f32) = (12.5, 17.0);
/// Most come from the right, where no menu is in front of them: so far to both sides of that, in radians.
const COME_WIDE: f32 = 1.9;
/// It stays around one spot, goes round it, so many radians in a second, and steps back from whoever gets too near.
const ROUND_METRES: f32 = 2.6;
const ROUND_A_SECOND: f32 = 0.55;
const TOO_NEAR_METRES: f32 = 3.6;
/// How far it may be driven off that spot.
const LEASH_METRES: f32 = 5.0;
/// So many of one kind come before it is the others' turn.
const WAVE: usize = 7;
/// It gets hurt, but it does not die. (A part of full health; and it mends by itself, or it would never stop healing.)
const LEAST_HEALTH: f32 = 0.35;
const MENDS_A_SECOND: f32 = 6.0;
const RIFLE: u8 = 3;
const GUNS: [u8; 3] = [SMG, RIFLE, SHOTGUN];

/// The looter's own mind, and who comes next.
pub struct Show {
    /// Where it is played.
    pub stage: Vec2,
    rng: Rng,
    left: f32,
    next: f32,
    came: usize,
    /// What came of the last frame and is still to be told to the city.
    said: Vec<(u8, Did)>,
    /// Grows with every new beginning: there the picture comes out of the dark.
    pub act: u32,
}

impl Show {
    fn begin(r: &mut Round, act: u32, me: u8) -> Self {
        let mut rng = Rng::new(r.place.seed ^ (act as u64) << 8);
        r.city = City::new(&r.place, 1, false, r.place.seed, 1);
        r.others.clear();
        r.shots.clear();
        (r.map, r.wheel, r.rode, r.after) = (false, None, 0.0, 0.0);
        // (Everything new: what the player has is nobody else's.)
        r.me = Walker::new(&r.place, &Kit::default(), me, 0);
        r.me.guns[0] = Some(Held::new(Arm::plain(GUNS[act as usize % GUNS.len()]), None));
        r.me.drawn = 0;
        r.me.at = corner(&r.place, &mut rng).unwrap_or(r.me.at);
        let mut show = Self { stage: r.me.at, rng, left: ACT_SECONDS, next: NEXT_SECONDS, came: act as usize % 2 * WAVE, said: Vec::new(), act };
        (0..MOST_NEAR / 2).for_each(|_| show.sends(r, FIRST_METRES));
        show
    }

    /// What it does: always on its feet, and always at whoever is nearest.
    fn hands(&self, r: &Round) -> Hands {
        let (me, place) = (&r.me, &r.place);
        let to = self.stage + Vec2::from_angle(self.left * ROUND_A_SECOND) * ROUND_METRES - me.at;
        let mut hands = Hands { step: if to.length() > 0.3 { to.normalize() } else { Vec2::ZERO }, point: Some(Vec2::X * 6.0), ..default() };
        let foe = r.city.bodies.iter().filter(|b| b.mood != Mood::Dead && b.kind != Kind::Folk && b.at.distance(me.at) < COME_METRES.1 && place.clear_shot(me.at, b.at)).min_by(|a, b| a.at.distance(me.at).total_cmp(&b.at.distance(me.at)));
        if let Some(b) = foe {
            let way = b.at - me.at;
            // (A finger that lets go now and then: not every gun goes on by itself.)
            (hands.point, hands.fire, hands.focus) = (Some(way), !((me.seconds * 9.0) as u32).is_multiple_of(3), way.length() > 8.0);
            if way.length() < TOO_NEAR_METRES && me.at.distance(self.stage) < LEASH_METRES {
                (hands.step, hands.run) = (-way.normalize_or_zero(), false);
            }
        }
        hands
    }

    /// One more for it to shoot at: the dead and a gang by turns.
    fn sends(&mut self, r: &mut Round, from: (f32, f32)) {
        const TRIES: usize = 60;
        let at = self.stage;
        let spot = (0..TRIES).map(|_| at + Vec2::from_angle(self.rng.range(-COME_WIDE, COME_WIDE)) * self.rng.range(from.0, from.1)).find(|p| r.place.fits_at(*p) && r.place.at(*p) != Tile::Floor && r.place.sees(at, *p));
        let Some(spot) = spot else { return };
        let kind = match (self.came / WAVE % 2, self.came % WAVE) {
            (0, 2 | 5) => Kind::Runner,
            (0, _) => Kind::Zombie,
            (_, 3) => Kind::Gunner,
            _ => Kind::Thug,
        };
        self.came += 1;
        r.city.send(kind, spot, at);
    }
}

/// A crossing with room around it, well inside the city: one does not want to look at its edge.
fn corner(place: &Place, rng: &mut Rng) -> Option<Vec2> {
    const EDGE: f32 = 0.25;
    const APART_METRES: f32 = 14.0;
    let free = |c: Vec2| (0..8).all(|i| place.fits_at(c + Vec2::from_angle(i as f32 * std::f32::consts::FRAC_PI_4) * LEASH_METRES));
    let size = place.town_metres();
    let inside = |v: f32| (size * EDGE..size * (1.0 - EDGE)).contains(&v);
    let good: Vec<Vec2> = place.crossings.iter().copied().filter(|c| inside(c.x) && inside(c.y) && free(*c) && place.exits.iter().all(|e| e.at.distance(*c) > APART_METRES)).collect();
    (!good.is_empty()).then(|| good[rng.below(good.len())])
}

/// Goes on for as long as nobody plays.
pub fn run(mut round: ResMut<Round>, room: Res<Room>, time: Res<Time>) {
    oz_arcade::crash::doing("IN THE MENUS".into());
    step(&mut round, room.me, time.delta_secs().min(0.05));
}

/// One frame of it.
fn step(r: &mut Round, me: u8, dt: f32) {
    r.fx.clear();
    let mut show = match r.show.take() {
        Some(show) if show.left > 0.0 && r.me.state == State::Up && r.me.end.is_none() && r.me.outside.is_none() && r.me.id == me => show,
        old => {
            let act = old.map_or(0, |s| s.act + 1);
            Show::begin(r, act, me)
        }
    };
    show.left -= dt;
    show.next -= dt;
    let near = r.city.bodies.iter().filter(|b| b.mood == Mood::Fights && b.at.distance(r.me.at) < NEAR_METRES).count();
    if show.next <= 0.0 && near < MOST_NEAR {
        show.next = NEXT_SECONDS;
        show.sends(r, COME_METRES);
    }
    let hands = show.hands(r);
    let (fx, dids) = r.me.step(&r.place, &r.city, &[], &hands, dt);
    let who = Who::Player(me);
    r.shots.extend(fx.iter().filter_map(|fx| if let Fx::Fire(fire) = fx { Some(fire.shots(who)) } else { None }).flatten());
    r.fx.extend(fx);
    let players: [(u8, Pose); 1] = [(me, r.me.pose())];
    let mut dids: Vec<(u8, Did)> = dids.into_iter().map(|did| (me, did)).collect();
    dids.append(&mut show.said);
    r.news = r.city.step(&mut r.place, &players, dids, dt);
    for news in &r.news {
        if let News::Fire(by, fire) = news && *by != who {
            r.shots.extend(fire.shots(*by));
        }
        // (What would kill it only hurts it.)
        const PLENTY: f32 = 1e6;
        let before = std::mem::replace(&mut r.me.health, PLENTY);
        let (fx, dids) = r.me.hear(news, &[], true);
        r.me.health = (before + r.me.health - PLENTY).clamp(r.me.perks.health * LEAST_HEALTH, r.me.perks.health);
        r.fx.extend(fx);
        show.said.extend(dids.into_iter().map(|did| (me, did)));
    }
    // (It never runs out of anything, and never falls ill: this is not a raid.)
    let w = &mut r.me;
    w.infection = 0.0;
    w.health = (w.health + MENDS_A_SECOND * dt).min(w.perks.health);
    if let Some(held) = &mut w.guns[0] {
        held.spare = held.spare.max(held.arm.stats().mag);
    }
    let marks = r.city.marks(&players);
    let (city, place) = (&r.city, &r.place);
    r.landed = fly(&mut r.shots, place, &marks, |a, b| city.spares(a, b), &mut Vec::new(), dt);
    r.show = Some(show);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::round::TITLE_SEED;

    /// Two of its acts, in a few cities: it fights the dead and the living, and is never beaten.
    #[test]
    fn there_is_always_a_fight_behind_the_menu() {
        for seed in [TITLE_SEED, 3, 5] {
            let mut r = Round::new(&Kit::default());
            r.place = Place::new(seed);
            let (mut dead, mut living, mut quiet, mut worst) = (0, 0, 0.0f32, 0.0f32);
            const DT: f32 = 1.0 / 30.0;
            for _ in 0..(ACT_SECONDS * 2.2 / DT) as usize {
                step(&mut r, 0, DT);
                for news in &r.news {
                    if let News::Died { kind: Some(kind), by: Some(Who::Player(0)), .. } = news {
                        if kind.is_dead() { dead += 1 } else { living += 1 }
                    }
                }
                quiet = if r.fx.iter().any(|fx| matches!(fx, Fx::Fire(_))) { 0.0 } else { quiet + DT };
                worst = worst.max(quiet);
                assert!(r.me.state == State::Up && !r.place.in_house(r.me.at));
            }
            println!("city {seed}: {dead} dead and {living} living, {worst:.1} s without a shot");
            assert!(dead >= 8 && living >= 8 && worst < 9.0, "city {seed}: {dead} dead, {living} living, {worst} s without a shot");
            assert_eq!(r.show.as_ref().map(|s| s.act), Some(2));
        }
    }
}
