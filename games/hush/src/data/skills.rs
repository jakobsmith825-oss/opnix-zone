//! The tree. Seven branches, each a small tree of its own: it forks, crosses over, and ends
//! in two things that change how a fight goes. Only one of the two can be taken.

use super::perks::{Perk::{self, *}, Perks};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Branch {
    Steel,
    Shadow,
    Lore,
    Bell,
    /// For those who do not go down alone.
    Kin,
    /// For those who are at their best when it is going badly.
    Red,
    /// Lamps, luck and the arts.
    Wick,
}

impl Branch {
    pub const ALL: [Branch; 7] = [Branch::Steel, Branch::Shadow, Branch::Lore, Branch::Bell, Branch::Kin, Branch::Red, Branch::Wick];
    pub fn name(self) -> &'static str {
        ["STEEL", "SHADOW", "LORE", "BELL", "KIN", "RED", "WICK"][self as usize]
    }
    pub fn about(self) -> &'static str {
        ["STAND YOUR GROUND.", "BE ELSEWHERE.", "READ ON.", "BE HEARD.", "BE THERE.", "BLEED WELL.", "BURN LONG."][self as usize]
    }
}

pub struct Skill {
    pub name: &'static str,
    pub about: &'static str,
    pub branch: Branch,
    /// Where it hangs: column 0..5, row 0 at the root.
    pub at: (u8, u8),
    /// Any one of these (by place in this branch) opens it.
    pub needs: &'static [u8],
    pub ranks: u8,
    pub perks: Perks,
    /// Taking it shuts this one (by place in this branch).
    pub bars: Option<u8>,
}

/// Skills in each branch.
pub const PER_BRANCH: usize = 14;

const fn skill(branch: Branch, name: &'static str, at: (u8, u8), needs: &'static [u8], ranks: u8, perks: Perks, about: &'static str) -> Skill {
    Skill { name, about, branch, at, needs, ranks, perks, bars: None }
}
const fn last(branch: Branch, name: &'static str, at: (u8, u8), needs: &'static [u8], bars: u8, perks: Perks, about: &'static str) -> Skill {
    Skill { name, about, branch, at, needs, ranks: 1, perks, bars: Some(bars) }
}

use Branch::{Bell as B, Kin as K, Lore as L, Red as R, Shadow as H, Steel as S, Wick as W};

