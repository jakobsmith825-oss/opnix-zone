//! What stays when one comes home: the stash, what one takes along next time, level and skills.
//! All of it is kept in the [`Profile`].

use crate::items::{Arm, Class, GUNS, Item, Part, Rarity, SMG, What, gun, open};
use oz_arcade::prelude::*;
use oz_core::rng::Rng;

/// So many things fit into the stash at home.
pub const STASH: usize = 60;
pub const TOP_LEVEL: u32 = 40;
/// Two primaries and a sidearm.
pub const SLOTS: usize = 3;
pub const SIDE: usize = 2;
pub const RANKS: u8 = 5;
/// What each rank costs, in points.
pub const COST: [u32; RANKS as usize] = [1, 1, 2, 2, 3];
/// The skill before it in its branch has to be this good first.
const LEADS_ON: u8 = 2;

/// Three branches of three, one leading to the next.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Skill {
    Encumbrance,
    Scavenger,
    Streetwise,
    Stamina,
    Vitality,
    Recovery,
    SteadyAim,
    FastHands,
    LightFeet,
}

impl Skill {
    pub const ALL: [Skill; 9] = [Skill::Encumbrance, Skill::Scavenger, Skill::Streetwise, Skill::Stamina, Skill::Vitality, Skill::Recovery, Skill::SteadyAim, Skill::FastHands, Skill::LightFeet];

    pub fn name(self) -> &'static str {
        ["ENCUMBRANCE", "SCAVENGER", "STREETWISE", "STAMINA", "VITALITY", "RECOVERY", "STEADY AIM", "FAST HANDS", "LIGHT FEET"][self as usize]
    }
    pub fn branch(self) -> &'static str {
        ["PACK", "BODY", "HANDS"][self as usize / 3]
    }
    /// What it is at this rank, in words.
    pub fn about(self, rank: u8) -> String {
        let r = rank as usize;
        match self {
            Skill::Encumbrance => {
                let guns = match rank {
                    0 => "1 PRIMARY",
                    1..=4 => "1 PRIMARY, 1 SIDEARM",
                    _ => "2 PRIMARIES, 1 SIDEARM",
                };
                format!("{guns}, {} STASH BAGS", BAGS[r])
            }
            Skill::Scavenger => format!("SEARCH {}% FASTER, {}% MORE BAGS", 12 * r, 10 * r),
            Skill::Streetwise => format!("{}% MORE XP", 6 * r),
            Skill::Stamina => format!("RUN {}% LONGER", 25 * r),
            Skill::Vitality => format!("{} HEALTH", 100 + 12 * r),
            Skill::Recovery => format!("HEAL {}% FASTER, REST {}% SOONER", 20 * r, 15 * r),
            Skill::SteadyAim => format!("SHOTS STRAY {}% LESS", 9 * r),
            Skill::FastHands => format!("RELOAD {}% FASTER", 8 * r),
            Skill::LightFeet => format!("HEARD FROM {}% LESS FAR, {}% FASTER", 12 * r, 2 * r),
        }
    }
    /// What has to come first.
    pub fn after(self) -> Option<Skill> {
        let n = self as usize;
        (!n.is_multiple_of(3)).then(|| Self::ALL[n - 1])
    }
}

/// By rank of encumbrance: how many stash bags one can carry.
const BAGS: [usize; RANKS as usize + 1] = [2, 3, 4, 5, 6, 8];

/// What all skills come to.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Perks {
    pub bags: usize,
    pub sidearm: bool,
    pub second: bool,
    pub search: f32,
    /// How many more bags are found, as a share.
    pub luck: f32,
    pub xp: f32,
    pub breath: f32,
    pub health: f32,
    pub heal: f32,
    pub rest: f32,
    pub spread: f32,
    pub reload: f32,
    pub loud: f32,
    pub pace: f32,
}

