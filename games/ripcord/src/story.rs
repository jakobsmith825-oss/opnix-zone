//! The story: Whirl City decides everything with tops, and OVERWIND is buying the dishes. A dozen
//! chapters, each told by somebody of the town, each ending with something done in it.

use crate::{
    city::{self, CITY, Shop},
    folk::{CORPOS, FOLK, LAST},
    purse::{self, PACKS},
};
use bevy::prelude::*;
use oz_arcade::prelude::Profile;

/// What a chapter waits for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Goal {
    /// This many battles won since it began.
    Wins(i64),
    Cups(i64),
    Rank(usize),
    Beat(u8),
    /// Hidden courts found.
    Courts(i64),
    /// Won in hidden courts, since it began.
    AlleyWins(i64),
    Badges(usize),
    Giants(i64),
    Never,
}

pub struct Chapter {
    pub name: &'static str,
    /// Who tells it.
    pub who: u8,
    pub told: &'static [&'static str],
    /// What to do, in a few words.
    pub todo: &'static str,
    pub goal: Goal,
    pub coins: i64,
    pub pack: Option<usize>,
}

const COGSWORTH: u8 = 0;
const OLD_DUTCH: u8 = 5;
const BRICKS: u8 = 6;
const GRETA: u8 = 7;
const HOLLOW: u8 = 44;
const MAMA_RATCHET: u8 = LAST + 2;
const WHISPER: u8 = LAST + 5;
const CHAIRWOMAN: u8 = (FOLK - CORPOS) as u8 + 4;
const KLINE: u8 = CHAIRWOMAN + 1;
const COLLECTOR: u8 = CHAIRWOMAN + 2;

