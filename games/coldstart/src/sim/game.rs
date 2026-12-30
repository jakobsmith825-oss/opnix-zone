//! The game itself: who is in it, what time it is, and what they do to each other. One machine keeps
//! the world; every machine keeps its own hero, and asks for whatever is not its own ([`Ask`]). What
//! comes of it is told to everybody ([`Tell`]).

use super::{
    bag::Item,
    body::{Hero, Input, Life, xz},
    car::Car,
    director::{Director, Event},
    foe::{Foe, Side},
    places::{Changed, Places},
    story::Quest,
    together::{Known, Pinged, Pointed, Note, Noted},
    deeds::Task,
    loot::{Drop, Loot},
    world::{CHUNK, chunk_of},
};
use crate::data::{
    cues::Cue,
    guns::GunSeed,
    blades::BladeSeed,
    recipes::Works,
    skills::{Perk, Skill},
    stuff::{Element, Heap, Stuff},
};
use glam::{IVec2, Vec2, Vec3};
use oz_core::{model::Paint, rng::Rng};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};

/// Seconds of one step of the rules.
pub const STEP: f32 = 1.0 / 60.0;
/// The hours in which there is a little light, the last minute of them with the siren going; and
/// those in which there is none.
pub const GREY_SECONDS: f64 = 780.0;
pub const SIREN_SECONDS: f64 = 60.0;
pub const CURFEW_SECONDS: f64 = 360.0;
pub const DAY_SECONDS: f64 = GREY_SECONDS + CURFEW_SECONDS;
/// How much faster the clock goes while everybody sleeps.
const SLEEP_TIMES: f64 = 22.0;
/// Metres round the fire at home in which nothing dares to come.
pub const SANCTUARY: f32 = 74.0;
/// The most who can be out there together.
pub const MOST_PLAYERS: usize = 4;

/// Which of the players: the one who keeps the world is 0.
pub type Who = u8;

/// What part of the day it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Grey,
    Siren,
    Curfew,
}
impl Phase {
    pub fn curfew(self) -> bool {
        self == Phase::Curfew
    }
    pub fn name(self) -> &'static str {
        ["GREY HOURS", "THE SIREN", "CURFEW"][self as usize]
    }
}

/// Whose something is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Whose {
    Hero(Who),
    Foe(u32),
}

/// What flies.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ShotKind {
    Rocket,
    Bolt,
    Bullet,
    Thrown(Stuff),
}

/// Something on its way through the air.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Shot {
    pub id: u32,
    pub whose: Whose,
    pub at: Vec3,
    pub vel: Vec3,
    pub gravity: f32,
    pub kind: ShotKind,
    pub harm: f32,
    pub reach: f32,
    pub element: Element,
    /// Seconds until it is over by itself.
    pub left: f32,
    pub level: u8,
}

/// Something that lies there and burns, shines or plays.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Patch {
    pub at: Vec3,
    pub what: Stuff,
    pub left: f32,
    pub harm: f32,
}

/// A hit on its way to whoever keeps count.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Blow {
    pub foe: u32,
    pub harm: f32,
    pub shake: f32,
    pub element: Element,
    pub takes: bool,
    pub push: Vec2,
    pub head: bool,
    pub at: Vec3,
    pub blade: bool,
}

/// Where things are kept that belong to everybody.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Keep {
    /// The one at home.
    Stash,
    Chest(IVec2, u32),
    Boot(u32),
}

/// What is asked of the one who keeps the world.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum Ask {
    Leave { at: Vec3, heaps: Vec<Heap> },
    Toss { at: Vec3, vel: Vec3, item: Item },
    Fired { from: Vec3, to: Vec3, gun: GunSeed },
    MendNear { at: Vec3, by: f32 },
    Batter { chunk: IVec2, gate: u16, harm: f32 },
    Damage { chunk: IVec2, id: u32, harm: f32 },
    Blasted { at: Vec3, reach: f32, element: Element },
    Blow(Blow),
    Parried { foe: u32 },
    Launch(Shot),
    Patch(Patch),
    Noise { at: Vec3, metres: f32 },
    /// A door opened or shut.
    Gate { chunk: IVec2, gate: u16 },
    Board { chunk: IVec2, gate: u16, health: f32 },
    Unboard { chunk: IVec2, gate: u16 },
    Open { chunk: IVec2, hold: u16, luck: f32 },
    Clear { chunk: IVec2, mess: u16 },
    Page { chunk: IVec2, page: u16 },
    Lamp { chunk: IVec2, lamp: u16 },
    Place { what: Works, at: Vec3, turn: u8 },
    TakeDown { chunk: IVec2, id: u32 },
    Toggle { chunk: IVec2, id: u32 },
    Grab { id: u32 },
    Store { chest: Keep, heap: Option<Heap>, item: Option<Item> },
    Fetch { chest: Keep, heap: Option<Heap>, item: Option<Item> },
    Sit { car: u32, seat: u8 },
    Rise,
    Fix { car: u32, part: u8, by: f32 },
    Refuel { car: u32, litres: f32 },
    /// The whole of it, for tokens.
    Service { car: u32 },
    Answer { event: u32 },
    Hire { at: Vec3, name: String },
    Accept { quest: Quest },
    HandIn { quest: u32 },
    Drop { quest: u32 },
    Raise { who: Who, by: f32, more: bool },
    Ping { at: Vec3, what: Pointed },
    Say { words: u8 },
    Tune { good: f32, longer: bool },
    /// A place on the map everybody is to see, or none any more.
    Mark { at: Option<Vec3> },
    /// A note on the map at a place, in place of what was noted there, or none any more.
    Note { at: Vec3, what: Option<Note> },
    /// Something said at a table where two trade.
    Table(super::trade::Says),
    /// Something handed to another, wherever they are.
    Hand { to: Who, what: Loot },
    /// Land that has been seen, and what was found on it.
    Seen { chunks: Vec<IVec2>, found: Option<Known> },
    /// Taken straight out of a chest, for something made or built beside it.
    Spend { chest: Keep, heaps: Vec<Heap> },
    /// Something everybody should hear of.
    Tell { words: String },
    Hello { life: Box<Life> },
    Bye,
}