pub static SKILLS: [Skill; PER_BRANCH * Branch::ALL.len()] = [
    skill(S, "HARD ARM", (2, 0), &[], 3, &[(Might, 4)], "SWING LIKE YOU MEAN IT."),
    skill(S, "BULL'S NECK", (1, 1), &[0], 3, &[(Life, 8)], "THERE IS MORE OF YOU TO GET THROUGH."),
    skill(S, "PRY OPEN", (3, 1), &[0], 3, &[(Shake, 12)], "EVERY STANCE HAS A HINGE."),
    skill(S, "SHIELD ARM", (0, 2), &[1], 3, &[(Guard, 8), (Parry, 8)], "HOLD IT HIGHER. NO, HIGHER."),
    skill(S, "DEEP LUNGS", (2, 2), &[1, 2], 3, &[(Breath, 8), (Lungs, 6)], "THE STAIR IS LONG BOTH WAYS."),
    skill(S, "HEADSMAN", (4, 2), &[2], 3, &[(Execute, 12)], "WHEN THEY REEL, FINISH."),
    skill(S, "RETURN TO SENDER", (0, 3), &[3], 1, &[(Mirror, 1), (Thorns, 60)], "WHAT WAS THROWN AT YOU GOES HOME."),
    skill(S, "SECOND WIND", (2, 3), &[4], 1, &[(SecondWind, 1)], "NOT YET."),
    skill(S, "HEAVY HAND", (4, 3), &[5, 4], 3, &[(Heavy, 12)], "LET THE WEIGHT DO IT."),
    skill(S, "IRON SLEEP", (1, 4), &[6, 7], 3, &[(Armour, 5)], "BRUISES ARE JUST THE BODY KEEPING NOTES."),
    skill(S, "TREMOR", (4, 4), &[8], 1, &[(Quake, 1)], "THE FLOOR IS ALSO A WEAPON."),
    skill(S, "GRAVEDIGGER'S LUNCH", (3, 4), &[8, 7], 2, &[(Feast, 3)], "EAT WHERE YOU WORK."),
    last(S, "UNMOVED", (1, 5), &[9], 13, &[(Armour, 12), (Life, 30), (Parry, 30)], "THE DARK GOES ROUND YOU."),
    last(S, "WRATH", (4, 5), &[10, 11], 12, &[(Wrath, 1), (Might, 10)], "THE LESS IS LEFT OF YOU, THE LESS THERE IS TO LOSE."),

    skill(H, "SOFT FEET", (2, 0), &[], 3, &[(Nimble, 7)], "THE THIRD STAIR CREAKS. STEP OVER IT."),
    skill(H, "SHARP ANSWER", (1, 1), &[0], 3, &[(Riposte, 14)], "THEY ASKED."),
    skill(H, "BACKSTAB", (3, 1), &[0], 3, &[(Backstab, 14)], "THEIR FACE IS NOT THE INTERESTING SIDE."),
    skill(H, "LATE", (0, 2), &[1], 3, &[(Clean, 12)], "WAIT. WAIT. NOW."),
    skill(H, "QUICK HANDS", (2, 2), &[1, 2], 3, &[(Haste, 5)], "GONE BEFORE IT HURTS."),
    skill(H, "OPEN WOUNDS", (4, 2), &[2], 3, &[(Bleed, 2)], "LEAVE THE DOOR OPEN BEHIND YOU."),
    skill(H, "LONG SHADOW", (0, 3), &[3], 1, &[(Longshadow, 1)], "THE MOMENT AFTER IS YOURS. STAY IN IT."),
    skill(H, "GHOST STEP", (2, 3), &[4], 1, &[(Burst, 1)], "WHERE YOU WERE, SOMETHING COLD IS STANDING."),
    skill(H, "LIGHT FINGERS", (4, 3), &[5, 4], 3, &[(Gold, 15), (Find, 1)], "THE DEAD DO NOT COUNT THEIR CHANGE."),
    skill(H, "UNNOTICED", (3, 4), &[7, 8], 1, &[(Softfoot, 1), (Stride, 6)], "THEY WERE LOOKING RIGHT AT YOU."),
    skill(H, "EASY BREATH", (1, 4), &[6, 7], 3, &[(Ease, 7)], "NO WASTE."),
    skill(H, "RED THREAD", (4, 4), &[8, 5], 2, &[(Leech, 1)], "A STITCH FOR YOU, A STITCH FROM THEM."),
    last(H, "NEVER TOUCHED", (1, 5), &[10], 13, &[(Rhythm, 1), (Clean, 20)], "KEEP COUNT."),
    last(H, "GLASS HEART", (4, 5), &[9, 11], 12, &[(Glass, 1)], "ONE OF YOU IS GOING TO BREAK."),

    skill(L, "INNER LIGHT", (2, 0), &[], 3, &[(Spirit, 4)], "SOMETHING IN THERE STILL GLOWS."),
    skill(L, "SMALL PRINT", (1, 1), &[0], 3, &[(Thrift, 7)], "READ IT TWICE. PAY ONCE."),
    skill(L, "HOT WORDS", (3, 1), &[0], 3, &[(Lore, 9)], "EVERY SPELL IS SOMEBODY SHOUTING."),
    skill(L, "WICK TRIMMER", (0, 2), &[1], 3, &[(Oil, 20), (Tonic, 8)], "HALF THE OIL. ALL THE LIGHT."),
    skill(L, "QUICK TONGUE", (2, 2), &[1, 2], 3, &[(Quicktongue, 10)], "SKIP THE VOWELS."),
    skill(L, "SOUL SIP", (4, 2), &[2], 3, &[(Sip, 1)], "THEY WERE FINISHED WITH IT."),
    skill(L, "HALO", (0, 3), &[3], 1, &[(Halo, 1)], "STAND CLOSER. GO ON."),
    skill(L, "WILDFIRE", (4, 3), &[5, 4], 1, &[(Wildfire, 1), (Burn, 2)], "IT DID NOT MEAN TO SPREAD."),
    skill(L, "OPEN BOOK", (2, 3), &[4], 3, &[(Lesson, 8), (Spirit, 3)], "NOTES IN THE MARGIN, IN YOUR OWN HAND."),
    skill(L, "SEES THE SEAMS", (1, 4), &[6, 8], 1, &[(Secrets, 1), (NightEye, 1)], "WALLS ARE MOSTLY HABIT."),
    skill(L, "COLD READING", (3, 4), &[8, 7], 3, &[(Chill, 2), (Lore, 4)], "TURN THE PAGE. THEIR FINGERS GO NUMB."),
    skill(L, "SLOW CANDLE", (0, 4), &[6], 3, &[(Mending, 3)], "IT BURNS DOWN. IT DOES NOT BURN OUT."),
    last(L, "BLOOD INK", (1, 5), &[9, 11], 13, &[(Bloodink, 1), (Lore, 20)], "WHEN THE INK RUNS OUT, THERE IS MORE."),
    last(L, "TWICE TOLD", (4, 5), &[10], 12, &[(Twin, 1)], "ONCE FOR THEM. ONCE FOR WHOEVER IS BEHIND THEM."),

    skill(B, "STEADY PULL", (2, 0), &[], 3, &[(Coda, 1)], "FINISH THE PHRASE."),
    skill(B, "HUM", (1, 1), &[0], 3, &[(Toll, 2)], "UNDER THE BREATH. THEY HATE IT."),
    skill(B, "BRASS BONES", (3, 1), &[0], 3, &[(Life, 5), (Spirit, 2)], "STRIKE YOU AND YOU RING."),
    skill(B, "UNDERTONE", (0, 2), &[1], 3, &[(Toll, 1), (Shake, 6)], "FELT IN THE KNEES."),
    skill(B, "KEEP TIME", (2, 2), &[1, 2], 3, &[(Haste, 3), (Ease, 4)], "ONE. AND. TWO. AND."),
    skill(B, "WARM BRASS", (4, 2), &[2], 3, &[(Mending, 2), (Guard, 5)], "IT HOLDS THE HEAT OF THE LAST HAND."),
    skill(B, "KNELLBORN", (0, 3), &[3], 1, &[(Knellborn, 1)], "WHAT ONE HEARS, ALL HEAR."),
    skill(B, "REFRAIN", (2, 3), &[4], 1, &[(Echo, 1)], "AND AGAIN."),
    skill(B, "FULL MEASURE", (4, 3), &[5, 4], 3, &[(Breath, 6), (Heavy, 6)], "ALL FOUR BEATS OF IT."),
    skill(B, "PERFECT PITCH", (1, 4), &[6, 7], 3, &[(Parry, 10), (Clean, 6)], "YOU HEAR IT BEFORE IT IS PLAYED."),
    skill(B, "FUNERAL PACE", (3, 4), &[7, 8], 1, &[(Reaper, 1)], "WALK BEHIND THEM. NO HURRY."),
    skill(B, "CONGREGATION", (4, 4), &[8], 3, &[(Feast, 2), (Sip, 1)], "ALL RISE."),
    last(B, "HELD BREATH", (1, 5), &[9], 13, &[(Stillness, 1), (Shake, 15)], "THE SILENCE BEFORE IS HALF THE NOTE."),
    last(B, "TENOR BELL", (4, 5), &[10, 11], 12, &[(Quake, 1), (Toll, 4), (Might, 8)], "THE BIG ONE. RUNG ONCE A YEAR, IF THAT."),

    skill(K, "NOT ALONE", (2, 0), &[], 3, &[(Perk::Kin, 4), (Life, 3)], "TWO LAMPS. THE DARK COUNTS THEM."),
    skill(K, "BACK TO BACK", (1, 1), &[0], 3, &[(Vigil, 5)], "YOU WATCH THAT WAY."),
    skill(K, "TWO ON ONE", (3, 1), &[0], 3, &[(Flank, 7)], "IT IS LOOKING AT THEM. GOOD."),
    skill(K, "LEAN ON ME", (0, 2), &[1], 3, &[(Shelter, 4)], "STAND BEHIND ME. NO, BEHIND."),
    skill(K, "PASS IT ROUND", (2, 2), &[1, 2], 3, &[(Sharecup, 20)], "LEAVE SOME."),
    skill(K, "GOOD COMPANY", (4, 2), &[2], 3, &[(Rally, 3)], "THAT ONE WAS FOR ALL OF US."),
    skill(K, "STRONG BACK", (0, 3), &[3], 1, &[(Shoulder, 1)], "UP. COME ON. UP."),
    skill(K, "WARM HANDS", (2, 3), &[4], 2, &[(Warmhand, 15)], "THEY ARE ALWAYS COLD, THE ONES WHO FALL."),
    skill(K, "FOR THEM", (4, 3), &[5, 4], 3, &[(Anger, 15)], "NOBODY TOUCHES THEM AGAIN."),
    skill(K, "CAMPFIRE", (1, 4), &[6, 7], 3, &[(Campfire, 5)], "SIT. A MINUTE. IT WILL KEEP."),
    skill(K, "SHARED WEIGHT", (3, 4), &[7, 8], 3, &[(Life, 6), (Ease, 3)], "HALF EACH IS LESS THAN HALF."),
    skill(K, "OLD SONGS", (4, 4), &[8], 3, &[(Lesson, 5), (Gold, 8)], "EVERYONE KNOWS THE SECOND VERSE."),
    last(K, "SOMEBODY PROMISED", (1, 5), &[9], 13, &[(Unbroken, 1), (Life, 15)], "THEY SAID THEY WOULD WAIT FOR YOU."),
    last(K, "CHORUS", (4, 5), &[10, 11], 12, &[(Chorus, 1)], "ALL OF YOU. LOUDER."),

    skill(R, "THICK SKIN", (2, 0), &[], 3, &[(Life, 6), (Might, 2)], "THERE WAS A LOT OF IT TO BEGIN WITH."),
    skill(R, "SPITE", (1, 1), &[0], 3, &[(Spite, 8)], "THAT WAS A MISTAKE. IT WAS THEIRS."),
    skill(R, "WET EDGE", (3, 1), &[0], 3, &[(Bleed, 2)], "NEVER WIPE IT."),
    skill(R, "OLD SCARS", (0, 2), &[1], 3, &[(Armour, 4)], "NOTHING GETS THROUGH THE SAME PLACE TWICE."),
    skill(R, "THIRST", (2, 2), &[1, 2], 3, &[(Thirst, 1)], "IT IS WARM, AND THERE IS PLENTY."),
    skill(R, "BIG SWING", (4, 2), &[2], 3, &[(Heavy, 10), (Shake, 5)], "FROM THE HEELS."),
    skill(R, "CORNERED", (0, 3), &[3], 1, &[(Lastblood, 1)], "THE WALL IS BEHIND YOU. GOOD. LEAN ON IT."),
    skill(R, "NAMES", (2, 3), &[4], 3, &[(Grudge, 10)], "YOU KNOW WHICH ONE IT WAS."),
    skill(R, "PRIME CUTS", (4, 3), &[5, 4], 3, &[(Feast, 2), (Execute, 6)], "THE BEST OF IT IS NEAR THE BONE."),
    skill(R, "NO SUPPER", (1, 4), &[6, 7], 3, &[(Haste, 4), (Breath, 5)], "HUNGRY PEOPLE ARE QUICK."),
    skill(R, "HOT TEMPER", (3, 4), &[7, 8], 3, &[(Ready, 10), (Might, 3)], "IT DOES NOT TAKE MUCH."),
    skill(R, "HANG THEM UP", (4, 4), &[8], 1, &[(Encore, 1)], "WASTE NOT."),
    last(R, "RED SUNDAY", (1, 5), &[9], 13, &[(Wrath, 1), (Lastblood, 1), (Leech, 1)], "THE SHOP IS OPEN AFTER ALL."),
    last(R, "SLAUGHTER", (4, 5), &[10, 11], 12, &[(Quake, 1), (Craft, 30), (Might, 6)], "SOMEBODY ELSE CAN SWEEP UP."),

    skill(W, "TRIMMED", (2, 0), &[], 3, &[(Oil, 15), (Ready, 5)], "A SMALL FLAME, WELL KEPT."),
    skill(W, "BY LAMPLIGHT", (1, 1), &[0], 3, &[(Beacon, 4)], "THEY HAVE TO LOOK AT IT. THEY CANNOT HELP IT."),
    skill(W, "PRACTICE", (3, 1), &[0], 3, &[(Ready, 10)], "AGAIN. FROM THE START."),
    skill(W, "LUCKY PENNY", (0, 2), &[1], 3, &[(Gold, 12), (Magnet, 1)], "FACE UP. IT WAS ALWAYS FACE UP."),
    skill(W, "SPARKS", (2, 2), &[1, 2], 3, &[(Burn, 2)], "STAND DOWNWIND."),
    skill(W, "FLOURISH", (4, 2), &[2], 3, &[(Craft, 12)], "IF YOU ARE GOING TO DO IT, DO IT."),
    skill(W, "KEEN EYE", (0, 3), &[3], 2, &[(Find, 2), (Lesson, 5)], "IT WAS UNDER THE OTHER ONE."),
    skill(W, "BLAZE", (2, 3), &[4], 1, &[(Blaze, 1)], "FILL IT TO THE TOP."),
    skill(W, "SOMETHING LEFT", (4, 3), &[5, 4], 2, &[(Leftover, 15)], "NEVER THE LAST OF IT."),
    skill(W, "WARM COAT", (1, 4), &[6, 7], 3, &[(Life, 5), (Mending, 2)], "SOMEBODY SEWED YOUR NAME IN IT."),
    skill(W, "BONFIRE", (3, 4), &[7, 8], 1, &[(Pyre, 1)], "ONE GOES UP. THEN THEY ALL WANT TO."),
    skill(W, "SHOWMAN", (4, 4), &[8], 3, &[(Ready, 8), (Spirit, 3)], "THEY CAME ALL THIS WAY."),
    last(W, "NIGHT WATCH", (1, 5), &[9], 13, &[(Beacon, 12), (Halo, 1), (Lastlight, 1)], "TWELVE O'CLOCK, AND ALL IS NOT WELL."),
    last(W, "GRAND FINALE", (4, 5), &[10, 11], 12, &[(Leftover, 25), (Craft, 25)], "AND FOR MY LAST."),
];

