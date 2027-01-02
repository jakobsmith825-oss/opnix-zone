//! What there is to work toward: stations that are built in the hideout for cash, and challenges that pay with
//! cash, bags, and guns nobody else has.

use crate::{
    city::Kind,
    items::{DRAGON, GOODBYE, LAST_WORD, MERCY, MIDAS, Rarity, STORMCALLER, gun},
};
use oz_arcade::prelude::*;

pub const MANY_STATIONS: usize = 6;
/// How far each of them can be built.
pub const TOP_STAGE: u8 = 3;

/// Something one builds at home. (New ones go to the end: saves know them by their number.)
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Station {
    Tools,
    Clinic,
    Armory,
    Scanner,
    Gym,
    Market,
}

impl Station {
    pub const ALL: [Station; MANY_STATIONS] = [Station::Tools, Station::Clinic, Station::Armory, Station::Scanner, Station::Gym, Station::Market];

    pub fn name(self) -> &'static str {
        ["TOOL SHOP", "CLINIC", "ARMORY", "POLICE SCANNER", "GYM", "BLACK MARKET"][self as usize]
    }
    /// What it is for, whatever its level.
    pub fn about(self) -> &'static str {
        match self {
            Station::Tools => "GUNS AND PARTS OUT OF BAGS LAST LONGER.",
            Station::Clinic => "YOU SET OUT WITH MORE MEDICINE.",
            Station::Armory => "YOU SET OUT WITH MORE MAGAZINES.",
            Station::Scanner => "ENEMIES NEAR YOU SHOW ON THE SMALL MAP.",
            Station::Gym => "MORE XP FOR EVERYTHING YOU DO.",
            Station::Market => "THE SHOP SELLS FOR LESS.",
        }
    }
    /// What it does at this level, in words.
    pub fn does(self, stage: u8) -> String {
        let n = stage as usize;
        if stage == 0 {
            return "NOT BUILT YET".into();
        }
        match self {
            Station::Tools => format!("{:.0}% OF EXTRACTS WEAR NOTHING OUT", self.worth(stage) * 100.0),
            Station::Clinic => ["", "+1 SMALL MEDKIT", "+1 SMALL MEDKIT, +1 SMALL CURE", "+1 SMALL MEDKIT, +1 SMALL CURE, +1 BIG MEDKIT"][n.min(3)].into(),
            Station::Armory => format!("+{stage} {} FOR EVERY GUN", if stage == 1 { "MAGAZINE" } else { "MAGAZINES" }),
            Station::Scanner => format!("SEES ENEMIES {:.0} M AROUND YOU", self.worth(stage)),
            Station::Gym => format!("+{:.0}% XP", self.worth(stage) * 100.0),
            Station::Market => format!("EVERYTHING COSTS {:.0}% LESS", self.worth(stage) * 100.0),
        }
    }
    /// The same as a number: a share, or metres, or how many.
    pub fn worth(self, stage: u8) -> f32 {
        let by_stage: [f32; TOP_STAGE as usize + 1] = match self {
            Station::Tools => [0.0, 0.15, 0.30, 0.50],
            Station::Clinic | Station::Armory => [0.0, 1.0, 2.0, 3.0],
            Station::Scanner => [0.0, 12.0, 20.0, 30.0],
            Station::Gym => [0.0, 0.08, 0.16, 0.25],
            Station::Market => [0.0, 0.10, 0.20, 0.35],
        };
        by_stage[stage.min(TOP_STAGE) as usize]
    }
    /// What the next level costs, for who has this one. None: there is none.
    pub fn costs(self, stage: u8) -> Option<u32> {
        let prices: [u32; TOP_STAGE as usize] = match self {
            Station::Tools => [900, 2_800, 8_000],
            Station::Clinic => [500, 1_800, 5_000],
            Station::Armory => [600, 2_000, 6_000],
            Station::Scanner => [1_000, 3_000, 7_000],
            Station::Gym => [700, 2_200, 6_000],
            Station::Market => [1_500, 4_000, 10_000],
        };
        prices.get(stage as usize).copied()
    }
}

/// What is counted. (New ones go to the end: saves know them by their number.)
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Count {
    Kills,
    Sidearm,
    Shotgun,
    Marksman,
    Dead,
    Nests,
    Bosses,
    Vaults,
    Looters,
    Jobs,
    Homes,
    /// The deepest district: the only one that is not added up.
    Deepest,
}
pub const MANY_COUNTS: usize = 12;

/// How much of each there was.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Tally(pub [u32; MANY_COUNTS]);