/// What everybody, or one of them, is told.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum Tell {
    Roster(Vec<Named>),
    Chunk(IVec2, Changed),
    Drop(Drop),
    Gone(u32),
    Give(Loot),
    /// It was not there any more: what was given for it comes back.
    Refund(Vec<Heap>),
    Quests(Vec<Quest>, u8),
    Events(Vec<Event>),
    Shot(Shot),
    Patch(Patch),
    Blast { at: Vec3, reach: f32, element: Element },
    Cue { cue: Cue, at: Vec3 },
    Judge { foe: u32, attack: u8, at: Vec3, way: Vec2 },
    Died { foe: u32, at: Vec3, kind: crate::data::foes::Kind, by: Whose, blade: bool, level: u8 },
    Paid { tokens: u16, learned: f32, words: String },
    Toast(String),
    Speech { at: Vec3, words: String },
    Note(u16),
    Raised { by: f32, more: bool },
    Mend(f32),
    Fired { who: Who, from: Vec3, to: Vec3, gun: GunSeed },
    Seat(Option<(u32, u8)>),
    Car(Box<Car>),
    CarGone(u32),
    Ping { who: Who, at: Vec3, what: Pointed },
    Say { who: Who, words: u8 },
    Tune { good: f32, at: Vec3, longer: bool },
    Dawn(u32),
    Marks(Vec<(Who, Vec3)>),
    Notes(Vec<Noted>),
    Table(super::trade::Hears),
    Handed { from: Who, what: Loot },
    Seen { chunks: Vec<IVec2>, found: Vec<Known> },
    Keep(Keep, Vec<u16>, Vec<Item>),
}

/// Who is who.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Named {
    pub id: Who,
    pub name: String,
    pub paint: u8,
    pub level: u8,
}

/// What another player looks like from here, as they say it themselves.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
pub struct Pose {
    pub at: Vec3,
    pub vel: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub health: f32,
    pub down: Option<f32>,
    pub crouch: bool,
    pub lamp: bool,
    pub resting: bool,
    pub aim: f32,
    /// 0: nothing, 1: a blow, 2: a dodge, 3: blocking, 4: reloading; and how far into it.
    pub doing: u8,
    pub t: f32,
    pub blow: u8,
    pub gun: Option<GunSeed>,
    pub blade: Option<BladeSeed>,
    pub seat: Option<(u32, u8)>,
    pub seen: f32,
    pub noise: f32,
    pub stories: bool,
    pub back_to_back: bool,
    pub shares: bool,
}

/// Another player.
#[derive(Clone, Debug)]
pub struct Mate {
    pub id: Who,
    pub name: String,
    pub paint: u8,
    pub level: u8,
    pub pose: Pose,
    pub at: Vec3,
    pub down: bool,
    pub stories: bool,
    pub back_to_back: bool,
    /// Seconds since they were heard of.
    pub since: f32,
}

/// Something that happened, for the eyes and ears on this machine.
#[derive(Clone, Debug)]
pub enum News {
    Learned(Skill, u8),
    Level(u8),
    Step { surface: Paint, loud: f32 },
    Hurt { amount: f32, through: f32, from: Vec3 },
    Toast(String),
    Speech { at: Vec3, words: String },
    Down,
    Died,
    Moved,
    Fired { who: Who, from: Vec3, to: Vec3, gun: GunSeed, silent: bool },
    Harm { at: Vec3, amount: f32, head: bool, element: Element, foe: u32 },
    Blast { at: Vec3, reach: f32, element: Element },
    Struck { at: Vec3, normal: Vec3, paint: Paint },
    Clean,
    Parry { at: Vec3 },
    Dummy(Vec3),
    Cue(Cue),
    CueAt(Cue, Vec3),
    Died2 { at: Vec3, kind: crate::data::foes::Kind, mine: bool },
    Got(Loot),
    Page(u16),
    Paid { tokens: u16, words: String },
    Dawn(u32),
    Siren,
    Curfew,
    Ping { who: Who, at: Vec3, what: Pointed },
    Found(Known),
    Handed { from: Who, what: Loot },
    Crash(f32),
    /// Somebody sits down to trade.
    Trades,
    /// Where one wanted to go is reached.
    Arrived,
    /// A shop, a bench or a chest: a page that opens by itself.
    Opens(Page),
}

/// A page about something in the world.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Page {
    Shop { chunk: IVec2, person: u16 },
    /// Across a table from a friend.
    Trade,
    Bench,
    Cook,
    Chest(Keep),
    Quests(Vec3),
    Car(u32),
    Teacher,
}

/// All that is kept of a world.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct WorldSave {
    pub seed: u64,
    pub clock: f64,
    pub changed: Vec<(IVec2, Changed)>,
    pub cars: Vec<Car>,
    pub quests: Vec<Quest>,
    pub chapter: u8,
    pub stash: (Vec<u16>, Vec<Item>),
    pub friends: Vec<(String, crate::data::foes::Kind, u8)>,
    pub ids: u32,
    pub seen: Vec<IVec2>,
    pub known: Vec<Known>,
    pub notes: Vec<Noted>,
}

