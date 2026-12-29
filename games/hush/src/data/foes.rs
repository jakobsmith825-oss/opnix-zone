//! What walks the stair. A foe's strength is written in fights, not points: how many plain
//! hits it takes and what share of a delver's life a blow of its costs, both at its own
//! depth. So a rattlebone on the first floor and one far down are the same fight.

use super::arms::Element;
use serde::{Deserialize, Serialize};

/// The mark over a head: how the blow comes, and so what answers it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Omen {
    /// A straight blow: a shield stops it.
    #[default]
    Ring,
    /// A grab or a thrust: through any shield. Dodge.
    Diamond,
    /// It hits everything round it. Get out, or dodge.
    Triangle,
    /// Something will leave it and fly.
    Dart,
}

/// One thing a foe does from one wind-up. The order never changes, so it can be learned.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Move {
    pub omen: Omen,
    /// Seconds from the mark to the blow.
    pub wind: f32,
    /// Metres the blow reaches, and how far it carries the foe.
    pub reach: f32,
    pub step: f32,
    /// Of the foe's own harm.
    pub harm: f32,
    /// Blows that follow at once, each this many seconds after the one before.
    pub then: &'static [(Omen, f32)],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Missile {
    Arrow,
    Wisp,
    Spark,
    Coal,
    Note,
    Salt,
    Dust,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Able {
    /// Gets up again once, unless the last blow of a string or a heavy one ends it.
    Rises,
    Throws(Missile),
    /// Keeps this far away.
    Shy(f32),
    Flies,
    /// Its blows drink the lamp.
    Douses,
    /// Goes under, and comes up beside you.
    Dives,
    /// Plain blows from the front ring off its shell.
    Shelled,
    /// Stone while it is looked at.
    Stone,
    /// Looks like something else until it is touched.
    Hides,
    /// Heals the others.
    Mends,
    /// Wakes everything near.
    Calls,
    /// Goes off when it dies.
    Bursts,
    /// Steps through the dark.
    Blinks,
    /// Takes gold, and runs with it.
    Steals,
    /// Its blows keep the time of the weapon in your hand.
    Copies,
    /// Its blows hold the feet.
    Roots,
    /// Two small ones come out of it.
    Splits,
    /// Turns aside what it can see coming: hit it after its own blow, or behind.
    Fences,
    /// Never marks its blows.
    Silent,
    /// Brings up others as the fight goes on.
    Rings(Kind),
    /// Puts out the lamp in the last part of the fight.
    Darkens,
    /// Dodges.
    Dodges,
    /// Sets the floor on fire.
    Kindles,
}

/// The shapes foes are built on (see `client::models`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Body {
    /// Two arms, two legs, a head: everything that used to be somebody.
    Man,
    /// Long and thin, robed: no legs to be seen.
    Robe,
    /// On four legs.
    Beast,
    Moth,
    /// A drifting light.
    Wisp,
    /// Broad, on many small legs, with a shell.
    Crab,
    Stag,
    Chest,
    /// Nothing much: a shape cut out of the dark.
    Hole,
    Child,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[rustfmt::skip]
pub enum Kind {
    Straw,
    Rattlebone, BoneArcher, GraveMoth, Ghoul,
    Drownling, EelWisp, Shellguard, LampEater,
    CogHound, BrassSentry, SparkMite, Chimer,
    Bramblewolf, DustNurse, OwlKnight, Rootsnare,
    SlagHulk, CinderImp, BellowsMan, Mouldling,
    Sleepwalker, Neighbour, Taxman, Lamplighter,
    SaltNun, Hymnal, Choirling, PillarSaint,
    Ropejack, Gargoyle, Clapper, Tongueless,
    Hushling, Nothing, LateShadow,
    Pallbearer, Candlewight, HollowSquire, Stillstone, HungryChest,
    Choirless, Ferrywife, Hourwarden, LanternStag, Bellfounder, OtherHesk, Choirmother, Mae, FirstSleeper,
    Miremaw, FifthDelver, StrawKing,
    // Found later. New ones go last: saves count them by place.
    Handful, Veil, LateGuest, NotADeer, PouringTick, LongAunt, Organist, Spinster, Everyone, UnmadeBed, Piggyback,
    // The places aside, their guardians, and two that go where they like.
    RimeWalker, HarnessDog, Drifter, Molar, Swallowed, BellTongue, Blot, Reader, Bookworm, Tumbler, TwinCalf, BalloonMan,
    NightNurse, SwallowedWord, KeeperOfNames, Ringmaster, TenthBell, Collector,
}

