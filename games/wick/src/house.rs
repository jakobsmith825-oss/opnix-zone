//! The night itself, one for everybody: which cages are open, how far the front door is open, and
//! where the small ones are. Only the host's machine moves it on; the others are sent copies.
//! Nothing in here draws or sounds; it only says what happened ([`News`]).

use crate::{
    place::{Place, Weapon},
    small::{Mood, Prey, Small},
    walker::{Pose, SHARED_CHARGE},
};
use bevy::math::Vec2;
use oz_core::rng::Rng;
use serde::{Deserialize, Serialize};

/// Where a child was freed a lamp burns on its cage. How far it keeps the dark away, and all that is in it.
pub const FIRELIGHT_METRES: f32 = 4.6;
pub const GATE_SECONDS: f32 = 5.0;
/// How far open the front door has to be before one fits through.
const GATE_CLEAR: f32 = 0.7;
/// How long the players are alone in the house.
const FIRST_SECONDS: f32 = 8.0;

/// How many more of the small ones come for each player after the first.
const SMALL_PER_FRIEND: usize = 3;

/// How long the small ones leave everybody alone after they caught one, shared among the players:
/// the more there are to help, the less time they get.
const TRUCE_SECONDS: f32 = 9.0;

/// How long a knife keeps one away, and how long one lies there after the poker.
const KNIFED_SECONDS: f32 = 30.0;
const STUNNED_SECONDS: f32 = 12.0;
const TALL_STUNNED_SECONDS: f32 = 4.0;

/// What a player did that is not theirs alone to decide.
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub enum Did {
    /// Turned the key of a cage.
    Free(u8),
    Take(u8),
    /// Picks up something to fight with.
    Arm(u8),
    Door { which: u8, open: bool },
    /// Hits one of the small ones.
    Strike { small: u8, with: Weapon },
    /// Lies on the floor; which of the small ones it was, or none: the dark.
    Fell(Option<u8>),
    /// Got this friend back up.
    Lift(u8),
    /// Wants a battery of this friend's.
    Ask(u8),
}

/// What came of it, for everyone.
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub enum News {
    Freed { which: u8, by: u8 },
    Taken { which: u8, by: u8 },
    Armed { which: u8, by: u8 },
    Door { which: u8, open: bool },
    /// One of the small ones is at this door.
    Pushes { which: u8 },
    Struck { small: u8, by: u8, with: Weapon },
    /// The door at the end opens.
    Gate,
    /// Everybody goes on into this part of the house.
    Level(u8),
    /// The tall one is here, or is gone.
    Tall(bool),
    /// Another of the small ones is about.
    Stirs(u8),
    /// This one saw somebody's light, or them.
    Noticed { small: u8, who: u8 },
    Fell { who: u8 },
    Lifted { who: u8, by: u8 },
    /// A battery went from one to another.
    Shared { from: u8, to: u8 },
}

#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub enum End {
    /// Whoever could still walk is out.
    Free,
    /// Nobody stands any more.
    Lost,
}

fn dice() -> Rng {
    Rng::new(1)
}

#[derive(Clone, Serialize, Deserialize)]
pub struct House {
    /// Which part of the mansion.
    pub level: u8,
    /// How many children were freed in the parts before.
    pub before: u16,
    /// As many as have to burn: one more together than alone.
    pub lit: Vec<bool>,
    /// Friends play: there is a cage in the nursery too.
    pub together: bool,
    pub taken: Vec<bool>,
    pub armed: Vec<bool>,
    /// Which doors are open.
    pub doors: Vec<bool>,
    /// The front door: 0 shut, 1 wide open.
    pub gate: f32,
    pub small: Vec<Small>,
    /// Seconds in this part, and since the night began.
    pub seconds: f32,
    pub night: f32,
    pub end: Option<End>,
    /// (The host's alone.)
    #[serde(skip, default = "dice")]
    rng: Rng,
}

impl House {
    pub fn new(place: &Place, players: usize, seed: u64) -> Self {
        // (The one in the nursery is the last in the list.)
        let stands = place.stands.len() - if players > 1 { 0 } else { 1 };
        let level = place.about();
        let mut rng = Rng::new(seed);
        // (The tall one has the first place, and is nowhere yet.)
        let small = vec![Small::tall(rng.range(level.tall.0, level.tall.1), level.haste)];
        Self { level: place.level as u8, before: 0, together: players > 1, lit: vec![false; stands], taken: vec![false; place.batteries.len()], armed: vec![false; place.weapons.len()], doors: vec![false; place.doors.len()], gate: 0.0, small, seconds: 0.0, night: 0.0, end: None, rng }
    }
    /// The next part of the mansion, for the same night.
    pub fn next(&self, place: &Place, players: usize) -> Self {
        let seed = self.rng.clone().below(1 << 30) as u64;
        Self { before: self.freed() as u16, night: self.night, ..Self::new(place, players, seed) }
    }
    /// How many children are free by now.
    pub fn freed(&self) -> usize {
        self.before as usize + self.lit.iter().filter(|lit| **lit).count()
    }

