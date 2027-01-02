//! One player: feet, guns, lungs, and the bags on their back. Each machine moves its own, and says
//! what it did.

use crate::{
    city::{City, Did, Kind, LOCKDOWN_SECONDS, Loot, News, muzzle},
    goals::{Count, Station, Step, Tally, reached},
    items::{Arm, LEECH_HEALTH, MIDAS_DOLLARS, PISTOL, Power, Rarity, SMG, gun},
    kit::{Haul, KEYS_ALONG, Kit, Perks, SIDE, SLOTS},
    home,
    job::{HOSTAGE, PAY, STREET_DOOR, Task, WORK_SECONDS},
    place::{EXIT_METRES, Find, Finder, Place, REACH_METRES, Way},
    ride::{RIDE_SECONDS, SKIP_AFTER_SECONDS},
    shots::{Fire, Who},
};
use oz_arcade::prelude::*;
use oz_core::rng::Rng;
use std::f32::consts::PI;

const WALK: f32 = 4.5;
/// With all guns away: so much faster when running, so much less breath for it, and how long it takes to
/// have a gun in hand again.
const FREE_PACE: f32 = 1.22;
const FREE_BREATH: f32 = 0.55;
const DRAW_SECONDS: f32 = 0.45;
const RUN: f32 = 7.2;
const BREATH_SECONDS: f32 = 5.0;
/// Until one gets back what health comes by itself, how much of it, and how fast.
const HEALS_AFTER_SECONDS: f32 = 7.0;
const HEALS_TO: f32 = 0.45;
const HEALS_PER_SECOND: f32 = 6.0;
/// What a medkit gives back, and for how long it keeps one busy: the big one, and the small one.
const MEDKIT: f32 = 65.0;
const MEDKIT_SECONDS: f32 = 2.4;
const BANDAGE: f32 = 30.0;
const BANDAGE_SECONDS: f32 = 1.1;
/// So much infection a small cure takes away. (The big one: all of it.)
const DOSE: f32 = 0.35;
/// A friend who is infected this much is helped before anything else in reach.
const URGENT: f32 = 0.5;
const DOSE_SECONDS: f32 = 1.1;
pub const MOST_BANDAGES: u8 = 4;
pub const MOST_DOSES: u8 = 3;
pub const MOST_MEDKITS: u8 = 4;
pub const MOST_CURES: u8 = 3;
const CURE_SECONDS: f32 = 2.2;
/// So much health lost to bites is an infection of 100%.
const INFECTS_HEALTH: f32 = 100.0;
/// From here on one is warned, and then warned again.
pub const INFECTION_WARNS: [f32; 2] = [0.5, 0.8];
/// The button for medkits takes a cure by itself only when it is worth one.
const WORTH_A_CURE: f32 = 0.25;
/// How far one has to step back before something one put down is picked up again.
const LEFT_METRES: f32 = 3.0;
/// How long one waits for the van, with the whole street listening; and to get down a manhole, which
/// is over sooner and not heard as far.
const VAN: (f32, f32) = (9.0, 55.0);
const SEWER: (f32, f32) = (6.0, 24.0);
/// XP for reaching the next district, before its share on top.
const ONWARD_XP: f32 = 150.0;
/// To cut the vault open.
const DRILL_SECONDS: f32 = 8.0;
const DOOR_METRES: f32 = 2.2;
const SWAP_SECONDS: f32 = 0.7;
/// Through the door of the house, in or out; and a boot against a door inside.
const ENTER_SECONDS: f32 = 0.6;
const KICK_SECONDS: f32 = 0.25;
const ENTER_METRES: f32 = 2.0;
const KICK_METRES: f32 = 1.75;
/// How far up and down one can look, in radians.
const MOST_PITCH: f32 = 1.35;
/// How much of a hit by gangs and looters counts.
const MERCY: f32 = 0.75;
/// Down, but not dead: so long a friend has.
pub const BLEEDS_SECONDS: f32 = 35.0;
const RAISE_SECONDS: f32 = 3.0;
const TAKE_SECONDS: f32 = 0.35;
/// How far the crosshair can be from oneself.
const AIM_METRES: (f32, f32) = (1.5, 17.0);
/// XP is for what one does, never for being there: for each thing looked through, and for one that was locked; for
/// a bag in it (and as much again for every step it is rarer); for the vault, and for helping others.
const SEARCH_XP: f32 = 12.0;
const LOCK_XP: f32 = 45.0;
const BAG_XP: f32 = 20.0;
const VAULT_XP: f32 = 150.0;
const RAISE_XP: f32 = 60.0;
const CURE_XP: f32 = 80.0;
/// For everybody, once the last nest is gone.
const NESTS_XP: f32 = 400.0;
/// A share of all XP on top, for getting out.
pub const OUT_BONUS: f32 = 0.4;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum State {
    Up,
    /// On the ground; a friend can help.
    Down,
    /// Bitten to death: their body walks with the dead, until a friend has a cure for it.
    Turned,
    /// Out of the city, or dead.
    Gone,
}

/// What their hands are busy with.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Busy {
    No,
    Search(u16),
    Take(u16),
    Raise(u8),
    Heal,
    Reload,
    Leave,
    /// This site of the job.
    Job(u8),
    /// The steel door.
    Drill,
    /// A cure, for that friend.
    Cure(u8),
    /// A cure for oneself.
    Inject,
    /// Into the house with the hostage, and out again without them.
    Enter,
    Exit,
    /// That door of it.
    Kick(u8),
}

/// What others see of a player.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Pose {
    pub at: Vec2,
    pub yaw: f32,
    pub walked: f32,
    pub arm: Arm,
    pub state: State,
    pub busy: Busy,
    /// 0..1.
    pub health: f32,
    pub bags: u8,
    /// How much more often they find a bag.
    pub luck: f32,
    /// Has a van key.
    pub key: bool,
    /// What lies there if they are suddenly gone.
    pub load: Load,
    /// How good they are at each lock.
    pub locks: [u8; 3],
    /// All guns are put away.
    pub empty: bool,
    /// Where they put a waypoint.
    pub waypoint: Option<Vec2>,
    /// 0..1: at 1 they turn.
    pub infection: f32,
    /// The flashlight on the gun is on.
    pub light: bool,
    /// Got out, and is still on the way home.
    pub rides: bool,
}

/// What somebody carries that is worth picking up: bags of each rarity, and so many of each [`Extra`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Load {
    bags: [u8; 5],
    extras: [u8; Extra::ALL.len()],
}
impl Load {
    /// Each thing by itself, the best first.
    pub fn loot(&self) -> Vec<Loot> {
        let bags = Rarity::ALL.into_iter().rev().flat_map(|r| (0..self.bags[r as usize]).map(move |_| Loot::Bag(r)));
        bags.chain(Extra::ALL.into_iter().flat_map(|e| (0..self.extras[e as usize]).map(move |_| e.loot()))).collect()
    }
}

/// What a player has to say yes to before it happens.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ask {
    /// To free the hostage, which ends the time in the house.
    Free,
    /// A friend freed them: back to the city?
    Back,
}

impl Blend for Pose {
    fn blend(&self, to: &Self, k: f32) -> Self {
        let mix = |a: f32, b: f32| a + (b - a) * k;
        Self { at: self.at.lerp(to.at, k), yaw: self.yaw + turn(self.yaw, to.yaw) * k, walked: mix(self.walked, to.walked), ..*to }
    }
}

/// The short way around from one direction to another.
pub fn turn(from: f32, to: f32) -> f32 {
    (to - from + PI).rem_euclid(PI * 2.0) - PI
}

/// What the player wants this frame.
#[derive(Clone, Copy, Default)]
pub struct Hands {
    /// To the right, and down the screen.
    pub step: Vec2,
    /// How much the crosshair moves, in metres.
    pub aim: Vec2,
    /// Or where it is, from oneself: a stick says so.
    pub point: Option<Vec2>,
    /// In the house: how far up one looks now, in radians.
    pub pitch: Option<f32>,
    pub fire: bool,
    pub focus: bool,
    pub run: bool,
    pub reload: bool,
    /// Pressed, and held.
    pub touch: bool,
    pub holds: bool,
    pub heal: bool,
    pub draw: Option<usize>,
    pub next: bool,
    /// Puts the chosen bag down; chooses another.
    pub lay: bool,
    /// So many things further, or back, among what can be dropped.
    pub pick: i32,
    /// At a van: home, not onward.
    pub home: bool,
    /// All guns away, or out again.
    pub holster: bool,
    /// The flashlight, on or off.
    pub light: bool,
    /// A cure, for oneself.
    pub cure: bool,
    /// This one, from the wheel.
    pub take: Option<Extra>,
    /// This one is dropped, from the wheel.
    pub drop: Option<Extra>,
}