pub struct Facts {
    pub name: &'static str,
    pub body: Body,
    /// Plain hits to end it, and the share of all life one plain blow of its takes (percent).
    pub hits: f32,
    pub bite: f32,
    /// What must be broken before it reels.
    pub sturdy: f32,
    /// Metres a second, metres across, metres tall.
    pub pace: f32,
    pub wide: f32,
    pub tall: f32,
    pub weak: Element,
    pub able: &'static [Able],
    /// Three lists for a guardian, one for each part of its fight; the rest use the first.
    pub moves: [&'static [Move]; 3],
    /// Seconds it stands open after its blows.
    pub open: f32,
    /// What beats it, for the book of foes.
    pub beaten: &'static str,
}

const fn m(omen: Omen, wind: f32, reach: f32, step: f32, harm: f32, then: &'static [(Omen, f32)]) -> Move {
    Move { omen, wind, reach, step, harm, then }
}

use Able::*;
use Omen::{Dart as A, Diamond as D, Ring as R, Triangle as T};

const HIT: Move = m(R, 0.62, 2.1, 0.8, 1.0, &[]);
const PAIR: Move = m(R, 0.60, 2.1, 0.8, 0.8, &[(R, 0.50)]);

const FOE: Facts = Facts {
    name: "", body: Body::Man, hits: 4.0, bite: 16.0, sturdy: 3.0, pace: 2.6, wide: 0.45, tall: 1.8, weak: Element::None,
    able: &[], moves: [&[HIT, PAIR], &[], &[]], open: 0.75, beaten: "",
};
const LORD: Facts = Facts { hits: 60.0, bite: 22.0, sturdy: 16.0, pace: 3.0, wide: 0.8, tall: 2.8, open: 1.0, ..FOE };

static FACTS: [Facts; 82] = [
    Facts { name: "STRAW WARDEN", hits: 9999.0, bite: 0.0, pace: 0.0, sturdy: 6.0, moves: [&[m(R, 0.9, 2.2, 0.0, 1.0, &[]), m(D, 0.9, 2.2, 0.0, 1.0, &[]), m(R, 0.8, 2.2, 0.0, 1.0, &[(R, 0.6)])], &[], &[]], beaten: "IT WILL NOT MIND.", ..FOE },
    // Bone Crypt.
    Facts { name: "RATTLEBONE", hits: 3.5, weak: Element::Toll, able: &[Rises], beaten: "FINISH IT WITH THE LAST BLOW OF A STRING OR A HEAVY ONE, OR IT GETS UP AGAIN.", ..FOE },
    Facts { name: "BONE ARCHER", hits: 2.6, bite: 12.0, pace: 2.4, able: &[Throws(Missile::Arrow), Shy(8.0)], moves: [&[m(A, 0.8, 18.0, 0.0, 1.0, &[]), m(A, 0.8, 18.0, 0.0, 1.0, &[]), m(A, 0.9, 18.0, 0.0, 0.8, &[(A, 0.35)])], &[], &[]], beaten: "SIDESTEP THE ARROW, NOT THE ARCHER. IT RUNS OUT OF ROOM.", ..FOE },
    Facts { name: "GRAVE MOTH", body: Body::Moth, hits: 1.6, bite: 9.0, sturdy: 1.0, pace: 4.2, wide: 0.4, tall: 1.6, weak: Element::Fire, able: &[Flies, Douses], moves: [&[m(D, 0.5, 1.7, 1.6, 1.0, &[])], &[], &[]], open: 0.9, beaten: "IT WANTS THE LAMP. LET IT COME, STEP ASIDE, SWAT IT.", ..FOE },
    Facts { name: "GHOUL", hits: 4.2, bite: 14.0, pace: 3.9, weak: Element::Fire, moves: [&[m(R, 0.45, 2.0, 1.2, 0.8, &[(R, 0.42)]), m(R, 0.45, 2.0, 1.2, 0.8, &[(R, 0.42)]), m(R, 0.45, 2.0, 1.2, 0.8, &[(R, 0.88)])], &[], &[]], beaten: "QUICK, QUICK. QUICK, QUICK. QUICK, AND LATE.", ..FOE },
    // Drowned Halls.
    Facts { name: "DROWNLING", hits: 4.5, bite: 18.0, pace: 2.2, weak: Element::Fire, able: &[Dives], moves: [&[m(D, 0.75, 2.2, 1.0, 1.0, &[]), m(R, 0.6, 2.1, 0.6, 0.7, &[(D, 0.62)])], &[], &[]], beaten: "A SLAP, AND THEN THE HAND STAYS. DODGE THE HAND.", ..FOE },
    Facts { name: "EEL WISP", body: Body::Wisp, hits: 2.2, bite: 12.0, sturdy: 1.0, pace: 3.2, wide: 0.35, tall: 1.5, weak: Element::Frost, able: &[Flies, Throws(Missile::Wisp), Shy(6.0)], moves: [&[m(A, 0.7, 14.0, 0.0, 1.0, &[(A, 0.4)]), m(A, 0.7, 14.0, 0.0, 1.0, &[])], &[], &[]], beaten: "TWO, THEN ONE. CLOSE ON IT AFTER THE ONE.", ..FOE },
    Facts { name: "SHELLGUARD", body: Body::Crab, hits: 6.0, bite: 20.0, sturdy: 5.0, pace: 1.8, wide: 0.75, tall: 1.4, weak: Element::Toll, able: &[Shelled], moves: [&[HIT, m(R, 0.7, 2.3, 0.6, 0.9, &[(R, 0.66)]), m(T, 0.95, 3.2, 0.0, 1.1, &[])], &[], &[]], open: 1.0, beaten: "ITS FRONT IS ALL SHELL. HEAVY BLOWS CRACK IT. SO DOES WALKING ROUND.", ..FOE },
    Facts { name: "LAMP EATER", body: Body::Robe, hits: 4.0, bite: 14.0, pace: 2.8, tall: 2.2, weak: Element::Light, able: &[Douses, Shy(3.5)], moves: [&[m(D, 0.8, 2.6, 1.6, 0.8, &[]), HIT], &[], &[]], beaten: "FED ON YOUR LIGHT IT GETS QUICKER. TURN THE LAMP DOWN, OR BE QUICKER.", ..FOE },
    // Vault of Stopped Clocks.
    Facts { name: "COG HOUND", body: Body::Beast, hits: 4.0, bite: 16.0, pace: 4.8, wide: 0.55, tall: 1.1, weak: Element::Toll, moves: [&[m(D, 0.6, 2.6, 3.0, 1.0, &[]), m(R, 0.45, 2.0, 0.8, 0.7, &[(R, 0.36)])], &[], &[]], beaten: "IT LEAPS STRAIGHT. BE BESIDE THE LINE.", ..FOE },
    Facts { name: "BRASS SENTRY", hits: 6.5, bite: 22.0, sturdy: 6.0, pace: 1.9, wide: 0.6, tall: 2.1, weak: Element::Frost, able: &[Fences], moves: [&[m(R, 0.75, 2.8, 0.8, 1.0, &[]), m(R, 0.75, 2.8, 0.8, 0.8, &[(R, 0.55), (R, 0.45)]), m(D, 0.85, 3.2, 1.4, 1.1, &[])], &[], &[]], open: 1.0, beaten: "IT PARRIES WHAT IT SEES. LET IT SWING FIRST.", ..FOE },
    Facts { name: "SPARK MITE", body: Body::Crab, hits: 1.2, bite: 10.0, sturdy: 1.0, pace: 4.4, wide: 0.3, tall: 0.5, weak: Element::Frost, able: &[Bursts], moves: [&[m(R, 0.4, 1.6, 1.0, 0.8, &[])], &[], &[]], beaten: "IT GOES OFF WHEN IT DIES. LET ITS FRIENDS BE NEAR.", ..FOE },
    Facts { name: "CHIMER", body: Body::Robe, hits: 3.2, bite: 12.0, pace: 2.2, tall: 2.2, weak: Element::Fire, able: &[Calls, Throws(Missile::Note), Shy(8.0)], moves: [&[m(A, 0.75, 16.0, 0.0, 0.9, &[]), m(T, 1.1, 4.0, 0.0, 0.8, &[])], &[], &[]], beaten: "IT WAKES THE FLOOR. IT GOES FIRST.", ..FOE },
    // Mothwood.
    Facts { name: "BRAMBLEWOLF", body: Body::Beast, hits: 4.5, bite: 17.0, pace: 5.0, wide: 0.55, tall: 1.2, weak: Element::Fire, able: &[Dodges], moves: [&[m(R, 0.45, 2.0, 1.2, 0.8, &[(D, 0.7)]), m(D, 0.6, 2.8, 3.4, 1.0, &[])], &[], &[]], beaten: "THEY CIRCLE. THE ONE YOU CANNOT SEE IS THE ONE THAT BITES.", ..FOE },
    Facts { name: "DUST NURSE", body: Body::Moth, hits: 3.0, bite: 9.0, pace: 3.0, wide: 0.5, tall: 2.0, weak: Element::Fire, able: &[Flies, Mends, Throws(Missile::Dust), Shy(9.0)], moves: [&[m(A, 0.9, 14.0, 0.0, 1.0, &[])], &[], &[]], beaten: "SHE PUTS THEM BACK TOGETHER. SHE GOES FIRST.", ..FOE },
    Facts { name: "OWL KNIGHT", hits: 6.0, bite: 20.0, sturdy: 5.0, pace: 3.0, tall: 2.1, weak: Element::Toll, able: &[Fences, Dodges], moves: [&[m(R, 0.55, 2.7, 1.0, 0.9, &[(R, 0.45)]), m(D, 0.8, 3.2, 2.0, 1.1, &[]), m(R, 0.55, 2.7, 1.0, 0.7, &[(R, 0.38), (D, 0.8)])], &[], &[]], beaten: "ITS HEAD TURNS ALL THE WAY ROUND. ITS FEET DO NOT.", ..FOE },
    Facts { name: "ROOTSNARE", body: Body::Crab, hits: 5.0, bite: 14.0, sturdy: 4.0, pace: 1.3, wide: 0.7, tall: 1.6, weak: Element::Fire, able: &[Roots, Hides], moves: [&[m(D, 0.8, 4.2, 0.0, 0.8, &[]), m(T, 1.0, 3.4, 0.0, 1.0, &[])], &[], &[]], open: 1.1, beaten: "NOT EVERY STUMP IS A STUMP. BURN THE ONES THAT BREATHE.", ..FOE },
    // The Kilns.
    Facts { name: "SLAG HULK", hits: 9.0, bite: 28.0, sturdy: 8.0, pace: 1.7, wide: 0.8, tall: 2.6, weak: Element::Frost, able: &[Kindles], moves: [&[m(R, 0.95, 3.0, 0.8, 1.0, &[]), m(T, 1.15, 4.2, 0.0, 1.1, &[]), m(R, 0.9, 3.0, 0.8, 0.8, &[(T, 0.9)])], &[], &[]], open: 1.3, beaten: "IT IS SLOW, AND THEN IT IS NOT YOUR PROBLEM ANY MORE. TAKE YOUR TIME.", ..FOE },
    Facts { name: "CINDER IMP", hits: 2.4, bite: 12.0, sturdy: 1.5, pace: 4.4, wide: 0.35, tall: 1.1, weak: Element::Frost, able: &[Throws(Missile::Coal), Shy(5.0), Dodges], moves: [&[m(A, 0.55, 14.0, 0.0, 1.0, &[]), m(R, 0.4, 1.9, 1.4, 0.8, &[])], &[], &[]], beaten: "IT THROWS, IT LAUGHS, IT STANDS STILL TO LAUGH.", ..FOE },
    Facts { name: "BELLOWS-MAN", hits: 5.0, bite: 16.0, sturdy: 4.0, pace: 2.0, wide: 0.6, tall: 2.0, weak: Element::Blood, able: &[Kindles, Bursts], moves: [&[m(D, 0.9, 5.5, 0.0, 0.9, &[(D, 0.5)]), HIT], &[], &[]], beaten: "HE BREATHES IN FOR A LONG TIME. THAT IS WHEN.", ..FOE },
    Facts { name: "MOULDLING", hits: 3.6, bite: 14.0, pace: 2.8, weak: Element::Toll, able: &[Splits], moves: [&[HIT, PAIR, m(D, 0.7, 2.3, 1.2, 1.0, &[])], &[], &[]], beaten: "IT WAS POURED IN TWO HALVES. BOTH OF THEM REMEMBER.", ..FOE },
    // Lowmarch Below.
    Facts { name: "SLEEPWALKER", hits: 4.4, bite: 18.0, pace: 1.6, weak: Element::Toll, able: &[Rises], moves: [&[m(D, 0.9, 2.2, 0.8, 1.0, &[]), m(R, 0.5, 2.1, 0.8, 0.8, &[(R, 1.0)])], &[], &[]], beaten: "THEY DO NOT KNOW THEY ARE HITTING YOU.", ..FOE },
    Facts { name: "NEIGHBOUR", hits: 4.4, bite: 18.0, pace: 3.2, able: &[Copies], moves: [&[HIT, PAIR, m(R, 0.6, 2.2, 0.8, 0.8, &[(R, 0.4), (R, 0.4)])], &[], &[]], beaten: "THEY WATCHED YOU TRAIN. THEY SWING WHAT YOU SWING.", ..FOE },
    Facts { name: "TAXMAN", body: Body::Robe, hits: 4.0, bite: 8.0, pace: 4.0, tall: 2.1, able: &[Steals, Blinks], moves: [&[m(D, 0.6, 2.3, 1.6, 1.0, &[])], &[], &[]], beaten: "HE TAKES A TENTH AND LEAVES. CATCH HIM AND TAKE IT ALL BACK.", ..FOE },
    Facts { name: "LAMPLIGHTER", hits: 5.6, bite: 19.0, sturdy: 4.0, pace: 2.6, tall: 2.2, weak: Element::Frost, able: &[Kindles], moves: [&[m(R, 0.7, 3.6, 0.6, 0.9, &[(R, 0.6)]), m(T, 1.0, 4.0, 0.0, 1.0, &[]), m(D, 0.75, 4.0, 1.0, 1.0, &[])], &[], &[]], beaten: "HIS POLE IS LONG. INSIDE IT HE HAS NOTHING.", ..FOE },
    // Salt Choir.
    Facts { name: "SALT NUN", body: Body::Robe, hits: 4.6, bite: 16.0, pace: 2.6, tall: 2.1, weak: Element::Toll, able: &[Mends, Throws(Missile::Salt), Shy(7.0)], moves: [&[m(A, 0.7, 16.0, 0.0, 0.8, &[(A, 0.35), (A, 0.35)]), m(T, 1.0, 3.6, 0.0, 1.0, &[])], &[], &[]], beaten: "SHE SINGS THEM WHOLE. MAKE HER STOP.", ..FOE },
    Facts { name: "HYMNAL", body: Body::Wisp, hits: 2.6, bite: 14.0, sturdy: 1.0, pace: 3.4, wide: 0.4, tall: 1.7, weak: Element::Fire, able: &[Flies, Throws(Missile::Note), Shy(8.0), Blinks], moves: [&[m(A, 0.6, 18.0, 0.0, 0.8, &[(A, 0.3), (A, 0.3)]), m(A, 0.6, 18.0, 0.0, 1.2, &[])], &[], &[]], beaten: "IT OPENS TO SING. HIT THE PAGE, NOT THE COVER.", ..FOE },
    Facts { name: "CHOIRLING", body: Body::Child, hits: 2.2, bite: 12.0, sturdy: 1.0, pace: 3.8, wide: 0.3, tall: 1.2, able: &[Calls], moves: [&[m(R, 0.45, 1.8, 1.0, 0.8, &[(R, 0.32)]), m(T, 0.8, 2.6, 0.0, 0.9, &[])], &[], &[]], beaten: "NEVER ONE. COUNT THEM FIRST.", ..FOE },
    Facts { name: "PILLAR SAINT", hits: 8.0, bite: 28.0, sturdy: 9.0, pace: 1.8, wide: 0.75, tall: 3.0, weak: Element::Toll, able: &[Hides, Shelled], moves: [&[m(R, 0.9, 3.2, 0.8, 1.0, &[(R, 0.8)]), m(T, 1.1, 4.4, 0.0, 1.1, &[]), m(D, 0.9, 3.4, 1.6, 1.1, &[])], &[], &[]], open: 1.2, beaten: "WHAT STANDS SO STILL IS LISTENING.", ..FOE },
    // Unrung Tower.
    Facts { name: "ROPEJACK", hits: 5.0, bite: 18.0, pace: 4.2, weak: Element::Fire, able: &[Dodges, Roots], moves: [&[m(D, 0.65, 6.0, 0.0, 0.7, &[(R, 0.7)]), m(R, 0.45, 2.1, 1.4, 0.8, &[(R, 0.4), (R, 0.6)])], &[], &[]], beaten: "THE ROPE COMES STRAIGHT. THE KNIFE COMES AFTER.", ..FOE },
    Facts { name: "GARGOYLE", body: Body::Beast, hits: 7.0, bite: 24.0, sturdy: 7.0, pace: 3.4, wide: 0.7, tall: 1.6, weak: Element::Toll, able: &[Hides, Shelled], moves: [&[m(D, 0.75, 3.4, 4.5, 1.1, &[]), m(R, 0.6, 2.6, 0.8, 0.8, &[(T, 0.9)])], &[], &[]], open: 1.1, beaten: "IT DROPS ON WHAT PASSES UNDER. SO PASS, AND COME BACK.", ..FOE },
    Facts { name: "CLAPPER", hits: 6.4, bite: 26.0, sturdy: 6.0, pace: 2.3, wide: 0.6, tall: 2.3, weak: Element::Frost, moves: [&[m(R, 0.8, 3.0, 0.8, 1.0, &[(R, 0.8), (R, 0.8)]), m(T, 1.0, 4.2, 0.0, 1.1, &[(T, 0.8)])], &[], &[]], beaten: "LEFT. RIGHT. LEFT. IT CANNOT DO ANYTHING ELSE. IT WAS HUNG THAT WAY.", ..FOE },
    Facts { name: "TONGUELESS", body: Body::Robe, hits: 5.0, bite: 20.0, pace: 3.0, tall: 2.3, able: &[Silent, Blinks], moves: [&[m(R, 0.7, 2.6, 1.2, 0.9, &[]), m(D, 0.8, 2.6, 1.6, 1.0, &[])], &[], &[]], beaten: "IT CANNOT WARN YOU. WATCH THE HANDS.", ..FOE },
    // The Hush.
    Facts { name: "HUSHLING", body: Body::Hole, hits: 4.6, bite: 20.0, pace: 3.4, tall: 1.6, weak: Element::Light, able: &[Blinks], moves: [&[m(R, 0.5, 2.2, 1.4, 0.9, &[(R, 0.42)]), m(D, 0.65, 2.6, 2.2, 1.0, &[])], &[], &[]], beaten: "IT IS ONLY WHERE THE LIGHT ISN'T.", ..FOE },
    Facts { name: "NOTHING", body: Body::Hole, hits: 7.5, bite: 28.0, sturdy: 8.0, pace: 2.0, wide: 0.7, tall: 3.0, weak: Element::Toll, able: &[Silent, Douses], moves: [&[m(R, 0.95, 3.2, 1.0, 1.0, &[]), m(T, 1.15, 4.4, 0.0, 1.0, &[])], &[], &[]], open: 1.2, beaten: "MAKE A SOUND. IT HAS NEVER HEARD ONE.", ..FOE },
    Facts { name: "LATE SHADOW", hits: 5.6, bite: 22.0, sturdy: 4.0, pace: 3.6, weak: Element::Light, able: &[Copies, Dodges, Fences], moves: [&[m(R, 0.5, 2.4, 1.0, 0.8, &[(R, 0.42), (R, 0.85)]), m(D, 0.7, 2.8, 2.0, 1.0, &[])], &[], &[]], beaten: "IT DOES WHAT YOU DID, A LITTLE AFTER. DO SOMETHING STUPID.", ..FOE },
    // Anywhere.
    Facts { name: "PALLBEARER", hits: 8.0, bite: 24.0, sturdy: 7.0, pace: 1.9, wide: 0.7, tall: 2.4, weak: Element::Fire, moves: [&[HIT, m(R, 0.7, 2.6, 0.8, 1.0, &[]), m(T, 1.05, 3.8, 0.0, 1.2, &[])], &[], &[]], open: 1.2, beaten: "TWICE FROM THE SIDE, THEN THE COFFIN COMES DOWN FLAT.", ..FOE },
    Facts { name: "CANDLEWIGHT", body: Body::Wisp, hits: 2.4, bite: 12.0, sturdy: 1.0, pace: 3.0, wide: 0.35, tall: 1.6, weak: Element::Frost, able: &[Flies, Throws(Missile::Coal), Shy(6.0), Blinks], moves: [&[m(A, 0.7, 14.0, 0.0, 1.0, &[]), m(A, 0.7, 14.0, 0.0, 0.8, &[(A, 0.5)])], &[], &[]], beaten: "IT MOVES WHEN HIT. GUESS WHERE.", ..FOE },
    Facts { name: "HOLLOW SQUIRE", hits: 6.0, bite: 19.0, sturdy: 5.0, pace: 2.8, able: &[Fences], moves: [&[HIT, m(R, 0.55, 2.4, 1.0, 0.8, &[(R, 0.46)]), m(D, 0.7, 3.0, 1.8, 1.1, &[])], &[], &[]], beaten: "IT TURNS ASIDE WHAT IT SEES COMING. ANSWER IT, DO NOT ASK.", ..FOE },
    Facts { name: "STILLSTONE", hits: 6.0, bite: 26.0, sturdy: 6.0, pace: 6.5, tall: 2.0, weak: Element::Toll, able: &[Stone], moves: [&[m(D, 0.55, 2.2, 0.8, 1.0, &[])], &[], &[]], open: 1.4, beaten: "LOOK AT IT. DO NOT STOP LOOKING AT IT.", ..FOE },
    Facts { name: "HUNGRY CHEST", body: Body::Chest, hits: 6.5, bite: 26.0, sturdy: 5.0, pace: 2.8, wide: 0.6, tall: 1.2, weak: Element::Fire, able: &[Hides], moves: [&[m(D, 0.6, 2.4, 2.0, 1.0, &[]), m(D, 0.6, 2.4, 1.4, 0.8, &[(D, 0.6), (D, 0.6)])], &[], &[]], beaten: "REAL ONES DO NOT BREATHE.", ..FOE },
    // Guardians.
    Facts { name: "THE CHOIRLESS", hits: 42.0, weak: Element::Fire, able: &[Rings(Kind::Rattlebone)], moves: [
        &[m(R, 0.75, 3.2, 1.0, 1.0, &[]), m(R, 0.75, 3.2, 1.0, 0.8, &[(R, 0.75)]), m(T, 1.1, 5.0, 0.0, 1.0, &[])],
        &[m(R, 0.75, 3.2, 1.0, 0.8, &[(R, 0.75)]), m(D, 0.9, 3.4, 2.0, 1.1, &[]), m(T, 1.1, 5.0, 0.0, 1.0, &[])],
        &[m(R, 0.75, 3.2, 1.0, 0.8, &[(R, 0.75), (R, 0.75)]), m(D, 0.9, 3.4, 2.4, 1.1, &[]), m(R, 0.75, 3.2, 1.0, 0.8, &[(T, 1.5)])],
    ], beaten: "HE KEEPS TIME. WHATEVER HE DOES, THE BEATS ARE EVEN.", ..LORD },
    Facts { name: "THE FERRYWIFE", body: Body::Robe, hits: 46.0, weak: Element::Light, able: &[Dives, Darkens], moves: [
        &[m(R, 0.7, 3.4, 1.2, 1.0, &[]), m(R, 0.7, 3.4, 1.2, 1.0, &[]), m(D, 0.85, 3.6, 2.0, 1.1, &[])],
        &[m(R, 0.65, 3.4, 1.2, 0.9, &[(R, 0.6)]), m(D, 0.8, 3.6, 2.0, 1.1, &[]), m(T, 1.1, 5.0, 0.0, 1.0, &[])],
        &[m(R, 0.6, 3.4, 1.2, 0.8, &[(D, 0.65)]), m(R, 0.65, 3.4, 1.2, 1.0, &[]), m(T, 1.0, 5.0, 0.0, 1.0, &[(D, 0.9)])],
    ], beaten: "SHE GOES UNDER, AND COMES UP BESIDE YOU. LISTEN FOR THE WATER, THEN TURN.", ..LORD },
    Facts { name: "THE HOURWARDEN", hits: 54.0, sturdy: 20.0, tall: 3.4, weak: Element::Frost, able: &[], moves: [
        &[m(R, 0.9, 3.8, 0.8, 1.0, &[]), m(D, 0.95, 4.0, 2.4, 1.1, &[]), m(R, 0.9, 3.8, 0.8, 0.8, &[(R, 0.7)]), m(T, 1.2, 5.6, 0.0, 1.0, &[])],
        &[m(R, 0.85, 3.8, 0.8, 0.7, &[(R, 0.7), (R, 0.55)]), m(D, 0.85, 4.0, 2.4, 1.1, &[]), m(T, 1.1, 5.6, 0.0, 1.0, &[])],
        &[m(R, 0.8, 3.8, 0.8, 0.6, &[(R, 0.7), (R, 0.55), (D, 0.45)]), m(T, 1.0, 5.6, 0.0, 1.0, &[]), m(D, 0.8, 4.0, 2.4, 1.0, &[(D, 0.6)])],
    ], beaten: "A CLOCK THAT IS WOUND UP: EACH BLOW SOONER THAN THE LAST.", ..LORD },
    Facts { name: "THE LANTERN STAG", body: Body::Stag, hits: 52.0, pace: 5.0, wide: 1.0, tall: 3.2, weak: Element::Fire, able: &[Blinks, Darkens], moves: [
        &[m(D, 0.9, 3.4, 9.0, 1.1, &[]), m(R, 0.65, 3.2, 1.0, 0.9, &[]), m(D, 0.9, 3.4, 9.0, 1.1, &[])],
        &[m(D, 0.85, 3.4, 9.0, 1.0, &[(D, 1.1)]), m(R, 0.6, 3.2, 1.0, 0.8, &[(R, 0.5)]), m(T, 1.1, 5.4, 0.0, 1.0, &[])],
        &[m(D, 0.8, 3.4, 9.0, 1.0, &[(D, 1.0), (D, 0.8)]), m(T, 1.0, 5.4, 0.0, 1.0, &[]), m(R, 0.6, 3.2, 1.0, 0.8, &[(R, 0.5)])],
    ], beaten: "WHEN IT IS GONE, THE LANTERN IN ITS HORNS IS NOT. FACE THE LIGHT.", ..LORD },
    Facts { name: "THE BELLFOUNDER", hits: 62.0, sturdy: 24.0, pace: 2.2, wide: 1.0, tall: 3.4, weak: Element::Frost, able: &[Kindles, Shelled, Throws(Missile::Coal)], moves: [
        &[m(R, 1.0, 3.8, 0.8, 1.0, &[]), m(T, 1.2, 5.4, 0.0, 1.0, &[]), m(A, 0.8, 18.0, 0.0, 0.7, &[(A, 0.5)])],
        &[m(R, 0.95, 3.8, 0.8, 0.9, &[(R, 0.85)]), m(A, 0.8, 18.0, 0.0, 0.7, &[(A, 0.45), (A, 0.45)]), m(T, 1.15, 5.4, 0.0, 1.0, &[])],
        &[m(T, 1.1, 5.4, 0.0, 0.9, &[(T, 1.0)]), m(R, 0.9, 3.8, 0.8, 0.9, &[(R, 0.8), (D, 0.7)]), m(A, 0.8, 18.0, 0.0, 0.7, &[(A, 0.4), (A, 0.4), (A, 0.4)])],
    ], beaten: "HOT, HE IS SOFT. COLD, HE CRACKS. A HEAVY BLOW OPENS THE SHELL.", ..LORD },
    Facts { name: "THE OTHER HESK", hits: 56.0, pace: 3.4, wide: 0.55, tall: 2.0, weak: Element::Toll, able: &[Copies, Fences, Dodges], moves: [
        &[m(R, 0.6, 2.8, 1.2, 0.8, &[(R, 0.45)]), m(R, 0.6, 2.8, 1.2, 0.7, &[(R, 0.45), (R, 0.7)]), m(D, 0.8, 3.2, 2.4, 1.1, &[])],
        &[m(R, 0.55, 2.8, 1.2, 0.7, &[(R, 0.42), (R, 0.42)]), m(D, 0.75, 3.2, 2.4, 1.0, &[(R, 0.6)]), m(T, 1.0, 4.6, 0.0, 1.0, &[])],
        &[m(R, 0.5, 2.8, 1.2, 0.7, &[(R, 0.4), (R, 0.4), (D, 0.75)]), m(D, 0.7, 3.2, 2.4, 1.0, &[(D, 0.6)]), m(R, 0.9, 2.8, 1.2, 1.2, &[])],
    ], beaten: "WHATEVER IS IN YOUR HAND IS IN HIS. CHANGE IT AND HE STUMBLES.", ..LORD },
    Facts { name: "THE CHOIRMOTHER", body: Body::Robe, hits: 60.0, tall: 3.6, pace: 2.6, weak: Element::Toll, able: &[Rings(Kind::Choirling), Throws(Missile::Note), Shy(6.0)], moves: [
        &[m(A, 0.75, 20.0, 0.0, 0.7, &[(A, 0.5), (A, 0.5)]), m(T, 1.1, 5.6, 0.0, 1.0, &[]), m(R, 0.75, 3.4, 1.4, 1.0, &[])],
        &[m(A, 0.7, 20.0, 0.0, 0.7, &[(A, 0.4), (A, 0.4), (A, 0.8)]), m(R, 0.7, 3.4, 1.4, 0.8, &[(R, 0.6)]), m(T, 1.05, 5.6, 0.0, 1.0, &[])],
        &[m(A, 0.7, 20.0, 0.0, 0.6, &[(A, 0.35), (A, 0.35), (A, 0.35), (A, 0.7)]), m(T, 1.0, 5.6, 0.0, 0.9, &[(T, 1.0)]), m(D, 0.8, 3.6, 3.0, 1.1, &[])],
    ], beaten: "SHE SINGS IN FOURS AND BREATHES BETWEEN. LIVE IN THE BREATH.", ..LORD },
    Facts { name: "MAE, TONGUE-CUTTER", hits: 58.0, pace: 4.2, wide: 0.45, tall: 1.8, bite: 20.0, able: &[Dodges, Fences], moves: [
        &[m(R, 0.45, 2.5, 1.4, 0.7, &[(R, 0.38), (R, 0.7)]), m(D, 0.65, 3.0, 3.4, 1.0, &[]), m(R, 0.45, 2.5, 1.4, 0.8, &[(R, 0.38)])],
        &[m(R, 0.42, 2.5, 1.4, 0.7, &[(R, 0.36), (D, 0.6)]), m(R, 0.42, 2.5, 1.4, 0.6, &[(R, 0.36), (R, 0.36), (R, 0.8)]), m(D, 0.6, 3.0, 3.4, 1.0, &[(D, 0.6)])],
        &[m(R, 0.4, 2.5, 1.4, 0.6, &[(R, 0.34), (R, 0.34), (D, 0.6), (R, 0.5)]), m(D, 0.6, 3.0, 3.4, 1.0, &[(D, 0.55)]), m(T, 0.95, 4.4, 0.0, 1.0, &[])],
    ], beaten: "SHE FIGHTS LIKE YOU. SHE EVEN GETS OUT OF BREATH. SHE TAUGHT YOU THAT.", ..LORD },
    Facts { name: "THE FIRST SLEEPER", body: Body::Child, hits: 72.0, pace: 3.0, wide: 0.7, tall: 2.6, able: &[Blinks, Darkens, Throws(Missile::Note)], moves: [
        &[m(R, 0.65, 3.0, 1.4, 0.9, &[]), m(A, 0.75, 20.0, 0.0, 0.7, &[(A, 0.4), (A, 0.4)]), m(T, 1.1, 5.6, 0.0, 1.0, &[])],
        &[m(R, 0.6, 3.0, 1.4, 0.7, &[(R, 0.42), (R, 0.85)]), m(D, 0.8, 3.4, 4.0, 1.0, &[]), m(T, 1.05, 5.6, 0.0, 0.9, &[(T, 1.0)])],
        &[m(R, 0.8, 3.0, 1.4, 0.9, &[(R, 0.7)]), m(D, 0.9, 3.4, 4.0, 1.0, &[]), m(R, 0.8, 3.0, 1.4, 0.9, &[(D, 0.9)])],
    ], beaten: "FIRST A CHILD. THEN A TOWN. THEN A SILENCE THAT MARKS NOTHING. YOU KNOW THE STEPS BY NOW.", ..LORD },
    // Nobody has to meet these.
    Facts { name: "MIREMAW", body: Body::Crab, hits: 60.0, bite: 26.0, wide: 1.3, tall: 2.6, sturdy: 22.0, pace: 2.4, weak: Element::Fire, able: &[Dives, Shelled], moves: [
        &[m(R, 0.85, 3.8, 1.0, 1.0, &[]), m(D, 0.95, 4.0, 3.0, 1.1, &[]), m(T, 1.2, 6.0, 0.0, 1.0, &[])],
        &[m(R, 1.1, 3.8, 1.0, 1.0, &[(R, 0.42)]), m(D, 0.9, 4.0, 3.0, 1.1, &[]), m(T, 1.15, 6.0, 0.0, 1.0, &[])],
        &[m(D, 1.0, 4.0, 3.0, 0.9, &[(R, 0.42), (D, 0.8)]), m(T, 1.1, 6.0, 0.0, 1.0, &[(T, 0.9)])],
    ], beaten: "WAVES: THE LONG ONE FIRST, THE SHORT ONE HARD BEHIND IT.", ..LORD },
    Facts { name: "THE FIFTH DELVER", hits: 50.0, wide: 0.45, tall: 1.8, pace: 4.0, bite: 20.0, able: &[Copies, Dodges], moves: [
        &[m(R, 0.5, 2.6, 1.2, 0.8, &[(R, 0.42), (R, 0.7)]), m(D, 0.65, 3.0, 3.0, 1.0, &[])],
        &[m(R, 0.45, 2.6, 1.2, 0.7, &[(R, 0.4), (R, 0.4), (R, 0.8)]), m(D, 0.65, 3.0, 3.0, 1.0, &[(D, 0.55)])],
        &[m(R, 0.42, 2.6, 1.2, 0.7, &[(R, 0.38), (D, 0.6)]), m(T, 0.95, 4.2, 0.0, 1.0, &[]), m(D, 0.6, 3.0, 3.0, 1.0, &[(R, 0.5)])],
    ], beaten: "IT KNOWS EVERYTHING YOU KNEW WHEN YOU DIED. YOU HAVE LEARNED SOMETHING SINCE.", ..LORD },
    Facts { name: "THE STRAW KING", hits: 66.0, bite: 24.0, sturdy: 18.0, pace: 3.4, tall: 3.2, weak: Element::Fire, able: &[Rings(Kind::Straw), Blinks], moves: [
        &[m(R, 0.9, 3.6, 1.0, 1.0, &[]), m(D, 0.9, 3.6, 2.4, 1.0, &[]), m(R, 0.8, 3.6, 1.0, 0.8, &[(R, 0.6)])],
        &[m(R, 0.7, 3.6, 1.0, 0.8, &[(R, 0.6), (D, 0.8)]), m(T, 1.1, 5.6, 0.0, 1.0, &[]), m(D, 0.85, 3.6, 2.4, 1.0, &[])],
        &[m(R, 0.55, 3.6, 1.0, 0.7, &[(R, 0.45), (R, 0.45), (R, 0.9)]), m(T, 1.0, 5.6, 0.0, 0.9, &[(T, 0.9)]), m(D, 0.75, 3.6, 2.4, 1.0, &[(D, 0.6)])],
    ], beaten: "EVERYTHING HESK EVER TAUGHT, ALL AT ONCE.", ..LORD },
    // The odd ones: one to a region, and two that go where they like.
    Facts { name: "HANDFUL", body: Body::Crab, hits: 4.4, bite: 13.0, pace: 3.6, wide: 0.55, tall: 1.2, weak: Element::Fire, able: &[Roots], moves: [&[m(D, 0.65, 2.3, 1.8, 0.8, &[(R, 0.60), (R, 0.34)]), m(R, 0.5, 2.0, 1.0, 0.7, &[(R, 0.34), (R, 0.34)])], &[], &[]], open: 1.0, beaten: "FIRST IT HOLDS YOU. THEN IT CLAPS. DODGE THE HOLD AND THERE IS NOTHING TO CLAP FOR.", ..FOE },
    Facts { name: "THE VEIL", body: Body::Wisp, hits: 4.0, bite: 14.0, pace: 2.0, wide: 0.5, tall: 2.0, weak: Element::Light, able: &[Flies, Roots, Blinks], moves: [&[m(D, 0.9, 3.0, 1.4, 1.0, &[]), m(T, 1.0, 3.4, 0.0, 0.9, &[])], &[], &[]], open: 1.1, beaten: "SHE COMES DOWN OVER YOU, SLOWLY, LIKE BEING PUT TO BED. STEP BACK FROM IT.", ..FOE },
    Facts { name: "LATE GUEST", hits: 5.2, bite: 20.0, sturdy: 5.0, pace: 2.5, wide: 0.55, tall: 2.3, weak: Element::Toll, able: &[Hides], moves: [&[m(R, 0.8, 2.4, 0.8, 0.8, &[(R, 0.8), (R, 0.8)]), m(R, 0.8, 2.4, 0.8, 0.8, &[(R, 0.8), (R, 0.4)]), m(T, 1.2, 3.6, 0.0, 1.1, &[])], &[], &[]], open: 1.2, beaten: "IT STRIKES THREE, ON THE BEAT. EVERY SECOND TIME THE THIRD IS EARLY.", ..FOE },
    Facts { name: "NOT A DEER", hits: 5.0, bite: 20.0, sturdy: 3.6, pace: 4.6, wide: 0.5, tall: 2.5, weak: Element::Fire, able: &[Silent, Dodges], moves: [&[m(D, 0.75, 3.0, 3.6, 1.0, &[]), m(R, 0.55, 2.6, 1.2, 0.8, &[(R, 0.75)])], &[], &[]], open: 0.95, beaten: "IT MARKS NOTHING. BUT IT ALWAYS STANDS UP STRAIGHT FIRST.", ..FOE },
    Facts { name: "POURING TICK", body: Body::Crab, hits: 4.6, bite: 18.0, sturdy: 3.5, pace: 2.6, wide: 0.6, tall: 1.3, weak: Element::Frost, able: &[Bursts, Kindles], moves: [&[m(D, 0.7, 2.4, 1.4, 0.9, &[]), m(T, 1.0, 3.4, 0.0, 1.0, &[])], &[], &[]], open: 1.1, beaten: "FULL TO THE BRIM. DO NOT BE NEAR WHEN YOU SPILL IT. HAVE SOMEBODY ELSE BE NEAR.", ..FOE },
    Facts { name: "THE LONG AUNT", body: Body::Robe, hits: 7.0, bite: 22.0, sturdy: 6.0, pace: 2.3, wide: 0.55, tall: 3.1, weak: Element::Fire, able: &[Roots], moves: [&[m(D, 0.9, 5.0, 0.0, 0.8, &[(R, 0.8)]), m(R, 0.85, 4.2, 0.4, 1.0, &[(R, 0.7)]), m(R, 0.85, 4.2, 0.4, 0.9, &[(D, 1.0)])], &[], &[]], open: 1.2, beaten: "SHE CAN REACH YOU FROM THERE. SHE CANNOT REACH YOU FROM HERE. GET UNDER HER ARMS.", ..FOE },
    Facts { name: "THE ORGANIST", hits: 6.2, bite: 14.0, sturdy: 6.0, pace: 2.0, wide: 0.6, tall: 2.3, weak: Element::Toll, able: &[Throws(Missile::Note), Shy(7.0)], moves: [&[m(A, 0.8, 18.0, 0.0, 0.6, &[(A, 0.3), (A, 0.3), (A, 0.6), (A, 0.3)]), m(T, 1.1, 4.4, 0.0, 1.0, &[]), m(A, 0.8, 18.0, 0.0, 0.6, &[(A, 0.6), (A, 0.3), (A, 0.3)])], &[], &[]], open: 1.6, beaten: "WHEN THE PHRASE IS OVER HE HAS TO BREATHE. SO BE THERE BY THE LAST NOTE.", ..FOE },
    Facts { name: "THE SPINSTER", body: Body::Crab, hits: 6.4, bite: 22.0, sturdy: 5.0, pace: 3.8, wide: 0.75, tall: 1.8, weak: Element::Fire, able: &[Roots, Blinks], moves: [&[m(D, 0.8, 5.6, 0.0, 0.6, &[(D, 0.9)]), m(R, 0.5, 2.6, 1.6, 0.8, &[(R, 0.35), (R, 0.7)]), m(D, 0.7, 3.4, 4.0, 1.0, &[])], &[], &[]], open: 1.0, beaten: "SHE THROWS A ROPE, AND THEN SHE COMES DOWN IT. THE SECOND ONE IS THE TEETH.", ..FOE },
    Facts { name: "EVERYONE", body: Body::Robe, hits: 7.0, bite: 22.0, sturdy: 5.0, pace: 2.4, wide: 0.65, tall: 2.6, weak: Element::Light, able: &[Splits, Calls], moves: [&[m(R, 0.65, 2.8, 1.0, 0.7, &[(R, 0.45), (R, 0.45), (R, 0.45)]), m(D, 0.85, 3.0, 2.0, 1.0, &[]), m(T, 1.1, 4.2, 0.0, 1.0, &[])], &[], &[]], open: 1.2, beaten: "LET THEM ALL HAVE THEIR TURN. THERE ARE FOUR. THEN IT IS YOURS.", ..FOE },
    Facts { name: "UNMADE BED", body: Body::Crab, hits: 7.5, bite: 25.0, sturdy: 6.0, pace: 3.4, wide: 0.8, tall: 1.6, weak: Element::Fire, able: &[Hides, Roots], moves: [&[m(D, 0.75, 2.8, 2.8, 1.0, &[]), m(D, 0.75, 2.8, 2.0, 0.7, &[(D, 0.7)]), m(T, 1.0, 3.4, 0.0, 1.0, &[])], &[], &[]], open: 1.2, beaten: "THERE ARE NO BEDS DOWN HERE. THERE IS ONE. THIS IS NOT IT.", ..FOE },
    Facts { name: "PIGGYBACK", hits: 6.0, bite: 20.0, sturdy: 4.5, pace: 2.9, wide: 0.55, tall: 2.1, weak: Element::Light, able: &[Calls, Throws(Missile::Dust)], moves: [&[m(R, 0.7, 2.6, 0.8, 1.0, &[]), m(A, 0.6, 12.0, 0.0, 0.7, &[(R, 1.0)]), m(R, 0.6, 2.6, 0.8, 0.8, &[(R, 0.5), (D, 0.8)])], &[], &[]], open: 1.0, beaten: "ONE OF THEM IS TIRED. HE WOULD LIKE YOU TO HURRY UP.", ..FOE },
    // Winterglass.
    Facts { name: "RIME WALKER", hits: 5.6, bite: 21.0, sturdy: 5.0, pace: 1.7, wide: 0.5, tall: 1.95, weak: Element::Fire, able: &[Rises], moves: [&[m(R, 1.0, 2.5, 1.0, 1.1, &[]), m(D, 0.85, 2.4, 1.4, 0.9, &[]), m(R, 1.0, 2.5, 1.0, 0.8, &[(R, 0.42)])], &[], &[]], open: 1.1, beaten: "IT CREAKS, AND THEN FOR A LONG TIME NOTHING, AND THEN IT HITS. HEAVY BLOWS BREAK IT FOR GOOD.", ..FOE },
    Facts { name: "HARNESS DOG", body: Body::Beast, hits: 3.6, bite: 15.0, pace: 5.4, wide: 0.5, tall: 1.15, weak: Element::Fire, able: &[Calls, Dodges], moves: [&[m(D, 0.55, 2.8, 3.6, 0.9, &[]), m(R, 0.42, 2.0, 1.2, 0.7, &[(R, 0.34), (R, 0.34)])], &[], &[]], beaten: "THEY STILL PULL TOGETHER. PUT ONE BETWEEN YOU AND THE OTHERS.", ..FOE },
    Facts { name: "DRIFTER", body: Body::Crab, hits: 4.8, bite: 17.0, sturdy: 3.5, pace: 2.4, wide: 0.7, tall: 1.3, weak: Element::Fire, able: &[Hides, Dives, Roots], moves: [&[m(D, 0.7, 2.8, 1.0, 0.9, &[]), m(T, 0.95, 3.2, 0.0, 1.0, &[])], &[], &[]], open: 1.1, beaten: "SNOW DOES NOT PILE UP IN THE MIDDLE OF A PATH BY ITSELF.", ..FOE },
    // The Throat.
    Facts { name: "MOLAR", body: Body::Crab, hits: 6.4, bite: 24.0, sturdy: 6.0, pace: 2.1, wide: 0.7, tall: 1.35, weak: Element::Toll, able: &[Shelled], moves: [&[m(D, 0.8, 2.6, 2.4, 1.0, &[]), m(R, 0.7, 2.4, 0.8, 0.8, &[(R, 0.5), (D, 0.8)]), m(T, 1.0, 3.2, 0.0, 1.0, &[])], &[], &[]], open: 1.2, beaten: "IT IS ALL TOOTH FROM THE FRONT. FROM BEHIND IT IS ALL NERVE.", ..FOE },
    Facts { name: "SWALLOWED", hits: 5.0, bite: 17.0, pace: 2.3, tall: 1.75, weak: Element::Fire, able: &[Bursts], moves: [&[m(D, 0.75, 2.2, 1.0, 0.9, &[]), m(R, 0.55, 2.1, 1.0, 0.8, &[(R, 0.6)])], &[], &[]], open: 1.0, beaten: "IT ONLY WANTS TO BE HELPED OUT OF THERE. IT GOES OFF WHEN IT IS.", ..FOE },
    Facts { name: "BELL TONGUE", body: Body::Crab, hits: 4.4, bite: 18.0, sturdy: 3.0, pace: 2.9, wide: 0.5, tall: 1.5, weak: Element::Frost, able: &[Roots, Dodges], moves: [&[m(D, 0.8, 5.2, 0.0, 0.8, &[(R, 0.75)]), m(R, 0.6, 2.8, 1.0, 0.9, &[(R, 0.6)])], &[], &[]], open: 1.0, beaten: "IT DRAWS ALL THE WAY BACK BEFORE IT COMES. THE LONGER THE BACK, THE LONGER THE LICK.", ..FOE },
    // The Stacks.
    Facts { name: "BLOT", body: Body::Crab, hits: 1.8, bite: 10.0, sturdy: 1.0, pace: 4.6, wide: 0.35, tall: 0.75, weak: Element::Light, able: &[Splits], moves: [&[m(D, 0.5, 1.9, 2.0, 0.9, &[]), m(R, 0.42, 1.7, 1.0, 0.6, &[(R, 0.34)])], &[], &[]], beaten: "SPILL IT AND THERE ARE TWO. SPILL THEM SMALL ENOUGH AND THERE ARE NONE.", ..FOE },
    Facts { name: "THE READER", hits: 5.4, bite: 22.0, sturdy: 4.0, pace: 3.2, wide: 0.45, tall: 2.6, weak: Element::Fire, able: &[Silent, Hides], moves: [&[m(R, 0.7, 3.2, 1.2, 0.9, &[(R, 0.7)]), m(D, 0.8, 3.6, 1.8, 1.0, &[])], &[], &[]], open: 1.1, beaten: "HE WILL NOT SAY WHEN. HE CLOSES THE BOOK FIRST.", ..FOE },
    Facts { name: "BOOKWORM", body: Body::Beast, hits: 5.0, bite: 16.0, sturdy: 3.5, pace: 3.4, wide: 0.55, tall: 1.05, weak: Element::Fire, able: &[Dives, Throws(Missile::Dust)], moves: [&[m(D, 0.65, 2.6, 2.6, 1.0, &[]), m(A, 0.7, 12.0, 0.0, 0.7, &[]), m(R, 0.5, 2.1, 0.8, 0.7, &[(R, 0.4)])], &[], &[]], open: 1.0, beaten: "IT EATS ITS WAY UNDER THE BOARDS. STAND WHERE IT WENT DOWN AND IT CANNOT COME UP BEHIND YOU.", ..FOE },
    // The Last Fair.
    Facts { name: "TUMBLER", hits: 4.0, bite: 17.0, sturdy: 2.5, pace: 4.6, wide: 0.45, tall: 1.6, weak: Element::Toll, able: &[Dodges], moves: [&[m(R, 0.5, 2.3, 2.4, 0.7, &[(R, 0.36), (R, 0.72)]), m(D, 0.7, 2.8, 4.2, 1.0, &[])], &[], &[]], beaten: "HOP, HOP, AND LAND. THE LANDING IS THE ONE THAT IS LATE.", ..FOE },
    Facts { name: "TWIN CALF", body: Body::Beast, hits: 6.6, bite: 21.0, sturdy: 5.0, pace: 3.8, wide: 0.7, tall: 1.45, weak: Element::Frost, moves: [&[m(D, 0.85, 3.0, 5.0, 1.1, &[]), m(R, 0.6, 2.4, 0.8, 0.8, &[(R, 0.36)]), m(R, 0.6, 2.4, 0.8, 0.7, &[(R, 0.36), (D, 0.9)])], &[], &[]], open: 1.1, beaten: "ONE HEAD BITES AND THEN THE OTHER DOES, BEFORE YOU HAVE BREATHED OUT. HOLD THE SHIELD UP FOR BOTH.", ..FOE },
    Facts { name: "BALLOON SELLER", body: Body::Robe, hits: 4.2, bite: 14.0, pace: 2.2, tall: 2.2, weak: Element::Fire, able: &[Throws(Missile::Wisp), Shy(8.0), Calls, Blinks], moves: [&[m(A, 0.75, 16.0, 0.0, 0.8, &[(A, 0.45), (A, 0.45)]), m(T, 1.05, 3.6, 0.0, 0.9, &[])], &[], &[]], open: 1.1, beaten: "HE LETS THEM GO THREE AT A TIME. HE IS NOT HOLDING ANY AFTER THAT.", ..FOE },
    // Their guardians.
    Facts { name: "THE NIGHT NURSE", hits: 46.0, bite: 18.0, wide: 0.7, tall: 2.9, pace: 2.6, weak: Element::Fire, able: &[Throws(Missile::Salt), Rings(Kind::RimeWalker), Darkens], moves: [
        &[m(R, 0.9, 3.4, 1.4, 1.0, &[]), m(A, 0.8, 18.0, 0.0, 0.6, &[(A, 0.35), (A, 0.35)]), m(D, 0.95, 3.6, 2.6, 1.1, &[])],
        &[m(R, 0.85, 3.4, 1.4, 0.9, &[(R, 0.85)]), m(T, 1.15, 5.4, 0.0, 1.0, &[]), m(A, 0.75, 18.0, 0.0, 0.6, &[(A, 0.3), (A, 0.3), (A, 0.6)])],
        &[m(R, 0.8, 3.4, 1.4, 0.8, &[(R, 0.8), (D, 0.6)]), m(T, 1.05, 5.4, 0.0, 0.9, &[(T, 1.0)]), m(D, 0.85, 3.6, 3.0, 1.0, &[])],
    ], beaten: "SHE IS SLOW WITH COLD, AND EVERYTHING SHE DOES IS LATE. WAIT FOR HER. SHE WAITED LONG ENOUGH.", ..LORD },
    Facts { name: "THE SWALLOWED WORD", body: Body::Crab, hits: 58.0, bite: 24.0, sturdy: 20.0, pace: 2.4, wide: 1.2, tall: 2.9, weak: Element::Frost, able: &[Roots, Dives, Throws(Missile::Note)], moves: [
        &[m(D, 0.95, 5.6, 0.0, 0.8, &[(R, 0.8)]), m(R, 0.85, 3.8, 1.0, 1.0, &[]), m(T, 1.2, 5.6, 0.0, 1.0, &[])],
        &[m(D, 0.9, 5.6, 0.0, 0.7, &[(D, 0.75)]), m(A, 0.8, 18.0, 0.0, 0.7, &[(A, 0.4), (A, 0.8)]), m(T, 1.1, 5.6, 0.0, 1.0, &[]), m(R, 0.8, 3.8, 1.0, 0.8, &[(R, 0.55)])],
        &[m(D, 0.85, 5.6, 0.0, 0.7, &[(D, 0.7), (R, 0.6)]), m(T, 1.05, 5.6, 0.0, 0.9, &[(T, 0.95)]), m(A, 0.75, 18.0, 0.0, 0.6, &[(A, 0.35), (A, 0.35), (A, 0.7)])],
    ], beaten: "IT IS TRYING TO SAY SOMETHING. IT TAKES A BREATH FIRST. THAT IS YOURS.", ..LORD },
    Facts { name: "THE KEEPER OF NAMES", body: Body::Robe, hits: 52.0, tall: 3.5, pace: 2.8, weak: Element::Fire, able: &[Blinks, Throws(Missile::Note), Rings(Kind::Blot)], moves: [
        &[m(R, 0.7, 3.6, 1.2, 0.9, &[(R, 0.6)]), m(A, 0.75, 20.0, 0.0, 0.7, &[(A, 0.45)]), m(D, 0.85, 3.8, 2.4, 1.0, &[])],
        &[m(R, 0.65, 3.6, 1.2, 0.8, &[(R, 0.5), (R, 0.5)]), m(T, 1.1, 5.4, 0.0, 1.0, &[]), m(D, 0.8, 3.8, 2.4, 1.0, &[(D, 0.8)])],
        &[m(R, 0.6, 3.6, 1.2, 0.7, &[(R, 0.42), (R, 0.42), (R, 0.42), (D, 0.8)]), m(A, 0.7, 20.0, 0.0, 0.6, &[(A, 0.35), (A, 0.35), (A, 0.7)]), m(T, 1.0, 5.4, 0.0, 0.9, &[(T, 0.95)])],
    ], beaten: "SHE HAS FOUR ARMS AND USES THEM IN ORDER. COUNT AS SHE DOES: ONE, TWO, THREE, FOUR, AND TURN THE PAGE.", ..LORD },
    Facts { name: "THE RINGMASTER", hits: 54.0, bite: 19.0, wide: 0.6, tall: 2.7, pace: 3.6, weak: Element::Toll, able: &[Rings(Kind::Tumbler), Dodges], moves: [
        &[m(D, 0.75, 6.4, 0.0, 0.9, &[]), m(R, 0.65, 3.0, 1.6, 0.8, &[(R, 0.5)]), m(D, 0.75, 6.4, 0.0, 0.7, &[(D, 0.6)])],
        &[m(D, 0.7, 6.4, 0.0, 0.7, &[(D, 0.65), (D, 0.65)]), m(R, 0.6, 3.0, 1.6, 0.8, &[(R, 0.42), (T, 1.0)]), m(D, 0.8, 3.4, 5.0, 1.1, &[])],
        &[m(D, 0.7, 6.4, 0.0, 0.7, &[(D, 0.6), (D, 0.6), (D, 0.95)]), m(R, 0.55, 3.0, 1.6, 0.7, &[(R, 0.4), (R, 0.4), (D, 0.8)]), m(T, 1.0, 5.2, 0.0, 0.9, &[(T, 0.9)])],
    ], beaten: "THE WHIP IS LONG AND THE ARM IS SHORT. BETWEEN CRACKS, BE UNDER HIS HAT.", ..LORD },
    // Two that come looking.
    Facts { name: "THE TENTH BELL", hits: 34.0, bite: 24.0, sturdy: 14.0, pace: 2.5, wide: 0.9, tall: 2.9, weak: Element::Frost, able: &[Shelled], moves: [
        &[m(T, 1.1, 5.0, 0.0, 0.9, &[]), m(D, 0.9, 3.4, 3.4, 1.0, &[]), m(R, 0.85, 3.4, 1.0, 1.0, &[(R, 0.85)])],
        &[m(T, 1.0, 5.0, 0.0, 0.8, &[(T, 1.0)]), m(R, 0.8, 3.4, 1.0, 0.8, &[(R, 0.8), (D, 0.7)])],
        &[m(T, 1.0, 5.0, 0.0, 0.8, &[(T, 0.9), (T, 0.9)]), m(D, 0.8, 3.4, 3.4, 1.0, &[(D, 0.9)]), m(R, 0.75, 3.4, 1.0, 0.8, &[(R, 0.7)])],
    ], beaten: "YOU CAN HEAR IT COMING FROM TWO ROOMS OFF. THE CRACK IS AT THE BACK. SO IS THE HAND.", ..LORD },
    Facts { name: "THE COLLECTOR", hits: 32.0, bite: 21.0, sturdy: 12.0, pace: 3.7, wide: 0.6, tall: 2.5, weak: Element::Light, able: &[Copies, Blinks, Dodges], moves: [
        &[m(R, 0.6, 2.9, 1.6, 0.8, &[(R, 0.45)]), m(D, 0.75, 3.2, 3.4, 1.0, &[]), m(R, 0.6, 2.9, 1.6, 0.7, &[(R, 0.42), (R, 0.75)])],
        &[m(R, 0.55, 2.9, 1.6, 0.7, &[(R, 0.4), (D, 0.7)]), m(D, 0.7, 3.2, 3.4, 0.9, &[(D, 0.65)]), m(T, 1.0, 4.4, 0.0, 1.0, &[])],
        &[m(R, 0.5, 2.9, 1.6, 0.7, &[(R, 0.38), (R, 0.38), (R, 0.75)]), m(D, 0.65, 3.2, 3.4, 0.9, &[(D, 0.6), (R, 0.6)]), m(T, 0.95, 4.4, 0.0, 1.0, &[])],
    ], beaten: "IT WANTS THE HEAD, SO IT ALWAYS COMES IN HIGH. IT HAS ROOM ON THE BELT FOR ONE MORE.", ..LORD },
];

impl Kind {
    /// How many there are, the straw warden included.
    pub const COUNT: usize = FACTS.len();

