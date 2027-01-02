//! Everything in the city that is not a player: who lives there, who hunts there, what lies around.
//!
//! The host moves it on with [`City::step`]; the others follow what the host [publishes]. What a
//! player does comes in as [`Did`], and what comes of it goes out to everyone as [`News`].
//!
//! [publishes]: oz_arcade::room::Room::publish

use crate::{
    items::{Arm, BURN_A_SECOND, BURN_SECONDS, CHAIN_METRES, CHAIN_SHARE, Class, FOUND, Power, LMG, Load, MARKSMAN, PISTOL, RIFLE, Rarity, SHOTGUN, SMG, gun, roll},
    ride::RIDE_SECONDS,
    job::{Job, STREET_DOOR, Task, is_kingpin},
    kit::craft,
    place::{Find, Finder, Place, REACH_METRES, Tile, Trade},
    shots::{Fire, Hit, MUZZLE_METRES, Mark, Shot, Who, ahead, fly},
    walker::{Pose, State},
};
use oz_arcade::prelude::*;
use oz_core::rng::Rng;
use std::collections::HashMap;

/// When the army shuts the city, whoever is still in it stays in it.
pub const LOCKDOWN_SECONDS: f32 = 15.0 * 60.0;
/// Around somebody, that is what can be hit.
pub const RADIUS: f32 = 0.45;

/// Nobody farther than this from every player moves; looters do, but only so far.
const AWAKE_METRES: f32 = 62.0;
const LOOTERS: usize = 8;
const LOOTER_EVERY_SECONDS: f32 = 55.0;
const FOLK: usize = 44;
const FOLK_METRES: (f32, f32) = (27.0, 58.0);
/// The gangs who have been here all along, and the parties that come looking later.
const GANGS: usize = 26;
/// So well a shot is heard from room to room: otherwise all of the house would be at the first door at once.
const ROOMS_HEAR_METRES: f32 = 9.0;
const KICK_HEARD_METRES: f32 = 7.0;
/// For every room but the hall one who guards it, a second one that often, and so many with the hostage.
const SECOND_CAPTOR: f32 = 0.22;
const WITH_HOSTAGE: usize = 2;
/// In an outbreak the dead have that share of the rooms.
const ROOMS_OF_THE_DEAD: f32 = 0.55;
const HUNT_FIRST_SECONDS: f32 = 110.0;
const HUNT_EVERY_SECONDS: f32 = 80.0;
/// After an alarm, or with their case in somebody's hands, they come sooner.
const ALARM_SECONDS: f32 = 3.0;
const CASE_HUNT_SECONDS: f32 = 45.0;
/// How many things players look through until the van key is in one of them.
const KEY_AFTER: (u8, usize) = (10, 14);
const GUARD_HEARS_METRES: f32 = 18.0;
/// Where the dead walk: of so many districts one is like that; of so many haunts, those are theirs.
const OUTBREAK_ONE_IN: u64 = 3;
const HAUNTS_OF_THE_DEAD: (usize, usize) = (2, 5);
/// Where they come from: so many nests, in rooms; one more every other district, but no more than that.
/// So far apart, so far from where one sets out, and with so many around each from the start.
const NESTS: (usize, usize) = (3, 5);
const NESTS_APART_METRES: f32 = 45.0;
const NEST_CROWD: usize = 5;
/// Seconds from one crawling out to the next: usually, and with somebody that near. It goes on for as long
/// as the nest is there, but no more than so many of one nest (and one for each district) walk at a time.
const NEST_EVERY_SECONDS: (f32, f32) = (9.0, 4.5);
const NEST_ROUSED_METRES: f32 = 18.0;
const NEST_MOST: usize = 6;
/// Whoever crawls out goes for players no farther away than that.
const NEST_SMELLS_METRES: f32 = 45.0;
const FOLK_LEFT: usize = 12;
/// They have no gang, but they are of one mind.
const DEAD_GANG: u8 = 8;
/// From middle to middle.
const BITE_METRES: f32 = 1.25;
const BITE_EVERY_SECONDS: f32 = 0.95;
const FOLK_SEE_THE_DEAD_METRES: f32 = 7.0;
/// Whoever was bitten to death gets up again after that long; a player who turned and was knocked
/// down lies there for longer, and that is when to cure them.
const RISES_SECONDS: f32 = 3.0;
pub const STUNNED_SECONDS: f32 = 9.0;
/// Whose turned body nobody is in any more, for that long, is gone.
const EMPTY_SECONDS: f32 = 3.0;
/// The first cure is in the so-manieth thing one searches, and then there is one at least so often.
const CURE_AFTER: (u8, u8) = (4, 8);
/// So many of the medkits one finds are small ones.
const SMALL_SHARE: f32 = 0.4;
/// So many of the looters want no trouble. How near one has to come before a looter speaks up, how long until
/// they say it again, and for how long hands stay up.
const PEACEFUL: f32 = 0.5;
const SPEAKS_METRES: f32 = 11.0;
const SPEAKS_EVERY_SECONDS: f32 = 14.0;
pub const HANDS_UP_SECONDS: f32 = 2.6;
const THREATENS_SECONDS: f32 = 1.1;
/// What lies there when the last nest is gone: so many legendary bags, and one more for each player after the first.
const NESTS_PAY: usize = 3;
const MOST_BODIES: usize = 170;
/// How long somebody dead is still to be seen.
const LIES_SECONDS: f32 = 30.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Kind {
    /// Lives here, and wants no trouble.
    Folk,
    Thug,
    /// Slow, large, with a shotgun.
    Bruiser,
    Gunner,
    /// Came for the same as the players do.
    Looter,
    /// Paid to stand in front of the vault.
    Guard,
    /// What the job is about.
    Boss,
    Zombie,
    /// Thin, and fast.
    Runner,
    /// Was a player, and can be one again.
    Turned,
    /// Grows in a room, and the dead crawl out of it until somebody destroys it.
    Nest,
}

/// The gangs, by their colors: one of them holds the next district.
pub const GANG_NAMES: [&str; 3] = ["THE CINDERS", "THE HORNETS", "THE NIGHTSHADES"];
pub fn ruler(seed: u64) -> u8 {
    (seed.rotate_left(23) % GANG_NAMES.len() as u64) as u8
}

/// Whether the dead walk in this district. (Everybody works it out alike; the kingpin's is his own.)
pub fn is_outbreak(seed: u64, depth: u32) -> bool {
    !is_kingpin(depth) && (seed.wrapping_mul(0xd6e8_feb8_6659_fd93) >> 32).is_multiple_of(OUTBREAK_ONE_IN)
}

/// How each district is worse, and better, than the one before.
pub fn tough(depth: u32) -> f32 {
    1.0 + 0.22 * (depth.max(1) - 1) as f32
}
fn sting(depth: u32) -> f32 {
    1.0 + 0.12 * (depth.max(1) - 1) as f32
}
pub fn rich(depth: u32) -> f32 {
    1.0 + 0.45 * (depth.max(1) - 1) as f32
}

impl Kind {
    pub fn name(self) -> &'static str {
        ["CITIZEN", "THUG", "BRUISER", "GUNNER", "RIVAL LOOTER", "GUARD", "GANG BOSS", "ZOMBIE", "RUNNER", "TURNED FRIEND", "NEST"][self as usize]
    }
    fn health(self) -> f32 {
        [40.0, 60.0, 170.0, 80.0, 110.0, 120.0, 620.0, 75.0, 45.0, 170.0, 560.0][self as usize]
    }
    /// What it is worth to whoever brings it down.
    pub fn xp(self) -> u32 {
        [0, 35, 80, 55, 120, 70, 320, 22, 28, 0, 250][self as usize]
    }
    fn pace(self) -> f32 {
        [1.3, 3.9, 3.0, 3.6, 4.6, 3.7, 3.4, 2.7, 4.9, 3.6, 0.0][self as usize]
    }
    /// Has teeth, and no gun.
    pub fn is_dead(self) -> bool {
        matches!(self, Kind::Zombie | Kind::Runner | Kind::Turned)
    }
    fn bite(self) -> f32 {
        if self == Kind::Runner { 17.0 } else { 26.0 }
    }
    /// Seconds from seeing somebody to the first shot, and how badly it aims at first, in radians.
    fn nerve(self) -> (f32, f32) {
        [(9.0, 1.0), (0.75, 0.17), (0.7, 0.10), (0.65, 0.12), (0.5, 0.085), (0.75, 0.12), (0.7, 0.12), (0.35, 0.0), (0.2, 0.0), (0.4, 0.0), (9.0, 0.0)][self as usize]
    }
}

/// Whether a looter is after the players too.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Temper {
    #[default]
    Hostile,
    /// Until a player shoots at them.
    Peaceful,
}