pub static CHAPTERS: [Chapter; 13] = [
    Chapter { name: "OFF THE LAST TRAM", who: COGSWORTH, told: &["THAT WAS THE LAST TRAM. THERE IS NO NEXT ONE, SO WELCOME.", "NOBODY SIGNS PAPERS IN WHIRL CITY. RENT, QUARRELS, WEDDINGS: TWO TOPS GO INTO A DISH, AND WHAT THE LAST ONE SPINNING SAYS IS SO.", "YOU HAVE A TOP. GOOD. WIN WITH IT ONCE, AND SOMEBODY WILL ASK YOUR NAME."], todo: "WIN A BATTLE. THE YARD IS FULL OF BEGINNERS", goal: Goal::Wins(1), coins: 60, pack: Some(0) },
    Chapter { name: "WHERE THE TOWN TALKS", who: OLD_DUTCH, told: &["I SAW THAT. CLUMSY, BUT IT STOOD UP LAST, AND THAT IS ALL A DISH ASKS.", "GO AND DRINK SOMETHING AT THE WARM CUP. HOT HANDS PULL BETTER, AND EVERYTHING THAT HAPPENS HERE IS TOLD THERE FIRST."], todo: "HAVE A DRINK AT THE WARM CUP", goal: Goal::Cups(1), coins: 60, pack: None },
    Chapter { name: "A NAME", who: BRICKS, told: &["GRETA DOES NOT PLAY NOBODIES. SHE HAS NOTHING AGAINST THEM. SHE JUST CANNOT SEE THEM.", "PEOPLE LOOK AT WHO YOU BEAT. BEAT SOMEBODY, AND THE NEXT ONE UP LOOKS AT YOU. THAT IS ALL A NAME IS."], todo: "BECOME A NEW FACE: WIN REPUTATION", goal: Goal::Rank(1), coins: 100, pack: Some(0) },
    Chapter { name: "THE YARD", who: GRETA, told: &["SO YOU ARE THE ONE FROM THE TRAM.", "SIX OF US HOLD A BADGE. SIX QUARTERS, SIX DISHES. PEOPLE THINK IT IS FOR SHOW.", "BEAT FOUR OF MINE, THEN COME AND PUSH. THE BADGE IS HEAVIER THAN IT LOOKS."], todo: "BEAT GRANITE GRETA IN THE YARD", goal: Goal::Beat(GRETA), coins: 200, pack: Some(1) },
    Chapter { name: "THE TAPE MEASURE", who: GRETA, told: &["KEEP THE BADGE. THIS MORNING A LETTER CAME: OVERWIND BOUGHT THE GROUND UNDER MY DISH.", "BOUGHT! IN A TOWN WITH NO PAPERS! THE GLASS TOWER WENT UP LAST YEAR, AND NOW THEIR SURVEYOR WALKS ABOUT THE WEST GREEN WITH A TAPE.", "THEY PLAY TOO. THEY THINK IT MAKES IT LEGAL. SO GO AND MAKE IT ILLEGAL."], todo: "BEAT SURVEYOR KLINE ON THE WEST GREEN", goal: Goal::Beat(KLINE), coins: 300, pack: None },
    Chapter { name: "NOT ON THEIR MAP", who: MAMA_RATCHET, told: &["CLOSE THE DOOR, CHILD. OH. THERE IS NO DOOR. THAT IS HOW YOU KNOW IT IS A GOOD PLACE.", "THEY CAN ONLY BUY WHAT IS ON A MAP. BEHIND THE HOUSES THERE ARE DISHES NOBODY EVER DREW. LOOK FOR THE NARROW GAPS AND THE GREEN LAMPS.", "WE PLAY ROUGH HERE. LOSE, AND IT COSTS YOU. WIN, AND THE WHOLE TOWN KNOWS BY MORNING."], todo: "WIN 2 BATTLES IN HIDDEN COURTS", goal: Goal::AlleyWins(2), coins: 250, pack: Some(1) },
    Chapter { name: "WHAT THE BADGES HOLD", who: OLD_DUTCH, told: &["SIT. I AM OLD ENOUGH TO TELL THIS ONLY ONCE.", "BEFORE THE TOWN THERE WAS A TOP. ONE. BIGGER THAN A HOUSE. IT SPUN SO LONG THAT THE STREETS GREW ROUND IT, WHICH IS WHY NONE OF THEM IS STRAIGHT.", "THEN IT LAY DOWN AND SLEPT. THE SIX BADGES ARE THE PINS THAT KEEP IT ASLEEP. SPREAD THEM OUT, AND IT DREAMS. SOMEBODY SHOULD HOLD THEM WHO CANNOT BE BOUGHT."], todo: "HOLD THREE BADGES", goal: Goal::Badges(3), coins: 400, pack: Some(2) },
    Chapter { name: "THE COLLECTOR", who: WHISPER, told: &["PSST. YOU DID NOT HEAR THIS FROM A WALL.", "OVERWIND SENDS THE COLLECTOR ROUND TO THE OTHER THREE. MONEY FIRST. THEN THE OTHER THING.", "THEY WAIT ON THE EAST GREEN WITH A CASE FULL OF OTHER PEOPLES PARTS. BEATING THAT ONE PAYS LIKE A WEEK OF RENT."], todo: "BEAT THE COLLECTOR ON THE NORTH-EAST GREEN", goal: Goal::Beat(COLLECTOR), coins: 600, pack: None },
    Chapter { name: "IT TURNS OVER", who: HOLLOW, told: &["DID YOU FEEL THAT? THE CUPS WALKED OFF MY TABLE.", "THEIR TOWER HAS FORTY FLOORS UP AND SIXTY DOWN. THEY ARE DIGGING FOR IT. A TOP THAT NEVER STOPS: THINK WHAT THAT WOULD LIGHT.", "IT IS WAKING UP UNDER THE PLAZA. NOBODY CAN HOLD IT ALONE. TAKE FRIENDS, OR WHOEVER IS THERE, AND PUT IT BACK TO SLEEP."], todo: "BEAT THE BIG ONE ON THE PLAZA", goal: Goal::Giants(1), coins: 700, pack: Some(2) },
    Chapter { name: "ALL SIX", who: GRETA, told: &["YOU PUT IT DOWN. I SAW THE WINDOWS STOP SHAKING.", "IT WILL NOT STAY DOWN WITH THE PINS IN THREE DIFFERENT POCKETS. GET THE REST. THEY WILL NOT GIVE THEM TO YOU. THEY ARE CHAMPIONS, AND SO SHOULD YOU BE."], todo: "HOLD ALL SIX BADGES", goal: Goal::Badges(6), coins: 1200, pack: Some(3) },
    Chapter { name: "THE FORTIETH FLOOR", who: WHISPER, told: &["THE LIFT IN THE GLASS TOWER CAME DOWN BY ITSELF. SHE IS STANDING BEFORE THE DOOR. THE CHAIRWOMAN.", "NOBODY HAS SEEN HER PLAY. NOBODY WHO SAW IT LIKES TO SAY SO.", "SHE OFFERS YOU THE WHOLE TOWN FOR THE SIX. HAVE A GOOD ANSWER READY. A SPINNING ONE."], todo: "BEAT THE CHAIRWOMAN BEFORE HER TOWER", goal: Goal::Beat(CHAIRWOMAN), coins: 3000, pack: Some(3) },
    Chapter { name: "THE LAST CORD", who: LAST, told: &["SHE TOLD YOU WHO SOLD HER THE FIRST DISH. I CAN SEE IT IN YOUR FACE.", "IT WAS ME. NINETEEN YEARS NOBODY HAS BEATEN ME. DO YOU KNOW HOW QUIET THAT IS? I WANTED SOMETHING TO WAKE UP.", "YOU WOKE UP. SO COME HERE, AND TAKE IT AWAY FROM ME."], todo: "BEAT THE CORDMASTER ON THE PLAZA", goal: Goal::Beat(LAST), coins: 5000, pack: Some(4) },
    Chapter { name: "THE TOWN PLAYS ON", who: COGSWORTH, told: &["THERE IS A TRAM AGAIN, DID YOU HEAR? THE FIRST ONE BROUGHT ELEVEN PEOPLE. ALL OF THEM HAVE A TOP. ALL OF THEM ASKED FOR YOU.", "THE GLASS TOWER IS A LAUNDRY NOW. THE DISHES BELONG TO WHOEVER STANDS NEXT TO THEM. AND UNDER THE PLAZA SOMETHING SNORES.", "EVERYBODY LEARNED FROM LOSING TO YOU. GO ROUND ONCE MORE. YOU WILL SEE."], todo: "THE TOWN IS YOURS. FIND EVERY PART THERE IS", goal: Goal::Never, coins: 0, pack: None },
];