impl Perks {
    pub fn of(skills: &[u8; 9]) -> Self {
        let r = |s: Skill| skills[s as usize].min(RANKS) as f32;
        let pack = skills[Skill::Encumbrance as usize].min(RANKS);
        Self {
            bags: BAGS[pack as usize],
            sidearm: pack >= 1,
            second: pack >= RANKS,
            search: 1.0 + 0.12 * r(Skill::Scavenger),
            luck: 1.0 + 0.10 * r(Skill::Scavenger),
            xp: 1.0 + 0.06 * r(Skill::Streetwise),
            breath: 1.0 + 0.25 * r(Skill::Stamina),
            health: 100.0 + 12.0 * r(Skill::Vitality),
            heal: 1.0 + 0.20 * r(Skill::Recovery),
            rest: 1.0 + 0.15 * r(Skill::Recovery),
            spread: 1.0 - 0.09 * r(Skill::SteadyAim),
            reload: 1.0 - 0.08 * r(Skill::FastHands),
            loud: 1.0 - 0.12 * r(Skill::LightFeet),
            pace: 1.0 + 0.02 * r(Skill::LightFeet),
        }
    }
}

/// What is in a slot: one of the plain guns everybody has, or something from the stash by its place.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pick {
    Plain(u8),
    Stash(usize),
}

#[derive(Resource, Clone, Debug, PartialEq)]
pub struct Kit {
    pub xp: u32,
    pub level: u32,
    pub skills: [u8; 9],
    pub stash: Vec<Option<Item>>,
    pub slots: [Option<Pick>; SLOTS],
    /// By slot and part: places in the stash.
    pub parts: [[Option<usize>; 4]; SLOTS],
    /// Unopened bags at home, by rarity.
    pub bags: [u32; 5],
    /// What the last bag held, to be looked at.
    pub fresh: Vec<Item>,
    /// How many were opened since the game began, and of which kind the last was.
    pub openings: (u32, usize),
    pub rng: Rng2,
}

/// (So that a kit can be compared.)
#[derive(Clone, Debug)]
pub struct Rng2(pub Rng);
impl PartialEq for Rng2 {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

impl Default for Kit {
    fn default() -> Self {
        // (Two bags to begin with: the first thing one does is to open one.)
        Self { xp: 0, level: 1, skills: [0; 9], stash: vec![None; STASH], slots: [Some(Pick::Plain(SMG)), None, None], parts: default(), bags: [2, 0, 0, 0, 0], fresh: Vec::new(), openings: (0, 0), rng: Rng2(Rng::new(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |d| d.as_nanos() as u64))) }
    }
}

/// XP from one level to the next.
pub fn need(level: u32) -> u32 {
    250 + 110 * (level - 1)
}

/// The bag one gets for a level: a better one each fifth, and the best at every tenth.
pub fn reward(level: u32) -> Rarity {
    match level {
        n if n.is_multiple_of(10) => Rarity::Legendary,
        n if n.is_multiple_of(5) => Rarity::Rare,
        n if n > 12 => Rarity::Uncommon,
        _ => Rarity::Common,
    }
}

/// How a trip into the city ended for the things one had along.
pub struct Haul {
    pub alive: bool,
    /// Seconds each slot was carried.
    pub seconds: f32,
    pub bags: Vec<Rarity>,
    pub xp: u32,
}

/// What came of it, for the page after.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Outcome {
    /// New levels, each with its bag.
    pub levels: Vec<(u32, Rarity)>,
    pub lost: Vec<Item>,
    pub worn: Vec<Item>,
}

impl Kit {
    pub fn perks(&self) -> Perks {
        Perks::of(&self.skills)
    }
    /// Plain guns everybody of this level has.
    pub fn plain(&self, class: Class) -> impl Iterator<Item = u8> {
        let level = self.level;
        (0..GUNS.len() as u8).filter(move |n| gun(*n).class == class && gun(*n).given_at.is_some_and(|at| at <= level))
    }
    pub fn class(slot: usize) -> Class {
        if slot == SIDE { Class::Sidearm } else { Class::Primary }
    }
    /// Whether one can carry anything there yet.
    pub fn opens(&self, slot: usize) -> bool {
        let perks = self.perks();
        [true, perks.second, perks.sidearm][slot]
    }
    pub fn item(&self, place: usize) -> Option<Item> {
        self.stash.get(place).copied().flatten()
    }
    pub fn worn_at(&self, place: usize) -> Option<usize> {
        (0..SLOTS).find(|s| self.slots[*s] == Some(Pick::Stash(place)) || self.parts[*s].contains(&Some(place)))
    }
    pub fn arm(&self, slot: usize) -> Option<Arm> {
        let (gun, rarity) = match self.slots[slot].filter(|_| self.opens(slot))? {
            Pick::Plain(n) => (n, Rarity::Common),
            Pick::Stash(place) => match self.item(place)? {
                Item { what: What::Gun(n), rarity, .. } => (n, rarity),
                _ => return None,
            },
        };
        Some(Arm { gun, rarity, parts: std::array::from_fn(|i| self.parts[slot][i].and_then(|place| self.item(place)).map(|item| item.rarity)) })
    }
    /// Until something in this slot falls apart. None: never.
    pub fn left(&self, slot: usize) -> Option<i32> {
        match self.slots[slot]? {
            Pick::Plain(_) => None,
            Pick::Stash(place) => self.item(place).map(|item| item.left),
        }
    }

