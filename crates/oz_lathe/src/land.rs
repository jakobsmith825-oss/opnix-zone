//! The shape of the land, the same for whoever draws it and whoever walks on it.

use crate::scene::Node;
use glam::Vec3;
use oz_core::noise::{fbm, smooth};

/// A net of heights.
pub struct Relief {
    /// Points along each side.
    pub points: usize,
    /// How far it reaches from one side to the other.
    pub wide: f32,
    /// The heights, row after row along x.
    pub heights: Vec<f32>,
}

/// How far a place is from the road, and how high the road is there.
pub fn road(node: &Node, x: f32, z: f32) -> Option<(f32, f32)> {
    let way = node.look("road").points();
    way.windows(2).map(|w| {
        let (from, along) = (w[0], (w[1] - w[0]).with_y(0.0));
        let off = Vec3::new(x - from.x, 0.0, z - from.z);
        let k = (off.dot(along) / along.length_squared().max(1e-6)).clamp(0.0, 1.0);
        (off.distance(along * k), w[0].y + (w[1].y - w[0].y) * k)
    }).min_by(|a, b| a.0.total_cmp(&b.0))
}

/// How far apart its points are at least, in metres.
const NET: f32 = 1.6;

impl Relief {
    /// Of a `Land` node.
    pub fn of(node: &Node) -> Self {
        let (wide, high, apart, seed, flat) = (node.number("wide"), node.number("high"), node.number("apart"), node.number("seed") as u64, node.number("flat"));
        let road_wide = node.number("road_wide");
        let points = ((wide / NET) as usize).clamp(8, 160) + 1;
        let at = |i: usize| (i as f32 / (points - 1) as f32 - 0.5) * wide;
        let heights = (0..points * points).map(|i| {
            let (x, z) = (at(i % points), at(i / points));
            // Softly out of the flat place in the middle.
            let away = smooth(((x.hypot(z) - flat) / (apart * 0.5).max(1.0)).clamp(0.0, 1.0));
            let hill = fbm(seed, x / apart + 100.0, z / apart + 100.0, 4) * high * away;
            // Down to the road on both sides of it.
            match road(node, x, z) {
                Some((far, level)) => level + (hill - level) * smooth(((far - road_wide * 0.6) / (road_wide * 2.0)).clamp(0.0, 1.0)),
                None => hill,
            }
        }).collect();
        Self { points, wide, heights }
    }
    /// One of its points, seen from the node.
    pub fn point(&self, i: usize, k: usize) -> Vec3 {
        let at = |i: usize| (i as f32 / (self.points - 1) as f32 - 0.5) * self.wide;
        Vec3::new(at(i), self.heights[k * self.points + i], at(k))
    }
    /// Its triangles, by the numbers of their points; they look up.
    pub fn triangles(&self) -> impl Iterator<Item = [u32; 3]> + '_ {
        let n = self.points as u32;
        (0..(n - 1) * (n - 1)).flat_map(move |i| {
            let a = i / (n - 1) * n + i % (n - 1);
            [[a, a + n, a + 1], [a + 1, a + n, a + n + 1]]
        })
    }
    /// How high it is at a place, seen from the node.
    pub fn height(&self, x: f32, z: f32) -> f32 {
        let on = |v: f32| ((v / self.wide + 0.5) * (self.points - 1) as f32).clamp(0.0, (self.points - 1) as f32 - 1e-3);
        let (u, v) = (on(x), on(z));
        let (i, k) = (u as usize, v as usize);
        let (fu, fv) = (u.fract(), v.fract());
        let h = |i, k| self.point(i, k).y;
        let near = h(i, k) + (h(i + 1, k) - h(i, k)) * fu;
        let far = h(i, k + 1) + (h(i + 1, k + 1) - h(i, k + 1)) * fu;
        near + (far - near) * fv
    }
}
