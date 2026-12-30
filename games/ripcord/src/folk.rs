//! The people of the town: who they are, where they stand, what they say, and what they play with.

use crate::{
    city,
    kit::{Build, Card, TALENTS, TRICKS},
    parts::{self, Id, Slot},
    rules::{Rare, Tribe},
};
use bevy::prelude::*;
use oz_core::rng::Rng;

/// Trainers in each of the six districts; the last of them is its champion.
pub const EACH: usize = 8;
pub const DISTRICTS: usize = 6;
/// And the one on the plaza whom nobody has beaten.
pub const LAST: u8 = (EACH * DISTRICTS) as u8;
/// Courts no map shows, with two people each who play for more than parts.
pub const ALLEYS: usize = 5;
/// OVERWIND's people: five before the tower, three on the greens.
pub const CORPOS: usize = 8;
pub const FOLK: usize = LAST as usize + 1 + ALLEYS * 2 + CORPOS;

/// Whom somebody belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Street,
    Alley,
    Corpo,
    /// The CORDMASTER belongs to nobody.
    Cord,
}
pub fn side(n: u8) -> Side {
    match n as usize {
        k if k < LAST as usize => Side::Street,
        k if k == LAST as usize => Side::Cord,
        k if k <= LAST as usize + ALLEYS * 2 => Side::Alley,
        _ => Side::Corpo,
    }
}
/// The tribe they swear by.
pub fn tribe(n: u8) -> Tribe {
    match side(n) {
        Side::Street | Side::Cord => HOMES[district(n)],
        Side::Alley => HOMES[(n as usize * 5 + 2) % DISTRICTS],
        Side::Corpo => HOMES[(n as usize * 7 + 1) % DISTRICTS],
    }
}
pub const COURTS: [&str; ALLEYS] = ["THE DRIP", "LAUNDRY COURT", "RAT YARD", "THE FUSE BOX", "LAST LIGHT"];

pub struct Person {
    pub name: &'static str,
    pub says: &'static str,
}

const fn who(name: &'static str, says: &'static str) -> Person {
    Person { name, says }
}