    pub fn all() -> impl Iterator<Item = Kind> {
        // The variants run in the table's order with no gaps, so counting them is enough.
        const ALL: [Kind; FACTS.len()] = [
            Kind::Straw, Kind::Rattlebone, Kind::BoneArcher, Kind::GraveMoth, Kind::Ghoul, Kind::Drownling, Kind::EelWisp, Kind::Shellguard, Kind::LampEater,
            Kind::CogHound, Kind::BrassSentry, Kind::SparkMite, Kind::Chimer, Kind::Bramblewolf, Kind::DustNurse, Kind::OwlKnight, Kind::Rootsnare,
            Kind::SlagHulk, Kind::CinderImp, Kind::BellowsMan, Kind::Mouldling, Kind::Sleepwalker, Kind::Neighbour, Kind::Taxman, Kind::Lamplighter,
            Kind::SaltNun, Kind::Hymnal, Kind::Choirling, Kind::PillarSaint, Kind::Ropejack, Kind::Gargoyle, Kind::Clapper, Kind::Tongueless,
            Kind::Hushling, Kind::Nothing, Kind::LateShadow, Kind::Pallbearer, Kind::Candlewight, Kind::HollowSquire, Kind::Stillstone, Kind::HungryChest,
            Kind::Choirless, Kind::Ferrywife, Kind::Hourwarden, Kind::LanternStag, Kind::Bellfounder, Kind::OtherHesk, Kind::Choirmother, Kind::Mae, Kind::FirstSleeper,
            Kind::Miremaw, Kind::FifthDelver, Kind::StrawKing,
            Kind::Handful, Kind::Veil, Kind::LateGuest, Kind::NotADeer, Kind::PouringTick, Kind::LongAunt, Kind::Organist, Kind::Spinster, Kind::Everyone, Kind::UnmadeBed, Kind::Piggyback,
            Kind::RimeWalker, Kind::HarnessDog, Kind::Drifter, Kind::Molar, Kind::Swallowed, Kind::BellTongue, Kind::Blot, Kind::Reader, Kind::Bookworm, Kind::Tumbler, Kind::TwinCalf, Kind::BalloonMan, Kind::NightNurse, Kind::SwallowedWord, Kind::KeeperOfNames, Kind::Ringmaster, Kind::TenthBell, Kind::Collector,
        ];
        ALL.into_iter()
    }

