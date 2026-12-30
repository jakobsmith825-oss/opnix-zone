//! How everybody was last drawn, limb by limb, so that a shot meets what is seen and not a post that
//! stands about where it is.

use glam::{Quat, Vec3};
use std::collections::HashMap;

/// Metres round a limb that still count, and round those of something small, which nobody would hit.
const GIVES: f32 = 0.045;
const GIVES_SMALL: f32 = 0.12;
/// Metres tall at which something is no longer small.
const SMALL: f32 = 0.75;
/// A head this little behind what is met first is what was meant.
const HEAD_BEHIND: f32 = 0.14;

/// A limb: a block that lies somewhere, turned somehow.
#[derive(Clone, Copy, Debug)]
pub struct Limb { pub mid: Vec3, pub turn: Quat, pub half: Vec3, pub head: bool }

impl Limb {
    /// How far along a line it is met.
    fn met(&self, from: Vec3, dir: Vec3, gives: f32) -> Option<f32> {
        let back = self.turn.inverse();
        let (o, d) = (back * (from - self.mid), back * dir);
        let half = self.half + gives;
        let (mut near, mut far) = (0.0_f32, f32::MAX);
        for i in 0..3 {
            if d[i].abs() < 1e-7 { if o[i].abs() > half[i] { return None } else { continue } }
            let (a, b) = ((-half[i] - o[i]) / d[i], (half[i] - o[i]) / d[i]);
            near = near.max(a.min(b));
            far = far.min(a.max(b));
        }
        (near <= far).then_some(near)
    }
}

/// Everybody who was drawn, by their number.
pub type Shown = HashMap<u32, Vec<Limb>>;

/// Where a line meets somebody made of these, and whether in the head.
pub fn met(limbs: &[Limb], tall: f32, from: Vec3, dir: Vec3) -> Option<(f32, bool)> {
    let gives = if tall < SMALL { GIVES_SMALL } else { GIVES };
    let first = |head: bool| limbs.iter().filter(|l| l.head == head).filter_map(|l| l.met(from, dir, gives)).min_by(f32::total_cmp);
    match (first(true), first(false)) {
        (Some(h), Some(b)) if h > b + HEAD_BEHIND => Some((b, false)),
        (Some(h), _) => Some((h, true)),
        (None, Some(b)) => Some((b, false)),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_meets_a_turned_block_where_it_is() {
        let l = Limb { mid: Vec3::new(0.0, 1.0, -5.0), turn: Quat::from_rotation_y(std::f32::consts::FRAC_PI_4), half: Vec3::new(0.5, 0.5, 0.05), head: false };
        // Across its corner it is wide and thin: beside it there is nothing, though a round post would be there.
        assert!(met(&[l], 1.8, Vec3::new(0.0, 1.0, 0.0), Vec3::NEG_Z).is_some_and(|(t, h)| (t - 4.9).abs() < 0.1 && !h));
        assert!(met(&[l], 1.8, Vec3::new(0.55, 1.0, 0.0), Vec3::NEG_Z).is_none());
        assert!(met(&[l], 1.8, Vec3::new(0.0, 1.0, 0.0), Vec3::Z).is_none(), "nothing behind one is met");
    }

    #[test]
    fn a_head_in_front_of_a_chest_is_a_head() {
        let of = |z: f32, head: bool| Limb { mid: Vec3::new(0.0, 0.0, z), turn: Quat::IDENTITY, half: Vec3::splat(0.2), head };
        assert_eq!(met(&[of(-5.0, false), of(-5.1, true)], 1.8, Vec3::ZERO, Vec3::NEG_Z).map(|m| m.1), Some(true));
        assert_eq!(met(&[of(-5.0, false), of(-6.0, true)], 1.8, Vec3::ZERO, Vec3::NEG_Z).map(|m| m.1), Some(false));
    }
}