pub static PEOPLE: [Person; FOLK] = [
    who("COGSWORTH", "NEW HERE? EVERYBODY LOSES THE FIRST ONE. NOT ME, THOUGH."),
    who("PIP", "MY MUM SAYS I MAY PLAY UNTIL THE LAMPS COME ON."),
    who("RUSTY", "I FOUND THIS TOP IN A DRAIN. IT IS A GOOD TOP."),
    who("TIN TAM", "I GUARD UNTIL YOU ARE BORED. THEN I DO NOT."),
    who("MARROW", "EVERY SCRATCH ON THIS BLADE HAS A NAME."),
    who("OLD DUTCH", "I PLAYED THIS WHEN THE DISHES WERE REAL DISHES."),
    who("BRICKS", "THE GROUND AND I HAVE AN UNDERSTANDING."),
    who("GRANITE GRETA", "THE YARD IS MINE. SO IS THE BADGE. COME AND PUSH."),
    who("BREEZE", "YOU WILL NOT HIT ME. NOBODY HITS ME."),
    who("LARK", "UP HERE THE AIR IS FASTER."),
    who("TUMBLE", "I FALL A LOT. MOSTLY ON OTHER PEOPLE."),
    who("QUILL", "WATCH MY TOP, NOT ME. EVERYBODY WATCHES ME."),
    who("SWIFT SADIE", "THREE DASHES. THAT IS ALL IT TAKES."),
    who("KITE", "THE WALL IS A ROAD, IF YOU ARE QUICK."),
    who("FLUTTER", "I DODGE THINGS THAT HAVE NOT HAPPENED YET."),
    who("GALE FORCE GUS", "THE WIND BLOWS WHERE I TELL IT TO."),
    who("SHIVER", "C-C-CAREFUL. IT IS S-SLIPPERY."),
    who("NUMB NORA", "I DO NOT FEEL YOUR SMASHES. OR MUCH ELSE."),
    who("SLEET", "SLOW IS SMOOTH. YOU WILL BE VERY SMOOTH."),
    who("PENGUIN PETE", "IT IS NOT A COSTUME."),
    who("FROSTINE", "COLD HANDS, COLD TOP, WARM TROPHY SHELF."),
    who("GLACIER", "WAIT. WAIT. WAIT. NOW."),
    who("HAIL MARY", "I ONLY PLAY WHEN I AM LOSING."),
    who("PROFESSOR ZERO", "YOUR MOVEMENT IS A PROBLEM. I HAVE SOLVED IT."),
    who("FLICKER", "MIND THE CABLES. AND THE LIGHTNING."),
    who("OHM", "RESISTANCE IS USEFUL, ACTUALLY."),
    who("SOCKETS", "I HAVE NOT SLEPT SINCE TUESDAY!"),
    who("ZIGGY", "LEFT, RIGHT, LEFT, BOOM."),
    who("AMPERE ANN", "CHARGE FIRST, ASK LATER."),
    who("BUZZ", "THE CROWD LOVES A STORM."),
    who("NEON NELL", "I PAY MY LIGHT BILL WITH OTHER PEOPLES PARTS."),
    who("THE CONDUCTOR", "I LIFT ONE HAND, AND THE SKY COMES DOWN."),
    who("CINDER", "IT IS SUPPOSED TO SMOKE."),
    who("ASHLEY", "I BURNT DOWN ONE DISH. ONE!"),
    who("SCORCH", "STAND STILL FOR A SECOND, WILL YOU?"),
    who("PEPPER", "HOT ENOUGH FOR YOU?"),
    who("BLAZE BO", "WHO NEEDS A GUARD WHEN THEY HAVE NO TOP LEFT?"),
    who("KINDLE", "SLOW TO START. YOU SHOULD HOPE IT ENDS SOON."),
    who("SMELTER", "I MAKE THESE. I ALSO UNMAKE THEM."),
    who("MADAME FURNACE", "DARLING, THE KITCHEN IS ALWAYS THIS WARM."),
    who("HUSH-HUSH", "YOU DID NOT SEE ME. LET US PLAY."),
    who("ECHO", "PLAY? PLAY? PLAY?"),
    who("DUSK", "WHAT I TAKE, I KEEP."),
    who("MISTER NOBODY", "I HAVE ALWAYS BEEN STANDING HERE."),
    who("HOLLOW", "YOUR SPIN LOOKS HEAVY. LET ME CARRY SOME."),
    who("LULLABY", "SLEEP NOW, LITTLE TOP."),
    who("MOTHWING", "I LIKE THE LAMP. I LIKE YOUR PARTS."),
    who("THE LANDLORD", "EVERYTHING FALLS TO ME IN THE END."),
    who("THE CORDMASTER", "SIX BADGES. GOOD. NOW FORGET ALL YOU LEARNED FOR THEM."),
    // Behind the houses.
    who("SLIM SHIM", "NO NAMES. EXCEPT MINE. MINE IS SLIM."),
    who("MAMA RATCHET", "EAT SOMETHING FIRST. THEN LOSE."),
    who("KNUCKLES", "RULES ARE FOR PLACES WITH DOORS."),
    who("NO-NAME NED", "YOU OWE ME A PART ALREADY. YOU JUST DO NOT KNOW IT."),
    who("WHISPER", "...COME CLOSER. ...CLOSER. ...GOT YOU."),
    who("CUTTER", "I SHARPEN THEM MYSELF. LISTEN TO THAT."),
    who("DICE", "HEADS I WIN. TAILS YOU BURST."),
    who("GRANDMA SAW", "BE GENTLE WITH AN OLD LADY, DEAR. I WILL NOT BE."),
    who("THE DRAIN", "IT ALL COMES DOWN TO ME."),
    who("BLACKOUT", "THE LAMPS GO OUT WHEN I PULL."),
    // OVERWIND.
    who("INTERN 44", "I AM NOT PAID ENOUGH FOR THIS. I AM NOT PAID."),
    who("MR LEDGER", "I HAVE CALCULATED YOUR DEFEAT. PLEASE SIGN HERE."),
    who("MS SYNERGY", "LET US CIRCLE BACK TO THE PART WHERE YOU LOSE."),
    who("HEAD OF SPIN", "THIS IS A MARKET LEADING TOP. YOURS IS A HOBBY."),
    who("THE CHAIRWOMAN", "I BUY THINGS. IT IS QUICKER THAN WINNING THEM. BUT VERY WELL."),
    who("SURVEYOR KLINE", "FOUR POINT TWO METRES. AND ALL OF THEM OURS."),
    who("THE COLLECTOR", "WHAT A LOVELY TOP. IT WILL LOOK WELL IN THE CASE."),
    who("VP OF OPTIONS", "YOU HAVE TWO OPTIONS. BOTH ARE MINE."),
];

