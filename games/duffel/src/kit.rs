//! What stays when one comes home: the stash, what one takes along next time, level and skills.
//! All of it is kept in the [`Profile`].

use crate::goals::{Count, GOALS, MANY_STATIONS, Prize, Station, Step, TOP_STAGE, Tally, reached};
use crate::hideout::Home;
use crate::items::{Arm, Class, FOUND, GUNS, Item, PISTOL, Part, Rarity, SMG, What, gun, open};
use crate::place::Lock;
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

pub const MANY_SKILLS: usize = 12;
/// So many van keys go into one pocket.
pub const KEYS_ALONG: u8 = 3;
/// A van key at home is one of so many at most.
const MOST_KEYS: u32 = 99;
const RARITIES: usize = Rarity::ALL.len();

/// Four branches of three. In the first three one leads to the next; each kind of lock is learnt by
/// itself. (New ones go to the end: saves know them by their number.)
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
    Lockpicking,
    Safecracking,
    Hacking,
}

impl Skill {
    pub const ALL: [Skill; MANY_SKILLS] = [Skill::Encumbrance, Skill::Scavenger, Skill::Streetwise, Skill::Stamina, Skill::Vitality, Skill::Recovery, Skill::SteadyAim, Skill::FastHands, Skill::LightFeet, Skill::Lockpicking, Skill::Safecracking, Skill::Hacking];

    pub fn name(self) -> &'static str {
        ["ENCUMBRANCE", "SCAVENGER", "STREETWISE", "STAMINA", "VITALITY", "RECOVERY", "STEADY AIM", "FAST HANDS", "LIGHT FEET", "LOCKPICKING", "SAFECRACKING", "HACKING"][self as usize]
    }
    pub fn branch(self) -> &'static str {
        ["PACK", "BODY", "HANDS", "LOCKS"][self as usize / 3]
    }
    /// What opens this lock.
    pub fn against(lock: Lock) -> Self {
        [Skill::Lockpicking, Skill::Safecracking, Skill::Hacking][lock as usize]
    }
    /// What it is at this rank, in words.
    pub fn about(self, rank: u8) -> String {
        let r = rank as usize;
        let opens = |what: &str| match rank {
            0 => format!("{what} STAY SHUT"),
            1 => format!("OPENS {what}"),
            _ => format!("OPENS {what} {}% FASTER, WITH {}% BETTER LOOT", 20 * (r - 1), 15 * (r - 1)),
        };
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
            Skill::Lockpicking => opens("GUN CASES"),
            Skill::Safecracking => opens("SAFES"),
            Skill::Hacking => opens("CASH MACHINES"),
        }
    }
    /// What has to come first.
    pub fn after(self) -> Option<Skill> {
        let n = self as usize;
        (!n.is_multiple_of(3) && n < Skill::Lockpicking as usize).then(|| Self::ALL[n - 1])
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
    /// By [`Lock`]: how good one is at it; 0 is not at all.
    pub locks: [u8; 3],
    /// How far enemies are seen on the small map, in metres.
    pub scan: f32,
}

impl Perks {
    pub fn of(skills: &[u8; MANY_SKILLS]) -> Self {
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
            locks: Lock::ALL.map(|lock| skills[Skill::against(lock) as usize].min(RANKS)),
            scan: 0.0,
        }
    }
    /// Whether one gets into it at all.
    pub fn opens(&self, lock: Option<Lock>) -> bool {
        lock.is_none_or(|l| self.locks[l as usize] > 0)
    }
    /// How much sooner one has looked through it.
    pub fn quick(&self, lock: Option<Lock>) -> f32 {
        self.search * lock.map_or(1.0, |l| 1.0 + 0.20 * self.locks[l as usize].saturating_sub(1) as f32)
    }
}

/// How much better what one finds behind a lock is, for who is this good at it.
pub fn craft(rank: u8) -> f32 {
    1.0 + 0.15 * rank.saturating_sub(1) as f32
}

/// What is in a slot: one of the plain guns everybody has, or something from the stash by its place.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pick {
    Plain(u8),
    Stash(usize),
}

/// What one had along on the last trip, to be put on again.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Loadout {
    pub slots: [Option<Had>; SLOTS],
    pub keys: u8,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Had {
    pub gun: u8,
    /// None: a plain one. Or else how rare, and where in the stash it was.
    pub from_bag: Option<(Rarity, usize)>,
    pub parts: [Option<(Rarity, usize)>; 4],
}