/// What a looter calls out.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Shout {
    Bags,
    Peace,
}
impl Shout {
    pub fn words(self) -> &'static str {
        match self {
            Self::Bags => "GIVE ME YOUR BAGS!",
            Self::Peace => "DON'T SHOOT!",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Mood {
    Calm,
    /// Heard or saw something, and goes to look.
    Wary,
    Fights,
    Flees,
    /// Bent over something with its hands in it.
    Searches,
    Dead,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Body {
    pub id: u16,
    pub kind: Kind,
    /// Which gang, or for the painter.
    pub gang: u8,
    pub at: Vec2,
    pub yaw: f32,
    pub walked: f32,
    /// 0..1.
    pub health: f32,
    pub mood: Mood,
    pub arm: Arm,
    /// How many stash bags it carries.
    pub bags: u8,
    /// Which player this was.
    pub player: Option<u8>,
    pub temper: Temper,
    #[serde(skip)]
    mind: Mind,
}

impl Body {
    /// Somebody who is in no city, to be looked at.
    pub fn sample(kind: Kind, id: u16, gang: u8, temper: Temper) -> Self {
        Self { id, kind, gang, at: Vec2::ZERO, yaw: 0.0, walked: 0.0, health: 1.0, mood: Mood::Calm, arm: Arm::plain(0), bags: 0, player: None, temper, mind: Mind::default() }
    }
    /// Somebody who leaves players alone.
    pub fn is_peaceful(&self) -> bool {
        self.kind == Kind::Looter && self.temper == Temper::Peaceful
    }
}

/// What only the host needs to know.
#[derive(Clone, Debug, Default)]
struct Mind {
    way: Vec<Vec2>,
    vel: Vec2,
    foe: Option<Who>,
    foe_at: Vec2,
    /// Seconds since the foe was last seen, and for how long it is seen without a break.
    unseen: f32,
    seen: f32,
    looks: f32,
    /// Until the next shot, how many are left in this burst, and in the gun.
    trigger: f32,
    burst: u8,
    mag: u16,
    /// Until it thinks about where to go again.
    plans: f32,
    home: Vec2,
    /// What a looter is after.
    spot: Option<usize>,
    searching: f32,
    haul: Vec<Rarity>,
    lies: f32,
    since_hurt: f32,
    /// Teeth did it: this one gets up again.
    rises: bool,
    /// How long no player was in it.
    empty: f32,
    /// The nest it crawled out of.
    born: Option<u16>,
    /// Seconds until it has something to say again.
    hush: f32,
    /// Did nobody any harm, and a player shot at it: that is paid for once.
    wronged: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Loot {
    Nothing,
    /// A magazine for every gun one has.
    Ammo,
    Medkit,
    /// Something worth so many XP, and money (see `cash`).
    Goods(u16),
    Bag(Rarity),
    /// Starts a van.
    Key,
    /// Brings a turned friend back, or takes all infection away.
    Cure,
    /// The small medkit, and the small cure.
    Bandage,
    Dose,
}

/// Something on the ground.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Drop {
    pub id: u16,
    pub at: Vec2,
    pub loot: Loot,
}

/// What a player did.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum Did {
    Fire(Fire),
    Open(u16),
    Take(u16),
    /// Puts these down.
    Lay(Vec<Loot>),
    Raise(u8),
    /// Can be heard so far away.
    Noise(f32),
    /// Began to leave, and can be heard so far away.
    Calls(f32),
    /// Kicked that door of the house in.
    Kick(u8),
    /// Finished with this site of the job.
    Job(u8),
    /// Began to cut the vault open; it is open.
    Drills,
    Breach,
    /// The van leaves this district, with everyone in it.
    Drive(u32),
    /// Has seen enough of the ride.
    Skip,
    Falls(Option<Who>),
    /// Was bitten to death, and gets up as one of them.
    Turns,
    /// Gives that player a cure: back to who they were, or less infection. True: it was a small one.
    Cures(u8, bool),
}

/// What everyone is told.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum News {
    Fire(Who, Fire),
    Hurt { who: Who, amount: f32, by: Who, at: Vec2, bite: bool },
    Died { who: Who, by: Option<Who>, at: Vec2, kind: Option<Kind> },
    Shatter(u32),
    Opened { spot: u16, by: Option<u8>, loot: Loot },
    Took { by: u8, loot: Loot, at: Vec2 },
    Raised(u8),
    /// A looter got away.
    Gone(Vec2),
    Hunt,
    /// The same, but these are dead.
    Horde,
    /// This player is one of them now; and is themselves again, there.
    Turned(u8),
    Cured(u8, Vec2, bool),
    /// Somebody else gave this player a cure: a small one?
    Eased(u8, bool),
    /// Somebody was bitten.
    Bite(Vec2),
    /// A nest is destroyed, there; so many are left.
    Nest(Vec2, u8),
    /// A looter calls out.
    Says(u16, Shout),
    /// Something of the job is done; all of it, there.
    Step,
    Done(Vec2),
    Alarm,
    /// A player is gone from the game, and what they had lies there.
    Left(u8, Vec2),
    /// They are back, without it.
    Emptied(u8),
    /// Somebody is on fire, for so many seconds.
    Burns(u16, f32),
    /// This player shot at somebody who did them no harm: a citizen, or a looter who meant well.
    Wronged(u8, Kind),
    /// Lightning jumped from one to another.
    Arc(Vec2, Vec2),
}

#[derive(Clone, Serialize, Deserialize)]
pub struct City {
    pub seed: u64,
    /// Which district this is, from 1.
    pub depth: u32,
    pub job: Job,
    /// Seconds until everybody has arrived from the district before; until then nothing moves.
    pub ride: f32,
    pub time: f32,
    /// Players hurt each other.
    pub free: bool,
    pub bodies: Vec<Body>,
    pub opened: Vec<u16>,
    pub drops: Vec<Drop>,
    pub broken: Vec<u32>,
    #[serde(skip)]
    host: Host,
}

/// A fire hurts so often.
const BURN_EVERY_SECONDS: f32 = 0.5;

#[derive(Clone, Default)]
struct Host {
    rng: Option<Rng>,
    shots: Vec<Shot>,
    finder: Finder,
    next: u16,
    folk_in: f32,
    looter_in: f32,
    hunt_in: f32,
    hunts: u32,
    /// How often somebody asked for a way in this step.
    asked: u8,
    /// Things players have to look through until there is a key in one; none left: it was found.
    key_after: Option<u8>,
    /// The same for the next cure.
    cure_after: u8,
    /// Who bit whom in this step, and how badly.
    bites: Vec<(Who, Who, f32)>,
    /// The van drives.
    drives: bool,
    /// Who is on fire, through whom, for how long, and until it hurts again.
    fires: Vec<(u16, Who, f32, f32)>,
}

impl City {
    pub fn new(place: &Place, players: usize, free: bool, seed: u64, depth: u32) -> Self {
        let mut rng = Rng::new(seed ^ 0xc17);
        let starts = &place.starts[..if free { players.clamp(1, 4) } else { 1 }];
        let job = Job::new(place, depth, starts, &mut rng);
        let mut city = Self { seed, depth, job, ride: if depth > 1 { RIDE_SECONDS } else { 0.0 }, time: 0.0, free, bodies: Vec::new(), opened: Vec::new(), drops: Vec::new(), broken: Vec::new(), host: default() };
        city.host.key_after = Some(KEY_AFTER.0 + rng.below(KEY_AFTER.1) as u8);
        city.host.cure_after = CURE_AFTER.0;
        let outbreak = city.outbreak();
        (city.host.hunt_in, city.host.looter_in) = (HUNT_FIRST_SECONDS, LOOTER_EVERY_SECONDS);
        // Gangs hang around where something is to be had, but not where one sets out.
        let mut haunts: Vec<Vec2> = Vec::new();
        for _ in 0..3000 {
            let spot = place.spots[rng.below(place.street_spots)].at;
            if haunts.len() < GANGS && starts.iter().all(|s| s.distance(spot) > 42.0) && !place.vault.lot.holds(spot) && haunts.iter().all(|h| h.distance(spot) > 26.0) {
                haunts.push(spot);
            }
        }
        for (i, haunt) in haunts.into_iter().enumerate() {
            if outbreak && i % HAUNTS_OF_THE_DEAD.1 < HAUNTS_OF_THE_DEAD.0 {
                for _ in 0..3 + rng.below(3) + (depth as usize / 2).min(2) {
                    if let Some(at) = place.stand_near(haunt, 8.0, &mut rng) {
                        city.add(corpse(depth, &mut rng), DEAD_GANG, at, &mut rng);
                    }
                }
                continue;
            }
            for _ in 0..2 + rng.below(3) + (depth as usize / 3).min(2) {
                let kind = gangster(0.0, depth, &mut rng);
                if let Some(at) = place.stand_near(haunt, 7.0, &mut rng) {
                    city.add(kind, if depth > 1 && i % 2 == 0 { ruler(seed) } else { i as u8 % 3 }, at, &mut rng);
                }
            }
        }
        if outbreak {
            for at in city.nesting(place, starts, &mut rng) {
                let nest = city.add(Kind::Nest, DEAD_GANG, at, &mut rng).id;
                for _ in 0..NEST_CROWD {
                    if let Some(at) = place.stand_near(at, 6.0, &mut rng) {
                        city.add(corpse(depth, &mut rng), DEAD_GANG, at, &mut rng).mind.born = Some(nest);
                    }
                }
            }
        }
        // Whoever has the city has its road too.
        let gang = ruler(seed);
        if let Some(road) = &place.approach {
            for (n, line) in road.lines.iter().enumerate() {
                for i in 0..2 + n + (depth as usize / 2).min(3) {
                    let kind = if n == 2 && i == 0 { Kind::Bruiser } else { gangster(0.0, depth, &mut rng) };
                    if let Some(at) = place.stand_near(*line, 6.0, &mut rng) {
                        city.add(kind, gang, at, &mut rng);
                    }
                }
            }
        }
        // The vault, and what the job is about, are looked after.
        for (i, post) in place.vault.posts.iter().enumerate() {
            for _ in 0..1 + (i % 3 == 0 && depth > 1) as usize {
                if let Some(at) = place.stand_near(*post, 2.0, &mut rng) {
                    city.add(Kind::Guard, VAULT_GANG, at, &mut rng);
                }
            }
        }
        let sites = match job.task {
            Task::Boss => 1,
            Task::Radios => 3,
            // (Nobody waits at the dead drop.)
            Task::Case => 1,
            // (They are all inside.)
            Task::Rescue => 0,
        };
        for site in &job.sites[..sites] {
            for _ in 0..if job.task == Task::Boss { 4 } else { 2 } + (depth as usize / 2).min(3) {
                if let Some(at) = place.stand_near(*site, 6.0, &mut rng) {
                    city.add(gangster(0.3, depth, &mut rng), gang, at, &mut rng);
                }
            }
        }
        if job.task == Task::Boss {
            city.job.boss = city.add(Kind::Boss, gang, job.sites[0], &mut rng).id;
        }
        if job.task == Task::Rescue {
            // (One of them for sure, so that nobody feels safe in there.)
            let others: Vec<usize> = (1..place.house.rooms.len()).filter(|i| *i != place.house.cell).collect();
            let surely = if others.is_empty() { 0 } else { others[rng.below(others.len())] };
            for (i, room) in place.house.rooms.iter().enumerate().skip(1) {
                // (Where the dead walk they got in here too: but not to the hostage, or there would be none.)
                if outbreak && i != place.house.cell && (i == surely || rng.chance(ROOMS_OF_THE_DEAD)) {
                    for _ in 0..1 + rng.below(3) {
                        if let Some(at) = place.stand_in_room(room, &mut rng) {
                            city.add(corpse(depth, &mut rng), DEAD_GANG, at, &mut rng);
                        }
                    }
                    continue;
                }
                let more = rng.chance(SECOND_CAPTOR + 0.08 * depth as f32) as usize;
                for _ in 0..if i == place.house.cell { WITH_HOSTAGE } else { 1 } + more {
                    if let Some(at) = place.stand_in_room(room, &mut rng) {
                        city.add(gangster(0.0, depth, &mut rng), gang, at, &mut rng);
                    }
                }
            }
        }
        for _ in 0..LOOTERS - 2 {
            let spot = place.spots[rng.below(place.street_spots)].at;
            if starts.iter().all(|s| s.distance(spot) > 50.0) && let Some(at) = place.stand_near(spot, 6.0, &mut rng) {
                city.add(Kind::Looter, 9, at, &mut rng);
            }
        }
        city.host.rng = Some(rng);
        city
    }