/// What happened to this player, for eyes and ears.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Fx {
    Fire(Fire),
    /// The magazine is empty.
    Click,
    Reload,
    Loaded,
    Draw,
    /// Put all guns away.
    Holsters,
    /// Back after a broken line, without what one had.
    Emptied,
    Hurt { amount: f32, from: Vec2 },
    /// One's own shot hit somebody; and killed them.
    Struck(bool),
    Found(Loot),
    /// No room for that bag.
    Full,
    /// Put something else down.
    LaidExtra(Extra),
    /// Is one of the dead now; and is not any more.
    Turned,
    Cured,
    /// The infection went past so much of [`INFECTION_WARNS`].
    Infected(usize),
    /// A cure for oneself: no infection any more; or less of it.
    Cleansed,
    Eased,
    /// Wanted to take this, and has none or does not need it.
    Useless(Extra),
    /// Gave a friend the cure.
    Cures,
    /// Pulled at something one cannot open.
    Locked,
    Healed,
    Falls,
    Raised,
    Level(u32),
    Xp(u32),
    /// Shot at somebody harmless, and what that cost.
    Wronged(crate::city::Kind, u32),
    Calls,
    /// Put a bag down, or in exchange for another.
    Laid(Rarity),
    Picks,
    /// Put a waypoint on the map, or took it away.
    Pins(bool),
    Drills,
    /// The job is done.
    Done,
    /// Went into the house; came out of it.
    Inside(bool),
    /// The flashlight went on, or off.
    Light(bool),
    /// Something wants a yes or a no; and that was no.
    Asks,
    Declined,
    /// Would free the hostage, but so many still stand.
    Held(usize),
    /// In the next district.
    Onward(u32),
    Out,
    Dead,
    Foot(bool),
    /// A step of a challenge is done.
    Step(Step),
}

/// A gun in a pocket or in the hand.
#[derive(Clone, Copy, Debug)]
pub struct Held {
    pub arm: Arm,
    pub mag: u16,
    pub spare: u16,
    /// How many more times one gets out with it, this trip too; with plain ones, always.
    pub left: Option<i32>,
}

impl Held {
    pub fn new(arm: Arm, left: Option<i32>) -> Self {
        let mag = arm.stats().mag;
        Self { arm, mag, spare: mag * gun(arm.gun).spare_mags, left }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum End {
    Out,
    Dead,
}

/// What can be chosen to be dropped. (Medkits and cures are on a wheel of their own.)
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Choice {
    /// Which of the bags.
    Bag(usize),
    Key,
}

/// What else than bags can be put down, for a friend.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Extra {
    Medkit,
    Cure,
    Key,
    /// The small medkit, and the small cure.
    Bandage,
    Dose,
}
impl Extra {
    pub const ALL: [Extra; 5] = [Extra::Medkit, Extra::Cure, Extra::Key, Extra::Bandage, Extra::Dose];
    const MOST: [u8; 5] = [MOST_MEDKITS, MOST_CURES, KEYS_ALONG, MOST_BANDAGES, MOST_DOSES];
    pub fn name(self) -> &'static str {
        ["BIG MEDKIT", "BIG CURE", "VAN KEY", "SMALL MEDKIT", "SMALL CURE"][self as usize]
    }
    /// What it does, in a few words.
    pub fn does(self) -> String {
        match self {
            Extra::Medkit => format!("+{MEDKIT:.0} HEALTH"),
            Extra::Bandage => format!("+{BANDAGE:.0} HEALTH, QUICK"),
            Extra::Cure => "INFECTION TO 0%".into(),
            Extra::Dose => format!("-{:.0}% INFECTION, QUICK", DOSE * 100.0),
            Extra::Key => "STARTS A VAN".into(),
        }
    }
    pub fn heals(self) -> bool {
        matches!(self, Extra::Medkit | Extra::Bandage)
    }
    /// How long it takes.
    fn seconds(self, perks: &Perks) -> f32 {
        match self {
            Extra::Medkit => MEDKIT_SECONDS / perks.heal,
            Extra::Bandage => BANDAGE_SECONDS / perks.heal,
            Extra::Dose => DOSE_SECONDS,
            Extra::Cure | Extra::Key => CURE_SECONDS,
        }
    }
    pub(crate) fn loot(self) -> Loot {
        [Loot::Medkit, Loot::Cure, Loot::Key, Loot::Bandage, Loot::Dose][self as usize]
    }
}

/// Where a van goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Drive {
    Onward,
    Home,
}

pub struct Walker {
    pub id: u8,
    pub at: Vec2,
    pub vel: Vec2,
    /// Where the crosshair is, from oneself.
    pub aim: Vec2,
    /// Up, in radians: only for who looks out of their own eyes, in the house.
    pub pitch: f32,
    /// In the house: where one stood in the street before.
    pub outside: Option<Vec2>,
    pub light: bool,
    /// What waits for an answer. Nothing else is done meanwhile.
    pub asks: Option<Ask>,
    /// Said yes to freeing the hostage: hands do it by themselves.
    agreed: bool,
    /// Got out: which way, and for how many seconds the way home goes on already.
    pub home: Option<(Way, f32)>,
    pub walked: f32,
    pub health: f32,
    pub breath: f32,
    pub winded: bool,
    pub guns: [Option<Held>; SLOTS],
    pub drawn: usize,
    /// Nothing in hand: legs are quicker, and breath lasts longer.
    pub holstered: bool,
    pub medkits: u8,
    pub bags: Vec<Rarity>,
    /// Which of them goes next, if the player said so.
    picked: Option<usize>,
    swaps: bool,
    /// Van keys.
    pub keys: u8,
    /// Came with it from home; had one until the end.
    brought_keys: u8,
    /// Magazines that came along from home.
    brought_ammo: u32,
    pub had_keys: u8,
    /// It is this that goes next, not a bag; and where each was last put down.
    pub marked: Option<Extra>,
    left: [Option<Vec2>; Extra::ALL.len()],
    /// What the player told the van in whose ring they stand.
    pub drive: Option<Drive>,
    pub cures: u8,
    /// Small medkits, and small cures.
    pub bandages: u8,
    pub doses: u8,
    /// What is being taken just now, while [`Busy::Heal`] or [`Busy::Inject`].
    taking: Extra,
    /// 0..1, by bites. Nothing but a cure brings it down.
    pub infection: f32,
    /// Put on the map by hand: stays until it is taken away, or until the next district.
    pub waypoint: Option<Vec2>,
    /// Bags that went to the hideout with the vans of this trip: nothing takes those away again.
    pub sent: Vec<Rarity>,
    /// Dollars found on this trip: kept by getting out, and only so.
    pub cash: u32,
    /// Which district this is.
    pub depth: u32,
    pub jobs: u32,
    /// Stands with the key at the van, and friends are not there yet.
    pub waiting: bool,
    pub perks: Perks,
    pub busy: Busy,
    /// 0..1 of what one is busy with.
    pub done: f32,
    /// How many seconds all of it takes.
    pub needs: f32,
    pub state: State,
    pub end: Option<End>,
    /// Who brought one down.
    pub by: Option<Who>,
    pub bleeds: f32,
    trigger: f32,
    let_go: bool,
    /// How much hotter the barrel strays, in radians.
    pub heat: f32,
    pub focus: f32,
    since_hurt: f32,
    xp: f32,
    /// What came from where, for the page after it.
    pub kills: u32,
    pub looters: u32,
    pub seconds: f32,
    /// What was counted on this trip for the challenges, what there was before it, and what is reached already.
    pub tally: Tally,
    before: Tally,
    steps: Vec<Step>,
    /// Level and XP one came with.
    from: (u32, u32),
    told_level: u32,
    waits: f32,
    rng: Rng,
}

/// What it costs to shoot at a citizen, and at a looter who meant well.
const FOLK_COSTS_XP: f32 = 100.0;
const LOOTER_COSTS_XP: f32 = 150.0;