impl Tally {
    pub fn get(&self, what: Count) -> u32 {
        self.0[what as usize]
    }
    pub fn add(&mut self, what: Count, n: u32) {
        let all = &mut self.0[what as usize];
        *all = if what == Count::Deepest { (*all).max(n) } else { all.saturating_add(n) };
    }
    pub fn with(mut self, more: &Tally) -> Self {
        GOALS.iter().for_each(|g| self.add(g.count, more.get(g.count)));
        self
    }
    /// Somebody of this kind was brought down with this gun.
    pub fn kill(&mut self, kind: Option<Kind>, with: u8) {
        use crate::items::Kind as Sort;
        self.add(Count::Kills, 1);
        match gun(with).kind {
            Sort::Sidearms => self.add(Count::Sidearm, 1),
            Sort::Shotguns => self.add(Count::Shotgun, 1),
            Sort::Marksman => self.add(Count::Marksman, 1),
            _ => {}
        }
        match kind {
            Some(Kind::Looter) => self.add(Count::Looters, 1),
            Some(k) if k.is_dead() && k != Kind::Nest => self.add(Count::Dead, 1),
            _ => {}
        }
    }
}

/// What one gets for it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Prize {
    Cash(u32),
    Bag(Rarity),
    /// One of its own kind, for good.
    Gun(u8),
}
impl Prize {
    pub fn name(self) -> String {
        match self {
            Prize::Cash(dollars) => format!("${dollars}"),
            Prize::Bag(rarity) => format!("{} STASH BAG", rarity.name()),
            Prize::Gun(n) => format!("{}, A SPECIAL GUN", gun(n).name),
        }
    }
    pub fn color(self) -> Vec3 {
        match self {
            Prize::Cash(_) => crate::pages::MONEY,
            Prize::Bag(rarity) => rarity.color(),
            Prize::Gun(n) => crate::items::Arm::own(n).color(),
        }
    }
}

/// A challenge, in steps: each needs so many in all, and pays for itself.
pub struct Goal {
    pub name: &'static str,
    pub about: &'static str,
    pub count: Count,
    pub steps: &'static [(u32, Prize)],
}

use Prize::{Bag, Cash, Gun};
pub const GOALS: [Goal; MANY_COUNTS] = [
    Goal { name: "BODY COUNT", about: "BRING DOWN ANYBODY WHO IS NOT A CITIZEN", count: Count::Kills, steps: &[(40, Gun(MERCY)), (250, Bag(Rarity::Legendary)), (1_000, Bag(Rarity::Exotic))] },
    Goal { name: "QUICK DRAW", about: "BRING THEM DOWN WITH A SIDEARM", count: Count::Sidearm, steps: &[(10, Cash(500)), (40, Gun(LAST_WORD)), (200, Bag(Rarity::Exotic))] },
    Goal { name: "POINT BLANK", about: "BRING THEM DOWN WITH A SHOTGUN", count: Count::Shotgun, steps: &[(15, Cash(600)), (60, Gun(DRAGON)), (250, Bag(Rarity::Exotic))] },
    Goal { name: "ONE SHOT", about: "BRING THEM DOWN WITH A MARKSMAN RIFLE", count: Count::Marksman, steps: &[(15, Cash(800)), (60, Gun(GOODBYE)), (250, Bag(Rarity::Exotic))] },
    Goal { name: "EXTERMINATOR", about: "PUT THE DEAD BACK TO SLEEP", count: Count::Dead, steps: &[(40, Cash(500)), (200, Bag(Rarity::Legendary)), (800, Bag(Rarity::Exotic))] },
    Goal { name: "NEST BURNER", about: "DESTROY NESTS. IN A TEAM ALL OF YOU GET IT", count: Count::Nests, steps: &[(3, Bag(Rarity::Rare)), (12, Bag(Rarity::Legendary)), (40, Bag(Rarity::Exotic))] },
    Goal { name: "GIANT SLAYER", about: "BRING DOWN GANG BOSSES. IN A TEAM ALL OF YOU GET IT", count: Count::Bosses, steps: &[(1, Cash(1_000)), (5, Gun(STORMCALLER)), (20, Bag(Rarity::Exotic))] },
    Goal { name: "INSIDE JOB", about: "DRILL THE VAULT OPEN", count: Count::Vaults, steps: &[(1, Cash(1_000)), (5, Bag(Rarity::Legendary)), (15, Bag(Rarity::Exotic))] },
    Goal { name: "FINDERS KEEPERS", about: "BRING DOWN RIVAL LOOTERS", count: Count::Looters, steps: &[(8, Cash(600)), (35, Gun(MIDAS)), (150, Bag(Rarity::Exotic))] },
    Goal { name: "WORKING LATE", about: "DO THE JOB OF A DISTRICT", count: Count::Jobs, steps: &[(3, Cash(600)), (15, Bag(Rarity::Legendary)), (50, Bag(Rarity::Exotic))] },
    Goal { name: "HOME SAFE", about: "GET OUT OF THE CITY ALIVE", count: Count::Homes, steps: &[(3, Cash(500)), (12, Bag(Rarity::Legendary)), (40, Bag(Rarity::Exotic))] },
    Goal { name: "DEEP END", about: "REACH DISTRICTS FURTHER IN", count: Count::Deepest, steps: &[(3, Cash(800)), (6, Bag(Rarity::Legendary)), (10, Bag(Rarity::Exotic))] },
];