    /// Whether the dead walk here.
    pub fn outbreak(&self) -> bool {
        is_outbreak(self.seed, self.depth)
    }
    /// The nests that are still there.
    pub fn nests(&self) -> impl Iterator<Item = &Body> + '_ {
        self.bodies.iter().filter(|b| b.kind == Kind::Nest && b.mood != Mood::Dead)
    }
    /// In which rooms nests grow: any, but with space around, and not where the job is.
    fn nesting(&self, place: &Place, starts: &[Vec2], rng: &mut Rng) -> Vec<Vec2> {
        const TRIES: usize = 3000;
        let many = (NESTS.0 + (self.depth as usize - 1) / 2).min(NESTS.1);
        let mut nests: Vec<Vec2> = Vec::new();
        for i in 0..TRIES {
            if nests.len() == many {
                break;
            }
            let b = &place.buildings[rng.below(place.buildings.len())];
            // (Nearer to one another if there is no other way.)
            let apart = NESTS_APART_METRES * (1.0 - 0.6 * i as f32 / TRIES as f32);
            if matches!(b.trade, Trade::Tower | Trade::Vault) || self.job.sites.iter().any(|s| b.lot.holds(*s)) || starts.iter().chain(&nests).any(|s| s.distance(b.door) < apart) {
                continue;
            }
            let free = |at: &Vec2| b.lot.holds(*at) && [Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y].iter().all(|d| place.fits_at(*at + *d * 0.8));
            nests.extend(place.stand_near(b.lot.middle(), 4.0, rng).filter(free));
        }
        nests
    }
    /// How many still hold the house.
    pub fn captors(&self, place: &Place) -> usize {
        self.bodies.iter().filter(|b| b.mood != Mood::Dead && b.player.is_none() && place.in_house(b.at)).count()
    }
    /// The body of a player who turned.
    pub fn turned(&self, player: u8) -> Option<&Body> {
        self.bodies.iter().find(|b| b.player == Some(player))
    }

    fn add(&mut self, kind: Kind, gang: u8, at: Vec2, rng: &mut Rng) -> &mut Body {
        self.host.next = self.host.next.wrapping_add(1);
        let arm = arm_of(kind, self.depth, rng);
        let mind = Mind { home: at, mag: arm.stats().mag, plans: rng.range(0.0, 2.0), looks: rng.range(0.0, 0.2), unseen: 99.0, since_hurt: 99.0, ..default() };
        let gang = if kind == Kind::Folk || kind == Kind::Looter { rng.below(200) as u8 } else { gang };
        // (Some looters have found something already.)
        let haul: Vec<Rarity> = if kind == Kind::Looter { (0..1 + rng.below(2)).map(|_| bag_of(Find::Crate, rich(self.depth), rng)).collect() } else { Vec::new() };
        let temper = if kind == Kind::Looter && rng.chance(PEACEFUL) { Temper::Peaceful } else { Temper::Hostile };
        self.bodies.push(Body { id: self.host.next, kind, gang, at, yaw: rng.range(-3.1, 3.1), walked: 0.0, health: 1.0, mood: Mood::Calm, arm, bags: haul.len() as u8, player: None, temper, mind: Mind { haul, ..mind } });
        let last = self.bodies.len() - 1;
        &mut self.bodies[last]
    }

    pub fn is_open(&self, spot: usize) -> bool {
        self.opened.contains(&(spot as u16))
    }

    /// One step of all of it. `luck`: how much more often there is a bag in something, by player.
    pub fn step(&mut self, place: &mut Place, players: &[(u8, Pose)], dids: Vec<(u8, Did)>, dt: f32) -> Vec<News> {
        let mut news = Vec::new();
        if self.ride > 0.0 {
            self.ride = if dids.iter().any(|(_, did)| matches!(did, Did::Skip)) { 0.0 } else { self.ride - dt };
            return news;
        }
        let mut host = std::mem::take(&mut self.host);
        let mut rng = host.rng.take().unwrap_or_else(|| Rng::new(self.seed));
        host.asked = 0;
        self.time += dt;
        self.host.next = host.next;
        // (Heard from where, and how far.)
        let mut noises: Vec<(Vec2, f32, Who)> = Vec::new();
        let pose = |id: u8| players.iter().find(|(p, _)| *p == id).map(|(_, p)| *p);

        for (id, did) in dids {
            let Some(p) = pose(id) else { continue };
            match did {
                Did::Fire(fire) => {
                    noises.push((fire.at, fire.arm.stats().loud_metres, Who::Player(id)));
                    host.shots.extend(fire.shots(Who::Player(id)));
                    news.push(News::Fire(Who::Player(id), fire));
                }
                Did::Open(spot) => {
                    if !self.opened.contains(&spot) && let Some(s) = place.spots.get(spot as usize)
                        && s.find.lock().is_none_or(|l| p.locks[l as usize] > 0)
                    {
                        self.opened.push(spot);
                        let luck = p.luck * s.find.lock().map_or(1.0, |l| craft(p.locks[l as usize]));
                        let mut loot = find(s.find, luck, self.depth, &mut rng);
                        // (What a lock was in front of is not swapped for medicine.)
                        if self.outbreak() && s.find.lock().is_none() && !matches!(s.find, Find::Bag | Find::Strongbox) {
                            host.cure_after = host.cure_after.saturating_sub(1);
                            let pharmacy = place.buildings.iter().any(|b| b.trade == Trade::Pharmacy && b.lot.holds(s.at));
                            if host.cure_after == 0 || rng.chance(if pharmacy { 0.30 } else { 0.03 }) {
                                (loot, host.cure_after) = (Loot::Cure, CURE_AFTER.1);
                            } else if rng.chance(if pharmacy { 0.30 } else { 0.08 }) {
                                loot = Loot::Dose;
                            }
                        }
                        if !matches!(s.find, Find::Bag | Find::Strongbox) && let Some(left) = &mut host.key_after {
                            *left -= 1;
                            if *left == 0 {
                                (loot, host.key_after) = (Loot::Key, None);
                            }
                        }
                        news.push(News::Opened { spot, by: Some(id), loot });
                    }
                }
                Did::Take(drop) => {
                    if let Some(i) = self.drops.iter().position(|d| d.id == drop) {
                        let d = self.drops.swap_remove(i);
                        news.push(News::Took { by: id, loot: d.loot, at: d.at });
                    }
                }
                Did::Lay(loot) => self.lay(place, p.at, &loot, &mut rng),
                Did::Raise(who) => news.push(News::Raised(who)),
                Did::Noise(metres) => noises.push((p.at, metres, Who::Player(id))),
                Did::Calls(metres) => noises.push((p.at, metres, Who::Player(id))),
                Did::Kick(door) => {
                    if let Some(tile) = place.house.doors.get(door as usize).map(|d| d.tiles[1])
                        && place.shatter(tile)
                    {
                        noises.push((p.at, KICK_HEARD_METRES, Who::Player(id)));
                        self.broken.push(tile as u32);
                        news.push(News::Shatter(tile as u32));
                    }
                }
                // (Nobody walks out past those who still stand there.)
                Did::Job(_) if self.job.task == Task::Rescue && self.captors(place) > 0 => {}
                Did::Job(site) => {
                    let before = self.job;
                    let all = self.job.finish(site as usize);
                    if self.job != before {
                        noises.push((p.at, 30.0, Who::Player(id)));
                        news.push(News::Step);
                        host.hunt_in = host.hunt_in.min(ALARM_SECONDS * 3.0);
                    }
                    if all {
                        let mut at = p.at;
                        if self.job.task == Task::Rescue {
                            // All are in the street again, and so is what was too good to be left in there.
                            at = self.job.sites[STREET_DOOR];
                            // (Whoever turned in there too, or nobody could ever cure them; and the hostage runs.)
                            for b in self.bodies.iter_mut().filter(|b| b.player.is_some() && place.in_house(b.at)) {
                                b.at = place.stand_near(at, 3.0, &mut rng).unwrap_or(at);
                            }
                            let free = place.stand_near(at, 2.5, &mut rng).unwrap_or(at);
                            self.add(Kind::Folk, rng.below(45) as u8, free, &mut rng).mood = Mood::Flees;
                            for d in self.drops.iter_mut().filter(|d| place.in_house(d.at) && matches!(d.loot, Loot::Bag(_) | Loot::Key | Loot::Cure)) {
                                d.at = place.stand_near(at, 2.0, &mut rng).unwrap_or(at);
                            }
                        }
                        self.pay(place, at, players.len(), &mut rng, &mut news);
                    }
                }
                Did::Drills => noises.push((p.at, 34.0, Who::Player(id))),
                Did::Breach => {
                    if let Some(i) = place.vault.door.first().copied()
                        && place.shatter(i)
                    {
                        self.broken.push(i as u32);
                        news.push(News::Shatter(i as u32));
                    }
                }
                Did::Skip => {}
                Did::Drive(from) => host.drives |= from == self.depth,
                Did::Turns => {
                    if self.turned(id).is_none() {
                        let b = self.add(Kind::Turned, DEAD_GANG, p.at, &mut rng);
                        (b.player, b.yaw) = (Some(id), p.yaw);
                        news.push(News::Turned(id));
                    }
                }
                Did::Cures(who, small) => {
                    if let Some(i) = self.bodies.iter().position(|b| b.player == Some(who)) {
                        news.push(News::Cured(who, self.bodies.swap_remove(i).at, small));
                    } else {
                        news.push(News::Eased(who, small));
                    }
                }
                Did::Falls(by) => news.push(News::Died { who: Who::Player(id), by, at: p.at, kind: None }),
            }
        }

        self.people(place, players, &mut host, &mut rng, &mut news, dt);
        self.think(place, players, &noises, &mut host, &mut rng, &mut news, dt);
        let shut = place.vault_is_shut();
        self.shoot(place, players, &mut host, &mut rng, &mut news, dt);
        // (However it was opened: all of them know.)
        if news.iter().any(|n| matches!(n, News::Shatter(i) if place.vault.door.contains(&(*i as usize)))) || shut && !place.vault_is_shut() {
            news.push(News::Alarm);
            host.hunt_in = host.hunt_in.min(ALARM_SECONDS);
        }
        if let Some(b) = self.bodies.iter().find(|b| b.id == self.job.boss) {
            self.job.sites[0] = b.at;
        }

        host.rng = Some(rng);
        host.next = self.host.next;
        self.host = host;
        news
    }

