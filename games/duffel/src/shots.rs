//! What flies: bullets, flames, grenades and rockets. Every machine flies them for itself, all the
//! same way, from the one [`Fire`] that was said; only the host's hurt anybody.

use crate::{
    items::{Arm, Load, gun},
    place::{Place, Tile},
};
use oz_arcade::prelude::*;
use oz_core::rng::Rng;

/// Somebody in the city.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Who {
    Player(u8),
    Body(u16),
}

/// A trigger was pulled.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Fire {
    pub at: Vec2,
    /// Radians: 0 is +Z, growing towards +X, as everything here is turned.
    pub yaw: f32,
    /// How far away it was aimed.
    pub reach: f32,
    pub arm: Arm,
    /// How far it may stray, in radians.
    pub spread: f32,
    pub seed: u32,
}

pub fn ahead(yaw: f32) -> Vec2 {
    Vec2::new(yaw.sin(), yaw.cos())
}

/// So far in front of somebody's middle a shot begins.
pub const MUZZLE_METRES: f32 = 0.75;

#[derive(Clone, Copy, Debug)]
pub struct Shot {
    pub by: Who,
    pub load: Load,
    pub at: Vec2,
    pub vel: Vec2,
    pub left_metres: f32,
    /// Metres from its muzzle.
    pub gone: f32,
    /// How far it goes in all.
    pub whole: f32,
    pub damage: f32,
    pub burst_metres: f32,
}

impl Shot {
    /// How high it flies there: a grenade goes up and comes down again.
    pub fn high(&self) -> f32 {
        const BARREL: f32 = 1.15;
        match self.load {
            Load::Grenade => {
                let k = (self.gone / self.whole.max(0.1)).clamp(0.0, 1.0);
                BARREL * (1.0 - k) + 0.1 + self.whole * 0.22 * 4.0 * k * (1.0 - k)
            }
            _ => BARREL,
        }
    }
}

impl Fire {
    pub fn shots(&self, by: Who) -> impl Iterator<Item = Shot> + use<> {
        let (g, stats) = (gun(self.arm.gun), self.arm.stats());
        let (fire, mut rng) = (*self, Rng::new(self.seed as u64));
        (0..g.pellets).map(move |_| {
            // (Two dice: most go near the middle.)
            let stray = fire.spread * (rng.unit() + rng.unit() - 1.0);
            let reach = if g.load == Load::Grenade { fire.reach.clamp(3.0, stats.range_metres) } else { stats.range_metres * rng.range(0.94, 1.06) };
            Shot {
                by, load: g.load, at: fire.at, vel: ahead(fire.yaw + stray) * g.metres_per_second * rng.range(0.94, 1.06), left_metres: reach, gone: 0.0, whole: reach, damage: stats.damage,
                burst_metres: g.burst_metres,
            }
        })
    }
}

/// Somebody who can be hit.
#[derive(Clone, Copy)]
pub struct Mark {
    pub who: Who,
    pub at: Vec2,
    pub radius: f32,
}

/// What became of a shot.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Hit {
    Someone(Who),
    /// A wall, or something else that stops it.
    Hard,
    /// It fell where it was meant to, or got too far.
    Spent,
}

/// What a shot met in this step.
#[derive(Clone, Copy, Debug)]
pub struct Landed {
    pub shot: Shot,
    pub at: Vec2,
    pub hit: Hit,
}