/// How much more all is worth in this district.
pub fn worth(depth: u32) -> f32 {
    1.0 + 0.25 * (depth.max(1) - 1) as f32
}
fn begin(place: &Place, id: u8, start: usize) -> Vec2 {
    place.slide(place.starts[start % place.starts.len()] + [Vec2::ZERO, Vec2::X, Vec2::Y, Vec2::ONE][id as usize % 4] * 1.4)
}

impl Walker {
    pub fn new(place: &Place, kit: &Kit, id: u8, start: usize) -> Self {
        let (perks, clinic) = (kit.perks(), kit.built[Station::Clinic as usize]);
        let mut guns: [Option<Held>; SLOTS] = std::array::from_fn(|slot| kit.arm(slot).map(|arm| Held::new(arm, kit.left(slot))));
        if guns.iter().all(Option::is_none) {
            guns[0] = Some(Held::new(Arm::plain(SMG), None));
        }
        // (Side by side, not in one another.)
        let at = begin(place, id, start);
        let middle = Vec2::splat(place.town_metres() * 0.5) - at;
        let mut me = Self {
            id, at, vel: Vec2::ZERO, aim: middle.normalize_or(Vec2::Y) * 6.0, pitch: 0.0, outside: None, light: true, asks: None, agreed: false, home: None, walked: 0.0, health: perks.health, breath: BREATH_SECONDS * perks.breath, winded: false, drawn: guns.iter().position(Option::is_some).unwrap_or(0),
            guns, medkits: (2 + (clinic >= 3) as u8).min(MOST_MEDKITS), bags: Vec::new(), picked: None, swaps: false, keys: kit.takes_keys(), brought_keys: kit.takes_keys(), brought_ammo: kit.takes_ammo(), had_keys: 0, marked: None, left: [None; Extra::ALL.len()], drive: None, cures: 0, bandages: 1 + (clinic >= 1) as u8, doses: (clinic >= 2) as u8, taking: Extra::Medkit, infection: 0.0, holstered: false, waypoint: None, sent: Vec::new(), cash: 0, depth: 1, jobs: 0, waiting: false, perks, busy: Busy::No, done: 0.0, needs: 1.0, state: State::Up, end: None, by: None, bleeds: 0.0, trigger: 0.0, let_go: true, heat: 0.0, focus: 0.0, since_hurt: 99.0, xp: 0.0,
            kills: 0, looters: 0, seconds: 0.0, tally: default(), before: kit.tally, steps: Vec::new(), from: (kit.level, kit.xp), told_level: kit.level, waits: 0.0, rng: Rng::new(id as u64 + 77),
        };
        // (What came of scrap goes into the guns.)
        (0..me.brought_ammo + kit.worth(Station::Armory) as u32).for_each(|_| me.feed());
        me
    }
    pub fn yaw(&self) -> f32 {
        self.aim.x.atan2(self.aim.y)
    }
    pub fn held(&self) -> Option<&Held> {
        self.guns[self.drawn].as_ref()
    }
    fn arm(&self) -> Arm {
        self.held().map_or(Arm::plain(PISTOL), |h| h.arm)
    }
    /// All they have on them that others could use.
    pub fn load(&self) -> Load {
        // (Who is gone has laid down already what they had.)
        if self.state == State::Gone {
            return default();
        }
        let mut load = Load { bags: [0; 5], extras: Extra::ALL.map(|e| self.has(e)) };
        self.bags.iter().for_each(|b| load.bags[*b as usize] += 1);
        load
    }
    pub fn pose(&self) -> Pose {
        Pose { load: self.load(), at: self.at, yaw: self.yaw(), walked: self.walked, arm: self.arm(), state: self.state, busy: self.busy, health: self.health / self.perks.health, bags: self.bags.len() as u8, luck: self.perks.luck, key: self.keys > 0, infection: self.infection, locks: self.perks.locks, empty: self.holstered, waypoint: self.waypoint, light: self.light, rides: self.rides() }
    }
    /// Whether the way home is still to be seen.
    pub fn rides(&self) -> bool {
        self.home.is_some_and(|(way, t)| t < home::whole(way))
    }
    pub fn full_breath(&self) -> f32 {
        BREATH_SECONDS * self.perks.breath
    }
    /// What this trip is worth so far: less than nothing for who shoots at the harmless.
    pub fn xp(&self) -> i32 {
        self.xp as i32
    }
    /// The level one would have by now, and how far it is to the next, 0..1.
    pub fn level(&self) -> (u32, f32) {
        let (mut level, mut xp) = (self.from.0, self.from.1.saturating_add_signed(self.xp()));
        while level < crate::kit::TOP_LEVEL && xp >= crate::kit::need(level) {
            xp -= crate::kit::need(level);
            level += 1;
        }
        (level, (xp as f32 / crate::kit::need(level) as f32).min(1.0))
    }
    /// How far shots stray just now, in radians.
    pub fn spread(&self) -> f32 {
        let moving = (self.vel.length() / WALK).min(1.6);
        (self.arm().stats().spread * (1.0 + 0.5 * moving) * (1.0 - 0.5 * self.focus) + self.heat) * self.perks.spread
    }
    pub fn haul(&self) -> Haul {
        let alive = self.end == Some(End::Out);
        Haul { alive, bags: if alive { self.bags.clone() } else { Vec::new() }, xp: self.xp(), brought_keys: self.brought_keys, keys: self.keys, cash: if alive { self.cash } else { 0 }, ammo: self.brought_ammo, tally: self.tally }
    }
    /// All that counts for the challenges, this trip included.
    pub fn counted(&self) -> Tally {
        self.before.with(&self.tally)
    }
    /// What the gun in hand makes of a kill.
    fn feeds_on(&mut self, fx: &mut Vec<Fx>) {
        let most = self.perks.health;
        let Some(h) = &mut self.guns[self.drawn] else { return };
        match gun(h.arm.gun).power {
            Some(Power::Refill) => h.mag = h.arm.stats().mag,
            Some(Power::Leech) if self.state == State::Up => {
                self.health = self.health.max((self.health + LEECH_HEALTH).min(most));
                fx.push(Fx::Healed);
            }
            Some(Power::Midas) => self.cash += (MIDAS_DOLLARS * worth(self.depth)) as u32,
            _ => {}
        }
    }
    /// Takes XP away, and says how much that was. (No level is ever lost: what one had of this one is all there is to take.)
    fn lose(&mut self, xp: f32) -> u32 {
        let before = self.xp;
        self.xp = (before - xp * self.perks.xp * worth(self.depth)).max(-(self.from.1 as f32)).min(before);
        (before - self.xp).round() as u32
    }
    fn gain(&mut self, xp: f32) -> u32 {
        let xp = xp * self.perks.xp * worth(self.depth);
        self.xp += xp;
        xp as u32
    }
    /// What is so many further than what is chosen now: one bag after the other, and then the van key.
    pub fn choice(&self, further: i32) -> Option<Choice> {
        let all: Vec<Choice> = (0..self.bags.len()).map(Choice::Bag).chain((self.keys > 0).then_some(Choice::Key)).collect();
        let now = self.marked.map(|_| Choice::Key).or((!self.bags.is_empty()).then(|| Choice::Bag(self.chosen())));
        let now = now.and_then(|now| all.iter().position(|c| *c == now));
        let next = now.map_or(if further < 0 { -1 } else { 0 }, |i| i as i64 + further as i64);
        (!all.is_empty()).then(|| all[next.rem_euclid(all.len() as i64) as usize])
    }
    /// The bag that goes when one has to: what the player chose, or else the poorest.
    pub fn chosen(&self) -> usize {
        self.picked.filter(|i| *i < self.bags.len()).or_else(|| (0..self.bags.len()).min_by_key(|i| self.bags[*i])).unwrap_or(0)
    }
    pub fn has(&self, extra: Extra) -> u8 {
        match extra {
            Extra::Medkit => self.medkits,
            Extra::Cure => self.cures,
            Extra::Key => self.keys,
            Extra::Bandage => self.bandages,
            Extra::Dose => self.doses,
        }
    }
    fn count(&mut self, extra: Extra) -> &mut u8 {
        match extra {
            Extra::Medkit => &mut self.medkits,
            Extra::Cure => &mut self.cures,
            Extra::Key => &mut self.keys,
            Extra::Bandage => &mut self.bandages,
            Extra::Dose => &mut self.doses,
        }
    }
    /// Why taking it now would do nothing.
    pub fn useless(&self, extra: Extra) -> Option<&'static str> {
        match extra {
            _ if self.has(extra) == 0 => Some("NONE LEFT"),
            Extra::Medkit | Extra::Bandage if self.health >= self.perks.health => Some("YOU ARE NOT HURT"),
            Extra::Cure | Extra::Dose if self.infection <= 0.0 => Some("NO INFECTION"),
            _ => None,
        }
    }
    /// What a short press takes: the small one where that is enough, or where there is no big one.
    fn best(&self, heals: bool) -> Option<Extra> {
        let (small, big, enough) = if heals { (Extra::Bandage, Extra::Medkit, self.perks.health - self.health <= BANDAGE) } else { (Extra::Dose, Extra::Cure, self.infection <= DOSE) };
        let order = if enough { [small, big] } else { [big, small] };
        order.into_iter().find(|e| self.useless(*e).is_none())
    }
    /// Whether there is room for one more, and it is not the one just put down.
    fn takes(&self, extra: Extra) -> bool {
        self.has(extra) < Extra::MOST[extra as usize] && self.left[extra as usize].is_none()
    }
    /// Out of the van, in the next district: with all one had, and rested.
    pub fn arrive(&mut self, place: &Place, depth: u32, start: usize) {
        (self.at, self.vel, self.depth) = (begin(place, self.id, start), Vec2::ZERO, depth);
        self.aim = (Vec2::splat(place.town_metres() * 0.5) - self.at).normalize_or(Vec2::Y) * 6.0;
        (self.busy, self.done, self.waiting, self.drive) = (Busy::No, 0.0, false, None);
        (self.waypoint, self.outside) = (None, None);
        if self.state == State::Gone {
            return;
        }
        self.sent.append(&mut self.bags);
        self.picked = None;
        (self.state, self.health, self.breath) = (State::Up, self.perks.health, self.full_breath());
        self.medkits = (self.medkits + 1).min(MOST_MEDKITS);
        self.feed();
        self.gain(ONWARD_XP);
    }
    /// A magazine for every gun, but never more than twice what one set out with.
    fn feed(&mut self) {
        self.guns.iter_mut().flatten().for_each(|h| {
            let mag = h.arm.stats().mag;
            h.spare = (h.spare + mag.max(2)).min(mag * gun(h.arm.gun).spare_mags * 2);
        });
    }

    /// What one would give a friend who is infected so much: no big one if a small one will do.
    pub fn cure_for(&self, infection: f32) -> Option<Extra> {
        let order = if infection > DOSE { [Extra::Cure, Extra::Dose] } else { [Extra::Dose, Extra::Cure] };
        order.into_iter().find(|e| self.has(*e) > 0)
    }

    /// What E would do here.
    pub fn at_hand(&self, place: &Place, city: &City, others: &[(u8, Pose)]) -> Busy {
        let friend = others.iter().filter(|(_, p)| p.state == State::Down && !city.free).find(|(_, p)| place.reaches(self.at, p.at, REACH_METRES));
        if let Some((id, _)) = friend {
            return Busy::Raise(*id);
        }
        let near = |at: Vec2| at.distance(self.at);
        // (Walls are in the way of hands.)
        let reach = |at: Vec2, metres: f32| place.reaches(self.at, at, metres);
        // (Who is nearly lost comes first; who was only scratched, after all there is to find here.)
        let sick = |least: f32| others.iter().filter(|(id, p)| *id != self.id && !city.free && p.state == State::Up && p.infection >= least && self.cure_for(p.infection).is_some()).find(|(_, p)| reach(p.at, REACH_METRES)).map(|(id, _)| Busy::Cure(*id));
        if let Some(cure) = sick(URGENT) {
            return cure;
        }
        if self.cure_for(1.0).is_some() && let Some(id) = city.bodies.iter().filter(|b| reach(b.at, REACH_METRES + 0.4)).find_map(|b| b.player) {
            return Busy::Cure(id);
        }
        let rescue = city.job.task == Task::Rescue && !city.job.paid;
        if rescue && self.outside.is_none() && reach(city.job.sites[STREET_DOOR], ENTER_METRES) {
            return Busy::Enter;
        }
        if let Some((site, _)) = city.job.open().find(|(_, at)| reach(*at, REACH_METRES + 0.3)) {
            return Busy::Job(site as u8);
        }
        if place.vault_is_shut() && near(place.vault.door_at) < DOOR_METRES {
            return Busy::Drill;
        }
        if self.outside.is_some() {
            if let Some(door) = place.door_at_hand(self.at, KICK_METRES) {
                return Busy::Kick(door as u8);
            }
            if near(place.house.front) < ENTER_METRES {
                return Busy::Exit;
            }
        }
        let drop = city.drops.iter().filter(|d| matches!(d.loot, Loot::Bag(_)) && reach(d.at, REACH_METRES)).min_by(|a, b| near(a.at).total_cmp(&near(b.at)));
        if let Some(d) = drop {
            return Busy::Take(d.id);
        }
        let spot = place.spots.iter().enumerate().filter(|(i, s)| !city.is_open(*i) && self.perks.opens(s.find.lock()) && reach(s.at, REACH_METRES + 0.5)).min_by(|a, b| near(a.1.at).total_cmp(&near(b.1.at)));
        spot.map(|(i, _)| Busy::Search(i as u16)).or_else(|| sick(0.01)).unwrap_or(Busy::No)
    }
    /// Something in reach that stays shut for who has not learnt to open it.
    pub fn locked_out(&self, place: &Place, city: &City) -> Option<usize> {
        let near = |i: usize| place.spots[i].at.distance(self.at);
        (0..place.spots.len()).filter(|i| place.reaches(self.at, place.spots[*i].at, REACH_METRES + 0.5) && !city.is_open(*i) && !self.perks.opens(place.spots[*i].find.lock())).min_by(|a, b| near(*a).total_cmp(&near(*b)))
    }
    pub fn at_exit(&self, place: &Place) -> Option<usize> {
        place.exits.iter().position(|e| e.at.distance(self.at) < EXIT_METRES)
    }

    /// Whether a way out takes this player now: vans want a key.
    pub fn leads(&self, way: Way) -> bool {
        way == Way::Sewer || self.keys > 0
    }

    pub fn step(&mut self, place: &Place, city: &City, others: &[(u8, Pose)], hands: &Hands, dt: f32) -> (Vec<Fx>, Vec<Did>) {
        let (mut fx, mut dids) = (Vec::new(), Vec::new());
        if self.state == State::Gone {
            if let Some((way, t)) = &mut self.home {
                let seen = (hands.touch || hands.fire) && *t > home::SKIP_AFTER_SECONDS;
                *t = if seen { t.max(home::whole(*way)) } else { *t + dt };
            }
            return (fx, dids);
        }
        // (Still in the van, or on the road.)
        if city.ride > 0.0 {
            if (hands.touch || hands.fire) && city.ride < RIDE_SECONDS - SKIP_AFTER_SECONDS {
                dids.push(Did::Skip);
            }
            return (fx, dids);
        }
        self.seconds += dt;
        self.since_hurt += dt;
        self.waits -= dt;

        // (Somebody else moves these feet now.)
        if self.state == State::Turned {
            if let Some(b) = city.turned(self.id) {
                (self.vel, self.at, self.aim) = (Vec2::ZERO, b.at, crate::shots::ahead(b.yaw) * 3.0);
            }
            if city.time > LOCKDOWN_SECONDS || !others.iter().any(|(_, p)| p.state == State::Up) {
                self.die(&mut fx, &mut dids);
            }
            return (fx, dids);
        }

        // (A question stands before everything else.)
        self.asks = self.asks.filter(|_| self.state == State::Up && self.outside.is_some());
        let still = Hands::default();
        let hands = if let Some(ask) = self.asks {
            if hands.touch {
                self.asks = None;
                match ask {
                    Ask::Free => (self.agreed, self.busy, self.done) = (true, Busy::Job(HOSTAGE as u8), 0.0),
                    Ask::Back => self.come_out(&mut fx),
                }
            } else if hands.heal {
                self.asks = None;
                fx.push(Fx::Declined);
            }
            &still
        } else {
            hands
        };
        if hands.light && self.outside.is_some() {
            self.light = !self.light;
            fx.push(Fx::Light(self.light));
        }

        // The crosshair.
        self.aim = hands.point.unwrap_or(self.aim + hands.aim);
        let far = self.aim.length().clamp(AIM_METRES.0, AIM_METRES.1 + 5.0 * hands.focus as u8 as f32);
        self.aim = self.aim.normalize_or(Vec2::Y) * far;
        self.pitch = if self.outside.is_some() { hands.pitch.unwrap_or(self.pitch).clamp(-MOST_PITCH, MOST_PITCH) } else { 0.0 };

        if self.state == State::Down {
            self.vel = Vec2::ZERO;
            self.bleeds -= dt;
            // (Whoever has nobody left to help them is not kept waiting.)
            if self.bleeds <= 0.0 || !others.iter().any(|(_, p)| p.state == State::Up) {
                self.die(&mut fx, &mut dids);
            }
            return (fx, dids);
        }
        let level = self.level().0;
        if level > self.told_level {
            self.told_level = level;
            fx.push(Fx::Level(level));
        }
        self.tally.add(Count::Deepest, self.depth);
        for step in reached(&self.before, &self.counted()).into_iter().filter(|s| !self.steps.contains(s)).collect::<Vec<_>>() {
            self.steps.push(step);
            fx.push(Fx::Step(step));
        }

        self.act(place, city, others, hands, dt, &mut fx, &mut dids);
        self.walk(place, hands, dt, &mut fx, &mut dids);
        self.shoot(place, hands, dt, &mut fx, &mut dids);

        if self.since_hurt > HEALS_AFTER_SECONDS / self.perks.rest && self.health < self.perks.health * HEALS_TO {
            self.health += HEALS_PER_SECOND * self.perks.heal * dt;
        }
        if city.time > LOCKDOWN_SECONDS {
            self.die(&mut fx, &mut dids);
        }
        (fx, dids)
    }

    fn walk(&mut self, place: &Place, hands: &Hands, dt: f32, fx: &mut Vec<Fx>, dids: &mut Vec<Did>) {
        let full = self.full_breath();
        let runs = hands.run && !self.winded && !hands.fire && !hands.focus && hands.step.length() > 0.3 && matches!(self.busy, Busy::No | Busy::Reload | Busy::Leave);
        // (With both hands free one runs like nobody with a gun does.)
        let (faster, tires) = if self.holstered { (FREE_PACE, FREE_BREATH) } else { (1.0, 1.0) };
        self.breath = if runs { self.breath - dt * tires } else { (self.breath + dt * 0.8 * self.perks.rest).min(full) };
        self.winded = self.breath <= 0.0 || self.winded && self.breath < full * 0.3;
        self.focus += ((hands.focus as u8 as f32) - self.focus) * (dt * 10.0).min(1.0);
        let weight = if self.holstered { 1.0 } else { 1.0 - gun(self.arm().gun).weight };
        let pace = match self.busy {
            Busy::Heal | Busy::Inject => 0.45,
            _ => 1.0,
        } * if runs { RUN * faster } else { WALK * (1.0 - 0.42 * self.focus) } * weight * self.perks.pace;
        self.vel += (hands.step.clamp_length_max(1.0) * pace - self.vel) * (dt * 12.0).min(1.0);
        let was = self.at;
        self.at = place.slide(self.at + self.vel * dt);
        let before = self.walked;
        self.walked += was.distance(self.at);
        // (As far apart as the feet one sees come down: half of both their steps.)
        let step = crate::people::stride(if runs { RUN } else { WALK }) * 0.5;
        if (self.walked / step).floor() > (before / step).floor() {
            fx.push(Fx::Foot(runs));
            if runs {
                dids.push(Did::Noise(11.0 * self.perks.loud));
            }
        }
    }

    /// What hands do beside shooting.
    #[expect(clippy::too_many_arguments, reason = "hands reach everywhere")]
    fn act(&mut self, place: &Place, city: &City, others: &[(u8, Pose)], hands: &Hands, dt: f32, fx: &mut Vec<Fx>, dids: &mut Vec<Did>) {
        for left in &mut self.left {
            *left = left.filter(|at| at.distance(self.at) < LEFT_METRES);
        }
        // What lies on the ground and weighs nothing is just picked up.
        if self.waits < 0.0 && let Some(d) = city.drops.iter().find(|d| place.reaches(self.at, d.at, 1.2) && (d.loot == Loot::Ammo || Extra::ALL.iter().any(|e| e.loot() == d.loot && self.takes(*e)))) {
            self.waits = 0.4;
            dids.push(Did::Take(d.id));
        }
        // One bag after the other, and then the key, as it stands on the screen from left to right.
        self.marked = self.marked.filter(|m| self.has(*m) > 0);
        // (With nothing chosen yet, dropping only chooses: so nobody loses a key by mistake.)
        let blind = hands.lay && self.marked.is_none() && self.bags.is_empty();
        if (hands.pick != 0 || blind) && let Some(next) = self.choice(hands.pick) {
            (self.picked, self.marked) = match next {
                Choice::Bag(i) => (Some(i), None),
                Choice::Key => (None, Some(Extra::Key)),
            };
            fx.push(Fx::Picks);
        }
        let hands = &Hands { lay: hands.lay && !blind, ..*hands };
        if let Some(extra) = hands.drop.filter(|e| self.has(*e) == 0) {
            fx.push(Fx::Useless(extra));
        } else if let Some(extra) = hands.drop.or(self.marked.filter(|_| hands.lay)) {
            *self.count(extra) -= 1;
            // (Whoever drops the one they are using does not get to use it too.)
            if matches!(self.busy, Busy::Heal | Busy::Inject) && self.taking == extra && self.has(extra) == 0 {
                self.busy = Busy::No;
            }
            self.left[extra as usize] = Some(self.at);
            self.marked = self.marked.filter(|m| self.has(*m) > 0);
            dids.push(Did::Lay(vec![extra.loot()]));
            fx.push(Fx::LaidExtra(extra));
        } else if hands.lay && !self.bags.is_empty() {
            let rarity = self.bags.remove(self.chosen());
            self.picked = None;
            dids.push(Did::Lay(vec![Loot::Bag(rarity)]));
            fx.push(Fx::Laid(rarity));
        }
        // The van, or the manhole.
        let exit = self.at_exit(place).map(|i| place.exits[i]).filter(|e| self.leads(e.way));
        self.waiting = false;
        let here = self.at_hand(place, city, others);
        // A van asks where to; a sewer only leads home.
        let asked = match exit {
            Some(e) if e.way == Way::Van && hands.home => Some(Drive::Home),
            Some(e) if e.way == Way::Van && hands.touch && here == Busy::No => Some(Drive::Onward),
            Some(_) => self.drive,
            None => None,
        };
        if asked != self.drive && self.busy == Busy::Leave {
            self.busy = Busy::No;
        }
        self.drive = asked;
        if let Some(e) = exit && self.busy == Busy::No && (e.way == Way::Sewer || self.drive.is_some()) {
            (self.busy, self.done) = (Busy::Leave, 0.0);
            fx.push(Fx::Calls);
            dids.push(Did::Calls(if e.way == Way::Van { VAN.1 } else { SEWER.1 }));
        }
        // (The hostage stays where they are as long as somebody could stop that.)
        let held = if matches!(here, Busy::Job(_)) && city.job.task == Task::Rescue { city.captors(place) } else { 0 };
        if held > 0 {
            if hands.touch {
                fx.push(Fx::Held(held));
            }
        } else if hands.touch && matches!(here, Busy::Job(_)) && city.job.task == Task::Rescue && self.busy != here {
            (self.asks, self.agreed, self.busy) = (Some(Ask::Free), false, Busy::No);
            fx.push(Fx::Asks);
        } else if hands.touch && here != Busy::No && !matches!(self.busy, Busy::Search(_) | Busy::Take(_) | Busy::Raise(_) | Busy::Job(_) | Busy::Drill | Busy::Cure(_) | Busy::Enter | Busy::Exit | Busy::Kick(_)) {
            (self.busy, self.done) = (here, 0.0);
            if here == Busy::Drill {
                fx.push(Fx::Drills);
                dids.push(Did::Drills);
            }
        }
        if hands.touch && here == Busy::No && exit.is_none() && self.locked_out(place, city).is_some() {
            fx.push(Fx::Locked);
        }
        // (A pad has no button left for cures: the one for medkits takes them, if that is meant or needed more.)
        let instead = self.infection >= WORTH_A_CURE && (self.medkits + self.bandages == 0 || self.health >= self.perks.health);
        let cure = self.best(false).filter(|_| hands.cure || hands.heal && instead);
        let wants = hands.take.or(cure).or_else(|| self.best(true).filter(|_| hands.heal));
        if let Some(extra) = wants && matches!(self.busy, Busy::No | Busy::Reload | Busy::Leave) {
            if self.useless(extra).is_some() {
                fx.push(Fx::Useless(extra));
            } else {
                (self.busy, self.done, self.taking) = (if extra.heals() { Busy::Heal } else { Busy::Inject }, 0.0, extra);
            }
        }
        let seconds = match self.busy {
            Busy::No => return,
            Busy::Search(spot) => {
                if !hands.holds || here != self.busy {
                    self.busy = Busy::No;
                    return;
                }
                place.spots[spot as usize].find.seconds() / self.perks.quick(place.spots[spot as usize].find.lock())
            }
            Busy::Kick(_) => KICK_SECONDS,
            Busy::Take(_) | Busy::Raise(_) | Busy::Job(_) | Busy::Drill | Busy::Cure(_) | Busy::Enter | Busy::Exit => {
                let by_itself = self.agreed && matches!(self.busy, Busy::Job(_));
                if !hands.holds && !by_itself || here != self.busy {
                    (self.busy, self.agreed) = (Busy::No, false);
                    return;
                }
                match here {
                    Busy::Raise(_) => RAISE_SECONDS,
                    Busy::Cure(_) => CURE_SECONDS,
                    Busy::Job(_) => WORK_SECONDS,
                    Busy::Drill => DRILL_SECONDS,
                    Busy::Enter | Busy::Exit => ENTER_SECONDS,
                    _ if self.bags.len() >= self.perks.bags => SWAP_SECONDS,
                    _ => TAKE_SECONDS,
                }
            }
            Busy::Heal | Busy::Inject => {
                if hands.fire {
                    self.busy = Busy::No;
                    return;
                }
                self.taking.seconds(&self.perks)
            }
            Busy::Reload => self.arm().stats().reload_seconds * self.perks.reload,
            Busy::Leave => {
                let Some(e) = exit else {
                    self.busy = Busy::No;
                    return;
                };
                // (The van goes on with everybody, and does not leave friends standing.)
                let away = |p: &Pose| p.state == State::Turned || p.state == State::Up && p.at.distance(e.at) > EXIT_METRES;
                if self.drive == Some(Drive::Onward) && !city.free && others.iter().any(|(_, p)| away(p)) {
                    (self.done, self.waiting) = (0.0, true);
                    return;
                }
                if e.way == Way::Van { VAN.0 } else { SEWER.0 }
            }
        };
        self.needs = seconds;
        self.done += dt / seconds.max(0.05);
        if self.done < 1.0 {
            return;
        }
        match std::mem::replace(&mut self.busy, Busy::No) {
            Busy::Search(spot) => {
                let xp = self.gain(if place.spots[spot as usize].find.lock().is_some() { LOCK_XP } else { SEARCH_XP });
                fx.push(Fx::Xp(xp));
                dids.push(Did::Open(spot));
            }
            Busy::Take(drop) => {
                self.swaps = self.bags.len() >= self.perks.bags;
                dids.push(Did::Take(drop));
            }
            Busy::Job(site) => dids.push(Did::Job(site)),
            Busy::Drill => {
                self.tally.add(Count::Vaults, 1);
                let xp = self.gain(VAULT_XP);
                fx.push(Fx::Xp(xp));
                dids.push(Did::Breach);
            }
            Busy::Kick(door) => dids.push(Did::Kick(door)),
            Busy::Enter => {
                self.outside = Some(self.at);
                self.at = place.slide(place.house.entry + Vec2::X * [0.0, 0.8, -0.8, 1.6][self.id as usize % 4]);
                // (The front door is behind one.)
                (self.vel, self.aim, self.pitch) = (Vec2::ZERO, Vec2::NEG_Y * 6.0, 0.0);
                fx.push(Fx::Inside(true));
            }
            Busy::Exit => self.come_out(fx),
            Busy::Raise(friend) => {
                dids.push(Did::Raise(friend));
                let xp = self.gain(RAISE_XP);
                fx.push(Fx::Xp(xp));
            }
            Busy::Cure(friend) => {
                let infection = others.iter().find(|(id, p)| *id == friend && p.state == State::Up).map_or(1.0, |(_, p)| p.infection);
                let extra = self.cure_for(infection).unwrap_or(Extra::Cure);
                *self.count(extra) = self.has(extra).saturating_sub(1);
                dids.push(Did::Cures(friend, extra == Extra::Dose));
                let xp = self.gain(CURE_XP);
                fx.push(Fx::Xp(xp));
                fx.push(Fx::Cures);
            }
            Busy::Inject => {
                let extra = self.taking;
                *self.count(extra) = self.has(extra).saturating_sub(1);
                // (Less than a percent is nothing any more.)
                self.infection = if extra == Extra::Dose && self.infection - DOSE > 0.01 { self.infection - DOSE } else { 0.0 };
                fx.push(if self.infection > 0.0 { Fx::Eased } else { Fx::Cleansed });
            }
            Busy::Heal => {
                let extra = self.taking;
                *self.count(extra) = self.has(extra).saturating_sub(1);
                self.health = (self.health + if extra == Extra::Bandage { BANDAGE } else { MEDKIT }).min(self.perks.health);
                fx.push(Fx::Healed);
            }
            Busy::Reload => {
                if let Some(h) = &mut self.guns[self.drawn] {
                    let more = (h.arm.stats().mag - h.mag).min(h.spare);
                    (h.mag, h.spare) = (h.mag + more, h.spare - more);
                }
                fx.push(Fx::Loaded);
            }
            Busy::Leave if self.drive == Some(Drive::Onward) => {
                self.keys = self.keys.saturating_sub(1);
                dids.push(Did::Drive(self.depth));
            }
            Busy::Leave => {
                (self.state, self.end) = (State::Gone, Some(End::Out));
                self.home = exit.map(|e| (e.way, 0.0));
                self.xp += self.xp.max(0.0) * OUT_BONUS;
                fx.push(Fx::Out);
            }
            Busy::No => {}
        }
        self.done = 0.0;
    }

    fn shoot(&mut self, place: &Place, hands: &Hands, dt: f32, fx: &mut Vec<Fx>, dids: &mut Vec<Did>) {
        self.trigger -= dt;
        self.heat *= 1.0 - (dt * 4.5).min(1.0);
        // All of them away; and whoever wants to shoot has one out again.
        let free = matches!(self.busy, Busy::No | Busy::Leave | Busy::Reload);
        if self.holstered {
            if free && (hands.holster || hands.fire || hands.focus || hands.reload || hands.next || hands.draw.is_some_and(|s| self.guns[s].is_some())) {
                (self.holstered, self.trigger, self.let_go) = (false, DRAW_SECONDS, true);
                self.drawn = hands.draw.filter(|s| self.guns[*s].is_some()).unwrap_or(self.drawn);
                fx.push(Fx::Draw);
            }
            return;
        }
        if hands.holster && free {
            (self.holstered, self.heat) = (true, 0.0);
            if self.busy == Busy::Reload {
                self.busy = Busy::No;
            }
            fx.push(Fx::Holsters);
            return;
        }
        // Another gun.
        let next = || (1..SLOTS).map(|i| [0, 1, SIDE][(self.drawn + i) % SLOTS]).find(|s| self.guns[*s].is_some());
        let draw = hands.draw.filter(|s| self.guns[*s].is_some()).or_else(|| hands.next.then(next).flatten()).filter(|s| *s != self.drawn);
        if let Some(slot) = draw {
            (self.drawn, self.trigger, self.heat) = (slot, 0.3, 0.0);
            if self.busy == Busy::Reload {
                self.busy = Busy::No;
            }
            fx.push(Fx::Draw);
        }
        let (at, yaw, reach, spread) = (self.at, self.yaw(), self.aim.length(), self.spread());
        let Some(h) = &mut self.guns[self.drawn] else { return };
        let (g, stats) = (gun(h.arm.gun), h.arm.stats());
        let loads = self.busy == Busy::Reload;
        let empty = h.mag == 0;
        if !loads && free && h.spare > 0 && h.mag < stats.mag && (hands.reload || empty && self.trigger < 0.0) {
            // (The van does not drive off for that.)
            if self.busy == Busy::No {
                (self.busy, self.done) = (Busy::Reload, 0.0);
            } else {
                let more = (stats.mag - h.mag).min(h.spare);
                (h.mag, h.spare, self.trigger) = (h.mag + more, h.spare - more, stats.reload_seconds * self.perks.reload);
            }
            fx.push(Fx::Reload);
            return;
        }
        let pulls = hands.fire && (g.auto || self.let_go);
        self.let_go = !hands.fire;
        if !pulls || self.trigger > 0.0 || !free {
            // (Pressed a little early is meant all the same.)
            self.let_go |= hands.fire && self.trigger > 0.0 && self.trigger < 0.12;
            return;
        }
        if empty {
            self.trigger = 0.3;
            fx.push(Fx::Click);
            return;
        }
        if loads {
            self.busy = Busy::No;
        }
        h.mag -= 1;
        self.trigger = (self.trigger + 1.0 / g.per_second).max(0.5 / g.per_second);
        let fire = Fire { at: muzzle(place, at, yaw), yaw, reach, arm: h.arm, spread, seed: self.rng.next_u64() as u32, rise: self.outside.map(|_| self.pitch.tan()) };
        self.heat = (self.heat + stats.kick).min(0.16);
        fx.push(Fx::Fire(fire));
        dids.push(Did::Fire(fire));
    }

    fn die(&mut self, fx: &mut Vec<Fx>, dids: &mut Vec<Did>) {
        (self.state, self.end, self.busy) = (State::Gone, Some(End::Dead), Busy::No);
        self.had_keys = self.keys;
        dids.push(Did::Lay(self.bags.iter().map(|bag| Loot::Bag(*bag)).chain((0..self.keys).map(|_| Loot::Key)).collect()));
        self.keys = 0;
        fx.push(Fx::Dead);
    }

    /// Out of the house: there again where one went in.
    fn come_out(&mut self, fx: &mut Vec<Fx>) {
        (self.asks, self.agreed) = (None, false);
        if let Some(at) = self.outside.take() {
            (self.at, self.vel, self.pitch, self.busy) = (at, Vec2::ZERO, 0.0, Busy::No);
            fx.push(Fx::Inside(false));
        }
    }

    /// Themselves again, after a cure. A small one leaves some of it in them.
    fn back(&mut self, small: bool, fx: &mut Vec<Fx>) {
        (self.state, self.health, self.since_hurt, self.by) = (State::Up, self.health.max(self.perks.health * 0.5), 0.0, None);
        self.infection = if small { 1.0 - DOSE } else { 0.0 };
        fx.push(Fx::Cured);
    }

    /// What everyone was told, as far as it is about this player.
    pub fn hear(&mut self, news: &News, others: &[(u8, Pose)], friends: bool) -> (Vec<Fx>, Vec<Did>) {
        let (mut fx, mut dids) = (Vec::new(), Vec::new());
        let me = Who::Player(self.id);
        // (What is too much for one alone counts for the whole team.)
        if let News::Died { by: Some(by), kind: Some(kind @ (Kind::Nest | Kind::Boss)), .. } = news
            && self.state != State::Gone && (*by == me || friends && matches!(by, Who::Player(_)))
        {
            self.tally.add(if *kind == Kind::Nest { Count::Nests } else { Count::Bosses }, 1);
        }
        match news {
            News::Hurt { who, amount, by, at, bite } if *who == me && self.state == State::Up => {
                // (Who lives here shoots at many things, and not as well as they think.)
                let amount = &(amount * if matches!(by, Who::Body(_)) { MERCY } else { 1.0 });
                self.health -= amount;
                self.since_hurt = 0.0;
                fx.push(Fx::Hurt { amount: *amount, from: *at });
                if matches!(self.busy, Busy::Search(_) | Busy::Raise(_) | Busy::Job(_) | Busy::Cure(_) | Busy::Enter | Busy::Exit) {
                    self.busy = Busy::No;
                }
                if *bite {
                    let before = self.infection;
                    self.infection = (before + amount / INFECTS_HEALTH).min(1.0);
                    fx.extend(INFECTION_WARNS.iter().rposition(|w| before < *w && self.infection >= *w).map(Fx::Infected));
                }
                // (A hair less than all of it: many small bites do not add up to the last digit.)
                let turns = self.infection > 0.999;
                if turns || self.health <= 0.0 {
                    (self.health, self.by) = (0.0, Some(*by));
                    dids.push(Did::Falls(Some(*by)));
                    let helped = friends && others.iter().any(|(_, p)| p.state == State::Up);
                    if turns && helped {
                        // (All they carry stays on them.)
                        (self.state, self.busy, self.drive) = (State::Turned, Busy::No, None);
                        dids.push(Did::Turns);
                        fx.push(Fx::Turned);
                    } else if turns && self.cures > 0 {
                        // Nobody else is there to do it: with the last strength, into one's own arm.
                        self.cures -= 1;
                        self.back(false, &mut fx);
                    } else if helped {
                        (self.state, self.bleeds, self.busy) = (State::Down, BLEEDS_SECONDS, Busy::No);
                        fx.push(Fx::Falls);
                    } else {
                        self.die(&mut fx, &mut dids);
                    }
                }
            }
            News::Hurt { by, who, .. } if *by == me && *who != me => fx.push(Fx::Struck(false)),
            News::Died { by: Some(by), who, kind, .. } if *by == me && *who != me => {
                fx.push(Fx::Struck(true));
                // (Another player is worth as much as a rival; a citizen is worth nothing.)
                let xp = kind.map_or(90, |k| k.xp());
                if xp > 0 {
                    self.kills += 1;
                    self.looters += (*kind == Some(crate::city::Kind::Looter)) as u32;
                    self.tally.kill(*kind, self.arm().gun);
                    self.feeds_on(&mut fx);
                    let xp = self.gain(xp as f32);
                    fx.push(Fx::Xp(xp));
                }
            }
            // (Shots at the harmless cost more than any of them is worth.)
            News::Wronged(id, kind) if *id == self.id => {
                let xp = self.lose(if *kind == crate::city::Kind::Folk { FOLK_COSTS_XP } else { LOOTER_COSTS_XP });
                fx.push(Fx::Wronged(*kind, xp));
            }
            News::Done(_) if self.state != State::Gone => {
                self.jobs += 1;
                self.tally.add(Count::Jobs, 1);
                let xp = self.gain(PAY);
                fx.extend([Fx::Done, Fx::Xp(xp)]);
                // (The hostage is free. Who said yes to that is out; whoever else is in there is asked first.)
                if self.agreed || self.state != State::Up {
                    self.come_out(&mut fx);
                } else if self.outside.is_some() {
                    self.asks = Some(Ask::Back);
                    fx.push(Fx::Asks);
                }
            }
            News::Cured(id, at, small) if *id == self.id && self.state == State::Turned => {
                self.at = *at;
                self.back(*small, &mut fx);
            }
            News::Eased(id, small) if *id == self.id && self.state == State::Up => {
                self.infection = if *small && self.infection - DOSE > 0.01 { self.infection - DOSE } else { 0.0 };
                fx.push(if self.infection > 0.0 { Fx::Eased } else { Fx::Cleansed });
            }
            // (The line was broken for too long: others may have it all by now.)
            News::Emptied(id) if *id == self.id && self.state != State::Gone => {
                self.bags.clear();
                (self.picked, self.marked) = (None, None);
                Extra::ALL.into_iter().for_each(|e| *self.count(e) = 0);
                fx.push(Fx::Emptied);
            }
            News::Nest(_, 0) if self.state != State::Gone => {
                let xp = self.gain(NESTS_XP);
                fx.push(Fx::Xp(xp));
            }
            News::Raised(id) if *id == self.id && self.state == State::Down => {
                (self.state, self.health, self.since_hurt) = (State::Up, self.perks.health * 0.4, 0.0);
                fx.push(Fx::Raised);
            }
            News::Opened { by: Some(by), loot, .. } | News::Took { by, loot, .. } if *by == self.id => {
                // (Not for one that was lying around: it would pay each time it is put down and taken again.)
                if let (News::Opened { .. }, Loot::Bag(rarity)) = (news, loot) {
                    let xp = self.gain(BAG_XP * (1 + *rarity as usize) as f32);
                    fx.push(Fx::Xp(xp));
                }
                match loot {
                    Loot::Nothing => {}
                    Loot::Ammo => self.feed(),
                    Loot::Key if self.keys >= KEYS_ALONG || self.state != State::Up => dids.push(Did::Lay(vec![Loot::Key])),
                    Loot::Key => self.keys += 1,
                    Loot::Cure if self.cures < MOST_CURES && self.state == State::Up => self.cures += 1,
                    Loot::Cure => dids.push(Did::Lay(vec![Loot::Cure])),
                    Loot::Medkit if self.medkits < MOST_MEDKITS => self.medkits += 1,
                    Loot::Medkit => dids.push(Did::Lay(vec![Loot::Medkit])),
                    Loot::Bandage if self.bandages < MOST_BANDAGES => self.bandages += 1,
                    Loot::Bandage => dids.push(Did::Lay(vec![Loot::Bandage])),
                    Loot::Dose if self.doses < MOST_DOSES && self.state == State::Up => self.doses += 1,
                    Loot::Dose => dids.push(Did::Lay(vec![Loot::Dose])),
                    Loot::Goods(xp) => {
                        self.gain(*xp as f32);
                        self.cash += crate::city::cash(*xp, self.depth);
                    }
                    Loot::Bag(rarity) if self.bags.len() < self.perks.bags && self.state == State::Up => self.bags.push(*rarity),
                    // One for another.
                    Loot::Bag(rarity) if self.swaps && matches!(news, News::Took { .. }) && self.state == State::Up => {
                        let i = self.chosen();
                        let old = std::mem::replace(&mut self.bags[i], *rarity);
                        (self.swaps, self.picked) = (false, None);
                        dids.push(Did::Lay(vec![Loot::Bag(old)]));
                        fx.push(Fx::Laid(old));
                    }
                    Loot::Bag(rarity) => {
                        dids.push(Did::Lay(vec![Loot::Bag(*rarity)]));
                        fx.push(Fx::Full);
                        return (fx, dids);
                    }
                }
                fx.push(Fx::Found(*loot));
            }
            _ => {}
        }
        (fx, dids)
    }
}