    pub fn all_lit(&self) -> bool {
        self.lit.iter().all(|lit| *lit)
    }
    /// The one in the nursery is not opened before all others are.
    pub fn ready(&self, which: usize) -> bool {
        !self.last(which) || self.lit[..which].iter().all(|lit| *lit)
    }
    /// It is the one in the nursery.
    pub fn last(&self, which: usize) -> bool {
        self.together && which + 1 == self.lit.len()
    }
    /// Only the nursery is left.
    pub fn nursery_next(&self) -> bool {
        self.together && !self.all_lit() && self.ready(self.lit.len() - 1)
    }
    /// One fits through the front door.
    pub fn open(&self) -> bool {
        self.gate > GATE_CLEAR
    }
    /// Where lamps burn on open cages.
    pub fn fires(&self, place: &Place) -> Vec<Vec2> {
        place.stands.iter().zip(&self.lit).filter(|(_, lit)| **lit).map(|(p, _)| *p).collect()
    }
    pub fn by_a_fire(&self, place: &Place, at: Vec2) -> bool {
        self.fires(place).iter().any(|f| f.distance(at) < FIRELIGHT_METRES)
    }
    /// How far the nearest of the small ones is, and which.
    pub fn nearest(&self, at: Vec2) -> Option<(f32, usize)> {
        self.small.iter().enumerate().map(|(i, s)| (s.at.distance(at), i)).min_by(|a, b| a.0.total_cmp(&b.0))
    }

    /// The host moves the night on. `bodies` is everybody it knows the place of, and `here` how
    /// many there are: somebody may only just be coming in.
    pub fn step(&mut self, place: &Place, bodies: &[(u8, Pose)], here: usize, dids: Vec<(u8, Did)>, dt: f32) -> Vec<News> {
        let mut news = Vec::new();
        if self.end.is_some() {
            return news;
        }
        self.seconds += dt;
        self.night += dt;
        for (who, did) in dids {
            self.hear(place, who, did, bodies, &mut news);
        }
        // A friend came in later: the nursery is part of it from now on.
        if here > 1 && !self.together && !self.all_lit() {
            self.together = true;
            self.lit.push(false);
        }
        if self.all_lit() {
            self.gate = (self.gate + dt / GATE_SECONDS).min(1.0);
        }
        self.stalk(place, bodies, here, dt, &mut news);
        if bodies.len() >= here && !bodies.is_empty() {
            let mut up = bodies.iter().filter(|(_, p)| !p.down).peekable();
            self.end = if up.peek().is_none() {
                Some(End::Lost)
            } else if up.all(|(_, p)| place.outside(p.at)) {
                if !place.is_last() {
                    news.push(News::Level(self.level + 1));
                    return news;
                }
                Some(End::Free)
            } else {
                None
            };
        }
        news
    }