/// The tribe of each district, easiest first.
pub const HOMES: [Tribe; DISTRICTS] = [Tribe::Stone, Tribe::Gale, Tribe::Frost, Tribe::Volt, Tribe::Ember, Tribe::Void];

pub fn district(n: u8) -> usize {
    (n as usize / EACH).min(DISTRICTS - 1)
}
pub fn champion(n: u8) -> bool {
    (n < LAST && n as usize % EACH == EACH - 1) || n == LAST
}
pub fn person(n: u8) -> &'static Person {
    &PEOPLE[n as usize % FOLK]
}

/// How good they are, after losing to this player so many times: they learn too.
pub fn level(n: u8, beaten: i64) -> u8 {
    let base = if n == LAST { 36 } else if side(n) == Side::Alley { 5 + (n - LAST - 1) * 3 } else if side(n) == Side::Corpo { [14, 18, 23, 28, 34, 7, 16, 20][(n as usize - LAST as usize - 1 - ALLEYS * 2) % CORPOS] } else { 1 + district(n) as u8 * 5 + (n as usize % EACH) as u8 * 5 / 7 + champion(n) as u8 * 2 };
    (base as i64 + beaten.clamp(0, 8) * 2).min(crate::purse::TOP_LEVEL as i64) as u8
}
pub fn skill(level: u8) -> f32 {
    (0.04 + level as f32 / 36.0).min(1.0)
}

/// The best rarity somebody of this level could have, and how likely each is.
fn rarity(level: u8, rng: &mut Rng) -> Rare {
    let k = level as f32 / 36.0 + rng.range(-0.16, 0.16);
    match k {
        k if k < 0.17 => Rare::Common,
        k if k < 0.36 => Rare::Uncommon,
        k if k < 0.58 => Rare::Rare,
        k if k < 0.80 => Rare::Epic,
        k if k < 1.0 => Rare::Legendary,
        _ => Rare::Mythic,
    }
}

pub fn part_like(slot: Slot, rare: Rare, tribe: Option<Tribe>, rng: &mut Rng) -> Id {
    let all: Vec<Id> = parts::of_slot(slot).filter(|p| p.part().rare == rare).collect();
    let own: Vec<Id> = all.iter().copied().filter(|p| Some(p.part().tribe) == tribe).collect();
    *rng.pick(&own).or_else(|| rng.pick(&all)).unwrap_or(&all[0])
}

/// What a trainer plays with: always the same at the same level, so what one sees can be won.
pub fn card(n: u8, beaten: i64) -> Card {
    let level = level(n, beaten);
    card_like(level, tribe(n), n as u64 * 977 + beaten.clamp(0, 8) as u64 * 31 + 5, champion(n))
}

pub fn card_like(level: u8, tribe: Tribe, seed: u64, best: bool) -> Card {
    let mut rng = Rng::new(seed);
    let up = 1 + (level / 12).min(3);
    let build = Build {
        parts: Slot::ALL.map(|slot| {
            let rare = rarity(level + best as u8 * 3, &mut rng);
            let tribe = rng.chance(if best { 0.9 } else { 0.55 }).then_some(tribe);
            part_like(slot, rare, tribe, &mut rng)
        }),
        levels: [up; parts::SLOTS],
    };
    let mut talents = [0u8; TALENTS];
    for _ in 1..level {
        let t = &mut talents[rng.below(TALENTS)];
        *t = (*t + 1).min(crate::kit::RANKS);
    }
    let known = TRICKS.iter().filter(|t| t.level <= level).count();
    Card { build, level, talents, trick: rng.below(known) as u8 }
}