#[derive(Resource, Clone, Debug, PartialEq)]
pub struct Kit {
    pub xp: u32,
    pub level: u32,
    pub skills: [u8; MANY_SKILLS],
    pub stash: Vec<Option<Item>>,
    pub slots: [Option<Pick>; SLOTS],
    /// By slot and part: places in the stash.
    pub parts: [[Option<usize>; 4]; SLOTS],
    /// Unopened bags at home, by rarity.
    pub bags: [u32; 5],
    /// Van keys at home, and how many of them one means to take along.
    pub keys: u32,
    pub keys_along: u8,
    /// What is marked in the stash, to be taken apart together. (Not saved.)
    pub marked: [bool; STASH],
    /// Dollars at home.
    pub cash: u32,
    /// Magazines from scrap: some of them go along on each trip.
    pub ammo: u32,
    /// Which wares the shop has now, and which of them are sold.
    pub wares: u32,
    pub sold: [bool; WARES],
    pub last: Option<Loadout>,
    /// How far each [`Station`] of the hideout is built.
    pub built: [u8; MANY_STATIONS],
    /// All that was ever counted for the [`GOALS`], and which of them the player looks out for.
    pub tally: Tally,
    pub follows: Option<u8>,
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
        Self { xp: 0, level: 1, skills: [0; MANY_SKILLS], stash: vec![None; STASH], slots: [Some(Pick::Plain(SMG)), None, None], parts: default(), bags: [2, 0, 0, 0, 0], keys: 0, keys_along: 1, marked: [false; STASH], cash: 0, ammo: 0, wares: 0, sold: [false; WARES], last: None, built: [0; MANY_STATIONS], tally: Tally::default(), follows: Some(0), fresh: Vec::new(), openings: (0, 0), rng: Rng2(Rng::new(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |d| d.as_nanos() as u64))) }
    }
}

/// So many guns are for sale at a time; after each trip there are others.
pub const WARES: usize = 5;
const MOST_CASH: u32 = 9_999_999;

/// What a gun costs. Dear on purpose: most of them are to come out of bags. (A trip that goes well brings
/// a few hundred dollars.)
pub fn price(item: &Item) -> u32 {
    let dollars = [900, 1_800, 4_000, 9_000, 20_000][item.rarity as usize];
    match item.what {
        What::Gun(n) if gun(n).class == Class::Sidearm => dollars * 3 / 5,
        _ => dollars,
    }
}

/// Magazines kept at home at most, and taken along on one trip.
const MOST_AMMO: u32 = 999;
const AMMO_ALONG: u32 = 3;

/// What is left of something taken apart: dollars, and magazines. Little, and less of what is worn.
pub fn scrap(item: &Item) -> (u32, u32) {
    let (dollars, mags) = [(20, 1), (40, 1), (80, 1), (160, 2), (320, 3)][item.rarity as usize];
    let dollars = if matches!(item.what, What::Part(_)) { dollars / 2 } else { dollars };
    // (In whole fives.)
    let worth = dollars as f32 * (0.5 + 0.5 * item.left as f32 / item.rarity.lasts() as f32) / 5.0;
    ((worth.round() as u32 * 5).max(5), mags)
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
    pub bags: Vec<Rarity>,
    pub xp: i32,
    /// Came with so many van keys; has so many in the end.
    pub brought_keys: u8,
    pub keys: u8,
    /// Dollars.
    pub cash: u32,
    /// So many magazines were taken along.
    pub ammo: u32,
    /// What was counted on the way.
    pub tally: Tally,
}

/// What came of it, for the page after.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Outcome {
    /// New levels, each with its bag.
    pub levels: Vec<(u32, Rarity)>,
    pub lost: Vec<Item>,
    pub worn: Vec<Item>,
    /// What would have worn a little, but did not: the [`Station::Tools`] did that.
    pub kept: Vec<Item>,
    /// Steps of challenges that were reached. They are paid already.
    pub steps: Vec<Step>,
}