/// Plays by itself: for tests, and to watch.
#[derive(Default)]
pub struct Autopilot {
    finder: Finder,
    way: Vec<Vec2>,
    again: f32,
    spot: Option<usize>,
    bored: Vec<usize>,
    /// Where to next in the house, and for how long that stands.
    inside: (Vec2, f32),
    was: Vec2,
    stuck: f32,
}

impl Autopilot {
    /// In the house: to every shut door one gets to, then to whoever is left, and then to the hostage.
    fn in_house(&mut self, me: &Walker, place: &Place, city: &City) -> Vec2 {
        const AGAIN_SECONDS: f32 = 1.0;
        if me.seconds < self.inside.1 {
            return self.inside.0;
        }
        let h = &place.house;
        let mut sides: Vec<Vec2> = (0..h.doors.len()).filter(|i| place.is_shut(*i)).flat_map(|i| [1.0, -1.0].map(|s| h.doors[i].at + h.doors[i].through() * s)).collect();
        sides.sort_by(|a, b| a.distance(me.at).total_cmp(&b.distance(me.at)));
        let door = sides.into_iter().find(|to| to.distance(me.at) < 0.6 || self.finder.way(place, me.at, *to).last().is_some_and(|end| end.distance(*to) < 0.9 && place.sees(*end, *to)));
        let captor = || city.bodies.iter().filter(|b| b.mood != crate::city::Mood::Dead && place.in_house(b.at)).map(|b| b.at).min_by(|a, b| a.distance(me.at).total_cmp(&b.distance(me.at)));
        // (They may stand close to a table: then to where one fits, on their side of the wall.)
        let beside = |at: Vec2| (0..48).map(|i| at + crate::shots::ahead(i as f32 * 0.785) * (i / 8) as f32 * 0.4).find(|p| place.fits_at(*p) && place.sees(*p, at)).unwrap_or(at);
        let to = door.or_else(|| captor().map(beside)).unwrap_or(h.hostage);
        self.inside = (to, me.seconds + AGAIN_SECONDS);
        to
    }