    /// Whether the van drives, and everyone with it.
    pub fn drives(&self) -> bool {
        self.host.drives
    }

    /// The job is done: a good bag for each, and a key.
    fn pay(&mut self, place: &Place, at: Vec2, players: usize, rng: &mut Rng, news: &mut Vec<News>) {
        self.job.paid = true;
        let odds = if is_kingpin(self.depth) { [0.0, 0.0, 0.0, 0.75, 0.25] } else { [0.0, 0.0, 0.87 / rich(self.depth), 0.12, 0.01 * rich(self.depth)] };
        let mut loot = vec![Loot::Key];
        loot.extend((0..players.max(1)).map(|_| Loot::Bag(roll(&odds, rng))));
        self.lay(place, at, &loot, rng);
        news.push(News::Done(at));
    }

    /// Who comes and who goes.
    fn people(&mut self, place: &Place, players: &[(u8, Pose)], host: &mut Host, rng: &mut Rng, news: &mut Vec<News>, dt: f32) {
        let near = |at: Vec2| players.iter().filter(|(_, p)| p.state != State::Gone).map(|(_, p)| p.at.distance(at)).fold(f32::INFINITY, f32::min);
        self.bodies.retain_mut(|b| {
            if let Some(player) = b.player {
                let there = players.iter().any(|(id, p)| *id == player && p.state == State::Turned);
                b.mind.empty = if there { 0.0 } else { b.mind.empty + dt };
                if b.mind.empty > EMPTY_SECONDS {
                    return false;
                }
            }
            if b.mood == Mood::Dead {
                b.mind.lies += dt;
                let wakes = if b.player.is_some() { b.mind.lies > STUNNED_SECONDS } else { b.mind.rises && b.mind.lies > RISES_SECONDS };
                if wakes {
                    if b.player.is_none() {
                        (b.kind, b.gang) = (Kind::Zombie, DEAD_GANG);
                    }
                    (b.mood, b.health) = (Mood::Calm, if b.player.is_some() { 0.6 } else { 1.0 });
                    b.mind = Mind { home: b.at, unseen: 99.0, since_hurt: 99.0, empty: b.mind.empty, ..default() };
                }
                return b.mind.lies < LIES_SECONDS;
            }
            b.kind != Kind::Folk || near(b.at) < FOLK_METRES.1 + 14.0
        });
        // (Who is in the house is out of everybody's reach, and no time goes by for the gangs who look for them.)
        let out: Vec<Pose> = players.iter().map(|(_, p)| *p).filter(|p| !place.in_house(p.at)).collect();
        let Some(anyone) = (!out.is_empty()).then(|| out[rng.below(out.len())]) else { return };
        host.folk_in -= dt;
        if host.folk_in < 0.0 && self.bodies.iter().filter(|b| b.kind == Kind::Folk).count() < if self.outbreak() { FOLK_LEFT } else { FOLK } {
            host.folk_in = 0.15;
            let at = anyone.at + Vec2::from_angle(rng.range(0.0, std::f32::consts::TAU)) * rng.range(FOLK_METRES.0, FOLK_METRES.1);
            // (The first ones may stand anywhere: nobody has looked yet.)
            let far = near(at) > FOLK_METRES.0 || self.time < 1.0;
            if place.fits_at(at) && matches!(place.at(at), Tile::Walk | Tile::Square | Tile::Floor) && far {
                self.add(Kind::Folk, 0, at, rng);
            }
        }
        if self.bodies.len() > MOST_BODIES {
            return;
        }
        host.looter_in -= dt;
        if host.looter_in < 0.0 && self.bodies.iter().filter(|b| b.kind == Kind::Looter && b.mood != Mood::Dead).count() < LOOTERS {
            host.looter_in = LOOTER_EVERY_SECONDS;
            let at = place.crossings[rng.below(place.crossings.len())];
            if near(at) > 60.0 {
                self.add(Kind::Looter, 9, at, rng);
            }
        }
        // The nests: one after the other, until somebody goes in there.
        for i in 0..self.bodies.len() {
            let (nest, id) = (self.bodies[i].at, self.bodies[i].id);
            if self.bodies[i].kind != Kind::Nest || self.bodies[i].mood == Mood::Dead || near(nest) > AWAKE_METRES {
                continue;
            }
            self.bodies[i].mind.trigger -= dt;
            if self.bodies[i].mind.trigger > 0.0 {
                continue;
            }
            let roused = near(nest) < NEST_ROUSED_METRES;
            self.bodies[i].mind.trigger = if roused { NEST_EVERY_SECONDS.1 } else { NEST_EVERY_SECONDS.0 } * rng.range(0.8, 1.2);
            let out = self.bodies.iter().filter(|b| b.mind.born == Some(id) && b.mood != Mood::Dead).count();
            if out < NEST_MOST + self.depth as usize && let Some(at) = place.stand_near(nest, 2.2, rng) {
                let prey = players.iter().filter(|(_, p)| p.state == State::Up).map(|(_, p)| p.at).filter(|p| p.distance(nest) < NEST_SMELLS_METRES).min_by(|a, b| a.distance(nest).total_cmp(&b.distance(nest)));
                let b = self.add(corpse(self.depth, rng), DEAD_GANG, at, rng);
                b.mind.born = Some(id);
                if let Some(prey) = prey {
                    (b.mood, b.mind.foe_at, b.mind.unseen, b.mind.plans) = (Mood::Wary, prey, 1.0, 0.0);
                }
            }
        }
        host.hunt_in -= dt;
        if host.hunt_in < 0.0 && self.time < LOCKDOWN_SECONDS {
            let chased = self.job.task == Task::Case && self.job.done[0] && !self.job.paid;
            host.hunt_in = if chased { CASE_HUNT_SECONDS } else { HUNT_EVERY_SECONDS };
            let from = (0..60).map(|_| anyone.at + Vec2::from_angle(rng.range(0.0, std::f32::consts::TAU)) * rng.range(40.0, 56.0)).find(|at| place.fits_at(*at) && near(*at) > 38.0 && !place.sees(*at, anyone.at));
            if let Some(from) = from.filter(|_| anyone.state == State::Up) {
                host.hunts += 1;
                // (Where the dead walk, they are the first to come, and then every other time: out of the
                // nearest nest. Without any nest left, nobody comes instead.)
                let theirs = self.outbreak() && !chased && host.hunts % 2 == 1;
                let nest = self.nests().map(|b| b.at).min_by(|a, b| a.distance(anyone.at).total_cmp(&b.distance(anyone.at)));
                if theirs && nest.is_none() {
                    return;
                }
                if let Some(from) = nest.filter(|at| theirs && at.distance(anyone.at) < AWAKE_METRES) {
                    for _ in 0..(7 + host.hunts as usize + self.depth as usize).min(14) {
                        let Some(at) = place.stand_near(from, 5.0, rng) else { continue };
                        let b = self.add(corpse(self.depth, rng), DEAD_GANG, at, rng);
                        (b.mood, b.mind.foe_at, b.mind.unseen, b.mind.plans) = (Mood::Wary, anyone.at, 1.0, 0.0);
                    }
                    news.push(News::Horde);
                    return;
                }
                let gang = if self.depth > 1 { ruler(self.seed) } else { rng.below(3) as u8 };
                for _ in 0..(3 + host.hunts as usize / 2 + self.depth as usize / 2).min(9) {
                    let Some(at) = place.stand_near(from, 4.0, rng) else { continue };
                    let kind = gangster(self.time, self.depth, rng);
                    let b = self.add(kind, gang, at, rng);
                    (b.mood, b.mind.foe_at, b.mind.unseen, b.mind.plans) = (Mood::Wary, anyone.at, 1.0, 0.0);
                }
                news.push(News::Hunt);
            }
        }
    }