/// Moves all on. Panes in their way are added to `glass`. `spares`: these two do not hurt each other.
pub fn fly(shots: &mut Vec<Shot>, place: &Place, marks: &[Mark], spares: impl Fn(Who, Who) -> bool, glass: &mut Vec<usize>, dt: f32) -> Vec<Landed> {
    let mut landed = Vec::new();
    shots.retain_mut(|s| {
        let step = s.vel * dt;
        let long = step.length().min(s.left_metres);
        let dir = step.normalize_or(Vec2::Y);
        let to = s.at + dir * long;
        let mut hit: Option<(f32, Hit)> = None;
        // (A grenade flies over everything but houses.)
        let lobbed = s.load == Load::Grenade;
        let (from, by) = (s.at, s.by);
        let mut broke = Vec::new();
        let wall = place.ray(from, to, |tile| if lobbed { tile.stops_eyes() } else { tile.stops_shots() });
        if let Some((far, _)) = wall {
            hit = Some((far, Hit::Hard));
        }
        if !lobbed {
            for m in marks.iter().filter(|m| m.who != by && !spares(by, m.who)) {
                let along = (m.at - from).dot(dir).clamp(0.0, long);
                let radius = m.radius + if s.load == Load::Flame { 0.25 + s.gone * 0.06 } else { 0.0 };
                if m.at.distance(from + dir * along) < radius && hit.is_none_or(|h| along < h.0) {
                    hit = Some((along, Hit::Someone(m.who)));
                }
            }
        }
        // The glass before that.
        let end = from + dir * hit.map_or(long, |h| h.0);
        let mut at = from;
        while let Some((far, tile)) = place.ray(at, end, |t| t == Tile::Glass) {
            broke.push(tile);
            at += dir * (far + crate::place::TILE);
            if (at - from).dot(dir) >= (end - from).dot(dir) || broke.len() > 6 {
                break;
            }
        }
        glass.extend(broke);
        s.gone += long;
        s.left_metres -= long;
        s.at = to;
        if hit.is_none() && s.left_metres <= 1e-3 {
            hit = Some((long, Hit::Spent));
        }
        // (Flames slow down in the air.)
        if s.load == Load::Flame {
            s.vel *= 1.0 - (1.6 * dt).min(0.5);
        }
        let Some((far, hit)) = hit else { return true };
        // (A little back, so that a burst is not inside a wall.)
        landed.push(Landed { shot: *s, at: from + dir * (far - 0.12).max(0.0), hit });
        false
    });
    landed
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::items::{GUNS, SMG};

    fn fire(arm: u8, at: Vec2, yaw: f32) -> Fire {
        Fire { at, yaw, reach: 10.0, arm: Arm::plain(arm), spread: 0.0, seed: 3 }
    }

    #[test]
    fn everything_lands_somewhere_and_hits_who_is_in_front() {
        let p = Place::new(1);
        let at = p.starts[0];
        let yaw = [0.0, 0.5, 1.0, -0.5].map(|half| half * std::f32::consts::PI).into_iter().find(|y| p.clear_shot(at, at + ahead(*y) * 8.0)).unwrap();
        for n in 0..GUNS.len() as u8 {
            let g = gun(n);
            let mark = Mark { who: Who::Body(4), at: at + ahead(yaw) * 5.0, radius: 0.45 };
            let me = Mark { who: Who::Player(0), at, radius: 0.45 };
            let mut shots: Vec<_> = fire(n, at, yaw).shots(Who::Player(0)).collect();
            assert_eq!(shots.len(), g.pellets as usize);
            let mut landed = Vec::new();
            for _ in 0..200 {
                landed.extend(fly(&mut shots, &p, &[mark, me], |_, _| false, &mut Vec::new(), 1.0 / 30.0));
            }
            assert!(shots.is_empty() && landed.len() == g.pellets as usize);
            let hit = landed.iter().filter(|l| l.hit == Hit::Someone(Who::Body(4))).count();
            assert!(if g.load == Load::Grenade { landed[0].at.distance(mark.at) < 6.0 } else { hit == landed.len() }, "{} landed {landed:?}", g.name);
        }
    }

    #[test]
    fn glass_is_in_the_way_only_once() {
        let mut p = Place::new(2);
        let pane = p.panes[0];
        let mid = p.middle_of(pane);
        let from = [Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y].map(|d| mid + d * 1.5).into_iter().find(|f| !p.at(*f).stops_shots() && p.at(*f) != Tile::Glass && p.sees(*f, mid)).unwrap();
        let yaw = (mid.x - from.x).atan2(mid.y - from.y);
        for more in [true, false] {
            let mut glass = Vec::new();
            let mut shots: Vec<_> = fire(SMG, from, yaw).shots(Who::Player(0)).collect();
            fly(&mut shots, &p, &[], |_, _| false, &mut glass, 0.04);
            assert_eq!(glass.contains(&pane), more);
            p.shatter(pane);
        }
    }
}