/// Where somebody is at this moment, which way they look, and how fast they walk. The same on
/// every machine, so nobody has to be told.
pub fn stroll(n: u8, t: f32) -> (Vec2, f32, f32) {
    let (home, to) = city::CITY.beats[n as usize % FOLK];
    let mid = city::CITY.dishes[city::site_of(n)];
    if home == to {
        return (home, city::heading(mid - home), 0.0);
    }
    // Between two places near home, with a rest at each end.
    let mut rng = Rng::new(n as u64 * 31 + 7);
    const PACE: f32 = 1.3;
    let (walk, rest) = (home.distance(to) / PACE, rng.range(6.0, 14.0));
    let k = (t + rng.range(0.0, 60.0)).rem_euclid(2.0 * (walk + rest));
    let (there, back) = (city::heading(to - home), city::heading(home - to));
    // (Resting they look at what goes on in the dish.)
    let idle = |at: Vec2| city::heading(mid - at) + (k * 0.5).sin() * 0.5;
    if k < rest {
        (home, idle(home), 0.0)
    } else if k < rest + walk {
        (home.lerp(to, (k - rest) / walk), there, PACE)
    } else if k < 2.0 * rest + walk {
        (to, idle(to), 0.0)
    } else {
        (to.lerp(home, (k - 2.0 * rest - walk) / walk), back, PACE)
    }
}

/// How long somebody stays in the mood for a battle.
const MOOD: f32 = 80.0;
/// Whether they are itching to play right now: then it pays more.
pub fn eager(n: u8, t: f32) -> bool {
    n != LAST && Rng::new(((t / MOOD + n as f32 * 0.37) as u64) << 8 | n as u64).below(4) == 0
}

// ---- Those who only live here ------------------------------------------------------------------------

/// Passers-by: they have no name and no top, but somewhere to be.
pub const PASSERS: usize = 84;

pub struct Passer {
    pub at: Vec2,
    pub yaw: f32,
    pub pace: f32,
    pub stride: f32,
}

/// Where a passer-by is, the same on every machine.
pub fn passer(n: usize, t: f32) -> Passer {
    let city = &*city::CITY;
    let mut rng = Rng::new(n as u64 * 131 + 17);
    // (Long streets have more of them; alleys have none.)
    let open: Vec<_> = city.streets.iter().filter(|s| s.half > 2.0).collect();
    let whole: f32 = open.iter().map(|s| s.long()).sum();
    let mut pick = rng.unit() * whole;
    let street = open.iter().find(|s| { pick -= s.long(); pick <= 0.0 }).unwrap_or(&open[0]);
    let (pace, side, start) = (rng.range(0.9, 1.9), rng.range(0.45, 0.80), rng.range(0.0, 500.0));
    // They walk for a while, and stop for a word or to look at something.
    let (walk, rest) = (rng.range(12.0, 30.0), rng.range(2.0, 7.0));
    let t = t + start;
    let gone = |t: f32| ((t / (walk + rest)).floor() * walk + (t % (walk + rest)).min(walk)) * pace;
    let there = |s: f32| {
        let long = street.long();
        let k = s.rem_euclid(long * 2.0);
        let (back, k) = if k > long { (true, long * 2.0 - k) } else { (false, k) };
        let (at, way) = street.along(k);
        let way = if back { -way } else { way };
        // On the right, and around whatever stands there.
        city.bump(at + way.perp() * street.half * side, 0.0)
    };
    let s = gone(t);
    let (at, next) = (there(s), there(s + 0.5));
    let moving = t % (walk + rest) < walk;
    let yaw = city::heading(next - at) + if moving { 0.0 } else { 1.3 * if n.is_multiple_of(2) { 1.0 } else { -1.0 } };
    Passer { at, yaw, pace: if moving { pace } else { 0.0 }, stride: s * 2.1 }
}