pub struct Game {
    pub me: Who,
    /// This is the machine that keeps the world.
    pub keeps: bool,
    pub places: Places,
    pub hero: Hero,
    pub mates: Vec<Mate>,
    pub foes: Vec<Foe>,
    pub cars: Vec<Car>,
    pub drops: Vec<Drop>,
    pub shots: Vec<Shot>,
    pub patches: Vec<Patch>,
    pub events: Vec<Event>,
    pub quests: Vec<Quest>,
    pub chapter: u8,
    pub stash: (Vec<u16>, Vec<Item>),
    pub clock: f64,
    pub news: Vec<News>,
    pub rng: Rng,
    pub task: Option<Task>,
    /// What this machine wants from the one that keeps the world, when it is not itself.
    pub asked: Vec<Ask>,
    /// What is to be told, and to whom: nobody in particular means everybody.
    pub told: Vec<(Option<Who>, Tell)>,
    pub director: Director,
    pub ids: u32,
    shot_ids: u32,
    pub steps: u64,
    /// Everybody is asleep.
    pub sleeping: bool,
    /// What the hero has bought, and what they were offered, today.
    pub bought: BTreeMap<(i32, i32, u16), u32>,
    pub taught: u32,
    pub pings: Vec<Pinged>,
    /// Where each of them wants to go.
    pub marks: Vec<(Who, Vec3)>,
    /// What they have written on the map.
    pub notes: Vec<Noted>,
    /// Tables at which two trade: of all of them, for whoever keeps the world, and one's own.
    pub tables: Vec<super::trade::Laid>,
    pub table: Option<super::trade::Seat>,
    pub(super) sat: bool,
    /// Which chunks somebody has seen, and the places worth a name among them.
    pub seen: HashSet<IVec2>,
    pub known: Vec<Known>,
}

impl Game {
    /// A world as it is before anybody has done anything.
    pub fn new(seed: u64, life: Life) -> Self {
        Self::open(WorldSave { seed, ..WorldSave::default() }, life)
    }

    pub fn open(save: WorldSave, life: Life) -> Self {
        let mut places = Places::new(save.seed);
        places.changed = save.changed.into_iter().collect();
        let mut g = Self {
            me: 0, keeps: true, places, hero: Hero::new(life, Vec3::new(32.0, 0.5, 48.0)), mates: Vec::new(), foes: Vec::new(), cars: save.cars, drops: Vec::new(), shots: Vec::new(), patches: Vec::new(), events: Vec::new(), quests: save.quests, chapter: save.chapter, stash: save.stash, clock: save.clock,
            news: Vec::new(), rng: Rng::new(save.seed ^ save.clock.to_bits()), task: None, asked: Vec::new(), told: Vec::new(), director: Director::default(), ids: save.ids.max(1), shot_ids: 0, steps: 0, sleeping: false, bought: BTreeMap::new(), taught: 0, pings: Vec::new(), marks: Vec::new(), notes: save.notes, tables: Vec::new(), table: None, sat: false, seen: save.seen.into_iter().collect(), known: save.known,
        };
        let bed = g.bed();
        g.move_to(bed);
        g.news.clear();
        if g.quests.is_empty() && g.chapter == 0 {
            g.begin_story();
        }
        for (name, kind, level) in save.friends {
            g.befriend(name, kind, level, bed + Vec3::X);
        }
        g
    }

    /// For somebody who comes to another's world.
    pub fn guest(seed: u64, clock: f64, me: Who, life: Life) -> Self {
        let mut g = Self::open(WorldSave { seed, clock, chapter: 99, ..WorldSave::default() }, life);
        (g.me, g.keeps, g.chapter) = (me, false, 0);
        g
    }

    pub fn save(&self) -> WorldSave {
        WorldSave {
            seed: self.places.world.seed, clock: self.clock, changed: self.places.changed.iter().filter(|(_, c)| **c != Changed::default()).map(|(c, k)| (*c, k.clone())).collect(), cars: self.cars.iter().filter(|c| c.used).cloned().map(|mut c| { c.seats = [None; 4]; c }).collect(),
            quests: self.quests.clone(), chapter: self.chapter, stash: self.stash.clone(), friends: self.foes.iter().filter(|f| f.side == Side::Friend && f.alive()).map(|f| (f.name.clone().unwrap_or_default(), f.kind, f.level)).collect(), ids: self.ids, seen: self.seen.iter().copied().collect(), known: self.known.clone(), notes: self.notes.clone(),
        }
    }

    // ---- What time it is ----

    pub fn day(&self) -> u32 {
        (self.clock / DAY_SECONDS) as u32
    }
    /// Seconds into the day.
    pub fn hour(&self) -> f64 {
        self.clock.rem_euclid(DAY_SECONDS)
    }
    pub fn phase(&self) -> Phase {
        let h = self.hour();
        if h >= GREY_SECONDS { Phase::Curfew } else if h >= GREY_SECONDS - SIREN_SECONDS { Phase::Siren } else { Phase::Grey }
    }
    /// Seconds until the part of the day after this one that matters: the curfew, or the grey.
    pub fn until(&self) -> f64 {
        if self.phase().curfew() { DAY_SECONDS - self.hour() } else { GREY_SECONDS - self.hour() }
    }
    /// How much light there is out there, from 0 to 1.
    pub fn grey(&self) -> f32 {
        let h = self.hour();
        let rise = oz_core::noise::smooth((h / 40.0) as f32);
        let fall = oz_core::noise::smooth(((GREY_SECONDS + 12.0 - h) / 130.0) as f32);
        rise.min(fall)
    }

    // ---- Who is where ----