    /// (What comes from another machine may be late or wrong, so everything is looked at twice.)
    fn hear(&mut self, place: &Place, who: u8, did: Did, bodies: &[(u8, Pose)], news: &mut Vec<News>) {
        let body = |id: u8| bodies.iter().find(|(other, _)| *other == id).map(|(_, p)| p);
        match did {
            Did::Free(which) => {
                let takes = (which as usize) < self.lit.len() && self.ready(which as usize);
                if let Some(lit) = self.lit.get_mut(which as usize).filter(|_| takes).filter(|lit| !**lit) {
                    *lit = true;
                    news.push(News::Freed { which, by: who });
                    if self.all_lit() {
                        news.push(News::Gate);
                    }
                }
            }
            Did::Take(which) => {
                if let Some(taken) = self.taken.get_mut(which as usize).filter(|taken| !**taken) {
                    *taken = true;
                    news.push(News::Taken { which, by: who });
                }
            }
            Did::Arm(which) => {
                if let Some(armed) = self.armed.get_mut(which as usize).filter(|armed| !**armed) {
                    *armed = true;
                    news.push(News::Armed { which, by: who });
                }
            }
            Did::Door { which, open } => {
                let Some(door) = place.doors.get(which as usize) else { return };
                // Nobody is shut into the frame.
                let within = |p: Vec2| Place::under(p) == Place::under(door.at);
                let clear = !bodies.iter().any(|(_, p)| within(p.at)) && !self.small.iter().any(|s| within(s.at));
                if self.doors[which as usize] != open && (open || clear) {
                    self.doors[which as usize] = open;
                    news.push(News::Door { which, open });
                }
            }
            Did::Strike { small, with } => {
                if let Some(one) = self.small.get_mut(small as usize) {
                    match with {
                        // (Nothing stops her for long.)
                        _ if one.tall => one.stun(TALL_STUNNED_SECONDS),
                        Weapon::Knife => one.sate(KNIFED_SECONDS),
                        Weapon::Poker => one.stun(STUNNED_SECONDS),
                    }
                    news.push(News::Struck { small, by: who, with });
                }
            }
            Did::Fell(by) => {
                // They have what they came for, all of them: now is the time to help.
                if by.is_some() {
                    let seconds = TRUCE_SECONDS / bodies.len().max(1) as f32;
                    self.small.iter_mut().filter(|s| !s.away()).for_each(|s| s.sate(seconds));
                }
                news.push(News::Fell { who });
            }
            Did::Lift(friend) => {
                if friend != who && body(friend).is_some_and(|p| p.down) {
                    news.push(News::Lifted { who: friend, by: who });
                }
            }
            Did::Ask(friend) => {
                if friend != who && body(friend).is_some_and(|p| !p.down && p.charge > SHARED_CHARGE) {
                    news.push(News::Shared { from: friend, to: who });
                }
            }
        }
    }

    fn stalk(&mut self, place: &Place, bodies: &[(u8, Pose)], here: usize, dt: f32, news: &mut Vec<News>) {
        let fires = self.fires(place);
        let prey: Vec<Prey> = bodies
            .iter()
            .filter(|(_, p)| !p.down && !place.outside(p.at))
            .map(|(id, p)| Prey { id: *id, at: p.at, shines: p.shines(), runs: p.runs, safe: self.by_a_fire(place, p.at) })
            .collect();
        // One from the beginning, as many as children are free, and more for every friend.
        let many = if self.seconds < FIRST_SECONDS { 0 } else { 1 + fires.len().max(1) + place.about().more + SMALL_PER_FRIEND * here.saturating_sub(1) };
        if self.small.len() < many {
            news.push(News::Stirs(self.small.len() as u8));
            let from: Vec<Vec2> = prey.iter().map(|p| p.at).collect();
            self.small.push(Small::wake(place, &from, &mut self.rng).hasty(place.about().haste));
        }
        let level = place.about();
        let rng = &mut self.rng;
        for she in self.small.iter_mut().filter(|s| s.tall) {
            if let Mood::Away(left) = she.mood {
                she.mood = Mood::Away(left - dt);
                if left <= dt && !prey.is_empty() {
                    she.comes(place, &self.doors, &prey, &fires, level.stays, rng);
                    news.push(News::Tall(true));
                }
            } else if she.tires() {
                she.goes(rng.range(level.tall.0, level.tall.1));
                news.push(News::Tall(false));
            }
        }
        for (i, small) in self.small.iter_mut().enumerate() {
            let act = small.step(place, &self.doors, &prey, &fires, dt, &mut self.rng);
            news.extend(act.noticed.map(|who| News::Noticed { small: i as u8, who }));
            news.extend(act.pushes.map(|which| News::Pushes { which: which as u8 }));
            if let Some(which) = act.opens {
                self.doors[which] = true;
                news.push(News::Door { which: which as u8, open: true });
            }
        }
    }

    /// A copy from another machine is one of this house.
    pub fn fits(&self, place: &Place) -> bool {
        self.level as usize == place.level && self.lit.len() == place.stands.len() - if self.together { 0 } else { 1 } && self.taken.len() == place.batteries.len() && self.armed.len() == place.weapons.len() && self.doors.len() == place.doors.len()
    }

    /// A guest: closer to the newest copy the host sent, without jumps.
    pub fn follow(&mut self, newest: &House, dt: f32) {
        const PER_SECOND: f32 = 12.0;
        let k = 1.0 - (-PER_SECOND * dt).exp();
        let had = std::mem::take(&mut self.small);
        let gate = self.gate + (newest.gate - self.gate) * k;
        *self = newest.clone();
        self.gate = gate;
        for (small, had) in self.small.iter_mut().zip(&had) {
            small.ease_from(had, k);
        }
    }
}