/// What one hears in passing.
pub static CHATTER: [&str; 34] = [
    "MY TOP HAS A COLD.", "THE LAST TRAM WAS LATE AGAIN.", "OVERWIND BOUGHT THE BAKERY.", "DID YOU SEE THAT BURST?", "RENT IS DUE. I PRACTISE.", "SHE PARRIED IT. TWICE!", "TWO SUGARS, NO BOLTS.",
    "MIND THE PUDDLE.", "I ONCE SPUN FOR AN HOUR.", "THE GROUND HUMS AT NIGHT.", "NOBODY GOES BEHIND THE LAUNDRY.", "THAT TOWER LEANS. I SWEAR.", "MY CAT EATS TIPS.", "LEFT SPIN? IN THIS ECONOMY?",
    "I KNOW A COURT WITH GREEN LAMPS.", "THE CORDMASTER NEVER SMILES.", "FRESH BUNS! OLD GEARS!", "THEY DUG UNDER MY CELLAR.", "I LOST MY HAT IN A DISH.", "GRETA PUSHED A CAR ONCE.", "YOU SMELL LIKE WARM METAL.",
    "ANOTHER CORPO. LOOK AT THOSE SHOES.", "MY GRANDSON HAS A MYTHIC. HE SAYS.", "IT RAINED OIL ON TUESDAY.", "THE BIG ONE TURNED OVER LAST NIGHT.", "TWO COINS SAYS THE BLUE ONE WINS.", "KEEP YOUR GUARD SHORT.", "I PREFER THE OLD DISHES.",
    "PIGEONS KNOW THINGS.", "HAVE YOU TRIED JUMPING ON THEM?", "THE COFFEE HERE STARTS ENGINES.", "LISTEN. HEAR THAT WHIRR?", "WHO PAINTED THE CANAL?", "CRATES. ALWAYS IN THE BACK STREETS.",
];
/// What this one says now, if anything.
pub fn chat(n: usize, t: f32) -> Option<&'static str> {
    let k = t / 6.5 + n as f32 * 0.61;
    let mut rng = Rng::new((k as u64) << 9 | n as u64);
    (k.fract() < 0.7 && rng.below(5) == 0).then(|| CHATTER[rng.below(CHATTER.len())])
}

/// The color they wear.
pub fn coat(n: u8) -> Vec3 {
    if n == LAST {
        return Vec3::new(1.0, 0.72, 0.2);
    }
    let own = tribe(n).color();
    let mut rng = Rng::new(n as u64 + 400);
    match side(n) {
        // Suits, all of them alike.
        Side::Corpo => return Vec3::new(0.10, 0.16, 0.20),
        Side::Alley => return own * 0.35 + Vec3::splat(rng.range(0.03, 0.10)),
        _ => {}
    }
    if champion(n) { own } else { own.lerp(Vec3::new(rng.unit(), rng.unit(), rng.unit()), 0.45) * 0.8 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn passers_by_stay_on_their_feet() {
        for n in 0..PASSERS {
            for t in 0..40 {
                let (a, b) = (passer(n, t as f32 * 3.0), passer(n, t as f32 * 3.0 + 0.1));
                assert!(a.at.is_finite() && a.at.length() < city::EDGE + 0.1);
                assert!(a.at.distance(b.at) < 2.2, "{n} jumps from {} to {}", a.at, b.at);
            }
        }
        assert!((0..FOLK as u8).filter(|n| eager(*n, 100.0)).count() > 5);
    }

    #[test]
    fn they_get_better_across_the_town() {
        for n in 0..FOLK as u8 {
            let c = card(n, 0);
            assert!(c.honest() == Some(c) || c.build.real(), "{}", person(n).name);
            assert_eq!(c, card(n, 0), "the same every time");
            assert!(person(n).name.len() <= 16);
            assert!(c.level >= 1);
        }
        assert!(level(0, 0) <= 1 && level(LAST, 0) > level(LAST - 1, 0));
        let worth = |n: u8| card(n, 0).build.parts.iter().map(|p| p.part().rare as usize).sum::<usize>();
        assert!(worth(0) <= 2 && worth(LAST) >= 18, "{} {}", worth(0), worth(LAST));
    }
}