pub fn now(p: &Profile) -> usize {
    (p.get("chapter").max(0) as usize).min(CHAPTERS.len() - 1)
}
/// How far its goal is: done, of how many.
pub fn along(p: &Profile) -> (i64, i64) {
    let since = |id: &str| p.get(id) - p.get("mark");
    match CHAPTERS[now(p)].goal {
        Goal::Wins(n) => (since("wins"), n),
        Goal::Cups(n) => (p.get("cups"), n),
        Goal::Rank(n) => (if purse::rank(p) >= n { 1 } else { 0 }, 1),
        Goal::Beat(who) => (purse::beaten(p, who).min(1), 1),
        Goal::Courts(n) => ((0..crate::folk::ALLEYS).filter(|k| purse::court(p, *k)).count() as i64, n),
        Goal::AlleyWins(n) => (since("alleys"), n),
        Goal::Badges(n) => (purse::badges(p) as i64, n as i64),
        Goal::Giants(n) => (p.get("giants"), n),
        Goal::Never => (0, 1),
    }
}

/// Where to go for it.
pub fn place(p: &Profile) -> Option<Vec2> {
    let here = match CHAPTERS[now(p)].goal {
        Goal::Wins(_) | Goal::Rank(_) => CITY.dishes[1],
        Goal::Cups(_) => CITY.shops.iter().find(|s| s.kind == Shop::Cafe)?.door,
        Goal::Beat(who) => city::home(who),
        // (Which one is for the player to find out. The next they know of, or none.)
        Goal::Courts(_) | Goal::AlleyWins(_) => CITY.dishes[city::HIDDEN + (0..crate::folk::ALLEYS).find(|k| purse::court(p, *k))?],
        Goal::Badges(_) => CITY.dishes[(0..crate::folk::DISTRICTS).find(|d| !purse::has_badge(p, *d))? + 1],
        Goal::Giants(_) => CITY.dishes[0],
        Goal::Never => return None,
    };
    Some(here)
}

