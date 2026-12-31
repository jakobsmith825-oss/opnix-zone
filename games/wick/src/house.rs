//! The night itself, one for everybody: which candles burn, how far the front door is open, and
//! where the small ones are. Only the host's machine moves it on; the others are sent copies.
//! Nothing in here draws or sounds; it only says what happened ([`News`]).

use crate::{
    place::Place,
    small::{Prey, Small},
    walker::{Pose, SHARED_OIL},
};
use bevy::math::Vec2;
use oz_core::rng::Rng;
use serde::{Deserialize, Serialize};

/// How far burning candles keep the dark away, and all that is in it.
pub const FIRELIGHT_METRES: f32 = 4.6;
pub const GATE_SECONDS: f32 = 5.0;
/// How far open the front door has to be before one fits through.
const GATE_CLEAR: f32 = 0.7;
/// How long the players are alone in the house.
const FIRST_SECONDS: f32 = 8.0;

/// How many more of the small ones come for each player after the first.
const SMALL_PER_FRIEND: usize = 1;

/// How long the small ones leave everybody alone after they caught one, shared among the players:
/// the more there are to help, the less time they get.
const TRUCE_SECONDS: f32 = 24.0;

/// What a player did that is not theirs alone to decide.
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub enum Did {
    Kindle(u8),
    Take(u8),
    /// Lies on the floor; which of the small ones it was, or none: the dark.
    Fell(Option<u8>),
    /// Got this friend back up.
    Lift(u8),
    /// Wants a light from this friend's lantern.
    Ask(u8),
}

/// What came of it, for everyone.
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub enum News {
    Kindled { which: u8, by: u8 },
    Taken { which: u8, by: u8 },
    /// The front door opens.
    Gate,
    /// Another of the small ones is about.
    Stirs(u8),
    /// This one saw somebody's light, or them.
    Noticed { small: u8, who: u8 },
    Fell { who: u8 },
    Lifted { who: u8, by: u8 },
    /// Oil went from one lantern to another.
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
    /// As many as have to burn: one more together than alone.
    pub lit: Vec<bool>,
    /// Friends play: there is a candelabra in the nursery too.
    pub together: bool,
    pub taken: Vec<bool>,
    /// The front door: 0 shut, 1 wide open.
    pub gate: f32,
    pub small: Vec<Small>,
    pub seconds: f32,
    pub end: Option<End>,
    /// (The host's alone.)
    #[serde(skip, default = "dice")]
    rng: Rng,
}

impl House {
    pub fn new(place: &Place, players: usize, seed: u64) -> Self {
        // (The one in the nursery is the last in the list.)
        let stands = place.stands.len() - if players > 1 { 0 } else { 1 };
        Self { together: players > 1, lit: vec![false; stands], taken: vec![false; place.flasks.len()], gate: 0.0, small: Vec::new(), seconds: 0.0, end: None, rng: Rng::new(seed) }
    }

    pub fn all_lit(&self) -> bool {
        self.lit.iter().all(|lit| *lit)
    }
    /// The one in the nursery takes no flame before all others burn.
    pub fn takes_flame(&self, which: usize) -> bool {
        !self.last(which) || self.lit[..which].iter().all(|lit| *lit)
    }
    /// It is the one in the nursery.
    pub fn last(&self, which: usize) -> bool {
        self.together && which + 1 == self.lit.len()
    }
    /// Only the nursery is left.
    pub fn nursery_next(&self) -> bool {
        self.together && !self.all_lit() && self.takes_flame(self.lit.len() - 1)
    }
    /// One fits through the front door.
    pub fn open(&self) -> bool {
        self.gate > GATE_CLEAR
    }
    /// Where burning candles stand.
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
        for (who, did) in dids {
            self.hear(who, did, bodies, &mut news);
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
                Some(End::Free)
            } else {
                None
            };
        }
        news
    }

    /// (What comes from another machine may be late or wrong, so everything is looked at twice.)
    fn hear(&mut self, who: u8, did: Did, bodies: &[(u8, Pose)], news: &mut Vec<News>) {
        let body = |id: u8| bodies.iter().find(|(other, _)| *other == id).map(|(_, p)| p);
        match did {
            Did::Kindle(which) => {
                let takes = (which as usize) < self.lit.len() && self.takes_flame(which as usize);
                if let Some(lit) = self.lit.get_mut(which as usize).filter(|_| takes).filter(|lit| !**lit) {
                    *lit = true;
                    news.push(News::Kindled { which, by: who });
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
            Did::Fell(by) => {
                // They have what they came for, all of them: now is the time to help.
                if by.is_some() {
                    let seconds = TRUCE_SECONDS / bodies.len().max(1) as f32;
                    self.small.iter_mut().for_each(|s| s.sate(seconds));
                }
                news.push(News::Fell { who });
            }
            Did::Lift(friend) => {
                if friend != who && body(friend).is_some_and(|p| p.down) {
                    news.push(News::Lifted { who: friend, by: who });
                }
            }
            Did::Ask(friend) => {
                if friend != who && body(friend).is_some_and(|p| !p.down && p.oil > SHARED_OIL) {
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
            .map(|(id, p)| Prey { id: *id, at: p.at, burning: p.oil > 0.0, hooded: p.hooded, safe: self.by_a_fire(place, p.at) })
            .collect();
        // One from the beginning, more for every friend, and one more for every candelabra.
        let many = if self.seconds < FIRST_SECONDS { 0 } else { 1 + SMALL_PER_FRIEND * here.saturating_sub(1) + fires.len() };
        if self.small.len() < many {
            news.push(News::Stirs(self.small.len() as u8));
            let from: Vec<Vec2> = prey.iter().map(|p| p.at).collect();
            self.small.push(Small::wake(place, &from, &mut self.rng));
        }
        for (i, small) in self.small.iter_mut().enumerate() {
            if let Some(who) = small.step(place, &prey, &fires, dt, &mut self.rng) {
                news.push(News::Noticed { small: i as u8, who });
            }
        }
    }

    /// A copy from another machine is one of this house.
    pub fn fits(&self, place: &Place) -> bool {
        self.lit.len() == place.stands.len() - if self.together { 0 } else { 1 } && self.taken.len() == place.flasks.len()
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