/// A step of a challenge: which, and which of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Step(pub u8, pub u8);
impl Step {
    pub fn goal(self) -> &'static Goal {
        &GOALS[self.0 as usize % GOALS.len()]
    }
    pub fn prize(self) -> Prize {
        let steps = self.goal().steps;
        steps[(self.1 as usize).min(steps.len() - 1)].1
    }
}

/// All steps that were reached between these two.
pub fn reached(before: &Tally, now: &Tally) -> Vec<Step> {
    let all = GOALS.iter().enumerate().flat_map(|(g, goal)| goal.steps.iter().enumerate().map(move |(s, step)| (g, goal.count, s, step.0)));
    all.filter(|(_, count, _, needs)| before.get(*count) < *needs && now.get(*count) >= *needs).map(|(g, _, s, _)| Step(g as u8, s as u8)).collect()
}

impl Goal {
    /// The next step for who has this many, by its place.
    pub fn next(&self, tally: &Tally) -> Option<usize> {
        self.steps.iter().position(|(needs, _)| tally.get(self.count) < *needs)
    }
    /// How far it is, in few words, and as a share.
    pub fn stands(&self, tally: &Tally) -> (String, f32) {
        let has = tally.get(self.count);
        match self.next(tally) {
            Some(i) => (format!("{has} OF {}", self.steps[i].0), has as f32 / self.steps[i].0 as f32),
            None => ("DONE".into(), 1.0),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::items::{FOUND, GUNS, SHOTGUN, SMG};

    #[test]
    fn every_special_gun_is_the_prize_of_one_challenge() {
        let prizes: Vec<u8> = GOALS.iter().flat_map(|g| g.steps).filter_map(|s| if let Gun(n) = s.1 { Some(n) } else { None }).collect();
        for n in FOUND..GUNS.len() as u8 {
            assert!(gun(n).power.is_some() && prizes.iter().filter(|p| **p == n).count() == 1, "{}", gun(n).name);
        }
        assert!(prizes.iter().all(|n| *n >= FOUND));
        for (i, goal) in GOALS.iter().enumerate() {
            assert!(goal.count as usize == i && goal.steps.windows(2).all(|two| two[0].0 < two[1].0), "{}", goal.name);
        }
    }

    #[test]
    fn a_step_is_reached_once() {
        let mut had = Tally::default();
        let mut steps = Vec::new();
        for _ in 0..70 {
            let mut now = had;
            now.kill(Some(Kind::Looter), SHOTGUN);
            steps.extend(reached(&had, &now));
            had = now;
        }
        let of = |count: Count| steps.iter().filter(|s| s.goal().count == count).count();
        assert_eq!((of(Count::Kills), of(Count::Shotgun), of(Count::Looters), of(Count::Sidearm)), (1, 2, 2, 0));
        // The deepest district is not added up.
        let (mut a, mut b) = (Tally::default(), Tally::default());
        a.add(Count::Deepest, 4);
        b.add(Count::Deepest, 3);
        b.kill(Some(Kind::Zombie), SMG);
        let all = a.with(&b);
        assert_eq!((all.get(Count::Deepest), all.get(Count::Kills), all.get(Count::Dead)), (4, 1, 1));
    }

    #[test]
    fn each_level_of_a_station_is_better_and_dearer() {
        for s in Station::ALL {
            assert!((0..TOP_STAGE).all(|n| s.worth(n) < s.worth(n + 1) && s.does(n) != s.does(n + 1)), "{s:?}");
            assert!(s.costs(0) < s.costs(1) && s.costs(1) < s.costs(2) && s.costs(TOP_STAGE).is_none());
        }
    }
}
