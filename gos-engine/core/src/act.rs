//! How a model stands at a moment of a game: the movement it makes, others played over it on some
//! of its limbs, and limbs that are held by scripts.

use crate::{assets::Model, scene::{Spot, spin}};
use glam::{Quat, Vec3};

/// Each limb by name, how it is turned and where it is, seen from the model.
pub type Pose = Vec<(String, Quat, Vec3)>;

/// So long a movement played over another takes to take over, and to give back, in seconds.
const IN: f32 = 0.08;
const OUT: f32 = 0.16;
/// So long a limb takes to be where a script wants it, in seconds.
const HOLD: f32 = 0.15;
/// The furthest something turns to look at a place, in degrees: necks have an end.
const NECK: f32 = 75.0;

/// A movement that is played over the one the model makes anyway.
#[derive(Clone, Debug, PartialEq)]
pub struct Act {
    /// Which.
    pub clip: String,
    /// Only this limb and what hangs from it; empty is all of it.
    pub limb: String,
    /// How far it is, in its own seconds.
    pub clock: f32,
    /// How fast it goes.
    pub pace: f32,
    /// Seconds since it was called off.
    pub off: Option<f32>,
}

/// What a script does with a limb.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Hold {
    /// Turned further by so many degrees.
    Turn(Vec3),
    /// Its front looks at this place in the world.
    Look(Vec3),
    /// Its far end is at this place in the world, and what it hangs from bends with it.
    Reach(Vec3),
}

impl Hold {
    /// What it is called in the text of a node.
    pub fn word(self) -> &'static str {
        self.parts().0
    }
    fn parts(self) -> (&'static str, Vec3) {
        match self { Hold::Turn(v) => ("turn", v), Hold::Look(v) => ("look", v), Hold::Reach(v) => ("reach", v) }
    }
}

/// Holds as they are kept in the `pose` of a node: `hand_right reach 1 2 3 | head look 0 1 5`.
pub fn holds(text: &str) -> Vec<(String, Hold)> {
    text.split('|').filter_map(|one| {
        let mut w = one.split_whitespace();
        let (limb, how) = (w.next()?, w.next()?);
        let mut n = || w.next()?.parse::<f32>().ok().filter(|v| v.is_finite());
        let v = Vec3::new(n()?, n()?, n()?);
        Some((limb.to_string(), match how { "turn" => Hold::Turn(v), "look" => Hold::Look(v), "reach" => Hold::Reach(v), _ => return None }))
    }).collect()
}
/// And back.
pub fn written(holds: &[(String, Hold)]) -> String {
    holds.iter().map(|(limb, h)| { let (how, v) = h.parts(); format!("{limb} {how} {:.3} {:.3} {:.3}", v.x, v.y, v.z) }).collect::<Vec<_>>().join(" | ")
}

/// All of it for one model in play.
#[derive(Clone, Debug, Default)]
pub struct Acting {
    /// What is played over its movement, the last one on top.
    pub acts: Vec<Act>,
    /// The limbs that are held, and how far they have come, 0 to 1.
    pub holds: Vec<(String, Hold, f32)>,
    /// The text they were read from.
    read: String,
    /// How far its legs are, for movements that go with its steps.
    pub legs: f32,
    /// The movement it made last by itself or by order, and how far that was.
    pub last: (String, f32),
}