    pub fn hands(&mut self, me: &Walker, place: &Place, city: &City, others: &[(u8, Pose)], dt: f32) -> Hands {
        if me.asks.is_some() {
            return Hands { touch: true, ..default() };
        }
        let mut hands = Hands::default();
        self.again -= dt;
        let foe = city
            .bodies
            .iter()
            .filter(|b| b.mood != crate::city::Mood::Dead && b.kind != crate::city::Kind::Folk && b.at.distance(me.at) < 19.0 && place.clear_shot(me.at, b.at))
            .min_by(|a, b| a.at.distance(me.at).total_cmp(&b.at.distance(me.at)));
        if let Some(b) = foe {
            hands.point = Some(b.at - me.at);
            hands.fire = !((me.seconds * 9.0) as u32).is_multiple_of(3);
            hands.focus = true;
        }
        hands.heal = me.health < me.perks.health * 0.5;
        hands.cure = me.infection > 0.5;
        // Home with what it has, or something new to look through.
        let full = me.bags.len() >= me.perks.bags || city.time > LOCKDOWN_SECONDS * 0.6;
        let friend = others.iter().find(|(_, p)| !city.free && (p.state == State::Down || p.state == State::Turned && me.cures > 0)).map(|(_, p)| p.at);
        let goal = if me.outside.is_some() {
            Some(self.in_house(me, place, city))
        } else if let Some(at) = friend {
            Some(at)
        } else if full {
            // (On, as long as it goes well.)
            let on = me.keys > 0 && me.depth < 3;
            place.exits.iter().filter(|e| (e.way == Way::Van) == on).map(|e| e.at).min_by(|a, b| a.distance(me.at).total_cmp(&b.distance(me.at)))
        } else if let Some(at) = city.job.marks().first().filter(|_| city.seed.is_multiple_of(2) && me.seconds > 25.0) {
            Some(*at)
        } else {
            if self.spot.is_none_or(|s| city.is_open(s) || self.bored.contains(&s)) {
                let far = |s: &usize| place.spots[*s].at.distance(me.at) * if place.spots[*s].find == crate::place::Find::Bag { 0.5 } else { 1.0 };
                self.spot = (0..place.spots.len()).filter(|s| *s < place.street_spots && place.spots[*s].find != Find::Strongbox && me.perks.opens(place.spots[*s].find.lock()) && !city.is_open(*s) && !self.bored.contains(s)).min_by(|a, b| far(a).total_cmp(&far(b)));
                self.again = 0.0;
            }
            self.spot.map(|s| place.spots[s].at)
        };
        let Some(goal) = goal else { return hands };
        self.stuck = if me.at.distance(self.was) > 1.0 { self.was = me.at; 0.0 } else { self.stuck + dt };
        if self.stuck > 12.0 && let Some(s) = self.spot.take() {
            self.bored.push(s);
            self.stuck = 0.0;
        }
        if self.again <= 0.0 {
            self.again = 1.5;
            self.way = self.finder.way(place, me.at, goal);
            // (That ends a step short; to a door in the house one goes all the way.)
            if me.outside.is_some() && place.fits_at(goal) && self.way.last().copied().unwrap_or(me.at).distance(goal) < 1.0 {
                self.way.push(goal);
            }
        }
        while self.way.first().is_some_and(|p| p.distance(me.at) < 0.4) {
            self.way.remove(0);
        }
        let here = me.at_hand(place, city, others);
        let there = here != Busy::No && here != Busy::Exit && !(full && matches!(here, Busy::Take(_))) && (goal.distance(me.at) < REACH_METRES || self.way.is_empty());
        let leaves = me.busy == Busy::Leave;
        if let Some(next) = self.way.first().filter(|_| !(there && foe.is_none()) && !leaves) {
            hands.step = (*next - me.at).normalize_or_zero();
            hands.run = me.breath > 1.5;
            if foe.is_none() {
                hands.point = Some(hands.step * 7.0);
            }
        }
        // (The van wants to be told.)
        if me.drive.is_none() && me.keys > 0 && me.at_exit(place).is_some_and(|i| place.exits[i].way == Way::Van) && full {
            (hands.touch, hands.home) = (me.depth < 3, me.depth >= 3);
        } else if there && foe.is_none() {
            hands.point = Some(goal - me.at);
            (hands.touch, hands.holds) = (me.busy == Busy::No, true);
        }
        hands
    }
}