    #[expect(clippy::too_many_arguments, reason = "all that a head needs to know")]
    fn think(&mut self, place: &Place, players: &[(u8, Pose)], noises: &[(Vec2, f32, Who)], host: &mut Host, rng: &mut Rng, news: &mut Vec<News>, dt: f32) {
        // Where everybody is, for those who look around.
        struct Seen {
            who: Who,
            at: Vec2,
            kind: Option<Kind>,
            gang: u8,
        }
        let mut all: Vec<Seen> = players.iter().filter(|(_, p)| p.state == State::Up).map(|(id, p)| Seen { who: Who::Player(*id), at: p.at, kind: None, gang: 255 }).collect();
        // (Nobody but players minds a nest.)
        all.extend(self.bodies.iter().filter(|b| b.mood != Mood::Dead && b.kind != Kind::Nest).map(|b| Seen { who: Who::Body(b.id), at: b.at, kind: Some(b.kind), gang: b.gang }));
        let mut shots_heard: Vec<(Vec2, f32, Who)> = noises.to_vec();
        shots_heard.extend(news.iter().filter_map(|n| if let News::Fire(who @ Who::Body(_), f) = n { Some((f.at, f.arm.stats().loud_metres, *who)) } else { None }));
        let (mut fires, mut opened, mut gone, mut shouts) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
        let taken: Vec<usize> = self.bodies.iter().filter_map(|b| b.mind.spot).collect();

        for b in self.bodies.iter_mut().filter(|b| b.mood != Mood::Dead && b.kind != Kind::Nest) {
            let near = players.iter().filter(|(_, p)| p.state != State::Gone).map(|(_, p)| p.at.distance(b.at)).fold(f32::INFINITY, f32::min);
            if near > AWAKE_METRES && b.kind != Kind::Looter {
                continue;
            }
            let peaceful = b.is_peaceful();
            let m = &mut b.mind;
            m.since_hurt += dt;
            m.hush -= dt;
            m.trigger -= dt;
            m.plans -= dt;
            m.looks -= dt;
            m.unseen += dt;

            // Ears.
            for (at, metres, who) in &shots_heard {
                let far = at.distance(b.at);
                // (Guards are paid to stay where they are: the street is not their business.)
                let metres = if b.kind == Kind::Guard { metres.min(GUARD_HEARS_METRES) } else { *metres };
                let inside = place.in_house(b.at);
                let metres = if inside { metres.min(ROOMS_HEAR_METRES) } else { metres };
                if peaceful && matches!(who, Who::Player(_)) || *who == Who::Body(b.id) || far > metres || inside != place.in_house(*at) {
                    continue;
                }
                match b.kind {
                    Kind::Folk => (b.mood, m.foe_at, m.unseen, m.plans) = (Mood::Flees, *at, 0.0, if b.mood == Mood::Flees { m.plans } else { 0.0 }),
                    // (Gangs shoot all day: only somebody else's shots are news.)
                    // (The dead go after the newest noise there is.)
                    _ if b.mood == Mood::Calm || b.mood == Mood::Searches || b.kind.is_dead() && b.mood == Mood::Wary => {
                        let ours = all.iter().any(|s| s.who == *who && s.kind.is_some_and(|k| k != Kind::Looter) && b.kind != Kind::Looter && s.gang == b.gang);
                        // Looters keep out of what is not their business.
                        if !ours && (b.kind != Kind::Looter || far < 14.0) {
                            (b.mood, m.foe_at, m.unseen, m.plans, m.spot) = (Mood::Wary, *at + Vec2::from_angle(rng.range(0.0, std::f32::consts::TAU)) * far * 0.12, 0.0, rng.range(0.2, 0.9), None);
                        }
                    }
                    _ => {}
                }
            }

            // Eyes.
            if b.kind == Kind::Folk && b.mood != Mood::Flees && let Some(s) = all.iter().find(|s| s.gang == DEAD_GANG && s.kind.is_some_and(Kind::is_dead) && s.at.distance(b.at) < FOLK_SEE_THE_DEAD_METRES) {
                (b.mood, m.foe_at, m.unseen, m.plans) = (Mood::Flees, s.at, 0.0, 0.0);
            }
            if m.looks < 0.0 && b.kind != Kind::Folk {
                m.looks = 0.18;
                let facing = ahead(b.yaw);
                let sight = if m.foe.is_some() || b.mood == Mood::Wary { 25.0 } else { 16.0 };
                let foe = all
                    .iter()
                    .filter(|s| s.who != Who::Body(b.id))
                    .filter(|s| match s.kind {
                        None => !peaceful,
                        Some(Kind::Folk) => b.kind.is_dead(),
                        Some(Kind::Looter) => b.kind != Kind::Looter || s.at.distance(b.at) < 9.0,
                        Some(_) => b.kind == Kind::Looter || s.gang != b.gang,
                    })
                    .filter(|s| {
                        let to = s.at - b.at;
                        let far = to.length();
                        far < sight && (far < 4.0 || m.foe == Some(s.who) || to.dot(facing) > far * -0.1) && place.sees(b.at, s.at)
                    })
                    .min_by(|x, y| {
                        // (Whoever is a foe already stays one, unless another is much closer.)
                        let far = |s: &Seen| s.at.distance(b.at) * if m.foe == Some(s.who) { 0.6 } else { 1.0 };
                        far(x).total_cmp(&far(y))
                    });
                if let Some(s) = foe {
                    if m.foe != Some(s.who) {
                        (m.foe, m.seen) = (Some(s.who), 0.0);
                        m.trigger = b.kind.nerve().0 * rng.range(0.8, 1.3);
                        m.plans = 0.0;
                        if b.kind == Kind::Looter && s.kind.is_none() && m.hush < 0.0 {
                            m.hush = SPEAKS_EVERY_SECONDS;
                            // (They want to be heard out first.)
                            m.trigger += THREATENS_SECONDS;
                            shouts.push((b.id, Shout::Bags));
                        }
                    }
                    (m.foe_at, m.unseen, b.mood, m.spot) = (s.at, 0.0, Mood::Fights, None);
                    m.seen += 0.18;
                    // (Straight at them, wherever nothing is in the way.)
                    if b.kind.is_dead() && s.at.distance(b.at) < 9.0 && place.ray(b.at, s.at, Tile::stops_feet).is_none() {
                        (m.way, m.plans) = (vec![s.at], 0.5);
                    }
                } else if m.unseen > 0.5 && b.mood == Mood::Fights {
                    (b.mood, m.foe, m.seen, m.plans) = (Mood::Wary, None, 0.0, 0.0);
                }
            }

            // Somebody comes closer, and may have the wrong idea.
            if peaceful && m.hush < 0.0 && matches!(b.mood, Mood::Calm | Mood::Searches)
                && let Some(s) = all.iter().find(|s| s.kind.is_none() && s.at.distance(b.at) < SPEAKS_METRES && place.sees(b.at, s.at))
            {
                (m.hush, m.plans) = (SPEAKS_EVERY_SECONDS, HANDS_UP_SECONDS);
                m.way.clear();
                b.mood = Mood::Calm;
                b.yaw = (s.at.x - b.at.x).atan2(s.at.y - b.at.y);
                shouts.push((b.id, Shout::Peace));
            }

            // Where to.
            let g = gun(b.arm.gun);
            let reach = if b.kind.is_dead() { BITE_METRES } else { b.arm.stats().range_metres.min(21.0) };
            if m.plans < 0.0 {
                let mut go = |to: Vec2, m: &mut Mind| {
                    if host.asked < 3 {
                        host.asked += 1;
                        m.way = host.finder.way(place, b.at, to);
                        true
                    } else {
                        m.plans = 0.05;
                        false
                    }
                };
                match b.mood {
                    Mood::Fights => {
                        let far = m.foe_at.distance(b.at);
                        m.plans = rng.range(0.9, 1.9);
                        if b.kind.is_dead() || far > reach * 0.75 || !place.clear_shot(b.at, m.foe_at) {
                            go(m.foe_at, m);
                        } else {
                            // To the side, or back if it is too close; and never where it cannot shoot.
                            let want = if g.pellets > 1 { 4.5 } else { 9.0 };
                            let to = (0..12).map(|_| b.at + Vec2::from_angle(rng.range(0.0, std::f32::consts::TAU)) * rng.range(1.5, 5.0)).filter(|p| place.fits_at(*p) && place.ray(b.at, *p, Tile::stops_feet).is_none() && place.clear_shot(*p, m.foe_at));
                            m.way = to.min_by(|a, c| (a.distance(m.foe_at) - want).abs().total_cmp(&(c.distance(m.foe_at) - want).abs())).into_iter().collect();
                        }
                    }
                    Mood::Wary => {
                        m.plans = 2.5;
                        if m.unseen > 16.0 || b.at.distance(m.foe_at) < 2.5 {
                            if m.unseen > 9.0 {
                                (b.mood, m.plans) = (Mood::Calm, 1.0);
                            } else if let Some(to) = place.stand_near(b.at, 9.0, rng) {
                                go(to, m);
                            }
                        } else {
                            go(m.foe_at, m);
                        }
                    }
                    Mood::Flees => {
                        m.plans = 2.0;
                        if m.unseen > 9.0 {
                            b.mood = Mood::Calm;
                        } else {
                            let away = (b.at - m.foe_at).normalize_or(Vec2::Y);
                            let to = b.at + Vec2::from_angle(rng.range(-0.8, 0.8)).rotate(away) * 18.0;
                            go(place.stand_near(to, 8.0, rng).unwrap_or(m.home), m);
                        }
                    }
                    Mood::Calm if b.kind == Kind::Looter => {
                        m.plans = 1.5;
                        if m.way.is_empty() {
                            let full = m.haul.len() >= 4;
                            let exit = place.exits.iter().map(|e| e.at).min_by(|a, c| a.distance(b.at).total_cmp(&c.distance(b.at)));
                            if let Some(exit) = exit.filter(|_| full) {
                                if b.at.distance(exit) < 3.5 {
                                    gone.push(b.id);
                                } else {
                                    go(exit, m);
                                }
                            } else if m.spot.is_some_and(|s| place.reaches(b.at, place.spots[s].at, REACH_METRES + 0.6)) {
                                (b.mood, m.searching) = (Mood::Searches, 0.0);
                            } else {
                                let free = |i: &usize| place.spots[*i].find.lock().is_none() && !self.opened.contains(&(*i as u16)) && !taken.contains(i) && place.spots[*i].find != Find::Strongbox && *i < place.street_spots && place.spots[*i].at.distance(b.at) < 45.0;
                                let some: Vec<usize> = (0..place.spots.len()).filter(free).collect();
                                m.spot = (!some.is_empty()).then(|| some[rng.below(some.len())]);
                                let to = m.spot.map_or(place.crossings[rng.below(place.crossings.len())], |s| place.spots[s].at);
                                go(to, m);
                            }
                        }
                    }
                    Mood::Calm => {
                        // A few steps, and then it stands around again.
                        m.plans = rng.range(1.0, 6.0);
                        if m.way.is_empty() {
                            let (from, far) = if b.kind == Kind::Folk { (b.at, 22.0) } else { (m.home, 7.0) };
                            let paved = |p: &Vec2| b.kind != Kind::Folk || !matches!(place.at(*p), Tile::Road | Tile::Alley);
                            if let Some(to) = place.stand_near(from, far, rng).filter(paved) {
                                go(to, m);
                            }
                        }
                    }
                    Mood::Searches | Mood::Dead => {}
                }
            }

            // Hands.
            if b.mood == Mood::Searches {
                m.searching += dt;
                match m.spot {
                    Some(s) if !self.opened.contains(&(s as u16)) => {
                        b.yaw = turned(b.yaw, place.spots[s].at - b.at, dt * 8.0);
                        if m.searching > place.spots[s].find.seconds() * 2.0 {
                            opened.push((s, b.id));
                            (b.mood, m.spot) = (Mood::Calm, None);
                        }
                    }
                    _ => (b.mood, m.spot) = (Mood::Calm, None),
                }
            }

            // Feet.
            let pace = match b.mood {
                Mood::Calm if b.kind == Kind::Looter => 4.0,
                Mood::Calm if b.kind.is_dead() => 0.8,
                Mood::Calm => 1.3,
                Mood::Flees => 5.2,
                Mood::Wary => b.kind.pace(),
                Mood::Fights => b.kind.pace() * if m.seen > 0.0 && m.foe_at.distance(b.at) < reach { 0.7 } else { 1.1 },
                _ => 0.0,
            };
            let mut want = Vec2::ZERO;
            if let Some(next) = m.way.first() {
                let to = *next - b.at;
                if to.length() < 0.35 {
                    m.way.remove(0);
                } else {
                    want = to.normalize_or_zero() * pace;
                }
            }
            m.vel += (want - m.vel) * (dt * 9.0).min(1.0);
            // (Not into one another.)
            let push: Vec2 = all.iter().filter(|s| s.who != Who::Body(b.id)).map(|s| b.at - s.at).filter(|d| d.length_squared() < 0.72).map(|d| d.normalize_or(Vec2::X) * (0.85 - d.length())).sum();
            let was = b.at;
            b.at = place.slide(b.at + (m.vel + push * 6.0).clamp_length_max(7.0) * dt);
            b.walked += was.distance(b.at);
            let look = if b.mood == Mood::Fights { m.foe_at - b.at } else { m.vel };
            if look.length_squared() > 0.05 {
                b.yaw = turned(b.yaw, look, dt * 9.0);
            }

            // Teeth, or fingers.
            if b.kind.is_dead() {
                if b.mood == Mood::Fights && m.trigger < 0.0 && m.unseen < 0.4 && let Some(foe) = m.foe
                    && let Some(s) = all.iter().find(|s| s.who == foe) && s.at.distance(b.at) < BITE_METRES && place.clear_shot(b.at, s.at)
                {
                    m.trigger = BITE_EVERY_SECONDS * rng.range(0.85, 1.3);
                    host.bites.push((Who::Body(b.id), foe, b.kind.bite()));
                    news.push(News::Bite(s.at));
                }
                continue;
            }
            if b.mood == Mood::Fights && m.trigger < 0.0 && m.unseen < 0.4 {
                let to = m.foe_at - b.at;
                let far = to.length();
                let off = crate::walker::turn(b.yaw, to.x.atan2(to.y)).abs();
                if far < reach && off < 0.3 && place.clear_shot(b.at, m.foe_at) {
                    if m.mag == 0 {
                        (m.mag, m.trigger, m.burst) = (b.arm.stats().mag, g.reload_seconds * 1.3, 0);
                    } else {
                        m.mag -= 1;
                        // It aims better the longer it looks.
                        let spread = b.arm.stats().spread + b.kind.nerve().1 / ((1.0 + m.seen * 0.55) * sting(self.depth));
                        fires.push((Who::Body(b.id), Fire { at: muzzle(place, b.at, b.yaw), yaw: to.x.atan2(to.y), reach: far, arm: b.arm, spread, seed: rng.next_u64() as u32, rise: None }));
                        m.burst = if m.burst == 0 { if g.auto { 2 + rng.below(4) as u8 } else { 1 + rng.below(2) as u8 } } else { m.burst - 1 };
                        // (Slower than a player's: they are many.)
                        m.trigger = if m.burst == 0 { rng.range(0.6, 1.4) } else { 1.35 / g.per_second };
                    }
                }
            }
        }

        for (spot, id) in opened {
            self.opened.push(spot as u16);
            let loot = find(place.spots[spot].find, 1.4, self.depth, rng);
            if let (Loot::Bag(rarity), Some(b)) = (loot, self.bodies.iter_mut().find(|b| b.id == id)) {
                b.mind.haul.push(rarity);
                b.bags = b.mind.haul.len() as u8;
            }
            news.push(News::Opened { spot: spot as u16, by: None, loot });
        }
        for id in gone {
            if let Some(i) = self.bodies.iter().position(|b| b.id == id) {
                news.push(News::Gone(self.bodies[i].at));
                self.bodies.swap_remove(i);
            }
        }
        news.extend(shouts.into_iter().map(|(id, shout)| News::Says(id, shout)));
        for (who, fire) in fires {
            host.shots.extend(fire.shots(who));
            news.push(News::Fire(who, fire));
        }
    }