/// Turns the page if the goal is reached: whether there is something new to be told.
pub fn turn(p: &mut Profile) -> bool {
    if !purse::begun(p) {
        return false;
    }
    let n = now(p);
    if p.get("chapter_told") == 0 {
        return true;
    }
    let (have, need) = along(p);
    if have < need {
        return false;
    }
    let c = &CHAPTERS[n];
    purse::earn(p, c.coins);
    if let Some(k) = c.pack {
        p.set(&format!("pack{k}"), purse::free_packs(p, k) + 1);
    }
    p.set("chapter", n as i64 + 1);
    p.set("chapter_told", 0);
    let mark = match CHAPTERS[now(p)].goal {
        Goal::Wins(_) => p.get("wins"),
        Goal::AlleyWins(_) => p.get("alleys"),
        _ => 0,
    };
    p.set("mark", mark);
    true
}

/// What the last chapter paid, in words.
pub fn paid(p: &Profile) -> Option<String> {
    let c = &CHAPTERS[now(p).checked_sub(1)?];
    Some(format!("{} COINS{}", c.coins, c.pack.map_or(String::new(), |k| format!(" AND A {}", PACKS[k].name))))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::folk::{Side, person, side};

    #[test]
    fn it_can_be_told_to_its_end() {
        assert_eq!(person(KLINE).name, "SURVEYOR KLINE");
        assert_eq!((person(COLLECTOR).name, person(CHAIRWOMAN).name, person(WHISPER).name, person(MAMA_RATCHET).name), ("THE COLLECTOR", "THE CHAIRWOMAN", "WHISPER", "MAMA RATCHET"));
        assert!(side(KLINE) == Side::Corpo && side(WHISPER) == Side::Alley && person(HOLLOW).name == "HOLLOW");
        let mut p = Profile::default();
        assert!(!turn(&mut p), "not before there is a top");
        purse::begin(&mut p, 0);
        for n in 0..CHAPTERS.len() {
            assert!(turn(&mut p));
            assert_eq!(now(&p), n);
            p.set("chapter_told", 1);
            assert!(!turn(&mut p), "{} is over before it began", CHAPTERS[n].name);
            match CHAPTERS[n].goal {
                Goal::Wins(k) => p.set("wins", p.get("wins") + k),
                Goal::Cups(k) => p.set("cups", k),
                Goal::Rank(k) => p.set("rep", purse::RANKS[k].1),
                Goal::Beat(k) => p.set(&format!("beat{k}"), 1),
                Goal::Courts(k) => (0..k).for_each(|k| p.set(&format!("court{k}"), 1)),
                Goal::AlleyWins(k) => p.set("alleys", p.get("alleys") + k),
                Goal::Badges(k) => (0..k).for_each(|d| p.set(&format!("beat{}", d * crate::folk::EACH + crate::folk::EACH - 1), 1)),
                Goal::Giants(k) => p.set("giants", k),
                Goal::Never => {}
            }
        }
        assert_eq!(now(&p), CHAPTERS.len() - 1);
    }
}
