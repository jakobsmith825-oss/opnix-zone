//! Where hands and feet go. A pose says how a body is held; this puts a hand on what it holds and a foot
//! on what it stands on, whatever the pose. Nothing that is held, turned or stood on is posed by angles
//! alone: ask for the place, and [`reach`] bends elbow and knee for it.

use super::bodies::{Body, Stance, man::{ARM_L, ARM_R, FORE_L, FORE_R, LEG_L, LEG_R, SHIN_L, SHIN_R}};
use glam::{Mat3, Quat, Vec3};

/// Metres from the elbow to the middle of the palm, and from the knee to the sole, of somebody of 1.8 metres.
pub const PALM: f32 = 0.29;
pub const SOLE: f32 = 0.48;

/// One of the four that reach for things.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Limb { HandL, HandR, FootL, FootR }

impl Limb {
    /// Both hands, and both feet, the left one first.
    pub const HANDS: [Limb; 2] = [Limb::HandL, Limb::HandR];
    pub const FEET: [Limb; 2] = [Limb::FootL, Limb::FootR];
    /// The upper and the lower part of it.
    pub fn parts(self) -> (usize, usize) {
        match self { Limb::HandL => (ARM_L, FORE_L), Limb::HandR => (ARM_R, FORE_R), Limb::FootL => (LEG_L, SHIN_L), Limb::FootR => (LEG_R, SHIN_R) }
    }
    /// Metres from where it begins to its end when it is straight.
    pub fn reaches(self, b: &Body) -> f32 { (b.limbs[self.parts().1].at.length() + self.long()) * b.size }
    fn is_foot(self) -> bool { matches!(self, Limb::FootL | Limb::FootR) }
    fn long(self) -> f32 { if self.is_foot() { SOLE } else { PALM } }
    /// Where its joint points when nothing else is asked: elbows down and out, knees ahead.
    pub fn bends(self) -> Vec3 {
        match self { Limb::HandL => Vec3::new(-0.45, -1.0, 0.25), Limb::HandR => Vec3::new(0.45, -1.0, 0.25), Limb::FootL => Vec3::new(-0.12, 0.1, -1.0), Limb::FootR => Vec3::new(0.12, 0.1, -1.0) }
    }
}

/// Where the end of a limb is, as the body sees it, and how its lower part is turned.
pub fn end(b: &Body, s: &Stance, limb: Limb) -> (Vec3, Quat) {
    let (at, q) = b.place(s)[limb.parts().1];
    (at + q * Vec3::NEG_Y * limb.long() * b.size, q)
}

/// Bends a limb so that its end is at `to`, as the body sees it (in metres from where it stands, ahead is
/// -Z), its joint pointing `toward`. What is out of reach is reached for: returned is how many metres are missing.
pub fn reach(b: &Body, s: &mut Stance, limb: Limb, to: Vec3, toward: Vec3) -> f32 {
    let (upper, lower) = limb.parts();
    let placed = b.place(s);
    let Some(on) = b.limbs[upper].on else { return 0.0 };
    let (held, from) = (placed[on].1, placed[upper].0);
    let (a, c) = (b.limbs[lower].at.length() * b.size, limb.long() * b.size);
    // Never quite straight, or the joint could not tell which way to bend.
    let (least, most) = ((a - c).abs() + 0.01, (a + c) * 0.998);
    let way = to - from;
    let far = way.length().clamp(least, most);
    let dir = way.normalize_or(Vec3::NEG_Y);
    let side = (toward - dir * toward.dot(dir)).try_normalize().unwrap_or_else(|| dir.any_orthonormal_vector());
    // How far along the way the joint is, and how far off it.
    let along = (a * a - c * c + far * far) / (2.0 * far);
    let off = (a * a - along * along).max(0.0).sqrt();
    let (first, second) = {
        let joint = from + dir * along + side * off;
        ((joint - from).normalize_or(dir), (from + dir * far - joint).normalize_or(dir))
    };
    // Elbows turn about +X, knees the other way: the axis is the same for both parts.
    let axis = first.cross(second).try_normalize().unwrap_or_else(|| dir.cross(side)) * if limb.is_foot() { -1.0 } else { 1.0 };
    let turned = |along: Vec3| Quat::from_mat3(&Mat3::from_cols(axis, -along, axis.cross(-along)));
    let (up, down) = (turned(first), turned(second));
    s.turns[upper] = (held.inverse() * up).normalize();
    s.turns[lower] = (up.inverse() * down).normalize();
    (way.length() - most).max(0.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::bodies::{kneels, person, sits, stands};

    #[test]
    fn a_hand_is_where_it_is_wanted_and_the_elbow_bends_as_elbows_do() {
        let b = person(1, 1);
        for from in [stands(), sits(), kneels()] {
            for x in [-0.3_f32, 0.0, 0.3] {
                for y in [0.9_f32, 1.2, 1.4] {
                    let to = Vec3::new(x, y, -0.35) + from.up;
                    for limb in Limb::HANDS {
                        let mut s = from;
                        let missing = reach(&b, &mut s, limb, to, limb.bends());
                        let at = end(&b, &s, limb).0;
                        assert!(at.distance(to) < missing + 0.01, "{limb:?} wants {to}, is at {at}, {missing} missing");
                        let bent = s.turns[limb.parts().1].to_scaled_axis();
                        assert!(bent.x > -0.01 && bent.y.abs() < 0.01 && bent.z.abs() < 0.01, "{limb:?} {to}: {bent}");
                    }
                }
            }
        }
    }

    #[test]
    fn a_foot_stands_where_it_is_put_and_the_knee_goes_ahead() {
        let b = person(1, 1);
        for (up, z) in [(0.0, -0.2), (-0.2, 0.15), (-0.4, 0.0)] {
            for limb in Limb::FEET {
                let mut s = stands();
                s.up.y = up;
                let to = Vec3::new(if limb == Limb::FootL { -0.11 } else { 0.11 }, 0.05, z);
                let missing = reach(&b, &mut s, limb, to, limb.bends());
                assert!(end(&b, &s, limb).0.distance(to) < missing + 0.01 && missing < 0.02, "{limb:?} {to}: {missing} missing");
                assert!(s.turns[limb.parts().1].to_scaled_axis().x < 0.01);
            }
        }
    }
}