/// Where a branch's skills begin in [`SKILLS`].
pub fn first(branch: Branch) -> usize {
    branch as usize * PER_BRANCH
}

/// Whether `skill` could be learned with these ranks (as many as [`SKILLS`]).
pub fn open(ranks: &[u8], skill: usize) -> bool {
    let Some(facts) = SKILLS.get(skill) else { return false };
    let rank = |place: u8| ranks.get(first(facts.branch) + usize::from(place)).copied().unwrap_or(0);
    ranks.get(skill).copied().unwrap_or(0) < facts.ranks
        && (facts.needs.is_empty() || facts.needs.iter().any(|n| rank(*n) > 0))
        && facts.bars.is_none_or(|other| rank(other) == 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_skill_can_be_reached_and_the_last_two_shut_each_other() {
        for branch in Branch::ALL {
            let mut ranks = vec![0u8; SKILLS.len()];
            for _ in 0..200 {
                if let Some(i) = (first(branch)..first(branch) + PER_BRANCH).find(|i| open(&ranks, *i)) {
                    ranks[i] += 1;
                }
            }
            let taken = (0..PER_BRANCH).filter(|i| ranks[first(branch) + i] > 0).count();
            assert_eq!(taken, PER_BRANCH - 1, "{}", branch.name());
            for i in 0..PER_BRANCH {
                assert_eq!(SKILLS[first(branch) + i].branch, branch);
            }
        }
    }
}
