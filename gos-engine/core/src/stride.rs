//! How a walker gets from one place to the next: slides along walls, goes up steps and slopes,
//! stays on the ground downhill. It keeps a hair's breadth from everything ([`SKIN`]), because
//! whoever touches the ground exactly is caught by it.

use glam::Vec3;
use rapier3d::{
    parry::query::{self, ShapeCastOptions},
    prelude::{Collider, ColliderHandle, Pose, QueryPipeline, Rotation, SharedShape, Vector},
};

/// How far walkers keep from what is solid, in metres.
pub const SKIN: f32 = 0.015;
/// What leans less than this is ground: the height of its normal. 50 degrees.
const CLIMB: f32 = 0.64;
/// More turns than this one stride does not make.
const TURNS: usize = 5;

/// How somebody goes.
pub struct Gait {
    /// The highest step.
    pub step: f32,
    /// Stood on the ground before.
    pub grounded: bool,
    /// Is on the way up, and must not be held down.
    pub rising: bool,
    /// Does not care for ground.
    pub flies: bool,
}

/// Where they came to.
pub struct Came {
    /// The middle of them.
    pub at: Vec3,
    /// Stands on something.
    pub grounded: bool,
    /// What was in the way, and which way it looks.
    pub met: Vec<(ColliderHandle, Vec3)>,
}

/// Somebody with a shape among solid things.
pub struct Strider<'a> {
    /// What is solid for them.
    pub world: QueryPipeline<'a>,
    /// Their shape, around their middle.
    pub shape: SharedShape,
}

fn v(a: Vec3) -> Vector {
    Vector::new(a.x, a.y, a.z)
}
fn pose(at: Vec3) -> Pose {
    Pose::from_parts(v(at), Rotation::IDENTITY)
}