impl Kit {
    /// How many van keys go along on the next trip.
    pub fn takes_keys(&self) -> u8 {
        self.keys_along.min(KEYS_ALONG).min(self.keys.min(KEYS_ALONG as u32) as u8)
    }
    /// One more or one less of them, and around.
    pub fn turn_keys(&mut self, by: i32) {
        let most = self.keys.min(KEYS_ALONG as u32) as i32;
        self.keys_along = (self.takes_keys() as i32 + by).rem_euclid(most + 1) as u8;
    }
    pub fn perks(&self) -> Perks {
        let of = Perks::of(&self.skills);
        Perks { xp: of.xp * (1.0 + self.worth(Station::Gym)), scan: self.worth(Station::Scanner), ..of }
    }
    /// What a station does as it is now, as a number.
    pub fn worth(&self, station: Station) -> f32 {
        station.worth(self.built[station as usize])
    }
    /// Whether it can be built further, for how much, or why not.
    pub fn may_build(&self, station: Station) -> Result<u32, String> {
        match station.costs(self.built[station as usize]) {
            None => Err("AS GOOD AS IT GETS".into()),
            Some(cost) if cost > self.cash => Err(format!("YOU NEED ${} MORE", cost - self.cash)),
            Some(cost) => Ok(cost),
        }
    }
    pub fn build(&mut self, station: Station) -> bool {
        let Ok(cost) = self.may_build(station) else { return false };
        self.cash -= cost;
        self.built[station as usize] += 1;
        true
    }
    /// What a ware costs who has this black market.
    pub fn asks(&self, item: &Item) -> u32 {
        // (In whole tens.)
        (price(item) as f32 * (1.0 - self.worth(Station::Market)) / 10.0).round() as u32 * 10
    }
    /// Adds what was counted, and pays for every step that was reached by it.
    pub fn count(&mut self, more: &Tally) -> Vec<Step> {
        let before = self.tally;
        self.tally = before.with(more);
        let steps = reached(&before, &self.tally);
        for step in &steps {
            match step.prize() {
                Prize::Cash(dollars) => self.cash = (self.cash + dollars).min(MOST_CASH),
                Prize::Bag(bag) => self.bags[bag as usize] += 1,
                // (Whose it is, is known by what was counted.)
                Prize::Gun(_) => {}
            }
        }
        steps
    }
    /// Whether this special gun was won.
    pub fn won(&self, n: u8) -> bool {
        GOALS.iter().any(|g| g.steps.iter().any(|(needs, prize)| *prize == Prize::Gun(n) && self.tally.get(g.count) >= *needs))
    }
    /// What the hideout looks like now.
    pub fn home(&self) -> Home {
        Home { bags: self.bags, built: self.built, won: std::array::from_fn(|i| self.won(FOUND + i as u8)) }
    }
    /// Guns that never wear out: what everybody of this level has, and special ones that were won.
    pub fn plain(&self, class: Class) -> impl Iterator<Item = u8> {
        let (level, won) = (self.level, self.home().won);
        let has = move |n: u8| if n < FOUND { gun(n).given_at.is_some_and(|at| at <= level) } else { won[(n - FOUND) as usize] };
        (0..GUNS.len() as u8).filter(move |n| gun(*n).class == class && has(*n))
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
            Pick::Plain(n) => (n, Arm::own(n).rarity),
            Pick::Stash(place) => match self.item(place)? {
                Item { what: What::Gun(n), rarity, .. } => (n, rarity),
                _ => return None,
            },
        };
        Some(Arm { gun, rarity, parts: std::array::from_fn(|i| self.parts[slot][i].and_then(|place| self.item(place)).map(|item| item.rarity)) })
    }
    /// How many more times one gets out with what is in this slot. None: always.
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
    /// Puts a gun or a part from the stash into this very slot, or takes it off if it is there already. From
    /// another slot it moves over. No where it does not fit, and for a part without a gun to go on.
    pub fn fit(&mut self, slot: usize, place: usize) -> bool {
        let Some(item) = self.item(place).filter(|_| slot < SLOTS && self.opens(slot)) else { return false };
        let fits = match item.what {
            What::Gun(n) => gun(n).class == Self::class(slot),
            What::Part(_) => self.arm(slot).is_some(),
        };
        if !fits {
            return false;
        }
        let was = self.worn_at(place);
        self.take_off(place);
        if was != Some(slot) {
            match item.what {
                What::Gun(_) => self.slots[slot] = Some(Pick::Stash(place)),
                What::Part(part) => self.parts[slot][part as usize] = Some(place),
            }
        }
        true
    }
    /// The same for a gun that is always there. The first slot is never empty.
    pub fn fit_plain(&mut self, slot: usize, n: u8) -> bool {
        if slot >= SLOTS || !self.opens(slot) || !self.plain(Self::class(slot)).any(|p| p == n) {
            return false;
        }
        let pick = Some(Pick::Plain(n));
        self.slots[slot] = if self.slots[slot] == pick && slot != 0 { None } else { pick };
        true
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
    /// What one has on now.
    fn loadout(&self) -> Loadout {
        let from = |place: usize| self.item(place).map(|item| (item.rarity, place));
        let slots = std::array::from_fn(|slot| {
            let arm = self.arm(slot)?;
            let from_bag = if let Some(Pick::Stash(place)) = self.slots[slot] { from(place) } else { None };
            Some(Had { gun: arm.gun, from_bag, parts: self.parts[slot].map(|p| p.and_then(from)) })
        });
        Loadout { slots, keys: self.takes_keys() }
    }
    /// Puts on again what one had along the last time. What is gone is replaced by what comes closest:
    /// the same thing in another rarity, or a plain gun. Tells what could not be had again as it was.
    pub fn wear_last(&mut self) -> Vec<&'static str> {
        let Some(last) = self.last else { return Vec::new() };
        let mut missing = Vec::new();
        (self.slots, self.parts) = default();
        // The same one if it is still there, or else one as rare, or nearly.
        let closest = |kit: &Self, what: What, (rarity, was): (Rarity, usize)| {
            let far = |place: &usize| kit.item(*place).map(|i| ((i.rarity as i32 - rarity as i32).abs(), *place != was, i.left));
            (0..STASH).filter(|p| kit.item(*p).is_some_and(|i| i.what == what) && kit.worn_at(*p).is_none()).min_by_key(far)
        };
        for (slot, had) in last.slots.iter().enumerate() {
            let Some(had) = had.filter(|_| self.opens(slot)) else {
                missing.extend(had.map(|h| gun(h.gun).name));
                continue;
            };
            let found = had.from_bag.and_then(|from| closest(self, What::Gun(had.gun), from));
            let same = |rarity: Rarity| found.and_then(|p| self.item(p)).is_some_and(|i| i.rarity == rarity);
            if had.from_bag.is_some_and(|(rarity, _)| !same(rarity)) {
                missing.push(gun(had.gun).name);
            }
            let plain = |n: u8| self.plain(Self::class(slot)).any(|p| p == n).then_some(Pick::Plain(n));
            self.slots[slot] = found.map(Pick::Stash).or(plain(had.gun)).or(plain(if slot == SIDE { PISTOL } else { SMG }));
            for part in Part::ALL {
                let Some(from) = had.parts[part as usize].filter(|_| self.slots[slot].is_some()) else { continue };
                let found = closest(self, What::Part(part), from);
                if found.and_then(|p| self.item(p)).is_none_or(|i| i.rarity != from.0) {
                    missing.push(part.title());
                }
                self.parts[slot][part as usize] = found;
            }
        }
        // (Never without anything in hand.)
        self.slots[0] = self.slots[0].or(Some(Pick::Plain(SMG)));
        self.keys_along = last.keys;
        if self.takes_keys() < last.keys {
            missing.push("VAN KEY");
        }
        missing
    }
    fn throw_away(&mut self, place: usize) {
        self.marked[place] = false;
        self.take_off(place);
        self.stash[place] = None;
    }

    /// Takes something from the stash apart. What came of it.
    pub fn scrap(&mut self, place: usize) -> Option<(u32, u32)> {
        let (dollars, mags) = scrap(&self.item(place)?);
        self.throw_away(place);
        self.cash = (self.cash + dollars).min(MOST_CASH);
        self.ammo = (self.ammo + mags).min(MOST_AMMO);
        Some((dollars, mags))
    }
    /// The places of all that is marked.
    pub fn all_marked(&self) -> Vec<usize> {
        (0..STASH).filter(|p| self.marked[*p] && self.item(*p).is_some()).collect()
    }
    /// What all of it would bring: dollars and magazines.
    pub fn marked_brings(&self) -> (u32, u32) {
        self.all_marked().iter().filter_map(|p| self.item(*p)).map(|i| scrap(&i)).fold((0, 0), |a, b| (a.0 + b.0, a.1 + b.1))
    }
    /// Takes all of it apart.
    pub fn scrap_marked(&mut self) -> (u32, u32) {
        self.all_marked().into_iter().filter_map(|p| self.scrap(p)).fold((0, 0), |a, b| (a.0 + b.0, a.1 + b.1))
    }
    /// How many magazines go along on the next trip.
    pub fn takes_ammo(&self) -> u32 {
        self.ammo.min(AMMO_ALONG)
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
        self.skills = [0; MANY_SKILLS];
        // (What was worn where nothing can be worn any more goes back into the stash.)
        for slot in (0..SLOTS).filter(|slot| !self.opens(*slot)).collect::<Vec<_>>() {
            (self.slots[slot], self.parts[slot]) = (None, default());
        }
    }

    /// (Less than nothing takes from this level only: none is ever lost.)
    pub fn gain(&mut self, xp: i32) -> Vec<(u32, Rarity)> {
        self.xp = self.xp.saturating_add_signed(xp);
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
    /// What the shop has: nothing plain, and gold only now and then.
    pub fn shop(&self) -> [Item; WARES] {
        const GOLD_SHARE: f32 = 0.15;
        let mut rng = Rng::new((self.wares as u64 + 1).wrapping_mul(0x9e37_79b9_7f4a_7c15));
        let mut had: Vec<u8> = Vec::new();
        [0, 1, 2, 3, 4].map(|i| {
            let rarity = match i {
                0 | 1 => Rarity::Uncommon,
                2 | 3 => Rarity::Rare,
                _ if rng.chance(GOLD_SHARE) => Rarity::Exotic,
                _ => Rarity::Legendary,
            };
            // (No gun twice.)
            let fits: Vec<u8> = (0..FOUND).filter(|n| gun(*n).from <= rarity && !had.contains(n)).collect();
            let n = fits[rng.below(fits.len())];
            had.push(n);
            Item::new(What::Gun(n), rarity)
        })
    }
    /// Whether that one can be bought, or why not.
    pub fn may_buy(&self, ware: usize) -> Result<Item, String> {
        let Some(item) = self.shop().get(ware).copied().filter(|_| !self.sold[ware]) else { return Err("THAT ONE IS SOLD".into()) };
        if self.cash < self.asks(&item) {
            return Err(format!("YOU NEED ${} MORE", self.asks(&item) - self.cash));
        }
        if self.room() == 0 {
            return Err("THE STASH IS FULL: SCRAP SOMETHING FIRST".into());
        }
        Ok(item)
    }
    pub fn buy(&mut self, ware: usize) -> bool {
        let Ok(item) = self.may_buy(ware) else { return false };
        let dollars = self.asks(&item);
        let Some(free) = self.stash.iter_mut().find(|place| place.is_none()) else { return false };
        *free = Some(item);
        self.cash -= dollars;
        self.sold[ware] = true;
        true
    }
    /// Home again, or not.
    pub fn deposit(&mut self, bags: &[Rarity]) {
        bags.iter().for_each(|bag| self.bags[*bag as usize] += 1);
    }
    pub fn settle(&mut self, haul: &Haul) -> Outcome {
        self.last = Some(self.loadout());
        self.cash = (self.cash + haul.cash).min(MOST_CASH);
        self.ammo = self.ammo.saturating_sub(haul.ammo);
        (self.wares, self.sold) = (self.wares.wrapping_add(1), default());
        let mut out = Outcome { levels: self.gain(haul.xp), ..default() };
        // (Who dies keeps what they did, as they keep their XP.)
        let mut tally = haul.tally;
        tally.add(Count::Homes, haul.alive as u32);
        out.steps = self.count(&tally);
        let spares = self.worth(Station::Tools);
        for place in 0..STASH {
            let Some(slot) = self.worn_at(place) else { continue };
            if !self.opens(slot) {
                continue;
            }
            let Some(item) = &mut self.stash[place] else { continue };
            if haul.alive && self.rng.0.chance(spares) {
                out.kept.push(*item);
                continue;
            }
            item.left -= haul.alive as i32;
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
            self.deposit(&haul.bags);
        }
        // (Those that were taken along are no longer here, unless they came back.)
        self.keys = (self.keys.saturating_sub(haul.brought_keys as u32) + if haul.alive { haul.keys as u32 } else { 0 }).min(MOST_KEYS);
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
            keys: n("keys".into()).clamp(0, MOST_KEYS as i64) as u32,
            // (Before there were several: one went along, or stayed.)
            keys_along: if profile.has("keys_along") { n("keys_along".into()).clamp(0, KEYS_ALONG as i64) as u8 } else { (n("key_stays".into()) != 1) as u8 },
            cash: n("cash".into()).clamp(0, MOST_CASH as i64) as u32,
            ammo: n("ammo".into()).clamp(0, MOST_AMMO as i64) as u32,
            wares: n("wares".into()).clamp(0, u32::MAX as i64) as u32,
            sold: std::array::from_fn(|i| n("sold".into()) >> i & 1 == 1),
            built: std::array::from_fn(|i| n(format!("built{i}")).clamp(0, TOP_STAGE as i64) as u8),
            tally: Tally(std::array::from_fn(|i| n(format!("tally{i}")).clamp(0, u32::MAX as i64) as u32)),
            follows: if profile.has("follows") { u8::try_from(n("follows".into()) - 1).ok().filter(|g| (*g as usize) < GOALS.len()) } else { Some(0) },
            ..default()
        };
        if !profile.has("tally0") {
            // (From before there were challenges: what is known of that time counts, and is paid.)
            let mut past = Tally::default();
            for (what, key) in [(Count::Kills, "kills"), (Count::Jobs, "jobs"), (Count::Homes, "homes"), (Count::Deepest, "deepest")] {
                past.add(what, n(key.into()).clamp(0, u32::MAX as i64) as u32);
            }
            kit.count(&past);
        }
        let place = |n: i64| usize::try_from(n - 1).ok().filter(|p| *p < STASH);
        // (Rarity and place in one number; 0 is none.)
        let from = |n: i64| (n > 0).then(|| (Rarity::of((n - 1) as usize % RARITIES), ((n - 1) as usize / RARITIES).min(STASH - 1)));
        kit.last = (n("last".into()) == 1).then(|| Loadout {
            slots: std::array::from_fn(|slot| {
                let gun = u8::try_from(n(format!("last{slot}_gun")) - 1).ok().filter(|g| (*g as usize) < GUNS.len())?;
                Some(Had { gun, from_bag: from(n(format!("last{slot}_from"))), parts: std::array::from_fn(|i| from(n(format!("last{slot}_part{i}")))) })
            }),
            keys: n("last_key".into()).clamp(0, KEYS_ALONG as i64) as u8,
        });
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
        profile.set("keys", self.keys as i64);
        profile.set("keys_along", self.keys_along as i64);
        profile.set("cash", self.cash as i64);
        profile.set("ammo", self.ammo as i64);
        profile.set("wares", self.wares as i64);
        profile.set("sold", self.sold.iter().enumerate().map(|(i, sold)| (*sold as i64) << i).sum());
        let from = |f: Option<(Rarity, usize)>| f.map_or(0, |(rarity, place)| (place * RARITIES + rarity as usize) as i64 + 1);
        self.built.iter().enumerate().for_each(|(i, n)| profile.set(&format!("built{i}"), *n as i64));
        self.tally.0.iter().enumerate().for_each(|(i, n)| profile.set(&format!("tally{i}"), *n as i64));
        profile.set("follows", self.follows.map_or(0, |g| g as i64 + 1));
        profile.set("last", self.last.is_some() as i64);
        profile.set("last_key", self.last.map_or(0, |l| l.keys) as i64);
        for slot in 0..SLOTS {
            let had = self.last.and_then(|l| l.slots[slot]);
            profile.set(&format!("last{slot}_gun"), had.map_or(0, |h| h.gun as i64 + 1));
            profile.set(&format!("last{slot}_from"), from(had.and_then(|h| h.from_bag)));
            (0..4).for_each(|i| profile.set(&format!("last{slot}_part{i}"), from(had.and_then(|h| h.parts[i]))));
        }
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

    #[test]
    fn stations_cost_what_they_say_and_last() {
        let mut kit = Kit { cash: 1_500, ..default() };
        let cost = kit.may_build(Station::Clinic).unwrap();
        assert!(kit.build(Station::Clinic) && !kit.build(Station::Clinic) && !kit.build(Station::Market));
        assert_eq!((kit.cash, kit.built[Station::Clinic as usize]), (1_500 - cost, 1));
        kit.cash = MOST_CASH;
        Station::ALL.iter().for_each(|s| while kit.build(*s) {});
        assert_eq!(kit.built, [TOP_STAGE; MANY_STATIONS]);
        assert!(kit.shop().iter().all(|i| kit.asks(i) < price(i)) && kit.perks().xp > 1.0 && kit.perks().scan > 0.0);
        let mut profile = Profile::default();
        kit.save(&mut profile);
        assert_eq!(Kit::load(&profile).built, kit.built);
        // One sets out with more.
        let place = crate::place::Place::new(3);
        let (rich, poor) = (crate::walker::Walker::new(&place, &kit, 0, 0), crate::walker::Walker::new(&place, &Kit::default(), 0, 0));
        assert!(rich.medkits > poor.medkits && rich.bandages > poor.bandages && rich.doses > poor.doses);
        assert_eq!(rich.held().unwrap().spare, poor.held().unwrap().spare + 3 * 30);
    }

    /// What wears out is now and then spared, as often as it is said; what never wears out is not in it.
    #[test]
    fn the_tool_shop_spares_things() {
        let mut kit = Kit { built: [TOP_STAGE; MANY_STATIONS], rng: Rng2(Rng::new(5)), ..default() };
        let mut kept = 0;
        for _ in 0..400 {
            kit.stash[0] = Some(Item::new(What::Gun(SMG), Rarity::Rare));
            kit.slots[0] = Some(Pick::Stash(0));
            kept += kit.settle(&Haul { alive: true, bags: vec![], xp: 0, brought_keys: 0, keys: 0, cash: 0, ammo: 0, tally: default() }).kept.len();
        }
        assert!((150..250).contains(&kept), "{kept}");
    }

    #[test]
    fn challenges_pay_once_and_guns_won_stay() {
        use crate::items::MERCY;
        let mut kit = Kit::default();
        let mut tally = Tally::default();
        (0..40).for_each(|_| tally.kill(None, SMG));
        assert!(!kit.fit_plain(0, MERCY));
        let trip = |tally| Haul { alive: false, bags: vec![], xp: 0, brought_keys: 0, keys: 0, cash: 0, ammo: 0, tally };
        let steps = kit.settle(&trip(tally)).steps;
        assert!(steps.len() == 1 && steps[0].prize() == Prize::Gun(MERCY) && kit.won(MERCY));
        assert!(kit.fit_plain(0, MERCY) && kit.left(0).is_none() && kit.arm(0).unwrap().rarity == Rarity::Exotic);
        assert!(kit.settle(&trip(default())).steps.is_empty());
        // It is still on after the game was closed, and is taken again with the last loadout.
        let mut profile = Profile::default();
        kit.save(&mut profile);
        let mut home = Kit::load(&profile);
        assert!(home.slots[0] == Some(Pick::Plain(MERCY)) && home.tally == kit.tally);
        home.fit_plain(0, SMG);
        assert!(home.wear_last().is_empty() && home.slots[0] == Some(Pick::Plain(MERCY)));
    }

    /// A save from before there were challenges: what was done counts, and pays a single time.
    #[test]
    fn what_was_done_before_counts() {
        let mut profile = Profile::default();
        for (key, n) in [("level", 5), ("kills", 300), ("homes", 4), ("deepest", 3)] {
            profile.set(key, n);
        }
        let kit = Kit::load(&profile);
        assert_eq!((kit.cash, kit.bags[Rarity::Legendary as usize], kit.won(crate::items::MERCY)), (1_300, 1, true));
        kit.save(&mut profile);
        let again = Kit::load(&profile);
        assert_eq!((again.cash, again.bags), (kit.cash, kit.bags));
    }

    #[test]
    fn nothing_stays_on_in_a_slot_that_closes() {
        let mut kit = Kit { skills: [RANKS; MANY_SKILLS], ..default() };
        kit.stash[0] = Some(Item::new(What::Gun(1), Rarity::Rare));
        kit.slots[1] = Some(Pick::Stash(0));
        assert!(kit.opens(1) && kit.worn_at(0) == Some(1));
        kit.respec();
        assert!(!kit.opens(1) && kit.worn_at(0).is_none() && kit.item(0).is_some());
    }

    #[test]
    fn scrap_is_a_little_cash_and_ammunition() {
        // Never worth buying for, or as good as the thing itself.
        for rarity in Rarity::ALL {
            let new = Item::new(What::Gun(SMG), rarity);
            let old = Item { left: 1, ..new };
            assert!(scrap(&new).0 * 5 < price(&new) && scrap(&old).0 <= scrap(&new).0 && scrap(&old).0 > 0 && scrap(&new).1 > 0);
        }
        let mut kit = Kit::default();
        for place in 0..4 {
            kit.stash[place] = Some(Item::new(What::Gun(SMG), Rarity::Rare));
        }
        // What is worn is taken off first.
        assert!(kit.wear(0));
        for place in 0..4 {
            assert_eq!(kit.scrap(place), Some((80, 1)));
        }
        assert!(kit.scrap(0).is_none() && kit.slots[0] == Some(Pick::Plain(SMG)));
        assert_eq!((kit.cash, kit.ammo, kit.takes_ammo()), (320, 4, 3));
        // It is in the guns on the next trip, and gone from home after it.
        let place = crate::place::Place::new(3);
        let spare = |kit: &Kit| crate::walker::Walker::new(&place, kit, 0, 0).held().unwrap().spare;
        assert_eq!(spare(&kit), spare(&Kit::default()) + 3 * 30);
        let mut profile = Profile::default();
        kit.save(&mut profile);
        assert_eq!(Kit::load(&profile).ammo, 4);
        kit.settle(&Haul { alive: false, bags: vec![], xp: 0, brought_keys: 0, keys: 0, cash: 0, ammo: 3, tally: default() });
        assert_eq!(kit.ammo, 1);
    }

    #[test]
    fn the_shop_is_dear_and_sells_once() {
        for wares in 0..300 {
            let kit = Kit { wares, ..default() };
            let shop = kit.shop();
            assert_eq!(shop, kit.shop());
            // (Nothing is had for the money of one good trip.)
            assert!(shop.iter().all(|i| price(i) > 1_000 && i.rarity > Rarity::Common && matches!(i.what, What::Gun(n) if gun(n).from <= i.rarity)));
        }
        let mut kit = Kit { cash: 2_000, ..default() };
        let (room, dear) = (kit.room(), price(&kit.shop()[0]));
        assert!(!kit.buy(4) && !kit.buy(99) && kit.buy(0) && !kit.buy(0));
        assert_eq!((kit.room(), kit.cash), (room - 1, 2_000 - dear));
        // It is still so after the game was closed; a trip brings new wares, and money only to who gets out.
        let mut profile = Profile::default();
        kit.save(&mut profile);
        let home = Kit::load(&profile);
        assert_eq!((home.cash, home.wares, home.sold), (kit.cash, kit.wares, kit.sold));
        let before = kit.cash;
        kit.settle(&Haul { alive: true, bags: vec![], xp: 0, brought_keys: 0, keys: 0, cash: 250, ammo: 0, tally: default() });
        assert_eq!((kit.cash, kit.sold), (before + 250, [false; WARES]));
    }

    /// Each thing goes where it is put, is in one place only, and never where it does not belong.
    #[test]
    fn things_go_into_the_slot_that_was_chosen() {
        let mut kit = Kit::default();
        let (rifle, pistol) = (crate::items::RIFLE, PISTOL);
        for (place, what) in [What::Gun(rifle), What::Gun(pistol), What::Part(Part::ALL[0])].into_iter().enumerate() {
            kit.stash[place] = Some(Item::new(what, Rarity::Rare));
        }
        assert!(!kit.fit(1, 0) && !kit.fit(SIDE, 1) && !kit.fit(0, 1) && !kit.fit(0, 50) && !kit.fit(SLOTS, 0));
        kit.level = 30;
        (0..RANKS).for_each(|_| assert!(kit.learn(Skill::Encumbrance)));
        assert!(!kit.fit(1, 2), "a part without a gun");
        assert!(kit.fit(1, 0) && kit.fit(1, 2) && kit.fit(SIDE, 1));
        assert!(kit.worn_at(0) == Some(1) && kit.worn_at(2) == Some(1) && kit.worn_at(1) == Some(SIDE));
        // Over to another slot, and off.
        assert!(kit.fit(0, 0) && kit.worn_at(0) == Some(0) && kit.slots[1].is_none());
        assert!(kit.fit(0, 0) && kit.worn_at(0).is_none() && kit.arm(0).is_some());
        // Plain ones: the first slot always has one.
        assert!(kit.fit_plain(0, SMG) && kit.fit_plain(0, SMG) && kit.arm(0).is_some() && !kit.fit_plain(0, pistol));
        assert!(kit.fit_plain(SIDE, pistol) && kit.fit_plain(SIDE, pistol) && kit.arm(SIDE).is_none());
    }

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
        (kit.keys, kit.keys_along) = (3, 2);
        (0..RANKS).for_each(|_| assert!(kit.learn(Skill::Encumbrance)));
        assert!(kit.learn(Skill::Hacking));
        for place in 0..STASH {
            kit.wear(place);
        }
        kit.last = Some(kit.loadout());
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
        let place = (0..STASH).find(|p| matches!(kit.item(*p), Some(Item { what: What::Gun(n), left: 2.., .. }) if gun(n).class == Class::Primary)).unwrap();
        assert!(kit.wear(place) && kit.slots[0] == Some(Pick::Stash(place)));
        let left = kit.item(place).unwrap().left;
        let mut home = kit.clone();
        let out = home.settle(&Haul { alive: true, bags: vec![Rarity::Rare], xp: 0, brought_keys: 0, keys: 0, cash: 0, ammo: 0, tally: default() });
        assert!(out == Outcome::default() && home.item(place).unwrap().left == left - 1 && home.bags[2] == 1);
        // (Only getting out counts, and the last time is the last.)
        let out = (1..left).map(|_| home.settle(&Haul { alive: true, bags: vec![], xp: 0, brought_keys: 0, keys: 0, cash: 0, ammo: 0, tally: default() })).last().unwrap_or(out);
        assert!(out.worn.len() == 1 && home.item(place).is_none() && home.slots[0] == Some(Pick::Plain(SMG)));
        let out = kit.settle(&Haul { alive: false, bags: vec![Rarity::Rare], xp: 5000, brought_keys: 0, keys: 0, cash: 0, ammo: 0, tally: default() });
        assert!(out.lost.len() == 1 && kit.bags[2] == 0 && kit.arm(0).is_some() && !out.levels.is_empty());
        assert_eq!(kit.bags.iter().sum::<u32>() as usize, out.levels.len());
    }

    /// Whatever one had on comes back on, and what is gone is said, and replaced.
    #[test]
    fn the_last_loadout_is_put_on_again() {
        let mut kit = Kit { keys: 2, ..full() };
        (0..RANKS).for_each(|_| assert!(kit.learn(Skill::Encumbrance)));
        assert!(kit.last.is_none() && kit.wear_last().is_empty());
        (0..STASH).for_each(|place| { kit.wear(place); });
        let had = (kit.slots, kit.parts);
        assert!(had.1.iter().flatten().flatten().count() > 3);
        kit.stash.iter_mut().flatten().for_each(|item| item.left = 2);
        let home = Haul { alive: true, bags: vec![], xp: 0, brought_keys: 1, keys: 1, cash: 0, ammo: 0, tally: default() };
        kit.settle(&home);
        (kit.slots, kit.parts, kit.keys_along) = ([Some(Pick::Plain(SMG)), None, None], default(), 0);
        assert!(kit.wear_last().is_empty() && (kit.slots, kit.parts) == had && kit.takes_keys() == 1);
        // Dead: all of it is gone, and nothing that is put on is in two places or not there.
        kit.keys = 1;
        kit.settle(&Haul { alive: false, ..home });
        let missing = kit.wear_last();
        assert!(!missing.is_empty() && missing.contains(&"VAN KEY") && kit.arm(0).is_some());
        let worn: Vec<usize> = kit.slots.iter().filter_map(|s| if let Some(Pick::Stash(p)) = s { Some(*p) } else { None }).chain(kit.parts.iter().flatten().flatten().copied()).collect();
        let once: std::collections::HashSet<_> = worn.iter().collect();
        assert!(once.len() == worn.len() && worn.iter().all(|p| kit.item(*p).is_some()));
        assert!((0..SLOTS).all(|slot| kit.choices(slot).contains(&kit.slots[slot])));
    }

    /// A key goes along, comes home again, or is gone.
    #[test]
    fn a_van_key_is_kept_or_lost() {
        let haul = |alive, brought_keys, keys| Haul { alive, bags: vec![], xp: 0, brought_keys, keys, cash: 0, ammo: 0, tally: default() };
        let mut kit = Kit { keys: 1, ..default() };
        assert_eq!(kit.takes_keys(), 1);
        for (h, left) in [(haul(true, 1, 1), 1), (haul(true, 0, 1), 2), (haul(true, 1, 0), 1), (haul(true, 0, 3), 4), (haul(true, 3, 2), 3), (haul(false, 2, 3), 1), (haul(false, 0, 2), 1), (haul(false, 1, 1), 0)] {
            kit.settle(&h);
            assert_eq!(kit.keys, left);
        }
        assert_eq!(kit.takes_keys(), 0);
        // Up to three go along, and around: never more than there are.
        kit.keys = 9;
        let many: Vec<u8> = (0..5).map(|_| { kit.turn_keys(1); kit.takes_keys() }).collect();
        assert_eq!(many, [2, 3, 0, 1, 2]);
        kit.keys = 1;
        assert_eq!(kit.takes_keys(), 1);
        kit.turn_keys(-1);
        assert_eq!(kit.takes_keys(), 0);
    }

    #[test]
    fn a_lock_opens_for_whoever_learnt_it() {
        let mut kit = Kit { level: 3, ..default() };
        assert!(kit.perks().opens(None) && Lock::ALL.iter().all(|l| !kit.perks().opens(Some(*l))));
        assert!(kit.learn(Skill::Safecracking) && kit.learn(Skill::Safecracking));
        let perks = kit.perks();
        assert!(perks.opens(Some(Lock::Safe)) && !perks.opens(Some(Lock::Case)) && perks.quick(Some(Lock::Safe)) > perks.quick(None));
    }
}