impl Acting {
    /// Plays a movement over the others. The same once more begins anew.
    pub fn play(&mut self, clip: &str, limb: &str, pace: f32) {
        self.acts.retain(|a| a.clip != clip || a.limb != limb);
        self.acts.push(Act { clip: clip.into(), limb: limb.into(), clock: 0.0, pace, off: None });
    }
    /// Calls it off; all of them, if none is named.
    pub fn halt(&mut self, clip: &str) {
        self.acts.iter_mut().filter(|a| clip.is_empty() || a.clip == clip).for_each(|a| { a.off.get_or_insert(0.0); });
    }
    /// Time passes. Gives the movements that came to their end, and the cues that were passed.
    pub fn step(&mut self, m: &Model, pose: &str, dt: f32) -> (Vec<String>, Vec<(String, String)>) {
        let (mut done, mut cues) = (Vec::new(), Vec::new());
        self.acts.retain_mut(|a| {
            let Some(c) = m.clips.iter().find(|c| c.name == a.clip) else { return false };
            let was = a.clock;
            a.clock += dt * a.pace;
            cues.extend(c.passed(was, a.clock).into_iter().map(|n| (n, a.clip.clone())));
            if let Some(off) = &mut a.off {
                *off += dt;
                return *off < OUT;
            }
            if !c.again && a.clock >= c.seconds {
                done.push(a.clip.clone());
                return false;
            }
            true
        });
        if self.read != pose {
            let now = holds(pose);
            // (Where it held before it goes on from; what is let go is let go softly.)
            for (limb, h) in &now {
                let same = |o: &&mut (String, Hold, f32)| o.0 == *limb && o.1.parts().0 == h.parts().0;
                if let Some(o) = self.holds.iter_mut().find(same) { o.1 = *h } else { self.holds.push((limb.clone(), *h, 0.0)) }
            }
            self.read = pose.into();
        }
        let wanted = holds(&self.read);
        self.holds.retain_mut(|h| {
            let on = wanted.iter().any(|w| w.0 == h.0 && w.1.parts().0 == h.1.parts().0);
            h.2 = (h.2 + (if on { dt } else { -dt }) / HOLD).min(1.0);
            h.2 > 0.0
        });
        (done, cues)
    }

    /// Which picture the sheets on a limb show, if a movement says so; what is played over it first.
    pub fn picture(&self, m: &Model, clip: &str, clock: f32, limb: &str) -> Option<u32> {
        let named = |n: &str| m.clips.iter().find(|c| c.name == n);
        self.acts.iter().rev().filter(|a| a.off.is_none()).find_map(|a| named(&a.clip)?.picture(limb, a.clock)).or_else(|| named(clip)?.picture(limb, clock))
    }
    /// How the model stands, that is `clock` into the movement `clip` and is itself at `spot`.
    pub fn pose(&self, m: &Model, clip: &str, clock: f32, spot: &Spot) -> Pose {
        let base = m.clips.iter().find(|c| c.name == clip);
        let acts: Vec<_> = self.acts.iter().filter_map(|a| {
            let c = m.clips.iter().find(|c| c.name == a.clip)?;
            let begun = a.clock / a.pace.abs().max(0.01) / IN;
            let left = if c.again { 1.0 } else { (c.seconds - a.clock) / a.pace.abs().max(0.01) / OUT };
            let k = begun.min(left).min(a.off.map_or(1.0, |o| 1.0 - o / OUT)).clamp(0.0, 1.0);
            Some((a, c, k * k * (3.0 - 2.0 * k)))
        }).collect();
        let mut pose = m.stand(|limb| {
            let mut own = base.map_or((Quat::IDENTITY, Vec3::ZERO), |c| c.pose(limb, clock));
            for (a, c, k) in &acts {
                if (a.limb.is_empty() || m.hangs(limb, &a.limb)) && c.keys.iter().any(|k| k.limb == limb) {
                    let over = c.pose(limb, a.clock);
                    own = (own.0.slerp(over.0, *k), own.1.lerp(over.1, *k));
                }
            }
            for (_, h, k) in self.holds.iter().filter(|h| h.0 == limb) {
                if let Hold::Turn(v) = h {
                    own.0 *= Quat::IDENTITY.slerp(spin(*v), *k);
                }
            }
            own
        });
        for (limb, h, k) in &self.holds {
            match h {
                Hold::Turn(_) => {}
                Hold::Look(to) => {
                    let (Some(l), Some(p)) = (m.limbs.iter().find(|l| l.name == *limb), pose.iter().find(|p| p.0 == *limb)) else { continue };
                    let at = p.1 * l.joint + p.2;
                    let Some(way) = (spot.inward(*to) - at).try_normalize() else { continue };
                    let ahead = p.1 * Vec3::NEG_Z;
                    // (Around and up by themselves, so that a head stays upright.)
                    let level = |v: Vec3| (-v.x).atan2(-v.z);
                    let off = (level(way) - level(ahead) + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
                    let up = way.y.clamp(-1.0, 1.0).asin() - ahead.y.clamp(-1.0, 1.0).asin();
                    let most = NECK.to_radians();
                    let yaw = level(ahead) + off.clamp(-most, most) * k;
                    let by = Quat::from_rotation_y(yaw) * Quat::from_rotation_x(up.clamp(-most, most) * k) * Quat::from_rotation_y(-level(ahead));
                    let all = m.hanging(limb);
                    for p in pose.iter_mut().filter(|p| all.contains(&p.0)) {
                        (p.1, p.2) = ((by * p.1).normalize(), at + by * (p.2 - at));
                    }
                }
                Hold::Reach(to) => {
                    let (Some(tip), Some(p)) = (m.tip(limb), pose.iter().find(|p| p.0 == *limb)) else { continue };
                    let to = (p.1 * tip + p.2).lerp(spot.inward(*to), k * k * (3.0 - 2.0 * k));
                    m.reach(&mut pose, limb, to);
                }
            }
        }
        pose
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{kit, moves};

    fn hero() -> Model {
        let mut m = (kit::STARTERS.iter().find(|s| s.0 == "hero").unwrap().1)();
        m.clips = ["walk", "attack"].map(|n| moves::make(&m, n)).to_vec();
        m
    }
    fn of<'a>(p: &'a Pose, limb: &str) -> &'a (String, Quat, Vec3) {
        p.iter().find(|p| p.0 == limb).unwrap()
    }