    /// Everything that could go there, and nothing at all where that is allowed.
    pub fn choices(&self, slot: usize) -> Vec<Option<Pick>> {
        let class = Self::class(slot);
        let mut all: Vec<Option<Pick>> = if slot == 0 { Vec::new() } else { vec![None] };
        all.extend(self.plain(class).map(|n| Some(Pick::Plain(n))));
        let fits = |place: &usize| matches!(self.item(*place), Some(Item { what: What::Gun(n), .. }) if gun(n).class == class);
        all.extend((0..STASH).filter(fits).filter(|place| self.worn_at(*place).is_none_or(|s| s == slot)).map(|place| Some(Pick::Stash(place))));
        all
    }
    pub fn part_choices(&self, slot: usize, part: Part) -> Vec<Option<usize>> {
        let fits = |place: &usize| self.item(*place).is_some_and(|item| item.what == What::Part(part)) && self.worn_at(*place).is_none_or(|s| s == slot);
        std::iter::once(None).chain((0..STASH).filter(fits).map(Some)).collect()
    }
    pub fn turn(&mut self, slot: usize, by: i32) {
        let all = self.choices(slot);
        let at = all.iter().position(|c| *c == self.slots[slot]).unwrap_or(0) as i32;
        self.slots[slot] = all[(at + by).rem_euclid(all.len() as i32) as usize];
    }
    pub fn turn_part(&mut self, slot: usize, part: Part, by: i32) {
        let all = self.part_choices(slot, part);
        let at = all.iter().position(|c| *c == self.parts[slot][part as usize]).unwrap_or(0) as i32;
        self.parts[slot][part as usize] = all[(at + by).rem_euclid(all.len() as i32) as usize];
    }
    /// Puts something from the stash where it belongs: a gun in its slot, a part on the first gun
    /// without one. Or takes it off again.
    pub fn wear(&mut self, place: usize) -> bool {
        let Some(item) = self.item(place) else { return false };
        if self.worn_at(place).is_some() {
            self.take_off(place);
            return true;
        }
        match item.what {
            What::Gun(n) => {
                let slots: &[usize] = if gun(n).class == Class::Sidearm { &[SIDE] } else { &[0, 1] };
                let open: Vec<usize> = slots.iter().copied().filter(|s| self.opens(*s)).collect();
                let plain = |s: &&usize| !matches!(self.slots[**s], Some(Pick::Stash(_)));
                let Some(slot) = open.iter().find(plain).or(open.first()).copied() else { return false };
                self.slots[slot] = Some(Pick::Stash(place));
            }
            What::Part(part) => {
                let armed: Vec<usize> = (0..SLOTS).filter(|s| self.arm(*s).is_some()).collect();
                let bare = |s: &&usize| self.parts[**s][part as usize].is_none();
                let Some(slot) = armed.iter().find(bare).or(armed.first()).copied() else { return false };
                self.parts[slot][part as usize] = Some(place);
            }
        }
        true
    }
    fn take_off(&mut self, place: usize) {
        for slot in 0..SLOTS {
            if self.slots[slot] == Some(Pick::Stash(place)) {
                self.slots[slot] = if slot == 0 { Some(Pick::Plain(SMG)) } else { None };
            }
            self.parts[slot].iter_mut().filter(|part| **part == Some(place)).for_each(|part| *part = None);
        }
    }
    pub fn throw_away(&mut self, place: usize) {
        self.take_off(place);
        self.stash[place] = None;
    }