impl Strider<'_> {
    /// The share of a way that is free, and what is there: its normal is world wide.
    fn ahead(&self, at: Vec3, way: Vec3) -> Option<(f32, ColliderHandle, Vec3)> {
        let options = ShapeCastOptions { max_time_of_impact: 1.0, target_distance: 0.0, stop_at_penetration: false, compute_impact_geometry_on_penetration: true };
        // (Looked for a hair further than one goes, so that the hair is kept.)
        let far = way.length();
        let longer = way * ((far + SKIN * 2.0) / far);
        let (who, hit) = self.world.cast_shape(&pose(at), v(longer), &*self.shape, options)?;
        let n = Vec3::new(hit.normal1.x, hit.normal1.y, hit.normal1.z);
        let against = -n.dot(way);
        if !n.is_finite() || against <= far * 1e-4 {
            return None;
        }
        let to = hit.time_of_impact * longer.length() - SKIN * far / against.max(far * 0.05);
        (to < far).then(|| ((to / far).max(0.0), who, n))
    }

    /// Goes a way as far as it can, sliding along what is there. `flat`: steep things are walls.
    fn slide(&self, mut at: Vec3, way: Vec3, flat: bool, met: &mut Vec<(ColliderHandle, Vec3)>) -> Vec3 {
        let mut left = way;
        let mut walls: Vec<Vec3> = Vec::new();
        for _ in 0..TURNS {
            if left.length() < 1e-5 {
                break;
            }
            let Some((k, who, normal)) = self.ahead(at, left) else { return at + left };
            at += left * k;
            left *= 1.0 - k;
            met.push((who, normal));
            let steep = flat && normal.y < CLIMB && normal.y > -0.5;
            let n = if steep { normal.with_y(0.0).normalize_or(normal) } else { normal };
            left -= n * left.dot(n).min(0.0);
            // Into a corner: only along it.
            for w in &walls {
                if left.dot(*w) < -1e-6 {
                    let along = n.cross(*w).normalize_or_zero();
                    left = along * left.dot(along);
                }
            }
            if walls.iter().any(|w| left.dot(*w) < -1e-5) || left.dot(way) <= 0.0 {
                break;
            }
            walls.push(n);
        }
        at
    }

    /// Down until there is something, if it is no further than that and can be stood on.
    fn land(&self, at: Vec3, far: f32, met: &mut Vec<(ColliderHandle, Vec3)>) -> Option<Vec3> {
        let (k, who, n) = self.ahead(at, Vec3::NEG_Y * far)?;
        // (On an edge the round foot touches at a slant, but it stands.)
        (n.y > CLIMB || n.y > 0.3 && self.firm(at, far)).then(|| {
            met.push((who, n));
            at - Vec3::Y * far * k
        })
    }
    /// Whether the ground right below is level enough.
    fn firm(&self, at: Vec3, far: f32) -> bool {
        let low = self.shape.compute_local_aabb().mins.y;
        let ray = rapier3d::prelude::Ray::new(v(at), v(Vec3::NEG_Y));
        self.world.cast_ray_and_get_normal(&ray, far - low + 0.3, true).is_some_and(|(_, hit)| hit.normal.y > CLIMB)
    }

    /// One stride.
    pub fn go(&self, from: Vec3, way: Vec3, gait: &Gait) -> Came {
        let mut met = Vec::new();
        let mut at = from + self.freed(from);
        if gait.flies {
            at = self.slide(at, way, false, &mut met);
            return Came { at, grounded: false, met };
        }
        let across = way.with_y(0.0);
        let start = at;
        if across.length() > 1e-6 {
            let mut bumped = Vec::new();
            let plain = self.slide(at, across, true, &mut bumped);
            let gone = (plain - at).with_y(0.0).length();
            let walled = bumped.iter().any(|(_, n)| n.y < CLIMB && n.y > -0.2);
            at = plain;
            // A step: up, on, and down again; if that gets further, and there is ground.
            if gait.grounded && gait.step > 0.0 && walled && gone < across.length() * 0.95 {
                let mut some = Vec::new();
                let up = self.slide(start, Vec3::Y * gait.step, false, &mut some);
                // (At least far enough for the foot to be over the edge.)
                let on = across.normalize() * across.length().max(0.06);
                let over = self.slide(up, on, true, &mut some);
                if (over - start).with_y(0.0).length() > gone + 0.01
                    && let Some(down) = self.land(over, up.y - start.y + SKIN, &mut some)
                    && down.y > start.y + SKIN
                {
                    at = down;
                    bumped = some;
                }
            }
            met.extend(bumped);
        }
        let mut grounded = false;
        if way.y > 0.0 || gait.rising {
            at = self.slide(at, Vec3::Y * way.y, false, &mut met);
        } else {
            // Down a slope or a step the ground is kept.
            let reach = if gait.grounded { gait.step.max(0.12) } else { 0.0 } + (-way.y).max(SKIN);
            if let Some(down) = self.land(at, reach, &mut met) {
                (at, grounded) = (down, true);
            } else {
                at = self.slide(at, Vec3::Y * way.y, false, &mut met);
                grounded = self.land(at, SKIN * 2.0, &mut Vec::new()).is_some();
            }
        }
        Came { at, grounded, met }
    }

    /// The way out of whatever they are in.
    fn freed(&self, at: Vec3) -> Vec3 {
        /// Nobody is thrown further than this at once.
        const MOST: f32 = 0.25;
        let mut out = Vec3::ZERO;
        let near = |c: &Collider, at: Vec3| {
            let c = query::contact(&pose(at), &*self.shape, c.position(), c.shape(), SKIN).ok()??;
            let n = Vec3::new(c.normal1.x, c.normal1.y, c.normal1.z);
            (c.dist < SKIN * 0.6 && n.is_finite()).then(|| n * (c.dist - SKIN))
        };
        for (_, c) in self.world.intersect_shape(pose(at), &*self.shape) {
            if let Some(push) = near(c, at + out) {
                out += push;
            }
        }
        out.clamp_length_max(MOST)
    }
}