    /// Moves all shots on, and sees whom they hit.
    fn shoot(&mut self, place: &mut Place, players: &[(u8, Pose)], host: &mut Host, rng: &mut Rng, news: &mut Vec<News>, dt: f32) {
        let marks = self.marks(players);
        let mut glass = Vec::new();
        let landed = fly(&mut host.shots, place, &marks, |a, b| self.spares(a, b), &mut glass, dt);
        for tile in glass {
            if place.shatter(tile) {
                self.broken.push(tile as u32);
                news.push(News::Shatter(tile as u32));
            }
        }
        // What was hit by many pellets at once is hurt once.
        let mut hurts: HashMap<(u32, u32), (Who, Who, f32, Vec2)> = HashMap::new();
        let key = |who: Who| match who {
            Who::Player(id) => id as u32,
            Who::Body(id) => 1000 + id as u32,
        };
        // (Lightning only looks for those who mean harm.)
        let foe = |who: Who| match who {
            Who::Player(_) => true,
            Who::Body(id) => self.bodies.iter().any(|b| b.id == id && b.kind != Kind::Folk && !b.is_peaceful()),
        };
        let mut hurt = |who: Who, by: Who, amount: f32, at: Vec2| hurts.entry((key(who), key(by))).or_insert((who, by, 0.0, at)).2 += amount;
        for l in landed {
            if l.shot.burst_metres > 0.0 {
                for m in &marks {
                    let far = m.at.distance(l.at);
                    // (One's own rocket is no friend, but half as bad.)
                    let own = m.who == l.shot.by;
                    if far < l.shot.burst_metres && (own || !self.spares(l.shot.by, m.who)) && (far < 1.0 || place.ray(l.at, m.at, Tile::stops_eyes).is_none()) {
                        hurt(m.who, l.shot.by, l.shot.damage * (1.0 - 0.75 * far / l.shot.burst_metres) * if own { 0.4 } else { 1.0 }, l.at);
                    }
                }
                let reach = (l.shot.burst_metres / crate::place::TILE) as i32;
                for (x, y) in (-reach..=reach).flat_map(|y| (-reach..=reach).map(move |x| (x, y))) {
                    let tile = place.index(l.at + Vec2::new(x as f32, y as f32) * crate::place::TILE);
                    if place.middle_of(tile).distance(l.at) < l.shot.burst_metres && place.shatter(tile) {
                        self.broken.push(tile as u32);
                        news.push(News::Shatter(tile as u32));
                    }
                }
            } else if let Hit::Someone(who) = l.hit {
                hurt(who, l.shot.by, l.shot.damage, l.at);
                match (l.shot.power, who) {
                    (Some(Power::Burn), Who::Body(id)) => {
                        if let Some(fire) = host.fires.iter_mut().find(|f| f.0 == id) {
                            // (Nine pellets are one fire, and are told once.)
                            if fire.2 < BURN_SECONDS - 0.5 {
                                news.push(News::Burns(id, BURN_SECONDS));
                            }
                            (fire.1, fire.2) = (l.shot.by, BURN_SECONDS);
                        } else {
                            host.fires.push((id, l.shot.by, BURN_SECONDS, BURN_EVERY_SECONDS));
                            news.push(News::Burns(id, BURN_SECONDS));
                        }
                    }
                    (Some(Power::Chain), _) => {
                        const JUMPS: usize = 2;
                        let from = marks.iter().find(|m| m.who == who).map_or(l.at, |m| m.at);
                        let mut near: Vec<&Mark> = marks.iter().filter(|m| m.who != who && m.who != l.shot.by && m.at.distance(from) < CHAIN_METRES && foe(m.who) && !self.spares(l.shot.by, m.who) && place.clear_shot(from, m.at)).collect();
                        near.sort_by(|a, b| a.at.distance(from).total_cmp(&b.at.distance(from)));
                        for m in near.into_iter().take(JUMPS) {
                            hurt(m.who, l.shot.by, l.shot.damage * CHAIN_SHARE, m.at);
                            news.push(News::Arc(from, m.at));
                        }
                    }
                    _ => {}
                }
            }
        }
        host.fires.retain_mut(|(id, by, left, next)| {
            let Some(m) = marks.iter().find(|m| m.who == Who::Body(*id)) else { return false };
            (*left, *next) = (*left - dt, *next - dt);
            if *next <= 0.0 {
                *next += BURN_EVERY_SECONDS;
                hurt(m.who, *by, BURN_A_SECOND * BURN_EVERY_SECONDS, m.at);
            }
            *left > 0.0
        });
        for (who, by, amount, at) in hurts.into_values() {
            self.wound(place, players, &marks, (who, by, amount, at, false), rng, news);
        }
        for (by, who, amount) in std::mem::take(&mut host.bites) {
            let at = marks.iter().find(|m| m.who == by).map_or(Vec2::ZERO, |m| m.at);
            self.wound(place, players, &marks, (who, by, amount, at, true), rng, news);
        }
    }