    pub fn room(&self) -> usize {
        self.stash.iter().filter(|item| item.is_none()).count()
    }
    /// Opens a bag at home. None: there is none, or no room for what is in it.
    pub fn open(&mut self, bag: Rarity) -> Option<&[Item]> {
        const MOST_IN_ONE: usize = 3;
        if self.bags[bag as usize] == 0 || self.room() < MOST_IN_ONE {
            return None;
        }
        self.bags[bag as usize] -= 1;
        self.openings = (self.openings.0 + 1, bag as usize);
        self.fresh = open(bag, &mut self.rng.0);
        for item in self.fresh.clone() {
            if let Some(free) = self.stash.iter_mut().find(|place| place.is_none()) {
                *free = Some(item);
            }
        }
        Some(&self.fresh)
    }

    /// One for each level.
    pub fn points(&self) -> u32 {
        let spent: u32 = self.skills.iter().map(|rank| COST[..*rank as usize].iter().sum::<u32>()).sum();
        self.level.saturating_sub(spent)
    }
    pub fn may_learn(&self, skill: Skill) -> Result<u32, String> {
        let rank = self.skills[skill as usize];
        if rank >= RANKS {
            return Err("AS GOOD AS IT GETS".into());
        }
        if let Some(first) = skill.after().filter(|s| self.skills[*s as usize] < LEADS_ON) {
            return Err(format!("FIRST {} {LEADS_ON}", first.name()));
        }
        let cost = COST[rank as usize];
        if self.points() < cost { Err(format!("COSTS {cost} POINTS")) } else { Ok(cost) }
    }
    pub fn learn(&mut self, skill: Skill) -> bool {
        let may = self.may_learn(skill).is_ok();
        self.skills[skill as usize] += may as u8;
        may
    }
    /// All points back, to be spent anew.
    pub fn respec(&mut self) {
        self.skills = [0; 9];
    }

    pub fn gain(&mut self, xp: u32) -> Vec<(u32, Rarity)> {
        self.xp += xp;
        let mut news = Vec::new();
        while self.level < TOP_LEVEL && self.xp >= need(self.level) {
            self.xp -= need(self.level);
            self.level += 1;
            let bag = reward(self.level);
            self.bags[bag as usize] += 1;
            news.push((self.level, bag));
        }
        news
    }
    /// Home again, or not.
    pub fn settle(&mut self, haul: &Haul) -> Outcome {
        let mut out = Outcome { levels: self.gain(haul.xp), ..default() };
        for place in 0..STASH {
            let Some(slot) = self.worn_at(place) else { continue };
            if !self.opens(slot) {
                continue;
            }
            let Some(item) = &mut self.stash[place] else { continue };
            item.left -= haul.seconds as i32;
            let item = *item;
            if !haul.alive {
                out.lost.push(item);
            } else if item.left <= 0 {
                out.worn.push(item);
            } else {
                continue;
            }
            self.throw_away(place);
        }
        if haul.alive {
            haul.bags.iter().for_each(|bag| self.bags[*bag as usize] += 1);
        }
        out
    }