    /// Where everybody is: the hero first.
    pub fn everybody(&self) -> impl Iterator<Item = Vec3> + '_ {
        std::iter::once(self.hero.at).chain(self.mates.iter().map(|m| m.at))
    }
    pub fn players(&self) -> usize {
        1 + self.mates.len()
    }
    pub fn friends_near(&self, metres: f32) -> usize {
        self.foes.iter().filter(|f| f.side == Side::Friend && f.alive() && f.at.distance(self.hero.at) < metres).count()
    }
    pub fn in_sanctuary(at: Vec3) -> bool {
        xz(at).distance(Vec2::splat(CHUNK / 2.0)) < SANCTUARY
    }
    pub fn level_here(&self) -> u8 {
        super::world::level_at(xz(self.hero.at))
    }

    /// Where the hero wakes: the nearest cot somebody put up, or home.
    pub fn bed(&mut self) -> Vec3 {
        let at = self.hero.at;
        let cot = self.places.changed.values().flat_map(|c| &c.placed).filter(|p| p.what == Works::Cot).map(|p| p.at).filter(|p| p.distance(at) < 900.0).min_by(|a, b| a.distance(at).total_cmp(&b.distance(at)));
        if let Some(c) = cot {
            return c + Vec3::Y * 0.6;
        }
        let home = self.places.chunk(IVec2::ZERO);
        home.stations.iter().find(|s| s.0 == super::chunk::Station::Bed).map_or(Vec3::new(32.0, 0.5, 48.0), |s| s.1 + Vec3::new(0.9, 0.0, 0.0))
    }

    /// Makes the land round a place, now.
    pub fn need_land(&mut self, at: Vec3) {
        let c = chunk_of(at);
        for x in -1..=1 {
            for z in -1..=1 {
                self.places.chunk(c + IVec2::new(x, z));
            }
        }
    }

    // ---- Telling ----

    pub fn cue(&mut self, cue: Cue) {
        self.news.push(News::Cue(cue));
    }
    pub fn toast(&mut self, words: impl Into<String>) {
        self.news.push(News::Toast(words.into()));
    }
    pub fn new_shot_id(&mut self) -> u32 {
        self.shot_ids += 1;
        self.shot_ids * 8 + u32::from(self.me)
    }
    pub fn new_id(&mut self) -> u32 {
        self.ids += 1;
        self.ids
    }
    pub fn launch(&mut self, shot: Shot) {
        self.shots.push(shot);
        self.ask(Ask::Launch(shot));
    }
    /// Something can be heard, this far off.
    pub fn make_noise(&mut self, metres: f32) {
        self.hero.noise = self.hero.noise.max(metres);
        if metres > 18.0 {
            self.ask(Ask::Noise { at: self.hero.at, metres });
        }
    }

    /// Asks for something: settled at once by whoever keeps the world.
    pub fn ask(&mut self, ask: Ask) {
        if self.keeps { self.settle(0, ask) } else { self.asked.push(ask) }
    }
    /// Tells everybody, this machine as well.
    pub fn tell(&mut self, tell: Tell) {
        if !self.mates.is_empty() {
            self.told.push((None, tell.clone()));
        }
        self.hear(tell);
    }
    /// Tells one of them.
    pub fn tell_one(&mut self, who: Who, tell: Tell) {
        if who == self.me { self.hear(tell) } else { self.told.push((Some(who), tell)) }
    }
    /// Tells everybody but the one it came from, who knows already.
    pub fn tell_others(&mut self, but: Who, tell: Tell) {
        let others: Vec<Who> = self.mates.iter().map(|m| m.id).filter(|m| *m != but).collect();
        for o in others {
            self.told.push((Some(o), tell.clone()));
        }
        if but != self.me {
            self.hear(tell);
        }
    }

    // ---- The step ----

    pub fn step(&mut self, input: &Input) {
        self.steps += 1;
        // A hit that lands holds everything for a moment, when nobody else would notice.
        if self.hero.hitstop > 0.0 {
            self.hero.hitstop -= STEP;
            if self.mates.is_empty() {
                self.listen(input);
                self.hero.asked.iter_mut().for_each(|a| *a = (*a - STEP).max(0.0));
                return;
            }
        }
        self.pass_time();
        self.need_land_near();
        if self.steps.is_multiple_of(6) {
            self.look_round();
        }
        self.listen(input);
        self.body_step(input, STEP);
        self.arms_step(input, STEP);
        self.use_step(input, STEP);
        self.drive_step(input, STEP);
        self.shots_step(STEP);
        self.drops_step(STEP);
        self.hero.noise = (self.hero.noise - 26.0 * STEP).max(0.0);
        self.pings.retain_mut(|p| { p.left -= STEP; p.left > 0.0 });
        self.explore();
        if self.keeps {
            self.foes_step(STEP);
            self.works_step(STEP);
            self.direct(STEP);
            self.quests_step();
        } else {
            self.beams_step(STEP);
        }
    }

    fn pass_time(&mut self) {
        let was = (self.day(), self.phase());
        let everybody = self.hero.resting && self.mates.iter().all(|m| m.pose.resting);
        let hunted = self.keeps && self.foes.iter().any(|f| f.wild() && f.alive() && f.hunts() && self.everybody().any(|p| p.distance(f.at) < 14.0));
        self.sleeping = everybody && !hunted && (self.phase().curfew() || self.hour() > GREY_SECONDS - 240.0);
        self.clock += f64::from(STEP) * if self.sleeping { SLEEP_TIMES } else { 1.0 };
        let now = (self.day(), self.phase());
        if now.0 != was.0 {
            self.hero.life.nights += 1;
            self.hero.wind_left = true;
            self.news.push(News::Dawn(now.0));
            self.grow(90.0 + 20.0 * f32::from(self.level_here()));
            if self.hero.resting {
                self.hero.resting = false;
                self.hero.life.health = self.hero.most();
            }
        }
        if now.1 != was.1 {
            match now.1 {
                Phase::Siren => self.news.push(News::Siren),
                Phase::Curfew => self.news.push(News::Curfew),
                Phase::Grey => {}
            }
        }
    }

    fn need_land_near(&mut self) {
        // Usually it is there already, made by whoever draws it.
        let ahead = self.hero.vel * 1.2;
        for p in [self.hero.at, self.hero.at + ahead] {
            let c = chunk_of(p);
            let f = p / CHUNK - p.div_euclid(Vec3::splat(CHUNK)).floor();
            let near = |v: f32| if v < 0.3 { -1 } else if v > 0.7 { 1 } else { 0 };
            let (x, z) = (near(f.x), near(f.z));
            for d in [IVec2::ZERO, IVec2::new(x, 0), IVec2::new(0, z), IVec2::new(x, z)] {
                self.places.chunk(c + d);
            }
        }
        if self.keeps {
            let others: Vec<Vec3> = self.mates.iter().map(|m| m.at).collect();
            for p in others {
                self.places.chunk(chunk_of(p));
            }
        }
    }

    /// Finds out how things are where the hero stands: in the light, under a roof, by a fire.
    fn look_round(&mut self) {
        let at = self.hero.at;
        let roofed = self.places.roofed(at);
        let c = chunk_of(at);
        let mut lit = 0.0_f32;
        let mut fire = false;
        let mut shelter = 0.0;
        for d in [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)] {
            let c = c + IVec2::new(d.0, d.1);
            let Some(chunk) = self.places.made.get(&c) else { continue };
            let changed = self.places.changed.get(&c);
            for (n, l) in chunk.lamps.iter().enumerate() {
                if l.at.distance(at) < l.reach && !changed.is_some_and(|k| k.dark.contains(&(n as u16))) {
                    lit = lit.max(l.power * (1.0 - l.at.distance(at) / l.reach));
                }
            }
            fire |= chunk.stations.iter().any(|s| matches!(s.0, super::chunk::Station::Fire | super::chunk::Station::Stove) && s.1.distance(at) < 5.0);
            for p in changed.iter().flat_map(|k| &k.placed) {
                let far = p.at.distance(at);
                if p.on && far < 9.0 {
                    match p.what {
                        Works::Fire => { lit = lit.max(1.2 - far / 9.0); fire |= far < 5.5 }
                        Works::Lamp => lit = lit.max(1.0 - far / 9.0),
                        Works::Generator => fire |= far < 9.0,
                        _ => {}
                    }
                }
            }
        }
        if roofed {
            shelter = self.shelter(at);
        }
        for p in self.patches.iter().filter(|p| matches!(p.what, Stuff::Flare | Stuff::Firebomb)) {
            lit = lit.max(1.0 - p.at.distance(at) / 12.0);
        }
        let night = self.phase().curfew();
        let h = &mut self.hero;
        (h.roofed, h.shelter, h.fire_near) = (roofed, shelter, fire);
        h.lit = lit.clamp(0.0, 1.0);
        let lamp = if h.lamp && h.seat.is_none() { 0.34 } else { 0.0 };
        let open = if roofed { 1.0 - 0.85 * shelter } else { 1.0 };
        let base = if night { 0.22 } else { 0.46 };
        let moving = (xz(h.vel).length() / 9.0).min(0.35);
        let low = if h.crouch { 0.5 } else { 1.0 };
        let want = ((base + moving) * low + (h.lit * 0.5).max(lamp) + if h.seat.is_some() { 0.3 } else { 0.0 }) * open;
        h.seen += (want.clamp(0.02, 1.0) - h.seen) * 0.35;
    }

    /// How closed the room is somebody is in, from 0 to 1.
    pub fn shelter(&self, at: Vec3) -> f32 {
        let Some(chunk) = self.places.at(at) else { return 0.0 };
        let Some((n, home)) = chunk.home(at) else {
            // Something they built: walls are looked for in eight directions.
            let shut = (0..8).filter(|i| self.places.ray(at + Vec3::Y * 1.2, super::body::look(*i as f32 * 0.785, 0.0), 14.0).is_some()).count();
            return (shut as f32 / 8.0).powi(2);
        };
        let c = chunk.at;
        // Only the floor they are on, and the way in.
        let gates = chunk.gates.iter().enumerate().filter(|(_, g)| usize::from(g.home) == n && g.out != Vec3::ZERO && ((g.mid.y - at.y).abs() < 2.6 || g.mid.y - home.min.y < 2.6));
        let (mut all, mut shut) = (0.0, 0.0);
        for (i, g) in gates {
            let weight = if g.mid.y - home.min.y < 2.6 { 2.0 } else { 1.0 };
            all += weight;
            let s = self.places.shut(c, i as u16);
            shut += weight * if s.dark(g.door) { 1.0 } else if s.boards == 1 { 0.75 } else if s.shut() { 0.3 } else { 0.0 };
        }
        if all == 0.0 { 1.0 } else { shut / all }
    }

    /// How well a place keeps what warmth there is in it.
    pub fn home_warmth(&self) -> f32 {
        1.0 + 0.06 * self.hero.skill(Skill::Homes)
    }

    /// What is on the way through the air here.
    fn shots_step(&mut self, dt: f32) {
        let mut shots = std::mem::take(&mut self.shots);
        shots.retain_mut(|s| {
            s.left -= dt;
            let mine = s.whose == Whose::Hero(self.me);
            s.vel.y -= s.gravity * dt;
            let by = s.vel * dt;
            let far = by.length();
            let dir = by.normalize_or(Vec3::NEG_Y);
            let wall = self.places.ray(s.at, dir, far + 0.05);
            let reach = wall.map_or(far, |w| w.far);
            match s.whose {
                Whose::Hero(_) => {
                    let mark = if matches!(s.kind, ShotKind::Rocket | ShotKind::Thrown(Stuff::Firebomb)) { self.mark(s.at, dir, reach) } else { None };
                    if mark.is_some() || (wall.is_some() && !matches!(s.kind, ShotKind::Thrown(Stuff::Pipebomb | Stuff::Flare | Stuff::MusicBox))) || (s.left <= 0.0) {
                        let at = s.at + dir * (mark.map_or(reach, |m| m.far) - 0.1).max(0.0);
                        if mine { self.goes_off(s, at) }
                        return false;
                    }
                    if let Some(w) = wall {
                        // It bounces, and comes to rest.
                        s.at += dir * (w.far - 0.06).max(0.0);
                        s.vel = (s.vel - 2.0 * s.vel.dot(w.normal) * w.normal) * 0.42;
                        if s.vel.length() < 1.6 && !matches!(s.kind, ShotKind::Thrown(Stuff::Pipebomb)) {
                            if mine { self.goes_off(s, s.at) }
                            return false;
                        }
                        return true;
                    }
                }
                Whose::Foe(id) => {
                    // Each machine answers for its own hero.
                    let h = &self.hero;
                    let mid = h.at + Vec3::Y * h.tall() * 0.55;
                    let t = (mid - s.at).dot(dir).clamp(0.0, reach);
                    let off = s.at + dir * t - mid;
                    if xz(off).length() < 0.42 && off.y.abs() < h.tall() * 0.6 && h.down.is_none() {
                        let from = s.at - s.vel * 0.2;
                        self.taken(Some(id), s.harm, s.element, true, from);
                        return false;
                    }
                    let hit_other = self.keeps && self.shot_meets(s, dir, reach);
                    if hit_other { return false }
                    if let Some(w) = wall {
                        let at = s.at + dir * w.far;
                        self.news.push(News::Struck { at, normal: w.normal, paint: Paint::Concrete });
                        return false;
                    }
                }
            }
            s.at += by;
            s.left > 0.0 && s.at.y > -30.0
        });
        shots.append(&mut self.shots);
        self.shots = shots;
        let me = self.hero.at;
        let mut burn = 0.0_f32;
        for p in &mut self.patches {
            p.left -= dt;
            if p.what == Stuff::Firebomb && p.at.distance(me) < 2.3 { burn = burn.max(6.0) }
        }
        if burn > 0.0 && self.steps.is_multiple_of(30) && self.hero.seat.is_none() {
            let at = self.hero.at;
            self.hurt(burn, at);
        }
        self.patches.retain(|p| p.left > 0.0);
    }

    fn goes_off(&mut self, s: &Shot, at: Vec3) {
        match s.kind {
            ShotKind::Rocket | ShotKind::Thrown(Stuff::Pipebomb) => {
                self.burst(at, s.reach, s.harm, s.element, 1.4);
                self.make_noise(70.0);
                // One's own as well: it does not ask who threw it.
                let off = at.distance(self.hero.at + Vec3::Y);
                if off < s.reach * 0.75 { self.hurt(34.0 * (1.0 - off / s.reach), at) }
            }
            ShotKind::Thrown(what) => {
                let left = match what { Stuff::Flare => 45.0, Stuff::Firebomb => 8.0, _ => 16.0 };
                self.ask(Ask::Patch(Patch { at, what, left, harm: s.harm }));
                if what == Stuff::Firebomb { self.burst(at, 2.4, s.harm * 0.7, Element::Fire, 0.6) }
            }
            _ => {}
        }
    }

    // ---- What is asked, settled by the one who keeps the world ----

    pub fn settle(&mut self, who: Who, ask: Ask) {
        match ask {
            Ask::Leave { at, heaps } => for h in heaps { self.throw(Loot::Heap(h), at + Vec3::Y * 0.6, 2.2) },
            Ask::Toss { at, vel, item } => { let id = self.new_id(); self.tell(Tell::Drop(Drop { id, at, vel, what: Loot::Item(item), age: 0.0, rests: false })) }
            Ask::Fired { from, to, gun } => self.tell_others(who, Tell::Fired { who, from, to, gun }),
            Ask::MendNear { at, by } => {
                let near: Vec<Who> = self.mates.iter().filter(|m| m.at.distance(at) < 9.0).map(|m| m.id).collect();
                near.into_iter().filter(|m| *m != who).for_each(|m| self.tell_one(m, Tell::Mend(by)));
                if who != self.me && self.hero.at.distance(at) < 9.0 { self.mend(by) }
            }
            Ask::Batter { chunk, gate, harm } => self.batter(chunk, gate, harm, true),
            Ask::Damage { chunk, id, harm } => self.damage(chunk, id, harm),
            Ask::Blasted { at, reach, element } => self.tell_others(who, Tell::Blast { at, reach, element }),
            Ask::Blow(b) => self.struck(who, &b),
            Ask::Parried { foe } => self.parried(foe),
            Ask::Launch(s) => self.tell_others(who, Tell::Shot(s)),
            Ask::Patch(p) => self.tell(Tell::Patch(p)),
            Ask::Noise { at, metres } => self.heard(at, metres),
            Ask::Gate { chunk, gate } => self.swing_gate(chunk, gate),
            Ask::Board { chunk, gate, health } => self.board(who, chunk, gate, health),
            Ask::Unboard { chunk, gate } => self.unboard(who, chunk, gate),
            Ask::Open { chunk, hold, luck } => self.open_hold(who, chunk, hold, luck),
            Ask::Clear { chunk, mess } => self.change(chunk, |c| { if !c.cleared.contains(&mess) { c.cleared.push(mess) } }),
            Ask::Page { chunk, page } => {
                let Some((_, note)) = self.places.chunk(chunk).pages.get(usize::from(page)).copied() else { return };
                self.change(chunk, |c| { if !c.taken.contains(&page) { c.taken.push(page) } });
                self.tell(Tell::Note(note));
            }
            Ask::Lamp { chunk, lamp } => self.change(chunk, |c| { if let Some(n) = c.dark.iter().position(|l| *l == lamp) { c.dark.remove(n); } else { c.dark.push(lamp) } }),
            Ask::Place { what, at, turn } => self.place(who, what, at, turn),
            Ask::TakeDown { chunk, id } => self.take_down(who, chunk, id),
            Ask::Toggle { chunk, id } => self.change(chunk, |c| { if let Some(p) = c.placed.iter_mut().find(|p| p.id == id) { p.on = !p.on } }),
            Ask::Grab { id } => {
                if let Some(d) = self.drops.iter().find(|d| d.id == id).cloned() {
                    self.tell(Tell::Gone(id));
                    self.tell_one(who, Tell::Give(d.what));
                }
            }
            Ask::Store { chest, heap, item } => self.store(who, chest, heap, item),
            Ask::Fetch { chest, heap, item } => self.fetch(who, chest, heap, item),
            Ask::Sit { car, seat } => self.sit(who, car, seat),
            Ask::Rise => self.rise(who),
            Ask::Fix { car, part, by } => { if let Some(c) = self.cars.iter_mut().find(|c| c.id == car) { c.used = true; if let Some(p) = c.parts.get_mut(usize::from(part)) { *p = (*p + by).min(1.0) } } self.show_car(car) }
            Ask::Refuel { car, litres } => { if let Some(c) = self.cars.iter_mut().find(|c| c.id == car) { c.used = true; c.fuel = (c.fuel + litres).min(c.kind.facts().tank) } self.show_car(car) }
            Ask::Service { car } => { if let Some(c) = self.cars.iter_mut().find(|c| c.id == car) { c.used = true; c.parts = [1.0; 4]; c.fuel = c.kind.facts().tank } self.show_car(car) }
            Ask::Answer { event } => self.answer(who, event),
            Ask::Hire { at, name } => { let level = super::world::level_at(xz(at)).max(self.party_level()); self.befriend(name, crate::data::foes::Kind::Usher, level, at) }
            Ask::Accept { mut quest } => {
                if self.quests.len() >= super::story::MOST_QUESTS || self.quests.iter().any(|q| q.at == quest.at && q.what == quest.what) { return }
                quest.id = self.new_id();
                self.quests.push(quest);
                self.tell_quests();
            }
            Ask::HandIn { quest } => self.hand_in(who, quest),
            Ask::Drop { quest } => { self.quests.retain(|q| q.id != quest || q.chapter.is_some()); self.tell_quests() }
            Ask::Raise { who: down, by, more } => self.tell_one(down, Tell::Raised { by, more }),
            Ask::Ping { at, what } => self.tell(Tell::Ping { who, at, what }),
            Ask::Mark { at } => {
                self.marks.retain(|m| m.0 != who);
                if let Some(at) = at { self.marks.push((who, at)) }
                let marks = self.marks.clone();
                self.tell(Tell::Marks(marks));
            }
            Ask::Note { at, what } => {
                self.notes.retain(|n| xz(n.at).distance(xz(at)) > super::together::NOTE_NEAR);
                if let Some(what) = what { if self.notes.len() >= super::together::MOST_NOTES { self.notes.remove(0); } self.notes.push(Noted { who, at, what }) }
                let notes = self.notes.clone();
                self.tell(Tell::Notes(notes));
            }
            Ask::Table(says) => self.at_table(who, says),
            Ask::Hand { to, what } => self.tell_one(to, Tell::Handed { from: who, what }),
            Ask::Seen { chunks, found } => self.tell_others(who, Tell::Seen { chunks, found: found.into_iter().collect() }),
            Ask::Spend { chest, heaps } => self.spend_from(chest, &heaps),
            Ask::Tell { words } => self.tell_others(who, Tell::Toast(words)),
            Ask::Say { words } => self.tell(Tell::Say { who, words }),
            Ask::Tune { good, longer } => { let at = self.of(who); self.tell(Tell::Tune { good, at, longer }) }
            Ask::Hello { .. } | Ask::Bye => {}
        }
    }

    /// Where one of them is.
    pub fn of(&self, who: Who) -> Vec3 {
        if who == self.me { self.hero.at } else { self.mates.iter().find(|m| m.id == who).map_or(self.hero.at, |m| m.at) }
    }
    /// How good the best of them is.
    pub fn party_level(&self) -> u8 {
        self.mates.iter().map(|m| m.level).chain([self.hero.life.level]).max().unwrap_or(1)
    }

    /// Changes a chunk for good, and tells everybody how it is now.
    pub fn change(&mut self, chunk: IVec2, how: impl FnOnce(&mut Changed)) {
        let c = self.places.changed.entry(chunk).or_default();
        how(c);
        let now = c.clone();
        if !self.mates.is_empty() {
            self.told.push((None, Tell::Chunk(chunk, now)));
        }
    }

    // ---- What is told ----

    pub fn hear(&mut self, tell: Tell) {
        match tell {
            Tell::Roster(all) => {
                self.mates.retain(|m| all.iter().any(|n| n.id == m.id));
                let me = self.me;
                for n in all.into_iter().filter(|n| n.id != me) {
                    if let Some(m) = self.mates.iter_mut().find(|m| m.id == n.id) { (m.name, m.paint, m.level) = (n.name, n.paint, n.level) } else { self.meet(n) }
                }
            }
            Tell::Chunk(c, k) => { self.places.changed.insert(c, k); }
            Tell::Drop(d) => self.drops.push(d),
            Tell::Gone(id) => self.drops.retain(|d| d.id != id),
            Tell::Give(l) => self.got(l),
            Tell::Refund(heaps) => for h in heaps { self.hero.life.bag.put(h); },
            Tell::Quests(q, chapter) => (self.quests, self.chapter) = (q, chapter),
            Tell::Events(e) => self.events = e,
            Tell::Shot(s) => self.shots.push(s),
            Tell::Patch(p) => { self.patches.push(p); if p.what == Stuff::Firebomb { self.news.push(News::CueAt(Cue::Burn, p.at)) } }
            Tell::Blast { at, reach, element } => self.news.push(News::Blast { at, reach, element }),
            Tell::Cue { cue, at } => self.news.push(News::CueAt(cue, at)),
            Tell::Judge { foe, attack, at, way } => self.judge(foe, attack, at, way),
            Tell::Died { foe, at, kind, by, blade, level } => self.somebody_died(foe, at, kind, by, blade, level),
            Tell::Paid { tokens, learned, words } => {
                self.hero.life.bag.put(crate::data::stuff::heap(Stuff::Token, tokens));
                self.grow(learned);
                self.cue(Cue::QuestDone);
                self.news.push(News::Paid { tokens, words });
            }
            Tell::Toast(t) => self.toast(t),
            Tell::Speech { at, words } => self.news.push(News::Speech { at, words }),
            Tell::Note(n) => self.page(n),
            Tell::Raised { by, more } => if self.hero.down.is_some() { self.hero.getting_up += by; if self.hero.getting_up >= 1.0 { self.get_up(if more { 0.7 } else { 0.35 }) } },
            Tell::Mend(by) => self.mend(by),
            Tell::Fired { who, from, to, gun } => self.news.push(News::Fired { who, from, to, gun, silent: false }),
            Tell::Seat(s) => self.seated(s),
            Tell::Car(c) => { let mine = self.hero.seat == Some((c.id, 0)); if let Some(o) = self.cars.iter_mut().find(|o| o.id == c.id) { if mine { (o.parts, o.fuel, o.seats, o.heaps, o.items) = (c.parts, c.fuel, c.seats, c.heaps, c.items) } else { *o = *c } } else { self.cars.push(*c) } }
            Tell::CarGone(id) => self.cars.retain(|c| c.id != id),
            Tell::Ping { who, at, what } => { self.pings.retain(|p| p.who != who); self.pings.push(Pinged { who, at, what, left: super::together::PING_SECONDS }); self.news.push(News::Ping { who, at, what }); self.cue(Cue::Ping) }
            Tell::Marks(m) => self.marks = m,
            Tell::Notes(n) => self.notes = n,
            Tell::Table(h) => self.table_says(h),
            Tell::Handed { from, what } => { let name = self.name_of(from); self.got(what); self.toast(format!("{name} GAVE YOU {}", super::together::words_for(&what))); self.news.push(News::Handed { from, what }) }
            Tell::Seen { chunks, found } => { self.seen.extend(chunks); for f in found { if !self.known.iter().any(|k| k.at == f.at) { self.known.push(f) } } }
            Tell::Say { who, words } => {
                let name = self.name_of(who);
                let at = self.of(who);
                self.news.push(News::Speech { at: at + Vec3::Y * 2.0, words: format!("{name}: {}", SHOUTS[usize::from(words) % SHOUTS.len()]) });
            }
            Tell::Tune { good, at, longer } => if self.hero.at.distance(at) < 16.0 {
                self.hero.life.tune = self.hero.life.tune.max(200.0 * good * if longer { 2.0 } else { 1.0 });
                self.toast("THE MUSIC DOES YOU GOOD");
            },
            Tell::Dawn(_) => {}
            Tell::Keep(b, heaps, items) => self.boxed(b, heaps, items),
        }
    }

    fn meet(&mut self, n: Named) {
        let at = self.hero.at;
        self.toast(format!("{} IS HERE", n.name));
        self.cue(Cue::Quest);
        self.mates.push(Mate { id: n.id, name: n.name, paint: n.paint, level: n.level, pose: Pose { at, ..Pose::default() }, at, down: false, stories: false, back_to_back: false, since: 0.0 });
    }

    fn page(&mut self, n: u16) {
        self.cue(Cue::Page);
        if !self.hero.life.pages.contains(&n) {
            self.hero.life.pages.push(n);
            self.grow(45.0);
        }
        self.news.push(News::Page(n));
    }

    fn somebody_died(&mut self, foe: u32, at: Vec3, kind: crate::data::foes::Kind, by: Whose, blade: bool, level: u8) {
        if !self.keeps
            && let Some(f) = self.foes.iter_mut().find(|f| f.id == foe) { f.fall() }
        let mine = by == Whose::Hero(self.me);
        self.news.push(News::Died2 { at, kind, mine });
        // Whoever is near has learned something from it as well.
        if mine || self.hero.at.distance(at) < 60.0 {
            let worth = 9.0 * kind.facts().threat * (1.0 + 0.12 * f32::from(level));
            self.grow(worth * if mine { 1.0 } else { 0.7 });
        }
        if mine {
            self.hero.life.felled += 1;
            if !blade { self.learn(Skill::Guns, 2.0 * kind.facts().threat) }
        }
    }

    /// How the hero is, for everybody else.
    pub fn pose(&self) -> Pose {
        let h = &self.hero;
        use super::body::Do;
        let (doing, t, blow) = match h.now {
            Do::Strike { n, heavy, .. } => (1, h.t, n + if heavy { 100 } else { 0 }),
            Do::Dodge { .. } => (2, h.t, 0),
            _ if h.block.is_some() => (3, 0.0, 0),
            _ => h.arms.reload.map_or((0, 0.0, 0), |t| (4, t, 0)),
        };
        Pose {
            at: h.at, vel: h.vel, yaw: h.yaw, pitch: h.pitch, health: h.life.health / h.most(), down: h.down, crouch: h.crouch, lamp: h.lamp, resting: h.resting, aim: h.arms.aim, doing, t, blow, gun: h.gun().map(|g| g.0.seed), blade: Some(h.blade.seed), seat: h.seat, seen: h.seen, noise: h.noise,
            stories: h.perk(Perk::Campfire) > 0.0, back_to_back: h.perk(Perk::BackToBack) > 0.0, shares: h.perk(Perk::Quartermaster) > 0.0,
        }
    }
    /// How another is, from their own machine.
    pub fn posed(&mut self, who: Who, p: Pose) {
        if let Some(m) = self.mates.iter_mut().find(|m| m.id == who) {
            (m.down, m.stories, m.back_to_back, m.since, m.at) = (p.down.is_some(), p.stories, p.back_to_back, 0.0, p.at);
            m.pose = p;
        }
    }
}

/// What can be said without typing.
pub const SHOUTS: [&str; 8] = ["OVER HERE!", "HELP!", "THANK YOU.", "GET IN!", "QUIET.", "I NEED ROUNDS.", "LET'S GO HOME.", "HA HA HA."];