    #[test]
    fn an_arm_strikes_while_the_legs_go_on_walking() {
        let m = hero();
        let mut a = Acting::default();
        let plain = a.pose(&m, "walk", 0.2, &Spot::default());
        a.play("attack", "arm_right", 1.0);
        a.step(&m, "", 0.25);
        let both = a.pose(&m, "walk", 0.2, &Spot::default());
        assert_eq!(of(&plain, "leg_left"), of(&both, "leg_left"));
        assert!(of(&plain, "arm_right").1.angle_between(of(&both, "arm_right").1) > 0.3);
        let mut done = Vec::new();
        for _ in 0..60 {
            done.extend(a.step(&m, "", 1.0 / 60.0).0);
        }
        assert_eq!(done, ["attack"]);
        assert!(a.acts.is_empty());
    }

    #[test]
    fn a_hand_reaches_a_place_in_the_world_and_lets_go() {
        let m = hero();
        let spot = Spot { at: Vec3::new(5.0, 0.0, 3.0), turn: Quat::from_rotation_y(1.0), size: Vec3::splat(2.0) };
        let hand = |a: &Acting| { let p = a.pose(&m, "", 0.0, &spot); let p = of(&p, "hand_right"); spot.point(p.1 * m.tip("hand_right").unwrap() + p.2) };
        let mut a = Acting::default();
        let rest = hand(&a);
        let to = rest + Vec3::new(0.2, 0.5, 0.1);
        let text = written(&[("hand_right".into(), Hold::Reach(to))]);
        (0..30).for_each(|_| { a.step(&m, &text, 1.0 / 60.0); });
        assert!(hand(&a).distance(to) < 0.05, "{} {to}", hand(&a));
        (0..30).for_each(|_| { a.step(&m, "", 1.0 / 60.0); });
        assert!(hand(&a).distance(rest) < 1e-3);
    }

    #[test]
    fn a_head_looks_there_but_not_behind_itself() {
        let m = hero();
        let look = |to: Vec3| {
            let mut a = Acting::default();
            (0..30).for_each(|_| { a.step(&m, &written(&[("head".into(), Hold::Look(to))]), 1.0 / 60.0); });
            of(&a.pose(&m, "", 0.0, &Spot::default()), "head").1 * Vec3::NEG_Z
        };
        let head = m.limbs.iter().find(|l| l.name == "head").unwrap().joint;
        let to = head + Vec3::new(3.0, 1.0, -4.0);
        assert!(look(to).angle_between(to - head) < 0.02);
        assert!(look(head + Vec3::new(1.0, 0.0, 5.0)).z < 0.0, "a neck has an end");
    }

    #[test]
    fn cues_are_told_once_each_time_round() {
        let m = hero();
        let walk = &m.clips[0];
        let mut told = 0;
        let mut t = 0.0;
        while t < walk.seconds * 3.0 - 0.01 {
            told += walk.passed(t, t + 0.01).len();
            t += 0.01;
        }
        assert_eq!(told, 5, "two feet, three times; the very first is where it began");
    }
}