    /// Somebody was hit, or bitten.
    fn wound(&mut self, place: &Place, players: &[(u8, Pose)], marks: &[Mark], (who, by, amount, at, bite): (Who, Who, f32, Vec2, bool), rng: &mut Rng, news: &mut Vec<News>) {
        {
            // (Those with a computer for a hand hit softer.)
            let amount = amount * if matches!(by, Who::Body(_)) { 0.62 * sting(self.depth) } else { 1.0 };
            news.push(News::Hurt { who, amount, by, at, bite });
            let Who::Body(id) = who else { return };
            let Some(b) = self.bodies.iter_mut().find(|b| b.id == id && b.mood != Mood::Dead) else { return };
            if let Who::Player(player) = by && (b.kind == Kind::Folk || b.is_peaceful()) && !std::mem::replace(&mut b.mind.wronged, true) {
                news.push(News::Wronged(player, b.kind));
            }
            let kingpin = if b.kind == Kind::Boss && is_kingpin(self.depth) { 1.8 } else { 1.0 };
            let tough = if b.kind == Kind::Folk { 1.0 } else { tough(self.depth) * kingpin };
            b.health -= amount / (b.kind.health() * tough);
            b.mind.since_hurt = 0.0;
            if b.health <= 0.0 {
                let (at, kind, boss, haul) = (b.at, b.kind, b.id == self.job.boss && b.kind == Kind::Boss, std::mem::take(&mut b.mind.haul));
                (b.mood, b.health, b.bags) = (Mood::Dead, 0.0, 0);
                (b.mind.lies, b.mind.rises) = (0.0, bite && kind != Kind::Boss);
                news.push(News::Died { who, by: Some(by), at, kind: Some(kind) });
                let mut loot: Vec<Loot> = haul.into_iter().map(Loot::Bag).collect();
                if kind == Kind::Nest {
                    loot.extend([Loot::Ammo, Loot::Medkit, Loot::Cure, Loot::Dose]);
                    let left = self.nests().count();
                    if left == 0 {
                        loot.extend(vec![Loot::Bag(Rarity::Legendary); NESTS_PAY + players.len().saturating_sub(1)]);
                    }
                    news.push(News::Nest(at, left as u8));
                } else if kind.is_dead() {
                    for (share, what) in [(0.18, Loot::Ammo), (0.04, Loot::Medkit), (0.03, Loot::Cure), (0.06, Loot::Dose), (0.06, Loot::Bandage)] {
                        if kind != Kind::Turned && rng.chance(share) {
                            loot.push(what);
                        }
                    }
                } else if kind != Kind::Folk {
                    if rng.chance(0.45) {
                        loot.push(Loot::Ammo);
                    }
                    if rng.chance(if kind == Kind::Looter { 0.5 } else { 0.12 }) {
                        loot.push(if rng.chance(SMALL_SHARE) { Loot::Bandage } else { Loot::Medkit });
                    }
                    if kind != Kind::Looter && rng.chance(if kind == Kind::Bruiser { 0.16 } else { 0.05 }) {
                        loot.push(Loot::Bag(bag_of(Find::Crate, rich(self.depth), rng)));
                    }
                }
                self.lay(place, at, &loot, rng);
                if boss && !self.job.paid {
                    self.pay(place, at, players.len(), rng, news);
                }
            } else if b.kind == Kind::Folk {
                (b.mood, b.mind.foe_at, b.mind.unseen, b.mind.plans) = (Mood::Flees, at, 0.0, 0.0);
            } else if b.is_peaceful() && matches!(by, Who::Player(_)) {
                // That was that.
                let from = marks.iter().find(|m| m.who == by).map_or(at, |m| m.at);
                b.temper = Temper::Hostile;
                (b.mood, b.mind.foe, b.mind.foe_at, b.mind.unseen, b.mind.seen) = (Mood::Fights, Some(by), from, 0.0, 0.0);
                (b.mind.plans, b.mind.trigger, b.mind.spot, b.mind.hush) = (0.0, b.kind.nerve().0, None, SPEAKS_EVERY_SECONDS);
                b.yaw = (from.x - b.at.x).atan2(from.y - b.at.y);
                news.push(News::Says(id, Shout::Bags));
            } else if b.mind.foe.is_none() && b.kind != Kind::Nest {
                // It knows where that came from.
                let from = marks.iter().find(|m| m.who == by).map_or(at, |m| m.at);
                (b.mood, b.mind.foe_at, b.mind.unseen, b.mind.plans) = (Mood::Wary, from, 0.0, 0.0);
                b.yaw = (from.x - b.at.x).atan2(from.y - b.at.y);
            }
        }
    }

    /// Everybody who can be hit.
    pub fn marks(&self, players: &[(u8, Pose)]) -> Vec<Mark> {
        let mut marks: Vec<Mark> = players.iter().filter(|(_, p)| p.state == State::Up).map(|(id, p)| Mark { who: Who::Player(*id), at: p.at, radius: RADIUS }).collect();
        marks.extend(self.bodies.iter().filter(|b| b.mood != Mood::Dead).map(|b| Mark { who: Who::Body(b.id), at: b.at, radius: match b.kind { Kind::Nest => 0.95, Kind::Bruiser | Kind::Boss => 0.62, _ => RADIUS } }));
        marks
    }
    /// Whether the shots of one go past the other.
    pub fn spares(&self, by: Who, who: Who) -> bool {
        let gang = |w: Who| if let Who::Body(id) = w { self.bodies.iter().find(|b| b.id == id).map(|b| (b.kind == Kind::Looter, b.gang)) } else { None };
        match (by, who) {
            (Who::Player(_), Who::Player(_)) => !self.free,
            // (A nest is for players to destroy.)
            (Who::Body(_), Who::Body(id)) if self.bodies.iter().any(|b| b.id == id && b.kind == Kind::Nest) => true,
            (Who::Body(id), Who::Player(_)) => self.bodies.iter().any(|b| b.id == id && b.is_peaceful()),
            (Who::Body(_), Who::Body(_)) => matches!((gang(by), gang(who)), (Some((false, a)), Some((false, b))) if a == b),
            _ => false,
        }
    }