    pub fn facts(self) -> &'static Facts {
        &FACTS[self as usize]
    }

    /// One of those with a hall of its own.
    pub fn is_lord(self) -> bool {
        (Kind::Choirless..=Kind::StrawKing).contains(&self) || (Kind::NightNurse..=Kind::Collector).contains(&self)
    }

    pub fn can(self, able: Able) -> bool {
        self.facts().able.contains(&able)
    }

    pub fn missile(self) -> Option<Missile> {
        self.facts().able.iter().find_map(|a| if let Throws(m) = a { Some(*m) } else { None })
    }

    pub fn shy(self) -> f32 {
        self.facts().able.iter().find_map(|a| if let Shy(d) = a { Some(*d) } else { None }).unwrap_or(0.0)
    }

    /// What it does in this part of its fight.
    pub fn moves(self, part: usize) -> &'static [Move] {
        let moves = &self.facts().moves;
        if moves[part.min(2)].is_empty() { moves[0] } else { moves[part.min(2)] }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_table_is_in_order_and_every_blow_can_be_answered() {
        for (i, kind) in Kind::all().enumerate() {
            assert_eq!(kind as usize, i);
            let f = kind.facts();
            assert!(!f.name.is_empty() && !f.beaten.is_empty());
            for part in 0..3 {
                assert!(!kind.moves(part).is_empty(), "{}", f.name);
                for m in kind.moves(part) {
                    assert!(m.wind >= 0.4, "{} is too quick to see", f.name);
                    // A dodge can begin again a third of a second after the last one began.
                    assert!(m.then.iter().all(|(omen, gap)| *gap >= if *omen == Omen::Dart { 0.28 } else { 0.32 }), "{} leaves no time", f.name);
                    assert!(m.omen != Omen::Dart || kind.missile().is_some(), "{} has nothing to throw", f.name);
                }
            }
        }
        assert_eq!(Kind::FirstSleeper.facts().name, "THE FIRST SLEEPER");
        assert_eq!(Kind::StrawKing.facts().name, "THE STRAW KING");
    }
}