    pub fn load(profile: &Profile) -> Self {
        if !profile.has("level") {
            return Self::default();
        }
        let n = |key: String| profile.get(&key);
        let mut kit = Self {
            xp: n("xp".into()).clamp(0, u32::MAX as i64) as u32,
            level: n("level".into()).clamp(1, TOP_LEVEL as i64) as u32,
            skills: std::array::from_fn(|i| n(format!("skill{i}")).clamp(0, RANKS as i64) as u8),
            stash: (0..STASH).map(|i| Item::unpack(n(format!("item{i}")))).collect(),
            bags: std::array::from_fn(|i| n(format!("bags{i}")).clamp(0, 9999) as u32),
            ..default()
        };
        let place = |n: i64| usize::try_from(n - 1).ok().filter(|p| *p < STASH);
        for slot in 0..SLOTS {
            kit.slots[slot] = match n(format!("slot{slot}")) {
                n if n < 0 => Some(Pick::Plain((-n - 1).min(GUNS.len() as i64 - 1) as u8)),
                n => place(n).map(Pick::Stash),
            };
            kit.parts[slot] = std::array::from_fn(|i| place(n(format!("part{slot}_{i}"))));
        }
        // (A file can be edited, or be from an older version.)
        if kit.points() == 0 && kit.skills.iter().map(|r| COST[..*r as usize].iter().sum::<u32>()).sum::<u32>() > kit.level {
            kit.respec();
        }
        for slot in 0..SLOTS {
            if !kit.choices(slot).contains(&kit.slots[slot]) {
                kit.slots[slot] = if slot == 0 { Some(Pick::Plain(SMG)) } else { None };
            }
            for part in Part::ALL {
                if !kit.part_choices(slot, part).contains(&kit.parts[slot][part as usize]) {
                    kit.parts[slot][part as usize] = None;
                }
            }
        }
        kit
    }
    pub fn save(&self, profile: &mut Profile) {
        let place = |p: Option<usize>| p.map_or(0, |p| p as i64 + 1);
        profile.set("xp", self.xp as i64);
        profile.set("level", self.level as i64);
        self.skills.iter().enumerate().for_each(|(i, r)| profile.set(&format!("skill{i}"), *r as i64));
        self.stash.iter().enumerate().for_each(|(i, item)| profile.set(&format!("item{i}"), item.map_or(0, |item| item.pack())));
        self.bags.iter().enumerate().for_each(|(i, n)| profile.set(&format!("bags{i}"), *n as i64));
        for slot in 0..SLOTS {
            let n = match self.slots[slot] {
                None => 0,
                Some(Pick::Plain(n)) => -(n as i64) - 1,
                Some(Pick::Stash(p)) => place(Some(p)),
            };
            profile.set(&format!("slot{slot}"), n);
            (0..4).for_each(|i| profile.set(&format!("part{slot}_{i}"), place(self.parts[slot][i])));
        }
        profile.save();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn full() -> Kit {
        let mut kit = Kit { level: 20, bags: [6, 4, 3, 2, 2], ..default() };
        for bag in Rarity::ALL {
            while kit.open(bag).is_some() {}
        }
        kit
    }

    #[test]
    fn a_kit_survives_the_save() {
        let mut kit = full();
        (0..RANKS).for_each(|_| assert!(kit.learn(Skill::Encumbrance)));
        for place in 0..STASH {
            kit.wear(place);
        }
        kit.fresh.clear();
        kit.openings = default();
        let mut profile = Profile::default();
        kit.save(&mut profile);
        assert_eq!(Kit::load(&profile), kit);
    }

    #[test]
    fn points_run_out_and_only_starting_over_gives_them_back() {
        let mut kit = Kit { level: TOP_LEVEL, ..default() };
        for _ in 0..RANKS {
            for skill in Skill::ALL {
                kit.learn(skill);
            }
        }
        assert!(kit.skills.iter().any(|r| *r < RANKS), "there is nothing to choose");
        let before = kit.skills;
        kit.respec();
        assert!(kit.points() == TOP_LEVEL && before != kit.skills);
        assert!(kit.may_learn(Skill::Vitality).is_err() && kit.may_learn(Skill::Stamina).is_ok());
    }

    #[test]
    fn more_can_be_carried_with_encumbrance() {
        let mut kit = full();
        assert!(kit.opens(0) && !kit.opens(1) && !kit.opens(SIDE));
        let few = kit.perks().bags;
        (0..RANKS).for_each(|_| assert!(kit.learn(Skill::Encumbrance)));
        assert!(kit.opens(1) && kit.opens(SIDE) && kit.perks().bags > few);
    }

    #[test]
    fn whoever_dies_loses_what_they_wore_and_plain_guns_stay() {
        let mut kit = full();
        let place = (0..STASH).find(|p| matches!(kit.item(*p), Some(Item { what: What::Gun(n), .. }) if gun(n).class == Class::Primary)).unwrap();
        assert!(kit.wear(place) && kit.slots[0] == Some(Pick::Stash(place)));
        let left = kit.item(place).unwrap().left;
        let mut home = kit.clone();
        let out = home.settle(&Haul { alive: true, seconds: 60.0, bags: vec![Rarity::Rare], xp: 0 });
        assert!(out == Outcome::default() && home.item(place).unwrap().left == left - 60 && home.bags[2] == 1);
        let out = home.settle(&Haul { alive: true, seconds: 1e5, bags: vec![], xp: 0 });
        assert!(out.worn.len() == 1 && home.item(place).is_none() && home.slots[0] == Some(Pick::Plain(SMG)));
        let out = kit.settle(&Haul { alive: false, seconds: 60.0, bags: vec![Rarity::Rare], xp: 5000 });
        assert!(out.lost.len() == 1 && kit.bags[2] == 0 && kit.arm(0).is_some() && !out.levels.is_empty());
        assert_eq!(kit.bags.iter().sum::<u32>() as usize, out.levels.len());
    }
}