    /// A player is suddenly gone: all they had lies where they stood.
    pub fn abandon(&mut self, place: &Place, pose: &Pose) {
        let mut rng = self.host.rng.take().unwrap_or_else(|| Rng::new(self.seed));
        let at = place.stand_near(pose.at, 2.0, &mut rng).unwrap_or(pose.at);
        self.lay(place, at, &pose.load.loot(), &mut rng);
        self.host.rng = Some(rng);
    }
    fn lay(&mut self, place: &Place, at: Vec2, loot: &[Loot], rng: &mut Rng) {
        for loot in loot.iter().filter(|l| **l != Loot::Nothing) {
            self.host.next = self.host.next.wrapping_add(1);
            let at = place.stand_near(at, 1.2, rng).unwrap_or(at);
            self.drops.push(Drop { id: self.host.next, at, loot: *loot });
        }
        // (Old ammunition is not kept for ever; bags are.)
        const MOST: usize = 70;
        while self.drops.len() > MOST && let Some(old) = self.drops.iter().position(|d| !matches!(d.loot, Loot::Bag(_) | Loot::Key)) {
            self.drops.remove(old);
        }
    }

    /// A guest: towards what the host said last.
    pub fn follow(&mut self, newest: &City, dt: f32) {
        let k = 1.0 - (-dt * 12.0).exp();
        let old: HashMap<u16, (Vec2, f32)> = self.bodies.iter().map(|b| (b.id, (b.at, b.yaw))).collect();
        (self.time, self.free) = (self.time + dt + (newest.time - self.time - dt) * 0.05, newest.free);
        self.job = newest.job;
        // (Its own clock, unless the host's says something else.)
        self.ride -= dt;
        if (self.ride - newest.ride).abs() > 0.4 {
            self.ride = newest.ride;
        }
        (self.opened, self.drops, self.broken) = (newest.opened.clone(), newest.drops.clone(), newest.broken.clone());
        self.bodies = newest.bodies.clone();
        for b in &mut self.bodies {
            if let Some((at, yaw)) = old.get(&b.id).filter(|(at, _)| at.distance(b.at) < 4.0) {
                (b.at, b.yaw) = (at.lerp(b.at, k), yaw + crate::walker::turn(*yaw, b.yaw) * k);
            }
        }
    }
    /// Panes that broke while one was not there.
    pub fn catch_up(&self, place: &mut Place) {
        for tile in &self.broken {
            place.shatter(*tile as usize);
        }
    }
    /// All that is sent: only who is near enough to be met soon, and nests, which are on the map.
    pub fn told(&self, players: &[(u8, Pose)]) -> City {
        let bodies = self.bodies.iter().filter(|b| b.kind == Kind::Nest && b.mood != Mood::Dead || players.iter().any(|(_, p)| p.at.distance(b.at) < AWAKE_METRES)).map(|b| Body { mind: default(), ..b.clone() }).collect();
        City { bodies, opened: self.opened.clone(), drops: self.drops.clone(), broken: self.broken.clone(), host: default(), ..*self }
    }
    /// A looter of that temper, for scripts and tests.
    pub fn call_looter(&mut self, temper: Temper, at: Vec2) {
        self.call(Kind::Looter, at);
        if let Some(b) = self.bodies.last_mut() {
            b.temper = temper;
        }
    }
    /// Somebody who knows already where there is a fight, and comes.
    pub fn send(&mut self, kind: Kind, at: Vec2, foe: Vec2) {
        self.call(kind, at);
        if let Some(b) = self.bodies.last_mut() {
            (b.mood, b.mind.foe_at, b.mind.unseen, b.mind.plans) = (Mood::Wary, foe, 1.0, 0.0);
        }
    }
    /// For scripts and tests.
    pub fn call(&mut self, kind: Kind, at: Vec2) {
        let mut rng = Rng::new(at.x.to_bits() as u64);
        self.add(kind, if kind.is_dead() || kind == Kind::Nest { DEAD_GANG } else { 1 }, at, &mut rng);
    }
}

fn turned(yaw: f32, to: Vec2, most: f32) -> f32 {
    yaw + crate::walker::turn(yaw, to.x.atan2(to.y)).clamp(-most, most)
}

/// Where a shot leaves the gun: not on the other side of a wall one leans against.
pub fn muzzle(place: &Place, at: Vec2, yaw: f32) -> Vec2 {
    let to = at + ahead(yaw) * MUZZLE_METRES;
    if place.clear_shot(at, to) { to } else { at }
}

/// Who a gang sends: worse ones the later it is.
fn gangster(time: f32, depth: u32, rng: &mut Rng) -> Kind {
    let late = (time / LOCKDOWN_SECONDS + 0.28 * (depth - 1) as f32).min(1.5);
    match rng.unit() {
        x if x < 0.12 + 0.14 * late => Kind::Bruiser,
        x if x < 0.34 + 0.36 * late => Kind::Gunner,
        _ => Kind::Thug,
    }
}

fn corpse(depth: u32, rng: &mut Rng) -> Kind {
    if rng.chance((0.16 + 0.06 * depth as f32).min(0.45)) { Kind::Runner } else { Kind::Zombie }
}

/// Who guards the vault is no friend of any gang.
const VAULT_GANG: u8 = 7;

fn arm_of(kind: Kind, depth: u32, rng: &mut Rng) -> Arm {
    // (Deeper in, gangs have better guns than plain ones too.)
    let better = 0.4 * (depth - 1) as f32;
    let rarity = roll(&[1.0, 0.6 * better, 0.3 * better, 0.0, 0.0], rng);
    let plain = |gun: u8| Arm { rarity, ..Arm::plain(gun) };
    match kind {
        Kind::Guard => Arm { rarity: rarity.max(Rarity::Uncommon), ..Arm::plain(if rng.chance(0.3) { SHOTGUN } else { RIFLE }) },
        Kind::Boss => Arm { rarity: Rarity::Rare, ..Arm::plain(LMG) },
        Kind::Folk | Kind::Zombie | Kind::Runner | Kind::Turned | Kind::Nest => Arm::plain(PISTOL),
        Kind::Thug => plain(if rng.chance(0.45) { SMG } else { PISTOL }),
        Kind::Bruiser => plain(SHOTGUN),
        Kind::Gunner => plain(if rng.chance(0.2) { MARKSMAN } else { RIFLE }),
        Kind::Looter => {
            let rarity = roll(&[0.40, 0.32, 0.18 * rich(depth), 0.08 * rich(depth), 0.02 * rich(depth)], rng);
            // (What bursts stays with the players: it is no fun to be hit by from out of sight.)
            let fits: Vec<u8> = (0..FOUND).filter(|n| { let g = gun(*n); g.class == Class::Primary && g.from <= rarity && matches!(g.load, Load::Bullet | Load::Flame) }).collect();
            Arm { gun: fits[rng.below(fits.len())], rarity, parts: [None; 4] }
        }
    }
}

fn bag_of(find: Find, luck: f32, rng: &mut Rng) -> Rarity {
    if find == Find::Strongbox {
        // (What a vault is worth: nothing less than legendary, and about one in three exotic.)
        return roll(&[0.0, 0.0, 0.0, 0.70 / luck, 0.30 * luck], rng);
    }
    let better = match find {
        Find::Safe => 3.4,
        Find::GunCase | Find::CashMachine => 2.4,
        Find::Workbench => 1.6,
        _ => 1.0,
    } * luck;
    // (About one in twenty of those that lie around is rare or better; in a safe, one in four.)
    roll(&[0.66 / better, 0.285, 0.042 * better, 0.010 * better, 0.0015 * better], rng)
}

/// The dollars something worth so much brings: a quarter more in each district further in. (About a
/// hundred in a minute of searching.)
pub fn cash(goods: u16, depth: u32) -> u32 {
    (goods as f32 * 2.0 * (1.0 + 0.25 * depth.saturating_sub(1) as f32)).round() as u32
}

/// What is in something.
pub fn find(what: Find, luck: f32, depth: u32, rng: &mut Rng) -> Loot {
    // Shares: a bag, ammunition, something for wounds, something worth money.
    let [bag, ammo, med, goods] = match what {
        Find::Register => [0.03, 0.0, 0.0, 0.97],
        Find::Shelf => [0.06, 0.15, 0.32, 0.35],
        Find::Drawer => [0.07, 0.25, 0.2, 0.36],
        Find::Dumpster => [0.06, 0.22, 0.12, 0.25],
        Find::Crate => [0.12, 0.40, 0.12, 0.2],
        Find::Workbench => [0.16, 0.74, 0.0, 0.1],
        // Locked: that has to be worth a skill point.
        Find::GunCase => [0.55, 0.35, 0.0, 0.1],
        Find::Safe => [0.80, 0.0, 0.0, 0.2],
        Find::CashMachine => [0.30, 0.0, 0.0, 0.7],
        Find::Bag | Find::Strongbox => [1.0, 0.0, 0.0, 0.0],
    };
    let bag = (bag * luck).min(1.0);
    let x = rng.unit() * (1.0 + (bag - bag / luck.max(0.1)).max(0.0));
    if x < bag {
        Loot::Bag(bag_of(what, (1.0 + (luck - 1.0) * 0.5) * rich(depth), rng))
    } else if x < bag + ammo {
        Loot::Ammo
    } else if x < bag + ammo + med {
        if rng.chance(SMALL_SHARE) { Loot::Bandage } else { Loot::Medkit }
    } else if x < bag + ammo + med + goods {
        Loot::Goods(match what {
            Find::Safe => 80,
            Find::CashMachine => 110,
            Find::Register => 15,
            _ => 10,
        } + 5 * rng.below(4) as u16)
    } else {
        Loot::Nothing
    }
}
